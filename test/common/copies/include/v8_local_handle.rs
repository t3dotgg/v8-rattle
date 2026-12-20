// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-local-handle.h

use crate::include::v8_local_handle::{
    LocalBase_Context, LocalBase_Int32, LocalBase_Integer, LocalBase_Value, Local_Context, Local_Function, Local_Int32,
    Local_Integer, Local_Module, Local_Value, MaybeLocal_Module,
};
use crate::src::api::api::ToLocalEmpty;

impl LocalBase_Int32 {
    #[inline(always)]
    pub unsafe fn new_Integer(other: LocalBase_Integer) -> Self { Self { base: other.base } }
}

impl LocalBase_Integer {
    #[inline(always)]
    pub unsafe fn new_Int32(other: LocalBase_Int32) -> Self { Self { base: other.base } }
}

impl LocalBase_Value {
    #[inline(always)]
    pub unsafe fn new_Context(other: LocalBase_Context) -> Self { Self { base: other.base } }
}

impl Local_Integer {
    // *
    // Constructor for handling automatic up casting.
    // Ex. Local<Object> can be passed when Local<Value> is expected but not
    // the other way round.
    #[inline(always)]
    pub unsafe fn new_Int32(that: Local_Int32) -> Self { Self { base: LocalBase_Integer::new_Int32(that.base) } }
}

impl Local_Int32 {
    // *
    // Cast a handle to a subclass, e.g. Local<Value> to Local<Object>.
    // This is only valid if the handle actually refers to a value of the
    // target type or if the handle is empty.
    #[inline(always)]
    pub unsafe fn Cast_Integer(that: Local_Integer) -> Self {
        Self::new_LocalBase_Int32_ref(LocalBase_Int32::new_Integer(that.base))
    }
}

impl Local_Integer {
    // *
    // Calling this is equivalent to Local<S>::Cast().
    // In particular, this is only valid if the handle actually refers to a value
    // of the target type or if the handle is empty.
    #[inline(always)]
    pub unsafe fn As_Int32(self) -> Local_Int32 { Local_Int32::Cast_Integer(self) }
}

impl Local_Context {
    // Unsafe cast, should be avoided.
    #[inline(always)]
    pub unsafe fn UnsafeAs_Value(this: *const Self) -> Local_Value {
        Local_Value::new_LocalBase_Value_ref(LocalBase_Value::new_Context((*this).base))
    }
}

impl Local_Function {
    #[inline(always)]
    pub unsafe fn UnsafeAs_Value(this: *const Self) -> Local_Value {
        Local_Value::new_LocalBase_Value_ref(LocalBase_Value::new_Function((*this).base))
    }
}

impl MaybeLocal_Module {
    #[inline(always)]
    pub unsafe fn ToLocalChecked(this: *mut Self) -> Local_Module {
        if (*this).IsEmpty() {
            ToLocalEmpty();
        }
        (*this).local_
    }
}
