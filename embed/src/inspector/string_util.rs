// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/inspector/string-util.cc, src/inspector/string-util.h
// What libv8.so has in another form than src/inspector/string_util.rs, or alone.

use super::*;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmptyStringBufferVtable {
    pub destroy: unsafe extern "C" fn(*mut EmptyStringBuffer),
    pub delete: unsafe extern "C" fn(*mut EmptyStringBuffer),
    pub string: unsafe extern "C" fn(*const EmptyStringBuffer) -> rt::InMemory<[u64; 3]>,
}

unsafe extern "C" fn empty_string_buffer_vtable_destroy(p0: *mut EmptyStringBuffer) { (*p0).destroy() }

unsafe extern "C" fn empty_string_buffer_vtable_delete(p0: *mut EmptyStringBuffer) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}

unsafe extern "C" fn empty_string_buffer_vtable_string(p0: *const EmptyStringBuffer) -> rt::InMemory<[u64; 3]> {
    rt::same_bytes((*p0).string())
}

pub static EMPTY_STRING_BUFFER_VTABLE: rt::Const<(rt::VTable<EmptyStringBufferVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: EmptyStringBufferVtable {
            destroy: empty_string_buffer_vtable_destroy,
            delete: empty_string_buffer_vtable_delete,
            string: empty_string_buffer_vtable_string,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringBuffer8Vtable {
    pub destroy: unsafe extern "C" fn(*mut StringBuffer8),
    pub delete: unsafe extern "C" fn(*mut StringBuffer8),
    pub string: unsafe extern "C" fn(*const StringBuffer8) -> rt::InMemory<[u64; 3]>,
}

unsafe extern "C" fn string_buffer8_vtable_destroy(p0: *mut StringBuffer8) { (*p0).destroy() }

unsafe extern "C" fn string_buffer8_vtable_delete(p0: *mut StringBuffer8) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}

unsafe extern "C" fn string_buffer8_vtable_string(p0: *const StringBuffer8) -> rt::InMemory<[u64; 3]> {
    rt::same_bytes((*p0).string())
}

pub static STRING_BUFFER8_VTABLE: rt::Const<(rt::VTable<StringBuffer8Vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: StringBuffer8Vtable {
        destroy: string_buffer8_vtable_destroy,
        delete: string_buffer8_vtable_delete,
        string: string_buffer8_vtable_string,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringBuffer16Vtable {
    pub destroy: unsafe extern "C" fn(*mut StringBuffer16),
    pub delete: unsafe extern "C" fn(*mut StringBuffer16),
    pub string: unsafe extern "C" fn(*const StringBuffer16) -> rt::InMemory<[u64; 3]>,
}

unsafe extern "C" fn string_buffer16_vtable_destroy(p0: *mut StringBuffer16) { (*p0).destroy() }

unsafe extern "C" fn string_buffer16_vtable_delete(p0: *mut StringBuffer16) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}

unsafe extern "C" fn string_buffer16_vtable_string(p0: *const StringBuffer16) -> rt::InMemory<[u64; 3]> {
    rt::same_bytes((*p0).string())
}

pub static STRING_BUFFER16_VTABLE: rt::Const<(rt::VTable<StringBuffer16Vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: StringBuffer16Vtable {
        destroy: string_buffer16_vtable_destroy,
        delete: string_buffer16_vtable_delete,
        string: string_buffer16_vtable_string,
    },
},));

pub unsafe fn string_buffer_create_for_cxx(
    _0: usize,
    _1: usize,
    _2: usize,
    _3: usize,
    _4: usize,
    _5: usize,
    s0: usize,
    s1: usize,
    s2: usize,
) -> usize {
    let r = StringBuffer::create(rt::from_c_words::<StringView, 3>([s0, s1, s2]));
    let w_r = rt::c_words::<unique_ptr<StringBuffer, default_delete<StringBuffer>>, 1>(r);
    w_r[0]
}
