// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-object.h

use crate::include::v8_internal::ValueHelper;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local_Object;
use crate::include::v8_object::{Object, Object_Wrappable};

impl Object {
    // static
    #[inline(always)]
    pub unsafe fn Wrap_28416(isolate: *mut Isolate, wrapper: *const Local_Object, wrappable: *mut Object_Wrappable) {
        let obj = ValueHelper::ValueAsAddress_Object(Local_Object::op_deref(wrapper));
        Self::Wrap(isolate, obj, 28416, wrappable as *mut rt::c_void);
    }
}
