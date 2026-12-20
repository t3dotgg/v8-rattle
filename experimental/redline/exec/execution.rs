// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/exec/execution.cc, experimental/redline/exec/execution.h

use crate::lib::ctype::isalnum;
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::allocator;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;

/// How a script execution in the target ended. The classification follows
/// Fuzzilli's so that numbers are directly comparable:
///  - Succeeded: the target exited the REPRL iteration with status 0.
///  - Failed:    the script terminated with an uncaught exception (or the
///                target reported a non-zero exit code for the iteration).
///  - Crashed:   the target process died from a signal.
///  - TimedOut:  the execution exceeded the timeout and the target was
///                killed.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    Succeeded,
    Failed,
    Crashed,
    TimedOut,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Execution {
    pub outcome: Outcome,
    /// Exit code for kSucceeded/kFailed, terminating signal for Crashed.
    pub exit_code: i32,
    pub signal: i32,
    /// Wall time spent waiting for the target, in microseconds.
    pub exec_time_us: usize,
    /// Output produced by the target during this execution. The "fuzzout"
    /// channel is what redline('REDLINE_PRINT', ...) writes to. stdout and
    /// stderr are only captured when enabled on the ReprlChild.
    pub fuzzout: basic_string<i8>,
    pub stdout_output: basic_string<i8>,
    pub stderr_output: basic_string<i8>,
}

impl Execution {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).outcome = Outcome::Succeeded;
        (*this).exit_code = 0;
        (*this).signal = 0;
        (*this).exec_time_us = 0;
        <basic_string<i8>>::construct(&raw mut (*this).fuzzout);
        <basic_string<i8>>::construct(&raw mut (*this).stdout_output);
        <basic_string<i8>>::construct(&raw mut (*this).stderr_output);
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self {
        (*this).outcome = (*p1).outcome;
        (*this).exit_code = (*p1).exit_code;
        (*this).signal = (*p1).signal;
        (*this).exec_time_us = (*p1).exec_time_us;
        <basic_string<i8>>::assign_move(&raw mut (*this).fuzzout, &raw mut (*p1).fuzzout);
        <basic_string<i8>>::assign_move(&raw mut (*this).stdout_output, &raw mut (*p1).stdout_output);
        <basic_string<i8>>::assign_move(&raw mut (*this).stderr_output, &raw mut (*p1).stderr_output);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <basic_string<i8>>::destroy(&raw mut (*this).stderr_output);
        <basic_string<i8>>::destroy(&raw mut (*this).stdout_output);
        <basic_string<i8>>::destroy(&raw mut (*this).fuzzout);
    }

    #[inline]
    pub unsafe fn succeeded(this: *const Self) -> bool { matches!((*this).outcome, Outcome::Succeeded) }

    #[inline]
    pub unsafe fn crashed(this: *const Self) -> bool { matches!((*this).outcome, Outcome::Crashed) }

    #[inline]
    pub unsafe fn timed_out(this: *const Self) -> bool { matches!((*this).outcome, Outcome::TimedOut) }
}

impl rt::Destroy for Execution {
    #[inline(always)]
    unsafe fn destroy(this: *mut Execution) { Execution::destroy(this) }
}

pub unsafe fn outcome_name(outcome: Outcome) -> *const i8 {
    match outcome {
        Outcome::Succeeded => c"succeeded".as_ptr(),
        Outcome::Failed => c"failed".as_ptr(),
        Outcome::Crashed => c"crashed".as_ptr(),
        Outcome::TimedOut => c"timed_out".as_ptr(),
    }
}

/// Finds "<Name>Error: ..." in `line` (d8 prints "file:line: type_error: msg"
/// first, then the source line, then the bare "TypeError: msg" + stack).
pub unsafe fn error_in(line: basic_string_view<i8, CharTraitsI8>) -> basic_string_view<i8, CharTraitsI8> {
    let pos = line.find_str_2(c"Error: ".as_ptr(), 0);
    if pos == usize::MAX {
        return basic_string_view::new();
    }
    let mut begin = pos;
    while begin > 0
        && (isalnum(*line.index(begin - 1) as u8 as i32) != 0
            || *line.index(begin - 1) as u8 == b'_'
            || *line.index(begin - 1) as u8 == b'$')
    {
        begin -= 1;
    }
    line.substr_i8(begin, usize::MAX)
}

impl Execution {
    /// For failed executions: the uncaught exception as d8 reports it, e.g.
    /// "TypeError: Cannot read properties of undefined (reading 'length')"
    /// (the first "<Name>Error: <message>" line of the output, without the
    /// "file:line:" prefix). Empty if no such line was captured.
    pub unsafe fn exception_signature(ret: *mut basic_string<i8>, this: *const Self) {
        {
            let mut t = rt::room!([*const basic_string<i8>; 2]);
            *(&raw mut t as *mut *const basic_string<i8>) = &raw const (*this).stdout_output;
            *(&raw mut t as *mut *const basic_string<i8>).add(1) = &raw const (*this).stderr_output;
            let range = initializer_list::<*const basic_string<i8>> {
                __begin: &raw mut t as *const *const basic_string<i8>,
                __size: 2,
            };
            for output in rt::values(range.begin(), range.end()) {
                let mut rest = <basic_string<i8>>::to_string_view(output);
                while !rest.empty() {
                    let newline = rest.find_i8(b'\n' as i8, 0);
                    let line = rest.substr_i8(0, newline);
                    let error = error_in(line);
                    if !error.empty() {
                        <basic_string<i8>>::construct_with_t(ret, error, rt::zeroed!(allocator<i8>));
                        return;
                    }
                    if newline == usize::MAX {
                        break;
                    }
                    basic_string_view::<i8, CharTraitsI8>::remove_prefix(&raw mut rest, newline + 1);
                }
            }
        }
        <basic_string<i8>>::construct(ret);
    }

    /// True if the target rejected the script itself as invalid JavaScript:
    /// an uncaught syntax_error reported without any stack frame. (A
    /// syntax_error thrown while running, by JSON.parse, new RegExp or eval,
    /// comes with "    at ..." frames.) Needs the output to be captured.
    pub unsafe fn is_parse_error(this: *const Self) -> bool {
        if !matches!((*this).outcome, Outcome::Failed) {
            return false;
        }
        rt::object!(basic_string<i8>, signature = Self::exception_signature(this));
        if !<basic_string<i8>>::to_string_view(signature).starts_with_str_2(c"SyntaxError".as_ptr()) {
            return false;
        }
        {
            let mut t = rt::room!([*const basic_string<i8>; 2]);
            *(&raw mut t as *mut *const basic_string<i8>) = &raw const (*this).stdout_output;
            *(&raw mut t as *mut *const basic_string<i8>).add(1) = &raw const (*this).stderr_output;
            let range = initializer_list::<*const basic_string<i8>> {
                __begin: &raw mut t as *const *const basic_string<i8>,
                __size: 2,
            };
            for output in rt::values(range.begin(), range.end()) {
                if <basic_string<i8>>::find_str(output, c"\n    at ".as_ptr(), 0) != usize::MAX {
                    return false;
                }
            }
        }
        true
    }
}
