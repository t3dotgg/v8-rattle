// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/small-vector.h

use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{allocator, uninitialized_move_2};
use crate::src::base::small_vector::{
    SmallVector, SmallVectorLeafNode, SmallVectorLeafNode_2, SmallVectorLeafNode_5, SmallVectorTreeNodeBase,
    SmallVectorTreeNodeBase_2, SmallVectorTreeNodeBase_5,
};
use crate::src::compiler::turboshaft::representations::RegisterRepresentation;
use crate::src::copies::base::small_vector::INLINE_SIZE_10;
use crate::src::maglev::maglev_kna_map::{LeafNodeI32, LeafNode_2, TreeNodeBase, TreeNodeBaseI32};
use crate::src::utils::boxed_float::Float32;
use crate::test_::unittests::base::small_vector_unittest::ImplicitLifetimeNonTrivialConstructor;
use crate::test_::unittests::copies::base::small_vector_unittest::NonTrivial;
use rt::{Place as _, Ptr, Text as _};

pub const INLINE_SIZE_0: usize = 0;

impl SmallVector<u8, 220> {
    pub const INLINE_SIZE: usize = 220;

    #[inline]
    pub unsafe fn construct(&self) {
        self.m().begin = self.inline_storage_begin_mut();
        self.m().end = self.begin;
        self.m().end_of_storage = self.begin.add(Self::INLINE_SIZE);
    }
}

impl SmallVector<u8, 232> {
    pub const INLINE_SIZE: usize = 232;

    #[inline]
    pub unsafe fn construct(&self) {
        self.m().begin = self.inline_storage_begin_mut();
        self.m().end = self.begin;
        self.m().end_of_storage = self.begin.add(Self::INLINE_SIZE);
    }
}

impl SmallVector<u8, 255> {
    pub const INLINE_SIZE: usize = 255;

    #[inline]
    pub unsafe fn construct(&self) {
        self.m().begin = self.inline_storage_begin_mut();
        self.m().end = self.begin;
        self.m().end_of_storage = self.begin.add(Self::INLINE_SIZE);
    }
}

impl SmallVector<u8, 402> {
    pub const INLINE_SIZE: usize = 402;

    #[inline]
    pub unsafe fn construct(&self) {
        self.m().begin = self.inline_storage_begin_mut();
        self.m().end = self.begin;
        self.m().end_of_storage = self.begin.add(Self::INLINE_SIZE);
    }
}

impl SmallVector<u8, 652> {
    pub const INLINE_SIZE: usize = 652;

    #[inline]
    pub unsafe fn construct(&self) {
        self.m().begin = self.inline_storage_begin_mut();
        self.m().end = self.begin;
        self.m().end_of_storage = self.begin.add(Self::INLINE_SIZE);
    }
}

pub const INLINE_SIZE_9: usize = 9;

impl SmallVector<RegisterRepresentation, 9> {
    #[inline]
    pub unsafe fn construct(&self) {
        self.m().begin = self.inline_storage_begin_mut();
        self.m().end = self.begin;
        self.m().end_of_storage = self.begin.add(INLINE_SIZE_9);
    }
}

impl SmallVector<NonTrivial, 10> {
    #[inline(always)]
    pub unsafe fn construct_with_size_and_initial_value_i32(
        &self,
        size: usize,
        initial_value: Ptr<NonTrivial>,
        allocator: allocator<NonTrivial>,
    ) {
        self.m().begin = self.inline_storage_begin_mut();
        self.m().end = self.begin;
        self.m().end_of_storage = self.begin.add(INLINE_SIZE_10);
        self.resize_with_initial_value_i32(size, initial_value);
    }

    #[inline]
    pub unsafe fn construct_copy_i32(&self, other: Ptr<Self>) {
        self.m().begin = self.inline_storage_begin_mut();
        self.m().end = self.begin;
        self.m().end_of_storage = self.begin.add(INLINE_SIZE_10);
        self.assign_i32(other);
    }

    #[inline]
    pub unsafe fn construct_move_i32(&self, other: Ptr<Self>) {
        self.m().begin = self.inline_storage_begin_mut();
        self.m().end = self.begin;
        self.m().end_of_storage = self.begin.add(INLINE_SIZE_10);
        self.assign_move_i32::<{ INLINE_SIZE_10 }>(other);
    }

    #[inline(always)]
    pub unsafe fn construct_with_init_i32(&self, init: initializer_list<NonTrivial>, allocator: allocator<NonTrivial>) {
        self.m().begin = self.inline_storage_begin_mut();
        self.m().end = self.begin;
        self.m().end_of_storage = self.begin.add(INLINE_SIZE_10);
        if init.size() > self.capacity() {
            self.grow_with_min_capacity_usize(init.size());
        }
        // DCHECK_GE(capacity(), init.size());  // Sanity check.
        uninitialized_move_2(init.begin(), init.end(), self.begin);
        self.m().end = self.begin.add(init.size());
    }
}

impl SmallVector<i32, 0, i8> {
    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        if self.p() == other {
            return self.p();
        }
        if other.is_big() {
            self.free_storage_2();
            self.m().begin = other.begin;
            self.m().end = other.end;
            self.m().end_of_storage = other.end_of_storage;
        } else {
            // DCHECK_GE(capacity(), other.size());  // Sanity check.
            let other_size = other.size();
            // Ranges cannot overlap and we can just emit a trivial memcpy. There is
            // always room for as much as fits inline, and a few words are copied
            // faster than counted.
            rt::memcpy_inline(
                self.begin.cast::<rt::c_void>(),
                other.begin.cast::<rt::c_void>(),
                rt::len(self.inline_storage.p()),
            );
            self.m().end = self.begin.add(other_size);
        }
        other.reset_to_inline_storage::<{ INLINE_SIZE_0 }>();
        self.p()
    }
}

/// Minimal SmallVector implementation. Uses inline storage first, switches to
/// dynamic storage when it overflows.
/// The alignment is necessary for 32-bit MSVC: When passing SmallVector by
/// value, it ends up being 4-byte aligned only (and so does `inline_storage`),
/// unless we specify alignment here.
impl rt::Destroy for SmallVector<i32, 0, i8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<i32, 0, i8>) { SmallVector::<i32, 0, i8>::destroy(&*this) }
}

impl rt::Destroy for SmallVector<i32, 10> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<i32, 10>) { <SmallVector<i32, 10>>::destroy(&*this) }
}

impl rt::Destroy for SmallVector<u8, 10> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<u8, 10>) { <SmallVector<u8, 10>>::destroy(&*this) }
}

impl rt::Destroy for SmallVector<u8, 16> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<u8, 16>) { <SmallVector<u8, 16>>::destroy(&*this) }
}

impl rt::Destroy for SmallVector<u8, 220> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<u8, 220>) { <SmallVector<u8, 220>>::destroy(&*this) }
}

impl rt::Destroy for SmallVector<u8, 232> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<u8, 232>) { <SmallVector<u8, 232>>::destroy(&*this) }
}

impl rt::Destroy for SmallVector<u8, 255> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<u8, 255>) { <SmallVector<u8, 255>>::destroy(&*this) }
}

impl rt::Destroy for SmallVector<u8, 402> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<u8, 402>) { <SmallVector<u8, 402>>::destroy(&*this) }
}

impl rt::Destroy for SmallVector<u8, 652> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<u8, 652>) { <SmallVector<u8, 652>>::destroy(&*this) }
}

impl rt::Destroy for SmallVector<ImplicitLifetimeNonTrivialConstructor, 0, i8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<ImplicitLifetimeNonTrivialConstructor, 0, i8>) {
        SmallVector::<ImplicitLifetimeNonTrivialConstructor, 0, i8>::destroy(&*this)
    }
}

impl rt::Destroy for SmallVector<ImplicitLifetimeNonTrivialConstructor, 4> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<ImplicitLifetimeNonTrivialConstructor, 4>) {
        <SmallVector<ImplicitLifetimeNonTrivialConstructor, 4>>::destroy(&*this)
    }
}

impl rt::Destroy for SmallVector<NonTrivial, 0, i8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<NonTrivial, 0, i8>) { SmallVector::<NonTrivial, 0, i8>::destroy_2(&*this) }
}

impl rt::Destroy for SmallVector<NonTrivial, 10> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<NonTrivial, 10>) { <SmallVector<NonTrivial, 10>>::destroy_2(&*this) }
}

impl rt::Destroy for SmallVector<Float32, 5> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<Float32, 5>) { <SmallVector<Float32, 5>>::destroy(&*this) }
}

impl rt::Destroy for SmallVector<Float32, 9> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<Float32, 9>) { <SmallVector<Float32, 9>>::destroy(&*this) }
}

impl rt::Destroy for SmallVector<RegisterRepresentation, 1> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<RegisterRepresentation, 1>) {
        <SmallVector<RegisterRepresentation, 1>>::destroy(&*this)
    }
}

impl rt::Destroy for SmallVector<RegisterRepresentation, 3> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<RegisterRepresentation, 3>) {
        <SmallVector<RegisterRepresentation, 3>>::destroy(&*this)
    }
}

impl rt::Destroy for SmallVector<RegisterRepresentation, 9> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<RegisterRepresentation, 9>) {
        <SmallVector<RegisterRepresentation, 9>>::destroy(&*this)
    }
}

impl rt::Destroy for SmallVectorLeafNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVectorLeafNode) { SmallVectorLeafNode::destroy(&*this) }
}

impl rt::Destroy for SmallVectorTreeNodeBase {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVectorTreeNodeBase) { SmallVectorTreeNodeBase::destroy(&*this) }
}

impl rt::Destroy for SmallVector<Ptr<LeafNode_2<i32, i32>>, 64> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<Ptr<LeafNode_2<i32, i32>>, 64>) {
        <SmallVector<Ptr<LeafNode_2<i32, i32>>, 64>>::destroy(&*this)
    }
}

impl rt::Destroy for SmallVector<Ptr<TreeNodeBase<i32, i32>>, 64> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<Ptr<TreeNodeBase<i32, i32>>, 64>) {
        <SmallVector<Ptr<TreeNodeBase<i32, i32>>, 64>>::destroy(&*this)
    }
}

impl rt::Destroy for SmallVectorLeafNode_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVectorLeafNode_2) { SmallVectorLeafNode_2::destroy(&*this) }
}

impl rt::Destroy for SmallVectorTreeNodeBase_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVectorTreeNodeBase_2) { SmallVectorTreeNodeBase_2::destroy(&*this) }
}

impl rt::Destroy for SmallVector<Ptr<LeafNodeI32>, 64> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<Ptr<LeafNodeI32>, 64>) {
        <SmallVector<Ptr<LeafNodeI32>, 64>>::destroy(&*this)
    }
}

impl rt::Destroy for SmallVector<Ptr<TreeNodeBaseI32>, 64> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<Ptr<TreeNodeBaseI32>, 64>) {
        <SmallVector<Ptr<TreeNodeBaseI32>, 64>>::destroy(&*this)
    }
}

impl rt::Destroy for SmallVectorLeafNode_5 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVectorLeafNode_5) { SmallVectorLeafNode_5::destroy(&*this) }
}

impl rt::Destroy for SmallVectorTreeNodeBase_5 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVectorTreeNodeBase_5) { SmallVectorTreeNodeBase_5::destroy(&*this) }
}
