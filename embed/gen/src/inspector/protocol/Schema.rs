// Copyright 2016 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From gen/src/inspector/protocol/Schema.cpp, gen/src/inspector/protocol/Schema.h
// What libv8.so has in another form than gen/src/inspector/protocol/Schema.rs, or alone.

use super::*;

unsafe extern "C" fn domain_vtable_append_serialized(p0: *const Schema::Domain, p1: *mut vector<u8, allocator<u8>>) {
    Domain::append_serialized((p0 as *const u8).sub(offset_of!(Domain, base_domain)) as *const Domain, p1)
}

unsafe extern "C" fn domain_vtable_destroy(p0: *mut Schema::Domain) {
    Domain::destroy((p0 as *mut u8).sub(offset_of!(Domain, base_domain)) as *mut Domain)
}

unsafe extern "C" fn domain_vtable_delete(p0: *mut Schema::Domain) {
    Domain::destroy((p0 as *mut u8).sub(offset_of!(Domain, base_domain)) as *mut Domain);
    rt::operator_delete((p0 as *mut u8).sub(offset_of!(Domain, base_domain)) as *mut rt::c_void);
}

pub static DOMAIN_VTABLE: rt::Const<(rt::VTable<DomainVtable>, rt::VTable<Schema::DomainVtable>)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DomainVtable {
            append_serialized: Domain::append_serialized,
            destroy: Domain::destroy,
            delete: |p0| unsafe {
                Domain::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(Domain, base_domain) as isize),
        type_info: std::ptr::null(),
        slots: Schema::DomainVtable {
            append_serialized: domain_vtable_append_serialized,
            destroy: domain_vtable_destroy,
            delete: domain_vtable_delete,
        },
    },
));

pub unsafe fn domain_from_binary_for_cxx(i0: usize, i1: usize) -> usize {
    let r = Schema::Domain::from_binary(i0 as *const u8, i1 as usize);
    let w_r = rt::c_words::<unique_ptr<Schema::Domain, default_delete<Schema::Domain>>, 1>(r);
    w_r[0]
}
