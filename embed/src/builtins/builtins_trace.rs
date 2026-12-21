// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-trace.cc
// What libv8.so has in another form than src/builtins/builtins_trace.rs, or alone.

use super::*;
use crate::include::v8_platform::TracingControllerVtable;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonTraceValueVtable {
    pub destroy: unsafe extern "C" fn(*mut JsonTraceValue),
    pub delete: unsafe extern "C" fn(*mut JsonTraceValue),
    pub append_as_trace_format: unsafe extern "C" fn(*const JsonTraceValue, *mut string),
}

unsafe extern "C" fn json_trace_value_vtable_destroy(p0: *mut JsonTraceValue) { (*p0).destroy() }

unsafe extern "C" fn json_trace_value_vtable_delete(p0: *mut JsonTraceValue) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}

unsafe extern "C" fn json_trace_value_vtable_append_as_trace_format(p0: *const JsonTraceValue, p1: *mut string) {
    (*p0).append_as_trace_format(Ptr::new(p1))
}

pub static JSON_TRACE_VALUE_VTABLE: rt::Const<(rt::VTable<JsonTraceValueVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: JsonTraceValueVtable {
        destroy: json_trace_value_vtable_destroy,
        delete: json_trace_value_vtable_delete,
        append_as_trace_format: json_trace_value_vtable_append_as_trace_format,
    },
},));

pub unsafe fn get_category_group_enabled(isolate: Ptr<Isolate>, string: DirectHandle<String>) -> Ptr<u8> {
    rt::object!(category = MaybeUtf8::construct(isolate, string));
    let object = TraceEventHelper::get_tracing_controller();
    Ptr::new(((*object.cast::<Ptr<TracingControllerVtable>>()).get_category_group_enabled)(
        object.raw(),
        (*category).deref().raw(),
    ))
}
