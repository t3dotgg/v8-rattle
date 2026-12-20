// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-extension.h

use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local;
use crate::include::v8_primitive::{ExternalOneByteStringResource, ExternalOneByteStringResourceVtable, String};
use crate::include::v8_template::FunctionTemplate;

// --- Extensions ---

/// *
/// Ignore
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Extension {
    pub vptr: *const rt::Table,
    pub name: *const i8,
    pub source: *mut ExternalOneByteStringResource,
    pub dep_count: i32,
    pub deps: *mut *const i8,
    pub auto_enable: bool,
}

impl Extension {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).vptr = &raw const EXTENSION_VTABLE.0.0.slots as *const rt::Table;
        if !(*this).source.is_null() {
            ((**((*this).source as *const *const ExternalOneByteStringResourceVtable)).delete)((*this).source);
        }
    }

    #[inline]
    pub unsafe fn get_native_function_template(
        this: *mut Self,
        isolate: *mut Isolate,
        name: Local<String>,
    ) -> Local<FunctionTemplate> {
        Local::<FunctionTemplate>::new()
    }

    #[inline]
    pub unsafe fn name(this: *const Self) -> *const i8 { (*this).name }

    #[inline]
    pub unsafe fn source(this: *const Self) -> *const ExternalOneByteStringResource { (*this).source }

    #[inline]
    pub unsafe fn dependency_count(this: *const Self) -> i32 { (*this).dep_count }

    #[inline]
    pub unsafe fn dependencies(this: *const Self) -> *mut *const i8 { (*this).deps }

    #[inline]
    pub unsafe fn set_auto_enable(this: *mut Self, value: bool) { (*this).auto_enable = value; }

    #[inline]
    pub unsafe fn auto_enable(this: *mut Self) -> bool { (*this).auto_enable }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExtensionVtable {
    pub destroy: unsafe fn(*mut Extension),
    pub delete: unsafe fn(*mut Extension),
    pub get_native_function_template: unsafe fn(*mut Extension, *mut Isolate, usize) -> Local<FunctionTemplate>,
}

pub static EXTENSION_VTABLE: rt::Const<(rt::VTable<ExtensionVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ExtensionVtable {
        destroy: Extension::destroy,
        delete: |p0| unsafe {
            Extension::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        get_native_function_template: |p0, p1, p2| unsafe {
            Extension::get_native_function_template(p0, p1, rt::same_bytes(p2))
        },
    },
},));
