// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-local-handle.h

use crate::include::v8_handle_base::IndirectHandleBase;
use crate::include::v8_internal::ValueHelper;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{
    HandleScope, LocalBase_Integer, LocalBase_Message, LocalBase_Object, LocalBase_Primitive, LocalBase_PrimitiveArray,
    LocalBase_Uint8Array, LocalBase_WasmModuleObject, Local_Integer, Local_Message, Local_Object, Local_Primitive,
    Local_PrimitiveArray, Local_Uint8Array, Local_WasmModuleObject, MaybeLocal_WasmModuleObject,
};
use crate::include::v8_message::Message;
use crate::include::v8_persistent_handle::PersistentBase_Message;

impl LocalBase_Object {
    #[inline(always)]
    pub unsafe fn new_WasmModuleObject(other: LocalBase_WasmModuleObject) -> Self { Self { base: other.base } }
}

impl LocalBase_Primitive {
    #[inline(always)]
    pub unsafe fn new_Integer(other: LocalBase_Integer) -> Self { Self { base: other.base } }
}

impl LocalBase_Uint8Array {
    #[inline(always)]
    pub unsafe fn new_Object(other: LocalBase_Object) -> Self { Self { base: other.base } }
}

impl LocalBase_Message {
    #[inline(always)]
    pub unsafe fn New(isolate: *mut Isolate, value: usize) -> Self {
        Self::new_usize_ptr(HandleScope::CreateHandle(isolate, value))
    }

    #[inline(always)]
    pub unsafe fn New_Message_ptr(isolate: *mut Isolate, that: *mut Message) -> Self {
        if ValueHelper::IsEmpty_Message(that) {
            return Self::new();
        }
        Self::New(isolate, ValueHelper::ValueAsAddress_Message(that))
    }
}

impl Local_PrimitiveArray {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: LocalBase_PrimitiveArray::new() } }
}

impl Local_Object {
    // *
    // Constructor for handling automatic up casting.
    // Ex. Local<Object> can be passed when Local<Value> is expected but not
    // the other way round.
    #[inline(always)]
    pub unsafe fn new_WasmModuleObject(that: Local_WasmModuleObject) -> Self {
        Self { base: LocalBase_Object::new_WasmModuleObject(that.base) }
    }
}

impl Local_Primitive {
    #[inline(always)]
    pub unsafe fn new_Integer(that: Local_Integer) -> Self {
        Self { base: LocalBase_Primitive::new_Integer(that.base) }
    }
}

impl Local_Uint8Array {
    // *
    // Cast a handle to a subclass, e.g. Local<Value> to Local<Object>.
    // This is only valid if the handle actually refers to a value of the
    // target type or if the handle is empty.
    #[inline(always)]
    pub unsafe fn Cast_Object(that: Local_Object) -> Self {
        Self::new_LocalBase_Uint8Array_ref(LocalBase_Uint8Array::new_Object(that.base))
    }
}

impl Local_Object {
    // *
    // Calling this is equivalent to Local<S>::Cast().
    // In particular, this is only valid if the handle actually refers to a value
    // of the target type or if the handle is empty.
    #[inline(always)]
    pub unsafe fn As_Uint8Array(self) -> Local_Uint8Array { Local_Uint8Array::Cast_Object(self) }
}

impl Local_Message {
    #[inline(always)]
    pub unsafe fn New_PersistentBase_Message_ref(isolate: *mut Isolate, that: *const PersistentBase_Message) -> Self {
        Self::New(isolate, IndirectHandleBase::value_Message_1(that as *const IndirectHandleBase))
    }

    #[inline(always)]
    pub unsafe fn New(isolate: *mut Isolate, that: *mut Message) -> Self {
        Self::new_LocalBase_Message_ref(LocalBase_Message::New_Message_ptr(isolate, that))
    }
}

// *
// A MaybeLocal<> is a wrapper around Local<> that enforces a check whether
// the Local<> is empty before it can be used.
//
// If an API method returns a MaybeLocal<>, the API method can potentially fail
// either because an exception is thrown, or because an exception is pending,
// e.g. because a previous API call threw an exception that hasn't been caught
// yet, or because a TerminateExecution exception was thrown. In that case, an
// empty MaybeLocal is returned.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeLocal_PrimitiveArray {
    pub local_: Local_PrimitiveArray,
}

impl MaybeLocal_PrimitiveArray {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { local_: Local_PrimitiveArray::new() } }

    // *
    // Implicitly construct MaybeLocal from Local.
    #[inline(always)]
    pub unsafe fn new_PrimitiveArray(that: Local_PrimitiveArray) -> Self { Self { local_: that } }
}

impl MaybeLocal_WasmModuleObject {
    // *
    // Converts this MaybeLocal<> to a Local<>. If this MaybeLocal<> is empty,
    // |false| is returned and |out| is assigned with nullptr.
    #[inline(always)]
    pub unsafe fn ToLocal_Object(this: *const Self, out: *mut Local_Object) -> bool {
        *out = Local_Object::new_WasmModuleObject((*this).local_);
        !(*this).IsEmpty()
    }
}
