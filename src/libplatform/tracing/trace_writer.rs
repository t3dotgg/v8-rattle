// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/libplatform/tracing/trace-writer.cc, src/libplatform/tracing/trace-writer.h

use std::ptr;
use crate::include::libplatform::v8_tracing::{ArgValue, TraceObject, TraceWriter, TracingController};
use crate::include::v8_platform::ConvertableToTraceFormat;
use crate::lib::ios::{dec_plain, hex_plain};
use crate::lib::math::{isfinite_f64, isnan_f64};
use crate::lib::memory::allocator;
use crate::lib::ostream::{ostream, print_i8, print_str, print_string};
use crate::lib::sstream::ostringstream;
use crate::lib::string::string;
use crate::src::base::logging::unreachable;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSONTraceWriter {
    pub base: TraceWriter,
    pub stream: Ptr<ostream>,
    pub append_comma: bool,
}

rt::derives!(JSONTraceWriter, base: TraceWriter);

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSONTraceWriterVtable {
    pub destroy: unsafe fn(*mut JSONTraceWriter),
    pub delete: unsafe fn(*mut JSONTraceWriter),
    pub append_trace_event: unsafe fn(*mut JSONTraceWriter, *mut TraceObject),
    pub flush: unsafe fn(*mut JSONTraceWriter),
}

#[cfg(not(feature = "libv8.so"))]
pub static JSON_TRACE_WRITER_VTABLE: rt::Const<(rt::VTable<JSONTraceWriterVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: JSONTraceWriterVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        append_trace_event: |p0, p1| unsafe { (*p0).append_trace_event(Ptr::new(p1)) },
        flush: |p0| unsafe { (*p0).flush() },
    },
},));

/// Writes the given string to a stream, taking care to escape characters
/// when necessary.
#[inline(always)]
pub unsafe fn write_json_string_to_stream(str_: Ptr<i8>, stream: Ptr<ostream>) {
    let len: usize = rt::strlen(str_);
    print_str(stream, c"\"".p());
    for i in 0..len {
        // All of the permitted escape sequences in JSON strings, as per
        // https://mathiasbynens.be/notes/javascript-escapes
        match *str_.add(i) as u8 {
            8 => {
                print_str(stream, c"\\b".p());
            }
            12 => {
                print_str(stream, c"\\f".p());
            }
            b'\n' => {
                print_str(stream, c"\\n".p());
            }
            b'\r' => {
                print_str(stream, c"\\r".p());
            }
            b'\t' => {
                print_str(stream, c"\\t".p());
            }
            b'"' => {
                print_str(stream, c"\\\"".p());
            }
            b'\\' => {
                print_str(stream, c"\\\\".p());
            }
            // Note that because we use double quotes for JSON strings,
            // we don't need to escape single quotes.
            _ => {
                print_i8(stream, *str_.add(i));
            }
        }
    }
    print_str(stream, c"\"".p());
}

impl JSONTraceWriter {
    pub unsafe fn append_arg_value_u8(&self, type_: u8, value: ArgValue) {
        match type_ {
            1 => {
                print_str(self.stream, if value.as_uint != 0 { c"true".p() } else { c"false".p() });
            }
            2 => {
                self.stream.shl_usize(value.as_uint);
            }
            3 => {
                self.stream.shl_isize(*value.as_int());
            }
            4 => {
                rt::scoped!(string, real = string::new());
                let val = *value.as_double();
                if isfinite_f64(val) {
                    rt::object!(convert_stream = ostringstream::construct());
                    convert_stream.cast::<ostream>().shl_f64(val);
                    {
                        rt::object!(string, t = convert_stream.str());
                        real.assign_move(t);
                    }
                    // Ensure that the number has a .0 if there's no decimal or 'e'.  This
                    // makes sure that when we read the JSON back, it's interpreted as a
                    // real rather than an int.
                    if real.find_2(b'.' as i8, 0) == usize::MAX
                        && real.find_2(b'e' as i8, 0) == usize::MAX
                        && real.find_2(b'E' as i8, 0) == usize::MAX
                    {
                        real.add_assign_2(c".0".p());
                    }
                } else if isnan_f64(val) {
                    // The JSON spec doesn't allow NaN and Infinity (since these are
                    // objects in ECMAScript).  Use strings instead.
                    real.assign_str_2(c"\"NaN\"".p());
                } else if val < 0.0 {
                    real.assign_str_2(c"\"-Infinity\"".p());
                } else {
                    real.assign_str_2(c"\"Infinity\"".p());
                }
                print_string(self.stream, real.p());
            }
            5 => {
                // JSON only supports double and int numbers.
                // So as not to lose bits from a 64-bit pointer, output as a hex string.
                print_str(print_str(self.stream, c"\"".p()).shl_void(*value.as_pointer()), c"\"".p());
            }
            6 | 7 => {
                if (*value.as_string()).is_null() {
                    print_str(self.stream, c"\"nullptr\"".p());
                } else {
                    write_json_string_to_stream(*value.as_string(), self.stream);
                }
            }
            _ => {
                unreachable!();
            }
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn append_arg_value(&self, value: Ptr<ConvertableToTraceFormat>) {
        rt::scoped!(string, arg_stringified = string::new());
        value.append_as_trace_format(arg_stringified.p());
        print_string(self.stream, arg_stringified.p());
    }

    pub unsafe fn construct(&self, stream: Ptr<ostream>) {
        self.construct_with_tag(
            stream,
            Ptr::to(&mut rt::scoped(string::with_value(c"traceEvents".p(), rt::zeroed!(allocator<i8>))).0),
        );
    }

    pub unsafe fn construct_with_tag(&self, stream: Ptr<ostream>, tag: Ptr<string>) {
        *self.p().cast::<TraceWriter>().m() = TraceWriter::new();
        self.m().vptr = Ptr::new(rt::table!(JSON_TRACE_WRITER_VTABLE));
        self.m().stream = stream;
        self.m().append_comma = false;
        print_str(print_string(print_str(self.stream, c"{\"".p()), tag), c"\":[".p());
    }

    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(JSON_TRACE_WRITER_VTABLE));
        print_str(self.stream, c"]}".p());
        TraceWriter::destroy(self);
    }

    pub unsafe fn append_trace_event(&self, trace_event: Ptr<TraceObject>) {
        if self.append_comma {
            print_str(self.stream, c",".p());
        }
        self.m().append_comma = true;
        print_str(
            print_str(
                print_str(
                    print_str(
                        print_str(
                            print_str(
                                print_i8(
                                    print_str(
                                        print_str(
                                            print_str(
                                                print_str(
                                                    print_str(self.stream, c"{\"pid\":".p()).shl_i32(trace_event.pid()),
                                                    c",\"tid\":".p(),
                                                )
                                                .shl_i32(trace_event.tid()),
                                                c",\"ts\":".p(),
                                            )
                                            .shl_isize(trace_event.ts()),
                                            c",\"tts\":".p(),
                                        )
                                        .shl_isize(trace_event.tts()),
                                        c",\"ph\":\"".p(),
                                    ),
                                    trace_event.phase(),
                                ),
                                c"\",\"cat\":\"".p(),
                            ),
                            TracingController::get_category_group_name(trace_event.category_enabled_flag()),
                        ),
                        c"\",\"name\":\"".p(),
                    ),
                    trace_event.name(),
                ),
                c"\",\"dur\":".p(),
            )
            .shl_usize(trace_event.duration()),
            c",\"tdur\":".p(),
        )
        .shl_usize(trace_event.cpu_duration());
        if (trace_event.flags() & ((1 << 7) | (1 << 8))) != 0 {
            print_str(
                print_str(self.stream, c",\"bind_id\":\"0x".p())
                    .shl_2(Some(hex_plain))
                    .shl_usize(trace_event.bind_id()),
                c"\"".p(),
            )
            .shl_2(Some(dec_plain));
            if (trace_event.flags() & (1 << 7)) != 0 {
                print_str(self.stream, c",\"flow_in\":true".p());
            }
            if (trace_event.flags() & (1 << 8)) != 0 {
                print_str(self.stream, c",\"flow_out\":true".p());
            }
        }
        if (trace_event.flags() & (1 << 1)) != 0 {
            if !trace_event.scope().is_null() {
                print_str(print_str(print_str(self.stream, c",\"scope\":\"".p()), trace_event.scope()), c"\"".p());
            }
            // So as not to lose bits from a 64-bit integer, output as a hex string.
            print_str(
                print_str(self.stream, c",\"id\":\"0x".p()).shl_2(Some(hex_plain)).shl_usize(trace_event.id()),
                c"\"".p(),
            )
            .shl_2(Some(dec_plain));
        }
        print_str(self.stream, c",\"args\":{".p());
        let arg_names = trace_event.arg_names();
        let arg_types = trace_event.arg_types();
        let arg_values = trace_event.arg_values();
        let arg_convertables = trace_event.arg_convertables();
        let mut i: i32 = 0;
        while i < trace_event.num_args() {
            if i > 0 {
                print_str(self.stream, c",".p());
            }
            print_str(print_str(print_str(self.stream, c"\"".p()), *arg_names.offset(i as isize)), c"\":".p());
            if *arg_types.offset(i as isize) == 8 {
                self.append_arg_value(arg_convertables.offset(i as isize).get());
            } else {
                self.append_arg_value_u8(*arg_types.offset(i as isize), *arg_values.offset(i as isize));
            }
            i += 1;
        }
        print_str(self.stream, c"}}".p());
        // TODO(fmeawad): Add support for Flow Events.
    }

    pub unsafe fn flush(&self) {}
}

impl TraceWriter {
    pub unsafe fn create_json_trace_writer(stream: Ptr<ostream>) -> Ptr<Self> {
        let p = rt::operator_new(size_of::<JSONTraceWriter>()).cast::<JSONTraceWriter>();
        p.construct(stream);
        p.cast()
    }

    pub unsafe fn create_json_trace_writer_with_tag(stream: Ptr<ostream>, tag: Ptr<string>) -> Ptr<Self> {
        let p = rt::operator_new(size_of::<JSONTraceWriter>()).cast::<JSONTraceWriter>();
        p.construct_with_tag(stream, tag);
        p.cast()
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/src/libplatform/tracing/trace_writer.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
