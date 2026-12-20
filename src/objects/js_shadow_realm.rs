// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/js-shadow-realm-inl.h, src/objects/js-shadow-realm.h

use crate::src::objects::js_objects::JSObject;
use crate::src::objects::objects::WriteBarrierMode;
use crate::src::objects::tagged::Tagged_NativeContext;
use crate::src::objects::tagged_field::TaggedMember_NativeContext;

impl JSShadowRealm {
    #[inline]
    pub unsafe fn native_context(this: *const Self) -> Tagged_NativeContext { (*this).native_context_.load() }

    #[inline]
    pub unsafe fn set_native_context(this: *mut Self, value: Tagged_NativeContext, mode: WriteBarrierMode) {
        TaggedMember_NativeContext::store(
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
