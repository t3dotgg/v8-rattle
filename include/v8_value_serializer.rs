// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-value-serializer.h

use crate::include::v8_isolate::Isolate;
use crate::lib::memory::{default_delete, unique_ptr};
use crate::src::api::api::{ValueDeserializerPrivateData, ValueSerializerPrivateData};
use crate::src::handles::shared_object_conveyor_handles::SharedObjectConveyorHandles;
use std::ptr;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_array_buffer::SharedArrayBuffer;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_local_handle::{Local, MaybeLocal};
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_maybe::Maybe;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_object::Object;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_primitive::String;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_wasm::WasmModuleObject;

/// A move-only class for managing the lifetime of shared value conveyors used
/// by V8 to keep JS shared values alive in transit when serialized.
///
/// This class is not directly constructible and is always passed to a
/// ValueSerializer::Delegate via ValueSerializer::SetSharedValueConveyor.
///
/// The embedder must not destruct the SharedValueConveyor until the associated
/// serialized data will no longer be deserialized.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedValueConveyor {
    pub private: unique_ptr<SharedObjectConveyorHandles, default_delete<SharedObjectConveyorHandles>>,
}

impl rt::Destroy for SharedValueConveyor {
    #[inline(always)]
    unsafe fn destroy(this: *mut SharedValueConveyor) { SharedValueConveyor::destroy(this) }
}

/// Value serialization compatible with the HTML structured clone algorithm.
/// The format is backward-compatible (i.e. safe to store to disk).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueSerializer {
    pub private: *mut ValueSerializerPrivateData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueSerializerDelegate {
    pub vptr: *const rt::Table,
}

impl ValueSerializerDelegate {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    #[cfg(not(feature = "libv8.so"))]
    /// Handles the case where a DataCloneError would be thrown in the structured
    /// clone spec. Other V8 embedders may throw some other appropriate exception
    /// type.
    #[inline(always)]
    pub unsafe fn throw_data_clone_error(this: *mut Self, message: Local<String>) {
        ((**(this as *const *const ValueSerializerDelegateVtable)).throw_data_clone_error)(
            this,
            rt::same_bytes(message),
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn dyn_has_custom_host_object(this: *mut Self, isolate: *mut Isolate) -> bool {
        ((**(this as *const *const ValueSerializerDelegateVtable)).has_custom_host_object)(this, isolate)
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn dyn_is_host_object(this: *mut Self, isolate: *mut Isolate, object: Local<Object>) -> Maybe<bool> {
        ((**(this as *const *const ValueSerializerDelegateVtable)).is_host_object)(
            this,
            isolate,
            rt::same_bytes(object),
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn dyn_write_host_object(this: *mut Self, isolate: *mut Isolate, object: Local<Object>) -> Maybe<bool> {
        ((**(this as *const *const ValueSerializerDelegateVtable)).write_host_object)(
            this,
            isolate,
            rt::same_bytes(object),
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn dyn_get_shared_array_buffer_id(
        this: *mut Self,
        isolate: *mut Isolate,
        shared_array_buffer: Local<SharedArrayBuffer>,
    ) -> Maybe<u32> {
        ((**(this as *const *const ValueSerializerDelegateVtable)).get_shared_array_buffer_id)(
            this,
            isolate,
            rt::same_bytes(shared_array_buffer),
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn dyn_get_wasm_module_transfer_id(
        this: *mut Self,
        isolate: *mut Isolate,
        module: Local<WasmModuleObject>,
    ) -> Maybe<u32> {
        ((**(this as *const *const ValueSerializerDelegateVtable)).get_wasm_module_transfer_id)(
            this,
            isolate,
            rt::same_bytes(module),
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn dyn_adopt_shared_value_conveyor(
        this: *mut Self,
        isolate: *mut Isolate,
        conveyor: *mut SharedValueConveyor,
    ) -> bool {
        ((**(this as *const *const ValueSerializerDelegateVtable)).adopt_shared_value_conveyor)(this, isolate, conveyor)
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn dyn_reallocate_buffer_memory(
        this: *mut Self,
        old_buffer: *mut rt::c_void,
        size: usize,
        actual_size: *mut usize,
    ) -> *mut rt::c_void {
        ((**(this as *const *const ValueSerializerDelegateVtable)).reallocate_buffer_memory)(
            this,
            old_buffer,
            size,
            actual_size,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn dyn_free_buffer_memory(this: *mut Self, buffer: *mut rt::c_void) {
        ((**(this as *const *const ValueSerializerDelegateVtable)).free_buffer_memory)(this, buffer)
    }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueSerializerDelegateVtable {
    pub destroy: unsafe fn(*mut ValueSerializerDelegate),
    pub delete: unsafe fn(*mut ValueSerializerDelegate),
    pub throw_data_clone_error: unsafe fn(*mut ValueSerializerDelegate, usize),
    pub has_custom_host_object: unsafe fn(*mut ValueSerializerDelegate, *mut Isolate) -> bool,
    pub is_host_object: unsafe fn(*mut ValueSerializerDelegate, *mut Isolate, usize) -> Maybe<bool>,
    pub write_host_object: unsafe fn(*mut ValueSerializerDelegate, *mut Isolate, usize) -> Maybe<bool>,
    pub get_shared_array_buffer_id: unsafe fn(*mut ValueSerializerDelegate, *mut Isolate, usize) -> Maybe<u32>,
    pub get_wasm_module_transfer_id: unsafe fn(*mut ValueSerializerDelegate, *mut Isolate, usize) -> Maybe<u32>,
    pub adopt_shared_value_conveyor:
        unsafe fn(*mut ValueSerializerDelegate, *mut Isolate, *mut SharedValueConveyor) -> bool,
    pub reallocate_buffer_memory:
        unsafe fn(*mut ValueSerializerDelegate, *mut rt::c_void, usize, *mut usize) -> *mut rt::c_void,
    pub free_buffer_memory: unsafe fn(*mut ValueSerializerDelegate, *mut rt::c_void),
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SharedImmutableArrayBufferMode {
    Disabled,
    Enabled,
}

impl ValueSerializerDelegate {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: rt::table!(VALUE_SERIALIZER_DELEGATE_VTABLE) } }
}

#[cfg(not(feature = "libv8.so"))]
pub static VALUE_SERIALIZER_DELEGATE_VTABLE: rt::Const<(rt::VTable<ValueSerializerDelegateVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ValueSerializerDelegateVtable {
            destroy: ValueSerializerDelegate::destroy,
            delete: |p0| unsafe {
                ValueSerializerDelegate::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            throw_data_clone_error: |p0, p1| rt::pure_virtual(),
            has_custom_host_object: ValueSerializerDelegate::has_custom_host_object,
            is_host_object: |p0, p1, p2| unsafe { ValueSerializerDelegate::is_host_object(p0, p1, rt::same_bytes(p2)) },
            write_host_object: |p0, p1, p2| unsafe {
                ValueSerializerDelegate::write_host_object(p0, p1, rt::same_bytes(p2))
            },
            get_shared_array_buffer_id: |p0, p1, p2| unsafe {
                ValueSerializerDelegate::get_shared_array_buffer_id(p0, p1, rt::same_bytes(p2))
            },
            get_wasm_module_transfer_id: |p0, p1, p2| unsafe {
                ValueSerializerDelegate::get_wasm_module_transfer_id(p0, p1, rt::same_bytes(p2))
            },
            adopt_shared_value_conveyor: ValueSerializerDelegate::adopt_shared_value_conveyor,
            reallocate_buffer_memory: ValueSerializerDelegate::reallocate_buffer_memory,
            free_buffer_memory: ValueSerializerDelegate::free_buffer_memory,
        },
    },));

impl rt::Destroy for ValueSerializer {
    #[inline(always)]
    unsafe fn destroy(this: *mut ValueSerializer) { ValueSerializer::destroy(this) }
}

/// Deserializes values from data written with ValueSerializer, or a compatible
/// implementation.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueDeserializer {
    pub private: *mut ValueDeserializerPrivateData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueDeserializerDelegate {
    pub vptr: *const rt::Table,
}

impl ValueDeserializerDelegate {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn dyn_read_host_object(this: *mut Self, isolate: *mut Isolate) -> MaybeLocal<Object> {
        ((**(this as *const *const ValueDeserializerDelegateVtable)).read_host_object)(this, isolate)
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn dyn_get_wasm_module_from_id(
        this: *mut Self,
        isolate: *mut Isolate,
        transfer_id: u32,
    ) -> MaybeLocal<WasmModuleObject> {
        ((**(this as *const *const ValueDeserializerDelegateVtable)).get_wasm_module_from_id)(
            this,
            isolate,
            transfer_id,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn dyn_get_shared_array_buffer_from_id(
        this: *mut Self,
        isolate: *mut Isolate,
        clone_id: u32,
    ) -> MaybeLocal<SharedArrayBuffer> {
        ((**(this as *const *const ValueDeserializerDelegateVtable)).get_shared_array_buffer_from_id)(
            this, isolate, clone_id,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn dyn_get_shared_value_conveyor(this: *mut Self, isolate: *mut Isolate) -> *const SharedValueConveyor {
        ((**(this as *const *const ValueDeserializerDelegateVtable)).get_shared_value_conveyor)(this, isolate)
    }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueDeserializerDelegateVtable {
    pub destroy: unsafe fn(*mut ValueDeserializerDelegate),
    pub delete: unsafe fn(*mut ValueDeserializerDelegate),
    pub read_host_object: unsafe fn(*mut ValueDeserializerDelegate, *mut Isolate) -> MaybeLocal<Object>,
    pub get_wasm_module_from_id:
        unsafe fn(*mut ValueDeserializerDelegate, *mut Isolate, u32) -> MaybeLocal<WasmModuleObject>,
    pub get_shared_array_buffer_from_id:
        unsafe fn(*mut ValueDeserializerDelegate, *mut Isolate, u32) -> MaybeLocal<SharedArrayBuffer>,
    pub get_shared_value_conveyor:
        unsafe fn(*mut ValueDeserializerDelegate, *mut Isolate) -> *const SharedValueConveyor,
}

impl ValueDeserializerDelegate {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: rt::table!(VALUE_DESERIALIZER_DELEGATE_VTABLE) } }
}

#[cfg(not(feature = "libv8.so"))]
pub static VALUE_DESERIALIZER_DELEGATE_VTABLE: rt::Const<(rt::VTable<ValueDeserializerDelegateVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ValueDeserializerDelegateVtable {
            destroy: ValueDeserializerDelegate::destroy,
            delete: |p0| unsafe {
                ValueDeserializerDelegate::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            read_host_object: ValueDeserializerDelegate::read_host_object,
            get_wasm_module_from_id: ValueDeserializerDelegate::get_wasm_module_from_id,
            get_shared_array_buffer_from_id: ValueDeserializerDelegate::get_shared_array_buffer_from_id,
            get_shared_value_conveyor: ValueDeserializerDelegate::get_shared_value_conveyor,
        },
    },));

impl rt::Destroy for ValueDeserializer {
    #[inline(always)]
    unsafe fn destroy(this: *mut ValueDeserializer) { ValueDeserializer::destroy(this) }
}

#[cfg(feature = "libv8.so")]
#[path = "../embed/include/v8_value_serializer.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
