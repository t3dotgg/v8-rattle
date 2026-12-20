// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-local-handle.h

use crate::include::v8_array_buffer::ArrayBufferView;
use crate::include::v8_container::{Array, Set};
use crate::include::v8_context::Context;
use crate::include::v8_cpp_heap_external::CppHeapExternal;
use crate::include::v8_data::{Data, FixedArray};
use crate::include::v8_date::Date;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{Local, LocalBase, LocalVector};
use crate::include::v8_object::{Object, Private};
use crate::include::v8_primitive::{BigInt, Boolean, Name, Primitive, PrimitiveArray, Uint32};
use crate::include::v8_primitive_object::{BigIntObject, BooleanObject, NumberObject, SymbolObject};
use crate::include::v8_script::ModuleRequest;
use crate::include::v8_template::{FunctionTemplate, Signature};
use crate::include::v8_value::Value;
use crate::include::v8_wasm::{WasmMemoryMapDescriptor, WasmMemoryObject};
use crate::lib::vector::{VectorArray, VectorValueLocalUncheckedAllocator};
use crate::src::debug::debug_interface::{AccessorPair, Script, WasmScript, WasmValueObject};

impl Local<Data> {
    /// *
    /// Constructor for handling automatic up casting.
    /// Ex. Local<Object> can be passed when Local<Value> is expected but not
    /// the other way round.
    #[inline(always)]
    pub unsafe fn from_local_context(that: Local<Context>) -> Self {
        Self { base: LocalBase::<Data>::from_local_base::<Context>(that.base), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_local_cpp_heap_external(that: Local<CppHeapExternal>) -> Self {
        Self { base: LocalBase::<Data>::from_local_base::<CppHeapExternal>(that.base), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_local_fixed_array(that: Local<FixedArray>) -> Self {
        Self { base: LocalBase::<Data>::from_local_base::<FixedArray>(that.base), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_local_function_template(that: Local<FunctionTemplate>) -> Self {
        Self { base: LocalBase::<Data>::from_local_base::<FunctionTemplate>(that.base), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_local_primitive_array(that: Local<PrimitiveArray>) -> Self {
        Self { base: LocalBase::<Data>::from_local_base::<PrimitiveArray>(that.base), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_local_value(that: Local<Value>) -> Self {
        Self { base: LocalBase::<Data>::from_local_base::<Value>(that.base), _of: std::marker::PhantomData }
    }

    /// *
    /// Calling this is equivalent to Local<S>::Cast().
    /// In particular, this is only valid if the handle actually refers to a value
    /// of the target type or if the handle is empty.
    #[inline(always)]
    pub unsafe fn as_context(self) -> Local<Context> { Local::<Context>::cast_data(self) }

    #[inline(always)]
    pub unsafe fn as_cpp_heap_external(self) -> Local<CppHeapExternal> { Local::<CppHeapExternal>::cast_data(self) }

    #[inline(always)]
    pub unsafe fn as_fixed_array(self) -> Local<FixedArray> { Local::<FixedArray>::cast_data(self) }

    #[inline(always)]
    pub unsafe fn as_module_request(self) -> Local<ModuleRequest> { Local::<ModuleRequest>::cast_data(self) }

    #[inline(always)]
    pub unsafe fn make_usize(isolate: *mut Isolate, value: usize) -> Self {
        Self::with_other(LocalBase::<Data>::make(isolate, value))
    }
}

impl Local<Object> {
    #[inline(always)]
    pub unsafe fn from_local_date(that: Local<Date>) -> Self {
        Self { base: LocalBase::<Object>::from_local_base::<Date>(that.base), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_local_wasm_memory_object(that: Local<WasmMemoryObject>) -> Self {
        Self {
            base: LocalBase::<Object>::from_local_base::<WasmMemoryObject>(that.base),
            _of: std::marker::PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn from_local_wasm_value_object(that: Local<WasmValueObject>) -> Self {
        Self { base: LocalBase::<Object>::from_local_base::<WasmValueObject>(that.base), _of: std::marker::PhantomData }
    }

    #[inline(always)]
    pub unsafe fn as_set(self) -> Local<Set> { Local::<Set>::cast_object(self) }

    #[inline(always)]
    pub unsafe fn as_wasm_memory_map_descriptor(self) -> Local<WasmMemoryMapDescriptor> {
        Local::<WasmMemoryMapDescriptor>::cast_object(self)
    }

    #[inline(always)]
    pub unsafe fn as_wasm_value_object(self) -> Local<WasmValueObject> { Local::<WasmValueObject>::cast_object(self) }
}

impl Local<Name> {
    /// *
    /// Cast a handle to a subclass, e.g. Local<Value> to Local<Object>.
    /// This is only valid if the handle actually refers to a value of the
    /// target type or if the handle is empty.
    #[inline(always)]
    pub unsafe fn cast_private(that: Local<Private>) -> Self {
        Self::with_other(LocalBase::<Name>::from_local_base::<Private>(that.base))
    }
}

impl Local<Signature> {
    #[inline(always)]
    pub unsafe fn cast_function_template(that: Local<FunctionTemplate>) -> Self {
        Self::with_other(LocalBase::<Signature>::from_local_base::<FunctionTemplate>(that.base))
    }
}

impl Local<WasmScript> {
    #[inline(always)]
    pub unsafe fn cast_script(that: Local<Script>) -> Self {
        Self::with_other(LocalBase::<WasmScript>::from_local_base::<Script>(that.base))
    }
}

impl Local<Value> {
    #[inline(always)]
    pub unsafe fn as_array_buffer_view(self) -> Local<ArrayBufferView> { Local::<ArrayBufferView>::cast(self) }

    #[inline(always)]
    pub unsafe fn as_bigint(self) -> Local<BigInt> { Local::<BigInt>::cast(self) }

    #[inline(always)]
    pub unsafe fn as_bigint_object(self) -> Local<BigIntObject> { Local::<BigIntObject>::cast(self) }

    #[inline(always)]
    pub unsafe fn as_boolean(self) -> Local<Boolean> { Local::<Boolean>::cast(self) }

    #[inline(always)]
    pub unsafe fn as_boolean_object(self) -> Local<BooleanObject> { Local::<BooleanObject>::cast(self) }

    #[inline(always)]
    pub unsafe fn as_number_object(self) -> Local<NumberObject> { Local::<NumberObject>::cast(self) }

    #[inline(always)]
    pub unsafe fn as_primitive(self) -> Local<Primitive> { Local::<Primitive>::cast(self) }

    #[inline(always)]
    pub unsafe fn as_symbol_object(self) -> Local<SymbolObject> { Local::<SymbolObject>::cast(self) }

    #[inline(always)]
    pub unsafe fn as_uint32(self) -> Local<Uint32> { Local::<Uint32>::cast(self) }

    #[inline(always)]
    pub unsafe fn as_accessor_pair(self) -> Local<AccessorPair> { Local::<AccessorPair>::cast(self) }
}

impl LocalVector<Value> {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool {
        VectorValueLocalUncheckedAllocator::empty(&raw const (*this).backing)
    }

    #[inline]
    pub unsafe fn resize(this: *mut Self, n: usize) {
        VectorValueLocalUncheckedAllocator::resize(&raw mut (*this).backing, n);
    }
}

impl LocalVector<Array> {
    #[inline]
    pub unsafe fn pop_back(this: *mut Self) { VectorArray::pop_back(&raw mut (*this).backing); }
}
