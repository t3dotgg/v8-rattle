// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/js-shadow-realm-inl.h, src/objects/js-shadow-realm.h

use crate::src::objects::contexts::NativeContext;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::objects::WriteBarrierMode;
use crate::src::objects::tagged::{Tagged_HeapObject, internal_Tagged_c3d49};
use crate::src::objects::tagged_field::TaggedMember_NativeContext;

impl JSShadowRealm {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    pub unsafe fn native_context(this: *const Self) -> internal_Tagged_c3d49<NativeContext, Tagged_HeapObject> {
        (*this).native_context_.internal_load_const_2c95f()
    }

    #[inline]
    pub unsafe fn set_native_context(
        this: *mut Self,
        value: internal_Tagged_c3d49<NativeContext, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_NativeContext::internal_store_HeapObject_ptr_T_WriteBarrierMode_a9ac1(
            &raw mut (*this).native_context_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSShadowRealm {
    pub base: JSObject,
    pub native_context_: TaggedMember_NativeContext,
}
