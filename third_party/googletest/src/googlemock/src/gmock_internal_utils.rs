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

use crate::imports::cout;
use crate::lib::array::array;
use crate::lib::ctype::isspace;
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter_wrap_iter};
use crate::lib::memory::allocator;
use crate::lib::ostream::{basic_ostream, flush, print_str, print_string};
use crate::lib::string::{add_move, add_move_str, add_str_move, basic_string, eq_str};
use crate::lib::vector::{VectorStrAllocator, VectorStringAllocator};
use crate::third_party::googletest::src::googlemock::include::gmock::internal::gmock_internal_utils::{
    ERROR_VERBOSITY, FailureReporterInterface, FailureType, INFO_VERBOSITY, LogSeverity, WithoutMatchers, assert_,
};
use crate::third_party::googletest::src::googlemock::src::gmock::FLAGS_GMOCK_VERBOSE;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_port::{
    GTestLog, GTestLogSeverity, GTestMutexLock, MutexBase, abort, is_al_num, is_alpha, is_digit, is_lower, is_upper,
    to_lower,
};
use crate::third_party::googletest::src::googletest::src::gtest::{get_current_os_stack_trace_except_top, is_true};

pub unsafe fn join_as_key_value_tuple(
    ret: *mut basic_string<i8>,
    names: *const VectorStrAllocator,
    values: *const VectorStringAllocator,
) {
    if !is_true(VectorStrAllocator::size(names) == VectorStringAllocator::size(values)) {
        {
            rt::temp!(t, GTestLog);
            GTestLog::construct(
                t.p(),
                GTestLogSeverity::GTEST_FATAL,
                c"../../third_party/googletest/src/googlemock/src/gmock-internal-utils.cc".as_ptr(),
                61,
            );
            print_str(GTestLog::get_stream(t.live()), c"Condition names.size() == values.size() failed. ".as_ptr());
        }
    }
    if VectorStringAllocator::empty(values) {
        <basic_string<i8>>::construct_with_s(ret, rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
        return;
    }
    let build_one = JoinAsKeyValueTupleClosure { names, values };
    {
        rt::temp!(t, basic_string<i8>);
        add_str_move(ret, c"(".as_ptr(), {
            JoinAsKeyValueTupleClosure::call(t.p(), &raw const build_one, 0);
            t.live()
        });
    }
    let _result = rt::guard(ret);
    let mut i: usize = 1;
    while i < VectorStringAllocator::size(values) {
        <basic_string<i8>>::add_assign_2(ret, c", ".as_ptr());
        {
            rt::temp!(t, basic_string<i8>);
            JoinAsKeyValueTupleClosure::call(t.p(), &raw const build_one, i);
            <basic_string<i8>>::add_assign(ret, t.live());
        }
        i += 1;
    }
    <basic_string<i8>>::add_assign_2(ret, c")".as_ptr());
    core::mem::forget(_result);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JoinAsKeyValueTupleClosure {
    pub names: *const VectorStrAllocator,
    pub values: *const VectorStringAllocator,
}

impl JoinAsKeyValueTupleClosure {
    #[inline]
    pub unsafe fn call(ret: *mut basic_string<i8>, this: *const Self, i: usize) {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            add_move_str(
                t_2.p(),
                {
                    <basic_string<i8>>::construct_with_s(
                        t.p(),
                        *VectorStrAllocator::index_const((*this).names, i),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                },
                c": ".as_ptr(),
            );
            add_move(ret, t_2.live(), VectorStringAllocator::index_const((*this).values, i));
        }
    }
}

pub unsafe fn convert_identifier_name_to_words(ret: *mut basic_string<i8>, id_name: *const i8) {
    <basic_string<i8>>::construct(ret);
    let _result = rt::guard(ret);
    let mut prev_char: i8 = 0;
    let mut p = id_name;
    while *p != 0 {
        // We don't care about the current locale as the input is
        // guaranteed to be a valid C++ identifier name.
        let starts_new_word =
            is_upper(*p) || (!is_alpha(prev_char) && is_lower(*p)) || (!is_digit(prev_char) && is_digit(*p));
        if is_al_num(*p) {
            if starts_new_word && !<basic_string<i8>>::empty(ret) {
                <basic_string<i8>>::add_assign_i8(ret, b' ' as i8);
            }
            <basic_string<i8>>::add_assign_i8(ret, to_lower(*p));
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

impl GoogleTestFailureReporter {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: FailureReporterInterface::new() };
        this.base.vptr = &raw const GOOGLE_TEST_FAILURE_REPORTER_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FailureReporterInterface::destroy(this as *mut FailureReporterInterface); }

    #[inline]
    pub unsafe fn report_failure(
        this: *mut Self,
        type_: FailureType,
        file: *const i8,
        line: i32,
        message: *const basic_string<i8>,
    ) {
        {
            rt::temp!(t, Message);
            rt::temp!(t_2, AssertHelper);
            Message::construct(t.p());
            let a = t.live() as *const Message;
            AssertHelper::construct(
                t_2.p(),
                if matches!(type_, FailureType::Fatal) {
                    TestPartResultType::FatalFailure
                } else {
                    TestPartResultType::NonFatalFailure
                },
                file,
                line,
                <basic_string<i8>>::c_str(message),
            );
            AssertHelper::assign(t_2.live(), a);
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
    pub report_failure: unsafe fn(*mut GoogleTestFailureReporter, u32, *const i8, i32, *const basic_string<i8>),
}

pub static GOOGLE_TEST_FAILURE_REPORTER_VTABLE: rt::Const<(rt::VTable<GoogleTestFailureReporterVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: GoogleTestFailureReporterVtable {
            destroy: GoogleTestFailureReporter::destroy,
            delete: |p0| unsafe {
                GoogleTestFailureReporter::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            report_failure: |p0, p1, p2, p3, p4| unsafe {
                GoogleTestFailureReporter::report_failure(p0, FailureType::failure_type(p1), p2, p3, p4)
            },
        },
    },));

pub unsafe fn get_failure_reporter() -> *mut FailureReporterInterface {
    // Points to the global failure reporter used by Google Mock.  gcc
    // guarantees that the following use of failure_reporter is
    // thread-safe.  We may need to add additional synchronization to
    // protect failure_reporter if we port Google Mock to other
    // compilers.
    if FAILURE_REPORTER_GUARD.begin() {
        *FAILURE_REPORTER.start() = rt::new_at(
            rt::operator_new(size_of::<GoogleTestFailureReporter>()) as *mut GoogleTestFailureReporter,
            GoogleTestFailureReporter::new(),
        ) as *mut FailureReporterInterface;
        FAILURE_REPORTER_GUARD.end();
    }
    *FAILURE_REPORTER.p()
}

/// Points to the global failure reporter used by Google Mock.  gcc
/// guarantees that the following use of failure_reporter is
/// thread-safe.  We may need to add additional synchronization to
/// protect failure_reporter if we port Google Mock to other
/// compilers.
pub static FAILURE_REPORTER: rt::Late<*mut FailureReporterInterface> = rt::Late::zeroed();

pub static FAILURE_REPORTER_GUARD: rt::StaticGuard = rt::StaticGuard::new();

/// Protects global resources (stdout in particular) used by Log().
pub static G_LOG_MUTEX: rt::Global<MutexBase> = rt::Global::zeroed();

pub unsafe fn log_is_visible(severity: LogSeverity) -> bool {
    if eq_str(FLAGS_GMOCK_VERBOSE.p(), INFO_VERBOSITY.p() as *const i8) {
        // Always show the log if --gmock_verbose=info.
        true
    } else if eq_str(FLAGS_GMOCK_VERBOSE.p(), ERROR_VERBOSITY.p() as *const i8) {
        // Always hide it if --gmock_verbose=error.
        false
    } else {
        // If --gmock_verbose is neither "info" nor "error", we treat it
        // as "warning" (its default value).
        matches!(severity, LogSeverity::Warning)
    }
}

pub unsafe fn log(severity: LogSeverity, message: *const basic_string<i8>, stack_frames_to_skip: i32) {
    if !log_is_visible(severity) {
        return;
    }
    // Ensures that logs from different threads don't interleave.
    rt::object!(l = GTestMutexLock::construct(G_LOG_MUTEX.p()));
    if matches!(severity, LogSeverity::Warning) {
        // Prints a GMOCK WARNING marker to make the warnings easily searchable.
        print_str(cout.p(), c"\nGMOCK WARNING:".as_ptr());
    }
    // Pre-pends a new-line to message if it doesn't start with one.
    if <basic_string<i8>>::empty(message) || *<basic_string<i8>>::index(message, 0) as u8 != b'\n' {
        print_str(cout.p(), c"\n".as_ptr());
    }
    print_string(cout.p(), message);
    if stack_frames_to_skip >= 0 {
        // In opt mode, we have to be conservative and skip no stack frame.
        let actual_to_skip: i32 = 0;
        // Appends a new-line to message if it doesn't end with one.
        if !<basic_string<i8>>::empty(message) && *<basic_string<i8>>::rbegin_const(message).deref_4() as u8 != b'\n' {
            print_str(cout.p(), c"\n".as_ptr());
        }
        {
            rt::temp!(t, basic_string<i8>);
            print_string(print_str(cout.p(), c"Stack trace:\n".as_ptr()), {
                get_current_os_stack_trace_except_top(t.p(), actual_to_skip);
                t.live()
            });
        }
    }
    basic_ostream::shl(cout.p(), Some(flush));
}

impl WithoutMatchers {
    pub unsafe fn get() -> Self { rt::zeroed!(Self) }
}

pub unsafe fn illegal_do_default(file: *const i8, line: i32) {
    {
        rt::temp!(t, basic_string<i8>);
        <basic_string<i8>>::construct_with_s(t.p(), c"You are using DoDefault() inside a composite action like DoAll() or WithArgs().  This is not supported for technical reasons.  Please instead spell out the default action, or assign the default action to an Action variable and use the variable in various places.".as_ptr(), rt::zeroed!(allocator<i8>));
        assert_(false, file, line, t.live());
    }
}

pub static UN_BASE64: rt::Const<array<i8, 256>> = rt::Const::new(array::<i8, 256> { __elems: rt::chars(b"AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA>A>A?456789:;<=AAAAAAA\0\x01\x02\x03\x04\x05\x06\x07\x08\t\n\x0b\x0c\r\x0e\x0f\x10\x11\x12\x13\x14\x15\x16\x17\x18\x19AAAA?A\x1a\x1b\x1c\x1d\x1e\x1f !\"#$%&'()*+,-./0123AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA") });

pub unsafe fn base64_unescape(encoded: *const basic_string<i8>, decoded: *mut basic_string<i8>) -> bool {
    <basic_string<i8>>::clear(decoded);
    let encoded_len = <basic_string<i8>>::size(encoded);
    <basic_string<i8>>::reserve(decoded, 3 * (encoded_len / 4) + encoded_len % 4);
    let mut bit_pos: i32 = 0;
    let mut dst: i8 = 0;
    let mut begin = <basic_string<i8>>::begin_const(encoded);
    let end = <basic_string<i8>>::end_const(encoded);
    while !eq_wrap_iter_wrap_iter::<i8>(begin, end) {
        'next: {
            let src = *begin.deref() as i32;
            if isspace(src) != 0 || src == b'=' as i32 {
                break 'next;
            }
            let src_bin = *array::<i8, 256>::index_const(UN_BASE64.p(), src as usize);
            if src_bin >= 64 {
                <basic_string<i8>>::clear(decoded);
                return false;
            }
            if bit_pos == 0 {
                dst |= src_bin << 2;
                bit_pos = 6;
            } else {
                dst |= (src_bin as i32).wrapping_shr(bit_pos.wrapping_sub(2) as u32) as i8;
                <basic_string<i8>>::push_back(decoded, dst);
                dst = (src_bin as i32).wrapping_shl(10i32.wrapping_sub(bit_pos) as u32) as i8;
                bit_pos = bit_pos.wrapping_add(6) % 8;
            }
        }
        __wrap_iter::<*const i8>::inc(&raw mut begin);
    }
    true
}
