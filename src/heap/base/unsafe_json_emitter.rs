// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/base/unsafe-json-emitter.cc, src/heap/base/unsafe-json-emitter.h

use crate::lib::ostream::{Shl, basic_ostream, print_str};
use crate::lib::sstream::basic_stringstream;
use crate::lib::string::basic_string;
use rt::offset_of;

/// This class allows to build a JSON object as a C++ string. Use only on trusted
/// input.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnsafeJsonEmitter {
    pub out: basic_stringstream,
    pub first: bool,
}

impl UnsafeJsonEmitter {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { basic_stringstream::destroy(&raw mut (*this).out); }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        basic_stringstream::construct(&raw mut (*this).out);
        (*this).first = false;
    }

    #[inline]
    pub unsafe fn p_2<T: Copy>(this: *mut Self, name: *const i8, value: T) -> *mut Self
    where
        Self: EmitValue<T>,
    {
        if !(*this).first {
            print_str(
                (&raw mut (*this).out as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c",".as_ptr(),
            );
        }
        Self::emit_property_name(this, name);
        <Self as EmitValue<T>>::emit_value(this, value);
        (*this).first = false;
        this
    }

    #[inline]
    pub unsafe fn p<T: Copy>(this: *mut Self, name: *const i8, value: T) -> *mut Self
    where
        basic_ostream: Shl<T>,
    {
        if !(*this).first {
            print_str(
                (&raw mut (*this).out as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c",".as_ptr(),
            );
        }
        Self::emit_property_name(this, name);
        Self::emit_value_value::<T>(this, value);
        (*this).first = false;
        this
    }

    #[inline]
    pub unsafe fn emit_value_value<T: Copy>(this: *mut Self, value: T)
    where
        basic_ostream: Shl<T>,
    {
        <basic_ostream as Shl<T>>::shl(
            (&raw mut (*this).out as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            value,
        );
    }

    #[inline]
    pub unsafe fn emit_value(this: *mut Self, b: bool) {
        print_str(
            (&raw mut (*this).out as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            if b { c"true".as_ptr() } else { c"false".as_ptr() },
        );
    }

    #[inline]
    pub unsafe fn emit_value_str(this: *mut Self, value: *const i8) {
        print_str(
            print_str(
                print_str(
                    (&raw mut (*this).out as *mut u8).add(offset_of!(basic_stringstream, vptr_16))
                        as *mut basic_ostream,
                    c"\"".as_ptr(),
                ),
                value,
            ),
            c"\"".as_ptr(),
        );
    }
}

impl rt::Destroy for UnsafeJsonEmitter {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnsafeJsonEmitter) { UnsafeJsonEmitter::destroy(this) }
}

pub trait EmitValue<T>: Sized {
    unsafe fn emit_value(this: *mut UnsafeJsonEmitter, value: T);
}

impl EmitValue<bool> for UnsafeJsonEmitter {
    #[inline(always)]
    unsafe fn emit_value(this: *mut Self, b: bool) { UnsafeJsonEmitter::emit_value(this, b) }
}

impl EmitValue<*const i8> for UnsafeJsonEmitter {
    #[inline(always)]
    unsafe fn emit_value(this: *mut Self, value: *const i8) { UnsafeJsonEmitter::emit_value_str(this, value) }
}

impl UnsafeJsonEmitter {
    pub unsafe fn object_start(this: *mut Self) -> *mut Self {
        print_str(
            (&raw mut (*this).out as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            c"{".as_ptr(),
        );
        (*this).first = true;
        this
    }

    pub unsafe fn object_end(this: *mut Self) -> *mut Self {
        print_str(
            (&raw mut (*this).out as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            c"}".as_ptr(),
        );
        this
    }

    pub unsafe fn to_string(ret: *mut basic_string<i8>, this: *mut Self) {
        basic_stringstream::str(ret, &raw const (*this).out);
    }

    pub unsafe fn emit_property_name(this: *mut Self, name: *const i8) {
        print_str(
            print_str(
                print_str(
                    (&raw mut (*this).out as *mut u8).add(offset_of!(basic_stringstream, vptr_16))
                        as *mut basic_ostream,
                    c"\"".as_ptr(),
                ),
                name,
            ),
            c"\":".as_ptr(),
        );
    }
}
