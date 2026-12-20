// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/ls/globals.h

use crate::include::v8_maybe::Destroy;
use crate::lib::fstream::ofstream;
use crate::lib::ios::ios_base;
use crate::lib::ostream::{ostream, print_str, print_string};
use crate::lib::string::string;
use crate::src::base::contextual::{Construct_2, ContextualVariable};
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
    pub logfile: ofstream,
}

impl Logger {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).enabled = false;
        ofstream::construct(&raw mut (*this).logfile);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*this).enabled {
            ofstream::close(&raw mut (*this).logfile);
        }
        ofstream::destroy(&raw mut (*this).logfile);
    }

    #[inline]
    pub unsafe fn enable(path: *mut string) {
        (*ContextualVariable::<Self, Self>::get()).enabled = true;
        ofstream::open_string(&raw mut (*ContextualVariable::<Self, Self>::get()).logfile, path, ios_base::OUT);
    }

    #[inline]
    pub unsafe fn log_string_ref(args: *const [i8; 12], args_2: *mut string, args_3: *const [i8; 3]) {
        if Self::enabled() {
            {
                let unused_tmp_array_for_use_macro: [Use; 3] = [
                    Use::new::<ostream>(print_str(Self::stream() as *mut ostream, args as *const i8)),
                    Use::new::<ostream>(print_string(Self::stream() as *mut ostream, args_2)),
                    Use::new::<ostream>(print_str(Self::stream() as *mut ostream, args_3 as *const i8)),
                ];
            }
            Self::flush();
        }
    }

    #[inline]
    pub unsafe fn log_string<const N: usize, const M: usize>(
        args: *const [i8; N],
        args_2: *const string,
        args_3: *const [i8; M],
    ) {
        if Self::enabled() {
            {
                let unused_tmp_array_for_use_macro: [Use; 3] = [
                    Use::new::<ostream>(print_str(Self::stream() as *mut ostream, args as *const i8)),
                    Use::new::<ostream>(print_string(Self::stream() as *mut ostream, args_2)),
                    Use::new::<ostream>(print_str(Self::stream() as *mut ostream, args_3 as *const i8)),
                ];
            }
            Self::flush();
        }
    }

    #[inline]
    pub unsafe fn log<const N: usize>(args: *const [i8; N]) {
        if Self::enabled() {
            use_!(Use::new::<ostream>(print_str(Self::stream() as *mut ostream, args as *const i8)));
            Self::flush();
        }
    }

    #[inline]
    pub unsafe fn log_i32(args: *const [i8; 35], args_2: *mut i32, args_3: *const [i8; 3]) {
        if Self::enabled() {
            {
                let unused_tmp_array_for_use_macro: [Use; 3] = [
                    Use::new::<ostream>(print_str(Self::stream() as *mut ostream, args as *const i8)),
                    Use::new::<ostream>(ostream::shl_i32(Self::stream() as *mut ostream, *args_2)),
                    Use::new::<ostream>(print_str(Self::stream() as *mut ostream, args_3 as *const i8)),
                ];
            }
            Self::flush();
        }
    }

    #[inline]
    pub unsafe fn enabled() -> bool { (*ContextualVariable::<Self, Self>::get()).enabled }

    #[inline]
    pub unsafe fn stream() -> *mut ofstream {
        check!((*ContextualVariable::<Self, Self>::get()).enabled, c"Get().enabled_");
        &raw mut (*ContextualVariable::<Self, Self>::get()).logfile
    }

    #[inline]
    pub unsafe fn flush() {
        ostream::flush(&raw mut (*ContextualVariable::<Self, Self>::get()).logfile as *mut ostream);
    }
}

impl rt::Destroy for Logger {
    #[inline(always)]
    unsafe fn destroy(this: *mut Logger) { Logger::destroy(this) }
}

rt::forward!(Logger as Construct_2: construct(this: *mut Self) = Self::construct);
rt::forward!(Logger as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueFileList {
    pub _empty: u8,
}
