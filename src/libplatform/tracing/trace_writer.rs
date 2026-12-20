// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/libplatform/tracing/trace-writer.cc, src/libplatform/tracing/trace-writer.h

use crate::copies::lib::__ostream::basic_ostream::{
    op_shl_char_traits_i8, op_shl_char_traits_i8_i8_ptr, op_shl_i8_char_traits_i8_allocator_i8, ostream,
};
use crate::include::libplatform::v8_tracing::{TraceObject, TraceObject_ArgValue, TraceWriter, TracingController};
use crate::include::v8_platform::{ConvertableToTraceFormat, ConvertableToTraceFormat_vtable};
use crate::lib::__math::traits::{isfinite_f64, isnan_f64};
use crate::lib::__memory::allocator::allocator;
use crate::lib::ios::{dec, hex};
use crate::lib::sstream::ostringstream;
use crate::lib::string::basic_string;
use crate::src::base::logging::V8_Fatal;

/// Writes the given string to a stream, taking care to escape characters
/// when necessary.
#[inline(always)]
pub unsafe fn WriteJSONStringToStream(str_: *const i8, stream: *mut ostream) {
    let len: usize = rt::strlen(str_);
    op_shl_char_traits_i8_i8_ptr(stream, c"\"".as_ptr());
    for i in 0..len {
        // All of the permitted escape sequences in JSON strings, as per
        // https://mathiasbynens.be/notes/javascript-escapes
        match *str_.add(i) as u8 {
            8 => {
                op_shl_char_traits_i8_i8_ptr(stream, c"\\b".as_ptr());
            }
            12 => {
                op_shl_char_traits_i8_i8_ptr(stream, c"\\f".as_ptr());
            }
            b'\n' => {
                op_shl_char_traits_i8_i8_ptr(stream, c"\\n".as_ptr());
            }
            b'\r' => {
                op_shl_char_traits_i8_i8_ptr(stream, c"\\r".as_ptr());
            }
            b'\t' => {
                op_shl_char_traits_i8_i8_ptr(stream, c"\\t".as_ptr());
            }
            b'"' => {
                op_shl_char_traits_i8_i8_ptr(stream, c"\\\"".as_ptr());
            }
            b'\\' => {
                op_shl_char_traits_i8_i8_ptr(stream, c"\\\\".as_ptr());
            }
            // Note that because we use double quotes for JSON strings,
            // we don't need to escape single quotes.
            _ => {
                op_shl_char_traits_i8(stream, *str_.add(i));
            }
        }
    }
    op_shl_char_traits_i8_i8_ptr(stream, c"\"".as_ptr());
}

impl JSONTraceWriter {
    pub unsafe fn AppendArgValue_u8(this: *mut Self, type_: u8, mut value: TraceObject_ArgValue) {
        match type_ {
            1 => {
                op_shl_char_traits_i8_i8_ptr(
                    (*this).stream_,
                    if value.as_uint != 0 { c"true".as_ptr() } else { c"false".as_ptr() },
                );
            }
            2 => {
                ostream::op_shl_usize((*this).stream_, value.as_uint);
            }
            3 => {
                ostream::op_shl_isize((*this).stream_, *value.as_int());
            }
            4 => {
                rt::local!(real, basic_string<i8>);
                <basic_string<i8>>::ctor(real);
                let _real = rt::guard(real);
                let val = *value.as_double();
                if isfinite_f64(val) {
                    rt::local!(convert_stream, ostringstream);
                    ostringstream::ctor(convert_stream);
                    let _convert_stream = rt::guard(convert_stream);
                    ostream::op_shl_f64(convert_stream as *mut ostream, val);
                    {
                        rt::temp!(t_1, basic_string<i8>);
                        ostringstream::str__const(t_1.p(), convert_stream);
                        <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(real, t_1.live());
                    }
                    // Ensure that the number has a .0 if there's no decimal or 'e'.  This
                    // makes sure that when we read the JSON back, it's interpreted as a
                    // real rather than an int.
                    if <basic_string<i8>>::find(real, b'.' as i8, 0) == usize::MAX
                        && <basic_string<i8>>::find(real, b'e' as i8, 0) == usize::MAX
                        && <basic_string<i8>>::find(real, b'E' as i8, 0) == usize::MAX
                    {
                        <basic_string<i8>>::op_add_assign_i8_ptr(real, c".0".as_ptr());
                    }
                } else if isnan_f64(val) {
                    // The JSON spec doesn't allow NaN and Infinity (since these are
                    // objects in ECMAScript).  Use strings instead.
                    <basic_string<i8>>::op_assign_i8_ptr(real, c"\"NaN\"".as_ptr());
                } else if val < 0.0 {
                    <basic_string<i8>>::op_assign_i8_ptr(real, c"\"-Infinity\"".as_ptr());
                } else {
                    <basic_string<i8>>::op_assign_i8_ptr(real, c"\"Infinity\"".as_ptr());
                }
                op_shl_i8_char_traits_i8_allocator_i8((*this).stream_, real);
            }
            5 => {
                // JSON only supports double and int numbers.
                // So as not to lose bits from a 64-bit pointer, output as a hex string.
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_void_ptr(
                        op_shl_char_traits_i8_i8_ptr((*this).stream_, c"\"".as_ptr()),
                        *value.as_pointer(),
                    ),
                    c"\"".as_ptr(),
                );
            }
            6 | 7 => {
                if (*value.as_string()).is_null() {
                    op_shl_char_traits_i8_i8_ptr((*this).stream_, c"\"nullptr\"".as_ptr());
                } else {
                    WriteJSONStringToStream(*value.as_string(), (*this).stream_);
                }
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
    }

    pub unsafe fn AppendArgValue(this: *mut Self, value: *mut ConvertableToTraceFormat) {
        rt::local!(arg_stringified, basic_string<i8>);
        <basic_string<i8>>::ctor(arg_stringified);
        let _arg_stringified = rt::guard(arg_stringified);
        ((**(value as *const *const ConvertableToTraceFormat_vtable)).AppendAsTraceFormat)(value, arg_stringified);
        op_shl_i8_char_traits_i8_allocator_i8((*this).stream_, arg_stringified);
    }

    pub unsafe fn ctor(this: *mut Self, stream: *mut ostream) {
        {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), c"traceEvents".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::ctor_string_ref(this, stream, t_1.live());
        }
    }

    pub unsafe fn ctor_string_ref(this: *mut Self, stream: *mut ostream, tag: *const basic_string<i8>) {
        *(this as *mut TraceWriter) = TraceWriter::new();
        (*this).base.vptr = &raw const JSONTraceWriter_VTABLE.0.0.slots as *const rt::Table;
        (*this).stream_ = stream;
        (*this).append_comma_ = false;
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8_allocator_i8(op_shl_char_traits_i8_i8_ptr((*this).stream_, c"{\"".as_ptr()), tag),
            c"\":[".as_ptr(),
        );
    }

    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const JSONTraceWriter_VTABLE.0.0.slots as *const rt::Table;
        op_shl_char_traits_i8_i8_ptr((*this).stream_, c"]}".as_ptr());
        TraceWriter::dtor(this as *mut TraceWriter);
    }

    pub unsafe fn AppendTraceEvent(this: *mut Self, trace_event: *mut TraceObject) {
        if (*this).append_comma_ {
            op_shl_char_traits_i8_i8_ptr((*this).stream_, c",".as_ptr());
        }
        (*this).append_comma_ = true;
        ostream::op_shl_usize(
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_usize(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_char_traits_i8_i8_ptr(
                                op_shl_char_traits_i8_i8_ptr(
                                    op_shl_char_traits_i8_i8_ptr(
                                        op_shl_char_traits_i8(
                                            op_shl_char_traits_i8_i8_ptr(
                                                ostream::op_shl_isize(
                                                    op_shl_char_traits_i8_i8_ptr(
                                                        ostream::op_shl_isize(
                                                            op_shl_char_traits_i8_i8_ptr(
                                                                ostream::op_shl_i32(
                                                                    op_shl_char_traits_i8_i8_ptr(
                                                                        ostream::op_shl_i32(
                                                                            op_shl_char_traits_i8_i8_ptr(
                                                                                (*this).stream_,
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
                                    TracingController::GetCategoryGroupName(TraceObject::category_enabled_flag(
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
            ostream::__Cr_op_shl_fn_912af(
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_usize(
                        ostream::__Cr_op_shl_fn_912af(
                            op_shl_char_traits_i8_i8_ptr((*this).stream_, c",\"bind_id\":\"0x".as_ptr()),
                            Some(hex),
                        ),
                        TraceObject::bind_id(trace_event),
                    ),
                    c"\"".as_ptr(),
                ),
                Some(dec),
            );
            if (TraceObject::flags(trace_event) & (1 << 7)) != 0 {
                op_shl_char_traits_i8_i8_ptr((*this).stream_, c",\"flow_in\":true".as_ptr());
            }
            if (TraceObject::flags(trace_event) & (1 << 8)) != 0 {
                op_shl_char_traits_i8_i8_ptr((*this).stream_, c",\"flow_out\":true".as_ptr());
            }
        }
        if (TraceObject::flags(trace_event) & (1 << 1)) != 0 {
            if !TraceObject::scope(trace_event).is_null() {
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr((*this).stream_, c",\"scope\":\"".as_ptr()),
                        TraceObject::scope(trace_event),
                    ),
                    c"\"".as_ptr(),
                );
            }
            // So as not to lose bits from a 64-bit integer, output as a hex string.
            ostream::__Cr_op_shl_fn_912af(
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_usize(
                        ostream::__Cr_op_shl_fn_912af(
                            op_shl_char_traits_i8_i8_ptr((*this).stream_, c",\"id\":\"0x".as_ptr()),
                            Some(hex),
                        ),
                        TraceObject::id(trace_event),
                    ),
                    c"\"".as_ptr(),
                ),
                Some(dec),
            );
        }
        op_shl_char_traits_i8_i8_ptr((*this).stream_, c",\"args\":{".as_ptr());
        let arg_names = TraceObject::arg_names(trace_event);
        let arg_types = TraceObject::arg_types(trace_event) as *const u8;
        let arg_values = TraceObject::arg_values(trace_event);
        let arg_convertables = TraceObject::arg_convertables(trace_event);
        let mut i: i32 = 0;
        while i < TraceObject::num_args(trace_event) {
            if i > 0 {
                op_shl_char_traits_i8_i8_ptr((*this).stream_, c",".as_ptr());
            }
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr((*this).stream_, c"\"".as_ptr()),
                    *arg_names.offset(i as isize),
                ),
                c"\":".as_ptr(),
            );
            if *arg_types.offset(i as isize) == 8 {
                Self::AppendArgValue(this, (*arg_convertables.offset(i as isize)).get());
            } else {
                Self::AppendArgValue_u8(this, *arg_types.offset(i as isize), *arg_values.offset(i as isize));
            }
            i = i.wrapping_add(1);
        }
        op_shl_char_traits_i8_i8_ptr((*this).stream_, c"}}".as_ptr());
        // TODO(fmeawad): Add support for Flow Events.
    }

    pub unsafe fn Flush(this: *mut Self) {}
}

impl TraceWriter {
    pub unsafe fn CreateJSONTraceWriter(stream: *mut ostream) -> *mut Self {
        let p_1 = rt::operator_new(size_of::<JSONTraceWriter>()) as *mut JSONTraceWriter;
        JSONTraceWriter::ctor(p_1, stream);
        p_1 as *mut Self
    }

    pub unsafe fn CreateJSONTraceWriter_string_ref(stream: *mut ostream, tag: *const basic_string<i8>) -> *mut Self {
        let p_1 = rt::operator_new(size_of::<JSONTraceWriter>()) as *mut JSONTraceWriter;
        JSONTraceWriter::ctor_string_ref(p_1, stream, tag);
        p_1 as *mut Self
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSONTraceWriter {
    pub base: TraceWriter,
    pub stream_: *mut ostream,
    pub append_comma_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSONTraceWriter_vtable {
    pub destroy: unsafe fn(*mut JSONTraceWriter),
    pub delete: unsafe fn(*mut JSONTraceWriter),
    pub AppendTraceEvent: unsafe fn(*mut JSONTraceWriter, *mut TraceObject),
    pub Flush: unsafe fn(*mut JSONTraceWriter),
}

pub static JSONTraceWriter_VTABLE: rt::Const<(rt::VTable<JSONTraceWriter_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSONTraceWriter_vtable {
        destroy: JSONTraceWriter::dtor,
        delete: |p0| unsafe {
            JSONTraceWriter::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        AppendTraceEvent: JSONTraceWriter::AppendTraceEvent,
        Flush: JSONTraceWriter::Flush,
    },
},));
