// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/ls/globals.h

use crate::lib::fstream::ofstream;
use crate::lib::ios::ios_base;
use crate::lib::ostream::{ostream, print_str, print_string};
use crate::lib::string::string;
use crate::src::base::contextual::ContextualVariable;
use crate::src::base::logging::check;
use crate::src::base::macros::{Use, use_2};
use rt::{Place as _, Ptr, Text as _};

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
    pub unsafe fn construct(&self) {
        self.m().enabled = false;
        self.logfile.construct();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        if self.enabled {
            self.logfile.close();
        }
        self.logfile.destroy();
    }

    #[inline]
    pub unsafe fn enable(path: Ptr<string>) {
        ContextualVariable::<Self, Self>::get().m().enabled = true;
        ContextualVariable::<Self, Self>::get().logfile.open_string(path, ios_base::OUT);
    }

    #[inline]
    pub unsafe fn log_2<const N: usize, const M: usize>(args: Ptr<[i8; N]>, args_2: Ptr<string>, args_3: Ptr<[i8; M]>) {
        if Self::enabled() {
            {
                let unused_tmp_array_for_use_macro: [Use; 3] = [
                    Use::new::<ostream>(print_str(Self::stream().cast(), args.cast())),
                    Use::new::<ostream>(print_string(Self::stream().cast(), args_2)),
                    Use::new::<ostream>(print_str(Self::stream().cast(), args_3.cast())),
                ];
            }
            Self::flush();
        }
    }

    #[inline]
    pub unsafe fn log<const N: usize>(args: Ptr<[i8; N]>) {
        if Self::enabled() {
            use_2!(Use::new::<ostream>(print_str(Self::stream().cast(), args.cast())));
            Self::flush();
        }
    }

    #[inline]
    pub unsafe fn log_i32(args: Ptr<[i8; 35]>, args_2: Ptr<i32>, args_3: Ptr<[i8; 3]>) {
        if Self::enabled() {
            {
                let unused_tmp_array_for_use_macro: [Use; 3] = [
                    Use::new::<ostream>(print_str(Self::stream().cast(), args.cast())),
                    Use::new::<ostream>(Self::stream().cast::<ostream>().shl_i32(*args_2)),
                    Use::new::<ostream>(print_str(Self::stream().cast(), args_3.cast())),
                ];
            }
            Self::flush();
        }
    }

    #[inline]
    pub unsafe fn enabled() -> bool { ContextualVariable::<Self, Self>::get().enabled }

    #[inline]
    pub unsafe fn stream() -> Ptr<ofstream> {
        check!(ContextualVariable::<Self, Self>::get().enabled, c"Get().enabled_");
        ContextualVariable::<Self, Self>::get().logfile.p()
    }

    #[inline]
    pub unsafe fn flush() { ContextualVariable::<Self, Self>::get().logfile.p().cast::<ostream>().flush(); }
}

impl rt::Destroy for Logger {
    #[inline(always)]
    unsafe fn destroy(this: *mut Logger) { Logger::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueFileList {
    pub _empty: u8,
}
