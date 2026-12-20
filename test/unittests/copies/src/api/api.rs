// Copyright 2012 the V8 project authors. All rights reserved.
// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/api/api-inl.h, src/api/api.h

use crate::include::v8_handle_base::IndirectHandleBase;
use crate::include::v8_local_handle::{Local_FixedArray, Local_Object, Local_String_, Local_Value};
use crate::include::v8_persistent_handle::PersistentBase_Message;
use crate::src::api::api::Utils;
use crate::src::handles::handles::{
    DirectHandle_FixedArray, DirectHandle_JSReceiver, DirectHandle_WasmMemoryObject, Handle_FixedArray,
    Handle_JSReceiver, Handle_Object, Handle_String_, indirect_handle_WasmMemoryObject,
};

impl Utils {
    #[inline]
    pub unsafe fn Convert_WasmMemoryObject_Value(obj: DirectHandle_WasmMemoryObject) -> Local_Value {
        // This simply uses the location of the indirect handle wrapped inside a
        // "fake" direct handle.
        Local_Value::FromSlot(indirect_handle_WasmMemoryObject(obj).base.location())
    }

    #[inline]
    pub unsafe fn FixedArrayToLocal_Handle_FixedArray(obj: Handle_FixedArray) -> Local_FixedArray {
        Self::FixedArrayToLocal(DirectHandle_FixedArray::new_FixedArray(obj))
    }

    #[inline]
    pub unsafe fn ToLocal_Handle_JSReceiver(obj: Handle_JSReceiver) -> Local_Object {
        Self::ToLocal_DirectHandle_JSReceiver(DirectHandle_JSReceiver::new_JSReceiver(obj))
    }

    #[inline]
    pub unsafe fn OpenPersistent_Message(persistent: *const PersistentBase_Message) -> Handle_Object {
        Handle_Object::new_usize_ptr(*IndirectHandleBase::slot_const(persistent as *const IndirectHandleBase))
    }

    #[inline]
    pub unsafe fn OpenHandle_String__String_(handle: Local_String_) -> Handle_String_ {
        Self::OpenHandle_String__ptr(Local_String_::op_deref(&raw const handle), false)
    }
}
