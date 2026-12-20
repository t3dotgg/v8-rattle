// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-local-handle.h

use crate::include::v8_array_buffer::{ArrayBuffer, ArrayBufferBase};
use crate::include::v8_data::Data;
use crate::include::v8_local_handle::{EscapableHandleScope, Local, LocalBase, MaybeLocal};
use crate::include::v8_object::Private;
use crate::include::v8_persistent_handle::{Persistent, PersistentBase};
use crate::include::v8_primitive::{Int32, Number, PrimitiveArray, String};
use crate::include::v8_script::Module;
use crate::include::v8_typed_array::{
    Float32Array, Float64Array, Int16Array, Int32Array, Int8Array, Uint16Array, Uint32Array, Uint8ClampedArray,
};
use crate::include::v8_value::Value;

impl Local<Data> {
    /// *
    /// Constructor for handling automatic up casting.
    /// Ex. Local<Object> can be passed when Local<Value> is expected but not
    /// the other way round.
    #[inline(always)]
    pub unsafe fn from_local_module(that: Local<Module>) -> Self {
        Self { base: LocalBase::<Data>::from_local_base::<Module>(that.base), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_local_private(that: Local<Private>) -> Self {
        Self { base: LocalBase::<Data>::from_local_base::<Private>(that.base), _of: std::marker::PhantomData }
    }

    /// *
    /// Calling this is equivalent to Local<S>::Cast().
    /// In particular, this is only valid if the handle actually refers to a value
    /// of the target type or if the handle is empty.
    #[inline(always)]
    pub unsafe fn as_primitive_array(self) -> Local<PrimitiveArray> { Local::<PrimitiveArray>::cast_data(self) }
}

impl Local<Value> {
    #[inline(always)]
    pub unsafe fn from_local_array_buffer_base(that: Local<ArrayBufferBase>) -> Self {
        Self { base: LocalBase::<Value>::from_local_base::<ArrayBufferBase>(that.base), _of: std::marker::PhantomData }
    }

    /// *
    /// Cast a handle to a subclass, e.g. Local<Value> to Local<Object>.
    /// This is only valid if the handle actually refers to a value of the
    /// target type or if the handle is empty.
    #[inline(always)]
    pub unsafe fn cast_string(that: Local<String>) -> Self {
        Self::with_other(LocalBase::<Value>::from_local_base::<String>(that.base))
    }

    #[inline(always)]
    pub unsafe fn as_float32_array(self) -> Local<Float32Array> { Local::<Float32Array>::cast(self) }

    #[inline(always)]
    pub unsafe fn as_float64_array(self) -> Local<Float64Array> { Local::<Float64Array>::cast(self) }

    #[inline(always)]
    pub unsafe fn as_int16_array(self) -> Local<Int16Array> { Local::<Int16Array>::cast(self) }

    #[inline(always)]
    pub unsafe fn as_int32_array(self) -> Local<Int32Array> { Local::<Int32Array>::cast(self) }

    #[inline(always)]
    pub unsafe fn as_int8_array(self) -> Local<Int8Array> { Local::<Int8Array>::cast(self) }

    #[inline(always)]
    pub unsafe fn as_uint16_array(self) -> Local<Uint16Array> { Local::<Uint16Array>::cast(self) }

    #[inline(always)]
    pub unsafe fn as_uint32_array(self) -> Local<Uint32Array> { Local::<Uint32Array>::cast(self) }

    #[inline(always)]
    pub unsafe fn as_uint8_clamped_array(self) -> Local<Uint8ClampedArray> { Local::<Uint8ClampedArray>::cast(self) }
}

impl Local<String> {
    #[inline(always)]
    pub unsafe fn ne_string(this: *const Self, that: *const Persistent<String>) -> bool {
        !Self::eq_persistent_base(this, that as *const PersistentBase<String>)
    }
}

impl Local<ArrayBuffer> {
    #[inline(always)]
    pub unsafe fn cast_array_buffer_base(that: Local<ArrayBufferBase>) -> Self {
        Self::with_other(LocalBase::<ArrayBuffer>::from_local_base::<ArrayBufferBase>(that.base))
    }
}

impl Local<Int32> {
    #[inline(always)]
    pub unsafe fn cast_number(that: Local<Number>) -> Self {
        Self::with_other(LocalBase::<Int32>::from_local_base::<Number>(that.base))
    }
}

impl EscapableHandleScope {
    #[inline(always)]
    pub unsafe fn escape_maybe(this: *mut Self, value: MaybeLocal<String>) -> MaybeLocal<String> {
        MaybeLocal::<String>::from_local(Self::escape::<String>(this, value.from_maybe(Local::<String>::new())))
    }
}
