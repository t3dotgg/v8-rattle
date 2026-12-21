// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-extension.h

use std::ptr;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local;
use crate::include::v8_primitive::{ExternalOneByteStringResource, String};
use crate::include::v8_template::FunctionTemplate;
use rt::{Place as _, Ptr, Text as _};

// --- Extensions ---

/// Ignore
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Extension {
    pub vptr: Ptr<rt::Table>,
    pub name: Ptr<i8>,
    pub source: Ptr<ExternalOneByteStringResource>,
    pub dep_count: i32,
    pub deps: Ptr<Ptr<i8>>,
    pub auto_enable: bool,
}

impl Extension {
    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<ExtensionVtable>>()).delete)(self.p().raw()) }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(EXTENSION_VTABLE));
        if !self.source.is_null() {
            self.source.delete();
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn dyn_get_native_function_template(
        &self,
        isolate: Ptr<Isolate>,
        name: Local<String>,
    ) -> Local<FunctionTemplate> {
        ((*self.p().cast::<Ptr<ExtensionVtable>>()).get_native_function_template)(
            self.p().raw(),
            isolate.raw(),
            rt::same_bytes(name),
        )
    }

    #[inline]
    pub unsafe fn get_native_function_template(
        &self,
        isolate: Ptr<Isolate>,
        name: Local<String>,
    ) -> Local<FunctionTemplate> {
        Local::new()
    }

    #[inline]
    pub unsafe fn name(&self) -> Ptr<i8> { self.name }

    #[inline]
    pub unsafe fn source(&self) -> Ptr<ExternalOneByteStringResource> { self.source }

    #[inline]
    pub unsafe fn dependency_count(&self) -> i32 { self.dep_count }

    #[inline]
    pub unsafe fn dependencies(&self) -> Ptr<Ptr<i8>> { self.deps }

    #[inline]
    pub unsafe fn set_auto_enable(&self, value: bool) { self.m().auto_enable = value; }

    #[inline]
    pub unsafe fn auto_enable(&self) -> bool { self.auto_enable }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExtensionVtable {
    pub destroy: unsafe fn(*mut Extension),
    pub delete: unsafe fn(*mut Extension),
    pub get_native_function_template: unsafe fn(*mut Extension, *mut Isolate, usize) -> Local<FunctionTemplate>,
}

#[cfg(not(feature = "libv8.so"))]
pub static EXTENSION_VTABLE: rt::Const<(rt::VTable<ExtensionVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ExtensionVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        get_native_function_template: |p0, p1, p2| unsafe {
            (*p0).get_native_function_template(Ptr::new(p1), rt::same_bytes(p2))
        },
    },
},));

#[cfg(feature = "libv8.so")]
#[path = "../embed/include/v8_extension.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
