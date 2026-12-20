// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/small-vector.h

use crate::lib::__memory::allocator::allocator;
use crate::lib::initializer_list::initializer_list;
use crate::src::base::small_vector::{
    SmallVector_Float32_5, SmallVector_Float32_9, SmallVector_NonTrivial_i32_0, SmallVector_NonTrivial_i32_10,
    SmallVector_RegisterRepresentation_1, SmallVector_RegisterRepresentation_3, SmallVector_RegisterRepresentation_9,
    SmallVector_e044, SmallVector_e194, SmallVector_i32_0, SmallVector_i32_10, SmallVector_u8_10, SmallVector_u8_16,
    SmallVector_u8_220, SmallVector_u8_232, SmallVector_u8_255, SmallVector_u8_402, SmallVector_u8_652,
    base_SmallVector_LeafNode_ptr_64_24642, base_SmallVector_LeafNode_ptr_64_3618c,
    base_SmallVector_LeafNode_ptr_64_b2964, base_SmallVector_LeafNode_ptr_64_b6966,
    base_SmallVector_LeafNode_ptr_64_e3e59, base_SmallVector_TreeNodeBase_ptr_64_05fec,
    base_SmallVector_TreeNodeBase_ptr_64_2ee1f, base_SmallVector_TreeNodeBase_ptr_64_d8f32,
    base_SmallVector_TreeNodeBase_ptr_64_eb64c, base_SmallVector_TreeNodeBase_ptr_64_f4281, base_kInlineSize_ce903,
};
use crate::test_::unittests::base::small_vector_unittest::NonTrivial_i32;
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

impl rt::Destroy for SmallVector_i32_10 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_i32_10) { SmallVector_i32_10::base_dtor_3888b(this) }
}

impl rt::Destroy for SmallVector_u8_10 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_u8_10) { SmallVector_u8_10::base_dtor_3888b(this) }
}

impl rt::Destroy for SmallVector_u8_16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_u8_16) { SmallVector_u8_16::base_dtor_3888b(this) }
}

impl rt::Destroy for SmallVector_u8_220 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_u8_220) { SmallVector_u8_220::base_dtor_3888b(this) }
}

impl rt::Destroy for SmallVector_u8_232 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_u8_232) { SmallVector_u8_232::base_dtor_3888b(this) }
}

impl rt::Destroy for SmallVector_u8_255 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_u8_255) { SmallVector_u8_255::base_dtor_3888b(this) }
}

impl rt::Destroy for SmallVector_u8_402 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_u8_402) { SmallVector_u8_402::base_dtor_3888b(this) }
}

impl rt::Destroy for SmallVector_u8_652 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_u8_652) { SmallVector_u8_652::base_dtor_3888b(this) }
}

impl rt::Destroy for SmallVector_e194 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_e194) { SmallVector_e194::base_dtor_3888b(this) }
}

impl rt::Destroy for SmallVector_e044 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_e044) { SmallVector_e044::base_dtor_3888b(this) }
}

impl rt::Destroy for SmallVector_NonTrivial_i32_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_NonTrivial_i32_0) { SmallVector_NonTrivial_i32_0::base_dtor_835f5(this) }
}

impl rt::Destroy for SmallVector_NonTrivial_i32_10 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_NonTrivial_i32_10) { SmallVector_NonTrivial_i32_10::base_dtor_835f5(this) }
}

impl rt::Destroy for SmallVector_Float32_5 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_Float32_5) { SmallVector_Float32_5::base_dtor_3888b(this) }
}

impl rt::Destroy for SmallVector_Float32_9 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_Float32_9) { SmallVector_Float32_9::base_dtor_3888b(this) }
}

impl rt::Destroy for SmallVector_RegisterRepresentation_1 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_RegisterRepresentation_1) {
        SmallVector_RegisterRepresentation_1::base_dtor_3888b(this)
    }
}

impl rt::Destroy for SmallVector_RegisterRepresentation_3 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_RegisterRepresentation_3) {
        SmallVector_RegisterRepresentation_3::base_dtor_3888b(this)
    }
}

impl rt::Destroy for SmallVector_RegisterRepresentation_9 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_RegisterRepresentation_9) {
        SmallVector_RegisterRepresentation_9::base_dtor_3888b(this)
    }
}

impl rt::Destroy for base_SmallVector_LeafNode_ptr_64_b6966 {
    #[inline(always)]
    unsafe fn destroy(this: *mut base_SmallVector_LeafNode_ptr_64_b6966) {
        base_SmallVector_LeafNode_ptr_64_b6966::base_dtor_3888b(this)
    }
}

impl rt::Destroy for base_SmallVector_TreeNodeBase_ptr_64_d8f32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut base_SmallVector_TreeNodeBase_ptr_64_d8f32) {
        base_SmallVector_TreeNodeBase_ptr_64_d8f32::base_dtor_3888b(this)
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

impl rt::Destroy for base_SmallVector_LeafNode_ptr_64_3618c {
    #[inline(always)]
    unsafe fn destroy(this: *mut base_SmallVector_LeafNode_ptr_64_3618c) {
        base_SmallVector_LeafNode_ptr_64_3618c::base_dtor_3888b(this)
    }
}

impl rt::Destroy for base_SmallVector_TreeNodeBase_ptr_64_05fec {
    #[inline(always)]
    unsafe fn destroy(this: *mut base_SmallVector_TreeNodeBase_ptr_64_05fec) {
        base_SmallVector_TreeNodeBase_ptr_64_05fec::base_dtor_3888b(this)
    }
}

impl rt::Destroy for base_SmallVector_LeafNode_ptr_64_b2964 {
    #[inline(always)]
    unsafe fn destroy(this: *mut base_SmallVector_LeafNode_ptr_64_b2964) {
        base_SmallVector_LeafNode_ptr_64_b2964::base_dtor_3888b(this)
    }
}

impl rt::Destroy for base_SmallVector_TreeNodeBase_ptr_64_2ee1f {
    #[inline(always)]
    unsafe fn destroy(this: *mut base_SmallVector_TreeNodeBase_ptr_64_2ee1f) {
        base_SmallVector_TreeNodeBase_ptr_64_2ee1f::base_dtor_3888b(this)
    }
}

impl rt::Destroy for base_SmallVector_LeafNode_ptr_64_e3e59 {
    #[inline(always)]
    unsafe fn destroy(this: *mut base_SmallVector_LeafNode_ptr_64_e3e59) {
        base_SmallVector_LeafNode_ptr_64_e3e59::base_dtor_3888b(this)
    }
}

impl rt::Destroy for base_SmallVector_TreeNodeBase_ptr_64_f4281 {
    #[inline(always)]
    unsafe fn destroy(this: *mut base_SmallVector_TreeNodeBase_ptr_64_f4281) {
        base_SmallVector_TreeNodeBase_ptr_64_f4281::base_dtor_3888b(this)
    }
}

pub const base_kInlineSize_e62e5: usize = 0;

impl SmallVector_u8_220 {
    pub const base_kInlineSize_e220d: usize = 220;
}

impl SmallVector_u8_232 {
    pub const base_kInlineSize_f1ca9: usize = 232;
}

impl SmallVector_u8_255 {
    pub const base_kInlineSize_5b4ad: usize = 255;
}

impl SmallVector_u8_402 {
    pub const base_kInlineSize_2872a: usize = 402;
}

impl SmallVector_u8_652 {
    pub const base_kInlineSize_1b8c6: usize = 652;
}

pub const base_kInlineSize_b9ba5: usize = 9;

impl SmallVector_NonTrivial_i32_10 {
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
