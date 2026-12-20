// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/objects-inl.h

use crate::include::v8_source_location::SourceLocation;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::Handle;
use crate::src::handles::maybe_handles::MaybeHandle_Number;
use crate::src::objects::casting::internal_Cast_T_SourceLocation_520_d4b93;
use crate::src::objects::object_predicates::IsSmi_Tagged_Object;
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;

impl Object {
    /// ES6 section 7.1.4 ToInteger
    #[inline]
    pub unsafe fn ToInteger_Object_Handle(isolate: *mut Isolate, input: Handle<Self>) -> MaybeHandle_Number {
        if IsSmi_Tagged_Object(input.internal_op_deref_const_2e33d()) {
            return MaybeHandle_Number::new_T_39::<Smi>(internal_Cast_T_SourceLocation_520_d4b93::<Self, Smi>(
                input,
                SourceLocation::CurrentIfDebug(),
            ));
        }
        Self::ConvertToInteger_Handle(
            isolate,
            internal_Cast_T_SourceLocation_520_d4b93::<Self, Self>(input, SourceLocation::CurrentIfDebug()),
        )
    }
}
