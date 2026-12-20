// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-array-buffer.h
// What libv8.so has in another form than include/v8_array_buffer.rs, or alone.

use super::*;

impl BackingStoreInitializationMode {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::ZeroInitialized as i32 || number > Self::Uninitialized as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl BackingStoreOnFailureMode {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::ReturnNull as i32 || number > Self::OutOfMemory as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl BackingStore {
    pub unsafe extern "C" fn empty_deleter_c(p0: *mut rt::c_void, p1: usize, p2: *mut rt::c_void) {
        Self::empty_deleter(p0, p1, p2)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferAllocatorVtable {
    pub destroy: unsafe extern "C" fn(*mut ArrayBufferAllocator),
    pub delete: unsafe extern "C" fn(*mut ArrayBufferAllocator),
    pub allocate: unsafe extern "C" fn(*mut ArrayBufferAllocator, usize) -> *mut rt::c_void,
    pub allocate_uninitialized: unsafe extern "C" fn(*mut ArrayBufferAllocator, usize) -> *mut rt::c_void,
    pub free: unsafe extern "C" fn(*mut ArrayBufferAllocator, *mut rt::c_void, usize),
    pub max_allocation_size: unsafe extern "C" fn(*const ArrayBufferAllocator) -> usize,
    pub get_page_allocator: unsafe extern "C" fn(*mut ArrayBufferAllocator) -> *mut PageAllocator,
}

unsafe extern "C" fn array_buffer_allocator_vtable_destroy(p0: *mut ArrayBufferAllocator) {
    ArrayBufferAllocator::destroy(p0)
}

unsafe extern "C" fn array_buffer_allocator_vtable_delete(p0: *mut ArrayBufferAllocator) {
    ArrayBufferAllocator::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn array_buffer_allocator_vtable_allocate(
    p0: *mut ArrayBufferAllocator,
    p1: usize,
) -> *mut rt::c_void {
    rt::pure_virtual()
}

unsafe extern "C" fn array_buffer_allocator_vtable_allocate_uninitialized(
    p0: *mut ArrayBufferAllocator,
    p1: usize,
) -> *mut rt::c_void {
    rt::pure_virtual()
}

unsafe extern "C" fn array_buffer_allocator_vtable_free(p0: *mut ArrayBufferAllocator, p1: *mut rt::c_void, p2: usize) {
    rt::pure_virtual()
}

unsafe extern "C" fn array_buffer_allocator_vtable_max_allocation_size(p0: *const ArrayBufferAllocator) -> usize {
    ArrayBufferAllocator::max_allocation_size(p0)
}

unsafe extern "C" fn array_buffer_allocator_vtable_get_page_allocator(
    p0: *mut ArrayBufferAllocator,
) -> *mut PageAllocator {
    ArrayBufferAllocator::get_page_allocator(p0)
}

pub static ARRAY_BUFFER_ALLOCATOR_VTABLE: rt::Const<(rt::VTable<ArrayBufferAllocatorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ArrayBufferAllocatorVtable {
            destroy: array_buffer_allocator_vtable_destroy,
            delete: array_buffer_allocator_vtable_delete,
            allocate: array_buffer_allocator_vtable_allocate,
            allocate_uninitialized: array_buffer_allocator_vtable_allocate_uninitialized,
            free: array_buffer_allocator_vtable_free,
            max_allocation_size: array_buffer_allocator_vtable_max_allocation_size,
            get_page_allocator: array_buffer_allocator_vtable_get_page_allocator,
        },
    },));
