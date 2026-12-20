// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/api/api.h

use crate::include::v8_data::Data;
use crate::include::v8_local_handle::Local;
use crate::src::api::api::Utils;
use crate::src::handles::handles::DirectHandle;
use crate::src::objects::objects::Object;

impl Utils {
    #[inline]
    pub unsafe fn OpenDirectHandle_Data_Object(handle: Local<Data>) -> DirectHandle<Object> {
        Self::OpenDirectHandle_Data_ptr(Local::<Data>::op_deref(&raw const handle), false)
    }
}
