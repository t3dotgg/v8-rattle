// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/libplatform/tracing/trace-writer.cc, src/libplatform/tracing/trace-writer.h
// What libv8.so has in another form than src/libplatform/tracing/trace_writer.rs, or alone.

use super::*;
use crate::include::v8_platform::ConvertableToTraceFormatVtable;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSONTraceWriterVtable {
    pub destroy: unsafe extern "C" fn(*mut JSONTraceWriter),
    pub delete: unsafe extern "C" fn(*mut JSONTraceWriter),
    pub append_trace_event: unsafe extern "C" fn(*mut JSONTraceWriter, *mut TraceObject),
    pub flush: unsafe extern "C" fn(*mut JSONTraceWriter),
}

unsafe extern "C" fn json_trace_writer_vtable_destroy(p0: *mut JSONTraceWriter) { (*p0).destroy() }

unsafe extern "C" fn json_trace_writer_vtable_delete(p0: *mut JSONTraceWriter) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}

unsafe extern "C" fn json_trace_writer_vtable_append_trace_event(p0: *mut JSONTraceWriter, p1: *mut TraceObject) {
    (*p0).append_trace_event(Ptr::new(p1))
}

unsafe extern "C" fn json_trace_writer_vtable_flush(p0: *mut JSONTraceWriter) { (*p0).flush() }

pub static JSON_TRACE_WRITER_VTABLE: rt::Const<(rt::VTable<JSONTraceWriterVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: JSONTraceWriterVtable {
        destroy: json_trace_writer_vtable_destroy,
        delete: json_trace_writer_vtable_delete,
        append_trace_event: json_trace_writer_vtable_append_trace_event,
        flush: json_trace_writer_vtable_flush,
    },
},));

impl JSONTraceWriter {
    pub unsafe fn append_arg_value(&self, value: Ptr<ConvertableToTraceFormat>) {
        rt::scoped!(string, arg_stringified = string::new());
        ((*value.cast::<Ptr<ConvertableToTraceFormatVtable>>()).append_as_trace_format)(
            value.raw(),
            arg_stringified.p().raw(),
        );
        print_string(self.stream, arg_stringified.p());
    }
}

pub unsafe fn trace_writer_create_json_trace_writer_for_cxx(i0: usize) -> usize {
    let r = TraceWriter::create_json_trace_writer(Ptr::new(i0 as *mut ostream));
    r.raw() as usize
}

pub unsafe fn trace_writer_create_json_trace_writer_for_cxx_with_tag(i0: usize, i1: usize) -> usize {
    let r = TraceWriter::create_json_trace_writer_with_tag(Ptr::new(i0 as *mut ostream), Ptr::new(i1 as *mut string));
    r.raw() as usize
}
