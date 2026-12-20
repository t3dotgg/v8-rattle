// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/extensions/cputracemark-extension.cc, src/extensions/cputracemark-extension.h

use crate::include::v8_data::Data;
use crate::include::v8_extension::Extension;
use crate::include::v8_fast_api_calls::CFunction;
use crate::include::v8_function_callback::FunctionCallbackInfo;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local;
use crate::include::v8_maybe::Maybe;
use crate::include::v8_object::SideEffectType;
use crate::include::v8_primitive::{ExternalOneByteStringResource, String};
use crate::include::v8_template::{ConstructorBehavior, FunctionTemplate, Signature};
use crate::include::v8_value::Value;
use crate::lib::memory::ConstructWithFunName;
use crate::lib::span::span;
use crate::src::base::strings::sn_print_f;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::memory::Delete;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CpuTraceMarkExtension {
    pub vptr: *const rt::Table,
    pub name: *const i8,
    pub source: *mut ExternalOneByteStringResource,
    pub dep_count: i32,
    pub deps: *mut *const i8,
    pub auto_enable: bool,
    pub buffer: [i8; 50],
}

impl CpuTraceMarkExtension {
    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const CpuTraceMarkExtensionVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Extension::destroy(this as *mut Extension); }
}

#[cfg(not(feature = "libv8.so"))]
rt::forward!(CpuTraceMarkExtension as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl CpuTraceMarkExtension {
    #[inline]
    pub unsafe fn construct(this: *mut Self, fun_name: *const i8) {
        (*this).vptr = rt::table!(CPU_TRACE_MARK_EXTENSION_VTABLE);
        Extension::construct(
            this as *mut Extension,
            c"v8/cpumark".as_ptr(),
            Self::build_source(&raw mut (*this).buffer as *mut i8, rt::len(&raw const (*this).buffer), fun_name),
            0,
            std::ptr::null_mut::<*const i8>(),
            -1,
        );
        (*this).vptr = rt::table!(CPU_TRACE_MARK_EXTENSION_VTABLE);
    }

    #[inline]
    pub unsafe fn build_source(buf: *mut i8, size: usize, fun_name: *const i8) -> *const i8 {
        sn_print_f(<span<i8>>::with_first(buf, size), c"native function %s();".as_ptr(), rt::va!(fun_name));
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
        type_info: std::ptr::null(),
        slots: CpuTraceMarkExtensionVtable {
            destroy: CpuTraceMarkExtension::destroy,
            delete: |p0| unsafe {
                CpuTraceMarkExtension::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            get_native_function_template: |p0, p1, p2| unsafe {
                CpuTraceMarkExtension::get_native_function_template(p0, p1, rt::same_bytes(p2))
            },
        },
    },));

rt::forward!(CpuTraceMarkExtension as ConstructWithFunName: construct(this: *mut Self, fun_name: *const i8) = Self::construct);

impl CpuTraceMarkExtension {
    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn get_native_function_template(
        this: *mut Self,
        isolate: *mut Isolate,
        str_: Local<String>,
    ) -> Local<FunctionTemplate> {
        FunctionTemplate::make(
            isolate,
            Some(Self::mark),
            Local::<Data>::new(),
            Local::<Signature>::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        )
    }

    pub unsafe fn mark(info: *const FunctionCallbackInfo<Value>) {
        if FunctionCallbackInfo::<Value>::length(info) < 1
            || !Value::is_uint32(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0)))
        {
            Isolate::throw_error::<60, 60>(
                FunctionCallbackInfo::<Value>::get_isolate(info),
                rt::literal(b"First parameter to cputracemark() must be a unsigned int32.\0"),
            );
            return;
        }
        // for non msvc build
        let param = Maybe::<u32>::to_checked(&Value::uint32_value(
            Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0)),
            Isolate::get_current_context(FunctionCallbackInfo::<Value>::get_isolate(info)),
        ));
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
