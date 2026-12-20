// Copyright 2016 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From gen/include/inspector/Debugger.h

use crate::gen_::include::inspector::Runtime::Exported;
use crate::lib::memory::allocator;
use crate::lib::vector::vector;
use std::ptr;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::memory::Delete;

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
        this.base.vptr = rt::table!(SEARCH_MATCH_VTABLE);
        this
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const SearchMatchVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Exported::destroy(this as *mut Exported); }
}

#[cfg(not(feature = "libv8.so"))]
rt::forward!(SearchMatch as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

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
        destroy: SearchMatch::destroy,
        delete: |p0| unsafe {
            SearchMatch::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/gen/include/inspector/Debugger.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
