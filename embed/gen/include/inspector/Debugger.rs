// Copyright 2016 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From gen/include/inspector/Debugger.h
// What libv8.so has in another form than gen/include/inspector/Debugger.rs, or alone.

use super::*;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SearchMatchVtable {
    pub append_serialized: unsafe extern "C" fn(*const SearchMatch, *mut vector<u8, allocator<u8>>),
    pub destroy: unsafe extern "C" fn(*mut SearchMatch),
    pub delete: unsafe extern "C" fn(*mut SearchMatch),
}

unsafe extern "C" fn search_match_vtable_append_serialized(p0: *const SearchMatch, p1: *mut vector<u8, allocator<u8>>) {
    rt::pure_virtual()
}

unsafe extern "C" fn search_match_vtable_destroy(p0: *mut SearchMatch) { SearchMatch::destroy(p0) }

unsafe extern "C" fn search_match_vtable_delete(p0: *mut SearchMatch) {
    SearchMatch::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

pub static SEARCH_MATCH_VTABLE: rt::Const<(rt::VTable<SearchMatchVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SearchMatchVtable {
        append_serialized: search_match_vtable_append_serialized,
        destroy: search_match_vtable_destroy,
        delete: search_match_vtable_delete,
    },
},));
