// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/tagged-member.h

use crate::include::cppgc::member::BasicMemberGCed;
use crate::test_::unittests::heap::cppgc::member_unittest::{GCed, TestTag1, TestTag2};
use rt::{Place as _, Ptr, Text as _};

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
    pub ptr: BasicMemberGCed,
}

impl TaggedUncompressedMember {
    pub const TAG_BIT: usize = 1;

    #[inline]
    pub unsafe fn construct(&self, p1: TestTag1, ptr: Ptr<GCed>) { self.ptr.construct(ptr); }

    #[inline]
    pub unsafe fn construct_test_tag2(&self, p1: TestTag2, ptr: Ptr<GCed>) {
        self.ptr.construct(Ptr::new((ptr.raw() as usize | Self::TAG_BIT) as *mut GCed));
    }

    #[inline]
    pub unsafe fn get_as_test_tag1(&self) -> Ptr<GCed> {
        let raw = self.ptr.get();
        raw
    }

    #[inline]
    pub unsafe fn get_as_test_tag2(&self) -> Ptr<GCed> { self.get_untagged() }

    #[inline]
    pub unsafe fn try_get_as_test_tag1(&self) -> Ptr<GCed> {
        let raw = self.ptr.get();
        if (raw.raw() as usize & Self::TAG_BIT) != 0 { Ptr::null() } else { raw }
    }

    #[inline]
    pub unsafe fn try_get_as_test_tag2(&self) -> Ptr<GCed> {
        let raw = self.ptr.get();
        if (raw.raw() as usize & Self::TAG_BIT) != 0 {
            Ptr::new((raw.raw() as usize & !Self::TAG_BIT) as *mut GCed)
        } else {
            Ptr::null()
        }
    }

    #[inline]
    pub unsafe fn get_untagged(&self) -> Ptr<GCed> {
        Ptr::new((self.ptr.get().raw() as usize & !Self::TAG_BIT) as *mut GCed)
    }

    #[inline]
    pub unsafe fn set_as_test_tag1(&self, pointee: Ptr<GCed>) { self.ptr.assign_ptr(pointee); }

    #[inline]
    pub unsafe fn set_as_test_tag2(&self, pointee: Ptr<GCed>) {
        self.ptr.assign_ptr(Ptr::new((pointee.raw() as usize | Self::TAG_BIT) as *mut GCed));
    }

    #[inline]
    pub unsafe fn is_test_tag1(&self) -> bool {
        let tag_set = (self.ptr.get().raw() as usize & Self::TAG_BIT) != 0;
        !tag_set
    }

    #[inline]
    pub unsafe fn is_test_tag2(&self) -> bool {
        let tag_set = (self.ptr.get().raw() as usize & Self::TAG_BIT) != 0;
        tag_set
    }
}
