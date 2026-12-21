// Copyright 2016 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From gen/src/inspector/protocol/Schema.cpp, gen/src/inspector/protocol/Schema.h
// What libv8.so has in another form than gen/src/inspector/protocol/Schema.rs, or alone.

use super::*;

unsafe extern "C" fn domain_vtable_append_serialized(p0: *const Schema::Domain, p1: *mut vector<u8, allocator<u8>>) {
    Ptr::new(p0 as *mut u8).sub(offset_of!(Domain, base_domain)).cast::<Domain>().append_serialized(Ptr::new(p1))
}

unsafe extern "C" fn domain_vtable_destroy(p0: *mut Schema::Domain) {
    Ptr::new(p0 as *mut u8).sub(offset_of!(Domain, base_domain)).cast::<Domain>().destroy()
}

unsafe extern "C" fn domain_vtable_delete(p0: *mut Schema::Domain) {
    Ptr::new(p0 as *mut u8).sub(offset_of!(Domain, base_domain)).cast::<Domain>().destroy();
    rt::operator_delete(Ptr::new(p0 as *mut u8).sub(offset_of!(Domain, base_domain)).cast::<rt::c_void>());
}

pub static DOMAIN_VTABLE: rt::Const<(rt::VTable<DomainVtable>, rt::VTable<Schema::DomainVtable>)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: DomainVtable {
            append_serialized: |p0, p1| unsafe { (*p0).append_serialized(Ptr::new(p1)) },
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(Domain, base_domain) as isize),
        type_info: ptr::null(),
        slots: Schema::DomainVtable {
            append_serialized: domain_vtable_append_serialized,
            destroy: domain_vtable_destroy,
            delete: domain_vtable_delete,
        },
    },
));

pub unsafe fn domain_from_binary_for_cxx(i0: usize, i1: usize) -> usize {
    let r = Schema::Domain::from_binary(Ptr::new(i0 as *mut u8), i1 as usize);
    let w_r = rt::c_words::<unique_ptr<Schema::Domain, default_delete<Schema::Domain>>, 1>(r);
    w_r[0]
}
