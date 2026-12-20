// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-primitive.h
// What libv8.so has in another form than include/v8_primitive.rs, or alone.

use super::*;

impl NewStringType {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::Normal as i32 || number > Self::Internalized as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedMemoryUsageRecorderVtable {
    pub record_shared_memory_usage: unsafe extern "C" fn(*mut SharedMemoryUsageRecorder, *const rt::c_void, usize),
}

unsafe extern "C" fn shared_memory_usage_recorder_vtable_record_shared_memory_usage(
    p0: *mut SharedMemoryUsageRecorder,
    p1: *const rt::c_void,
    p2: usize,
) {
    rt::pure_virtual()
}

pub static SHARED_MEMORY_USAGE_RECORDER_VTABLE: rt::Const<(rt::VTable<SharedMemoryUsageRecorderVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SharedMemoryUsageRecorderVtable {
            record_shared_memory_usage: shared_memory_usage_recorder_vtable_record_shared_memory_usage,
        },
    },));

impl ExternalStringResourceBase {
    /// Internally V8 will call this Dispose method when the external string
    /// resource is no longer needed. The default implementation will use the
    /// delete operator. This method can be overridden in subclasses to
    /// control how allocated external string resources are disposed.
    ///
    /// Implementations must not allocate on the V8 heap, trigger garbage
    /// collection, or execute JavaScript.
    #[inline]
    pub unsafe fn dispose(this: *mut Self) {
        if !this.is_null() {
            ((**(this as *const *const ExternalStringResourceBaseVtable)).delete)(this);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalStringResourceBaseVtable {
    pub destroy: unsafe extern "C" fn(*mut ExternalStringResourceBase),
    pub delete: unsafe extern "C" fn(*mut ExternalStringResourceBase),
    pub is_cacheable: unsafe extern "C" fn(*const ExternalStringResourceBase) -> bool,
    pub unaccount: unsafe extern "C" fn(*mut ExternalStringResourceBase, *mut Isolate),
    pub estimate_memory_usage: unsafe extern "C" fn(*const ExternalStringResourceBase) -> usize,
    pub estimate_shared_memory_usage:
        unsafe extern "C" fn(*const ExternalStringResourceBase, *mut SharedMemoryUsageRecorder),
    pub dispose: unsafe extern "C" fn(*mut ExternalStringResourceBase),
    pub lock: unsafe extern "C" fn(*const ExternalStringResourceBase),
    pub unlock: unsafe extern "C" fn(*const ExternalStringResourceBase),
}

impl ExternalStringResource {
    /// Returns the cached data from the underlying buffer. This method can be
    /// called only for cacheable resources (i.e. is_cacheable() == true) and only
    /// after update_data_cache() was called.
    #[inline]
    pub unsafe fn cached_data(this: *const Self) -> *const u16 {
        Self::check_cached_data_invariants(this);
        (*this).cached_data
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalStringResourceVtable {
    pub destroy: unsafe extern "C" fn(*mut ExternalStringResource),
    pub delete: unsafe extern "C" fn(*mut ExternalStringResource),
    pub is_cacheable: unsafe extern "C" fn(*const ExternalStringResource) -> bool,
    pub unaccount: unsafe extern "C" fn(*mut ExternalStringResource, *mut Isolate),
    pub estimate_memory_usage: unsafe extern "C" fn(*const ExternalStringResource) -> usize,
    pub estimate_shared_memory_usage:
        unsafe extern "C" fn(*const ExternalStringResource, *mut SharedMemoryUsageRecorder),
    pub dispose: unsafe extern "C" fn(*mut ExternalStringResource),
    pub lock: unsafe extern "C" fn(*const ExternalStringResource),
    pub unlock: unsafe extern "C" fn(*const ExternalStringResource),
    pub data: unsafe extern "C" fn(*const ExternalStringResource) -> *const u16,
    pub length: unsafe extern "C" fn(*const ExternalStringResource) -> usize,
}

impl ExternalOneByteStringResource {
    /// Returns the cached data from the underlying buffer. If the resource is
    /// uncacheable or if update_data_cache() was not called before, it has
    /// undefined behaviour.
    #[inline]
    pub unsafe fn cached_data(this: *const Self) -> *const i8 {
        Self::check_cached_data_invariants(this);
        (*this).cached_data
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalOneByteStringResourceVtable {
    pub destroy: unsafe extern "C" fn(*mut ExternalOneByteStringResource),
    pub delete: unsafe extern "C" fn(*mut ExternalOneByteStringResource),
    pub is_cacheable: unsafe extern "C" fn(*const ExternalOneByteStringResource) -> bool,
    pub unaccount: unsafe extern "C" fn(*mut ExternalOneByteStringResource, *mut Isolate),
    pub estimate_memory_usage: unsafe extern "C" fn(*const ExternalOneByteStringResource) -> usize,
    pub estimate_shared_memory_usage:
        unsafe extern "C" fn(*const ExternalOneByteStringResource, *mut SharedMemoryUsageRecorder),
    pub dispose: unsafe extern "C" fn(*mut ExternalOneByteStringResource),
    pub lock: unsafe extern "C" fn(*const ExternalOneByteStringResource),
    pub unlock: unsafe extern "C" fn(*const ExternalOneByteStringResource),
    pub data: unsafe extern "C" fn(*const ExternalOneByteStringResource) -> *const i8,
    pub length: unsafe extern "C" fn(*const ExternalOneByteStringResource) -> usize,
}

unsafe extern "C" fn external_string_resource_base_vtable_destroy(p0: *mut ExternalStringResourceBase) {
    ExternalStringResourceBase::destroy(p0)
}

unsafe extern "C" fn external_string_resource_base_vtable_delete(p0: *mut ExternalStringResourceBase) {
    ExternalStringResourceBase::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn external_string_resource_base_vtable_is_cacheable(p0: *const ExternalStringResourceBase) -> bool {
    ExternalStringResourceBase::is_cacheable(p0)
}

unsafe extern "C" fn external_string_resource_base_vtable_unaccount(
    p0: *mut ExternalStringResourceBase,
    p1: *mut Isolate,
) {
    ExternalStringResourceBase::unaccount(p0, p1)
}

unsafe extern "C" fn external_string_resource_base_vtable_estimate_memory_usage(
    p0: *const ExternalStringResourceBase,
) -> usize {
    ExternalStringResourceBase::estimate_memory_usage(p0)
}

unsafe extern "C" fn external_string_resource_base_vtable_estimate_shared_memory_usage(
    p0: *const ExternalStringResourceBase,
    p1: *mut SharedMemoryUsageRecorder,
) {
    ExternalStringResourceBase::estimate_shared_memory_usage(p0, p1)
}

unsafe extern "C" fn external_string_resource_base_vtable_dispose(p0: *mut ExternalStringResourceBase) {
    ExternalStringResourceBase::dispose(p0)
}

unsafe extern "C" fn external_string_resource_base_vtable_lock(p0: *const ExternalStringResourceBase) {
    ExternalStringResourceBase::lock(p0)
}

unsafe extern "C" fn external_string_resource_base_vtable_unlock(p0: *const ExternalStringResourceBase) {
    ExternalStringResourceBase::unlock(p0)
}

pub static EXTERNAL_STRING_RESOURCE_BASE_VTABLE: rt::Const<(rt::VTable<ExternalStringResourceBaseVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ExternalStringResourceBaseVtable {
            destroy: external_string_resource_base_vtable_destroy,
            delete: external_string_resource_base_vtable_delete,
            is_cacheable: external_string_resource_base_vtable_is_cacheable,
            unaccount: external_string_resource_base_vtable_unaccount,
            estimate_memory_usage: external_string_resource_base_vtable_estimate_memory_usage,
            estimate_shared_memory_usage: external_string_resource_base_vtable_estimate_shared_memory_usage,
            dispose: external_string_resource_base_vtable_dispose,
            lock: external_string_resource_base_vtable_lock,
            unlock: external_string_resource_base_vtable_unlock,
        },
    },));

unsafe extern "C" fn external_string_resource_vtable_destroy(p0: *mut ExternalStringResource) {
    ExternalStringResource::destroy(p0)
}

unsafe extern "C" fn external_string_resource_vtable_delete(p0: *mut ExternalStringResource) {
    ExternalStringResource::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn external_string_resource_vtable_is_cacheable(p0: *const ExternalStringResource) -> bool {
    ExternalStringResourceBase::is_cacheable(p0 as *const ExternalStringResourceBase)
}

unsafe extern "C" fn external_string_resource_vtable_unaccount(p0: *mut ExternalStringResource, p1: *mut Isolate) {
    ExternalStringResourceBase::unaccount(p0 as *mut ExternalStringResourceBase, p1)
}

unsafe extern "C" fn external_string_resource_vtable_estimate_memory_usage(p0: *const ExternalStringResource) -> usize {
    ExternalStringResourceBase::estimate_memory_usage(p0 as *const ExternalStringResourceBase)
}

unsafe extern "C" fn external_string_resource_vtable_estimate_shared_memory_usage(
    p0: *const ExternalStringResource,
    p1: *mut SharedMemoryUsageRecorder,
) {
    ExternalStringResourceBase::estimate_shared_memory_usage(p0 as *const ExternalStringResourceBase, p1)
}

unsafe extern "C" fn external_string_resource_vtable_dispose(p0: *mut ExternalStringResource) {
    ExternalStringResourceBase::dispose(p0 as *mut ExternalStringResourceBase)
}

unsafe extern "C" fn external_string_resource_vtable_lock(p0: *const ExternalStringResource) {
    ExternalStringResourceBase::lock(p0 as *const ExternalStringResourceBase)
}

unsafe extern "C" fn external_string_resource_vtable_unlock(p0: *const ExternalStringResource) {
    ExternalStringResourceBase::unlock(p0 as *const ExternalStringResourceBase)
}

unsafe extern "C" fn external_string_resource_vtable_data(p0: *const ExternalStringResource) -> *const u16 {
    rt::pure_virtual()
}

unsafe extern "C" fn external_string_resource_vtable_length(p0: *const ExternalStringResource) -> usize {
    rt::pure_virtual()
}

pub static EXTERNAL_STRING_RESOURCE_VTABLE: rt::Const<(rt::VTable<ExternalStringResourceVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ExternalStringResourceVtable {
            destroy: external_string_resource_vtable_destroy,
            delete: external_string_resource_vtable_delete,
            is_cacheable: external_string_resource_vtable_is_cacheable,
            unaccount: external_string_resource_vtable_unaccount,
            estimate_memory_usage: external_string_resource_vtable_estimate_memory_usage,
            estimate_shared_memory_usage: external_string_resource_vtable_estimate_shared_memory_usage,
            dispose: external_string_resource_vtable_dispose,
            lock: external_string_resource_vtable_lock,
            unlock: external_string_resource_vtable_unlock,
            data: external_string_resource_vtable_data,
            length: external_string_resource_vtable_length,
        },
    },));

unsafe extern "C" fn external_one_byte_string_resource_vtable_destroy(p0: *mut ExternalOneByteStringResource) {
    ExternalOneByteStringResource::destroy(p0)
}

unsafe extern "C" fn external_one_byte_string_resource_vtable_delete(p0: *mut ExternalOneByteStringResource) {
    ExternalOneByteStringResource::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn external_one_byte_string_resource_vtable_is_cacheable(
    p0: *const ExternalOneByteStringResource,
) -> bool {
    ExternalStringResourceBase::is_cacheable(p0 as *const ExternalStringResourceBase)
}

unsafe extern "C" fn external_one_byte_string_resource_vtable_unaccount(
    p0: *mut ExternalOneByteStringResource,
    p1: *mut Isolate,
) {
    ExternalStringResourceBase::unaccount(p0 as *mut ExternalStringResourceBase, p1)
}

unsafe extern "C" fn external_one_byte_string_resource_vtable_estimate_memory_usage(
    p0: *const ExternalOneByteStringResource,
) -> usize {
    ExternalStringResourceBase::estimate_memory_usage(p0 as *const ExternalStringResourceBase)
}

unsafe extern "C" fn external_one_byte_string_resource_vtable_estimate_shared_memory_usage(
    p0: *const ExternalOneByteStringResource,
    p1: *mut SharedMemoryUsageRecorder,
) {
    ExternalStringResourceBase::estimate_shared_memory_usage(p0 as *const ExternalStringResourceBase, p1)
}

unsafe extern "C" fn external_one_byte_string_resource_vtable_dispose(p0: *mut ExternalOneByteStringResource) {
    ExternalStringResourceBase::dispose(p0 as *mut ExternalStringResourceBase)
}

unsafe extern "C" fn external_one_byte_string_resource_vtable_lock(p0: *const ExternalOneByteStringResource) {
    ExternalStringResourceBase::lock(p0 as *const ExternalStringResourceBase)
}

unsafe extern "C" fn external_one_byte_string_resource_vtable_unlock(p0: *const ExternalOneByteStringResource) {
    ExternalStringResourceBase::unlock(p0 as *const ExternalStringResourceBase)
}

unsafe extern "C" fn external_one_byte_string_resource_vtable_data(
    p0: *const ExternalOneByteStringResource,
) -> *const i8 {
    rt::pure_virtual()
}

unsafe extern "C" fn external_one_byte_string_resource_vtable_length(
    p0: *const ExternalOneByteStringResource,
) -> usize {
    rt::pure_virtual()
}

pub static EXTERNAL_ONE_BYTE_STRING_RESOURCE_VTABLE: rt::Const<(rt::VTable<ExternalOneByteStringResourceVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ExternalOneByteStringResourceVtable {
            destroy: external_one_byte_string_resource_vtable_destroy,
            delete: external_one_byte_string_resource_vtable_delete,
            is_cacheable: external_one_byte_string_resource_vtable_is_cacheable,
            unaccount: external_one_byte_string_resource_vtable_unaccount,
            estimate_memory_usage: external_one_byte_string_resource_vtable_estimate_memory_usage,
            estimate_shared_memory_usage: external_one_byte_string_resource_vtable_estimate_shared_memory_usage,
            dispose: external_one_byte_string_resource_vtable_dispose,
            lock: external_one_byte_string_resource_vtable_lock,
            unlock: external_one_byte_string_resource_vtable_unlock,
            data: external_one_byte_string_resource_vtable_data,
            length: external_one_byte_string_resource_vtable_length,
        },
    },));
