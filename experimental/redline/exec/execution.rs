// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/exec/execution.cc, experimental/redline/exec/execution.h

use crate::lib::__memory::allocator::allocator;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::ctype::isalnum;
use crate::lib::initializer_list::initializer_list;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;

pub unsafe fn OutcomeName(outcome: Outcome) -> *const i8 {
    match outcome {
        outcome::kSucceeded => return c"succeeded".as_ptr(),
        outcome::kFailed => return c"failed".as_ptr(),
        outcome::kCrashed => return c"crashed".as_ptr(),
        outcome::kTimedOut => return c"timed_out".as_ptr(),
        _ => {}
    }
    c"unknown".as_ptr()
}

/// Finds "<Name>Error: ..." in `line` (d8 prints "file:line: TypeError: msg"
/// first, then the source line, then the bare "TypeError: msg" + stack).
pub unsafe fn ErrorIn(line: basic_string_view<i8, char_traits_i8>) -> basic_string_view<i8, char_traits_i8> {
    let pos = line.__Cr_find_i8_ptr_usize_const_47807(c"Error: ".as_ptr(), 0);
    if pos == usize::MAX {
        return basic_string_view::<i8, char_traits_i8>::new();
    }
    let mut begin = pos;
    while begin > 0
        && (isalnum(*line.op_index(begin.wrapping_sub(1)) as u8 as i32) != 0
            || *line.op_index(begin.wrapping_sub(1)) as u8 == b'_'
            || *line.op_index(begin.wrapping_sub(1)) as u8 == b'$')
    {
        begin = begin.wrapping_sub(1);
    }
    line.__Cr_substr_usize_usize_const_620df(begin, usize::MAX)
}

impl Execution {
    /// For failed executions: the uncaught exception as d8 reports it, e.g.
    /// "TypeError: Cannot read properties of undefined (reading 'length')"
    /// (the first "<Name>Error: <message>" line of the output, without the
    /// "file:line:" prefix). Empty if no such line was captured.
    pub unsafe fn ExceptionSignature(ret: *mut basic_string<i8>, this: *const Self) {
        {
            let mut t_1 = rt::room!([*const basic_string<i8>; 2]);
            *(&raw mut t_1 as *mut *const basic_string<i8>) = &raw const (*this).stdout_output;
            *(&raw mut t_1 as *mut *const basic_string<i8>).add(1) = &raw const (*this).stderr_output;
            let range_1 = initializer_list::<*const basic_string<i8>> {
                __begin_: &raw mut t_1 as *const *const basic_string<i8>,
                __size_: 2,
            };
            for output in rt::values(range_1.begin(), range_1.end()) {
                let mut rest = <basic_string<i8>>::to_string_view(output);
                while !rest.empty() {
                    let newline = rest.find(b'\n' as i8, 0);
                    let line = rest.__Cr_substr_usize_usize_const_620df(0, newline);
                    let error = ErrorIn(line);
                    if !error.empty() {
                        <basic_string<i8>>::ctor_string_view_0(ret, error, rt::zeroed!(allocator<i8>));
                        return;
                    }
                    if newline == usize::MAX {
                        break;
                    }
                    basic_string_view::<i8, char_traits_i8>::remove_prefix(&raw mut rest, newline.wrapping_add(1));
                }
            }
        }
        <basic_string<i8>>::ctor(ret);
    }

    /// True if the target rejected the script itself as invalid JavaScript:
    /// an uncaught SyntaxError reported without any stack frame. (A
    /// SyntaxError thrown while running, by JSON.parse, new RegExp or eval,
    /// comes with "    at ..." frames.) Needs the output to be captured.
    pub unsafe fn IsParseError(this: *const Self) -> bool {
        if (*this).outcome != outcome::kFailed {
            return false;
        }
        rt::local!(signature, basic_string<i8>);
        Self::ExceptionSignature(signature, this);
        let _signature = rt::guard(signature);
        if !<basic_string<i8>>::to_string_view(signature).__Cr_starts_with_i8_ptr_const_e23b3(c"SyntaxError".as_ptr()) {
            return false;
        }
        {
            let mut t_1 = rt::room!([*const basic_string<i8>; 2]);
            *(&raw mut t_1 as *mut *const basic_string<i8>) = &raw const (*this).stdout_output;
            *(&raw mut t_1 as *mut *const basic_string<i8>).add(1) = &raw const (*this).stderr_output;
            let range_1 = initializer_list::<*const basic_string<i8>> {
                __begin_: &raw mut t_1 as *const *const basic_string<i8>,
                __size_: 2,
            };
            for output in rt::values(range_1.begin(), range_1.end()) {
                if <basic_string<i8>>::find_i8_ptr_usize_const(output, c"\n    at ".as_ptr(), 0) != usize::MAX {
                    return false;
                }
            }
        }
        true
    }
}

/// How a script execution in the target ended. The classification follows
/// Fuzzilli's so that numbers are directly comparable:
///  - kSucceeded: the target exited the REPRL iteration with status 0.
///  - kFailed:    the script terminated with an uncaught exception (or the
///                target reported a non-zero exit code for the iteration).
///  - kCrashed:   the target process died from a signal.
///  - kTimedOut:  the execution exceeded the timeout and the target was
///                killed.
pub type Outcome = u8;
pub mod outcome {
    pub const kSucceeded: u8 = 0;
    pub const kFailed: u8 = 1;
    pub const kCrashed: u8 = 2;
    pub const kTimedOut: u8 = 3;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Execution {
    pub outcome: Outcome,
    /// Exit code for kSucceeded/kFailed, terminating signal for kCrashed.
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

impl rt::Destroy for Execution {
    #[inline(always)]
    unsafe fn destroy(this: *mut Execution) { Execution::dtor(this) }
}

impl Execution {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).outcome = outcome::kSucceeded;
        (*this).exit_code = 0;
        (*this).signal = 0;
        (*this).exec_time_us = 0;
        <basic_string<i8>>::ctor(&raw mut (*this).fuzzout);
        <basic_string<i8>>::ctor(&raw mut (*this).stdout_output);
        <basic_string<i8>>::ctor(&raw mut (*this).stderr_output);
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        (*this).outcome = (*p1).outcome;
        (*this).exit_code = (*p1).exit_code;
        (*this).signal = (*p1).signal;
        (*this).exec_time_us = (*p1).exec_time_us;
        <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*this).fuzzout, &raw mut (*p1).fuzzout);
        <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(
            &raw mut (*this).stdout_output,
            &raw mut (*p1).stdout_output,
        );
        <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(
            &raw mut (*this).stderr_output,
            &raw mut (*p1).stderr_output,
        );
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).stderr_output);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).stdout_output);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).fuzzout);
    }

    #[inline]
    pub unsafe fn succeeded(this: *const Self) -> bool { (*this).outcome == outcome::kSucceeded }

    #[inline]
    pub unsafe fn crashed(this: *const Self) -> bool { (*this).outcome == outcome::kCrashed }

    #[inline]
    pub unsafe fn timed_out(this: *const Self) -> bool { (*this).outcome == outcome::kTimedOut }
}
