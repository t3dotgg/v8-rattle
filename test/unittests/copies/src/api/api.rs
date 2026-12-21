// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/api/api.h

use crate::include::v8_data;
use crate::include::v8_local_handle::Local;
use crate::include::v8_primitive::String;
use crate::src::api::api::Utils;
use crate::src::handles::handles::{DirectHandle, Handle_2};
use crate::src::objects::string;
use crate::src::objects::fixed_array::FixedArray;
use rt::{Place as _, Ptr, Text as _};

impl Utils {
    #[inline]
    pub unsafe fn fixed_array_to_local(obj: Handle_2<FixedArray>) -> Local<v8_data::FixedArray> {
        Self::fixed_array_to_local_direct_handle(DirectHandle::from_handle(obj))
    }

    #[inline]
    pub unsafe fn open_handle(handle: Local<String>) -> Handle_2<string::String> {
        Self::open_handle_ptr(handle.deref())
    }
}
