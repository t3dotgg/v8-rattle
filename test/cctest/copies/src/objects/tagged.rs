// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/tagged.h

use crate::src::objects::tagged::{Tagged_DataHandler, Tagged_MaybeObject};
use crate::src::objects::tagged_impl::TaggedImpl_0_usize;

impl Tagged_MaybeObject {
    // Implicit conversion for subclasses.
    #[inline(always)]
    pub unsafe fn new_DataHandler(other: Tagged_DataHandler) -> Self {
        Self { base: TaggedImpl_0_usize::new_usize(other.base.base.ptr()) }
    }
}
