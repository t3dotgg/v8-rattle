// Copyright 2016 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From gen/include/inspector/Debugger.h

use crate::gen_::include::inspector::Runtime::Exported;
use crate::lib::vector::VectorWasmType;

// ------------- Types.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SearchMatch {
    pub base: Exported,
}

impl SearchMatch {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Exported::new() };
        this.base.vptr = &raw const SEARCH_MATCH_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Exported::destroy(this as *mut Exported); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SearchMatchVtable {
    pub append_serialized: unsafe fn(*const SearchMatch, *mut VectorWasmType),
    pub destroy: unsafe fn(*mut SearchMatch),
    pub delete: unsafe fn(*mut SearchMatch),
}

pub static SEARCH_MATCH_VTABLE: rt::Const<(rt::VTable<SearchMatchVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SearchMatchVtable {
        append_serialized: |p0, p1| rt::pure_virtual(),
        destroy: SearchMatch::destroy,
        delete: |p0| unsafe {
            SearchMatch::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));
