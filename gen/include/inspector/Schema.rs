// Copyright 2016 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From gen/include/inspector/Schema.h

use crate::gen_::include::inspector::Runtime::Exported;
use crate::lib::vector::VectorWasmType;

// ------------- Enums.

// ------------- Types.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Domain {
    pub base: Exported,
}

impl Domain {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Exported::new() };
        this.base.vptr = &raw const DOMAIN_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Exported::destroy(this as *mut Exported); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DomainVtable {
    pub append_serialized: unsafe fn(*const Domain, *mut VectorWasmType),
    pub destroy: unsafe fn(*mut Domain),
    pub delete: unsafe fn(*mut Domain),
}

pub static DOMAIN_VTABLE: rt::Const<(rt::VTable<DomainVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DomainVtable {
        append_serialized: |p0, p1| rt::pure_virtual(),
        destroy: Domain::destroy,
        delete: |p0| unsafe {
            Domain::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));
