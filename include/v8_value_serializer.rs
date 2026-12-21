// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-value-serializer.h

use crate::include::v8_isolate::Isolate;
use crate::lib::memory::{default_delete, unique_ptr};
use crate::src::api::api::{ValueDeserializerPrivateData, ValueSerializerPrivateData};
use crate::src::handles::shared_object_conveyor_handles::SharedObjectConveyorHandles;
use rt::{Place as _, Ptr, Text as _};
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
    unsafe fn destroy(this: *mut SharedValueConveyor) { SharedValueConveyor::destroy(&*this) }
}

/// Value serialization compatible with the HTML structured clone algorithm.
/// The format is backward-compatible (i.e. safe to store to disk).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueSerializer {
    pub private: Ptr<ValueSerializerPrivateData>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueSerializerDelegate {
    pub vptr: Ptr<rt::Table>,
}

impl ValueSerializerDelegate {
    #[inline]
    pub unsafe fn destroy(&self) {}

    #[cfg(not(feature = "libv8.so"))]
    /// Handles the case where a DataCloneError would be thrown in the structured
    /// clone spec. Other V8 embedders may throw some other appropriate exception
    /// type.
    #[inline(always)]
    pub unsafe fn throw_data_clone_error(&self, message: Local<String>) {
        ((*self.p().cast::<Ptr<ValueSerializerDelegateVtable>>()).throw_data_clone_error)(
            self.p().raw(),
            rt::same_bytes(message),
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn dyn_has_custom_host_object(&self, isolate: Ptr<Isolate>) -> bool {
        ((*self.p().cast::<Ptr<ValueSerializerDelegateVtable>>()).has_custom_host_object)(self.p().raw(), isolate.raw())
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn dyn_is_host_object(&self, isolate: Ptr<Isolate>, object: Local<Object>) -> Maybe<bool> {
        ((*self.p().cast::<Ptr<ValueSerializerDelegateVtable>>()).is_host_object)(
            self.p().raw(),
            isolate.raw(),
            rt::same_bytes(object),
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn dyn_write_host_object(&self, isolate: Ptr<Isolate>, object: Local<Object>) -> Maybe<bool> {
        ((*self.p().cast::<Ptr<ValueSerializerDelegateVtable>>()).write_host_object)(
            self.p().raw(),
            isolate.raw(),
            rt::same_bytes(object),
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn dyn_get_shared_array_buffer_id(
        &self,
        isolate: Ptr<Isolate>,
        shared_array_buffer: Local<SharedArrayBuffer>,
    ) -> Maybe<u32> {
        ((*self.p().cast::<Ptr<ValueSerializerDelegateVtable>>()).get_shared_array_buffer_id)(
            self.p().raw(),
            isolate.raw(),
            rt::same_bytes(shared_array_buffer),
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn dyn_get_wasm_module_transfer_id(
        &self,
        isolate: Ptr<Isolate>,
        module: Local<WasmModuleObject>,
    ) -> Maybe<u32> {
        ((*self.p().cast::<Ptr<ValueSerializerDelegateVtable>>()).get_wasm_module_transfer_id)(
            self.p().raw(),
            isolate.raw(),
            rt::same_bytes(module),
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn dyn_adopt_shared_value_conveyor(
        &self,
        isolate: Ptr<Isolate>,
        conveyor: Ptr<SharedValueConveyor>,
    ) -> bool {
        ((*self.p().cast::<Ptr<ValueSerializerDelegateVtable>>()).adopt_shared_value_conveyor)(
            self.p().raw(),
            isolate.raw(),
            conveyor.raw(),
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn dyn_reallocate_buffer_memory(
        &self,
        old_buffer: Ptr<rt::c_void>,
        size: usize,
        actual_size: Ptr<usize>,
    ) -> Ptr<rt::c_void> {
        Ptr::new(((*self.p().cast::<Ptr<ValueSerializerDelegateVtable>>()).reallocate_buffer_memory)(
            self.p().raw(),
            old_buffer.raw(),
            size,
            actual_size.raw(),
        ))
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn dyn_free_buffer_memory(&self, buffer: Ptr<rt::c_void>) {
        ((*self.p().cast::<Ptr<ValueSerializerDelegateVtable>>()).free_buffer_memory)(self.p().raw(), buffer.raw())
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
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(VALUE_SERIALIZER_DELEGATE_VTABLE)) } }
}

#[cfg(not(feature = "libv8.so"))]
pub static VALUE_SERIALIZER_DELEGATE_VTABLE: rt::Const<(rt::VTable<ValueSerializerDelegateVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ValueSerializerDelegateVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            throw_data_clone_error: |p0, p1| rt::pure_virtual(),
            has_custom_host_object: |p0, p1| unsafe { (*p0).has_custom_host_object(Ptr::new(p1)) },
            is_host_object: |p0, p1, p2| unsafe { (*p0).is_host_object(Ptr::new(p1), rt::same_bytes(p2)) },
            write_host_object: |p0, p1, p2| unsafe { (*p0).write_host_object(Ptr::new(p1), rt::same_bytes(p2)) },
            get_shared_array_buffer_id: |p0, p1, p2| unsafe {
                (*p0).get_shared_array_buffer_id(Ptr::new(p1), rt::same_bytes(p2))
            },
            get_wasm_module_transfer_id: |p0, p1, p2| unsafe {
                (*p0).get_wasm_module_transfer_id(Ptr::new(p1), rt::same_bytes(p2))
            },
            adopt_shared_value_conveyor: |p0, p1, p2| unsafe {
                (*p0).adopt_shared_value_conveyor(Ptr::new(p1), Ptr::new(p2))
            },
            reallocate_buffer_memory: |p0, p1, p2, p3| unsafe {
                (*p0).reallocate_buffer_memory(Ptr::new(p1), p2, Ptr::new(p3)).raw()
            },
            free_buffer_memory: |p0, p1| unsafe { (*p0).free_buffer_memory(Ptr::new(p1)) },
        },
    },));

impl rt::Destroy for ValueSerializer {
    #[inline(always)]
    unsafe fn destroy(this: *mut ValueSerializer) { ValueSerializer::destroy(&*this) }
}

/// Deserializes values from data written with ValueSerializer, or a compatible
/// implementation.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueDeserializer {
    pub private: Ptr<ValueDeserializerPrivateData>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueDeserializerDelegate {
    pub vptr: Ptr<rt::Table>,
}

impl ValueDeserializerDelegate {
    #[inline]
    pub unsafe fn destroy(&self) {}

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn dyn_read_host_object(&self, isolate: Ptr<Isolate>) -> MaybeLocal<Object> {
        ((*self.p().cast::<Ptr<ValueDeserializerDelegateVtable>>()).read_host_object)(self.p().raw(), isolate.raw())
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn dyn_get_wasm_module_from_id(
        &self,
        isolate: Ptr<Isolate>,
        transfer_id: u32,
    ) -> MaybeLocal<WasmModuleObject> {
        ((*self.p().cast::<Ptr<ValueDeserializerDelegateVtable>>()).get_wasm_module_from_id)(
            self.p().raw(),
            isolate.raw(),
            transfer_id,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn dyn_get_shared_array_buffer_from_id(
        &self,
        isolate: Ptr<Isolate>,
        clone_id: u32,
    ) -> MaybeLocal<SharedArrayBuffer> {
        ((*self.p().cast::<Ptr<ValueDeserializerDelegateVtable>>()).get_shared_array_buffer_from_id)(
            self.p().raw(),
            isolate.raw(),
            clone_id,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn dyn_get_shared_value_conveyor(&self, isolate: Ptr<Isolate>) -> Ptr<SharedValueConveyor> {
        Ptr::new(((*self.p().cast::<Ptr<ValueDeserializerDelegateVtable>>()).get_shared_value_conveyor)(
            self.p().raw(),
            isolate.raw(),
        ))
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
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(VALUE_DESERIALIZER_DELEGATE_VTABLE)) } }
}

#[cfg(not(feature = "libv8.so"))]
pub static VALUE_DESERIALIZER_DELEGATE_VTABLE: rt::Const<(rt::VTable<ValueDeserializerDelegateVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ValueDeserializerDelegateVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            read_host_object: |p0, p1| unsafe { (*p0).read_host_object(Ptr::new(p1)) },
            get_wasm_module_from_id: |p0, p1, p2| unsafe { (*p0).get_wasm_module_from_id(Ptr::new(p1), p2) },
            get_shared_array_buffer_from_id: |p0, p1, p2| unsafe {
                (*p0).get_shared_array_buffer_from_id(Ptr::new(p1), p2)
            },
            get_shared_value_conveyor: |p0, p1| unsafe {
                let p_ = (*p0).get_shared_value_conveyor(Ptr::new(p1));
                p_.raw() as *const SharedValueConveyor
            },
        },
    },));

impl rt::Destroy for ValueDeserializer {
    #[inline(always)]
    unsafe fn destroy(this: *mut ValueDeserializer) { ValueDeserializer::destroy(&*this) }
}

#[cfg(feature = "libv8.so")]
#[path = "../embed/include/v8_value_serializer.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
