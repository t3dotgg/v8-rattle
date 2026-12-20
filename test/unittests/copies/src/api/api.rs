// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/api/api.h

use crate::include::v8_local_handle::Local;
use crate::include::v8_object::Object;
use crate::include::v8_primitive::String_;
use crate::src::api::api::Utils;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::js_objects::JSReceiver;

impl Utils {
    #[inline]
    pub unsafe fn FixedArrayToLocal_Handle_FixedArray(
        obj: Handle<FixedArray>,
    ) -> Local<crate::include::v8_data::FixedArray> {
        Self::FixedArrayToLocal(DirectHandle::<FixedArray>::internal_new_T_674_f08ef(obj))
    }

    #[inline]
    pub unsafe fn ToLocal_Handle_JSReceiver(obj: Handle<JSReceiver>) -> Local<Object> {
        Self::ToLocal_DirectHandle_JSReceiver(DirectHandle::<JSReceiver>::internal_new_T_674_f08ef(obj))
    }

    #[inline]
    pub unsafe fn OpenHandle_String__String_(handle: Local<String_>) -> Handle<crate::src::objects::string::String_> {
        Self::OpenHandle_String__ptr(Local::<String_>::op_deref(&raw const handle), false)
    }
}
