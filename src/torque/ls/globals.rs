// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/ls/globals.h

use crate::copies::lib::__ostream::basic_ostream::{
    op_shl_char_traits_i8_i8_ptr, op_shl_i8_char_traits_i8_allocator_i8, ostream,
};
use crate::lib::fstream::ofstream;
use crate::lib::ios::ios_base;
use crate::lib::string::basic_string;
use crate::src::base::contextual::ContextualVariable;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::macros::Use;

/// When the language server is run by VS code, stdout can not be seen, as it is
/// used as the communication channel. For debugging purposes a simple
/// Log class is added, that allows writing diagnostics to a file configurable
/// via command line flag.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Logger {
    pub enabled_: bool,
    pub logfile_: ofstream,
}

impl rt::Destroy for Logger {
    #[inline(always)]
    unsafe fn destroy(this: *mut Logger) { Logger::dtor(this) }
}

impl Logger {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).enabled_ = false;
        ofstream::ctor(&raw mut (*this).logfile_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if (*this).enabled_ {
            ofstream::close(&raw mut (*this).logfile_);
        }
        ofstream::dtor(&raw mut (*this).logfile_);
    }

    #[inline]
    pub unsafe fn Enable(path: *mut basic_string<i8>) {
        (*ContextualVariable::<Self, Self>::base_Get_cd030()).enabled_ = true;
        ofstream::open_string_ref(
            &raw mut (*ContextualVariable::<Self, Self>::base_Get_cd030()).logfile_,
            path,
            ios_base::out,
        );
    }

    #[inline]
    pub unsafe fn Log_i8_array_ref_938c(args: *const [i8; 12], args_2: *mut basic_string<i8>, args_3: *const [i8; 3]) {
        if Self::Enabled() {
            {
                let unused_tmp_array_for_use_macro: [Use; 3] = [
                    Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                        Self::Stream() as *mut ostream,
                        args as *const i8,
                    )),
                    Use::new::<ostream>(op_shl_i8_char_traits_i8_allocator_i8(Self::Stream() as *mut ostream, args_2)),
                    Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                        Self::Stream() as *mut ostream,
                        args_3 as *const i8,
                    )),
                ];
            }
            Self::Flush();
        }
    }

    #[inline]
    pub unsafe fn Log_string_ref<const N: usize, const M: usize>(
        args: *const [i8; N],
        args_2: *const basic_string<i8>,
        args_3: *const [i8; M],
    ) {
        if Self::Enabled() {
            {
                let unused_tmp_array_for_use_macro: [Use; 3] = [
                    Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                        Self::Stream() as *mut ostream,
                        args as *const i8,
                    )),
                    Use::new::<ostream>(op_shl_i8_char_traits_i8_allocator_i8(Self::Stream() as *mut ostream, args_2)),
                    Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                        Self::Stream() as *mut ostream,
                        args_3 as *const i8,
                    )),
                ];
            }
            Self::Flush();
        }
    }

    #[inline]
    pub unsafe fn Log<const N: usize>(args: *const [i8; N]) {
        if Self::Enabled() {
            {
                let unused_tmp_array_for_use_macro: [Use; 1] = [Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                    Self::Stream() as *mut ostream,
                    args as *const i8,
                ))];
            }
            Self::Flush();
        }
    }

    #[inline]
    pub unsafe fn Log_i8_array_ref_i32_i8_array_ref(args: *const [i8; 35], args_2: *mut i32, args_3: *const [i8; 3]) {
        if Self::Enabled() {
            {
                let unused_tmp_array_for_use_macro: [Use; 3] = [
                    Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                        Self::Stream() as *mut ostream,
                        args as *const i8,
                    )),
                    Use::new::<ostream>(ostream::op_shl_i32(Self::Stream() as *mut ostream, *args_2)),
                    Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                        Self::Stream() as *mut ostream,
                        args_3 as *const i8,
                    )),
                ];
            }
            Self::Flush();
        }
    }

    #[inline]
    pub unsafe fn Enabled() -> bool { (*ContextualVariable::<Self, Self>::base_Get_cd030()).enabled_ }

    #[inline]
    pub unsafe fn Stream() -> *mut ofstream {
        rt::check!((*ContextualVariable::<Self, Self>::base_Get_cd030()).enabled_, V8_Fatal, c"Get().enabled_");
        &raw mut (*ContextualVariable::<Self, Self>::base_Get_cd030()).logfile_
    }

    #[inline]
    pub unsafe fn Flush() {
        ostream::flush(&raw mut (*ContextualVariable::<Self, Self>::base_Get_cd030()).logfile_ as *mut ostream);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueFileList {
    pub _empty: u8,
}
