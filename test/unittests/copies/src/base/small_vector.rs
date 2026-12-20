// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/small-vector.h

use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::allocator;
use crate::src::base::small_vector::{
    SmallVector, SmallVectorLeafNode, SmallVectorLeafNode_2, SmallVectorLeafNode_4, SmallVectorTreeNodeBase,
    SmallVectorTreeNodeBase_2, SmallVectorTreeNodeBase_4,
};
use crate::src::compiler::turboshaft::representations::RegisterRepresentation;
use crate::src::copies::base::small_vector::INLINE_SIZE_10;
use crate::src::maglev::maglev_kna_map::{LeafNodeI32, LeafNode_2, TreeNodeBase, TreeNodeBaseI32};
use crate::src::utils::boxed_float::Float32;
use crate::test_::unittests::base::small_vector_unittest::ImplicitLifetimeNonTrivialConstructor;
use crate::test_::unittests::copies::base::small_vector_unittest::NonTrivial;
use crate::test_::unittests::copies::lib::memory::uninitialized_move;

pub const INLINE_SIZE_0: usize = 0;

impl SmallVector<u8, 220> {
    pub const INLINE_SIZE: usize = 220;
}

impl SmallVector<u8, 232> {
    pub const INLINE_SIZE: usize = 232;
}

impl SmallVector<u8, 255> {
    pub const INLINE_SIZE: usize = 255;
}

impl SmallVector<u8, 402> {
    pub const INLINE_SIZE: usize = 402;
}

impl SmallVector<u8, 652> {
    pub const INLINE_SIZE: usize = 652;
}

pub const INLINE_SIZE_9: usize = 9;

impl SmallVector<NonTrivial, 10> {
    #[inline(always)]
    pub unsafe fn construct_with_size_and_initial_value_i32(
        this: *mut Self,
        size: usize,
        initial_value: *const NonTrivial,
        allocator: allocator<NonTrivial>,
    ) {
        (*this).begin = Self::inline_storage_begin_mut(this);
        (*this).end = (*this).begin;
        (*this).end_of_storage = (*this).begin.add(INLINE_SIZE_10);
        Self::resize_with_initial_value_i32(this, size, initial_value);
    }

    #[inline]
    pub unsafe fn construct_copy_i32(this: *mut Self, other: *const Self) {
        (*this).begin = Self::inline_storage_begin_mut(this);
        (*this).end = (*this).begin;
        (*this).end_of_storage = (*this).begin.add(INLINE_SIZE_10);
        Self::assign_i32(this, other);
    }

    #[inline]
    pub unsafe fn construct_move_i32(this: *mut Self, other: *mut Self) {
        (*this).begin = Self::inline_storage_begin_mut(this);
        (*this).end = (*this).begin;
        (*this).end_of_storage = (*this).begin.add(INLINE_SIZE_10);
        Self::assign_move_i32::<{ INLINE_SIZE_10 }>(this, other);
    }

    #[inline(always)]
    pub unsafe fn construct_with_init_i32(
        this: *mut Self,
        init: initializer_list<NonTrivial>,
        allocator: allocator<NonTrivial>,
    ) {
        (*this).begin = Self::inline_storage_begin_mut(this);
        (*this).end = (*this).begin;
        (*this).end_of_storage = (*this).begin.add(INLINE_SIZE_10);
        if init.size() > Self::capacity(this) {
            Self::grow_with_min_capacity_usize(this, init.size());
        }
        // DCHECK_GE(capacity(), init.size());  // Sanity check.
        uninitialized_move(init.begin(), init.end(), (*this).begin);
        (*this).end = (*this).begin.add(init.size());
    }
}

impl SmallVector<i32, 0, i8> {
    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        if this == other {
            return this;
        }
        if Self::is_big(other) {
            Self::free_storage_2(this);
            (*this).begin = (*other).begin;
            (*this).end = (*other).end;
            (*this).end_of_storage = (*other).end_of_storage;
        } else {
            // DCHECK_GE(capacity(), other.size());  // Sanity check.
            let other_size = Self::size(other);
            // Ranges cannot overlap and we can just emit a trivial memcpy. There is
            // always room for as much as fits inline, and a few words are copied
            // faster than counted.
            rt::memcpy_inline(
                (*this).begin as *mut rt::c_void,
                (*other).begin as *const rt::c_void,
                rt::len(&raw const (*this).inline_storage),
            );
            (*this).end = (*this).begin.add(other_size);
        }
        Self::reset_to_inline_storage::<{ INLINE_SIZE_0 }>(other);
        this
    }
}

/// Minimal SmallVector implementation. Uses inline storage first, switches to
/// dynamic storage when it overflows.
/// The alignment is necessary for 32-bit MSVC: When passing SmallVector by
/// value, it ends up being 4-byte aligned only (and so does `inline_storage`),
/// unless we specify alignment here.
impl rt::Destroy for SmallVector<i32, 0, i8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<i32, 0, i8>) { SmallVector::destroy(this) }
}

impl rt::Destroy for SmallVector<i32, 10> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<i32, 10>) { SmallVector::destroy(this) }
}

impl rt::Destroy for SmallVector<u8, 10> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<u8, 10>) { SmallVector::destroy(this) }
}

impl rt::Destroy for SmallVector<u8, 16> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<u8, 16>) { SmallVector::destroy(this) }
}

impl rt::Destroy for SmallVector<u8, 220> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<u8, 220>) { SmallVector::destroy(this) }
}

impl rt::Destroy for SmallVector<u8, 232> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<u8, 232>) { SmallVector::destroy(this) }
}

impl rt::Destroy for SmallVector<u8, 255> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<u8, 255>) { SmallVector::destroy(this) }
}

impl rt::Destroy for SmallVector<u8, 402> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<u8, 402>) { SmallVector::destroy(this) }
}

impl rt::Destroy for SmallVector<u8, 652> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<u8, 652>) { SmallVector::destroy(this) }
}

impl rt::Destroy for SmallVector<ImplicitLifetimeNonTrivialConstructor, 0, i8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<ImplicitLifetimeNonTrivialConstructor, 0, i8>) {
        SmallVector::destroy(this)
    }
}

impl rt::Destroy for SmallVector<ImplicitLifetimeNonTrivialConstructor, 4> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<ImplicitLifetimeNonTrivialConstructor, 4>) { SmallVector::destroy(this) }
}

impl rt::Destroy for SmallVector<NonTrivial, 0, i8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<NonTrivial, 0, i8>) { SmallVector::destroy_2(this) }
}

impl rt::Destroy for SmallVector<NonTrivial, 10> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<NonTrivial, 10>) { SmallVector::destroy_2(this) }
}

impl rt::Destroy for SmallVector<Float32, 5> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<Float32, 5>) { SmallVector::destroy(this) }
}

impl rt::Destroy for SmallVector<Float32, 9> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<Float32, 9>) { SmallVector::destroy(this) }
}

impl rt::Destroy for SmallVector<RegisterRepresentation, 1> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<RegisterRepresentation, 1>) { SmallVector::destroy(this) }
}

impl rt::Destroy for SmallVector<RegisterRepresentation, 3> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<RegisterRepresentation, 3>) { SmallVector::destroy(this) }
}

impl rt::Destroy for SmallVector<RegisterRepresentation, 9> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<RegisterRepresentation, 9>) { SmallVector::destroy(this) }
}

impl rt::Destroy for SmallVectorLeafNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVectorLeafNode) { SmallVectorLeafNode::destroy(this) }
}

impl rt::Destroy for SmallVectorTreeNodeBase {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVectorTreeNodeBase) { SmallVectorTreeNodeBase::destroy(this) }
}

impl rt::Destroy for SmallVector<*mut LeafNode_2<i32, i32>, 64> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<*mut LeafNode_2<i32, i32>, 64>) { SmallVector::destroy(this) }
}

impl rt::Destroy for SmallVector<*mut TreeNodeBase<i32, i32>, 64> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<*mut TreeNodeBase<i32, i32>, 64>) { SmallVector::destroy(this) }
}

impl rt::Destroy for SmallVectorLeafNode_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVectorLeafNode_2) { SmallVectorLeafNode_2::destroy(this) }
}

impl rt::Destroy for SmallVectorTreeNodeBase_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVectorTreeNodeBase_2) { SmallVectorTreeNodeBase_2::destroy(this) }
}

impl rt::Destroy for SmallVector<*mut LeafNodeI32, 64> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<*mut LeafNodeI32, 64>) { SmallVector::destroy(this) }
}

impl rt::Destroy for SmallVector<*mut TreeNodeBaseI32, 64> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<*mut TreeNodeBaseI32, 64>) { SmallVector::destroy(this) }
}

impl rt::Destroy for SmallVectorLeafNode_4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVectorLeafNode_4) { SmallVectorLeafNode_4::destroy(this) }
}

impl rt::Destroy for SmallVectorTreeNodeBase_4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVectorTreeNodeBase_4) { SmallVectorTreeNodeBase_4::destroy(this) }
}
