// Copyright 2016 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From gen/src/inspector/protocol/Debugger.cpp, gen/src/inspector/protocol/Debugger.h
// What libv8.so has in another form than gen/src/inspector/protocol/Debugger.rs, or alone.

use super::*;

unsafe extern "C" fn search_match_vtable_append_serialized(
    p0: *const Debugger::SearchMatch,
    p1: *mut vector<u8, allocator<u8>>,
) {
    SearchMatch::append_serialized(
        (p0 as *const u8).sub(offset_of!(SearchMatch, base_search_match)) as *const SearchMatch,
        p1,
    )
}

unsafe extern "C" fn search_match_vtable_destroy(p0: *mut Debugger::SearchMatch) {
    SearchMatch::destroy((p0 as *mut u8).sub(offset_of!(SearchMatch, base_search_match)) as *mut SearchMatch)
}

unsafe extern "C" fn search_match_vtable_delete(p0: *mut Debugger::SearchMatch) {
    SearchMatch::destroy((p0 as *mut u8).sub(offset_of!(SearchMatch, base_search_match)) as *mut SearchMatch);
    rt::operator_delete((p0 as *mut u8).sub(offset_of!(SearchMatch, base_search_match)) as *mut rt::c_void);
}

pub static SEARCH_MATCH_VTABLE: rt::Const<(rt::VTable<SearchMatchVtable>, rt::VTable<Debugger::SearchMatchVtable>)> =
    rt::Const::new((
        rt::VTable {
            offset_to_top: 0,
            type_info: std::ptr::null(),
            slots: SearchMatchVtable {
                append_serialized: SearchMatch::append_serialized,
                destroy: SearchMatch::destroy,
                delete: |p0| unsafe {
                    SearchMatch::destroy(p0);
                    rt::operator_delete(p0 as *mut rt::c_void);
                },
            },
        },
        rt::VTable {
            offset_to_top: -(offset_of!(SearchMatch, base_search_match) as isize),
            type_info: std::ptr::null(),
            slots: Debugger::SearchMatchVtable {
                append_serialized: search_match_vtable_append_serialized,
                destroy: search_match_vtable_destroy,
                delete: search_match_vtable_delete,
            },
        },
    ));

pub unsafe fn search_match_from_binary_for_cxx(i0: usize, i1: usize) -> usize {
    let r = Debugger::SearchMatch::from_binary(i0 as *const u8, i1 as usize);
    let w_r = rt::c_words::<unique_ptr<Debugger::SearchMatch, default_delete<Debugger::SearchMatch>>, 1>(r);
    w_r[0]
}
