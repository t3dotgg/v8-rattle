// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/libplatform/default-thread-isolated-allocator.cc, src/libplatform/default-thread-isolated-allocator.h
// What libv8.so has in another form than src/libplatform/default_thread_isolated_allocator.rs, or alone.

use super::*;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultThreadIsolatedAllocatorVtable {
    pub destroy: unsafe extern "C" fn(*mut DefaultThreadIsolatedAllocator),
    pub delete: unsafe extern "C" fn(*mut DefaultThreadIsolatedAllocator),
    pub allocate: unsafe extern "C" fn(*mut DefaultThreadIsolatedAllocator, usize) -> *mut rt::c_void,
    pub free: unsafe extern "C" fn(*mut DefaultThreadIsolatedAllocator, *mut rt::c_void),
    pub type_: unsafe extern "C" fn(*const DefaultThreadIsolatedAllocator) -> i32,
    pub pkey: unsafe extern "C" fn(*const DefaultThreadIsolatedAllocator) -> i32,
}

unsafe extern "C" fn default_thread_isolated_allocator_vtable_destroy(p0: *mut DefaultThreadIsolatedAllocator) {
    DefaultThreadIsolatedAllocator::destroy(p0)
}

unsafe extern "C" fn default_thread_isolated_allocator_vtable_delete(p0: *mut DefaultThreadIsolatedAllocator) {
    DefaultThreadIsolatedAllocator::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn default_thread_isolated_allocator_vtable_allocate(
    p0: *mut DefaultThreadIsolatedAllocator,
    p1: usize,
) -> *mut rt::c_void {
    DefaultThreadIsolatedAllocator::allocate(p0, p1)
}

unsafe extern "C" fn default_thread_isolated_allocator_vtable_free(
    p0: *mut DefaultThreadIsolatedAllocator,
    p1: *mut rt::c_void,
) {
    DefaultThreadIsolatedAllocator::free(p0, p1)
}

unsafe extern "C" fn default_thread_isolated_allocator_vtable_type_(p0: *const DefaultThreadIsolatedAllocator) -> i32 {
    DefaultThreadIsolatedAllocator::type_(p0) as i32
}

unsafe extern "C" fn default_thread_isolated_allocator_vtable_pkey(p0: *const DefaultThreadIsolatedAllocator) -> i32 {
    DefaultThreadIsolatedAllocator::pkey(p0)
}

pub static DEFAULT_THREAD_ISOLATED_ALLOCATOR_VTABLE: rt::Const<(rt::VTable<DefaultThreadIsolatedAllocatorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DefaultThreadIsolatedAllocatorVtable {
            destroy: default_thread_isolated_allocator_vtable_destroy,
            delete: default_thread_isolated_allocator_vtable_delete,
            allocate: default_thread_isolated_allocator_vtable_allocate,
            free: default_thread_isolated_allocator_vtable_free,
            type_: default_thread_isolated_allocator_vtable_type_,
            pkey: default_thread_isolated_allocator_vtable_pkey,
        },
    },));
