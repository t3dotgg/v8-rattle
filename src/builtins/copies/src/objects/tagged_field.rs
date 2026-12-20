// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/tagged-field-inl.h

use crate::src::objects::tagged::{Tagged_ClearedWeakValue, Tagged_MaybeObject};
use crate::src::objects::tagged_field::TaggedMember;
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::union::MaybeObject;

impl TaggedMember<MaybeObject> {
    #[inline]
    pub unsafe fn ctor_Tagged_ClearedWeakValue(this: *mut Self, value: Tagged_ClearedWeakValue) {
        *(this as *mut TaggedImpl<0, u32>) = TaggedImpl::<0, u32>::internal_new_bac49();
        Self::internal_store_no_write_barrier_T_c0591(this, Tagged_MaybeObject::new_Tagged_ClearedWeakValue(value));
    }
}
