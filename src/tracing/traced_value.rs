// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/tracing/traced-value.cc, src/tracing/traced-value.h

use std::ptr;
use crate::include::v8_platform::ConvertableToTraceFormat;
use crate::lib::array::array;
use crate::lib::memory::{default_delete, unique_ptr};
use crate::lib::string::string;
use crate::src::base::platform::platform::OS;
use crate::src::base::vector::Vector;
use crate::src::numbers::conversions::double_to_string_view;
use crate::third_party::libc__::src::src::string::{to_string, to_string_usize};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedValue {
    pub base: ConvertableToTraceFormat,
    pub data: string,
    pub first_item: bool,
}

rt::derives!(TracedValue, base: ConvertableToTraceFormat);

impl TracedValue {
    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<TracedValueVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn set_string(&self, name: Ptr<i8>, value: Ptr<string>) { self.set_string_str(name, value.c_str()); }

    #[inline]
    pub unsafe fn append_string(&self, value: Ptr<string>) { self.append_string_str(value.c_str()); }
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
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        append_as_trace_format: |p0, p1| unsafe { (*p0).append_as_trace_format(Ptr::new(p1)) },
    },
},));

pub unsafe fn escape_and_append_string(mut value: Ptr<i8>, result: Ptr<string>) {
    result.add_assign_i8(b'"' as i8);
    while *value != 0 {
        let c = *value as u8;
        value = value.add(1);
        match c {
            8 => {
                result.add_assign_2(c"\\b".p());
            }
            12 => {
                result.add_assign_2(c"\\f".p());
            }
            b'\n' => {
                result.add_assign_2(c"\\n".p());
            }
            b'\r' => {
                result.add_assign_2(c"\\r".p());
            }
            b'\t' => {
                result.add_assign_2(c"\\t".p());
            }
            b'"' => {
                result.add_assign_2(c"\\\"".p());
            }
            b'\\' => {
                result.add_assign_2(c"\\\\".p());
            }
            _ => {
                if c < b' ' || c == 127 {
                    rt::local!(number_buffer, [i8; 8]);
                    OS::snprintf(number_buffer.cast(), rt::len(number_buffer), c"\\u%04X".p(), rt::va!(c as u32));
                    result.add_assign_2(number_buffer.cast());
                } else {
                    result.add_assign_i8(c as i8);
                }
            }
        }
    }
    result.add_assign_i8(b'"' as i8);
}

impl TracedValue {
    pub unsafe fn create() -> unique_ptr<Self, default_delete<Self>> {
        let p = rt::operator_new(size_of::<Self>()).cast::<Self>();
        p.construct();
        unique_ptr::with_ptr(p)
    }

    pub unsafe fn construct(&self) {
        *self.p().cast::<ConvertableToTraceFormat>().m() = ConvertableToTraceFormat::new();
        self.m().vptr = Ptr::new(rt::table!(TRACED_VALUE_VTABLE));
        self.m().data = string::new();
        self.m().first_item = true;
    }

    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(TRACED_VALUE_VTABLE));
        // DCHECK_CURRENT_CONTAINER_IS(kStackTypeDict);
        // DCHECK_CONTAINER_STACK_DEPTH_EQ(0u);
        self.data.destroy();
        ConvertableToTraceFormat::destroy(self);
    }

    /// These methods assume that |name| is a long lived "quoted" string.
    pub unsafe fn set_integer(&self, name: Ptr<i8>, value: i32) {
        // DCHECK_CURRENT_CONTAINER_IS(kStackTypeDict);
        self.write_name(name);
        rt::temp!(t, string);
        self.data.add_assign({
            to_string(t.p().raw(), value);
            t.live()
        });
    }

    pub unsafe fn set_unsigned_integer(&self, name: Ptr<i8>, value: usize) {
        // DCHECK_CURRENT_CONTAINER_IS(kStackTypeDict);
        self.write_name(name);
        rt::temp!(t, string);
        self.data.add_assign({
            to_string_usize(t.p().raw(), value);
            t.live()
        });
    }

    pub unsafe fn set_double(&self, name: Ptr<i8>, value: f64) {
        // DCHECK_CURRENT_CONTAINER_IS(kStackTypeDict);
        self.write_name(name);
        rt::local!(buffer, array<i8, 100>);
        self.data.add_assign_string_view(double_to_string_view(value, Vector::from_array(buffer)));
    }

    pub unsafe fn set_boolean(&self, name: Ptr<i8>, value: bool) {
        // DCHECK_CURRENT_CONTAINER_IS(kStackTypeDict);
        self.write_name(name);
        self.data.add_assign_2(if value { c"true".p() } else { c"false".p() });
    }

    pub unsafe fn set_string_str(&self, name: Ptr<i8>, value: Ptr<i8>) {
        // DCHECK_CURRENT_CONTAINER_IS(kStackTypeDict);
        self.write_name(name);
        escape_and_append_string(value, self.data.p());
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn set_value(&self, name: Ptr<i8>, value: Ptr<Self>) {
        // DCHECK_CURRENT_CONTAINER_IS(kStackTypeDict);
        self.write_name(name);
        rt::scoped!(string, tmp = string::new());
        value.append_as_trace_format(tmp.p());
        self.data.add_assign(tmp.p());
    }

    pub unsafe fn begin_dictionary_with_name(&self, name: Ptr<i8>) {
        // DCHECK_CURRENT_CONTAINER_IS(kStackTypeDict);
        self.write_name(name);
        self.data.add_assign_i8(b'{' as i8);
        self.m().first_item = true;
    }

    pub unsafe fn begin_array_with_name(&self, name: Ptr<i8>) {
        // DCHECK_CURRENT_CONTAINER_IS(kStackTypeDict);
        self.write_name(name);
        self.data.add_assign_i8(b'[' as i8);
        self.m().first_item = true;
    }

    pub unsafe fn append_integer(&self, value: i32) {
        // DCHECK_CURRENT_CONTAINER_IS(kStackTypeArray);
        self.write_comma();
        rt::temp!(t, string);
        self.data.add_assign({
            to_string(t.p().raw(), value);
            t.live()
        });
    }

    pub unsafe fn append_double(&self, value: f64) {
        // DCHECK_CURRENT_CONTAINER_IS(kStackTypeArray);
        self.write_comma();
        rt::local!(buffer, array<i8, 100>);
        self.data.add_assign_string_view(double_to_string_view(value, Vector::from_array(buffer)));
    }

    pub unsafe fn append_boolean(&self, value: bool) {
        // DCHECK_CURRENT_CONTAINER_IS(kStackTypeArray);
        self.write_comma();
        self.data.add_assign_2(if value { c"true".p() } else { c"false".p() });
    }

    pub unsafe fn append_string_str(&self, value: Ptr<i8>) {
        // DCHECK_CURRENT_CONTAINER_IS(kStackTypeArray);
        self.write_comma();
        escape_and_append_string(value, self.data.p());
    }

    pub unsafe fn begin_dictionary(&self) {
        // DCHECK_CURRENT_CONTAINER_IS(kStackTypeArray);
        self.write_comma();
        self.data.add_assign_i8(b'{' as i8);
        self.m().first_item = true;
    }

    pub unsafe fn begin_array(&self) {
        // DCHECK_CURRENT_CONTAINER_IS(kStackTypeArray);
        self.write_comma();
        self.data.add_assign_i8(b'[' as i8);
        self.m().first_item = true;
    }

    pub unsafe fn end_dictionary(&self) {
        // DCHECK_CURRENT_CONTAINER_IS(kStackTypeDict);
        self.data.add_assign_i8(b'}' as i8);
        self.m().first_item = false;
    }

    pub unsafe fn end_array(&self) {
        // DCHECK_CURRENT_CONTAINER_IS(kStackTypeArray);
        self.data.add_assign_i8(b']' as i8);
        self.m().first_item = false;
    }

    pub unsafe fn write_comma(&self) {
        if self.first_item {
            self.m().first_item = false;
        } else {
            self.data.add_assign_i8(b',' as i8);
        }
    }

    pub unsafe fn write_name(&self, name: Ptr<i8>) {
        self.write_comma();
        self.data.add_assign_i8(b'"' as i8);
        self.data.add_assign_2(name);
        self.data.add_assign_2(c"\":".p());
    }

    /// ConvertableToTraceFormat implementation.
    pub unsafe fn append_as_trace_format(&self, out: Ptr<string>) {
        out.add_assign_i8(b'{' as i8);
        out.add_assign(self.data.p());
        out.add_assign_i8(b'}' as i8);
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/tracing/traced_value.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
