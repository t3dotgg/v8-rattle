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
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(EXTENSION_VTABLE));
        if !self.source.is_null() {
            ((*self.source.cast::<Ptr<ExternalOneByteStringResourceVtable>>()).delete)(self.source.raw());
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExtensionVtable {
    pub destroy: unsafe extern "C" fn(*mut Extension),
    pub delete: unsafe extern "C" fn(*mut Extension),
    pub get_native_function_template: unsafe extern "C" fn(*mut Extension, *mut Isolate, u64) -> u64,
}

unsafe extern "C" fn extension_vtable_destroy(p0: *mut Extension) { (*p0).destroy() }

unsafe extern "C" fn extension_vtable_delete(p0: *mut Extension) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}

unsafe extern "C" fn extension_vtable_get_native_function_template(
    p0: *mut Extension,
    p1: *mut Isolate,
    p2: u64,
) -> u64 {
    rt::same_bytes((*p0).get_native_function_template(Ptr::new(p1), rt::same_bytes(p2)))
}

pub static EXTENSION_VTABLE: rt::Const<(rt::VTable<ExtensionVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ExtensionVtable {
        destroy: extension_vtable_destroy,
        delete: extension_vtable_delete,
        get_native_function_template: extension_vtable_get_native_function_template,
    },
},));
