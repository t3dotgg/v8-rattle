// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/ls/globals.h

use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::lib::fstream::basic_ofstream;
use crate::lib::ios::ios_base;
use crate::lib::ostream::{basic_ostream, print_str, print_string};
use crate::lib::string::basic_string;
use crate::src::base::contextual::ContextualVariable;
use crate::src::base::logging::check;
use crate::src::base::macros::{Use, use_};

/// When the language server is run by VS code, stdout can not be seen, as it is
/// used as the communication channel. For debugging purposes a simple
/// Log class is added, that allows writing diagnostics to a file configurable
/// via command line flag.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Logger {
    pub enabled: bool,
    pub logfile: basic_ofstream,
}

impl Logger {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).enabled = false;
        basic_ofstream::construct(&raw mut (*this).logfile);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*this).enabled {
            basic_ofstream::close(&raw mut (*this).logfile);
        }
        basic_ofstream::destroy(&raw mut (*this).logfile);
    }

    #[inline]
    pub unsafe fn enable(path: *mut basic_string<i8>) {
        (*ContextualVariable::<Self, Self>::get()).enabled = true;
        basic_ofstream::open_string(&raw mut (*ContextualVariable::<Self, Self>::get()).logfile, path, ios_base::OUT);
    }

    #[inline]
    pub unsafe fn log_string_ref(args: *const [i8; 12], args_2: *mut basic_string<i8>, args_3: *const [i8; 3]) {
        if Self::enabled() {
            {
                let unused_tmp_array_for_use_macro: [Use; 3] = [
                    Use::new::<basic_ostream>(print_str(Self::stream() as *mut basic_ostream, args as *const i8)),
                    Use::new::<basic_ostream>(print_string(Self::stream() as *mut basic_ostream, args_2)),
                    Use::new::<basic_ostream>(print_str(Self::stream() as *mut basic_ostream, args_3 as *const i8)),
                ];
            }
            Self::flush();
        }
    }

    #[inline]
    pub unsafe fn log_string<const N: usize, const M: usize>(
        args: *const [i8; N],
        args_2: *const basic_string<i8>,
        args_3: *const [i8; M],
    ) {
        if Self::enabled() {
            {
                let unused_tmp_array_for_use_macro: [Use; 3] = [
                    Use::new::<basic_ostream>(print_str(Self::stream() as *mut basic_ostream, args as *const i8)),
                    Use::new::<basic_ostream>(print_string(Self::stream() as *mut basic_ostream, args_2)),
                    Use::new::<basic_ostream>(print_str(Self::stream() as *mut basic_ostream, args_3 as *const i8)),
                ];
            }
            Self::flush();
        }
    }

    #[inline]
    pub unsafe fn log<const N: usize>(args: *const [i8; N]) {
        if Self::enabled() {
            use_!(Use::new::<basic_ostream>(print_str(Self::stream() as *mut basic_ostream, args as *const i8)));
            Self::flush();
        }
    }

    #[inline]
    pub unsafe fn log_i32(args: *const [i8; 35], args_2: *mut i32, args_3: *const [i8; 3]) {
        if Self::enabled() {
            {
                let unused_tmp_array_for_use_macro: [Use; 3] = [
                    Use::new::<basic_ostream>(print_str(Self::stream() as *mut basic_ostream, args as *const i8)),
                    Use::new::<basic_ostream>(basic_ostream::shl_i32(Self::stream() as *mut basic_ostream, *args_2)),
                    Use::new::<basic_ostream>(print_str(Self::stream() as *mut basic_ostream, args_3 as *const i8)),
                ];
            }
            Self::flush();
        }
    }

    #[inline]
    pub unsafe fn enabled() -> bool { (*ContextualVariable::<Self, Self>::get()).enabled }

    #[inline]
    pub unsafe fn stream() -> *mut basic_ofstream {
        check!((*ContextualVariable::<Self, Self>::get()).enabled, c"Get().enabled_");
        &raw mut (*ContextualVariable::<Self, Self>::get()).logfile
    }

    #[inline]
    pub unsafe fn flush() {
        basic_ostream::flush(&raw mut (*ContextualVariable::<Self, Self>::get()).logfile as *mut basic_ostream);
    }
}

impl rt::Destroy for Logger {
    #[inline(always)]
    unsafe fn destroy(this: *mut Logger) { Logger::destroy(this) }
}

pub trait Construct: Sized {
    unsafe fn construct(this: *mut Self);
}

impl Construct for Logger {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { Logger::construct(this) }
}

impl Destroy<(), (), (), 0, 0, 0> for Logger {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { Logger::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueFileList {
    pub _empty: u8,
}
