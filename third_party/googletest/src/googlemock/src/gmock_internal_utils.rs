// Copyright 2007, Google Inc.
// All rights reserved.
//
// Redistribution and use in source and binary forms, with or without
// modification, are permitted provided that the following conditions are
// met:
//
//     * Redistributions of source code must retain the above copyright
// notice, this list of conditions and the following disclaimer.
//     * Redistributions in binary form must reproduce the above
// copyright notice, this list of conditions and the following disclaimer
// in the documentation and/or other materials provided with the
// distribution.
//     * Neither the name of Google Inc. nor the names of its
// contributors may be used to endorse or promote products derived from
// this software without specific prior written permission.
//
// THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
// "AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
// LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
// A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT
// OWNER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
// SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT
// LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE,
// DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY
// THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
// (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
// OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
//
// From third_party/googletest/src/googlemock/src/gmock-internal-utils.cc

use std::ptr;
use crate::imports::cout;
use crate::lib::array::array;
use crate::lib::ctype::isspace;
use crate::lib::iterator::eq_wrap_iter;
use crate::lib::memory::allocator;
use crate::lib::ostream::{flush_plain, print_str, print_string};
use crate::lib::string::{add_str, add_string, add_string_string_copy, eq_str, string};
use crate::lib::vector::vector;
use crate::third_party::googletest::src::googlemock::include::gmock::internal::gmock_internal_utils::{
    ERROR_VERBOSITY, FailureReporterInterface, FailureType, INFO_VERBOSITY, LogSeverity, WithoutMatchers, assert_,
};
use crate::third_party::googletest::src::googlemock::src::gmock::FLAGS_GMOCK_VERBOSE;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_port::{
    GTestMutexLock, MutexBase, abort, gtest_check_, is_al_num, is_alpha, is_digit, is_lower, is_upper, to_lower,
};
use crate::third_party::googletest::src::googletest::src::gtest::get_current_os_stack_trace_except_top;
use rt::{Place as _, Ptr, Text as _};

pub unsafe fn join_as_key_value_tuple(
    ret: Ptr<string>,
    names: Ptr<vector<Ptr<i8>, allocator<Ptr<i8>>>>,
    values: Ptr<vector<string, allocator<string>>>,
) {
    gtest_check_!(
        names.size() == values.size(),
        c"../../third_party/googletest/src/googlemock/src/gmock-internal-utils.cc",
        61,
        c"Condition names.size() == values.size() failed. "
    );
    if values.empty() {
        *ret.m() = string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>));
        return;
    }
    let build_one = move |ret: Ptr<string>, i: usize| {
        rt::scoped!(string, t = string::with_value(*names.index(i), rt::zeroed!(allocator<i8>)));
        rt::object!(string, t_2 = add_string(t.p(), c": ".p()));
        add_string_string_copy(ret, t_2, values.index(i));
    };
    {
        rt::temp!(t, string);
        build_one(t.p(), 0);
        add_str(ret, c"(".p(), t.live());
    }
    let _result = rt::guard(ret);
    let mut i: usize = 1;
    while i < values.size() {
        {
            ret.add_assign_2(c", ".p());
            rt::temp!(t, string);
            ret.add_assign({
                build_one(t.p(), i);
                t.live()
            });
        }
        i += 1;
    }
    ret.add_assign_2(c")".p());
    core::mem::forget(_result);
}

pub unsafe fn convert_identifier_name_to_words(ret: Ptr<string>, id_name: Ptr<i8>) {
    *ret.m() = string::new();
    let _result = rt::guard(ret);
    let mut prev_char: i8 = 0;
    let mut p = id_name;
    while *p != 0 {
        // We don't care about the current locale as the input is
        // guaranteed to be a valid C++ identifier name.
        let starts_new_word =
            is_upper(*p) || (!is_alpha(prev_char) && is_lower(*p)) || (!is_digit(prev_char) && is_digit(*p));
        if is_al_num(*p) {
            if starts_new_word && !ret.empty() {
                ret.add_assign_i8(b' ' as i8);
            }
            ret.add_assign_i8(to_lower(*p));
        }
        prev_char = *p;
        p = p.add(1);
    }
    core::mem::forget(_result);
}

/// This class reports Google Mock failures as Google Test failures.  A
/// user can define another class in a similar fashion if they intend to
/// use Google Mock with a testing framework other than Google Test.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GoogleTestFailureReporter {
    pub base: FailureReporterInterface,
}

rt::derives!(GoogleTestFailureReporter, base: FailureReporterInterface);

impl GoogleTestFailureReporter {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: FailureReporterInterface::new() };
        this.vptr = Ptr::new(rt::table!(GOOGLE_TEST_FAILURE_REPORTER_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { FailureReporterInterface::destroy(self); }

    #[inline]
    pub unsafe fn report_failure(&self, type_: FailureType, file: Ptr<i8>, line: i32, message: Ptr<string>) {
        {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    if matches!(type_, FailureType::Fatal) {
                        TestPartResultType::FatalFailure
                    } else {
                        TestPartResultType::NonFatalFailure
                    },
                    file,
                    line,
                    message.c_str()
                )
            );
            t_2.assign(t);
        }
        if matches!(type_, FailureType::Fatal) {
            abort();
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GoogleTestFailureReporterVtable {
    pub destroy: unsafe fn(*mut GoogleTestFailureReporter),
    pub delete: unsafe fn(*mut GoogleTestFailureReporter),
    pub report_failure: unsafe fn(*mut GoogleTestFailureReporter, u32, *const i8, i32, *const string),
}

pub static GOOGLE_TEST_FAILURE_REPORTER_VTABLE: rt::Const<(rt::VTable<GoogleTestFailureReporterVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: GoogleTestFailureReporterVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            report_failure: |p0, p1, p2, p3, p4| unsafe {
                (*p0).report_failure(FailureType::from_raw(p1), Ptr::new(p2), p3, Ptr::new(p4))
            },
        },
    },));

pub unsafe fn get_failure_reporter() -> Ptr<FailureReporterInterface> {
    // Points to the global failure reporter used by Google Mock.  gcc
    // guarantees that the following use of failure_reporter is
    // thread-safe.  We may need to add additional synchronization to
    // protect failure_reporter if we port Google Mock to other
    // compilers.
    if FAILURE_REPORTER_GUARD.begin() {
        *FAILURE_REPORTER.start().m() = rt::new_at(
            rt::operator_new(size_of::<GoogleTestFailureReporter>()).cast::<GoogleTestFailureReporter>(),
            GoogleTestFailureReporter::new(),
        )
        .cast();
        FAILURE_REPORTER_GUARD.end();
    }
    *FAILURE_REPORTER.p()
}

/// Points to the global failure reporter used by Google Mock.  gcc
/// guarantees that the following use of failure_reporter is
/// thread-safe.  We may need to add additional synchronization to
/// protect failure_reporter if we port Google Mock to other
/// compilers.
pub static FAILURE_REPORTER: rt::Late<Ptr<FailureReporterInterface>> = rt::Late::zeroed();

pub static FAILURE_REPORTER_GUARD: rt::StaticGuard = rt::StaticGuard::new();

/// Protects global resources (stdout in particular) used by Log().
pub static G_LOG_MUTEX: rt::Global<MutexBase> = rt::Global::zeroed();

pub unsafe fn log_is_visible(severity: LogSeverity) -> bool {
    if eq_str(FLAGS_GMOCK_VERBOSE.p(), INFO_VERBOSITY.p().cast()) {
        // Always show the log if --gmock_verbose=info.
        true
    } else if eq_str(FLAGS_GMOCK_VERBOSE.p(), ERROR_VERBOSITY.p().cast()) {
        // Always hide it if --gmock_verbose=error.
        false
    } else {
        // If --gmock_verbose is neither "info" nor "error", we treat it
        // as "warning" (its default value).
        matches!(severity, LogSeverity::Warning)
    }
}

pub unsafe fn log(severity: LogSeverity, message: Ptr<string>, stack_frames_to_skip: i32) {
    if !log_is_visible(severity) {
        return;
    }
    // Ensures that logs from different threads don't interleave.
    rt::object!(l = GTestMutexLock::construct(G_LOG_MUTEX.p()));
    if matches!(severity, LogSeverity::Warning) {
        // Prints a GMOCK WARNING marker to make the warnings easily searchable.
        print_str(cout.p(), c"\nGMOCK WARNING:".p());
    }
    // Pre-pends a new-line to message if it doesn't start with one.
    if message.empty() || *message.index(0) as u8 != b'\n' {
        print_str(cout.p(), c"\n".p());
    }
    print_string(cout.p(), message);
    if stack_frames_to_skip >= 0 {
        // In opt mode, we have to be conservative and skip no stack frame.
        let actual_to_skip: i32 = 0;
        // Appends a new-line to message if it doesn't end with one.
        if !message.empty() && *message.rbegin().deref() as u8 != b'\n' {
            print_str(cout.p(), c"\n".p());
        }
        let a = print_str(cout.p(), c"Stack trace:\n".p());
        rt::object!(string, t = get_current_os_stack_trace_except_top(actual_to_skip));
        print_string(a, t);
    }
    cout.p().shl(Some(flush_plain));
}

impl WithoutMatchers {
    pub unsafe fn get() -> Self { rt::zeroed!(Self) }
}

pub unsafe fn illegal_do_default(file: Ptr<i8>, line: i32) {
    assert_(false, file, line, Ptr::to(&mut rt::scoped(string::with_value(c"You are using DoDefault() inside a composite action like DoAll() or WithArgs().  This is not supported for technical reasons.  Please instead spell out the default action, or assign the default action to an Action variable and use the variable in various places.".p(), rt::zeroed!(allocator<i8>))).0));
}

pub static UN_BASE64: rt::Const<array<i8, 256>> = rt::Const::new(array::<i8, 256> { __elems: rt::chars(b"AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA>A>A?456789:;<=AAAAAAA\0\x01\x02\x03\x04\x05\x06\x07\x08\t\n\x0b\x0c\r\x0e\x0f\x10\x11\x12\x13\x14\x15\x16\x17\x18\x19AAAA?A\x1a\x1b\x1c\x1d\x1e\x1f !\"#$%&'()*+,-./0123AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA") });

pub unsafe fn base64_unescape(encoded: Ptr<string>, decoded: Ptr<string>) -> bool {
    decoded.clear();
    let encoded_len = encoded.size();
    decoded.reserve(3 * (encoded_len / 4) + encoded_len % 4);
    let mut bit_pos: i32 = 0;
    let mut dst: i8 = 0;
    let begin = encoded.begin();
    let end = encoded.end();
    while !eq_wrap_iter(begin, end) {
        'next: {
            let src = *begin.deref() as i32;
            if isspace(src) != 0 || src == b'=' as i32 {
                break 'next;
            }
            let src_bin = *UN_BASE64.p().index(src as usize);
            if src_bin >= 64 {
                decoded.clear();
                return false;
            }
            if bit_pos == 0 {
                dst |= src_bin << 2;
                bit_pos = 6;
            } else {
                dst |= (src_bin as i32).wrapping_shr(bit_pos.wrapping_sub(2) as u32) as i8;
                decoded.push_back(dst);
                dst = (src_bin as i32).wrapping_shl(10i32.wrapping_sub(bit_pos) as u32) as i8;
                bit_pos = bit_pos.wrapping_add(6) % 8;
            }
        }
        begin.inc();
    }
    true
}
