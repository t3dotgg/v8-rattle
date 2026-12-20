// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/persistent-map.h

use crate::lib::__utility::pair::pair_i32_i32;
use crate::src::base::logging::V8_Fatal;
use crate::src::copies::base::hashing::hash_i32;
use crate::src::copies::lib::__utility::pair::pair_i32_u32;
use crate::src::copies::lib::map::{
    __map_const_iterator_7d36, map_i32_i32_less_i32_9142, op_eq___map_const_iterator_7d36_ref,
    op_ne___map_const_iterator_7d36_ref,
};
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneMap_i32_i32;
use crate::test_::common::copies::lib::map::{__map_const_iterator_5f6e, op_ne___map_const_iterator_5f6e_ref};
use crate::test_::unittests::compiler::persistent_unittest::PersistentMapTest_Zip_Test_TestBody_bad_hash;
use crate::test_::unittests::copies::lib::array::{
    __Cr_array_const_FocusedTree_ptr_32_c08e1, __Cr_array_const_FocusedTree_ptr_32_e5f52,
};
use crate::test_::unittests::copies::lib::map::{map_i32_u32_less_i32_e5b8, op_eq___map_const_iterator_5f6e_ref};
use crate::test_::unittests::copies::lib::tuple::{
    make_tuple_i32_ref_u32_ref_u32, make_tuple_i32_ref_u32_ref_u32_ref, tuple_i32_u32_u32,
};
use crate::test_::unittests::copies::src::zone::zone_containers::ZoneMap_i32_u32;
use std::mem::offset_of;

// A fast and possibly incomplete equality check. If it returns false, the
// values are certainly not equal, otherwise we do not know. The template is
// intended to be specialized for types with expensive equality checks.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct may_be_unequal_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct may_be_unequal_u32 {
    pub _empty: u8,
}

impl may_be_unequal_i32 {
    #[inline]
    pub unsafe fn call(this: *mut Self, a: i32, b: i32) -> bool { a != b }
}

impl may_be_unequal_u32 {
    #[inline]
    pub unsafe fn call(this: *mut Self, a: u32, b: u32) -> bool { a != b }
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
pub struct PersistentMap_i32_i32 {
    pub tree_: *const PersistentMap_i32_i32_FocusedTree,
    pub def_value_: i32,
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentMap_i32_u32_bad_hash {
    pub tree_: *const PersistentMap_i32_u32_bad_hash_FocusedTree,
    pub def_value_: u32,
    pub zone_: *mut Zone,
}

impl PersistentMap_i32_i32 {
    pub const kHashBits: usize = 32;
}

impl PersistentMap_i32_u32_bad_hash {
    pub const kHashBits: usize = 32;
}

pub type PersistentMap_i32_i32_Bit = i32;
impl PersistentMap_i32_i32 {
    pub const kLeft: PersistentMap_i32_i32_Bit = 0;
    pub const kRight: PersistentMap_i32_i32_Bit = 1;
}

pub type PersistentMap_i32_u32_bad_hash_Bit = i32;
impl PersistentMap_i32_u32_bad_hash {
    pub const kLeft: PersistentMap_i32_u32_bad_hash_Bit = 0;
    pub const kRight: PersistentMap_i32_u32_bad_hash_Bit = 1;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentMap_i32_i32_KeyValue {
    pub base: pair_i32_i32,
}

impl PersistentMap_i32_i32_KeyValue {
    #[inline]
    pub unsafe fn new(p1: i32, p2: i32) -> Self { Self { base: pair_i32_i32::new_i32_i32_0(p1, p2) } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentMap_i32_u32_bad_hash_KeyValue {
    pub base: pair_i32_u32,
}

impl PersistentMap_i32_u32_bad_hash_KeyValue {
    #[inline]
    pub unsafe fn new(p1: i32, p2: u32) -> Self { Self { base: pair_i32_u32::new_i32_u32_0(p1, p2) } }
}

impl PersistentMap_i32_i32_KeyValue {
    #[inline]
    pub unsafe fn key(this: *const Self) -> *const i32 { &raw const (*this).base.first }
}

impl PersistentMap_i32_u32_bad_hash_KeyValue {
    #[inline]
    pub unsafe fn key(this: *const Self) -> *const i32 { &raw const (*this).base.first }
}

impl PersistentMap_i32_i32_KeyValue {
    #[inline]
    pub unsafe fn value(this: *const Self) -> *const i32 { &raw const (*this).base.second }
}

impl PersistentMap_i32_u32_bad_hash_KeyValue {
    #[inline]
    pub unsafe fn value(this: *const Self) -> *const u32 { &raw const (*this).base.second }
}

impl PersistentMap_i32_i32 {
    #[inline]
    pub unsafe fn Get(this: *const Self, key: *const i32) -> *const i32 {
        let key_hash = PersistentMap_i32_i32_HashValue::new(rt::zeroed!(hash_i32).call(*key));
        let tree = Self::FindHash(this, key_hash);
        Self::GetFocusedValue(this, tree, key)
    }
}

impl PersistentMap_i32_u32_bad_hash {
    #[inline]
    pub unsafe fn Get(this: *const Self, key: *const i32) -> *const u32 {
        let key_hash =
            PersistentMap_i32_u32_bad_hash_HashValue::new(PersistentMapTest_Zip_Test_TestBody_bad_hash::call(
                &mut rt::zeroed!(PersistentMapTest_Zip_Test_TestBody_bad_hash),
                *key as u32,
            ));
        let tree = Self::FindHash(this, key_hash);
        Self::GetFocusedValue(this, tree, key)
    }
}

impl PersistentMap_i32_i32 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> PersistentMap_i32_i32_iterator {
        if (*this).tree_.is_null() {
            return Self::end(this);
        }
        PersistentMap_i32_i32_iterator::begin((*this).tree_, (*this).def_value_)
    }
}

impl PersistentMap_i32_u32_bad_hash {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> PersistentMap_i32_u32_bad_hash_iterator {
        if (*this).tree_.is_null() {
            return Self::end(this);
        }
        PersistentMap_i32_u32_bad_hash_iterator::begin((*this).tree_, (*this).def_value_)
    }
}

impl PersistentMap_i32_i32 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> PersistentMap_i32_i32_iterator {
        PersistentMap_i32_i32_iterator::end((*this).def_value_)
    }
}

impl PersistentMap_i32_u32_bad_hash {
    #[inline]
    pub unsafe fn end(this: *const Self) -> PersistentMap_i32_u32_bad_hash_iterator {
        PersistentMap_i32_u32_bad_hash_iterator::end((*this).def_value_)
    }
}

// An iterable to iterate over the two maps in lockstep.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentMap_i32_u32_bad_hash_ZipIterable {
    pub a: PersistentMap_i32_u32_bad_hash,
    pub b: PersistentMap_i32_u32_bad_hash,
}

impl PersistentMap_i32_u32_bad_hash_ZipIterable {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> PersistentMap_i32_u32_bad_hash_double_iterator {
        rt::large!(v_1, PersistentMap_i32_u32_bad_hash_double_iterator);
        PersistentMap_i32_u32_bad_hash_double_iterator::ctor(
            v_1,
            PersistentMap_i32_u32_bad_hash::begin(&raw const (*this).a),
            PersistentMap_i32_u32_bad_hash::begin(&raw const (*this).b),
        );
        *v_1
    }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> PersistentMap_i32_u32_bad_hash_double_iterator {
        rt::large!(v_1, PersistentMap_i32_u32_bad_hash_double_iterator);
        PersistentMap_i32_u32_bad_hash_double_iterator::ctor(
            v_1,
            PersistentMap_i32_u32_bad_hash::end(&raw const (*this).a),
            PersistentMap_i32_u32_bad_hash::end(&raw const (*this).b),
        );
        *v_1
    }
}

impl PersistentMap_i32_u32_bad_hash {
    #[inline]
    pub unsafe fn Zip(this: *const Self, other: *const Self) -> PersistentMap_i32_u32_bad_hash_ZipIterable {
        PersistentMap_i32_u32_bad_hash_ZipIterable { a: *this, b: *other }
    }
}

impl PersistentMap_i32_i32 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone, def_value: i32) -> Self {
        Self::new_FocusedTree_ptr(std::ptr::null::<PersistentMap_i32_i32_FocusedTree>(), zone, def_value)
    }
}

impl PersistentMap_i32_u32_bad_hash {
    #[inline]
    pub unsafe fn new(zone: *mut Zone, def_value: u32) -> Self {
        Self::new_FocusedTree_ptr(std::ptr::null::<PersistentMap_i32_u32_bad_hash_FocusedTree>(), zone, def_value)
    }
}

impl PersistentMap_i32_i32 {
    #[inline]
    pub unsafe fn new_FocusedTree_ptr(
        tree: *const PersistentMap_i32_i32_FocusedTree,
        zone: *mut Zone,
        def_value: i32,
    ) -> Self {
        Self { tree_: tree, def_value_: def_value, zone_: zone }
    }
}

impl PersistentMap_i32_u32_bad_hash {
    #[inline]
    pub unsafe fn new_FocusedTree_ptr(
        tree: *const PersistentMap_i32_u32_bad_hash_FocusedTree,
        zone: *mut Zone,
        def_value: u32,
    ) -> Self {
        Self { tree_: tree, def_value_: def_value, zone_: zone }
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
pub struct PersistentMap_i32_i32_FocusedTree {
    pub key_value: PersistentMap_i32_i32_KeyValue,
    // The depth of the focused path, that is, the number of pointers stored in
    // this structure.
    pub length: i8,
    pub key_hash: PersistentMap_i32_i32_HashValue,
    // Out-of-line storage for hash collisions.
    pub more: *const ZoneMap_i32_i32,
    // {path_array} has to be the last member: To store an array inline, we
    // over-allocate memory for this structure and access memory beyond
    // {path_array}. This corresponds to a flexible array member as defined in
    // C99.
    pub path_array: [*const PersistentMap_i32_i32_FocusedTree; 1],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentMap_i32_u32_bad_hash_FocusedTree {
    pub key_value: PersistentMap_i32_u32_bad_hash_KeyValue,
    // The depth of the focused path, that is, the number of pointers stored in
    // this structure.
    pub length: i8,
    pub key_hash: PersistentMap_i32_u32_bad_hash_HashValue,
    // Out-of-line storage for hash collisions.
    pub more: *const ZoneMap_i32_u32,
    // {path_array} has to be the last member: To store an array inline, we
    // over-allocate memory for this structure and access memory beyond
    // {path_array}. This corresponds to a flexible array member as defined in
    // C99.
    pub path_array: [*const PersistentMap_i32_u32_bad_hash_FocusedTree; 1],
}

impl PersistentMap_i32_i32_FocusedTree {
    #[inline]
    pub unsafe fn path(this: *mut Self, i: i32) -> *mut *const Self {
        ((this as *mut u8).add(offset_of!(Self, path_array)) as *mut *const Self).offset(i as isize)
    }
}

impl PersistentMap_i32_u32_bad_hash_FocusedTree {
    #[inline]
    pub unsafe fn path(this: *mut Self, i: i32) -> *mut *const Self {
        ((this as *mut u8).add(offset_of!(Self, path_array)) as *mut *const Self).offset(i as isize)
    }
}

impl PersistentMap_i32_i32_FocusedTree {
    #[inline]
    pub unsafe fn path_const(this: *const Self, i: i32) -> *const Self {
        *((this as *const u8).add(offset_of!(Self, path_array)) as *const *const Self).offset(i as isize)
    }
}

impl PersistentMap_i32_u32_bad_hash_FocusedTree {
    #[inline]
    pub unsafe fn path_const(this: *const Self, i: i32) -> *const Self {
        *((this as *const u8).add(offset_of!(Self, path_array)) as *const *const Self).offset(i as isize)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentMap_i32_i32_HashValue {
    pub bits_: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentMap_i32_u32_bad_hash_HashValue {
    pub bits_: u32,
}

impl PersistentMap_i32_i32_HashValue {
    #[inline]
    pub unsafe fn new(hash: usize) -> Self { Self { bits_: hash as u32 } }
}

impl PersistentMap_i32_u32_bad_hash_HashValue {
    #[inline]
    pub unsafe fn new(hash: usize) -> Self { Self { bits_: hash as u32 } }
}

impl PersistentMap_i32_i32_HashValue {
    #[inline]
    pub unsafe fn op_index(self, pos: i32) -> PersistentMap_i32_i32_Bit {
        if (self.bits_
            & 1u32.wrapping_shl(PersistentMap_i32_i32::kHashBits.wrapping_sub(pos as usize).wrapping_sub(1) as u32))
            != 0
        {
            PersistentMap_i32_i32::kRight
        } else {
            PersistentMap_i32_i32::kLeft
        }
    }
}

impl PersistentMap_i32_u32_bad_hash_HashValue {
    #[inline]
    pub unsafe fn op_index(self, pos: i32) -> PersistentMap_i32_u32_bad_hash_Bit {
        if (self.bits_
            & 1u32.wrapping_shl(
                PersistentMap_i32_u32_bad_hash::kHashBits.wrapping_sub(pos as usize).wrapping_sub(1) as u32
            ))
            != 0
        {
            PersistentMap_i32_u32_bad_hash::kRight
        } else {
            PersistentMap_i32_u32_bad_hash::kLeft
        }
    }

    #[inline]
    pub unsafe fn op_lt(self, other: Self) -> bool { self.bits_ < other.bits_ }

    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool { self.bits_ == other.bits_ }
}

impl PersistentMap_i32_i32_HashValue {
    #[inline]
    pub unsafe fn op_ne(self, other: Self) -> bool { self.bits_ != other.bits_ }
}

impl PersistentMap_i32_u32_bad_hash_HashValue {
    #[inline]
    pub unsafe fn op_ne(self, other: Self) -> bool { self.bits_ != other.bits_ }
}

impl PersistentMap_i32_i32_HashValue {
    #[inline]
    pub unsafe fn op_xor(self, other: Self) -> Self { Self::new((self.bits_ ^ other.bits_) as usize) }
}

impl PersistentMap_i32_u32_bad_hash_HashValue {
    #[inline]
    pub unsafe fn op_xor(self, other: Self) -> Self { Self::new((self.bits_ ^ other.bits_) as usize) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentMap_i32_i32_iterator {
    pub level_: i32,
    pub more_iter_: __map_const_iterator_7d36,
    pub current_: *const PersistentMap_i32_i32_FocusedTree,
    pub path_: __Cr_array_const_FocusedTree_ptr_32_e5f52,
    pub def_value_: i32,
}

impl PersistentMap_i32_i32_iterator {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        (*this).level_ = (*p1).level_;
        (*this).more_iter_ = (*p1).more_iter_;
        (*this).current_ = (*p1).current_;
        (*this).path_ = (*p1).path_;
        (*this).def_value_ = (*p1).def_value_;
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentMap_i32_u32_bad_hash_iterator {
    pub level_: i32,
    pub more_iter_: __map_const_iterator_5f6e,
    pub current_: *const PersistentMap_i32_u32_bad_hash_FocusedTree,
    pub path_: __Cr_array_const_FocusedTree_ptr_32_c08e1,
    pub def_value_: u32,
}

impl PersistentMap_i32_u32_bad_hash_iterator {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        (*this).level_ = (*p1).level_;
        (*this).more_iter_ = (*p1).more_iter_;
        (*this).current_ = (*p1).current_;
        (*this).path_ = (*p1).path_;
        (*this).def_value_ = (*p1).def_value_;
        this
    }
}

impl PersistentMap_i32_i32_iterator {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> pair_i32_i32 {
        if !(*(*this).current_).more.is_null() {
            pair_i32_i32::new_const_i32_i32_0(*__map_const_iterator_7d36::op_deref(&raw const (*this).more_iter_))
        } else {
            (*(*this).current_).key_value.base
        }
    }
}

impl PersistentMap_i32_u32_bad_hash_iterator {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> pair_i32_u32 {
        if !(*(*this).current_).more.is_null() {
            pair_i32_u32::new_const_i32_u32_0(*__map_const_iterator_5f6e::op_deref(&raw const (*this).more_iter_))
        } else {
            (*(*this).current_).key_value.base
        }
    }
}

impl PersistentMap_i32_i32_iterator {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        loop {
            if (*this).current_.is_null() {
                // Iterator is past the end.
                return this;
            }
            if !(*(*this).current_).more.is_null() {
                __map_const_iterator_7d36::op_inc(&raw mut (*this).more_iter_);
                if op_ne___map_const_iterator_7d36_ref(
                    (*this).more_iter_,
                    map_i32_i32_less_i32_9142::end_const((*(*this).current_).more as *const map_i32_i32_less_i32_9142),
                ) {
                    return this;
                }
            }
            if (*this).level_ == 0 {
                Self::op_assign(this, &mut Self::end((*this).def_value_));
                return this;
            }
            (*this).level_ = (*this).level_.wrapping_sub(1);
            while (*(*this).current_).key_hash.op_index((*this).level_) == PersistentMap_i32_i32::kRight
                || (*__Cr_array_const_FocusedTree_ptr_32_e5f52::op_index(
                    &raw mut (*this).path_,
                    (*this).level_ as usize,
                ))
                .is_null()
            {
                if (*this).level_ == 0 {
                    Self::op_assign(this, &mut Self::end((*this).def_value_));
                    return this;
                }
                (*this).level_ = (*this).level_.wrapping_sub(1);
            }
            let first_right_alternative =
                *__Cr_array_const_FocusedTree_ptr_32_e5f52::op_index(&raw mut (*this).path_, (*this).level_ as usize);
            (*this).level_ = (*this).level_.wrapping_add(1);
            (*this).current_ = PersistentMap_i32_i32::FindLeftmost(
                first_right_alternative,
                &raw mut (*this).level_,
                &raw mut (*this).path_,
            );
            if !(*(*this).current_).more.is_null() {
                (*this).more_iter_ = map_i32_i32_less_i32_9142::begin_const(
                    (*(*this).current_).more as *const map_i32_i32_less_i32_9142,
                );
            }
            if Self::op_deref(this).second != *Self::def_value(this) {
                break;
            }
        }
        this
    }
}

impl PersistentMap_i32_u32_bad_hash_iterator {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        loop {
            if (*this).current_.is_null() {
                // Iterator is past the end.
                return this;
            }
            if !(*(*this).current_).more.is_null() {
                __map_const_iterator_5f6e::op_inc(&raw mut (*this).more_iter_);
                if op_ne___map_const_iterator_5f6e_ref(
                    (*this).more_iter_,
                    map_i32_u32_less_i32_e5b8::end((*(*this).current_).more as *const map_i32_u32_less_i32_e5b8),
                ) {
                    return this;
                }
            }
            if (*this).level_ == 0 {
                Self::op_assign(this, &mut Self::end((*this).def_value_));
                return this;
            }
            (*this).level_ = (*this).level_.wrapping_sub(1);
            while (*(*this).current_).key_hash.op_index((*this).level_) == PersistentMap_i32_u32_bad_hash::kRight
                || (*__Cr_array_const_FocusedTree_ptr_32_c08e1::op_index(
                    &raw mut (*this).path_,
                    (*this).level_ as usize,
                ))
                .is_null()
            {
                if (*this).level_ == 0 {
                    Self::op_assign(this, &mut Self::end((*this).def_value_));
                    return this;
                }
                (*this).level_ = (*this).level_.wrapping_sub(1);
            }
            let first_right_alternative =
                *__Cr_array_const_FocusedTree_ptr_32_c08e1::op_index(&raw mut (*this).path_, (*this).level_ as usize);
            (*this).level_ = (*this).level_.wrapping_add(1);
            (*this).current_ = PersistentMap_i32_u32_bad_hash::FindLeftmost(
                first_right_alternative,
                &raw mut (*this).level_,
                &raw mut (*this).path_,
            );
            if !(*(*this).current_).more.is_null() {
                (*this).more_iter_ =
                    map_i32_u32_less_i32_e5b8::begin((*(*this).current_).more as *const map_i32_u32_less_i32_e5b8);
            }
            if Self::op_deref(this).second != *Self::def_value(this) {
                break;
            }
        }
        this
    }
}

impl PersistentMap_i32_i32_iterator {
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

impl PersistentMap_i32_u32_bad_hash_iterator {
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

impl PersistentMap_i32_i32_iterator {
    #[inline]
    pub unsafe fn op_ne(this: *const Self, other: *const Self) -> bool { !Self::op_eq(this, other) }
}

impl PersistentMap_i32_u32_bad_hash_iterator {
    #[inline]
    pub unsafe fn op_ne(this: *const Self, other: *const Self) -> bool { !Self::op_eq(this, other) }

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

impl PersistentMap_i32_i32_iterator {
    #[inline]
    pub unsafe fn is_end(this: *const Self) -> bool { (*this).current_.is_null() }
}

impl PersistentMap_i32_u32_bad_hash_iterator {
    #[inline]
    pub unsafe fn is_end(this: *const Self) -> bool { (*this).current_.is_null() }
}

impl PersistentMap_i32_i32_iterator {
    #[inline]
    pub unsafe fn def_value(this: *mut Self) -> *const i32 { &raw const (*this).def_value_ }
}

impl PersistentMap_i32_u32_bad_hash_iterator {
    #[inline]
    pub unsafe fn def_value(this: *mut Self) -> *const u32 { &raw const (*this).def_value_ }
}

impl PersistentMap_i32_i32_iterator {
    #[inline]
    pub unsafe fn begin(tree: *const PersistentMap_i32_i32_FocusedTree, def_value: i32) -> Self {
        rt::large!(i, Self);
        Self::ctor(i, def_value);
        (*i).current_ = PersistentMap_i32_i32::FindLeftmost(tree, &raw mut (*i).level_, &raw mut (*i).path_);
        if !(*(*i).current_).more.is_null() {
            (*i).more_iter_ =
                map_i32_i32_less_i32_9142::begin_const((*(*i).current_).more as *const map_i32_i32_less_i32_9142);
        }
        // Skip entries with default value. PersistentMap iterators must never point
        // to a default value.
        while !Self::is_end(i) && Self::op_deref(i).second == def_value {
            Self::op_inc(i);
        }
        *i
    }
}

impl PersistentMap_i32_u32_bad_hash_iterator {
    #[inline]
    pub unsafe fn begin(tree: *const PersistentMap_i32_u32_bad_hash_FocusedTree, def_value: u32) -> Self {
        rt::large!(i, Self);
        Self::ctor(i, def_value);
        (*i).current_ = PersistentMap_i32_u32_bad_hash::FindLeftmost(tree, &raw mut (*i).level_, &raw mut (*i).path_);
        if !(*(*i).current_).more.is_null() {
            (*i).more_iter_ =
                map_i32_u32_less_i32_e5b8::begin((*(*i).current_).more as *const map_i32_u32_less_i32_e5b8);
        }
        // Skip entries with default value. PersistentMap iterators must never point
        // to a default value.
        while !Self::is_end(i) && Self::op_deref(i).second == def_value {
            Self::op_inc(i);
        }
        *i
    }
}

impl PersistentMap_i32_i32_iterator {
    #[inline]
    pub unsafe fn end(def_value: i32) -> Self {
        rt::large!(v_1, Self);
        Self::ctor(v_1, def_value);
        *v_1
    }
}

impl PersistentMap_i32_u32_bad_hash_iterator {
    #[inline]
    pub unsafe fn end(def_value: u32) -> Self {
        rt::large!(v_1, Self);
        Self::ctor(v_1, def_value);
        *v_1
    }
}

impl PersistentMap_i32_i32_iterator {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, def_value: i32) {
        (*this).level_ = 0;
        (*this).more_iter_ = __map_const_iterator_7d36::new();
        (*this).current_ = std::ptr::null::<PersistentMap_i32_i32_FocusedTree>();
        (*this).def_value_ = def_value;
    }
}

impl PersistentMap_i32_u32_bad_hash_iterator {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, def_value: u32) {
        (*this).level_ = 0;
        (*this).more_iter_ = __map_const_iterator_5f6e::new();
        (*this).current_ = std::ptr::null::<PersistentMap_i32_u32_bad_hash_FocusedTree>();
        (*this).def_value_ = def_value;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentMap_i32_u32_bad_hash_double_iterator {
    pub first_: PersistentMap_i32_u32_bad_hash_iterator,
    pub second_: PersistentMap_i32_u32_bad_hash_iterator,
    pub first_current_: bool,
    pub second_current_: bool,
}

impl PersistentMap_i32_u32_bad_hash_double_iterator {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        (*this).first_ = (*p1).first_;
        (*this).second_ = (*p1).second_;
        (*this).first_current_ = (*p1).first_current_;
        (*this).second_current_ = (*p1).second_current_;
        this
    }

    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> tuple_i32_u32_u32 {
        if (*this).first_current_ {
            let pair = PersistentMap_i32_u32_bad_hash_iterator::op_deref(&raw const (*this).first_);
            make_tuple_i32_ref_u32_ref_u32(
                pair.first,
                pair.second,
                if (*this).second_current_ {
                    PersistentMap_i32_u32_bad_hash_iterator::op_deref(&raw const (*this).second_).second
                } else {
                    *PersistentMap_i32_u32_bad_hash_iterator::def_value(&raw mut (*this).second_)
                },
            )
        } else {
            let pair = PersistentMap_i32_u32_bad_hash_iterator::op_deref(&raw const (*this).second_);
            make_tuple_i32_ref_u32_ref_u32_ref(
                pair.first,
                *PersistentMap_i32_u32_bad_hash_iterator::def_value(&raw mut (*this).first_),
                pair.second,
            )
        }
    }

    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        if (*this).first_current_ {
            PersistentMap_i32_u32_bad_hash_iterator::op_inc(&raw mut (*this).first_);
        }
        if (*this).second_current_ {
            PersistentMap_i32_u32_bad_hash_iterator::op_inc(&raw mut (*this).second_);
        }
        {
            rt::large!(t_1, Self);
            Self::ctor(t_1, (*this).first_, (*this).second_);
            Self::op_assign(this, t_1)
        }
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        first: PersistentMap_i32_u32_bad_hash_iterator,
        second: PersistentMap_i32_u32_bad_hash_iterator,
    ) {
        (*this).first_ = first;
        (*this).second_ = second;
        if PersistentMap_i32_u32_bad_hash_iterator::op_eq(&raw const (*this).first_, &raw const (*this).second_) {
            (*this).second_current_ = true;
            (*this).first_current_ = true;
        } else if PersistentMap_i32_u32_bad_hash_iterator::op_lt(&raw const (*this).first_, &raw const (*this).second_)
        {
            (*this).first_current_ = true;
            (*this).second_current_ = false;
        } else {
            (*this).first_current_ = false;
            (*this).second_current_ = true;
        }
    }

    #[inline]
    pub unsafe fn op_ne(this: *mut Self, other: *const Self) -> bool {
        PersistentMap_i32_u32_bad_hash_iterator::op_ne(&raw const (*this).first_, &raw const (*other).first_)
            || PersistentMap_i32_u32_bad_hash_iterator::op_ne(&raw const (*this).second_, &raw const (*other).second_)
    }
}

impl PersistentMap_i32_i32 {
    pub unsafe fn Set(this: *mut Self, key: i32, mut new_value: i32) {
        Self::Modify_Lambda(this, key, PersistentMap_i32_i32_Set_Lambda { new_value: &raw mut new_value });
    }
}

impl PersistentMap_i32_u32_bad_hash {
    pub unsafe fn Set(this: *mut Self, key: i32, mut new_value: u32) {
        Self::Modify_Lambda(this, key, PersistentMap_i32_u32_bad_hash_Set_Lambda { new_value: &raw mut new_value });
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentMap_i32_i32_Set_Lambda {
    pub new_value: *mut i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentMap_i32_u32_bad_hash_Set_Lambda {
    pub new_value: *mut u32,
}

impl PersistentMap_i32_i32_Set_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, value: *mut i32) { *value = *(*this).new_value; }
}

impl PersistentMap_i32_u32_bad_hash_Set_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, value: *mut u32) { *value = *(*this).new_value; }
}

impl PersistentMap_i32_i32 {
    pub unsafe fn Modify_Lambda(this: *mut Self, mut key: i32, f: PersistentMap_i32_i32_Set_Lambda) {
        let key_hash = PersistentMap_i32_i32_HashValue::new(rt::zeroed!(hash_i32).call(key));
        rt::large!(path, __Cr_array_const_FocusedTree_ptr_32_e5f52);
        let mut length: i32 = 0;
        let old = Self::FindHash_array_const_FocusedTree_ptr_32_ptr(this, key_hash, path, &raw mut length);
        let mut more: *mut ZoneMap_i32_i32 = std::ptr::null_mut::<ZoneMap_i32_i32>();
        let old_value: *const i32 = Self::GetFocusedValue(this, old, &raw const key);
        let mut new_value = *old_value;
        PersistentMap_i32_i32_Set_Lambda::call(&raw const f, &raw mut new_value);
        if !may_be_unequal_i32::call(&mut rt::zeroed!(may_be_unequal_i32), *old_value, new_value) {
            return;
        }
        if !old.is_null()
            && !((*old).more.is_null() && *PersistentMap_i32_i32_KeyValue::key(&raw const (*old).key_value) == key)
        {
            more = Zone::New_ZoneMap_i32_i32_Zone_ptr_ref((*this).zone_, &raw mut (*this).zone_);
            if !(*old).more.is_null() {
                ZoneMap_i32_i32::op_assign(more, (*old).more);
            } else {
                map_i32_i32_less_i32_9142::erase(
                    more as *mut map_i32_i32_less_i32_9142,
                    PersistentMap_i32_i32_KeyValue::key(&raw const (*old).key_value),
                );
                map_i32_i32_less_i32_9142::__Cr_emplace_i32_ref_i32_ref_i32_ref_i32_ref_1185_f80d0(
                    more as *mut map_i32_i32_less_i32_9142,
                    PersistentMap_i32_i32_KeyValue::key(&raw const (*old).key_value),
                    PersistentMap_i32_i32_KeyValue::value(&raw const (*old).key_value),
                );
            }
            map_i32_i32_less_i32_9142::erase(more as *mut map_i32_i32_less_i32_9142, &raw const key);
            map_i32_i32_less_i32_9142::__Cr_emplace_i32_ref_i32_ref_i32_ref_i32_ref_1185_05874(
                more as *mut map_i32_i32_less_i32_9142,
                &raw mut key,
                &raw mut new_value,
            );
        }
        let size: usize = size_of::<PersistentMap_i32_i32_FocusedTree>().wrapping_add(
            (length.wrapping_sub(1).max(0) as usize)
                .wrapping_mul(size_of::<*const PersistentMap_i32_i32_FocusedTree>()),
        );
        let tree: *mut PersistentMap_i32_i32_FocusedTree = rt::new_at(
            Zone::internal_Allocate_FocusedTree_usize_55_29740((*this).zone_, size)
                as *mut PersistentMap_i32_i32_FocusedTree,
            PersistentMap_i32_i32_FocusedTree {
                key_value: PersistentMap_i32_i32_KeyValue::new(key, new_value),
                length: length as i8,
                key_hash,
                more: more,
                path_array: [std::ptr::null::<PersistentMap_i32_i32_FocusedTree>(); 1],
            },
        );
        let mut i: i32 = 0;
        while i < length {
            *PersistentMap_i32_i32_FocusedTree::path(tree, i) =
                *__Cr_array_const_FocusedTree_ptr_32_e5f52::op_index(path, i as usize);
            i = i.wrapping_add(1);
        }
        *this = Self::new_FocusedTree_ptr(tree, (*this).zone_, (*this).def_value_);
    }
}

impl PersistentMap_i32_u32_bad_hash {
    pub unsafe fn Modify_Lambda(this: *mut Self, mut key: i32, f: PersistentMap_i32_u32_bad_hash_Set_Lambda) {
        let key_hash =
            PersistentMap_i32_u32_bad_hash_HashValue::new(PersistentMapTest_Zip_Test_TestBody_bad_hash::call(
                &mut rt::zeroed!(PersistentMapTest_Zip_Test_TestBody_bad_hash),
                key as u32,
            ));
        rt::large!(path, __Cr_array_const_FocusedTree_ptr_32_c08e1);
        let mut length: i32 = 0;
        let old = Self::FindHash_array_const_FocusedTree_ptr_32_ptr(this, key_hash, path, &raw mut length);
        let mut more: *mut ZoneMap_i32_u32 = std::ptr::null_mut::<ZoneMap_i32_u32>();
        let old_value: *const u32 = Self::GetFocusedValue(this, old, &raw const key);
        let mut new_value = *old_value;
        PersistentMap_i32_u32_bad_hash_Set_Lambda::call(&raw const f, &raw mut new_value);
        if !may_be_unequal_u32::call(&mut rt::zeroed!(may_be_unequal_u32), *old_value, new_value) {
            return;
        }
        if !old.is_null()
            && !((*old).more.is_null()
                && *PersistentMap_i32_u32_bad_hash_KeyValue::key(&raw const (*old).key_value) == key)
        {
            more = Zone::New_ZoneMap_i32_u32_Zone_ptr_ref((*this).zone_, &raw mut (*this).zone_);
            if !(*old).more.is_null() {
                ZoneMap_i32_u32::op_assign(more, (*old).more);
            } else {
                map_i32_u32_less_i32_e5b8::erase(
                    more as *mut map_i32_u32_less_i32_e5b8,
                    PersistentMap_i32_u32_bad_hash_KeyValue::key(&raw const (*old).key_value),
                );
                map_i32_u32_less_i32_e5b8::__Cr_emplace_i32_ref_u32_ref_i32_ref_u32_ref_1185_b3bc4(
                    more as *mut map_i32_u32_less_i32_e5b8,
                    PersistentMap_i32_u32_bad_hash_KeyValue::key(&raw const (*old).key_value),
                    PersistentMap_i32_u32_bad_hash_KeyValue::value(&raw const (*old).key_value),
                );
            }
            map_i32_u32_less_i32_e5b8::erase(more as *mut map_i32_u32_less_i32_e5b8, &raw const key);
            map_i32_u32_less_i32_e5b8::__Cr_emplace_i32_ref_u32_ref_i32_ref_u32_ref_1185_78b88(
                more as *mut map_i32_u32_less_i32_e5b8,
                &raw mut key,
                &raw mut new_value,
            );
        }
        let size: usize = size_of::<PersistentMap_i32_u32_bad_hash_FocusedTree>().wrapping_add(
            (length.wrapping_sub(1).max(0) as usize)
                .wrapping_mul(size_of::<*const PersistentMap_i32_u32_bad_hash_FocusedTree>()),
        );
        let tree: *mut PersistentMap_i32_u32_bad_hash_FocusedTree = rt::new_at(
            Zone::internal_Allocate_FocusedTree_usize_55_140f6((*this).zone_, size)
                as *mut PersistentMap_i32_u32_bad_hash_FocusedTree,
            PersistentMap_i32_u32_bad_hash_FocusedTree {
                key_value: PersistentMap_i32_u32_bad_hash_KeyValue::new(key, new_value),
                length: length as i8,
                key_hash,
                more: more,
                path_array: [std::ptr::null::<PersistentMap_i32_u32_bad_hash_FocusedTree>(); 1],
            },
        );
        let mut i: i32 = 0;
        while i < length {
            *PersistentMap_i32_u32_bad_hash_FocusedTree::path(tree, i) =
                *__Cr_array_const_FocusedTree_ptr_32_c08e1::op_index(path, i as usize);
            i = i.wrapping_add(1);
        }
        *this = Self::new_FocusedTree_ptr(tree, (*this).zone_, (*this).def_value_);
    }
}

impl PersistentMap_i32_i32 {
    pub unsafe fn FindHash(
        this: *const Self,
        hash: PersistentMap_i32_i32_HashValue,
    ) -> *const PersistentMap_i32_i32_FocusedTree {
        let mut tree = (*this).tree_;
        let mut level_: i32 = 0;
        while !tree.is_null() && hash.op_ne((*tree).key_hash) {
            while hash.op_xor((*tree).key_hash).op_index(level_) == 0 {
                level_ = level_.wrapping_add(1);
            }
            tree = if level_ < (*tree).length as i32 {
                PersistentMap_i32_i32_FocusedTree::path_const(tree, level_)
            } else {
                std::ptr::null::<PersistentMap_i32_i32_FocusedTree>()
            };
            level_ = level_.wrapping_add(1);
        }
        tree
    }
}

impl PersistentMap_i32_u32_bad_hash {
    pub unsafe fn FindHash(
        this: *const Self,
        hash: PersistentMap_i32_u32_bad_hash_HashValue,
    ) -> *const PersistentMap_i32_u32_bad_hash_FocusedTree {
        let mut tree = (*this).tree_;
        let mut level_: i32 = 0;
        while !tree.is_null() && hash.op_ne((*tree).key_hash) {
            while hash.op_xor((*tree).key_hash).op_index(level_) == 0 {
                level_ = level_.wrapping_add(1);
            }
            tree = if level_ < (*tree).length as i32 {
                PersistentMap_i32_u32_bad_hash_FocusedTree::path_const(tree, level_)
            } else {
                std::ptr::null::<PersistentMap_i32_u32_bad_hash_FocusedTree>()
            };
            level_ = level_.wrapping_add(1);
        }
        tree
    }
}

impl PersistentMap_i32_i32 {
    pub unsafe fn FindHash_array_const_FocusedTree_ptr_32_ptr(
        this: *const Self,
        hash: PersistentMap_i32_i32_HashValue,
        path: *mut __Cr_array_const_FocusedTree_ptr_32_e5f52,
        length: *mut i32,
    ) -> *const PersistentMap_i32_i32_FocusedTree {
        let mut tree = (*this).tree_;
        let mut level_: i32 = 0;
        while !tree.is_null() && hash.op_ne((*tree).key_hash) {
            let map_length = (*tree).length as i32;
            while hash.op_xor((*tree).key_hash).op_index(level_) == 0 {
                *__Cr_array_const_FocusedTree_ptr_32_e5f52::op_index(path, level_ as usize) = if level_ < map_length {
                    PersistentMap_i32_i32_FocusedTree::path_const(tree, level_)
                } else {
                    std::ptr::null::<PersistentMap_i32_i32_FocusedTree>()
                };
                level_ = level_.wrapping_add(1);
            }
            *__Cr_array_const_FocusedTree_ptr_32_e5f52::op_index(path, level_ as usize) = tree;
            tree = if level_ < (*tree).length as i32 {
                PersistentMap_i32_i32_FocusedTree::path_const(tree, level_)
            } else {
                std::ptr::null::<PersistentMap_i32_i32_FocusedTree>()
            };
            level_ = level_.wrapping_add(1);
        }
        if !tree.is_null() {
            while level_ < (*tree).length as i32 {
                *__Cr_array_const_FocusedTree_ptr_32_e5f52::op_index(path, level_ as usize) =
                    PersistentMap_i32_i32_FocusedTree::path_const(tree, level_);
                level_ = level_.wrapping_add(1);
            }
        }
        *length = level_;
        tree
    }
}

impl PersistentMap_i32_u32_bad_hash {
    pub unsafe fn FindHash_array_const_FocusedTree_ptr_32_ptr(
        this: *const Self,
        hash: PersistentMap_i32_u32_bad_hash_HashValue,
        path: *mut __Cr_array_const_FocusedTree_ptr_32_c08e1,
        length: *mut i32,
    ) -> *const PersistentMap_i32_u32_bad_hash_FocusedTree {
        let mut tree = (*this).tree_;
        let mut level_: i32 = 0;
        while !tree.is_null() && hash.op_ne((*tree).key_hash) {
            let map_length = (*tree).length as i32;
            while hash.op_xor((*tree).key_hash).op_index(level_) == 0 {
                *__Cr_array_const_FocusedTree_ptr_32_c08e1::op_index(path, level_ as usize) = if level_ < map_length {
                    PersistentMap_i32_u32_bad_hash_FocusedTree::path_const(tree, level_)
                } else {
                    std::ptr::null::<PersistentMap_i32_u32_bad_hash_FocusedTree>()
                };
                level_ = level_.wrapping_add(1);
            }
            *__Cr_array_const_FocusedTree_ptr_32_c08e1::op_index(path, level_ as usize) = tree;
            tree = if level_ < (*tree).length as i32 {
                PersistentMap_i32_u32_bad_hash_FocusedTree::path_const(tree, level_)
            } else {
                std::ptr::null::<PersistentMap_i32_u32_bad_hash_FocusedTree>()
            };
            level_ = level_.wrapping_add(1);
        }
        if !tree.is_null() {
            while level_ < (*tree).length as i32 {
                *__Cr_array_const_FocusedTree_ptr_32_c08e1::op_index(path, level_ as usize) =
                    PersistentMap_i32_u32_bad_hash_FocusedTree::path_const(tree, level_);
                level_ = level_.wrapping_add(1);
            }
        }
        *length = level_;
        tree
    }
}

impl PersistentMap_i32_i32 {
    pub unsafe fn GetFocusedValue(
        this: *const Self,
        tree: *const PersistentMap_i32_i32_FocusedTree,
        key: *const i32,
    ) -> *const i32 {
        if tree.is_null() {
            return &raw const (*this).def_value_;
        }
        if !(*tree).more.is_null() {
            let it = map_i32_i32_less_i32_9142::find_const((*tree).more as *const map_i32_i32_less_i32_9142, key);
            if op_eq___map_const_iterator_7d36_ref(
                it,
                map_i32_i32_less_i32_9142::end_const((*tree).more as *const map_i32_i32_less_i32_9142),
            ) {
                &raw const (*this).def_value_
            } else {
                &raw const (*__map_const_iterator_7d36::op_arrow(&raw const it)).second
            }
        } else if *key == *PersistentMap_i32_i32_KeyValue::key(&raw const (*tree).key_value) {
            PersistentMap_i32_i32_KeyValue::value(&raw const (*tree).key_value)
        } else {
            &raw const (*this).def_value_
        }
    }
}

impl PersistentMap_i32_u32_bad_hash {
    pub unsafe fn GetFocusedValue(
        this: *const Self,
        tree: *const PersistentMap_i32_u32_bad_hash_FocusedTree,
        key: *const i32,
    ) -> *const u32 {
        if tree.is_null() {
            return &raw const (*this).def_value_;
        }
        if !(*tree).more.is_null() {
            let it = map_i32_u32_less_i32_e5b8::find((*tree).more as *const map_i32_u32_less_i32_e5b8, key);
            if op_eq___map_const_iterator_5f6e_ref(
                it,
                map_i32_u32_less_i32_e5b8::end((*tree).more as *const map_i32_u32_less_i32_e5b8),
            ) {
                &raw const (*this).def_value_
            } else {
                &raw const (*__map_const_iterator_5f6e::op_arrow(&raw const it)).second
            }
        } else if *key == *PersistentMap_i32_u32_bad_hash_KeyValue::key(&raw const (*tree).key_value) {
            PersistentMap_i32_u32_bad_hash_KeyValue::value(&raw const (*tree).key_value)
        } else {
            &raw const (*this).def_value_
        }
    }
}

impl PersistentMap_i32_i32 {
    pub unsafe fn GetChild(
        tree: *const PersistentMap_i32_i32_FocusedTree,
        level_: i32,
        bit: PersistentMap_i32_i32_Bit,
    ) -> *const PersistentMap_i32_i32_FocusedTree {
        if (*tree).key_hash.op_index(level_) == bit {
            tree
        } else if level_ < (*tree).length as i32 {
            PersistentMap_i32_i32_FocusedTree::path_const(tree, level_)
        } else {
            std::ptr::null::<PersistentMap_i32_i32_FocusedTree>()
        }
    }
}

impl PersistentMap_i32_u32_bad_hash {
    pub unsafe fn GetChild(
        tree: *const PersistentMap_i32_u32_bad_hash_FocusedTree,
        level_: i32,
        bit: PersistentMap_i32_u32_bad_hash_Bit,
    ) -> *const PersistentMap_i32_u32_bad_hash_FocusedTree {
        if (*tree).key_hash.op_index(level_) == bit {
            tree
        } else if level_ < (*tree).length as i32 {
            PersistentMap_i32_u32_bad_hash_FocusedTree::path_const(tree, level_)
        } else {
            std::ptr::null::<PersistentMap_i32_u32_bad_hash_FocusedTree>()
        }
    }
}

impl PersistentMap_i32_i32 {
    pub unsafe fn FindLeftmost(
        start: *const PersistentMap_i32_i32_FocusedTree,
        level_: *mut i32,
        path: *mut __Cr_array_const_FocusedTree_ptr_32_e5f52,
    ) -> *const PersistentMap_i32_i32_FocusedTree {
        let mut current = start;
        while *level_ < (*current).length as i32 {
            let left_child = Self::GetChild(current, *level_, Self::kLeft);
            if !left_child.is_null() {
                *__Cr_array_const_FocusedTree_ptr_32_e5f52::op_index(path, *level_ as usize) =
                    Self::GetChild(current, *level_, Self::kRight);
                current = left_child;
                *level_ = (*level_).wrapping_add(1);
            } else {
                let right_child = Self::GetChild(current, *level_, Self::kRight);
                if !right_child.is_null() {
                    *__Cr_array_const_FocusedTree_ptr_32_e5f52::op_index(path, *level_ as usize) =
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

impl PersistentMap_i32_u32_bad_hash {
    pub unsafe fn FindLeftmost(
        start: *const PersistentMap_i32_u32_bad_hash_FocusedTree,
        level_: *mut i32,
        path: *mut __Cr_array_const_FocusedTree_ptr_32_c08e1,
    ) -> *const PersistentMap_i32_u32_bad_hash_FocusedTree {
        let mut current = start;
        while *level_ < (*current).length as i32 {
            let left_child = Self::GetChild(current, *level_, Self::kLeft);
            if !left_child.is_null() {
                *__Cr_array_const_FocusedTree_ptr_32_c08e1::op_index(path, *level_ as usize) =
                    Self::GetChild(current, *level_, Self::kRight);
                current = left_child;
                *level_ = (*level_).wrapping_add(1);
            } else {
                let right_child = Self::GetChild(current, *level_, Self::kRight);
                if !right_child.is_null() {
                    *__Cr_array_const_FocusedTree_ptr_32_c08e1::op_index(path, *level_ as usize) =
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
