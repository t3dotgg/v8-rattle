// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/handles/maybe-handles-inl.h

use crate::src::common::globals::HeapObjectReferenceType;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{Handle, direct_handle_tagged};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeObjectDirectHandle};
use crate::src::objects::objects::Object;
use crate::src::objects::tagged::{TaggedObject, TaggedSmi};
use rt::{Place as _, Ptr, Text as _};

impl MaybeObjectDirectHandle {
    #[inline]
    pub unsafe fn with_object_tagged_object(object: TaggedObject, isolate: Ptr<Isolate>) -> Self {
        let mut this = Self { reference_type: HeapObjectReferenceType::WEAK, handle: MaybeDirectHandle::new() };
        this.handle =
            MaybeDirectHandle::from_direct_handle_2(direct_handle_tagged::<Object, _, Handle<Object>>(object, isolate));
        this.reference_type = HeapObjectReferenceType::STRONG;
        this
    }

    #[inline]
    pub unsafe fn with_object_tagged_smi(object: TaggedSmi, isolate: Ptr<Isolate>) -> Self {
        let mut this = Self { reference_type: HeapObjectReferenceType::WEAK, handle: MaybeDirectHandle::new() };
        this.handle = MaybeDirectHandle::<Object>::from_direct_handle_smi(direct_handle_tagged(object, isolate));
        this.reference_type = HeapObjectReferenceType::STRONG;
        this
    }
}
