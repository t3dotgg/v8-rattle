// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/tagged-field-inl.h

use crate::src::common::ptr_compr::V8HeapCompressionScheme;
use crate::src::objects::tagged::Tagged_CppGCManagedBase;
use crate::src::objects::tagged_field::TaggedMember_CppGCManagedBase;

impl TaggedMember_CppGCManagedBase {
    // static
    #[inline]
    pub unsafe fn tagged_to_full(tagged_value: u32) -> usize { V8HeapCompressionScheme::DecompressTagged(tagged_value) }

    #[inline]
    pub unsafe fn load(self) -> Tagged_CppGCManagedBase {
        Tagged_CppGCManagedBase::new(Self::tagged_to_full(self.base.ptr()))
    }
}
