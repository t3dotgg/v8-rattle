// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/objects-inl.h

use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::objects::casting::cast;
use crate::src::objects::heap_object::is_string;
use crate::src::objects::objects::Object;
use crate::src::objects::string::String;
use crate::src::objects::union::JSAny;
use rt::{Place as _, Ptr, Text as _};

impl Object {
    /// ES6 section 7.1.12 ToString
    #[inline]
    pub unsafe fn to_string_js_any_direct_handle(
        isolate: Ptr<Isolate>,
        input: DirectHandle<JSAny, Handle<JSAny>>,
    ) -> MaybeDirectHandle<String> {
        if is_string(input.deref().base) {
            return MaybeDirectHandle::from_direct_handle(cast::<String, JSAny, _, DirectHandle<String>>(input));
        }
        Self::convert_to_string_direct_handle(isolate, cast::<Self, JSAny, _, _>(input))
    }
}
