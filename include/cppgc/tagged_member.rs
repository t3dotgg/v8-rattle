// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/tagged-member.h

use crate::include::cppgc::member::BasicMember_GCed_89ac;
use crate::test_::unittests::heap::cppgc::member_unittest::{GCed, TestTag1, TestTag2};

/// The class allows to store a Member along with a single bit tag. It uses
/// distinct tag types, Tag1 and Tag2, to represent the two states of the tag.
/// The tag is stored in the least significant bit of the pointer.
///
/// Example usage:
///   struct ParentTag {};
///   struct ShadowHostTag {};
///
///   /* Constructs a member with the pointer to parent tag: */
///   TaggedUncompressedMember<Node, ParentTag, ShadowHostTag>
///       m(ParentTag{}, parent);
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedUncompressedMember_GCed_TestTag1_TestTag2 {
    pub ptr_: BasicMember_GCed_89ac,
}

impl TaggedUncompressedMember_GCed_TestTag1_TestTag2 {
    pub const kTagBit: usize = 1;

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: TestTag1, ptr: *mut GCed) {
        BasicMember_GCed_89ac::internal_ctor_GCed_ptr_3a504(&raw mut (*this).ptr_, ptr);
    }

    #[inline]
    pub unsafe fn ctor_TestTag2(this: *mut Self, p1: TestTag2, ptr: *mut GCed) {
        BasicMember_GCed_89ac::internal_ctor_GCed_ptr_3a504(
            &raw mut (*this).ptr_,
            (ptr as usize | Self::kTagBit) as *mut GCed,
        );
    }

    #[inline]
    pub unsafe fn GetAs_TestTag1(this: *const Self) -> *mut GCed {
        let raw = BasicMember_GCed_89ac::internal_Get_const_669eb(&raw const (*this).ptr_);
        raw
    }

    #[inline]
    pub unsafe fn GetAs_TestTag2(this: *const Self) -> *mut GCed { Self::GetUntagged(this) }

    #[inline]
    pub unsafe fn TryGetAs_TestTag1(this: *const Self) -> *mut GCed {
        let raw = BasicMember_GCed_89ac::internal_Get_const_669eb(&raw const (*this).ptr_);
        if (raw as usize & Self::kTagBit) != 0 { std::ptr::null_mut::<GCed>() } else { raw }
    }

    #[inline]
    pub unsafe fn TryGetAs_TestTag2(this: *const Self) -> *mut GCed {
        let raw = BasicMember_GCed_89ac::internal_Get_const_669eb(&raw const (*this).ptr_);
        if (raw as usize & Self::kTagBit) != 0 {
            (raw as usize & !Self::kTagBit) as *mut GCed
        } else {
            std::ptr::null_mut::<GCed>()
        }
    }

    #[inline]
    pub unsafe fn GetUntagged(this: *const Self) -> *mut GCed {
        (BasicMember_GCed_89ac::internal_Get_const_669eb(&raw const (*this).ptr_) as usize & !Self::kTagBit)
            as *mut GCed
    }

    #[inline]
    pub unsafe fn SetAs_TestTag1(this: *mut Self, pointee: *mut GCed) {
        BasicMember_GCed_89ac::internal_op_assign_T_4d667(&raw mut (*this).ptr_, pointee);
    }

    #[inline]
    pub unsafe fn SetAs_TestTag2(this: *mut Self, pointee: *mut GCed) {
        BasicMember_GCed_89ac::internal_op_assign_T_4d667(
            &raw mut (*this).ptr_,
            (pointee as usize | Self::kTagBit) as *mut GCed,
        );
    }

    #[inline]
    pub unsafe fn Is_TestTag1(this: *const Self) -> bool {
        let tag_set =
            (BasicMember_GCed_89ac::internal_Get_const_669eb(&raw const (*this).ptr_) as usize & Self::kTagBit) != 0;
        !tag_set
    }

    #[inline]
    pub unsafe fn Is_TestTag2(this: *const Self) -> bool {
        let tag_set =
            (BasicMember_GCed_89ac::internal_Get_const_669eb(&raw const (*this).ptr_) as usize & Self::kTagBit) != 0;
        tag_set
    }
}
