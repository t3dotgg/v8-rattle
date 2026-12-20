// Copyright 2016 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From gen/include/inspector/Debugger.h

use crate::gen_::include::inspector::Runtime::Exported;
use crate::lib::__vector::vector::vector_JsType;

// ------------- Types.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SearchMatch_vtable {
    pub AppendSerialized: unsafe fn(*const SearchMatch, *mut vector_JsType),
    pub destroy: unsafe fn(*mut SearchMatch),
    pub delete: unsafe fn(*mut SearchMatch),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SearchMatch {
    pub base: Exported,
}

pub static SearchMatch_VTABLE: rt::Const<(rt::VTable<SearchMatch_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SearchMatch_vtable {
        AppendSerialized: |p0, p1| rt::pure_virtual(),
        destroy: SearchMatch::dtor,
        delete: |p0| unsafe {
            SearchMatch::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl SearchMatch {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Exported::new() };
        this.base.vptr = &raw const SearchMatch_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Exported::dtor(this as *mut Exported); }
}
