// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/objects-inl.h

use crate::include::v8_source_location::SourceLocation;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::DirectHandle_JSAny;
use crate::src::handles::maybe_handles::MaybeDirectHandle_String_;
use crate::src::objects::casting::{Cast_Object_JSAny_DirectHandle, Cast_String__JSAny_DirectHandle};
use crate::src::objects::heap_object::IsString;
use crate::src::objects::objects::Object;

impl Object {
    // static
    #[inline]
    pub unsafe fn ToString_JSAny_DirectHandle(
        isolate: *mut Isolate,
        input: DirectHandle_JSAny,
    ) -> MaybeDirectHandle_String_ {
        if IsString(input.op_deref().base) {
            return MaybeDirectHandle_String_::new_String__DirectHandle_String_(Cast_String__JSAny_DirectHandle(
                input,
                SourceLocation::CurrentIfDebug(),
            ));
        }
        Self::ConvertToString_DirectHandle(
            isolate,
            Cast_Object_JSAny_DirectHandle(input, SourceLocation::CurrentIfDebug()),
        )
    }
}
