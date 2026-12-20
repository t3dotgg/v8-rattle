// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-extension.h

use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local;
use crate::include::v8_primitive::{
    String_, String__ExternalOneByteStringResource, String__ExternalOneByteStringResource_vtable,
};
use crate::include::v8_template::FunctionTemplate;

// --- Extensions ---

/// *
/// Ignore
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Extension_vtable {
    pub destroy: unsafe fn(*mut Extension),
    pub delete: unsafe fn(*mut Extension),
    pub GetNativeFunctionTemplate: unsafe fn(*mut Extension, *mut Isolate, usize) -> Local<FunctionTemplate>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Extension {
    pub vptr: *const rt::Table,
    pub name_: *const i8,
    pub source_: *mut String__ExternalOneByteStringResource,
    pub dep_count_: i32,
    pub deps_: *mut *const i8,
    pub auto_enable_: bool,
}

pub static Extension_VTABLE: rt::Const<(rt::VTable<Extension_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Extension_vtable {
        destroy: Extension::dtor,
        delete: |p0| unsafe {
            Extension::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        GetNativeFunctionTemplate: |p0, p1, p2| unsafe {
            Extension::GetNativeFunctionTemplate(p0, p1, rt::same_bytes(p2))
        },
    },
},));

impl Extension {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).vptr = &raw const Extension_VTABLE.0.0.slots as *const rt::Table;
        if !(*this).source_.is_null() {
            ((**((*this).source_ as *const *const String__ExternalOneByteStringResource_vtable)).delete)(
                (*this).source_,
            );
        }
    }

    #[inline]
    pub unsafe fn GetNativeFunctionTemplate(
        this: *mut Self,
        isolate: *mut Isolate,
        name: Local<String_>,
    ) -> Local<FunctionTemplate> {
        Local::<FunctionTemplate>::new()
    }

    #[inline]
    pub unsafe fn name(this: *const Self) -> *const i8 { (*this).name_ }

    #[inline]
    pub unsafe fn source(this: *const Self) -> *const String__ExternalOneByteStringResource { (*this).source_ }

    #[inline]
    pub unsafe fn dependency_count(this: *const Self) -> i32 { (*this).dep_count_ }

    #[inline]
    pub unsafe fn dependencies(this: *const Self) -> *mut *const i8 { (*this).deps_ }

    #[inline]
    pub unsafe fn set_auto_enable(this: *mut Self, value: bool) { (*this).auto_enable_ = value; }

    #[inline]
    pub unsafe fn auto_enable(this: *mut Self) -> bool { (*this).auto_enable_ }
}
