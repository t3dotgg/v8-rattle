// Copyright 2011 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/handles/handles.h

use std::marker::PhantomData;
use crate::src::handles::handles::{DirectHandle, Handle, Handle_2};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::fixed_primitive_array::FixedDoubleArray;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::objects::Object;
use crate::src::objects::union::JSAnyNotSmi;
use rt::{Place as _, Ptr, Text as _};

impl Handle_2<HeapObject> {
    /// Constructor for handling automatic up casting.
    /// Ex. Handle<JSFunction> can be passed when Handle<Object> is expected.
    #[inline(always)]
    pub unsafe fn from_handle_js_any_not_smi(handle: Handle<JSAnyNotSmi>) -> Self {
        Self { base: handle.base, _of: PhantomData }
    }
}

impl DirectHandle<Object, Handle<Object>> {
    #[inline(always)]
    pub unsafe fn from_handle_fixed_array_base(handle: Handle_2<FixedArrayBase>) -> Self {
        Self { handle: Handle::from_handle(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_fixed_double_array(handle: Handle_2<FixedDoubleArray>) -> Self {
        Self { handle: Handle::from_handle(handle), _of: PhantomData }
    }
}
