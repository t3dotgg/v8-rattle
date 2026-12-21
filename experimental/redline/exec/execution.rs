// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/exec/execution.cc, experimental/redline/exec/execution.h

use crate::lib::ctype::isalnum;
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::allocator;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use rt::{Place as _, Ptr, Text as _};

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
    pub fuzzout: string,
    pub stdout_output: string,
    pub stderr_output: string,
}

impl Execution {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            outcome: Outcome::Succeeded,
            exit_code: 0,
            signal: 0,
            exec_time_us: 0,
            fuzzout: string::new(),
            stdout_output: string::new(),
            stderr_output: string::new(),
        }
    }

    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.m().outcome = other.outcome;
        self.m().exit_code = other.exit_code;
        self.m().signal = other.signal;
        self.m().exec_time_us = other.exec_time_us;
        self.fuzzout.assign_move(other.fuzzout.p());
        self.stdout_output.assign_move(other.stdout_output.p());
        self.stderr_output.assign_move(other.stderr_output.p());
        self.p()
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.stderr_output.destroy();
        self.stdout_output.destroy();
        self.fuzzout.destroy();
    }

    #[inline]
    pub unsafe fn succeeded(&self) -> bool { matches!(self.outcome, Outcome::Succeeded) }

    #[inline]
    pub unsafe fn crashed(&self) -> bool { matches!(self.outcome, Outcome::Crashed) }

    #[inline]
    pub unsafe fn timed_out(&self) -> bool { matches!(self.outcome, Outcome::TimedOut) }
}

impl rt::Destroy for Execution {
    #[inline(always)]
    unsafe fn destroy(this: *mut Execution) { Execution::destroy(&*this) }
}

pub unsafe fn outcome_name(outcome: Outcome) -> Ptr<i8> {
    match outcome {
        Outcome::Succeeded => c"succeeded".p(),
        Outcome::Failed => c"failed".p(),
        Outcome::Crashed => c"crashed".p(),
        Outcome::TimedOut => c"timed_out".p(),
    }
}

/// Finds "<Name>Error: ..." in `line` (d8 prints "file:line: type_error: msg"
/// first, then the source line, then the bare "TypeError: msg" + stack).
pub unsafe fn error_in(line: string_view) -> string_view {
    let pos = line.find_str_2(c"Error: ".p(), 0);
    if pos == usize::MAX {
        return string_view::new();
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
    pub unsafe fn exception_signature(&self, ret: Ptr<string>) {
        {
            let mut t = rt::room!([Ptr<string>; 2]);
            *t.p().cast::<Ptr<string>>().m() = self.stdout_output.p();
            *t.p().cast::<Ptr<string>>().add(1).m() = self.stderr_output.p();
            let range = initializer_list::<Ptr<string>>::of(t.p().raw());
            for output in rt::values(range.begin(), range.end()) {
                let rest = output.to_basic_string_view();
                while !rest.empty() {
                    let newline = rest.find_i8(b'\n' as i8, 0);
                    let line = rest.substr_i8(0, newline);
                    let error = error_in(line);
                    if !error.empty() {
                        *ret.m() = string::with_string_view(error, rt::zeroed!(allocator<i8>));
                        return;
                    }
                    if newline == usize::MAX {
                        break;
                    }
                    rest.remove_prefix(newline.wrapping_add(1));
                }
            }
        }
        *ret.m() = string::new();
    }

    /// True if the target rejected the script itself as invalid JavaScript:
    /// an uncaught syntax_error reported without any stack frame. (A
    /// syntax_error thrown while running, by JSON.parse, new RegExp or eval,
    /// comes with "    at ..." frames.) Needs the output to be captured.
    pub unsafe fn is_parse_error(&self) -> bool {
        if !matches!(self.outcome, Outcome::Failed) {
            return false;
        }
        rt::object!(string, signature = self.exception_signature());
        if !signature.to_basic_string_view().starts_with_str_2(c"SyntaxError".p()) {
            return false;
        }
        {
            let mut t = rt::room!([Ptr<string>; 2]);
            *t.p().cast::<Ptr<string>>().m() = self.stdout_output.p();
            *t.p().cast::<Ptr<string>>().add(1).m() = self.stderr_output.p();
            let range = initializer_list::<Ptr<string>>::of(t.p().raw());
            for output in rt::values(range.begin(), range.end()) {
                if output.find_str(c"\n    at ".p(), 0) != usize::MAX {
                    return false;
                }
            }
        }
        true
    }
}
