// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/objects-inl.h

use crate::include::v8_source_location::SourceLocation;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::Handle_Object;
use crate::src::handles::maybe_handles::MaybeHandle_Number;
use crate::src::objects::casting::{Cast_Object_Object_Handle, Cast_Smi_Object_Handle};
use crate::src::objects::object_predicates::IsSmi_Tagged_Object;
use crate::src::objects::objects::Object;

impl Object {
    // static
    #[inline]
    pub unsafe fn ToInteger_Object_Handle(isolate: *mut Isolate, input: Handle_Object) -> MaybeHandle_Number {
        if IsSmi_Tagged_Object(input.op_deref()) {
            return MaybeHandle_Number::new_Smi(Cast_Smi_Object_Handle(input, SourceLocation::CurrentIfDebug()));
        }
        Self::ConvertToInteger_Handle(isolate, Cast_Object_Object_Handle(input, SourceLocation::CurrentIfDebug()))
    }
}
