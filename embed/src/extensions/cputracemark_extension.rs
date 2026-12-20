// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/extensions/cputracemark-extension.cc, src/extensions/cputracemark-extension.h
// What libv8.so has in another form than src/extensions/cputracemark_extension.rs, or alone.

use super::*;

impl CpuTraceMarkExtension {
    pub unsafe extern "C" fn mark_c(p0: *const FunctionCallbackInfo<Value>) { Self::mark(p0) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CpuTraceMarkExtensionVtable {
    pub destroy: unsafe extern "C" fn(*mut CpuTraceMarkExtension),
    pub delete: unsafe extern "C" fn(*mut CpuTraceMarkExtension),
    pub get_native_function_template: unsafe extern "C" fn(*mut CpuTraceMarkExtension, *mut Isolate, usize) -> usize,
}

unsafe extern "C" fn cpu_trace_mark_extension_vtable_destroy(p0: *mut CpuTraceMarkExtension) {
    CpuTraceMarkExtension::destroy(p0)
}

unsafe extern "C" fn cpu_trace_mark_extension_vtable_delete(p0: *mut CpuTraceMarkExtension) {
    CpuTraceMarkExtension::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn cpu_trace_mark_extension_vtable_get_native_function_template(
    p0: *mut CpuTraceMarkExtension,
    p1: *mut Isolate,
    p2: usize,
) -> usize {
    rt::same_bytes(CpuTraceMarkExtension::get_native_function_template(p0, p1, rt::same_bytes(p2)))
}

pub static CPU_TRACE_MARK_EXTENSION_VTABLE: rt::Const<(rt::VTable<CpuTraceMarkExtensionVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CpuTraceMarkExtensionVtable {
            destroy: cpu_trace_mark_extension_vtable_destroy,
            delete: cpu_trace_mark_extension_vtable_delete,
            get_native_function_template: cpu_trace_mark_extension_vtable_get_native_function_template,
        },
    },));

impl CpuTraceMarkExtension {
    pub unsafe fn get_native_function_template(
        this: *mut Self,
        isolate: *mut Isolate,
        str_: Local<String>,
    ) -> Local<FunctionTemplate> {
        FunctionTemplate::make(
            isolate,
            Some(Self::mark_c),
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
}
