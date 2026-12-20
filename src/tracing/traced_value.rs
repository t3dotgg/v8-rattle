// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/tracing/traced-value.cc, src/tracing/traced-value.h

use crate::include::v8_platform::ConvertableToTraceFormat;
use crate::lib::__memory::unique_ptr::unique_ptr_TracedValue;
use crate::lib::array::__Cr_array_b7f31;
use crate::lib::string::basic_string;
use crate::src::base::platform::platform::OS;
use crate::src::base::vector::base_Vector_02473;
use crate::src::numbers::conversions::DoubleToStringView;
use crate::third_party::libc__::src::src::string::{to_string_i32, to_string_usize};

pub unsafe fn EscapeAndAppendString(mut value: *const i8, result: *mut basic_string<i8>) {
    <basic_string<i8>>::op_add_assign(result, b'"' as i8);
    while *value != 0 {
        let c = *value as u8;
        value = value.add(1);
        match c {
            8 => {
                <basic_string<i8>>::op_add_assign_i8_ptr(result, c"\\b".as_ptr());
            }
            12 => {
                <basic_string<i8>>::op_add_assign_i8_ptr(result, c"\\f".as_ptr());
            }
            b'\n' => {
                <basic_string<i8>>::op_add_assign_i8_ptr(result, c"\\n".as_ptr());
            }
            b'\r' => {
                <basic_string<i8>>::op_add_assign_i8_ptr(result, c"\\r".as_ptr());
            }
            b'\t' => {
                <basic_string<i8>>::op_add_assign_i8_ptr(result, c"\\t".as_ptr());
            }
            b'"' => {
                <basic_string<i8>>::op_add_assign_i8_ptr(result, c"\\\"".as_ptr());
            }
            b'\\' => {
                <basic_string<i8>>::op_add_assign_i8_ptr(result, c"\\\\".as_ptr());
            }
            _ => {
                if c < b' ' || c == 127 {
                    rt::local!(number_buffer, [i8; 8]);
                    OS::SNPrintF(
                        number_buffer as *mut i8,
                        rt::len(number_buffer),
                        c"\\u%04X".as_ptr(),
                        rt::va!(c as u32),
                    );
                    <basic_string<i8>>::op_add_assign_i8_ptr(result, number_buffer as *const i8);
                } else {
                    <basic_string<i8>>::op_add_assign(result, c as i8);
                }
            }
        }
    }
    <basic_string<i8>>::op_add_assign(result, b'"' as i8);
}

impl TracedValue {
    pub unsafe fn Create() -> unique_ptr_TracedValue {
        let p_1 = rt::operator_new(size_of::<Self>()) as *mut Self;
        Self::ctor(p_1);
        unique_ptr_TracedValue::new_165(p_1)
    }

    pub unsafe fn ctor(this: *mut Self) {
        *(this as *mut ConvertableToTraceFormat) = ConvertableToTraceFormat::new();
        (*this).base.vptr = &raw const TracedValue_VTABLE.0.0.slots as *const rt::Table;
        <basic_string<i8>>::ctor(&raw mut (*this).data_);
        (*this).first_item_ = true;
    }

    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const TracedValue_VTABLE.0.0.slots as *const rt::Table;
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).data_);
        ConvertableToTraceFormat::dtor(this as *mut ConvertableToTraceFormat);
    }

    /// These methods assume that |name| is a long lived "quoted" string.
    pub unsafe fn SetInteger(this: *mut Self, name: *const i8, value: i32) {
        Self::WriteName(this, name);
        {
            rt::temp!(t_1, basic_string<i8>);
            to_string_i32(t_1.p(), value);
            <basic_string<i8>>::op_add_assign_string_ref(&raw mut (*this).data_, t_1.live());
        }
    }

    pub unsafe fn SetUnsignedInteger(this: *mut Self, name: *const i8, value: usize) {
        Self::WriteName(this, name);
        {
            rt::temp!(t_1, basic_string<i8>);
            to_string_usize(t_1.p(), value);
            <basic_string<i8>>::op_add_assign_string_ref(&raw mut (*this).data_, t_1.live());
        }
    }

    pub unsafe fn SetDouble(this: *mut Self, name: *const i8, value: f64) {
        Self::WriteName(this, name);
        rt::local!(buffer, __Cr_array_b7f31<i8, 100>);
        <basic_string<i8>>::op_add_assign_string_view_0(
            &raw mut (*this).data_,
            DoubleToStringView(value, base_Vector_02473::<i8>::new_T_64::<100>(buffer)),
        );
    }

    pub unsafe fn SetBoolean(this: *mut Self, name: *const i8, value: bool) {
        Self::WriteName(this, name);
        <basic_string<i8>>::op_add_assign_i8_ptr(
            &raw mut (*this).data_,
            if value { c"true".as_ptr() } else { c"false".as_ptr() },
        );
    }

    pub unsafe fn SetString(this: *mut Self, name: *const i8, value: *const i8) {
        Self::WriteName(this, name);
        EscapeAndAppendString(value, &raw mut (*this).data_);
    }

    pub unsafe fn SetValue(this: *mut Self, name: *const i8, value: *mut Self) {
        Self::WriteName(this, name);
        rt::local!(tmp, basic_string<i8>);
        <basic_string<i8>>::ctor(tmp);
        let _tmp = rt::guard(tmp);
        Self::AppendAsTraceFormat(value, tmp);
        <basic_string<i8>>::op_add_assign_string_ref(&raw mut (*this).data_, tmp);
    }

    pub unsafe fn BeginDictionary_i8_ptr(this: *mut Self, name: *const i8) {
        Self::WriteName(this, name);
        <basic_string<i8>>::op_add_assign(&raw mut (*this).data_, b'{' as i8);
        (*this).first_item_ = true;
    }

    pub unsafe fn BeginArray_i8_ptr(this: *mut Self, name: *const i8) {
        Self::WriteName(this, name);
        <basic_string<i8>>::op_add_assign(&raw mut (*this).data_, b'[' as i8);
        (*this).first_item_ = true;
    }

    pub unsafe fn AppendInteger(this: *mut Self, value: i32) {
        Self::WriteComma(this);
        {
            rt::temp!(t_1, basic_string<i8>);
            to_string_i32(t_1.p(), value);
            <basic_string<i8>>::op_add_assign_string_ref(&raw mut (*this).data_, t_1.live());
        }
    }

    pub unsafe fn AppendDouble(this: *mut Self, value: f64) {
        Self::WriteComma(this);
        rt::local!(buffer, __Cr_array_b7f31<i8, 100>);
        <basic_string<i8>>::op_add_assign_string_view_0(
            &raw mut (*this).data_,
            DoubleToStringView(value, base_Vector_02473::<i8>::new_T_64::<100>(buffer)),
        );
    }

    pub unsafe fn AppendBoolean(this: *mut Self, value: bool) {
        Self::WriteComma(this);
        <basic_string<i8>>::op_add_assign_i8_ptr(
            &raw mut (*this).data_,
            if value { c"true".as_ptr() } else { c"false".as_ptr() },
        );
    }

    pub unsafe fn AppendString(this: *mut Self, value: *const i8) {
        Self::WriteComma(this);
        EscapeAndAppendString(value, &raw mut (*this).data_);
    }

    pub unsafe fn BeginDictionary(this: *mut Self) {
        Self::WriteComma(this);
        <basic_string<i8>>::op_add_assign(&raw mut (*this).data_, b'{' as i8);
        (*this).first_item_ = true;
    }

    pub unsafe fn BeginArray(this: *mut Self) {
        Self::WriteComma(this);
        <basic_string<i8>>::op_add_assign(&raw mut (*this).data_, b'[' as i8);
        (*this).first_item_ = true;
    }

    pub unsafe fn EndDictionary(this: *mut Self) {
        <basic_string<i8>>::op_add_assign(&raw mut (*this).data_, b'}' as i8);
        (*this).first_item_ = false;
    }

    pub unsafe fn EndArray(this: *mut Self) {
        <basic_string<i8>>::op_add_assign(&raw mut (*this).data_, b']' as i8);
        (*this).first_item_ = false;
    }

    pub unsafe fn WriteComma(this: *mut Self) {
        if (*this).first_item_ {
            (*this).first_item_ = false;
        } else {
            <basic_string<i8>>::op_add_assign(&raw mut (*this).data_, b',' as i8);
        }
    }

    pub unsafe fn WriteName(this: *mut Self, name: *const i8) {
        Self::WriteComma(this);
        <basic_string<i8>>::op_add_assign(&raw mut (*this).data_, b'"' as i8);
        <basic_string<i8>>::op_add_assign_i8_ptr(&raw mut (*this).data_, name);
        <basic_string<i8>>::op_add_assign_i8_ptr(&raw mut (*this).data_, c"\":".as_ptr());
    }

    /// ConvertableToTraceFormat implementation.
    pub unsafe fn AppendAsTraceFormat(this: *const Self, out: *mut basic_string<i8>) {
        <basic_string<i8>>::op_add_assign(out, b'{' as i8);
        <basic_string<i8>>::op_add_assign_string_ref(out, &raw const (*this).data_);
        <basic_string<i8>>::op_add_assign(out, b'}' as i8);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedValue {
    pub base: ConvertableToTraceFormat,
    pub data_: basic_string<i8>,
    pub first_item_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedValue_vtable {
    pub destroy: unsafe fn(*mut TracedValue),
    pub delete: unsafe fn(*mut TracedValue),
    pub AppendAsTraceFormat: unsafe fn(*const TracedValue, *mut basic_string<i8>),
}

pub static TracedValue_VTABLE: rt::Const<(rt::VTable<TracedValue_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TracedValue_vtable {
        destroy: TracedValue::dtor,
        delete: |p0| unsafe {
            TracedValue::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        AppendAsTraceFormat: TracedValue::AppendAsTraceFormat,
    },
},));

impl TracedValue {
    #[inline]
    pub unsafe fn SetString_string_ref(this: *mut Self, name: *const i8, value: *const basic_string<i8>) {
        Self::SetString(this, name, <basic_string<i8>>::__Cr_c_str_const_e0295(value));
    }

    #[inline]
    pub unsafe fn AppendString_string_ref(this: *mut Self, value: *const basic_string<i8>) {
        Self::AppendString(this, <basic_string<i8>>::__Cr_c_str_const_e0295(value));
    }
}
