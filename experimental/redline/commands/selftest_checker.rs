// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/commands/selftest_checker.h

use crate::imports::{fflush, stdout};
use crate::lib::string::basic_string;

/// Counts and prints the PASS/FAIL lines of `redline selftest`. Shared by the
/// target checks (selftest_command.cc) and the offline checks
/// (selftest_selection.cc).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Checker {
    pub passed_: i32,
    pub failed_: i32,
}

impl Checker {
    #[inline]
    pub unsafe fn new() -> Self { Self { passed_: 0, failed_: 0 } }

    #[inline]
    pub unsafe fn Check(this: *mut Self, name: *const i8, ok: bool, details: *const basic_string<i8>) -> bool {
        rt::printf(
            c"%s  %s%s%s\n".as_ptr(),
            rt::va!(
                if ok { c"PASS".as_ptr() as *const [i8; 5] } else { c"FAIL".as_ptr() as *const [i8; 5] } as *const i8,
                name,
                if <basic_string<i8>>::__Cr_empty_const_672c8(details) { rt::EMPTY.as_ptr() } else { c": ".as_ptr() },
                <basic_string<i8>>::__Cr_c_str_const_e0295(details)
            ),
        );
        fflush(*stdout.p());
        if ok {
            (*this).passed_ = (*this).passed_.wrapping_add(1);
        } else {
            (*this).failed_ = (*this).failed_.wrapping_add(1);
        }
        ok
    }

    #[inline]
    pub unsafe fn Info(this: *mut Self, name: *const i8, details: *const basic_string<i8>) {
        rt::printf(c"INFO  %s: %s\n".as_ptr(), rt::va!(name, <basic_string<i8>>::__Cr_c_str_const_e0295(details)));
        fflush(*stdout.p());
    }

    #[inline]
    pub unsafe fn passed(self) -> i32 { self.passed_ }

    #[inline]
    pub unsafe fn failed(self) -> i32 { self.failed_ }
}
