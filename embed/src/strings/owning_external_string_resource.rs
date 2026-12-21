// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/strings/owning-external-string-resource.h
// What libv8.so has in another form than src/strings/owning_external_string_resource.rs, or alone.

use super::*;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OwningExternalStringResourceImplVtable<CharT, FlatStringCharT, Base> {
    pub destroy: unsafe extern "C" fn(*mut OwningExternalStringResourceImpl<CharT, FlatStringCharT, Base>),
    pub delete: unsafe extern "C" fn(*mut OwningExternalStringResourceImpl<CharT, FlatStringCharT, Base>),
    pub is_cacheable:
        unsafe extern "C" fn(*const OwningExternalStringResourceImpl<CharT, FlatStringCharT, Base>) -> bool,
    pub unaccount:
        unsafe extern "C" fn(*mut OwningExternalStringResourceImpl<CharT, FlatStringCharT, Base>, *mut Isolate),
    pub estimate_memory_usage:
        unsafe extern "C" fn(*const OwningExternalStringResourceImpl<CharT, FlatStringCharT, Base>) -> usize,
    pub estimate_shared_memory_usage: unsafe extern "C" fn(
        *const OwningExternalStringResourceImpl<CharT, FlatStringCharT, Base>,
        *mut SharedMemoryUsageRecorder,
    ),
    pub dispose: unsafe extern "C" fn(*mut OwningExternalStringResourceImpl<CharT, FlatStringCharT, Base>),
    pub lock: unsafe extern "C" fn(*const OwningExternalStringResourceImpl<CharT, FlatStringCharT, Base>),
    pub unlock: unsafe extern "C" fn(*const OwningExternalStringResourceImpl<CharT, FlatStringCharT, Base>),
    pub data:
        unsafe extern "C" fn(*const OwningExternalStringResourceImpl<CharT, FlatStringCharT, Base>) -> *const CharT,
    pub length: unsafe extern "C" fn(*const OwningExternalStringResourceImpl<CharT, FlatStringCharT, Base>) -> usize,
    pub _of: PhantomData<FlatStringCharT>,
}

unsafe extern "C" fn owning_external_string_resource_impl_i8_vtable_destroy(
    p0: *mut OwningExternalOneByteStringResource,
) {
    (*p0).destroy()
}

unsafe extern "C" fn owning_external_string_resource_impl_i8_vtable_delete(
    p0: *mut OwningExternalOneByteStringResource,
) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}

unsafe extern "C" fn owning_external_string_resource_impl_i8_vtable_is_cacheable(
    p0: *const OwningExternalOneByteStringResource,
) -> bool {
    Ptr::new(p0 as *mut ExternalStringResourceBase).is_cacheable()
}

unsafe extern "C" fn owning_external_string_resource_impl_i8_vtable_unaccount(
    p0: *mut OwningExternalOneByteStringResource,
    p1: *mut Isolate,
) {
    Ptr::new(p0 as *mut ExternalStringResourceBase).unaccount(Ptr::new(p1))
}

unsafe extern "C" fn owning_external_string_resource_impl_i8_vtable_estimate_memory_usage(
    p0: *const OwningExternalOneByteStringResource,
) -> usize {
    Ptr::new(p0 as *mut ExternalStringResourceBase).estimate_memory_usage()
}

unsafe extern "C" fn owning_external_string_resource_impl_i8_vtable_estimate_shared_memory_usage(
    p0: *const OwningExternalOneByteStringResource,
    p1: *mut SharedMemoryUsageRecorder,
) {
    Ptr::new(p0 as *mut ExternalStringResourceBase).estimate_shared_memory_usage(Ptr::new(p1))
}

unsafe extern "C" fn owning_external_string_resource_impl_i8_vtable_dispose(
    p0: *mut OwningExternalOneByteStringResource,
) {
    Ptr::new(p0 as *mut ExternalStringResourceBase).dispose()
}

unsafe extern "C" fn owning_external_string_resource_impl_i8_vtable_lock(
    p0: *const OwningExternalOneByteStringResource,
) {
    Ptr::new(p0 as *mut ExternalStringResourceBase).lock()
}

unsafe extern "C" fn owning_external_string_resource_impl_i8_vtable_unlock(
    p0: *const OwningExternalOneByteStringResource,
) {
    Ptr::new(p0 as *mut ExternalStringResourceBase).unlock()
}

unsafe extern "C" fn owning_external_string_resource_impl_i8_vtable_data(
    p0: *const OwningExternalOneByteStringResource,
) -> *const i8 {
    (*p0).data().raw()
}

unsafe extern "C" fn owning_external_string_resource_impl_i8_vtable_length(
    p0: *const OwningExternalOneByteStringResource,
) -> usize {
    (*p0).length()
}

pub static OWNING_EXTERNAL_STRING_RESOURCE_IMPL_I8_VTABLE: rt::Const<(
    rt::VTable<OwningExternalOneByteStringResourceVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: OwningExternalOneByteStringResourceVtable {
        destroy: owning_external_string_resource_impl_i8_vtable_destroy,
        delete: owning_external_string_resource_impl_i8_vtable_delete,
        is_cacheable: owning_external_string_resource_impl_i8_vtable_is_cacheable,
        unaccount: owning_external_string_resource_impl_i8_vtable_unaccount,
        estimate_memory_usage: owning_external_string_resource_impl_i8_vtable_estimate_memory_usage,
        estimate_shared_memory_usage: owning_external_string_resource_impl_i8_vtable_estimate_shared_memory_usage,
        dispose: owning_external_string_resource_impl_i8_vtable_dispose,
        lock: owning_external_string_resource_impl_i8_vtable_lock,
        unlock: owning_external_string_resource_impl_i8_vtable_unlock,
        data: owning_external_string_resource_impl_i8_vtable_data,
        length: owning_external_string_resource_impl_i8_vtable_length,
        _of: PhantomData,
    },
},));

unsafe extern "C" fn owning_external_string_resource_impl_u16_vtable_destroy(p0: *mut OwningExternalStringResource) {
    (*p0).destroy()
}

unsafe extern "C" fn owning_external_string_resource_impl_u16_vtable_delete(p0: *mut OwningExternalStringResource) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}

unsafe extern "C" fn owning_external_string_resource_impl_u16_vtable_is_cacheable(
    p0: *const OwningExternalStringResource,
) -> bool {
    Ptr::new(p0 as *mut ExternalStringResourceBase).is_cacheable()
}

unsafe extern "C" fn owning_external_string_resource_impl_u16_vtable_unaccount(
    p0: *mut OwningExternalStringResource,
    p1: *mut Isolate,
) {
    Ptr::new(p0 as *mut ExternalStringResourceBase).unaccount(Ptr::new(p1))
}

unsafe extern "C" fn owning_external_string_resource_impl_u16_vtable_estimate_memory_usage(
    p0: *const OwningExternalStringResource,
) -> usize {
    Ptr::new(p0 as *mut ExternalStringResourceBase).estimate_memory_usage()
}

unsafe extern "C" fn owning_external_string_resource_impl_u16_vtable_estimate_shared_memory_usage(
    p0: *const OwningExternalStringResource,
    p1: *mut SharedMemoryUsageRecorder,
) {
    Ptr::new(p0 as *mut ExternalStringResourceBase).estimate_shared_memory_usage(Ptr::new(p1))
}

unsafe extern "C" fn owning_external_string_resource_impl_u16_vtable_dispose(p0: *mut OwningExternalStringResource) {
    Ptr::new(p0 as *mut ExternalStringResourceBase).dispose()
}

unsafe extern "C" fn owning_external_string_resource_impl_u16_vtable_lock(p0: *const OwningExternalStringResource) {
    Ptr::new(p0 as *mut ExternalStringResourceBase).lock()
}

unsafe extern "C" fn owning_external_string_resource_impl_u16_vtable_unlock(p0: *const OwningExternalStringResource) {
    Ptr::new(p0 as *mut ExternalStringResourceBase).unlock()
}

unsafe extern "C" fn owning_external_string_resource_impl_u16_vtable_data(
    p0: *const OwningExternalStringResource,
) -> *const u16 {
    (*p0).data().raw()
}

unsafe extern "C" fn owning_external_string_resource_impl_u16_vtable_length(
    p0: *const OwningExternalStringResource,
) -> usize {
    (*p0).length()
}

pub static OWNING_EXTERNAL_STRING_RESOURCE_IMPL_U16_VTABLE: rt::Const<(
    rt::VTable<OwningExternalStringResourceVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: OwningExternalStringResourceVtable {
        destroy: owning_external_string_resource_impl_u16_vtable_destroy,
        delete: owning_external_string_resource_impl_u16_vtable_delete,
        is_cacheable: owning_external_string_resource_impl_u16_vtable_is_cacheable,
        unaccount: owning_external_string_resource_impl_u16_vtable_unaccount,
        estimate_memory_usage: owning_external_string_resource_impl_u16_vtable_estimate_memory_usage,
        estimate_shared_memory_usage: owning_external_string_resource_impl_u16_vtable_estimate_shared_memory_usage,
        dispose: owning_external_string_resource_impl_u16_vtable_dispose,
        lock: owning_external_string_resource_impl_u16_vtable_lock,
        unlock: owning_external_string_resource_impl_u16_vtable_unlock,
        data: owning_external_string_resource_impl_u16_vtable_data,
        length: owning_external_string_resource_impl_u16_vtable_length,
        _of: PhantomData,
    },
},));
