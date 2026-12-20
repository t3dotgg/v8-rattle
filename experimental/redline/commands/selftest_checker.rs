// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/commands/selftest_checker.h

use crate::imports::{fflush, stdout};
use crate::lib::string::string;

/// Counts and prints the PASS/FAIL lines of `redline selftest`. Shared by the
/// target checks (selftest_command.cc) and the offline checks
/// (selftest_selection.cc).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Checker {
    pub passed: i32,
    pub failed: i32,
}

impl Checker {
    #[inline]
    pub unsafe fn new() -> Self { Self { passed: 0, failed: 0 } }

    #[inline]
    pub unsafe fn check(this: *mut Self, name: *const i8, ok: bool, details: *const string) -> bool {
        rt::printf(
            c"%s  %s%s%s\n".as_ptr(),
            rt::va!(
                if ok { rt::literal(b"PASS\0") } else { rt::literal(b"FAIL\0") } as *const i8,
                name,
                if string::empty(details) { rt::EMPTY.as_ptr() } else { c": ".as_ptr() },
                string::c_str_i8(details)
            ),
        );
        fflush(*stdout.p());
        if ok {
            (*this).passed = (*this).passed.wrapping_add(1);
        } else {
            (*this).failed = (*this).failed.wrapping_add(1);
        }
        ok
    }

    #[inline]
    pub unsafe fn info(this: *mut Self, name: *const i8, details: *const string) {
        rt::printf(c"INFO  %s: %s\n".as_ptr(), rt::va!(name, string::c_str_i8(details)));
        fflush(*stdout.p());
    }

    #[inline]
    pub unsafe fn passed(self) -> i32 { self.passed }

    #[inline]
    pub unsafe fn failed(self) -> i32 { self.failed }
}
