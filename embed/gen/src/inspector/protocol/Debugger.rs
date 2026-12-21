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
    Ptr::new(p0 as *mut u8)
        .sub(offset_of!(SearchMatch, base_search_match))
        .cast::<SearchMatch>()
        .append_serialized(Ptr::new(p1))
}

unsafe extern "C" fn search_match_vtable_destroy(p0: *mut Debugger::SearchMatch) {
    Ptr::new(p0 as *mut u8).sub(offset_of!(SearchMatch, base_search_match)).cast::<SearchMatch>().destroy()
}

unsafe extern "C" fn search_match_vtable_delete(p0: *mut Debugger::SearchMatch) {
    Ptr::new(p0 as *mut u8).sub(offset_of!(SearchMatch, base_search_match)).cast::<SearchMatch>().destroy();
    rt::operator_delete(Ptr::new(p0 as *mut u8).sub(offset_of!(SearchMatch, base_search_match)).cast::<rt::c_void>());
}

pub static SEARCH_MATCH_VTABLE: rt::Const<(rt::VTable<SearchMatchVtable>, rt::VTable<Debugger::SearchMatchVtable>)> =
    rt::Const::new((
        rt::VTable {
            offset_to_top: 0,
            type_info: ptr::null(),
            slots: SearchMatchVtable {
                append_serialized: |p0, p1| unsafe { (*p0).append_serialized(Ptr::new(p1)) },
                destroy: |p0| unsafe { (*p0).destroy() },
                delete: |p0| unsafe {
                    (*p0).destroy();
                    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
                },
            },
        },
        rt::VTable {
            offset_to_top: -(offset_of!(SearchMatch, base_search_match) as isize),
            type_info: ptr::null(),
            slots: Debugger::SearchMatchVtable {
                append_serialized: search_match_vtable_append_serialized,
                destroy: search_match_vtable_destroy,
                delete: search_match_vtable_delete,
            },
        },
    ));

pub unsafe fn search_match_from_binary_for_cxx(i0: usize, i1: usize) -> usize {
    let r = Debugger::SearchMatch::from_binary(Ptr::new(i0 as *mut u8), i1 as usize);
    let w_r = rt::c_words::<unique_ptr<Debugger::SearchMatch, default_delete<Debugger::SearchMatch>>, 1>(r);
    w_r[0]
}
