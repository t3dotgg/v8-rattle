// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/extensions/cputracemark-extension.cc, src/extensions/cputracemark-extension.h

use std::ptr;
use crate::include::v8_extension::Extension;
use crate::include::v8_function_callback::FunctionCallbackInfo;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local;
use crate::include::v8_object::SideEffectType;
use crate::include::v8_primitive::{ExternalOneByteStringResource, String};
use crate::include::v8_template::{ConstructorBehavior, FunctionTemplate};
use crate::include::v8_value::Value;
use crate::lib::span::span;
use crate::src::base::strings::snprintf;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::api::api::validate_callback_info_value};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CpuTraceMarkExtension {
    pub vptr: Ptr<rt::Table>,
    pub name: Ptr<i8>,
    pub source: Ptr<ExternalOneByteStringResource>,
    pub dep_count: i32,
    pub deps: Ptr<Ptr<i8>>,
    pub auto_enable: bool,
    pub buffer: [i8; 50],
}

impl CpuTraceMarkExtension {
    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<CpuTraceMarkExtensionVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { Extension::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, fun_name: Ptr<i8>) {
        self.m().vptr = Ptr::new(rt::table!(CPU_TRACE_MARK_EXTENSION_VTABLE));
        Extension::construct(
            self,
            c"v8/cpumark".p(),
            Self::build_source(self.buffer.p().cast(), rt::len(self.buffer.p()), fun_name),
            0,
            Ptr::null(),
            -1,
        );
        self.m().vptr = Ptr::new(rt::table!(CPU_TRACE_MARK_EXTENSION_VTABLE));
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn mark_plain(p0: *const FunctionCallbackInfo<Value>) { Self::mark(Ptr::new(p0)) }

    #[inline]
    pub unsafe fn build_source(buf: Ptr<i8>, size: usize, fun_name: Ptr<i8>) -> Ptr<i8> {
        snprintf(span::with_first(buf, size), c"native function %s();".p(), rt::va!(fun_name));
        buf
    }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CpuTraceMarkExtensionVtable {
    pub destroy: unsafe fn(*mut CpuTraceMarkExtension),
    pub delete: unsafe fn(*mut CpuTraceMarkExtension),
    pub get_native_function_template:
        unsafe fn(*mut CpuTraceMarkExtension, *mut Isolate, usize) -> Local<FunctionTemplate>,
}

#[cfg(not(feature = "libv8.so"))]
pub static CPU_TRACE_MARK_EXTENSION_VTABLE: rt::Const<(rt::VTable<CpuTraceMarkExtensionVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: CpuTraceMarkExtensionVtable {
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

rt::derives!(CpuTraceMarkExtension as Extension);

impl CpuTraceMarkExtension {
    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn get_native_function_template(
        &self,
        isolate: Ptr<Isolate>,
        str_: Local<String>,
    ) -> Local<FunctionTemplate> {
        FunctionTemplate::make(
            isolate,
            Some(Self::mark_plain),
            Local::new(),
            Local::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
            Ptr::null(),
            0,
            0,
            0,
        )
    }

    pub unsafe fn mark(info: Ptr<FunctionCallbackInfo<Value>>) {
        rt::dcheck!(validate_callback_info_value(info));
        if info.length() < 1 || !info.index(0).is_uint32() {
            info.get_isolate().throw_error::<60, 60>(Ptr::new(rt::literal(
                b"First parameter to cputracemark() must be a unsigned int32.\0",
            )));
            return;
        }
        // for non msvc build
        let param = info.index(0).uint32_value(info.get_isolate().get_current_context()).to_checked();
        let registers = rt::cpuid(0x4711 | (param << 16), 0u32);
        let magic_dummy = registers[0] as i32;
        // no msvc build support yet.
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/extensions/cputracemark_extension.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
