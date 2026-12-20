// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-local-handle.h

use crate::include::v8_container::Map;
use crate::include::v8_local_handle::{Local, LocalBase, LocalVector};
use crate::include::v8_object::Object;
use crate::include::v8_primitive::{Number, Uint32};
use crate::include::v8_value::Value;
use crate::include::v8_wasm::WasmModuleObject;
use crate::lib::vector::VectorValueLocalUncheckedAllocator;

impl Local<Number> {
    /// *
    /// Cast a handle to a subclass, e.g. Local<Value> to Local<Object>.
    /// This is only valid if the handle actually refers to a value of the
    /// target type or if the handle is empty.
    #[inline(always)]
    pub unsafe fn cast_uint32(that: Local<Uint32>) -> Self {
        Self::with_other(LocalBase::<Number>::from_local_base::<Uint32>(that.base))
    }
}

impl Local<Object> {
    #[inline(always)]
    pub unsafe fn cast_map(that: Local<Map>) -> Self {
        Self::with_other(LocalBase::<Object>::from_local_base::<Map>(that.base))
    }

    /// *
    /// Calling this is equivalent to Local<S>::Cast().
    /// In particular, this is only valid if the handle actually refers to a value
    /// of the target type or if the handle is empty.
    #[inline(always)]
    pub unsafe fn as_wasm_module_object(self) -> Local<WasmModuleObject> {
        Local::<WasmModuleObject>::cast_object(self)
    }
}

impl LocalVector<Value> {
    #[inline]
    pub unsafe fn clear(this: *mut Self) { VectorValueLocalUncheckedAllocator::clear(&raw mut (*this).backing); }
}
