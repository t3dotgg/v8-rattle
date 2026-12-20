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

unsafe extern "C" fn json_trace_writer_vtable_destroy(p0: *mut JSONTraceWriter) { JSONTraceWriter::destroy(p0) }

unsafe extern "C" fn json_trace_writer_vtable_delete(p0: *mut JSONTraceWriter) {
    JSONTraceWriter::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn json_trace_writer_vtable_append_trace_event(p0: *mut JSONTraceWriter, p1: *mut TraceObject) {
    JSONTraceWriter::append_trace_event(p0, p1)
}

unsafe extern "C" fn json_trace_writer_vtable_flush(p0: *mut JSONTraceWriter) { JSONTraceWriter::flush(p0) }

pub static JSON_TRACE_WRITER_VTABLE: rt::Const<(rt::VTable<JSONTraceWriterVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSONTraceWriterVtable {
        destroy: json_trace_writer_vtable_destroy,
        delete: json_trace_writer_vtable_delete,
        append_trace_event: json_trace_writer_vtable_append_trace_event,
        flush: json_trace_writer_vtable_flush,
    },
},));

impl JSONTraceWriter {
    pub unsafe fn append_arg_value(this: *mut Self, value: *mut ConvertableToTraceFormat) {
        rt::scoped!(string, arg_stringified = string::new());
        ((**(value as *const *const ConvertableToTraceFormatVtable)).append_as_trace_format)(
            value,
            &raw mut arg_stringified,
        );
        print_string((*this).stream, &raw const arg_stringified);
    }
}

pub unsafe fn trace_writer_create_json_trace_writer_for_cxx(i0: usize) -> usize {
    let r = TraceWriter::create_json_trace_writer(i0 as *mut ostream);
    r as usize
}

pub unsafe fn trace_writer_create_json_trace_writer_for_cxx_with_tag(i0: usize, i1: usize) -> usize {
    let r = TraceWriter::create_json_trace_writer_with_tag(i0 as *mut ostream, i1 as *const string);
    r as usize
}
