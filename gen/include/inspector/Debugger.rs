// Copyright 2016 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From gen/include/inspector/Debugger.h

use std::ptr;
use crate::gen_::include::inspector::Runtime::Exported;
use crate::lib::memory::allocator;
use crate::lib::vector::vector;
use rt::{Place as _, Ptr, Text as _};

// ------------- Types.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SearchMatch {
    pub base: Exported,
}

rt::derives!(SearchMatch, base: Exported);

impl SearchMatch {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Exported::new() };
        this.vptr = Ptr::new(rt::table!(SEARCH_MATCH_VTABLE));
        this
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<SearchMatchVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { Exported::destroy(self); }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SearchMatchVtable {
    pub append_serialized: unsafe fn(*const SearchMatch, *mut vector<u8, allocator<u8>>),
    pub destroy: unsafe fn(*mut SearchMatch),
    pub delete: unsafe fn(*mut SearchMatch),
}

#[cfg(not(feature = "libv8.so"))]
pub static SEARCH_MATCH_VTABLE: rt::Const<(rt::VTable<SearchMatchVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SearchMatchVtable {
        append_serialized: |p0, p1| rt::pure_virtual(),
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
    },
},));

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/gen/include/inspector/Debugger.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
