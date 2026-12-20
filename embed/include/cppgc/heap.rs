// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/heap.h
// What libv8.so has in another form than include/cppgc/heap.rs, or alone.

use super::*;

impl HeapOptions {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        VectorCustomSpaceBase::destroy_custom_space_base(&raw mut (*this).custom_spaces);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapVtable {
    pub destroy: unsafe extern "C" fn(*mut Heap),
    pub delete: unsafe extern "C" fn(*mut Heap),
}

unsafe extern "C" fn heap_vtable_destroy(p0: *mut Heap) { Heap::destroy(p0) }

unsafe extern "C" fn heap_vtable_delete(p0: *mut Heap) {
    Heap::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

pub static HEAP_VTABLE: rt::Const<(rt::VTable<HeapVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapVtable { destroy: heap_vtable_destroy, delete: heap_vtable_delete },
},));
