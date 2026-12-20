// Copyright 2016 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From gen/include/inspector/Schema.h
// What libv8.so has in another form than gen/include/inspector/Schema.rs, or alone.

use super::*;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DomainVtable {
    pub append_serialized: unsafe extern "C" fn(*const Domain, *mut vector<u8, allocator<u8>>),
    pub destroy: unsafe extern "C" fn(*mut Domain),
    pub delete: unsafe extern "C" fn(*mut Domain),
}

unsafe extern "C" fn domain_vtable_append_serialized(p0: *const Domain, p1: *mut vector<u8, allocator<u8>>) {
    rt::pure_virtual()
}

unsafe extern "C" fn domain_vtable_destroy(p0: *mut Domain) { Domain::destroy(p0) }

unsafe extern "C" fn domain_vtable_delete(p0: *mut Domain) {
    Domain::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

pub static DOMAIN_VTABLE: rt::Const<(rt::VTable<DomainVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DomainVtable {
        append_serialized: domain_vtable_append_serialized,
        destroy: domain_vtable_destroy,
        delete: domain_vtable_delete,
    },
},));
