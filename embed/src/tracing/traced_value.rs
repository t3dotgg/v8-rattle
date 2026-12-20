// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/tracing/traced-value.cc, src/tracing/traced-value.h
// What libv8.so has in another form than src/tracing/traced_value.rs, or alone.

use super::*;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedValueVtable {
    pub destroy: unsafe extern "C" fn(*mut TracedValue),
    pub delete: unsafe extern "C" fn(*mut TracedValue),
    pub append_as_trace_format: unsafe extern "C" fn(*const TracedValue, *mut string),
}

unsafe extern "C" fn traced_value_vtable_destroy(p0: *mut TracedValue) { TracedValue::destroy(p0) }

unsafe extern "C" fn traced_value_vtable_delete(p0: *mut TracedValue) {
    TracedValue::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn traced_value_vtable_append_as_trace_format(p0: *const TracedValue, p1: *mut string) {
    TracedValue::append_as_trace_format(p0, p1)
}

pub static TRACED_VALUE_VTABLE: rt::Const<(rt::VTable<TracedValueVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TracedValueVtable {
        destroy: traced_value_vtable_destroy,
        delete: traced_value_vtable_delete,
        append_as_trace_format: traced_value_vtable_append_as_trace_format,
    },
},));

impl TracedValue {
    pub unsafe fn set_value(this: *mut Self, name: *const i8, value: *mut Self) {
        Self::write_name(this, name);
        rt::scoped!(string, tmp = string::new());
        ((**(value as *const *const TracedValueVtable)).append_as_trace_format)(value, &raw mut tmp);
        string::add_assign(&raw mut (*this).data, &raw const tmp);
    }
}
