// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/handles/global-handles-inl.h

use crate::include::v8_source_location::SourceLocation;
use crate::src::handles::global_handles::GlobalHandles;
use crate::src::handles::handles::{Handle_Code, Handle_HeapObject, Handle_JSObject};
use crate::src::objects::casting::{Cast_HeapObject_Object_Handle, Cast_JSObject_Object_Handle};
use crate::src::objects::tagged::{Tagged_Code, Tagged_HeapObject, Tagged_JSObject, Tagged_Object};
use crate::test_::unittests::copies::src::handles::handles::Handle_Managed_WithSharedManagedTag;
use crate::test_::unittests::copies::src::objects::casting::{Cast_cdfe, TrustedCast_Code_Object_Handle};
use crate::test_::unittests::copies::src::objects::tagged::Tagged_Managed_WithSharedManagedTag;

impl GlobalHandles {
    #[inline]
    pub unsafe fn Create_Code(this: *mut Self, value: Tagged_Code) -> Handle_Code {
        // The compiler should only pick this method if T is not Object.
        TrustedCast_Code_Object_Handle(
            Self::Create_Tagged_Object(this, Tagged_Object::new_TaggedImpl_1_usize(value.base.base)),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn Create_HeapObject(this: *mut Self, value: Tagged_HeapObject) -> Handle_HeapObject {
        // The compiler should only pick this method if T is not Object.
        Cast_HeapObject_Object_Handle(
            Self::Create_Tagged_Object(this, Tagged_Object::new_TaggedImpl_1_usize(value.base)),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn Create_JSObject(this: *mut Self, value: Tagged_JSObject) -> Handle_JSObject {
        // The compiler should only pick this method if T is not Object.
        Cast_JSObject_Object_Handle(
            Self::Create_Tagged_Object(this, Tagged_Object::new_TaggedImpl_1_usize(value.base.base)),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn Create_Managed_WithSharedManagedTag(
        this: *mut Self,
        value: Tagged_Managed_WithSharedManagedTag,
    ) -> Handle_Managed_WithSharedManagedTag {
        // The compiler should only pick this method if T is not Object.
        Cast_cdfe(
            Self::Create_Tagged_Object(this, Tagged_Object::new_TaggedImpl_1_usize(value.base.base)),
            SourceLocation::CurrentIfDebug(),
        )
    }
}
