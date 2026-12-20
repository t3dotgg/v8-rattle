// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/tracing/traced-value.cc, src/tracing/traced-value.h

use crate::include::v8_platform::ConvertableToTraceFormat;
use crate::lib::array::array;
use crate::lib::memory::{default_delete, unique_ptr};
use crate::lib::string::string;
use crate::src::base::platform::platform::OS;
use crate::src::base::vector::Vector;
use crate::src::numbers::conversions::double_to_string_view;
use crate::third_party::libc__::src::src::string::{to_string, to_string_usize};
use std::ptr;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::memory::Delete;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedValue {
    pub base: ConvertableToTraceFormat,
    pub data: string,
    pub first_item: bool,
}

impl TracedValue {
    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const TracedValueVtable)).delete)(this) }

    #[inline]
    pub unsafe fn set_string(this: *mut Self, name: *const i8, value: *const string) {
        Self::set_string_str(this, name, string::c_str_i8(value));
    }

    #[inline]
    pub unsafe fn append_string(this: *mut Self, value: *const string) {
        Self::append_string_str(this, string::c_str_i8(value));
    }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedValueVtable {
    pub destroy: unsafe fn(*mut TracedValue),
    pub delete: unsafe fn(*mut TracedValue),
    pub append_as_trace_format: unsafe fn(*const TracedValue, *mut string),
}

#[cfg(not(feature = "libv8.so"))]
pub static TRACED_VALUE_VTABLE: rt::Const<(rt::VTable<TracedValueVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TracedValueVtable {
        destroy: TracedValue::destroy,
        delete: |p0| unsafe {
            TracedValue::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        append_as_trace_format: TracedValue::append_as_trace_format,
    },
},));

#[cfg(not(feature = "libv8.so"))]
rt::forward!(TracedValue as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

pub unsafe fn escape_and_append_string(mut value: *const i8, result: *mut string) {
    string::add_assign_i8(result, b'"' as i8);
    while *value != 0 {
        let c = *value as u8;
        value = value.add(1);
        match c {
            8 => {
                string::add_assign_2(result, c"\\b".as_ptr());
            }
            12 => {
                string::add_assign_2(result, c"\\f".as_ptr());
            }
            b'\n' => {
                string::add_assign_2(result, c"\\n".as_ptr());
            }
            b'\r' => {
                string::add_assign_2(result, c"\\r".as_ptr());
            }
            b'\t' => {
                string::add_assign_2(result, c"\\t".as_ptr());
            }
            b'"' => {
                string::add_assign_2(result, c"\\\"".as_ptr());
            }
            b'\\' => {
                string::add_assign_2(result, c"\\\\".as_ptr());
            }
            _ => {
                if c < b' ' || c == 127 {
                    rt::local!(number_buffer, [i8; 8]);
                    OS::snprintf(
                        number_buffer as *mut i8,
                        rt::len(number_buffer),
                        c"\\u%04X".as_ptr(),
                        rt::va!(c as u32),
                    );
                    string::add_assign_2(result, number_buffer as *const i8);
                } else {
                    string::add_assign_i8(result, c as i8);
                }
            }
        }
    }
    string::add_assign_i8(result, b'"' as i8);
}

impl TracedValue {
    pub unsafe fn create() -> unique_ptr<Self, default_delete<Self>> {
        let p = rt::operator_new(size_of::<Self>()) as *mut Self;
        Self::construct(p);
        unique_ptr::with_ptr(p)
    }

    pub unsafe fn construct(this: *mut Self) {
        *(this as *mut ConvertableToTraceFormat) = ConvertableToTraceFormat::new();
        (*this).base.vptr = rt::table!(TRACED_VALUE_VTABLE);
        (*this).data = string::new();
        (*this).first_item = true;
    }

    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(TRACED_VALUE_VTABLE);
        // DCHECK_CURRENT_CONTAINER_IS(kStackTypeDict);
        // DCHECK_CONTAINER_STACK_DEPTH_EQ(0u);
        string::destroy(&raw mut (*this).data);
        ConvertableToTraceFormat::destroy(this as *mut ConvertableToTraceFormat);
    }

    /// These methods assume that |name| is a long lived "quoted" string.
    pub unsafe fn set_integer(this: *mut Self, name: *const i8, value: i32) {
        // DCHECK_CURRENT_CONTAINER_IS(kStackTypeDict);
        Self::write_name(this, name);
        {
            rt::temp!(t, string);
            to_string(t.p(), value);
            string::add_assign(&raw mut (*this).data, t.live());
        }
    }

    pub unsafe fn set_unsigned_integer(this: *mut Self, name: *const i8, value: usize) {
        // DCHECK_CURRENT_CONTAINER_IS(kStackTypeDict);
        Self::write_name(this, name);
        {
            rt::temp!(t, string);
            to_string_usize(t.p(), value);
            string::add_assign(&raw mut (*this).data, t.live());
        }
    }

    pub unsafe fn set_double(this: *mut Self, name: *const i8, value: f64) {
        // DCHECK_CURRENT_CONTAINER_IS(kStackTypeDict);
        Self::write_name(this, name);
        rt::local!(buffer, array<i8, 100>);
        string::add_assign_string_view(&raw mut (*this).data, double_to_string_view(value, Vector::from_array(buffer)));
    }

    pub unsafe fn set_boolean(this: *mut Self, name: *const i8, value: bool) {
        // DCHECK_CURRENT_CONTAINER_IS(kStackTypeDict);
        Self::write_name(this, name);
        string::add_assign_2(&raw mut (*this).data, if value { c"true".as_ptr() } else { c"false".as_ptr() });
    }

    pub unsafe fn set_string_str(this: *mut Self, name: *const i8, value: *const i8) {
        // DCHECK_CURRENT_CONTAINER_IS(kStackTypeDict);
        Self::write_name(this, name);
        escape_and_append_string(value, &raw mut (*this).data);
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn set_value(this: *mut Self, name: *const i8, value: *mut Self) {
        // DCHECK_CURRENT_CONTAINER_IS(kStackTypeDict);
        Self::write_name(this, name);
        rt::scoped!(string, tmp = string::new());
        Self::append_as_trace_format(value, &raw mut tmp);
        string::add_assign(&raw mut (*this).data, &raw const tmp);
    }

    pub unsafe fn begin_dictionary_with_name(this: *mut Self, name: *const i8) {
        // DCHECK_CURRENT_CONTAINER_IS(kStackTypeDict);
        Self::write_name(this, name);
        string::add_assign_i8(&raw mut (*this).data, b'{' as i8);
        (*this).first_item = true;
    }

    pub unsafe fn begin_array_with_name(this: *mut Self, name: *const i8) {
        // DCHECK_CURRENT_CONTAINER_IS(kStackTypeDict);
        Self::write_name(this, name);
        string::add_assign_i8(&raw mut (*this).data, b'[' as i8);
        (*this).first_item = true;
    }

    pub unsafe fn append_integer(this: *mut Self, value: i32) {
        // DCHECK_CURRENT_CONTAINER_IS(kStackTypeArray);
        Self::write_comma(this);
        {
            rt::temp!(t, string);
            to_string(t.p(), value);
            string::add_assign(&raw mut (*this).data, t.live());
        }
    }

    pub unsafe fn append_double(this: *mut Self, value: f64) {
        // DCHECK_CURRENT_CONTAINER_IS(kStackTypeArray);
        Self::write_comma(this);
        rt::local!(buffer, array<i8, 100>);
        string::add_assign_string_view(&raw mut (*this).data, double_to_string_view(value, Vector::from_array(buffer)));
    }

    pub unsafe fn append_boolean(this: *mut Self, value: bool) {
        // DCHECK_CURRENT_CONTAINER_IS(kStackTypeArray);
        Self::write_comma(this);
        string::add_assign_2(&raw mut (*this).data, if value { c"true".as_ptr() } else { c"false".as_ptr() });
    }

    pub unsafe fn append_string_str(this: *mut Self, value: *const i8) {
        // DCHECK_CURRENT_CONTAINER_IS(kStackTypeArray);
        Self::write_comma(this);
        escape_and_append_string(value, &raw mut (*this).data);
    }

    pub unsafe fn begin_dictionary(this: *mut Self) {
        // DCHECK_CURRENT_CONTAINER_IS(kStackTypeArray);
        Self::write_comma(this);
        string::add_assign_i8(&raw mut (*this).data, b'{' as i8);
        (*this).first_item = true;
    }

    pub unsafe fn begin_array(this: *mut Self) {
        // DCHECK_CURRENT_CONTAINER_IS(kStackTypeArray);
        Self::write_comma(this);
        string::add_assign_i8(&raw mut (*this).data, b'[' as i8);
        (*this).first_item = true;
    }

    pub unsafe fn end_dictionary(this: *mut Self) {
        // DCHECK_CURRENT_CONTAINER_IS(kStackTypeDict);
        string::add_assign_i8(&raw mut (*this).data, b'}' as i8);
        (*this).first_item = false;
    }

    pub unsafe fn end_array(this: *mut Self) {
        // DCHECK_CURRENT_CONTAINER_IS(kStackTypeArray);
        string::add_assign_i8(&raw mut (*this).data, b']' as i8);
        (*this).first_item = false;
    }

    pub unsafe fn write_comma(this: *mut Self) {
        if (*this).first_item {
            (*this).first_item = false;
        } else {
            string::add_assign_i8(&raw mut (*this).data, b',' as i8);
        }
    }

    pub unsafe fn write_name(this: *mut Self, name: *const i8) {
        Self::write_comma(this);
        string::add_assign_i8(&raw mut (*this).data, b'"' as i8);
        string::add_assign_2(&raw mut (*this).data, name);
        string::add_assign_2(&raw mut (*this).data, c"\":".as_ptr());
    }

    /// ConvertableToTraceFormat implementation.
    pub unsafe fn append_as_trace_format(this: *const Self, out: *mut string) {
        string::add_assign_i8(out, b'{' as i8);
        string::add_assign(out, &raw const (*this).data);
        string::add_assign_i8(out, b'}' as i8);
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/tracing/traced_value.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
