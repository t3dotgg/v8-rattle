// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/handles/global-handles-inl.h

use crate::src::handles::global_handles::GlobalHandles;
use crate::src::handles::handles::Handle_2;
use crate::src::objects::casting::cast;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::objects::Object;
use crate::src::objects::tagged::{TaggedHeapObject, TaggedObject};
use rt::{Place as _, Ptr, Text as _};

impl GlobalHandles {
    // Include the non-inl header before the rest of the headers.

    #[inline]
    pub unsafe fn create_heap_object(&self, value: TaggedHeapObject) -> Handle_2<HeapObject> {
        // The compiler should only pick this method if T is not Object.
        cast::<HeapObject, Object, _, _>(self.create_object(TaggedObject::from_tagged_impl(value.base)))
    }
}
