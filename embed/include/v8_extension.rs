// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-extension.h
// What libv8.so has in another form than include/v8_extension.rs, or alone.

use super::*;
use crate::include::v8_primitive::ExternalOneByteStringResourceVtable;

impl Extension {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).vptr = rt::table!(EXTENSION_VTABLE);
        if !(*this).source.is_null() {
            ((**((*this).source as *const *const ExternalOneByteStringResourceVtable)).delete)((*this).source);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExtensionVtable {
    pub destroy: unsafe extern "C" fn(*mut Extension),
    pub delete: unsafe extern "C" fn(*mut Extension),
    pub get_native_function_template: unsafe extern "C" fn(*mut Extension, *mut Isolate, usize) -> usize,
}

unsafe extern "C" fn extension_vtable_destroy(p0: *mut Extension) { Extension::destroy(p0) }

unsafe extern "C" fn extension_vtable_delete(p0: *mut Extension) {
    Extension::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn extension_vtable_get_native_function_template(
    p0: *mut Extension,
    p1: *mut Isolate,
    p2: usize,
) -> usize {
    rt::same_bytes(Extension::get_native_function_template(p0, p1, rt::same_bytes(p2)))
}

pub static EXTENSION_VTABLE: rt::Const<(rt::VTable<ExtensionVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ExtensionVtable {
        destroy: extension_vtable_destroy,
        delete: extension_vtable_delete,
        get_native_function_template: extension_vtable_get_native_function_template,
    },
},));
