// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/objects-inl.h

use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::Handle;
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::objects::casting::cast;
use crate::src::objects::object_predicates::is_smi_object;
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::objects::union::Number;

impl Object {
    /// ES6 section 7.1.4 ToInteger
    #[inline]
    pub unsafe fn to_integer_handle(isolate: *mut Isolate, input: Handle<Self>) -> MaybeHandle<Number> {
        if is_smi_object(input.deref_object()) {
            return MaybeHandle::from_handle::<Smi>(cast::<Handle<Self>, Handle<Smi>, Smi, Self>(input));
        }
        Self::convert_to_integer_handle(isolate, cast::<Handle<Self>, Handle<Self>, Self, Self>(input))
    }
}
