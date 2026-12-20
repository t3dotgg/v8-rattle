// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/base/unsafe-json-emitter.cc, src/heap/base/unsafe-json-emitter.h

use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::lib::sstream::stringstream;
use crate::lib::string::basic_string;
use rt::offset_of;

impl UnsafeJsonEmitter {
    pub unsafe fn object_start(this: *mut Self) -> *mut Self {
        op_shl_char_traits_i8_i8_ptr(
            (&raw mut (*this).out_ as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            c"{".as_ptr(),
        );
        (*this).first_ = true;
        this
    }

    pub unsafe fn object_end(this: *mut Self) -> *mut Self {
        op_shl_char_traits_i8_i8_ptr(
            (&raw mut (*this).out_ as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            c"}".as_ptr(),
        );
        this
    }

    pub unsafe fn ToString(ret: *mut basic_string<i8>, this: *mut Self) {
        stringstream::str__const(ret, &raw const (*this).out_);
    }

    pub unsafe fn emit_property_name(this: *mut Self, name: *const i8) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    (&raw mut (*this).out_ as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                    c"\"".as_ptr(),
                ),
                name,
            ),
            c"\":".as_ptr(),
        );
    }
}

/// This class allows to build a JSON object as a C++ string. Use only on trusted
/// input.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnsafeJsonEmitter {
    pub out_: stringstream,
    pub first_: bool,
}

impl rt::Destroy for UnsafeJsonEmitter {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnsafeJsonEmitter) { UnsafeJsonEmitter::dtor(this) }
}

impl UnsafeJsonEmitter {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { stringstream::dtor(&raw mut (*this).out_); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        stringstream::ctor(&raw mut (*this).out_);
        (*this).first_ = false;
    }

    #[inline]
    pub unsafe fn p_bool(this: *mut Self, name: *const i8, value: bool) -> *mut Self {
        if !(*this).first_ {
            op_shl_char_traits_i8_i8_ptr(
                (&raw mut (*this).out_ as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c",".as_ptr(),
            );
        }
        Self::emit_property_name(this, name);
        Self::emit_value(this, value);
        (*this).first_ = false;
        this
    }

    #[inline]
    pub unsafe fn p_const_i8_ptr(this: *mut Self, name: *const i8, value: *const i8) -> *mut Self {
        if !(*this).first_ {
            op_shl_char_traits_i8_i8_ptr(
                (&raw mut (*this).out_ as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c",".as_ptr(),
            );
        }
        Self::emit_property_name(this, name);
        Self::emit_value_i8_ptr(this, value);
        (*this).first_ = false;
        this
    }

    #[inline]
    pub unsafe fn p_f64(this: *mut Self, name: *const i8, value: f64) -> *mut Self {
        if !(*this).first_ {
            op_shl_char_traits_i8_i8_ptr(
                (&raw mut (*this).out_ as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c",".as_ptr(),
            );
        }
        Self::emit_property_name(this, name);
        Self::emit_value_f64(this, value);
        (*this).first_ = false;
        this
    }

    #[inline]
    pub unsafe fn p_i32(this: *mut Self, name: *const i8, value: i32) -> *mut Self {
        if !(*this).first_ {
            op_shl_char_traits_i8_i8_ptr(
                (&raw mut (*this).out_ as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c",".as_ptr(),
            );
        }
        Self::emit_property_name(this, name);
        Self::emit_value_i32(this, value);
        (*this).first_ = false;
        this
    }

    #[inline]
    pub unsafe fn p_usize(this: *mut Self, name: *const i8, value: usize) -> *mut Self {
        if !(*this).first_ {
            op_shl_char_traits_i8_i8_ptr(
                (&raw mut (*this).out_ as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c",".as_ptr(),
            );
        }
        Self::emit_property_name(this, name);
        Self::emit_value_usize(this, value);
        (*this).first_ = false;
        this
    }

    #[inline]
    pub unsafe fn emit_value(this: *mut Self, b: bool) {
        op_shl_char_traits_i8_i8_ptr(
            (&raw mut (*this).out_ as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            if b { c"true".as_ptr() } else { c"false".as_ptr() },
        );
    }

    #[inline]
    pub unsafe fn emit_value_i8_ptr(this: *mut Self, value: *const i8) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    (&raw mut (*this).out_ as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                    c"\"".as_ptr(),
                ),
                value,
            ),
            c"\"".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn emit_value_f64(this: *mut Self, value: f64) {
        ostream::op_shl_f64(
            (&raw mut (*this).out_ as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            value,
        );
    }

    #[inline]
    pub unsafe fn emit_value_i32(this: *mut Self, value: i32) {
        ostream::op_shl_i32(
            (&raw mut (*this).out_ as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            value,
        );
    }

    #[inline]
    pub unsafe fn emit_value_usize(this: *mut Self, value: usize) {
        ostream::op_shl_usize(
            (&raw mut (*this).out_ as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            value,
        );
    }
}
