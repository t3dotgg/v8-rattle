// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/handles/global-handles-inl.h

use crate::include::v8_source_location::SourceLocation;
use crate::src::handles::global_handles::GlobalHandles;
use crate::src::handles::handles::Handle;
use crate::src::objects::casting::internal_Cast_T_SourceLocation_520_d4b93;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::objects::Object;
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_Object};

impl GlobalHandles {
    // Include the non-inl header before the rest of the headers.

    #[inline]
    pub unsafe fn Create_HeapObject(this: *mut Self, value: Tagged_HeapObject) -> Handle<HeapObject> {
        // The compiler should only pick this method if T is not Object.
        internal_Cast_T_SourceLocation_520_d4b93::<Object, HeapObject>(
            Self::Create_Tagged_Object(this, Tagged_Object::new_TaggedImpl_1_usize(value.base)),
            SourceLocation::CurrentIfDebug(),
        )
    }
}
