// Copyright 2011 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/handles/handles.h

use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::fixed_primitive_array::FixedDoubleArray;
use crate::src::objects::objects::Object;

impl DirectHandle<Object> {
    #[inline(always)]
    pub unsafe fn from_handle_fixed_array_base(handle: Handle<FixedArrayBase>) -> Self {
        Self { handle: Handle::<Object>::from_handle::<FixedArrayBase>(handle), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_fixed_double_array(handle: Handle<FixedDoubleArray>) -> Self {
        Self { handle: Handle::<Object>::from_handle::<FixedDoubleArray>(handle), _of: std::marker::PhantomData }
    }
}
