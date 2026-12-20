// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/object-size-trait.h

use crate::include::cppgc::object_size_trait::BaseObjectSizeTrait;
use crate::test_::unittests::heap::cppgc::object_size_trait_unittest::{GCed, Mixin};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectSizeTrait_GCed_0 {
    pub _empty: u8,
}

impl ObjectSizeTrait_GCed_0 {
    #[inline]
    pub unsafe fn GetSize(object: *const GCed) -> usize {
        BaseObjectSizeTrait::GetObjectSizeForGarbageCollected(object as *const rt::c_void)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectSizeTrait_Mixin_1 {
    pub _empty: u8,
}

impl ObjectSizeTrait_Mixin_1 {
    #[inline]
    pub unsafe fn GetSize(object: *const Mixin) -> usize {
        BaseObjectSizeTrait::GetObjectSizeForGarbageCollectedMixin(object as *const rt::c_void)
    }
}
