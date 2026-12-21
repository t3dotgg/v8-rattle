// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/object-size-trait.h

use crate::include::cppgc::object_size_trait::BaseObjectSizeTrait;
use crate::test_::unittests::heap::cppgc::object_size_trait_unittest::{GCed, Mixin};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectSizeTraitGCed {
    pub _empty: u8,
}

impl ObjectSizeTraitGCed {
    #[inline]
    pub unsafe fn get_size(object: Ptr<GCed>) -> usize {
        BaseObjectSizeTrait::get_object_size_for_garbage_collected(object.cast())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectSizeTraitMixin {
    pub _empty: u8,
}

impl ObjectSizeTraitMixin {
    #[inline]
    pub unsafe fn get_size(object: Ptr<Mixin>) -> usize {
        BaseObjectSizeTrait::get_object_size_for_garbage_collected_mixin(object.cast())
    }
}
