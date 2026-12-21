// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-value-serializer.h
// What libv8.so has in another form than include/v8_value_serializer.rs, or alone.

use super::*;

pub unsafe fn delegate_destroy_for_cxx(i0: usize) -> usize {
    ValueSerializerDelegate::destroy(rt::this(Ptr::new(i0 as *mut ValueSerializerDelegate)));
    0
}

pub unsafe fn delegate_destroy_delete_for_cxx(i0: usize) -> usize {
    Ptr::new(i0 as *mut ValueSerializerDelegate).destroy();
    rt::operator_delete(Ptr::new(i0 as *mut ValueSerializerDelegate).cast::<rt::c_void>());
    0
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueSerializerDelegateVtable {
    pub destroy: unsafe extern "C" fn(*mut ValueSerializerDelegate),
    pub delete: unsafe extern "C" fn(*mut ValueSerializerDelegate),
    pub throw_data_clone_error: unsafe extern "C" fn(*mut ValueSerializerDelegate, u64),
    pub has_custom_host_object: unsafe extern "C" fn(*mut ValueSerializerDelegate, *mut Isolate) -> bool,
    pub is_host_object: unsafe extern "C" fn(*mut ValueSerializerDelegate, *mut Isolate, u64) -> u16,
    pub write_host_object: unsafe extern "C" fn(*mut ValueSerializerDelegate, *mut Isolate, u64) -> u16,
    pub get_shared_array_buffer_id: unsafe extern "C" fn(*mut ValueSerializerDelegate, *mut Isolate, u64) -> usize,
    pub get_wasm_module_transfer_id: unsafe extern "C" fn(*mut ValueSerializerDelegate, *mut Isolate, u64) -> usize,
    pub adopt_shared_value_conveyor:
        unsafe extern "C" fn(*mut ValueSerializerDelegate, *mut Isolate, *mut SharedValueConveyor) -> bool,
    pub reallocate_buffer_memory:
        unsafe extern "C" fn(*mut ValueSerializerDelegate, *mut rt::c_void, usize, *mut usize) -> *mut rt::c_void,
    pub free_buffer_memory: unsafe extern "C" fn(*mut ValueSerializerDelegate, *mut rt::c_void),
}

unsafe extern "C" fn value_serializer_delegate_vtable_destroy(p0: *mut ValueSerializerDelegate) { (*p0).destroy() }

unsafe extern "C" fn value_serializer_delegate_vtable_delete(p0: *mut ValueSerializerDelegate) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}

unsafe extern "C" fn value_serializer_delegate_vtable_throw_data_clone_error(
    p0: *mut ValueSerializerDelegate,
    p1: u64,
) {
    rt::pure_virtual()
}

unsafe extern "C" fn value_serializer_delegate_vtable_has_custom_host_object(
    p0: *mut ValueSerializerDelegate,
    p1: *mut Isolate,
) -> bool {
    (*p0).has_custom_host_object(Ptr::new(p1))
}

unsafe extern "C" fn value_serializer_delegate_vtable_is_host_object(
    p0: *mut ValueSerializerDelegate,
    p1: *mut Isolate,
    p2: u64,
) -> u16 {
    rt::same_bytes((*p0).is_host_object(Ptr::new(p1), rt::same_bytes(p2)))
}

unsafe extern "C" fn value_serializer_delegate_vtable_write_host_object(
    p0: *mut ValueSerializerDelegate,
    p1: *mut Isolate,
    p2: u64,
) -> u16 {
    rt::same_bytes((*p0).write_host_object(Ptr::new(p1), rt::same_bytes(p2)))
}

unsafe extern "C" fn value_serializer_delegate_vtable_get_shared_array_buffer_id(
    p0: *mut ValueSerializerDelegate,
    p1: *mut Isolate,
    p2: u64,
) -> usize {
    rt::same_bytes((*p0).get_shared_array_buffer_id(Ptr::new(p1), rt::same_bytes(p2)))
}

unsafe extern "C" fn value_serializer_delegate_vtable_get_wasm_module_transfer_id(
    p0: *mut ValueSerializerDelegate,
    p1: *mut Isolate,
    p2: u64,
) -> usize {
    rt::same_bytes((*p0).get_wasm_module_transfer_id(Ptr::new(p1), rt::same_bytes(p2)))
}

unsafe extern "C" fn value_serializer_delegate_vtable_adopt_shared_value_conveyor(
    p0: *mut ValueSerializerDelegate,
    p1: *mut Isolate,
    p2: *mut SharedValueConveyor,
) -> bool {
    (*p0).adopt_shared_value_conveyor(Ptr::new(p1), Ptr::new(p2))
}

unsafe extern "C" fn value_serializer_delegate_vtable_reallocate_buffer_memory(
    p0: *mut ValueSerializerDelegate,
    p1: *mut rt::c_void,
    p2: usize,
    p3: *mut usize,
) -> *mut rt::c_void {
    (*p0).reallocate_buffer_memory(Ptr::new(p1), p2, Ptr::new(p3)).raw()
}

unsafe extern "C" fn value_serializer_delegate_vtable_free_buffer_memory(
    p0: *mut ValueSerializerDelegate,
    p1: *mut rt::c_void,
) {
    (*p0).free_buffer_memory(Ptr::new(p1))
}

pub static VALUE_SERIALIZER_DELEGATE_VTABLE: rt::Const<(rt::VTable<ValueSerializerDelegateVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ValueSerializerDelegateVtable {
            destroy: value_serializer_delegate_vtable_destroy,
            delete: value_serializer_delegate_vtable_delete,
            throw_data_clone_error: value_serializer_delegate_vtable_throw_data_clone_error,
            has_custom_host_object: value_serializer_delegate_vtable_has_custom_host_object,
            is_host_object: value_serializer_delegate_vtable_is_host_object,
            write_host_object: value_serializer_delegate_vtable_write_host_object,
            get_shared_array_buffer_id: value_serializer_delegate_vtable_get_shared_array_buffer_id,
            get_wasm_module_transfer_id: value_serializer_delegate_vtable_get_wasm_module_transfer_id,
            adopt_shared_value_conveyor: value_serializer_delegate_vtable_adopt_shared_value_conveyor,
            reallocate_buffer_memory: value_serializer_delegate_vtable_reallocate_buffer_memory,
            free_buffer_memory: value_serializer_delegate_vtable_free_buffer_memory,
        },
    },));

impl SharedImmutableArrayBufferMode {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::Disabled as i32 || number > Self::Enabled as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

pub unsafe fn dispose_2(i0: usize) -> usize {
    ValueDeserializerDelegate::destroy(rt::this(Ptr::new(i0 as *mut ValueDeserializerDelegate)));
    0
}

pub unsafe fn dispose(i0: usize) -> usize {
    Ptr::new(i0 as *mut ValueDeserializerDelegate).destroy();
    rt::operator_delete(Ptr::new(i0 as *mut ValueDeserializerDelegate).cast::<rt::c_void>());
    0
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueDeserializerDelegateVtable {
    pub destroy: unsafe extern "C" fn(*mut ValueDeserializerDelegate),
    pub delete: unsafe extern "C" fn(*mut ValueDeserializerDelegate),
    pub read_host_object: unsafe extern "C" fn(*mut ValueDeserializerDelegate, *mut Isolate) -> u64,
    pub get_wasm_module_from_id: unsafe extern "C" fn(*mut ValueDeserializerDelegate, *mut Isolate, u32) -> u64,
    pub get_shared_array_buffer_from_id: unsafe extern "C" fn(*mut ValueDeserializerDelegate, *mut Isolate, u32) -> u64,
    pub get_shared_value_conveyor:
        unsafe extern "C" fn(*mut ValueDeserializerDelegate, *mut Isolate) -> *const SharedValueConveyor,
}

unsafe extern "C" fn value_deserializer_delegate_vtable_destroy(p0: *mut ValueDeserializerDelegate) { (*p0).destroy() }

unsafe extern "C" fn value_deserializer_delegate_vtable_delete(p0: *mut ValueDeserializerDelegate) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}

unsafe extern "C" fn value_deserializer_delegate_vtable_read_host_object(
    p0: *mut ValueDeserializerDelegate,
    p1: *mut Isolate,
) -> u64 {
    rt::same_bytes((*p0).read_host_object(Ptr::new(p1)))
}

unsafe extern "C" fn value_deserializer_delegate_vtable_get_wasm_module_from_id(
    p0: *mut ValueDeserializerDelegate,
    p1: *mut Isolate,
    p2: u32,
) -> u64 {
    rt::same_bytes((*p0).get_wasm_module_from_id(Ptr::new(p1), p2))
}

unsafe extern "C" fn value_deserializer_delegate_vtable_get_shared_array_buffer_from_id(
    p0: *mut ValueDeserializerDelegate,
    p1: *mut Isolate,
    p2: u32,
) -> u64 {
    rt::same_bytes((*p0).get_shared_array_buffer_from_id(Ptr::new(p1), p2))
}

unsafe extern "C" fn value_deserializer_delegate_vtable_get_shared_value_conveyor(
    p0: *mut ValueDeserializerDelegate,
    p1: *mut Isolate,
) -> *const SharedValueConveyor {
    let p_ = (*p0).get_shared_value_conveyor(Ptr::new(p1));
    p_.raw()
}

pub static VALUE_DESERIALIZER_DELEGATE_VTABLE: rt::Const<(rt::VTable<ValueDeserializerDelegateVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ValueDeserializerDelegateVtable {
            destroy: value_deserializer_delegate_vtable_destroy,
            delete: value_deserializer_delegate_vtable_delete,
            read_host_object: value_deserializer_delegate_vtable_read_host_object,
            get_wasm_module_from_id: value_deserializer_delegate_vtable_get_wasm_module_from_id,
            get_shared_array_buffer_from_id: value_deserializer_delegate_vtable_get_shared_array_buffer_from_id,
            get_shared_value_conveyor: value_deserializer_delegate_vtable_get_shared_value_conveyor,
        },
    },));
