// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/handles/global-handles-inl.h

use crate::src::handles::global_handles::GlobalHandles;
use crate::src::handles::handles::Handle;
use crate::src::objects::casting::cast;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::objects::Object;
use crate::src::objects::tagged::{TaggedHeapObject, TaggedObject};

impl GlobalHandles {
    // Include the non-inl header before the rest of the headers.

    #[inline]
    pub unsafe fn create_heap_object(this: *mut Self, value: TaggedHeapObject) -> Handle<HeapObject> {
        // The compiler should only pick this method if T is not Object.
        cast::<Handle<Object>, Handle<HeapObject>, HeapObject, Object>(Self::create_object(
            this,
            TaggedObject::from_tagged_impl(value.base),
        ))
    }
}
