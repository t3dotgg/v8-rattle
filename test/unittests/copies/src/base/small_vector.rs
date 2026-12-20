// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/small-vector.h

use crate::lib::algorithm::{copy_4, move_backward_3};
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{__wrap_iter, distance_2};
use crate::lib::memory::allocator;
use crate::lib::span::span;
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
use crate::test_::unittests::copies::lib::memory::{uninitialized_copy_wrap_iter, uninitialized_move};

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

    #[inline]
    pub unsafe fn insert_with_end_u8_2(
        this: *mut Self,
        mut pos: *mut u8,
        begin: __wrap_iter<*mut u8>,
        end: __wrap_iter<*mut u8>,
    ) -> *mut u8 {
        let offset = rt::ptr_diff(pos, (*this).begin) as usize;
        let count = distance_2::<__wrap_iter<*mut u8>, *mut u8>(begin, end) as usize;
        let old_size = Self::size(this);
        Self::resize_3(this, old_size.wrapping_add(count));
        pos = (*this).begin.add(offset);
        let old_end = (*this).begin.add(old_size);
        move_backward_3::<u8>(pos, old_end, (*this).end);
        copy_4::<__wrap_iter<*mut u8>, u8>(begin, end, pos);
        pos
    }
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
        uninitialized_move(init.begin(), init.end(), (*this).begin);
        (*this).end = (*this).begin.add(init.size());
    }

    #[inline(always)]
    pub unsafe fn construct_with_init_span_i32(
        this: *mut Self,
        init: span<NonTrivial, *const NonTrivial>,
        allocator: allocator<NonTrivial>,
    ) {
        (*this).begin = Self::inline_storage_begin_mut(this);
        (*this).end = (*this).begin;
        (*this).end_of_storage = (*this).begin.add(INLINE_SIZE_10);
        if init.size() > Self::capacity(this) {
            Self::grow_with_min_capacity_usize(this, init.size());
        }
        uninitialized_copy_wrap_iter(init.begin(), init.end(), (*this).begin);
        (*this).end = (*this).begin.add(init.size());
    }
}

impl SmallVector<NonTrivial, 0, i8> {
    #[inline(always)]
    pub unsafe fn construct_with_init_span(
        this: *mut Self,
        init: span<NonTrivial, *const NonTrivial>,
        allocator: allocator<NonTrivial>,
    ) {
        (*this).begin = Self::inline_storage_begin_mut(this);
        (*this).end = (*this).begin;
        (*this).end_of_storage = (*this).begin.add(INLINE_SIZE_0);
        if init.size() > Self::capacity(this) {
            Self::grow_with_min_capacity_usize(this, init.size());
        }
        uninitialized_copy_wrap_iter(init.begin(), init.end(), (*this).begin);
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
            Self::free_storage(this);
            (*this).begin = (*other).begin;
            (*this).end = (*other).end;
            (*this).end_of_storage = (*other).end_of_storage;
        } else {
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
    unsafe fn destroy(this: *mut SmallVector<i32, 0, i8>) { SmallVector::<i32, 0, i8>::destroy(this) }
}

impl rt::Destroy for SmallVector<i32, 10> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<i32, 10>) { <SmallVector<i32, 10>>::destroy(this) }
}

impl rt::Destroy for SmallVector<u8, 10> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<u8, 10>) { <SmallVector<u8, 10>>::destroy(this) }
}

impl rt::Destroy for SmallVector<u8, 16> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<u8, 16>) { <SmallVector<u8, 16>>::destroy(this) }
}

impl rt::Destroy for SmallVector<u8, 220> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<u8, 220>) { <SmallVector<u8, 220>>::destroy(this) }
}

impl rt::Destroy for SmallVector<u8, 232> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<u8, 232>) { <SmallVector<u8, 232>>::destroy(this) }
}

impl rt::Destroy for SmallVector<u8, 255> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<u8, 255>) { <SmallVector<u8, 255>>::destroy(this) }
}

impl rt::Destroy for SmallVector<u8, 402> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<u8, 402>) { <SmallVector<u8, 402>>::destroy(this) }
}

impl rt::Destroy for SmallVector<u8, 652> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<u8, 652>) { <SmallVector<u8, 652>>::destroy(this) }
}

impl rt::Destroy for SmallVector<ImplicitLifetimeNonTrivialConstructor, 0, i8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<ImplicitLifetimeNonTrivialConstructor, 0, i8>) {
        SmallVector::<ImplicitLifetimeNonTrivialConstructor, 0, i8>::destroy(this)
    }
}

impl rt::Destroy for SmallVector<ImplicitLifetimeNonTrivialConstructor, 4> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<ImplicitLifetimeNonTrivialConstructor, 4>) {
        <SmallVector<ImplicitLifetimeNonTrivialConstructor, 4>>::destroy(this)
    }
}

impl rt::Destroy for SmallVector<NonTrivial, 0, i8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<NonTrivial, 0, i8>) { SmallVector::<NonTrivial, 0, i8>::destroy_2(this) }
}

impl rt::Destroy for SmallVector<NonTrivial, 10> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<NonTrivial, 10>) { <SmallVector<NonTrivial, 10>>::destroy_2(this) }
}

impl rt::Destroy for SmallVector<Float32, 5> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<Float32, 5>) { <SmallVector<Float32, 5>>::destroy(this) }
}

impl rt::Destroy for SmallVector<Float32, 9> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<Float32, 9>) { <SmallVector<Float32, 9>>::destroy(this) }
}

impl rt::Destroy for SmallVector<RegisterRepresentation, 1> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<RegisterRepresentation, 1>) {
        <SmallVector<RegisterRepresentation, 1>>::destroy(this)
    }
}

impl rt::Destroy for SmallVector<RegisterRepresentation, 3> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<RegisterRepresentation, 3>) {
        <SmallVector<RegisterRepresentation, 3>>::destroy(this)
    }
}

impl rt::Destroy for SmallVector<RegisterRepresentation, 9> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<RegisterRepresentation, 9>) {
        <SmallVector<RegisterRepresentation, 9>>::destroy(this)
    }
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
    unsafe fn destroy(this: *mut SmallVector<*mut LeafNode_2<i32, i32>, 64>) {
        <SmallVector<*mut LeafNode_2<i32, i32>, 64>>::destroy(this)
    }
}

impl rt::Destroy for SmallVector<*mut TreeNodeBase<i32, i32>, 64> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<*mut TreeNodeBase<i32, i32>, 64>) {
        <SmallVector<*mut TreeNodeBase<i32, i32>, 64>>::destroy(this)
    }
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
    unsafe fn destroy(this: *mut SmallVector<*mut LeafNodeI32, 64>) {
        <SmallVector<*mut LeafNodeI32, 64>>::destroy(this)
    }
}

impl rt::Destroy for SmallVector<*mut TreeNodeBaseI32, 64> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<*mut TreeNodeBaseI32, 64>) {
        <SmallVector<*mut TreeNodeBaseI32, 64>>::destroy(this)
    }
}

impl rt::Destroy for SmallVectorLeafNode_4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVectorLeafNode_4) { SmallVectorLeafNode_4::destroy(this) }
}

impl rt::Destroy for SmallVectorTreeNodeBase_4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVectorTreeNodeBase_4) { SmallVectorTreeNodeBase_4::destroy(this) }
}
