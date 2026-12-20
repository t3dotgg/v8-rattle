// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-value-serializer.h

use crate::include::v8_array_buffer::SharedArrayBuffer;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::MaybeLocal;
use crate::include::v8_maybe::Maybe;
use crate::include::v8_object::Object;
use crate::include::v8_wasm::WasmModuleObject;
use crate::lib::__memory::unique_ptr::unique_ptr_SharedObjectConveyorHandles;
use crate::src::api::api::{ValueDeserializer_PrivateData, ValueSerializer_PrivateData};

/// *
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
    pub private_: unique_ptr_SharedObjectConveyorHandles,
}

impl rt::Destroy for SharedValueConveyor {
    #[inline(always)]
    unsafe fn destroy(this: *mut SharedValueConveyor) { SharedValueConveyor::dtor(this) }
}

/// *
/// Value serialization compatible with the HTML structured clone algorithm.
/// The format is backward-compatible (i.e. safe to store to disk).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueSerializer {
    pub private_: *mut ValueSerializer_PrivateData,
}

impl rt::Destroy for ValueSerializer {
    #[inline(always)]
    unsafe fn destroy(this: *mut ValueSerializer) { ValueSerializer::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueSerializer_Delegate_vtable {
    pub destroy: unsafe fn(*mut ValueSerializer_Delegate),
    pub delete: unsafe fn(*mut ValueSerializer_Delegate),
    pub ThrowDataCloneError: unsafe fn(*mut ValueSerializer_Delegate, usize),
    pub HasCustomHostObject: unsafe fn(*mut ValueSerializer_Delegate, *mut Isolate) -> bool,
    pub IsHostObject: unsafe fn(*mut ValueSerializer_Delegate, *mut Isolate, usize) -> Maybe<bool>,
    pub WriteHostObject: unsafe fn(*mut ValueSerializer_Delegate, *mut Isolate, usize) -> Maybe<bool>,
    pub GetSharedArrayBufferId: unsafe fn(*mut ValueSerializer_Delegate, *mut Isolate, usize) -> Maybe<u32>,
    pub GetWasmModuleTransferId: unsafe fn(*mut ValueSerializer_Delegate, *mut Isolate, usize) -> Maybe<u32>,
    pub AdoptSharedValueConveyor:
        unsafe fn(*mut ValueSerializer_Delegate, *mut Isolate, *mut SharedValueConveyor) -> bool,
    pub ReallocateBufferMemory:
        unsafe fn(*mut ValueSerializer_Delegate, *mut rt::c_void, usize, *mut usize) -> *mut rt::c_void,
    pub FreeBufferMemory: unsafe fn(*mut ValueSerializer_Delegate, *mut rt::c_void),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueSerializer_Delegate {
    pub vptr: *const rt::Table,
}

pub static ValueSerializer_Delegate_VTABLE: rt::Const<(rt::VTable<ValueSerializer_Delegate_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ValueSerializer_Delegate_vtable {
            destroy: ValueSerializer_Delegate::dtor,
            delete: |p0| unsafe {
                ValueSerializer_Delegate::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            ThrowDataCloneError: |p0, p1| rt::pure_virtual(),
            HasCustomHostObject: ValueSerializer_Delegate::HasCustomHostObject,
            IsHostObject: |p0, p1, p2| unsafe { ValueSerializer_Delegate::IsHostObject(p0, p1, rt::same_bytes(p2)) },
            WriteHostObject: |p0, p1, p2| unsafe {
                ValueSerializer_Delegate::WriteHostObject(p0, p1, rt::same_bytes(p2))
            },
            GetSharedArrayBufferId: |p0, p1, p2| unsafe {
                ValueSerializer_Delegate::GetSharedArrayBufferId(p0, p1, rt::same_bytes(p2))
            },
            GetWasmModuleTransferId: |p0, p1, p2| unsafe {
                ValueSerializer_Delegate::GetWasmModuleTransferId(p0, p1, rt::same_bytes(p2))
            },
            AdoptSharedValueConveyor: ValueSerializer_Delegate::AdoptSharedValueConveyor,
            ReallocateBufferMemory: ValueSerializer_Delegate::ReallocateBufferMemory,
            FreeBufferMemory: ValueSerializer_Delegate::FreeBufferMemory,
        },
    },));

impl ValueSerializer_Delegate {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: &raw const ValueSerializer_Delegate_VTABLE.0.0.slots as *const rt::Table }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

pub type ValueSerializer_SharedImmutableArrayBufferMode = i32;
pub mod value_serializer_shared_immutable_array_buffer_mode {
    pub const kDisabled: i32 = 0;
    pub const kEnabled: i32 = 1;
}

/// *
/// Deserializes values from data written with ValueSerializer, or a compatible
/// implementation.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueDeserializer {
    pub private_: *mut ValueDeserializer_PrivateData,
}

impl rt::Destroy for ValueDeserializer {
    #[inline(always)]
    unsafe fn destroy(this: *mut ValueDeserializer) { ValueDeserializer::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueDeserializer_Delegate_vtable {
    pub destroy: unsafe fn(*mut ValueDeserializer_Delegate),
    pub delete: unsafe fn(*mut ValueDeserializer_Delegate),
    pub ReadHostObject: unsafe fn(*mut ValueDeserializer_Delegate, *mut Isolate) -> MaybeLocal<Object>,
    pub GetWasmModuleFromId:
        unsafe fn(*mut ValueDeserializer_Delegate, *mut Isolate, u32) -> MaybeLocal<WasmModuleObject>,
    pub GetSharedArrayBufferFromId:
        unsafe fn(*mut ValueDeserializer_Delegate, *mut Isolate, u32) -> MaybeLocal<SharedArrayBuffer>,
    pub GetSharedValueConveyor: unsafe fn(*mut ValueDeserializer_Delegate, *mut Isolate) -> *const SharedValueConveyor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueDeserializer_Delegate {
    pub vptr: *const rt::Table,
}

pub static ValueDeserializer_Delegate_VTABLE: rt::Const<(rt::VTable<ValueDeserializer_Delegate_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ValueDeserializer_Delegate_vtable {
            destroy: ValueDeserializer_Delegate::dtor,
            delete: |p0| unsafe {
                ValueDeserializer_Delegate::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            ReadHostObject: ValueDeserializer_Delegate::ReadHostObject,
            GetWasmModuleFromId: ValueDeserializer_Delegate::GetWasmModuleFromId,
            GetSharedArrayBufferFromId: ValueDeserializer_Delegate::GetSharedArrayBufferFromId,
            GetSharedValueConveyor: ValueDeserializer_Delegate::GetSharedValueConveyor,
        },
    },));

impl ValueDeserializer_Delegate {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: &raw const ValueDeserializer_Delegate_VTABLE.0.0.slots as *const rt::Table }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}
