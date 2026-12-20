// Copyright 2016 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From gen/include/inspector/Schema.h

use crate::gen_::include::inspector::Runtime::Exported;
use crate::lib::__vector::vector::vector_JsType;

// ------------- Enums.

// ------------- Types.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Domain_vtable {
    pub AppendSerialized: unsafe fn(*const Domain, *mut vector_JsType),
    pub destroy: unsafe fn(*mut Domain),
    pub delete: unsafe fn(*mut Domain),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Domain {
    pub base: Exported,
}

pub static Domain_VTABLE: rt::Const<(rt::VTable<Domain_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Domain_vtable {
        AppendSerialized: |p0, p1| rt::pure_virtual(),
        destroy: Domain::dtor,
        delete: |p0| unsafe {
            Domain::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl Domain {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Exported::new() };
        this.base.vptr = &raw const Domain_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Exported::dtor(this as *mut Exported); }
}
