// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/libplatform/tracing/trace-writer.cc, src/libplatform/tracing/trace-writer.h

use crate::include::libplatform::v8_tracing::{ArgValue, TraceObject, TraceWriter, TracingController};
use crate::include::v8_platform::{ConvertableToTraceFormat, ConvertableToTraceFormatVtable};
use crate::lib::ios::{dec, hex};
use crate::lib::math::{isfinite_f64, isnan_f64};
use crate::lib::memory::allocator;
use crate::lib::ostream::{basic_ostream, print_i8, print_str, print_string};
use crate::lib::sstream::basic_ostringstream;
use crate::lib::string::basic_string;
use crate::src::base::logging::unreachable;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSONTraceWriter {
    pub base: TraceWriter,
    pub stream: *mut basic_ostream,
    pub append_comma: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSONTraceWriterVtable {
    pub destroy: unsafe fn(*mut JSONTraceWriter),
    pub delete: unsafe fn(*mut JSONTraceWriter),
    pub append_trace_event: unsafe fn(*mut JSONTraceWriter, *mut TraceObject),
    pub flush: unsafe fn(*mut JSONTraceWriter),
}

pub static JSON_TRACE_WRITER_VTABLE: rt::Const<(rt::VTable<JSONTraceWriterVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSONTraceWriterVtable {
        destroy: JSONTraceWriter::destroy,
        delete: |p0| unsafe {
            JSONTraceWriter::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        append_trace_event: JSONTraceWriter::append_trace_event,
        flush: JSONTraceWriter::flush,
    },
},));

/// Writes the given string to a stream, taking care to escape characters
/// when necessary.
#[inline(always)]
pub unsafe fn write_json_string_to_stream(str_: *const i8, stream: *mut basic_ostream) {
    let len: usize = rt::strlen(str_);
    print_str(stream, c"\"".as_ptr());
    for i in 0..len {
        // All of the permitted escape sequences in JSON strings, as per
        // https://mathiasbynens.be/notes/javascript-escapes
        match *str_.add(i) as u8 {
            8 => {
                print_str(stream, c"\\b".as_ptr());
            }
            12 => {
                print_str(stream, c"\\f".as_ptr());
            }
            b'\n' => {
                print_str(stream, c"\\n".as_ptr());
            }
            b'\r' => {
                print_str(stream, c"\\r".as_ptr());
            }
            b'\t' => {
                print_str(stream, c"\\t".as_ptr());
            }
            b'"' => {
                print_str(stream, c"\\\"".as_ptr());
            }
            b'\\' => {
                print_str(stream, c"\\\\".as_ptr());
            }
            // Note that because we use double quotes for JSON strings,
            // we don't need to escape single quotes.
            _ => {
                print_i8(stream, *str_.add(i));
            }
        }
    }
    print_str(stream, c"\"".as_ptr());
}

impl JSONTraceWriter {
    pub unsafe fn append_arg_value_u8(this: *mut Self, type_: u8, mut value: ArgValue) {
        match type_ {
            1 => {
                print_str((*this).stream, if value.as_uint != 0 { c"true".as_ptr() } else { c"false".as_ptr() });
            }
            2 => {
                basic_ostream::shl_usize((*this).stream, value.as_uint);
            }
            3 => {
                basic_ostream::shl_isize((*this).stream, *value.as_int());
            }
            4 => {
                rt::object!(basic_string<i8>, real = <basic_string<i8>>::construct());
                let val = *value.as_double();
                if isfinite_f64(val) {
                    rt::object!(convert_stream = basic_ostringstream::construct());
                    basic_ostream::shl_f64(convert_stream as *mut basic_ostream, val);
                    {
                        rt::temp!(t, basic_string<i8>);
                        basic_ostringstream::str(t.p(), convert_stream);
                        <basic_string<i8>>::assign_move(real, t.live());
                    }
                    // Ensure that the number has a .0 if there's no decimal or 'e'.  This
                    // makes sure that when we read the JSON back, it's interpreted as a
                    // real rather than an int.
                    if <basic_string<i8>>::find_2(real, b'.' as i8, 0) == usize::MAX
                        && <basic_string<i8>>::find_2(real, b'e' as i8, 0) == usize::MAX
                        && <basic_string<i8>>::find_2(real, b'E' as i8, 0) == usize::MAX
                    {
                        <basic_string<i8>>::add_assign_2(real, c".0".as_ptr());
                    }
                } else if isnan_f64(val) {
                    // The JSON spec doesn't allow NaN and Infinity (since these are
                    // objects in ECMA_SCRIPT).  Use strings instead.
                    <basic_string<i8>>::assign_str_2(real, c"\"NaN\"".as_ptr());
                } else if val < 0.0 {
                    <basic_string<i8>>::assign_str_2(real, c"\"-Infinity\"".as_ptr());
                } else {
                    <basic_string<i8>>::assign_str_2(real, c"\"Infinity\"".as_ptr());
                }
                print_string((*this).stream, real);
            }
            5 => {
                // JSON only supports double and int numbers.
                // So as not to lose bits from a 64-bit pointer, output as a hex string.
                print_str(
                    basic_ostream::shl_void(print_str((*this).stream, c"\"".as_ptr()), *value.as_pointer()),
                    c"\"".as_ptr(),
                );
            }
            6 | 7 => {
                if (*value.as_string()).is_null() {
                    print_str((*this).stream, c"\"nullptr\"".as_ptr());
                } else {
                    write_json_string_to_stream(*value.as_string(), (*this).stream);
                }
            }
            _ => {
                unreachable!();
            }
        }
    }

    pub unsafe fn append_arg_value(this: *mut Self, value: *mut ConvertableToTraceFormat) {
        rt::object!(basic_string<i8>, arg_stringified = <basic_string<i8>>::construct());
        ((**(value as *const *const ConvertableToTraceFormatVtable)).append_as_trace_format)(value, arg_stringified);
        print_string((*this).stream, arg_stringified);
    }

    pub unsafe fn construct(this: *mut Self, stream: *mut basic_ostream) {
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"traceEvents".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::construct_with_tag(this, stream, t.live());
        }
    }

    pub unsafe fn construct_with_tag(this: *mut Self, stream: *mut basic_ostream, tag: *const basic_string<i8>) {
        *(this as *mut TraceWriter) = TraceWriter::new();
        (*this).base.vptr = &raw const JSON_TRACE_WRITER_VTABLE.0.0.slots as *const rt::Table;
        (*this).stream = stream;
        (*this).append_comma = false;
        print_str(print_string(print_str((*this).stream, c"{\"".as_ptr()), tag), c"\":[".as_ptr());
    }

    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const JSON_TRACE_WRITER_VTABLE.0.0.slots as *const rt::Table;
        print_str((*this).stream, c"]}".as_ptr());
        TraceWriter::destroy(this as *mut TraceWriter);
    }

    pub unsafe fn append_trace_event(this: *mut Self, trace_event: *mut TraceObject) {
        if (*this).append_comma {
            print_str((*this).stream, c",".as_ptr());
        }
        (*this).append_comma = true;
        basic_ostream::shl_usize(
            print_str(
                basic_ostream::shl_usize(
                    print_str(
                        print_str(
                            print_str(
                                print_str(
                                    print_str(
                                        print_i8(
                                            print_str(
                                                basic_ostream::shl_isize(
                                                    print_str(
                                                        basic_ostream::shl_isize(
                                                            print_str(
                                                                basic_ostream::shl_i32(
                                                                    print_str(
                                                                        basic_ostream::shl_i32(
                                                                            print_str(
                                                                                (*this).stream,
                                                                                c"{\"pid\":".as_ptr(),
                                                                            ),
                                                                            TraceObject::pid(trace_event),
                                                                        ),
                                                                        c",\"tid\":".as_ptr(),
                                                                    ),
                                                                    TraceObject::tid(trace_event),
                                                                ),
                                                                c",\"ts\":".as_ptr(),
                                                            ),
                                                            TraceObject::ts(trace_event),
                                                        ),
                                                        c",\"tts\":".as_ptr(),
                                                    ),
                                                    TraceObject::tts(trace_event),
                                                ),
                                                c",\"ph\":\"".as_ptr(),
                                            ),
                                            TraceObject::phase(trace_event),
                                        ),
                                        c"\",\"cat\":\"".as_ptr(),
                                    ),
                                    TracingController::get_category_group_name(TraceObject::category_enabled_flag(
                                        trace_event,
                                    )),
                                ),
                                c"\",\"name\":\"".as_ptr(),
                            ),
                            TraceObject::name(trace_event),
                        ),
                        c"\",\"dur\":".as_ptr(),
                    ),
                    TraceObject::duration(trace_event),
                ),
                c",\"tdur\":".as_ptr(),
            ),
            TraceObject::cpu_duration(trace_event),
        );
        if (TraceObject::flags(trace_event) & ((1 << 7) | (1 << 8))) != 0 {
            basic_ostream::shl_2(
                print_str(
                    basic_ostream::shl_usize(
                        basic_ostream::shl_2(print_str((*this).stream, c",\"bind_id\":\"0x".as_ptr()), Some(hex)),
                        TraceObject::bind_id(trace_event),
                    ),
                    c"\"".as_ptr(),
                ),
                Some(dec),
            );
            if (TraceObject::flags(trace_event) & (1 << 7)) != 0 {
                print_str((*this).stream, c",\"flow_in\":true".as_ptr());
            }
            if (TraceObject::flags(trace_event) & (1 << 8)) != 0 {
                print_str((*this).stream, c",\"flow_out\":true".as_ptr());
            }
        }
        if (TraceObject::flags(trace_event) & (1 << 1)) != 0 {
            if !TraceObject::scope(trace_event).is_null() {
                print_str(
                    print_str(print_str((*this).stream, c",\"scope\":\"".as_ptr()), TraceObject::scope(trace_event)),
                    c"\"".as_ptr(),
                );
            }
            // So as not to lose bits from a 64-bit integer, output as a hex string.
            basic_ostream::shl_2(
                print_str(
                    basic_ostream::shl_usize(
                        basic_ostream::shl_2(print_str((*this).stream, c",\"id\":\"0x".as_ptr()), Some(hex)),
                        TraceObject::id(trace_event),
                    ),
                    c"\"".as_ptr(),
                ),
                Some(dec),
            );
        }
        print_str((*this).stream, c",\"args\":{".as_ptr());
        let arg_names = TraceObject::arg_names(trace_event);
        let arg_types = TraceObject::arg_types(trace_event) as *const u8;
        let arg_values = TraceObject::arg_values(trace_event);
        let arg_convertables = TraceObject::arg_convertables(trace_event);
        let mut i: i32 = 0;
        while i < TraceObject::num_args(trace_event) {
            if i > 0 {
                print_str((*this).stream, c",".as_ptr());
            }
            print_str(
                print_str(print_str((*this).stream, c"\"".as_ptr()), *arg_names.offset(i as isize)),
                c"\":".as_ptr(),
            );
            if *arg_types.offset(i as isize) == 8 {
                Self::append_arg_value(this, (*arg_convertables.offset(i as isize)).get());
            } else {
                Self::append_arg_value_u8(this, *arg_types.offset(i as isize), *arg_values.offset(i as isize));
            }
            i += 1;
        }
        print_str((*this).stream, c"}}".as_ptr());
        // TODO(fmeawad): Add support for Flow Events.
    }

    pub unsafe fn flush(this: *mut Self) {}
}

impl TraceWriter {
    pub unsafe fn create_json_trace_writer(stream: *mut basic_ostream) -> *mut Self {
        let p = rt::operator_new(size_of::<JSONTraceWriter>()) as *mut JSONTraceWriter;
        JSONTraceWriter::construct(p, stream);
        p as *mut Self
    }

    pub unsafe fn create_json_trace_writer_with_tag(
        stream: *mut basic_ostream,
        tag: *const basic_string<i8>,
    ) -> *mut Self {
        let p = rt::operator_new(size_of::<JSONTraceWriter>()) as *mut JSONTraceWriter;
        JSONTraceWriter::construct_with_tag(p, stream, tag);
        p as *mut Self
    }
}
