// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/small-vector.h

use crate::lib::__algorithm::move_backward::__Cr_move_backward_T_T_T_128_cd9cb;
use crate::lib::__iterator::distance::__Cr_distance_T_T_73_d2a2d;
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__memory::allocator::allocator;
use crate::lib::initializer_list::initializer_list;
use crate::src::base::small_vector::{
    SmallVector_NonTrivial_i32_0, SmallVector_e194, SmallVector_i32_0, base_SmallVector_LeafNode_ptr_64_24642,
    base_SmallVector_TreeNodeBase_ptr_64_eb64c, base_SmallVector_fb147, base_kInlineSize_ce903,
};
use crate::src::compiler::turboshaft::representations::RegisterRepresentation;
use crate::src::maglev::maglev_kna_map::{
    KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode, KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase,
    KnaMap_i32_MockNodeInfo_4_LeafNode, KnaMap_i32_MockNodeInfo_4_TreeNodeBase, KnaMap_i32_i32_4_LeafNode,
    KnaMap_i32_i32_4_TreeNodeBase, KnaMap_u32_MockAvailableExpression_4_LeafNode,
    KnaMap_u32_MockAvailableExpression_4_TreeNodeBase,
};
use crate::src::utils::boxed_float::Float32;
use crate::test_::unittests::base::small_vector_unittest::{ImplicitLifetimeNonTrivialConstructor, NonTrivial_i32};
use crate::test_::unittests::copies::lib::__algorithm::copy::copy___wrap_iter_u8_ptr_u8_ptr;
use crate::test_::unittests::copies::lib::__memory::uninitialized_algorithms::uninitialized_move_0e3d;

/// Minimal SmallVector implementation. Uses inline storage first, switches to
/// dynamic storage when it overflows.
/// The alignment is necessary for 32-bit MSVC: When passing SmallVector by
/// value, it ends up being 4-byte aligned only (and so does `inline_storage`),
/// unless we specify alignment here.
impl rt::Destroy for SmallVector_i32_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_i32_0) { SmallVector_i32_0::base_dtor_3888b(this) }
}

impl rt::Destroy for base_SmallVector_fb147<i32, 10> {
    #[inline(always)]
    unsafe fn destroy(this: *mut base_SmallVector_fb147<i32, 10>) {
        <base_SmallVector_fb147<i32, 10>>::base_dtor_3888b(this)
    }
}

impl rt::Destroy for base_SmallVector_fb147<u8, 10> {
    #[inline(always)]
    unsafe fn destroy(this: *mut base_SmallVector_fb147<u8, 10>) {
        <base_SmallVector_fb147<u8, 10>>::base_dtor_3888b(this)
    }
}

impl rt::Destroy for base_SmallVector_fb147<u8, 16> {
    #[inline(always)]
    unsafe fn destroy(this: *mut base_SmallVector_fb147<u8, 16>) {
        <base_SmallVector_fb147<u8, 16>>::base_dtor_3888b(this)
    }
}

impl rt::Destroy for base_SmallVector_fb147<u8, 220> {
    #[inline(always)]
    unsafe fn destroy(this: *mut base_SmallVector_fb147<u8, 220>) {
        <base_SmallVector_fb147<u8, 220>>::base_dtor_3888b(this)
    }
}

impl rt::Destroy for base_SmallVector_fb147<u8, 232> {
    #[inline(always)]
    unsafe fn destroy(this: *mut base_SmallVector_fb147<u8, 232>) {
        <base_SmallVector_fb147<u8, 232>>::base_dtor_3888b(this)
    }
}

impl rt::Destroy for base_SmallVector_fb147<u8, 255> {
    #[inline(always)]
    unsafe fn destroy(this: *mut base_SmallVector_fb147<u8, 255>) {
        <base_SmallVector_fb147<u8, 255>>::base_dtor_3888b(this)
    }
}

impl rt::Destroy for base_SmallVector_fb147<u8, 402> {
    #[inline(always)]
    unsafe fn destroy(this: *mut base_SmallVector_fb147<u8, 402>) {
        <base_SmallVector_fb147<u8, 402>>::base_dtor_3888b(this)
    }
}

impl rt::Destroy for base_SmallVector_fb147<u8, 652> {
    #[inline(always)]
    unsafe fn destroy(this: *mut base_SmallVector_fb147<u8, 652>) {
        <base_SmallVector_fb147<u8, 652>>::base_dtor_3888b(this)
    }
}

impl rt::Destroy for SmallVector_e194 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_e194) { SmallVector_e194::base_dtor_3888b(this) }
}

impl rt::Destroy for base_SmallVector_fb147<ImplicitLifetimeNonTrivialConstructor, 4> {
    #[inline(always)]
    unsafe fn destroy(this: *mut base_SmallVector_fb147<ImplicitLifetimeNonTrivialConstructor, 4>) {
        <base_SmallVector_fb147<ImplicitLifetimeNonTrivialConstructor, 4>>::base_dtor_3888b(this)
    }
}

impl rt::Destroy for SmallVector_NonTrivial_i32_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_NonTrivial_i32_0) { SmallVector_NonTrivial_i32_0::base_dtor_835f5(this) }
}

impl rt::Destroy for base_SmallVector_fb147<NonTrivial_i32, 10> {
    #[inline(always)]
    unsafe fn destroy(this: *mut base_SmallVector_fb147<NonTrivial_i32, 10>) {
        <base_SmallVector_fb147<NonTrivial_i32, 10>>::base_dtor_835f5(this)
    }
}

impl rt::Destroy for base_SmallVector_fb147<Float32, 5> {
    #[inline(always)]
    unsafe fn destroy(this: *mut base_SmallVector_fb147<Float32, 5>) {
        <base_SmallVector_fb147<Float32, 5>>::base_dtor_3888b(this)
    }
}

impl rt::Destroy for base_SmallVector_fb147<Float32, 9> {
    #[inline(always)]
    unsafe fn destroy(this: *mut base_SmallVector_fb147<Float32, 9>) {
        <base_SmallVector_fb147<Float32, 9>>::base_dtor_3888b(this)
    }
}

impl rt::Destroy for base_SmallVector_fb147<RegisterRepresentation, 1> {
    #[inline(always)]
    unsafe fn destroy(this: *mut base_SmallVector_fb147<RegisterRepresentation, 1>) {
        <base_SmallVector_fb147<RegisterRepresentation, 1>>::base_dtor_3888b(this)
    }
}

impl rt::Destroy for base_SmallVector_fb147<RegisterRepresentation, 3> {
    #[inline(always)]
    unsafe fn destroy(this: *mut base_SmallVector_fb147<RegisterRepresentation, 3>) {
        <base_SmallVector_fb147<RegisterRepresentation, 3>>::base_dtor_3888b(this)
    }
}

impl rt::Destroy for base_SmallVector_fb147<RegisterRepresentation, 9> {
    #[inline(always)]
    unsafe fn destroy(this: *mut base_SmallVector_fb147<RegisterRepresentation, 9>) {
        <base_SmallVector_fb147<RegisterRepresentation, 9>>::base_dtor_3888b(this)
    }
}

impl rt::Destroy for base_SmallVector_fb147<*mut KnaMap_i32_i32_4_LeafNode, 64> {
    #[inline(always)]
    unsafe fn destroy(this: *mut base_SmallVector_fb147<*mut KnaMap_i32_i32_4_LeafNode, 64>) {
        <base_SmallVector_fb147<*mut KnaMap_i32_i32_4_LeafNode, 64>>::base_dtor_3888b(this)
    }
}

impl rt::Destroy for base_SmallVector_fb147<*mut KnaMap_i32_i32_4_TreeNodeBase, 64> {
    #[inline(always)]
    unsafe fn destroy(this: *mut base_SmallVector_fb147<*mut KnaMap_i32_i32_4_TreeNodeBase, 64>) {
        <base_SmallVector_fb147<*mut KnaMap_i32_i32_4_TreeNodeBase, 64>>::base_dtor_3888b(this)
    }
}

impl rt::Destroy for base_SmallVector_LeafNode_ptr_64_24642 {
    #[inline(always)]
    unsafe fn destroy(this: *mut base_SmallVector_LeafNode_ptr_64_24642) {
        base_SmallVector_LeafNode_ptr_64_24642::base_dtor_3888b(this)
    }
}

impl rt::Destroy for base_SmallVector_TreeNodeBase_ptr_64_eb64c {
    #[inline(always)]
    unsafe fn destroy(this: *mut base_SmallVector_TreeNodeBase_ptr_64_eb64c) {
        base_SmallVector_TreeNodeBase_ptr_64_eb64c::base_dtor_3888b(this)
    }
}

impl rt::Destroy for base_SmallVector_fb147<*mut KnaMap_i32_MockNodeInfo_4_LeafNode, 64> {
    #[inline(always)]
    unsafe fn destroy(this: *mut base_SmallVector_fb147<*mut KnaMap_i32_MockNodeInfo_4_LeafNode, 64>) {
        <base_SmallVector_fb147<*mut KnaMap_i32_MockNodeInfo_4_LeafNode, 64>>::base_dtor_3888b(this)
    }
}

impl rt::Destroy for base_SmallVector_fb147<*mut KnaMap_i32_MockNodeInfo_4_TreeNodeBase, 64> {
    #[inline(always)]
    unsafe fn destroy(this: *mut base_SmallVector_fb147<*mut KnaMap_i32_MockNodeInfo_4_TreeNodeBase, 64>) {
        <base_SmallVector_fb147<*mut KnaMap_i32_MockNodeInfo_4_TreeNodeBase, 64>>::base_dtor_3888b(this)
    }
}

impl rt::Destroy for base_SmallVector_fb147<*mut KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode, 64> {
    #[inline(always)]
    unsafe fn destroy(this: *mut base_SmallVector_fb147<*mut KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode, 64>) {
        <base_SmallVector_fb147<*mut KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode, 64>>::base_dtor_3888b(this)
    }
}

impl rt::Destroy for base_SmallVector_fb147<*mut KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase, 64> {
    #[inline(always)]
    unsafe fn destroy(this: *mut base_SmallVector_fb147<*mut KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase, 64>) {
        <base_SmallVector_fb147<*mut KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase, 64>>::base_dtor_3888b(this)
    }
}

impl rt::Destroy for base_SmallVector_fb147<*mut KnaMap_u32_MockAvailableExpression_4_LeafNode, 64> {
    #[inline(always)]
    unsafe fn destroy(this: *mut base_SmallVector_fb147<*mut KnaMap_u32_MockAvailableExpression_4_LeafNode, 64>) {
        <base_SmallVector_fb147<*mut KnaMap_u32_MockAvailableExpression_4_LeafNode, 64>>::base_dtor_3888b(this)
    }
}

impl rt::Destroy for base_SmallVector_fb147<*mut KnaMap_u32_MockAvailableExpression_4_TreeNodeBase, 64> {
    #[inline(always)]
    unsafe fn destroy(this: *mut base_SmallVector_fb147<*mut KnaMap_u32_MockAvailableExpression_4_TreeNodeBase, 64>) {
        <base_SmallVector_fb147<*mut KnaMap_u32_MockAvailableExpression_4_TreeNodeBase, 64>>::base_dtor_3888b(this)
    }
}

pub const base_kInlineSize_e62e5: usize = 0;

impl base_SmallVector_fb147<u8, 220> {
    pub const base_kInlineSize_e220d: usize = 220;
}

impl base_SmallVector_fb147<u8, 232> {
    pub const base_kInlineSize_f1ca9: usize = 232;
}

impl base_SmallVector_fb147<u8, 255> {
    pub const base_kInlineSize_5b4ad: usize = 255;
}

impl base_SmallVector_fb147<u8, 402> {
    pub const base_kInlineSize_2872a: usize = 402;
}

impl base_SmallVector_fb147<u8, 652> {
    pub const base_kInlineSize_1b8c6: usize = 652;

    #[inline]
    pub unsafe fn insert___wrap_iter_u8_ptr(
        this: *mut Self,
        mut pos: *mut u8,
        begin: __wrap_iter<*mut u8>,
        end: __wrap_iter<*mut u8>,
    ) -> *mut u8 {
        let offset = rt::ptr_diff(pos, (*this).begin_) as usize;
        let count = __Cr_distance_T_T_73_d2a2d::<u8>(begin, end) as usize;
        let old_size = Self::size(this);
        Self::base_resize_usize_0a733(this, old_size.wrapping_add(count));
        pos = (*this).begin_.add(offset);
        let old_end = (*this).begin_.add(old_size);
        __Cr_move_backward_T_T_T_128_cd9cb(pos, old_end, (*this).end_);
        copy___wrap_iter_u8_ptr_u8_ptr(begin, end, pos);
        pos
    }
}

pub const base_kInlineSize_b9ba5: usize = 9;

impl base_SmallVector_fb147<NonTrivial_i32, 10> {
    /// Constructs a SmallVector with `size` elements. These elements will be
    /// default-initialized(!), differently to e.g. `std::vector`. If
    /// value-initialization is desired, use the constructor overload with an
    /// explicit `initial_value` instead.
    #[inline(always)]
    pub unsafe fn ctor_usize_allocator_NonTrivial_i32_ref(
        this: *mut Self,
        size: usize,
        allocator: allocator<NonTrivial_i32>,
    ) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(base_kInlineSize_ce903);
        Self::base_resize_usize_ffa9d(this, size);
    }

    #[inline(always)]
    pub unsafe fn ctor_usize_NonTrivial_i32_ref_allocator_NonTrivial_i(
        this: *mut Self,
        size: usize,
        initial_value: *const NonTrivial_i32,
        allocator: allocator<NonTrivial_i32>,
    ) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(base_kInlineSize_ce903);
        Self::resize_NonTrivial_i32_ref(this, size, initial_value);
    }

    #[inline]
    pub unsafe fn base_ctor_SmallVector_NonTrivial_i32_10_ref_605e7(this: *mut Self, other: *const Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(base_kInlineSize_ce903);
        Self::base_op_assign_T_d1e65(this, other);
    }

    #[inline]
    pub unsafe fn base_ctor_SmallVector_NonTrivial_i32_10_ref_7c50c(this: *mut Self, other: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(base_kInlineSize_ce903);
        Self::base_op_assign_T_fa7a7::<{ base_kInlineSize_ce903 }>(this, other);
    }

    #[inline(always)]
    pub unsafe fn ctor_initializer_list_NonTrivial_i32(
        this: *mut Self,
        init: initializer_list<NonTrivial_i32>,
        allocator: allocator<NonTrivial_i32>,
    ) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(base_kInlineSize_ce903);
        if init.size() > Self::capacity(this) {
            Self::base_Grow_usize_87519(this, init.size());
        }
        uninitialized_move_0e3d(init.begin(), init.end(), (*this).begin_);
        (*this).end_ = (*this).begin_.add(init.size());
    }
}
