// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/tracing/traced-value.cc, src/tracing/traced-value.h

use crate::include::v8_platform::ConvertableToTraceFormat;
use crate::lib::array::array;
use crate::lib::memory::UniquePtrTracedValue;
use crate::lib::string::basic_string;
use crate::src::base::platform::platform::OS;
use crate::src::base::vector::Vector;
use crate::src::numbers::conversions::double_to_string_view;
use crate::third_party::libc__::src::src::string::{to_string, to_string_usize};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedValue {
    pub base: ConvertableToTraceFormat,
    pub data: basic_string<i8>,
    pub first_item: bool,
}

impl TracedValue {
    #[inline]
    pub unsafe fn set_string(this: *mut Self, name: *const i8, value: *const basic_string<i8>) {
        Self::set_string_str(this, name, <basic_string<i8>>::c_str(value));
    }

    #[inline]
    pub unsafe fn append_string(this: *mut Self, value: *const basic_string<i8>) {
        Self::append_string_str(this, <basic_string<i8>>::c_str(value));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedValueVtable {
    pub destroy: unsafe fn(*mut TracedValue),
    pub delete: unsafe fn(*mut TracedValue),
    pub append_as_trace_format: unsafe fn(*const TracedValue, *mut basic_string<i8>),
}

pub static TRACED_VALUE_VTABLE: rt::Const<(rt::VTable<TracedValueVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TracedValueVtable {
        destroy: TracedValue::destroy,
        delete: |p0| unsafe {
            TracedValue::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        append_as_trace_format: TracedValue::append_as_trace_format,
    },
},));

pub unsafe fn escape_and_append_string(mut value: *const i8, result: *mut basic_string<i8>) {
    <basic_string<i8>>::add_assign_i8(result, b'"' as i8);
    while *value != 0 {
        let c = *value as u8;
        value = value.add(1);
        match c {
            8 => {
                <basic_string<i8>>::add_assign_2(result, c"\\b".as_ptr());
            }
            12 => {
                <basic_string<i8>>::add_assign_2(result, c"\\f".as_ptr());
            }
            b'\n' => {
                <basic_string<i8>>::add_assign_2(result, c"\\n".as_ptr());
            }
            b'\r' => {
                <basic_string<i8>>::add_assign_2(result, c"\\r".as_ptr());
            }
            b'\t' => {
                <basic_string<i8>>::add_assign_2(result, c"\\t".as_ptr());
            }
            b'"' => {
                <basic_string<i8>>::add_assign_2(result, c"\\\"".as_ptr());
            }
            b'\\' => {
                <basic_string<i8>>::add_assign_2(result, c"\\\\".as_ptr());
            }
            _ => {
                if c < b' ' || c == 127 {
                    rt::local!(number_buffer, [i8; 8]);
                    OS::sn_print_f(
                        number_buffer as *mut i8,
                        rt::len(number_buffer),
                        c"\\u%04X".as_ptr(),
                        rt::va!(c as u32),
                    );
                    <basic_string<i8>>::add_assign_2(result, number_buffer as *const i8);
                } else {
                    <basic_string<i8>>::add_assign_i8(result, c as i8);
                }
            }
        }
    }
    <basic_string<i8>>::add_assign_i8(result, b'"' as i8);
}

impl TracedValue {
    pub unsafe fn create() -> UniquePtrTracedValue {
        let p = rt::operator_new(size_of::<Self>()) as *mut Self;
        Self::construct(p);
        UniquePtrTracedValue::with_p(p)
    }

    pub unsafe fn construct(this: *mut Self) {
        *(this as *mut ConvertableToTraceFormat) = ConvertableToTraceFormat::new();
        (*this).base.vptr = &raw const TRACED_VALUE_VTABLE.0.0.slots as *const rt::Table;
        <basic_string<i8>>::construct(&raw mut (*this).data);
        (*this).first_item = true;
    }

    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const TRACED_VALUE_VTABLE.0.0.slots as *const rt::Table;
        <basic_string<i8>>::destroy(&raw mut (*this).data);
        ConvertableToTraceFormat::destroy(this as *mut ConvertableToTraceFormat);
    }

    /// These methods assume that |name| is a long lived "quoted" string.
    pub unsafe fn set_integer(this: *mut Self, name: *const i8, value: i32) {
        Self::write_name(this, name);
        {
            rt::temp!(t, basic_string<i8>);
            to_string(t.p(), value);
            <basic_string<i8>>::add_assign(&raw mut (*this).data, t.live());
        }
    }

    pub unsafe fn set_unsigned_integer(this: *mut Self, name: *const i8, value: usize) {
        Self::write_name(this, name);
        {
            rt::temp!(t, basic_string<i8>);
            to_string_usize(t.p(), value);
            <basic_string<i8>>::add_assign(&raw mut (*this).data, t.live());
        }
    }

    pub unsafe fn set_double(this: *mut Self, name: *const i8, value: f64) {
        Self::write_name(this, name);
        rt::local!(buffer, array<i8, 100>);
        <basic_string<i8>>::add_assign_string_view(
            &raw mut (*this).data,
            double_to_string_view(value, Vector::<i8>::from_array::<100>(buffer)),
        );
    }

    pub unsafe fn set_boolean(this: *mut Self, name: *const i8, value: bool) {
        Self::write_name(this, name);
        <basic_string<i8>>::add_assign_2(
            &raw mut (*this).data,
            if value { c"true".as_ptr() } else { c"false".as_ptr() },
        );
    }

    pub unsafe fn set_string_str(this: *mut Self, name: *const i8, value: *const i8) {
        Self::write_name(this, name);
        escape_and_append_string(value, &raw mut (*this).data);
    }

    pub unsafe fn set_value(this: *mut Self, name: *const i8, value: *mut Self) {
        Self::write_name(this, name);
        rt::object!(basic_string<i8>, tmp = <basic_string<i8>>::construct());
        Self::append_as_trace_format(value, tmp);
        <basic_string<i8>>::add_assign(&raw mut (*this).data, tmp);
    }

    pub unsafe fn begin_dictionary_with_name(this: *mut Self, name: *const i8) {
        Self::write_name(this, name);
        <basic_string<i8>>::add_assign_i8(&raw mut (*this).data, b'{' as i8);
        (*this).first_item = true;
    }

    pub unsafe fn begin_array_with_name(this: *mut Self, name: *const i8) {
        Self::write_name(this, name);
        <basic_string<i8>>::add_assign_i8(&raw mut (*this).data, b'[' as i8);
        (*this).first_item = true;
    }

    pub unsafe fn append_integer(this: *mut Self, value: i32) {
        Self::write_comma(this);
        {
            rt::temp!(t, basic_string<i8>);
            to_string(t.p(), value);
            <basic_string<i8>>::add_assign(&raw mut (*this).data, t.live());
        }
    }

    pub unsafe fn append_double(this: *mut Self, value: f64) {
        Self::write_comma(this);
        rt::local!(buffer, array<i8, 100>);
        <basic_string<i8>>::add_assign_string_view(
            &raw mut (*this).data,
            double_to_string_view(value, Vector::<i8>::from_array::<100>(buffer)),
        );
    }

    pub unsafe fn append_boolean(this: *mut Self, value: bool) {
        Self::write_comma(this);
        <basic_string<i8>>::add_assign_2(
            &raw mut (*this).data,
            if value { c"true".as_ptr() } else { c"false".as_ptr() },
        );
    }

    pub unsafe fn append_string_str(this: *mut Self, value: *const i8) {
        Self::write_comma(this);
        escape_and_append_string(value, &raw mut (*this).data);
    }

    pub unsafe fn begin_dictionary(this: *mut Self) {
        Self::write_comma(this);
        <basic_string<i8>>::add_assign_i8(&raw mut (*this).data, b'{' as i8);
        (*this).first_item = true;
    }

    pub unsafe fn begin_array(this: *mut Self) {
        Self::write_comma(this);
        <basic_string<i8>>::add_assign_i8(&raw mut (*this).data, b'[' as i8);
        (*this).first_item = true;
    }

    pub unsafe fn end_dictionary(this: *mut Self) {
        <basic_string<i8>>::add_assign_i8(&raw mut (*this).data, b'}' as i8);
        (*this).first_item = false;
    }

    pub unsafe fn end_array(this: *mut Self) {
        <basic_string<i8>>::add_assign_i8(&raw mut (*this).data, b']' as i8);
        (*this).first_item = false;
    }

    pub unsafe fn write_comma(this: *mut Self) {
        if (*this).first_item {
            (*this).first_item = false;
        } else {
            <basic_string<i8>>::add_assign_i8(&raw mut (*this).data, b',' as i8);
        }
    }

    pub unsafe fn write_name(this: *mut Self, name: *const i8) {
        Self::write_comma(this);
        <basic_string<i8>>::add_assign_i8(&raw mut (*this).data, b'"' as i8);
        <basic_string<i8>>::add_assign_2(&raw mut (*this).data, name);
        <basic_string<i8>>::add_assign_2(&raw mut (*this).data, c"\":".as_ptr());
    }

    /// ConvertableToTraceFormat implementation.
    pub unsafe fn append_as_trace_format(this: *const Self, out: *mut basic_string<i8>) {
        <basic_string<i8>>::add_assign_i8(out, b'{' as i8);
        <basic_string<i8>>::add_assign(out, &raw const (*this).data);
        <basic_string<i8>>::add_assign_i8(out, b'}' as i8);
    }
}
