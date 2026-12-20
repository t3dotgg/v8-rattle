// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/tagged-member.h

use crate::include::cppgc::member::BasicMemberGCedStrongMemberTagDijkstraWriteBarrierPolicy_9;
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
pub struct TaggedUncompressedMember {
    pub ptr: BasicMemberGCedStrongMemberTagDijkstraWriteBarrierPolicy_9,
}

impl TaggedUncompressedMember {
    pub const TAG_BIT: usize = 1;

    #[inline]
    pub unsafe fn construct(this: *mut Self, p1: TestTag1, ptr: *mut GCed) {
        BasicMemberGCedStrongMemberTagDijkstraWriteBarrierPolicy_9::construct(&raw mut (*this).ptr, ptr);
    }

    #[inline]
    pub unsafe fn construct_test_tag2(this: *mut Self, p1: TestTag2, ptr: *mut GCed) {
        BasicMemberGCedStrongMemberTagDijkstraWriteBarrierPolicy_9::construct(
            &raw mut (*this).ptr,
            (ptr as usize | Self::TAG_BIT) as *mut GCed,
        );
    }

    #[inline]
    pub unsafe fn get_as_test_tag1(this: *const Self) -> *mut GCed {
        let raw = BasicMemberGCedStrongMemberTagDijkstraWriteBarrierPolicy_9::get(&raw const (*this).ptr);
        raw
    }

    #[inline]
    pub unsafe fn get_as_test_tag2(this: *const Self) -> *mut GCed { Self::get_untagged(this) }

    #[inline]
    pub unsafe fn try_get_as_test_tag1(this: *const Self) -> *mut GCed {
        let raw = BasicMemberGCedStrongMemberTagDijkstraWriteBarrierPolicy_9::get(&raw const (*this).ptr);
        if (raw as usize & Self::TAG_BIT) != 0 { std::ptr::null_mut::<GCed>() } else { raw }
    }

    #[inline]
    pub unsafe fn try_get_as_test_tag2(this: *const Self) -> *mut GCed {
        let raw = BasicMemberGCedStrongMemberTagDijkstraWriteBarrierPolicy_9::get(&raw const (*this).ptr);
        if (raw as usize & Self::TAG_BIT) != 0 {
            (raw as usize & !Self::TAG_BIT) as *mut GCed
        } else {
            std::ptr::null_mut::<GCed>()
        }
    }

    #[inline]
    pub unsafe fn get_untagged(this: *const Self) -> *mut GCed {
        (BasicMemberGCedStrongMemberTagDijkstraWriteBarrierPolicy_9::get(&raw const (*this).ptr) as usize
            & !Self::TAG_BIT) as *mut GCed
    }

    #[inline]
    pub unsafe fn set_as_test_tag1(this: *mut Self, pointee: *mut GCed) {
        BasicMemberGCedStrongMemberTagDijkstraWriteBarrierPolicy_9::assign_ptr(&raw mut (*this).ptr, pointee);
    }

    #[inline]
    pub unsafe fn set_as_test_tag2(this: *mut Self, pointee: *mut GCed) {
        BasicMemberGCedStrongMemberTagDijkstraWriteBarrierPolicy_9::assign_ptr(
            &raw mut (*this).ptr,
            (pointee as usize | Self::TAG_BIT) as *mut GCed,
        );
    }

    #[inline]
    pub unsafe fn is_test_tag1(this: *const Self) -> bool {
        let tag_set = (BasicMemberGCedStrongMemberTagDijkstraWriteBarrierPolicy_9::get(&raw const (*this).ptr)
            as usize
            & Self::TAG_BIT)
            != 0;
        !tag_set
    }

    #[inline]
    pub unsafe fn is_test_tag2(this: *const Self) -> bool {
        let tag_set = (BasicMemberGCedStrongMemberTagDijkstraWriteBarrierPolicy_9::get(&raw const (*this).ptr)
            as usize
            & Self::TAG_BIT)
            != 0;
        tag_set
    }
}
