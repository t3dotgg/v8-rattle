// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-internal.h

use crate::include::v8_handle_base::IndirectHandleBase;
use crate::include::v8_internal::{HandleHelper, ValueHelper};
use crate::include::v8_local_handle::{Local_ArrayBuffer, Local_SharedArrayBuffer, Local_WasmModuleObject};
use crate::include::v8_message::Message;
use crate::include::v8_persistent_handle::{
    Global_Promise, PersistentBase_ArrayBuffer, PersistentBase_Module, PersistentBase_SharedArrayBuffer,
    PersistentBase_WasmModuleObject,
};
use crate::include::v8_promise::Promise;

impl ValueHelper {
    // Returns a handle's "value" for all kinds of abstract handles. For Local,
    // it is equivalent to `*handle`. The variadic parameters support handle
    // types with extra type parameters, like `Persistent<T, M>`.
    #[inline(always)]
    pub unsafe fn HandleAsValue_Global_Promise(handle: *const Global_Promise) -> *mut Promise {
        IndirectHandleBase::value_Promise_0(&raw const (*handle).base.base)
    }

    #[inline(always)]
    pub unsafe fn SlotAsValue_Message_1_usize(slot: *mut usize) -> *mut Message { slot as *mut Message }
}

impl HandleHelper {
    // *
    // Checks whether two handles are equal.
    // They are equal iff they are both empty or they are both non-empty and the
    // objects to which they refer are physically equal.
    //
    // If both handles refer to JS objects, this is the same as strict equality.
    // For primitives, such as numbers or strings, a `false` return value does not
    // indicate that the values aren't equal in the JavaScript sense.
    // Use `Value::StrictEquals()` to check primitives for equality.
    #[inline(always)]
    pub unsafe fn EqualHandles_90ed(lhs: *const PersistentBase_ArrayBuffer, rhs: *const Local_ArrayBuffer) -> bool {
        if (*lhs).base.IsEmpty() {
            return (*rhs).base.base.IsEmpty();
        }
        if (*rhs).base.base.IsEmpty() {
            return false;
        }
        (*lhs).base.ptr() == (*rhs).base.base.ptr()
    }

    #[inline(always)]
    pub unsafe fn EqualHandles_28af(lhs: *const PersistentBase_Module, rhs: *const PersistentBase_Module) -> bool {
        if (*lhs).base.IsEmpty() {
            return (*rhs).base.IsEmpty();
        }
        if (*rhs).base.IsEmpty() {
            return false;
        }
        (*lhs).base.ptr() == (*rhs).base.ptr()
    }

    #[inline(always)]
    pub unsafe fn EqualHandles_e879(
        lhs: *const PersistentBase_SharedArrayBuffer,
        rhs: *const Local_SharedArrayBuffer,
    ) -> bool {
        if (*lhs).base.IsEmpty() {
            return (*rhs).base.base.IsEmpty();
        }
        if (*rhs).base.base.IsEmpty() {
            return false;
        }
        (*lhs).base.ptr() == (*rhs).base.base.ptr()
    }

    #[inline(always)]
    pub unsafe fn EqualHandles_ed34(
        lhs: *const PersistentBase_WasmModuleObject,
        rhs: *const Local_WasmModuleObject,
    ) -> bool {
        if (*lhs).base.IsEmpty() {
            return (*rhs).base.base.IsEmpty();
        }
        if (*rhs).base.base.IsEmpty() {
            return false;
        }
        (*lhs).base.ptr() == (*rhs).base.base.ptr()
    }
}
