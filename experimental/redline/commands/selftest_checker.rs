// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/commands/selftest_checker.h

use crate::imports::{fflush, stdout};
use crate::lib::string::string;
use rt::{Place as _, Ptr, Text as _};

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
    pub unsafe fn check(&self, name: Ptr<i8>, ok: bool, details: Ptr<string>) -> bool {
        rt::printf(
            c"%s  %s%s%s\n".p(),
            rt::va!(
                (if ok { Ptr::new(rt::literal(b"PASS\0")) } else { Ptr::new(rt::literal(b"FAIL\0")) }).cast::<i8>(),
                name,
                if details.empty() { Ptr::new(rt::EMPTY.as_ptr()) } else { c": ".p() },
                details.c_str()
            ),
        );
        fflush((*stdout.p()).raw());
        if ok {
            self.m().passed = self.passed.wrapping_add(1);
        } else {
            self.m().failed = self.failed.wrapping_add(1);
        }
        ok
    }

    #[inline]
    pub unsafe fn info(&self, name: Ptr<i8>, details: Ptr<string>) {
        rt::printf(c"INFO  %s: %s\n".p(), rt::va!(name, details.c_str()));
        fflush((*stdout.p()).raw());
    }

    #[inline]
    pub unsafe fn passed(self) -> i32 { self.passed }

    #[inline]
    pub unsafe fn failed(self) -> i32 { self.failed }
}
