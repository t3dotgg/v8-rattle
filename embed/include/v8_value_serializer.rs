// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-value-serializer.h
// What libv8.so has in another form than include/v8_value_serializer.rs, or alone.

use super::*;

pub unsafe fn delegate_destroy_for_cxx(i0: usize) -> usize {
    ValueSerializerDelegate::destroy(i0 as *mut ValueSerializerDelegate);
    0
}

pub unsafe fn delegate_destroy_delete_for_cxx(i0: usize) -> usize {
    ValueSerializerDelegate::destroy(i0 as *mut ValueSerializerDelegate);
    rt::operator_delete(i0 as *mut ValueSerializerDelegate as *mut rt::c_void);
    0
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueSerializerDelegateVtable {
    pub destroy: unsafe extern "C" fn(*mut ValueSerializerDelegate),
    pub delete: unsafe extern "C" fn(*mut ValueSerializerDelegate),
    pub throw_data_clone_error: unsafe extern "C" fn(*mut ValueSerializerDelegate, usize),
    pub has_custom_host_object: unsafe extern "C" fn(*mut ValueSerializerDelegate, *mut Isolate) -> bool,
    pub is_host_object: unsafe extern "C" fn(*mut ValueSerializerDelegate, *mut Isolate, usize) -> u16,
    pub write_host_object: unsafe extern "C" fn(*mut ValueSerializerDelegate, *mut Isolate, usize) -> u16,
    pub get_shared_array_buffer_id: unsafe extern "C" fn(*mut ValueSerializerDelegate, *mut Isolate, usize) -> usize,
    pub get_wasm_module_transfer_id: unsafe extern "C" fn(*mut ValueSerializerDelegate, *mut Isolate, usize) -> usize,
    pub adopt_shared_value_conveyor:
        unsafe extern "C" fn(*mut ValueSerializerDelegate, *mut Isolate, *mut SharedValueConveyor) -> bool,
    pub reallocate_buffer_memory:
        unsafe extern "C" fn(*mut ValueSerializerDelegate, *mut rt::c_void, usize, *mut usize) -> *mut rt::c_void,
    pub free_buffer_memory: unsafe extern "C" fn(*mut ValueSerializerDelegate, *mut rt::c_void),
}

unsafe extern "C" fn value_serializer_delegate_vtable_destroy(p0: *mut ValueSerializerDelegate) {
    ValueSerializerDelegate::destroy(p0)
}

unsafe extern "C" fn value_serializer_delegate_vtable_delete(p0: *mut ValueSerializerDelegate) {
    ValueSerializerDelegate::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn value_serializer_delegate_vtable_throw_data_clone_error(
    p0: *mut ValueSerializerDelegate,
    p1: usize,
) {
    rt::pure_virtual()
}

unsafe extern "C" fn value_serializer_delegate_vtable_has_custom_host_object(
    p0: *mut ValueSerializerDelegate,
    p1: *mut Isolate,
) -> bool {
    ValueSerializerDelegate::has_custom_host_object(p0, p1)
}

unsafe extern "C" fn value_serializer_delegate_vtable_is_host_object(
    p0: *mut ValueSerializerDelegate,
    p1: *mut Isolate,
    p2: usize,
) -> u16 {
    rt::same_bytes(ValueSerializerDelegate::is_host_object(p0, p1, rt::same_bytes(p2)))
}

unsafe extern "C" fn value_serializer_delegate_vtable_write_host_object(
    p0: *mut ValueSerializerDelegate,
    p1: *mut Isolate,
    p2: usize,
) -> u16 {
    rt::same_bytes(ValueSerializerDelegate::write_host_object(p0, p1, rt::same_bytes(p2)))
}

unsafe extern "C" fn value_serializer_delegate_vtable_get_shared_array_buffer_id(
    p0: *mut ValueSerializerDelegate,
    p1: *mut Isolate,
    p2: usize,
) -> usize {
    rt::same_bytes(ValueSerializerDelegate::get_shared_array_buffer_id(p0, p1, rt::same_bytes(p2)))
}

unsafe extern "C" fn value_serializer_delegate_vtable_get_wasm_module_transfer_id(
    p0: *mut ValueSerializerDelegate,
    p1: *mut Isolate,
    p2: usize,
) -> usize {
    rt::same_bytes(ValueSerializerDelegate::get_wasm_module_transfer_id(p0, p1, rt::same_bytes(p2)))
}

unsafe extern "C" fn value_serializer_delegate_vtable_adopt_shared_value_conveyor(
    p0: *mut ValueSerializerDelegate,
    p1: *mut Isolate,
    p2: *mut SharedValueConveyor,
) -> bool {
    ValueSerializerDelegate::adopt_shared_value_conveyor(p0, p1, p2)
}

unsafe extern "C" fn value_serializer_delegate_vtable_reallocate_buffer_memory(
    p0: *mut ValueSerializerDelegate,
    p1: *mut rt::c_void,
    p2: usize,
    p3: *mut usize,
) -> *mut rt::c_void {
    ValueSerializerDelegate::reallocate_buffer_memory(p0, p1, p2, p3)
}

unsafe extern "C" fn value_serializer_delegate_vtable_free_buffer_memory(
    p0: *mut ValueSerializerDelegate,
    p1: *mut rt::c_void,
) {
    ValueSerializerDelegate::free_buffer_memory(p0, p1)
}

pub static VALUE_SERIALIZER_DELEGATE_VTABLE: rt::Const<(rt::VTable<ValueSerializerDelegateVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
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
    ValueDeserializerDelegate::destroy(i0 as *mut ValueDeserializerDelegate);
    0
}

pub unsafe fn dispose(i0: usize) -> usize {
    ValueDeserializerDelegate::destroy(i0 as *mut ValueDeserializerDelegate);
    rt::operator_delete(i0 as *mut ValueDeserializerDelegate as *mut rt::c_void);
    0
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueDeserializerDelegateVtable {
    pub destroy: unsafe extern "C" fn(*mut ValueDeserializerDelegate),
    pub delete: unsafe extern "C" fn(*mut ValueDeserializerDelegate),
    pub read_host_object: unsafe extern "C" fn(*mut ValueDeserializerDelegate, *mut Isolate) -> usize,
    pub get_wasm_module_from_id: unsafe extern "C" fn(*mut ValueDeserializerDelegate, *mut Isolate, u32) -> usize,
    pub get_shared_array_buffer_from_id:
        unsafe extern "C" fn(*mut ValueDeserializerDelegate, *mut Isolate, u32) -> usize,
    pub get_shared_value_conveyor:
        unsafe extern "C" fn(*mut ValueDeserializerDelegate, *mut Isolate) -> *const SharedValueConveyor,
}

unsafe extern "C" fn value_deserializer_delegate_vtable_destroy(p0: *mut ValueDeserializerDelegate) {
    ValueDeserializerDelegate::destroy(p0)
}

unsafe extern "C" fn value_deserializer_delegate_vtable_delete(p0: *mut ValueDeserializerDelegate) {
    ValueDeserializerDelegate::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn value_deserializer_delegate_vtable_read_host_object(
    p0: *mut ValueDeserializerDelegate,
    p1: *mut Isolate,
) -> usize {
    rt::same_bytes(ValueDeserializerDelegate::read_host_object(p0, p1))
}

unsafe extern "C" fn value_deserializer_delegate_vtable_get_wasm_module_from_id(
    p0: *mut ValueDeserializerDelegate,
    p1: *mut Isolate,
    p2: u32,
) -> usize {
    rt::same_bytes(ValueDeserializerDelegate::get_wasm_module_from_id(p0, p1, p2))
}

unsafe extern "C" fn value_deserializer_delegate_vtable_get_shared_array_buffer_from_id(
    p0: *mut ValueDeserializerDelegate,
    p1: *mut Isolate,
    p2: u32,
) -> usize {
    rt::same_bytes(ValueDeserializerDelegate::get_shared_array_buffer_from_id(p0, p1, p2))
}

unsafe extern "C" fn value_deserializer_delegate_vtable_get_shared_value_conveyor(
    p0: *mut ValueDeserializerDelegate,
    p1: *mut Isolate,
) -> *const SharedValueConveyor {
    ValueDeserializerDelegate::get_shared_value_conveyor(p0, p1)
}

pub static VALUE_DESERIALIZER_DELEGATE_VTABLE: rt::Const<(rt::VTable<ValueDeserializerDelegateVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ValueDeserializerDelegateVtable {
            destroy: value_deserializer_delegate_vtable_destroy,
            delete: value_deserializer_delegate_vtable_delete,
            read_host_object: value_deserializer_delegate_vtable_read_host_object,
            get_wasm_module_from_id: value_deserializer_delegate_vtable_get_wasm_module_from_id,
            get_shared_array_buffer_from_id: value_deserializer_delegate_vtable_get_shared_array_buffer_from_id,
            get_shared_value_conveyor: value_deserializer_delegate_vtable_get_shared_value_conveyor,
        },
    },));
