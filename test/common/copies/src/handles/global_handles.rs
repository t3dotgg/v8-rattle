// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/handles/global-handles-inl.h

use crate::include::v8_source_location::SourceLocation;
use crate::src::handles::global_handles::GlobalHandles;
use crate::src::handles::handles::{
    Handle_JSFunction, Handle_JSReceiver, Handle_JSWeakMap, Handle_WasmGlobalObject, Handle_WasmInstanceObject,
    Handle_WasmMemoryObject, Handle_WasmTableObject,
};
use crate::src::objects::casting::{
    Cast_JSFunction_Object_Handle, Cast_JSReceiver_Object_Handle, Cast_WasmInstanceObject_Object_Handle,
};
use crate::src::objects::tagged::{
    Tagged_JSFunction, Tagged_JSReceiver, Tagged_JSWeakMap, Tagged_Object, Tagged_WasmGlobalObject,
    Tagged_WasmInstanceObject, Tagged_WasmMemoryObject, Tagged_WasmTableObject,
};
use crate::test_::common::copies::src::objects::casting::{
    Cast_JSWeakMap_Object_Handle, Cast_WasmGlobalObject_Object_Handle, Cast_WasmMemoryObject_Object_Handle,
    Cast_WasmTableObject_Object_Handle,
};

impl GlobalHandles {
    #[inline]
    pub unsafe fn Create_JSFunction(this: *mut Self, value: Tagged_JSFunction) -> Handle_JSFunction {
        // The compiler should only pick this method if T is not Object.
        Cast_JSFunction_Object_Handle(
            Self::Create_Tagged_Object(this, Tagged_Object::new_TaggedImpl_1_usize(value.base.base)),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn Create_JSReceiver(this: *mut Self, value: Tagged_JSReceiver) -> Handle_JSReceiver {
        // The compiler should only pick this method if T is not Object.
        Cast_JSReceiver_Object_Handle(
            Self::Create_Tagged_Object(this, Tagged_Object::new_TaggedImpl_1_usize(value.base.base)),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn Create_JSWeakMap(this: *mut Self, value: Tagged_JSWeakMap) -> Handle_JSWeakMap {
        // The compiler should only pick this method if T is not Object.
        Cast_JSWeakMap_Object_Handle(
            Self::Create_Tagged_Object(this, Tagged_Object::new_TaggedImpl_1_usize(value.base.base)),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn Create_WasmGlobalObject(this: *mut Self, value: Tagged_WasmGlobalObject) -> Handle_WasmGlobalObject {
        // The compiler should only pick this method if T is not Object.
        Cast_WasmGlobalObject_Object_Handle(
            Self::Create_Tagged_Object(this, Tagged_Object::new_TaggedImpl_1_usize(value.base.base)),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn Create_WasmInstanceObject(
        this: *mut Self,
        value: Tagged_WasmInstanceObject,
    ) -> Handle_WasmInstanceObject {
        // The compiler should only pick this method if T is not Object.
        Cast_WasmInstanceObject_Object_Handle(
            Self::Create_Tagged_Object(this, Tagged_Object::new_TaggedImpl_1_usize(value.base.base)),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn Create_WasmMemoryObject(this: *mut Self, value: Tagged_WasmMemoryObject) -> Handle_WasmMemoryObject {
        // The compiler should only pick this method if T is not Object.
        Cast_WasmMemoryObject_Object_Handle(
            Self::Create_Tagged_Object(this, Tagged_Object::new_TaggedImpl_1_usize(value.base.base)),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn Create_WasmTableObject(this: *mut Self, value: Tagged_WasmTableObject) -> Handle_WasmTableObject {
        // The compiler should only pick this method if T is not Object.
        Cast_WasmTableObject_Object_Handle(
            Self::Create_Tagged_Object(this, Tagged_Object::new_TaggedImpl_1_usize(value.base.base)),
            SourceLocation::CurrentIfDebug(),
        )
    }
}
