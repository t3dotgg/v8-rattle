// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/hamt.h

use crate::include::v8_maybe::Eq_2;
use crate::lib::bit::{countr_zero, popcount};
use crate::lib::memory::allocator;
use crate::lib::utility::pair;
use crate::lib::vector::{VectorStackEntry_2, vector};
use crate::src::base::hashing::hash;
use crate::src::base::pointer_with_payload::PointerWithPayloadVoidNodeType;
use crate::src::compiler::turboshaft::layered_hash_map::New;
use crate::src::maglev::maglev_ir::ValueNode;
use crate::src::maglev::maglev_range::Range;
use crate::src::maglev::maglev_range_analysis::NodeRangesJoinClosure;
use crate::src::zone::zone::Zone;
#[cfg(feature = "unittests")]
use crate::test_::unittests::maglev::hamt_unittest::Call;

/// *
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
    pub _of: std::marker::PhantomData<(Key, Value)>,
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
    pub payload: PointerWithPayloadVoidNodeType,
    pub _of: std::marker::PhantomData<(Key, Value)>,
}

impl<Key: Copy, Value: Copy> HAMTNode<Key, Value> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            payload: PointerWithPayloadVoidNodeType::with_pointer_and_payload::<*mut rt::c_void>(
                std::ptr::null_mut::<rt::c_void>(),
                HAMTNodeType::Leaf,
            ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn with_leaf(leaf: *mut HAMTLeaf<Key, Value>) -> Self {
        Self {
            payload: PointerWithPayloadVoidNodeType::with_pointer_and_payload::<*mut rt::c_void>(
                leaf as *mut rt::c_void,
                HAMTNodeType::Leaf,
            ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn with_branch(branch: *mut HAMTBranch<Key, Value>) -> Self {
        Self {
            payload: PointerWithPayloadVoidNodeType::with_pointer_and_payload::<*mut rt::c_void>(
                branch as *mut rt::c_void,
                HAMTNodeType::Branch,
            ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn eq(self, other: Self) -> bool { self.payload.raw() == other.payload.raw() }

    #[inline]
    pub unsafe fn is_null(self) -> bool { self.payload.raw() == 0 }

    #[inline]
    pub unsafe fn as_leaf(self) -> *mut HAMTLeaf<Key, Value> {
        self.payload.get_pointer_with_known_payload(HAMTNodeType::Leaf) as *mut HAMTLeaf<Key, Value>
    }

    #[inline]
    pub unsafe fn as_branch(self) -> *mut HAMTBranch<Key, Value> {
        self.payload.get_pointer_with_known_payload(HAMTNodeType::Branch) as *mut HAMTBranch<Key, Value>
    }
}

impl HAMTNode<*mut ValueNode, Range> {
    #[inline]
    pub unsafe fn type_(self) -> HAMTNodeType { self.payload.get_payload_node_type_2() }
}

/// Branch nodes contain a bitmap and array of nodes (allocated after the
/// struct). The bitmap indicates which of the kBits of the hashed key is in
/// the array of nodes. The array of nodes is dense (no holes).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HAMTBranch<Key, Value> {
    pub bitmap: u32,
    pub children: [HAMTNode<Key, Value>; 0],
    pub _of: std::marker::PhantomData<(Key, Value)>,
}

impl<Key: Copy, Value: Copy> HAMTBranch<Key, Value> {
    #[inline]
    pub unsafe fn new(bitmap: u32) -> Self {
        Self { bitmap, children: rt::room::<[HAMTNode<Key, Value>; 0]>(), _of: std::marker::PhantomData }
    }

    /// Number of nodes in this branch level.
    #[inline]
    pub unsafe fn size(this: *const Self) -> i32 { popcount::<u32>((*this).bitmap) }

    #[inline]
    pub unsafe fn has_child_in_bit(this: *const Self, bit: i32) -> bool {
        ((*this).bitmap & 1u32.wrapping_shl(bit as u32)) != 0
    }

    #[inline]
    pub unsafe fn get_index(this: *const Self, bit: i32) -> i32 {
        popcount::<u32>((*this).bitmap & 1u32.wrapping_shl(bit as u32).wrapping_sub(1))
    }

    #[inline]
    pub unsafe fn get_child(this: *const Self, idx: i32) -> HAMTNode<Key, Value> {
        *(&raw const (*this).children as *const HAMTNode<Key, Value>).offset(idx as isize)
    }

    #[inline]
    pub unsafe fn get_child_mut(this: *mut Self, idx: i32) -> HAMTNode<Key, Value> {
        *(&raw mut (*this).children as *mut HAMTNode<Key, Value>).offset(idx as isize)
    }

    #[inline]
    pub unsafe fn set_child(this: *mut Self, idx: i32, node: HAMTNode<Key, Value>) {
        *(&raw mut (*this).children as *mut HAMTNode<Key, Value>).offset(idx as isize) = node;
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
    pub next: *mut HAMTLeaf<Key, Value>,
}

impl<Key: Copy, Value: Copy> HAMTLeaf<Key, Value> {
    #[inline]
    pub unsafe fn new(key: Key, value: Value, hash: usize, next: *mut Self) -> Self { Self { key, value, hash, next } }
}

/// *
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
    pub current: *const HAMTLeaf<Key, Value>,
    pub stack: vector<IteratorStackEntry<Key, Value>, allocator<IteratorStackEntry<Key, Value>>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratorStackEntry<Key, Value> {
    pub node: *mut HAMTBranch<Key, Value>,
    /// Current child index in the dense array.
    pub idx: i32,
    pub _of: std::marker::PhantomData<(Key, Value)>,
}

impl<Key: Copy, Value: Copy> HAMTIterator<Key, Value> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, root: HAMTNode<Key, Value>)
    where
        Self: Push<Key, Value>,
    {
        (*this).current = std::ptr::null::<HAMTLeaf<Key, Value>>();
        (*this).stack = vector::<IteratorStackEntry<Key, Value>, allocator<IteratorStackEntry<Key, Value>>>::new();
        <Self as Push<Key, Value>>::push(this, root);
    }

    #[inline]
    pub unsafe fn eq(this: *const Self, other: *const Self) -> bool { (*this).current == (*other).current }

    #[inline]
    pub unsafe fn ne(this: *const Self, other: *const Self) -> bool { !Self::eq(this, other) }

    #[inline]
    pub unsafe fn inc(this: *mut Self)
    where
        Self: Push<Key, Value>,
    {
        if (*this).current.is_null() {
            return;
        }
        // Move to next collision in chain.
        if !(*(*this).current).next.is_null() {
            (*this).current = (*(*this).current).next;
            return;
        }
        // Backtrack up the tree.
        while !vector::<IteratorStackEntry<Key, Value>, allocator<IteratorStackEntry<Key, Value>>>::empty(
            &raw const (*this).stack,
        ) {
            let entry = vector::<IteratorStackEntry<Key, Value>, allocator<IteratorStackEntry<Key, Value>>>::back(
                &raw mut (*this).stack,
            );
            (*entry).idx = (*entry).idx.wrapping_add(1);
            if (*entry).idx < HAMTBranch::<Key, Value>::size((*entry).node) {
                // Found a sibling, descend.
                <Self as Push<Key, Value>>::push(
                    this,
                    HAMTBranch::<Key, Value>::get_child_mut((*entry).node, (*entry).idx),
                );
                return;
            }
            vector::<IteratorStackEntry<Key, Value>, allocator<IteratorStackEntry<Key, Value>>>::pop_back(
                &raw mut (*this).stack,
            );
        }
        // Done.
        (*this).current = std::ptr::null::<HAMTLeaf<Key, Value>>();
    }

    #[inline]
    pub unsafe fn deref(this: *const Self) -> pair<Key, Value> {
        pair::<Key, Value>::with_t1((*(*this).current).key, (*(*this).current).value)
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        vector::<IteratorStackEntry<Key, Value>, allocator<IteratorStackEntry<Key, Value>>>::destroy(
            &raw mut (*this).stack,
        );
    }
}

impl HAMTIterator<*mut ValueNode, Range> {
    #[inline]
    pub unsafe fn push(this: *mut Self, mut node: HAMTNode<*mut ValueNode, Range>) {
        while !node.is_null() {
            if matches!(node.type_(), HAMTNodeType::Leaf) {
                (*this).current = node.as_leaf();
                return;
            }
            let branch = node.as_branch();
            VectorStackEntry_2::push_back_move_move(
                &raw mut (*this).stack,
                IteratorStackEntry::<*mut ValueNode, Range> { node: branch, idx: 0, _of: std::marker::PhantomData },
            );
            node = HAMTBranch::<*mut ValueNode, Range>::get_child_mut(branch, 0);
        }
    }
}

impl<Key: Copy, Value: Copy> rt::Destroy for HAMTIterator<Key, Value> {
    #[inline(always)]
    unsafe fn destroy(this: *mut HAMTIterator<Key, Value>) { HAMTIterator::<Key, Value>::destroy(this) }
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
    pub const fn node_type_value_node(number: u8) -> Self {
        if !matches!(number, 0..=1) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl<Key: Copy, Value: Copy> HAMT<Key, Value> {
    #[inline]
    pub unsafe fn new() -> Self { Self { root: HAMTNode::<Key, Value>::new(), _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn begin(ret: *mut HAMTIterator<Key, Value>, this: Self)
    where
        HAMTIterator<Key, Value>: Push<Key, Value>,
    {
        HAMTIterator::<Key, Value>::construct(ret, this.root);
    }

    #[inline]
    pub unsafe fn end(ret: *mut HAMTIterator<Key, Value>, this: Self)
    where
        HAMTIterator<Key, Value>: Push<Key, Value>,
    {
        HAMTIterator::<Key, Value>::construct(ret, HAMTNode::<Key, Value>::new());
    }

    /// WARNING: This is not symmetrical.
    /// Merges 'other' into 'this'. If a key exists in both, 'f' is called to
    /// resolve the conflict: f(this_value, other_value).
    #[inline]
    pub unsafe fn merge_into<Func: Copy>(this: *const Self, zone: *mut Zone, other: Self, f: Func) -> Self
    where
        Self: MergeIntoRec_2<Key, Value, Func>,
    {
        if (*this).root.eq(other.root) {
            return *this;
        }
        if (*this).root.is_null() {
            return *this;
        }
        if other.root.is_null() {
            return *this;
        }
        Self::with_root(<Self as MergeIntoRec_2<Key, Value, Func>>::merge_into_rec(
            this,
            zone,
            (*this).root,
            other.root,
            0,
            f,
        ))
    }

    /// Intersects 'this' and 'other'. Only keys present in both trees are kept,
    /// with their values combined via f(this_value, other_value). Shared subtrees
    /// are reused without calling 'f', so f(v, v) must be v.
    #[inline]
    pub unsafe fn intersect<Func: Copy>(this: *const Self, zone: *mut Zone, other: Self, f: Func) -> Self
    where
        Self: MergeIntoRec<Key, Value, Func>,
    {
        if (*this).root.eq(other.root) {
            return *this;
        }
        if (*this).root.is_null() || other.root.is_null() {
            return Self::new();
        }
        Self::with_root(<Self as MergeIntoRec<Key, Value, Func>>::merge_into_rec(
            this,
            zone,
            (*this).root,
            other.root,
            0,
            f,
        ))
    }

    #[inline]
    pub unsafe fn with_root(root: HAMTNode<Key, Value>) -> Self { Self { root, _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn new_leaf(
        self,
        zone: *mut Zone,
        key: Key,
        value: Value,
        hash: usize,
        next: *mut HAMTLeaf<Key, Value>,
    ) -> *mut HAMTLeaf<Key, Value> {
        Zone::make::<HAMTLeaf<Key, Value>>(zone, HAMTLeaf::<Key, Value>::new(key, value, hash, next))
    }

    #[inline]
    pub unsafe fn new_branch(self, zone: *mut Zone, bitmap: u32, count: i32) -> *mut HAMTBranch<Key, Value> {
        let total_bytes: usize = size_of::<HAMTBranch<Key, Value>>()
            .wrapping_add((count as usize).wrapping_mul(size_of::<HAMTNode<Key, Value>>()));
        let branch = Zone::allocate(zone, total_bytes);
        rt::new_at(branch as *mut HAMTBranch<Key, Value>, HAMTBranch::<Key, Value>::new(bitmap))
    }

    #[inline]
    pub unsafe fn clone_branch(
        self,
        zone: *mut Zone,
        old_branch: *mut HAMTBranch<Key, Value>,
    ) -> *mut HAMTBranch<Key, Value> {
        let new_branch = self.new_branch(zone, (*old_branch).bitmap, HAMTBranch::<Key, Value>::size(old_branch));
        rt::memcpy(
            &raw mut (*new_branch).children as *mut rt::c_void,
            &raw mut (*old_branch).children as *const rt::c_void,
            (HAMTBranch::<Key, Value>::size(old_branch) as usize).wrapping_mul(size_of::<HAMTNode<Key, Value>>()),
        );
        new_branch
    }

    #[inline]
    pub unsafe fn has_single_hash(leaf: *const HAMTLeaf<Key, Value>) -> bool {
        let mut c = (*leaf).next as *const HAMTLeaf<Key, Value>;
        while !c.is_null() {
            if (*c).hash != (*leaf).hash {
                return false;
            }
            c = (*c).next;
        }
        true
    }

    #[inline]
    pub unsafe fn merge_into_branch<Func: Copy, const N: i32>(
        this: *const Self,
        zone: *mut Zone,
        branch: *mut HAMTBranch<Key, Value>,
        leaf: *mut HAMTLeaf<Key, Value>,
        shift: i32,
        f: Func,
    ) -> HAMTNode<Key, Value>
    where
        Self: MergeIntoRec<Key, Value, Func>,
    {
        let bit = (*leaf).hash.wrapping_shr(shift as u32) as i32 & N;
        if !HAMTBranch::<Key, Value>::has_child_in_bit(branch, bit) {
            return if MergeMode::Intersect == MergeMode::LeftJoin {
                HAMTNode::<Key, Value>::with_branch(branch)
            } else {
                HAMTNode::<Key, Value>::new()
            };
        }
        let idx = HAMTBranch::<Key, Value>::get_index(branch, bit);
        let merged = <Self as MergeIntoRec<Key, Value, Func>>::merge_into_rec(
            this,
            zone,
            HAMTBranch::<Key, Value>::get_child_mut(branch, idx),
            HAMTNode::<Key, Value>::with_leaf(leaf),
            shift.wrapping_add(HAMT_BITS),
            f,
        );
        merged
    }

    #[inline]
    pub unsafe fn merge_into_branch_left_join<Func: Copy, const N: i32>(
        this: *const Self,
        zone: *mut Zone,
        branch: *mut HAMTBranch<Key, Value>,
        leaf: *mut HAMTLeaf<Key, Value>,
        shift: i32,
        f: Func,
    ) -> HAMTNode<Key, Value>
    where
        Self: MergeIntoRec_2<Key, Value, Func>,
    {
        let bit = (*leaf).hash.wrapping_shr(shift as u32) as i32 & N;
        if !HAMTBranch::<Key, Value>::has_child_in_bit(branch, bit) {
            return if MergeMode::LeftJoin == MergeMode::LeftJoin {
                HAMTNode::<Key, Value>::with_branch(branch)
            } else {
                HAMTNode::<Key, Value>::new()
            };
        }
        let idx = HAMTBranch::<Key, Value>::get_index(branch, bit);
        let merged = <Self as MergeIntoRec_2<Key, Value, Func>>::merge_into_rec(
            this,
            zone,
            HAMTBranch::<Key, Value>::get_child_mut(branch, idx),
            HAMTNode::<Key, Value>::with_leaf(leaf),
            shift.wrapping_add(HAMT_BITS),
            f,
        );
        if HAMTBranch::<Key, Value>::get_child_mut(branch, idx).eq(merged) {
            return HAMTNode::with_branch(branch);
        }
        let new_branch = (*this).clone_branch(zone, branch);
        HAMTBranch::<Key, Value>::set_child(new_branch, idx, merged);
        HAMTNode::with_branch(new_branch)
    }
}

impl HAMT<*mut ValueNode, Range> {
    #[inline]
    pub unsafe fn insert(this: *const Self, zone: *mut Zone, key: *mut ValueNode, value: Range) -> Self {
        let hash = rt::zeroed!(hash<*mut ValueNode>).call_2::<ValueNode>(key);
        Self::with_root(Self::insert_rec(this, zone, (*this).root, &raw const key, &raw const value, hash, 0))
    }

    #[inline]
    pub unsafe fn find(this: *const Self, key: *const *mut ValueNode) -> *const Range {
        let hash = rt::zeroed!(hash<*mut ValueNode>).call_2::<ValueNode>(*key);
        (*this).find_helper((*this).root, key, hash, 0)
    }

    pub const WIDTH: i32 = 1 << HAMT_BITS;

    pub const MASK: i32 = Self::WIDTH - 1;

    /// Max shift done by the last level (max tree height).
    pub const MAX_SHIFT: i32 = (size_of::<usize>() as i32).wrapping_mul(8).wrapping_sub(HAMT_BITS);

    #[inline]
    pub unsafe fn insert_in_collision_list_rec(
        this: *const Self,
        zone: *mut Zone,
        leaf: *mut HAMTLeaf<*mut ValueNode, Range>,
        key: *const *mut ValueNode,
        value: *const Range,
        hash: usize,
    ) -> *mut HAMTLeaf<*mut ValueNode, Range> {
        if leaf.is_null() {
            return (*this).new_leaf(zone, *key, *value, hash, std::ptr::null_mut::<HAMTLeaf<*mut ValueNode, Range>>());
        }
        if (*leaf).key == *key {
            if (*leaf).value.eq(*value) {
                return leaf;
            }
            return (*this).new_leaf(zone, *key, *value, hash, (*leaf).next);
        }
        let new_next = Self::insert_in_collision_list_rec(this, zone, (*leaf).next, key, value, hash);
        if new_next == (*leaf).next {
            return leaf;
        }
        (*this).new_leaf(zone, (*leaf).key, (*leaf).value, (*leaf).hash, new_next)
    }

    #[inline]
    pub unsafe fn insert_in_leaf(
        this: *const Self,
        zone: *mut Zone,
        leaf: *mut HAMTLeaf<*mut ValueNode, Range>,
        key: *const *mut ValueNode,
        value: *const Range,
        hash: usize,
        shift: i32,
    ) -> HAMTNode<*mut ValueNode, Range> {
        // Same key.
        if (*leaf).key == *key {
            if (*leaf).value.eq(*value) {
                return HAMTNode::with_leaf(leaf);
            }
            return HAMTNode::with_leaf((*this).new_leaf(zone, *key, *value, hash, (*leaf).next));
        }
        // Hash collision or max depth.
        if (*leaf).hash == hash || shift > Self::MAX_SHIFT {
            return HAMTNode::with_leaf(Self::insert_in_collision_list_rec(this, zone, leaf, key, value, hash));
        }
        // Partial hash match. Add a new tree level: we need to push the existing
        // leaf deeper and insert the new key.
        let old_bit = (*leaf).hash.wrapping_shr(shift as u32) as i32 & Self::MASK;
        let new_bit = hash.wrapping_shr(shift as u32) as i32 & Self::MASK;
        // Bits are different, so we will stop in the next level.
        // Just create the branch directly.
        if old_bit != new_bit {
            let new_leaf =
                (*this).new_leaf(zone, *key, *value, hash, std::ptr::null_mut::<HAMTLeaf<*mut ValueNode, Range>>());
            let bitmap: u32 = (1 << old_bit) | (1 << new_bit);
            let branch = (*this).new_branch(zone, bitmap, 2);
            HAMTBranch::<*mut ValueNode, Range>::set_child(
                branch,
                0,
                HAMTNode::<*mut ValueNode, Range>::with_leaf(if old_bit < new_bit { leaf } else { new_leaf }),
            );
            HAMTBranch::<*mut ValueNode, Range>::set_child(
                branch,
                1,
                HAMTNode::<*mut ValueNode, Range>::with_leaf(if old_bit < new_bit { new_leaf } else { leaf }),
            );
            return HAMTNode::with_branch(branch);
        }
        // Bitmaps are the same. Recurse.
        let child = Self::insert_rec(
            this,
            zone,
            HAMTNode::<*mut ValueNode, Range>::with_leaf(leaf),
            key,
            value,
            hash,
            shift + HAMT_BITS,
        );
        let branch = (*this).new_branch(zone, 1 << old_bit, 1);
        HAMTBranch::<*mut ValueNode, Range>::set_child(branch, 0, child);
        HAMTNode::with_branch(branch)
    }

    #[inline]
    pub unsafe fn insert_rec(
        this: *const Self,
        zone: *mut Zone,
        node: HAMTNode<*mut ValueNode, Range>,
        key: *const *mut ValueNode,
        value: *const Range,
        hash: usize,
        shift: i32,
    ) -> HAMTNode<*mut ValueNode, Range> {
        if node.is_null() {
            return HAMTNode::with_leaf((*this).new_leaf(
                zone,
                *key,
                *value,
                hash,
                std::ptr::null_mut::<HAMTLeaf<*mut ValueNode, Range>>(),
            ));
        }
        if matches!(node.type_(), HAMTNodeType::Leaf) {
            return Self::insert_in_leaf(this, zone, node.as_leaf(), key, value, hash, shift);
        }
        // Branch case.
        let branch = node.as_branch();
        let bit = hash.wrapping_shr(shift as u32) as i32 & Self::MASK;
        let idx = HAMTBranch::<*mut ValueNode, Range>::get_index(branch, bit);
        if HAMTBranch::<*mut ValueNode, Range>::has_child_in_bit(branch, bit) {
            // Child already exits at this bit.
            let existing_child = HAMTBranch::<*mut ValueNode, Range>::get_child_mut(branch, idx);
            let new_child =
                Self::insert_rec(this, zone, existing_child, key, value, hash, shift.wrapping_add(HAMT_BITS));
            // No change.
            if existing_child.eq(new_child) {
                return HAMTNode::with_branch(branch);
            }
            let copy = (*this).clone_branch(zone, branch);
            HAMTBranch::<*mut ValueNode, Range>::set_child(copy, idx, new_child);
            return HAMTNode::with_branch(copy);
        }
        // New bit. Add a new leaf and insert into a new copy of a branch node.
        let new_child = HAMTNode::<*mut ValueNode, Range>::with_leaf((*this).new_leaf(
            zone,
            *key,
            *value,
            hash,
            std::ptr::null_mut::<HAMTLeaf<*mut ValueNode, Range>>(),
        ));
        let new_map = (*branch).bitmap | (1 << bit);
        let old_count = HAMTBranch::<*mut ValueNode, Range>::size(branch);
        let copy = (*this).new_branch(zone, new_map, old_count.wrapping_add(1));
        let src = &raw mut (*branch).children as *mut HAMTNode<*mut ValueNode, Range>;
        let dst = &raw mut (*copy).children as *mut HAMTNode<*mut ValueNode, Range>;
        // Memcpy split around idx.
        if idx > 0 {
            rt::memcpy(
                dst as *mut rt::c_void,
                src as *const rt::c_void,
                idx as usize * size_of::<HAMTNode<*mut ValueNode, Range>>(),
            );
        }
        *dst.offset(idx as isize) = new_child;
        if idx < old_count {
            rt::memcpy(
                dst.offset(idx as isize).add(1) as *mut rt::c_void,
                src.offset(idx as isize) as *const rt::c_void,
                (old_count.wrapping_sub(idx) as usize).wrapping_mul(size_of::<HAMTNode<*mut ValueNode, Range>>()),
            );
        }
        HAMTNode::with_branch(copy)
    }

    #[inline]
    pub unsafe fn find_helper(
        self,
        mut node: HAMTNode<*mut ValueNode, Range>,
        key: *const *mut ValueNode,
        hash: usize,
        mut shift: i32,
    ) -> *const Range {
        while !node.is_null() {
            if matches!(node.type_(), HAMTNodeType::Leaf) {
                return self.find_in_collision_list(node.as_leaf(), *key);
            }
            let branch = node.as_branch() as *const HAMTBranch<*mut ValueNode, Range>;
            let bit = hash.wrapping_shr(shift as u32) as i32 & Self::MASK;
            if !HAMTBranch::<*mut ValueNode, Range>::has_child_in_bit(branch, bit) {
                return std::ptr::null::<Range>();
            }
            let idx = HAMTBranch::<*mut ValueNode, Range>::get_index(branch, bit);
            node = HAMTBranch::<*mut ValueNode, Range>::get_child(branch, idx);
            shift = shift.wrapping_add(HAMT_BITS);
        }
        std::ptr::null::<Range>()
    }

    #[inline]
    pub unsafe fn find_in_collision_list(
        self,
        list: *mut HAMTLeaf<*mut ValueNode, Range>,
        key: *mut ValueNode,
    ) -> *mut Range {
        let mut cur = list;
        while !cur.is_null() {
            if (*cur).key == key {
                return &raw mut (*cur).value;
            }
            cur = (*cur).next;
        }
        std::ptr::null_mut::<Range>()
    }

    #[inline]
    pub unsafe fn merge_into_rec_intersect(
        this: *const Self,
        zone: *mut Zone,
        a: HAMTNode<*mut ValueNode, Range>,
        b: HAMTNode<*mut ValueNode, Range>,
        shift: i32,
        f: *mut NodeRangesJoinClosure,
    ) -> HAMTNode<*mut ValueNode, Range> {
        if a.eq(b) {
            // Always return the left side!
            return a;
        }
        if a.is_null() || b.is_null() {
            return if MergeMode::Intersect == MergeMode::LeftJoin {
                a
            } else {
                HAMTNode::<*mut ValueNode, Range>::new()
            };
        }
        if matches!(a.type_(), HAMTNodeType::Leaf) && matches!(b.type_(), HAMTNodeType::Leaf) {
            return HAMTNode::with_leaf(Self::merge_collision_lists::<{ MergeMode::Intersect as i32 }>(
                this,
                zone,
                a.as_leaf(),
                b.as_leaf(),
                f,
            ));
        }
        if matches!(a.type_(), HAMTNodeType::Leaf) {
            return HAMTNode::with_leaf(Self::merge_into_leaf::<{ MergeMode::Intersect as i32 }>(
                this,
                zone,
                a.as_leaf(),
                b.as_branch(),
                shift,
                f,
            ));
        }
        if matches!(b.type_(), HAMTNodeType::Leaf) {
            return Self::merge_into_branch::<*mut NodeRangesJoinClosure, { Self::MASK }>(
                this,
                zone,
                a.as_branch(),
                b.as_leaf(),
                shift,
                f,
            );
        }
        // Both are Branches.
        let br_a = a.as_branch();
        let br_b = b.as_branch();
        let shared_bits = (*br_a).bitmap & (*br_b).bitmap;
        {
            rt::local!(new_children, [HAMTNode<*mut ValueNode, Range>; Self::WIDTH as usize]);
            rt::construct_array(new_children as *mut HAMTNode<*mut ValueNode, Range>, rt::len(new_children), |e_1| {
                *e_1 = HAMTNode::<*mut ValueNode, Range>::new()
            });
            let mut new_bitmap: u32 = 0;
            let mut new_count: i32 = 0;
            let mut same_as_a = shared_bits == (*br_a).bitmap;
            let mut same_as_b = shared_bits == (*br_b).bitmap;
            let mut bits = shared_bits;
            while bits != 0 {
                let bit = countr_zero::<u32>(bits);
                let child_a = HAMTBranch::<*mut ValueNode, Range>::get_child_mut(
                    br_a,
                    HAMTBranch::<*mut ValueNode, Range>::get_index(br_a, bit),
                );
                let child_b = HAMTBranch::<*mut ValueNode, Range>::get_child_mut(
                    br_b,
                    HAMTBranch::<*mut ValueNode, Range>::get_index(br_b, bit),
                );
                let child =
                    Self::merge_into_rec_intersect(this, zone, child_a, child_b, shift.wrapping_add(HAMT_BITS), f);
                same_as_a &= child.eq(child_a);
                same_as_b &= child.eq(child_b);
                if !child.is_null() {
                    new_bitmap |= 1u32.wrapping_shl(bit as u32);
                    *(new_children as *mut HAMTNode<*mut ValueNode, Range>).offset(new_count as isize) = child;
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
                && matches!((*new_children)[0].type_(), HAMTNodeType::Leaf)
                && Self::has_single_hash((*new_children)[0].as_leaf())
            {
                return (*new_children)[0];
            }
            let res = (*this).new_branch(zone, new_bitmap, new_count);
            rt::memcpy(
                &raw mut (*res).children as *mut rt::c_void,
                new_children as *const rt::c_void,
                (new_count as usize).wrapping_mul(size_of::<HAMTNode<*mut ValueNode, Range>>()),
            );
            HAMTNode::<*mut ValueNode, Range>::with_branch(res)
        }
    }

    #[inline]
    pub unsafe fn merge_into_rec_left_join(
        this: *const Self,
        zone: *mut Zone,
        a: HAMTNode<*mut ValueNode, Range>,
        b: HAMTNode<*mut ValueNode, Range>,
        shift: i32,
        f: *mut NodeRangesJoinClosure,
    ) -> HAMTNode<*mut ValueNode, Range> {
        if a.eq(b) {
            // Always return the left side!
            return a;
        }
        if a.is_null() || b.is_null() {
            return if MergeMode::LeftJoin == MergeMode::LeftJoin {
                a
            } else {
                HAMTNode::<*mut ValueNode, Range>::new()
            };
        }
        if matches!(a.type_(), HAMTNodeType::Leaf) && matches!(b.type_(), HAMTNodeType::Leaf) {
            return HAMTNode::with_leaf(Self::merge_collision_lists::<{ MergeMode::LeftJoin as i32 }>(
                this,
                zone,
                a.as_leaf(),
                b.as_leaf(),
                f,
            ));
        }
        if matches!(a.type_(), HAMTNodeType::Leaf) {
            return HAMTNode::with_leaf(Self::merge_into_leaf::<{ MergeMode::LeftJoin as i32 }>(
                this,
                zone,
                a.as_leaf(),
                b.as_branch(),
                shift,
                f,
            ));
        }
        if matches!(b.type_(), HAMTNodeType::Leaf) {
            return Self::merge_into_branch_left_join::<*mut NodeRangesJoinClosure, { Self::MASK }>(
                this,
                zone,
                a.as_branch(),
                b.as_leaf(),
                shift,
                f,
            );
        }
        // Both are Branches.
        let br_a = a.as_branch();
        let br_b = b.as_branch();
        let shared_bits = (*br_a).bitmap & (*br_b).bitmap;
        let mut res: *mut HAMTBranch<*mut ValueNode, Range> = std::ptr::null_mut::<HAMTBranch<*mut ValueNode, Range>>();
        let mut bits = shared_bits;
        while bits != 0 {
            'next: {
                let bit = countr_zero::<u32>(bits);
                let idx = HAMTBranch::<*mut ValueNode, Range>::get_index(br_a, bit);
                let old_child = HAMTBranch::<*mut ValueNode, Range>::get_child_mut(br_a, idx);
                let child = Self::merge_into_rec_left_join(
                    this,
                    zone,
                    old_child,
                    HAMTBranch::<*mut ValueNode, Range>::get_child_mut(
                        br_b,
                        HAMTBranch::<*mut ValueNode, Range>::get_index(br_b, bit),
                    ),
                    shift.wrapping_add(HAMT_BITS),
                    f,
                );
                if child.eq(old_child) {
                    break 'next;
                }
                if res.is_null() {
                    res = (*this).clone_branch(zone, br_a);
                }
                HAMTBranch::<*mut ValueNode, Range>::set_child(res, idx, child);
            }
            bits &= bits.wrapping_sub(1);
        }
        if res.is_null() { a } else { HAMTNode::<*mut ValueNode, Range>::with_branch(res) }
    }
}

/// Each level uses 5 bits from the hash.
pub const HAMT_BITS: i32 = 5;

impl MergeMode {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn merge_mode(number: i32) -> Self {
        if !matches!(number, 0..=1) {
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
    pub unsafe fn merge_collision_lists_test_body_closure<T: Copy, const MODE: i32>(
        this: *const Self,
        zone: *mut Zone,
        list1: *mut HAMTLeaf<i32, i32>,
        list2: *mut HAMTLeaf<i32, i32>,
        f: *mut T,
    ) -> *mut HAMTLeaf<i32, i32>
    where
        T: Call,
    {
        if list1.is_null() {
            return std::ptr::null_mut::<HAMTLeaf<i32, i32>>();
        }
        let new_next = Self::merge_collision_lists_test_body_closure::<T, MODE>(this, zone, (*list1).next, list2, f);
        let value = (*this).find_in_collision_list(list2, (*list1).key);
        if MODE == MergeMode::Intersect as i32 && value.is_null() {
            return new_next;
        }
        let merged: i32 = if !value.is_null() { <T as Call>::call(f, (*list1).value, *value) } else { (*list1).value };
        if new_next == (*list1).next && merged == (*list1).value {
            return list1;
        }
        (*this).new_leaf(zone, (*list1).key, merged, (*list1).hash, new_next)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn merge_collision_lists_fn<const MODE: i32>(
        this: *const Self,
        zone: *mut Zone,
        list1: *mut HAMTLeaf<i32, i32>,
        list2: *mut HAMTLeaf<i32, i32>,
        f: Option<unsafe fn(i32, i32) -> i32>,
    ) -> *mut HAMTLeaf<i32, i32> {
        if list1.is_null() {
            return std::ptr::null_mut::<HAMTLeaf<i32, i32>>();
        }
        let new_next = Self::merge_collision_lists_fn::<MODE>(this, zone, (*list1).next, list2, f);
        let value = (*this).find_in_collision_list(list2, (*list1).key);
        if MODE == MergeMode::Intersect as i32 && value.is_null() {
            return new_next;
        }
        let merged: i32 = if !value.is_null() { rt::known(f)((*list1).value, *value) } else { (*list1).value };
        if new_next == (*list1).next && merged == (*list1).value {
            return list1;
        }
        (*this).new_leaf(zone, (*list1).key, merged, (*list1).hash, new_next)
    }

    /// Merges the entries of branch into the collision chain list. Leaves are
    /// reused unless their value changes.
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn merge_into_leaf_test_body_closure<T: Copy, const MODE: i32>(
        this: *const Self,
        zone: *mut Zone,
        list: *mut HAMTLeaf<i32, i32>,
        branch: *mut HAMTBranch<i32, i32>,
        shift: i32,
        f: *mut T,
    ) -> *mut HAMTLeaf<i32, i32>
    where
        T: Call,
    {
        if list.is_null() {
            return std::ptr::null_mut::<HAMTLeaf<i32, i32>>();
        }
        let new_next = Self::merge_into_leaf_test_body_closure::<T, MODE>(this, zone, (*list).next, branch, shift, f);
        let value =
            (*this).find_helper(HAMTNode::<i32, i32>::with_branch(branch), &raw const (*list).key, (*list).hash, shift);
        if MODE == MergeMode::Intersect as i32 && value.is_null() {
            return new_next;
        }
        let merged: i32 = if !value.is_null() { <T as Call>::call(f, (*list).value, *value) } else { (*list).value };
        if new_next == (*list).next && merged == (*list).value {
            return list;
        }
        (*this).new_leaf(zone, (*list).key, merged, (*list).hash, new_next)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn merge_into_leaf_fn<const MODE: i32>(
        this: *const Self,
        zone: *mut Zone,
        list: *mut HAMTLeaf<i32, i32>,
        branch: *mut HAMTBranch<i32, i32>,
        shift: i32,
        f: Option<unsafe fn(i32, i32) -> i32>,
    ) -> *mut HAMTLeaf<i32, i32> {
        if list.is_null() {
            return std::ptr::null_mut::<HAMTLeaf<i32, i32>>();
        }
        let new_next = Self::merge_into_leaf_fn::<MODE>(this, zone, (*list).next, branch, shift, f);
        let value =
            (*this).find_helper(HAMTNode::<i32, i32>::with_branch(branch), &raw const (*list).key, (*list).hash, shift);
        if MODE == MergeMode::Intersect as i32 && value.is_null() {
            return new_next;
        }
        let merged: i32 = if !value.is_null() { rt::known(f)((*list).value, *value) } else { (*list).value };
        if new_next == (*list).next && merged == (*list).value {
            return list;
        }
        (*this).new_leaf(zone, (*list).key, merged, (*list).hash, new_next)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn merge_into_rec<Func: Copy>(
        this: *const Self,
        zone: *mut Zone,
        a: HAMTNode<i32, i32>,
        b: HAMTNode<i32, i32>,
        shift: i32,
        f: Func,
    ) -> HAMTNode<i32, i32>
    where
        Self: MergeCollisionLists<Func, { MergeMode::Intersect as i32 }>
            + MergeIntoLeaf<Func, { MergeMode::Intersect as i32 }>,
    {
        if a.eq(b) {
            // Always return the left side!
            return a;
        }
        if a.is_null() || b.is_null() {
            return if MergeMode::Intersect == MergeMode::LeftJoin { a } else { HAMTNode::<i32, i32>::new() };
        }
        if matches!(a.type_(), HAMTNodeType::Leaf) && matches!(b.type_(), HAMTNodeType::Leaf) {
            return HAMTNode::with_leaf(
                <Self as MergeCollisionLists<Func, { MergeMode::Intersect as i32 }>>::merge_collision_lists(
                    this,
                    zone,
                    a.as_leaf(),
                    b.as_leaf(),
                    f,
                ),
            );
        }
        if matches!(a.type_(), HAMTNodeType::Leaf) {
            return HAMTNode::with_leaf(
                <Self as MergeIntoLeaf<Func, { MergeMode::Intersect as i32 }>>::merge_into_leaf(
                    this,
                    zone,
                    a.as_leaf(),
                    b.as_branch(),
                    shift,
                    f,
                ),
            );
        }
        if matches!(b.type_(), HAMTNodeType::Leaf) {
            return Self::merge_into_branch::<Func, { HAMT::<i32, i32>::MASK }>(
                this,
                zone,
                a.as_branch(),
                b.as_leaf(),
                shift,
                f,
            );
        }
        // Both are Branches.
        let br_a = a.as_branch();
        let br_b = b.as_branch();
        let shared_bits = (*br_a).bitmap & (*br_b).bitmap;
        {
            rt::local!(new_children, [HAMTNode<i32, i32>; HAMT::<i32, i32>::WIDTH as usize]);
            rt::construct_array(new_children as *mut HAMTNode<i32, i32>, rt::len(new_children), |e_1| {
                *e_1 = HAMTNode::<i32, i32>::new()
            });
            let mut new_bitmap: u32 = 0;
            let mut new_count: i32 = 0;
            let mut same_as_a = shared_bits == (*br_a).bitmap;
            let mut same_as_b = shared_bits == (*br_b).bitmap;
            let mut bits = shared_bits;
            while bits != 0 {
                let bit = countr_zero::<u32>(bits);
                let child_a = HAMTBranch::<i32, i32>::get_child_mut(br_a, HAMTBranch::<i32, i32>::get_index(br_a, bit));
                let child_b = HAMTBranch::<i32, i32>::get_child_mut(br_b, HAMTBranch::<i32, i32>::get_index(br_b, bit));
                let child =
                    Self::merge_into_rec::<Func>(this, zone, child_a, child_b, shift.wrapping_add(HAMT_BITS), f);
                same_as_a &= child.eq(child_a);
                same_as_b &= child.eq(child_b);
                if !child.is_null() {
                    new_bitmap |= 1u32.wrapping_shl(bit as u32);
                    *(new_children as *mut HAMTNode<i32, i32>).offset(new_count as isize) = child;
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
                && matches!((*new_children)[0].type_(), HAMTNodeType::Leaf)
                && Self::has_single_hash((*new_children)[0].as_leaf())
            {
                return (*new_children)[0];
            }
            let res = (*this).new_branch(zone, new_bitmap, new_count);
            rt::memcpy(
                &raw mut (*res).children as *mut rt::c_void,
                new_children as *const rt::c_void,
                (new_count as usize).wrapping_mul(size_of::<HAMTNode<i32, i32>>()),
            );
            HAMTNode::<i32, i32>::with_branch(res)
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn merge_into_rec_left_join<Func: Copy>(
        this: *const Self,
        zone: *mut Zone,
        a: HAMTNode<i32, i32>,
        b: HAMTNode<i32, i32>,
        shift: i32,
        f: Func,
    ) -> HAMTNode<i32, i32>
    where
        Self: MergeCollisionLists<Func, { MergeMode::LeftJoin as i32 }>
            + MergeIntoLeaf<Func, { MergeMode::LeftJoin as i32 }>,
    {
        if a.eq(b) {
            // Always return the left side!
            return a;
        }
        if a.is_null() || b.is_null() {
            return if MergeMode::LeftJoin == MergeMode::LeftJoin { a } else { HAMTNode::<i32, i32>::new() };
        }
        if matches!(a.type_(), HAMTNodeType::Leaf) && matches!(b.type_(), HAMTNodeType::Leaf) {
            return HAMTNode::with_leaf(
                <Self as MergeCollisionLists<Func, { MergeMode::LeftJoin as i32 }>>::merge_collision_lists(
                    this,
                    zone,
                    a.as_leaf(),
                    b.as_leaf(),
                    f,
                ),
            );
        }
        if matches!(a.type_(), HAMTNodeType::Leaf) {
            return HAMTNode::with_leaf(
                <Self as MergeIntoLeaf<Func, { MergeMode::LeftJoin as i32 }>>::merge_into_leaf(
                    this,
                    zone,
                    a.as_leaf(),
                    b.as_branch(),
                    shift,
                    f,
                ),
            );
        }
        if matches!(b.type_(), HAMTNodeType::Leaf) {
            return Self::merge_into_branch_left_join::<Func, { HAMT::<i32, i32>::MASK }>(
                this,
                zone,
                a.as_branch(),
                b.as_leaf(),
                shift,
                f,
            );
        }
        // Both are Branches.
        let br_a = a.as_branch();
        let br_b = b.as_branch();
        let shared_bits = (*br_a).bitmap & (*br_b).bitmap;
        let mut res: *mut HAMTBranch<i32, i32> = std::ptr::null_mut::<HAMTBranch<i32, i32>>();
        let mut bits = shared_bits;
        while bits != 0 {
            'next: {
                let bit = countr_zero::<u32>(bits);
                let idx = HAMTBranch::<i32, i32>::get_index(br_a, bit);
                let old_child = HAMTBranch::<i32, i32>::get_child_mut(br_a, idx);
                let child = Self::merge_into_rec_left_join::<Func>(
                    this,
                    zone,
                    old_child,
                    HAMTBranch::<i32, i32>::get_child_mut(br_b, HAMTBranch::<i32, i32>::get_index(br_b, bit)),
                    shift.wrapping_add(HAMT_BITS),
                    f,
                );
                if child.eq(old_child) {
                    break 'next;
                }
                if res.is_null() {
                    res = (*this).clone_branch(zone, br_a);
                }
                HAMTBranch::<i32, i32>::set_child(res, idx, child);
            }
            bits &= bits.wrapping_sub(1);
        }
        if res.is_null() { a } else { HAMTNode::<i32, i32>::with_branch(res) }
    }
}

impl HAMT<*mut ValueNode, Range> {
    #[inline]
    pub unsafe fn merge_collision_lists<const MODE: i32>(
        this: *const Self,
        zone: *mut Zone,
        list1: *mut HAMTLeaf<*mut ValueNode, Range>,
        list2: *mut HAMTLeaf<*mut ValueNode, Range>,
        f: *mut NodeRangesJoinClosure,
    ) -> *mut HAMTLeaf<*mut ValueNode, Range> {
        if list1.is_null() {
            return std::ptr::null_mut::<HAMTLeaf<*mut ValueNode, Range>>();
        }
        let new_next = Self::merge_collision_lists::<MODE>(this, zone, (*list1).next, list2, f);
        let value = (*this).find_in_collision_list(list2, (*list1).key);
        if MODE == MergeMode::Intersect as i32 && value.is_null() {
            return new_next;
        }
        let merged: Range =
            if !value.is_null() { NodeRangesJoinClosure::call(f, (*list1).value, *value) } else { (*list1).value };
        if new_next == (*list1).next && merged.eq((*list1).value) {
            return list1;
        }
        (*this).new_leaf(zone, (*list1).key, merged, (*list1).hash, new_next)
    }

    #[inline]
    pub unsafe fn merge_into_leaf<const MODE: i32>(
        this: *const Self,
        zone: *mut Zone,
        list: *mut HAMTLeaf<*mut ValueNode, Range>,
        branch: *mut HAMTBranch<*mut ValueNode, Range>,
        shift: i32,
        f: *mut NodeRangesJoinClosure,
    ) -> *mut HAMTLeaf<*mut ValueNode, Range> {
        if list.is_null() {
            return std::ptr::null_mut::<HAMTLeaf<*mut ValueNode, Range>>();
        }
        let new_next = Self::merge_into_leaf::<MODE>(this, zone, (*list).next, branch, shift, f);
        let value = (*this).find_helper(
            HAMTNode::<*mut ValueNode, Range>::with_branch(branch),
            &raw const (*list).key,
            (*list).hash,
            shift,
        );
        if MODE == MergeMode::Intersect as i32 && value.is_null() {
            return new_next;
        }
        let merged: Range =
            if !value.is_null() { NodeRangesJoinClosure::call(f, (*list).value, *value) } else { (*list).value };
        if new_next == (*list).next && merged.eq((*list).value) {
            return list;
        }
        (*this).new_leaf(zone, (*list).key, merged, (*list).hash, new_next)
    }
}

impl<Key: Copy, Value: Copy> New for HAMT<Key, Value> {
    #[inline(always)]
    unsafe fn new() -> Self { HAMT::<Key, Value>::new() }
}

impl<Key: Copy, Value: Copy> Eq_2 for HAMTIterator<Key, Value> {
    #[inline(always)]
    unsafe fn eq(this: *const Self, other: *const Self) -> bool { HAMTIterator::<Key, Value>::eq(this, other) }
}

pub trait Push<Key, Value>: Sized {
    unsafe fn push(this: *mut Self, node: HAMTNode<Key, Value>);
}

#[cfg(feature = "unittests")]
impl Push<i32, i32> for HAMTIterator<i32, i32> {
    #[inline(always)]
    unsafe fn push(this: *mut Self, node: HAMTNode<i32, i32>) { HAMTIterator::<i32, i32>::push(this, node) }
}

impl Push<*mut ValueNode, Range> for HAMTIterator<*mut ValueNode, Range> {
    #[inline(always)]
    unsafe fn push(this: *mut Self, node: HAMTNode<*mut ValueNode, Range>) {
        HAMTIterator::<*mut ValueNode, Range>::push(this, node)
    }
}

pub trait MergeCollisionLists<Func, const MODE: i32>: Sized {
    unsafe fn merge_collision_lists(
        this: *const HAMT<i32, i32>,
        zone: *mut Zone,
        list1: *mut HAMTLeaf<i32, i32>,
        list2: *mut HAMTLeaf<i32, i32>,
        f: Func,
    ) -> *mut HAMTLeaf<i32, i32>;
}

#[cfg(feature = "unittests")]
impl<T: Copy, const MODE: i32> MergeCollisionLists<*mut T, MODE> for HAMT<i32, i32>
where
    T: Call,
{
    #[inline(always)]
    unsafe fn merge_collision_lists(
        this: *const Self,
        zone: *mut Zone,
        list1: *mut HAMTLeaf<i32, i32>,
        list2: *mut HAMTLeaf<i32, i32>,
        f: *mut T,
    ) -> *mut HAMTLeaf<i32, i32> {
        HAMT::<i32, i32>::merge_collision_lists_test_body_closure::<T, MODE>(this, zone, list1, list2, f)
    }
}

#[cfg(feature = "unittests")]
impl<const MODE: i32> MergeCollisionLists<Option<unsafe fn(i32, i32) -> i32>, MODE> for HAMT<i32, i32> {
    #[inline(always)]
    unsafe fn merge_collision_lists(
        this: *const Self,
        zone: *mut Zone,
        list1: *mut HAMTLeaf<i32, i32>,
        list2: *mut HAMTLeaf<i32, i32>,
        f: Option<unsafe fn(i32, i32) -> i32>,
    ) -> *mut HAMTLeaf<i32, i32> {
        HAMT::<i32, i32>::merge_collision_lists_fn::<MODE>(this, zone, list1, list2, f)
    }
}

pub trait MergeIntoLeaf<Func, const MODE: i32>: Sized {
    unsafe fn merge_into_leaf(
        this: *const HAMT<i32, i32>,
        zone: *mut Zone,
        list: *mut HAMTLeaf<i32, i32>,
        branch: *mut HAMTBranch<i32, i32>,
        shift: i32,
        f: Func,
    ) -> *mut HAMTLeaf<i32, i32>;
}

#[cfg(feature = "unittests")]
impl<T: Copy, const MODE: i32> MergeIntoLeaf<*mut T, MODE> for HAMT<i32, i32>
where
    T: Call,
{
    #[inline(always)]
    unsafe fn merge_into_leaf(
        this: *const Self,
        zone: *mut Zone,
        list: *mut HAMTLeaf<i32, i32>,
        branch: *mut HAMTBranch<i32, i32>,
        shift: i32,
        f: *mut T,
    ) -> *mut HAMTLeaf<i32, i32> {
        HAMT::<i32, i32>::merge_into_leaf_test_body_closure::<T, MODE>(this, zone, list, branch, shift, f)
    }
}

#[cfg(feature = "unittests")]
impl<const MODE: i32> MergeIntoLeaf<Option<unsafe fn(i32, i32) -> i32>, MODE> for HAMT<i32, i32> {
    #[inline(always)]
    unsafe fn merge_into_leaf(
        this: *const Self,
        zone: *mut Zone,
        list: *mut HAMTLeaf<i32, i32>,
        branch: *mut HAMTBranch<i32, i32>,
        shift: i32,
        f: Option<unsafe fn(i32, i32) -> i32>,
    ) -> *mut HAMTLeaf<i32, i32> {
        HAMT::<i32, i32>::merge_into_leaf_fn::<MODE>(this, zone, list, branch, shift, f)
    }
}

pub trait MergeIntoRec<Key, Value, Func>: Sized {
    unsafe fn merge_into_rec(
        this: *const Self,
        zone: *mut Zone,
        a: HAMTNode<Key, Value>,
        b: HAMTNode<Key, Value>,
        shift: i32,
        f: Func,
    ) -> HAMTNode<Key, Value>;
}

pub trait MergeIntoRec_2<Key, Value, Func>: Sized {
    unsafe fn merge_into_rec(
        this: *const Self,
        zone: *mut Zone,
        a: HAMTNode<Key, Value>,
        b: HAMTNode<Key, Value>,
        shift: i32,
        f: Func,
    ) -> HAMTNode<Key, Value>;
}

#[cfg(feature = "unittests")]
impl<Func: Copy> MergeIntoRec<i32, i32, Func> for HAMT<i32, i32>
where
    Self: MergeCollisionLists<Func, { MergeMode::Intersect as i32 }>
        + MergeIntoLeaf<Func, { MergeMode::Intersect as i32 }>,
{
    #[inline(always)]
    unsafe fn merge_into_rec(
        this: *const Self,
        zone: *mut Zone,
        a: HAMTNode<i32, i32>,
        b: HAMTNode<i32, i32>,
        shift: i32,
        f: Func,
    ) -> HAMTNode<i32, i32> {
        HAMT::<i32, i32>::merge_into_rec::<Func>(this, zone, a, b, shift, f)
    }
}

#[cfg(feature = "unittests")]
impl<Func: Copy> MergeIntoRec_2<i32, i32, Func> for HAMT<i32, i32>
where
    Self:
        MergeCollisionLists<Func, { MergeMode::LeftJoin as i32 }> + MergeIntoLeaf<Func, { MergeMode::LeftJoin as i32 }>,
{
    #[inline(always)]
    unsafe fn merge_into_rec(
        this: *const Self,
        zone: *mut Zone,
        a: HAMTNode<i32, i32>,
        b: HAMTNode<i32, i32>,
        shift: i32,
        f: Func,
    ) -> HAMTNode<i32, i32> {
        HAMT::<i32, i32>::merge_into_rec_left_join::<Func>(this, zone, a, b, shift, f)
    }
}

impl MergeIntoRec<*mut ValueNode, Range, *mut NodeRangesJoinClosure> for HAMT<*mut ValueNode, Range> {
    #[inline(always)]
    unsafe fn merge_into_rec(
        this: *const Self,
        zone: *mut Zone,
        a: HAMTNode<*mut ValueNode, Range>,
        b: HAMTNode<*mut ValueNode, Range>,
        shift: i32,
        f: *mut NodeRangesJoinClosure,
    ) -> HAMTNode<*mut ValueNode, Range> {
        HAMT::<*mut ValueNode, Range>::merge_into_rec_intersect(this, zone, a, b, shift, f)
    }
}

impl MergeIntoRec_2<*mut ValueNode, Range, *mut NodeRangesJoinClosure> for HAMT<*mut ValueNode, Range> {
    #[inline(always)]
    unsafe fn merge_into_rec(
        this: *const Self,
        zone: *mut Zone,
        a: HAMTNode<*mut ValueNode, Range>,
        b: HAMTNode<*mut ValueNode, Range>,
        shift: i32,
        f: *mut NodeRangesJoinClosure,
    ) -> HAMTNode<*mut ValueNode, Range> {
        HAMT::<*mut ValueNode, Range>::merge_into_rec_left_join(this, zone, a, b, shift, f)
    }
}
