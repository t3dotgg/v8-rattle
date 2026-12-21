// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/hash-seed-wrapper-inl.h, src/objects/hash-seed-wrapper.h

use crate::src::numbers::hash_seed::HashSeedData;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::tagged_field::UnalignedValueMember;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashSeedWrapper {
    pub base: HeapObject,
    pub data: UnalignedValueMember<HashSeedData, 32>,
}

rt::derives!(HashSeedWrapper, base: HeapObject);

impl HashSeedWrapper {
    // Has to be the last include (doesn't have include guards):

    #[inline]
    pub unsafe fn data(&self) -> Ptr<HashSeedData> { self.data.address() }
}
