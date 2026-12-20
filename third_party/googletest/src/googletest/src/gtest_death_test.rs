// Copyright 2005, Google Inc.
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
// From third_party/googletest/src/googletest/src/gtest-death-test.cc

use crate::copies::lib::__ostream::basic_ostream::{
    op_shl_char_traits_i8_i8_ptr, op_shl_i8_char_traits_i8_allocator_i8, ostream,
};
use crate::imports::{
    _Exit, __errno_location, chdir, clone, close, execv, fcntl_c695b, fflush, fork, fputc, getpagesize, mmap, munmap,
    pipe, sigemptyset, stderr, waitpid,
};
use crate::lib::__functional::operations::__Cr_less_755af;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__vector::vector::{vector_i8_ptr, vector_string};
use crate::lib::sstream::ostringstream;
use crate::lib::string::{
    basic_string, op_add_i8_char_traits_i8_allocator_i8, op_add_i8_char_traits_i8_allocator_i8_3740,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734, op_eq_i8_char_traits_i8_allocator_i8,
};
use crate::lib::x86_64_linux_gnu::bits::sigaction::sigaction;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    TestEventListeners, TestInfo, TestResult, UnitTest,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_death_test::{ExitedWithCode, KilledBySignal};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::{
    MatcherBase_string_ref, Matcher_string_ref,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::{Message, StreamableToString_i32};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_death_test_internal::{
    DeathTest, DeathTest_AbortReason, DeathTest_TestRole, DeathTest_VTABLE, DefaultDeathTestFactory,
    InternalRunDeathTestFlag,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::AlwaysFalse;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_port::{
    Abort, Close, FDOpen, FlushInfoLog, GTEST_FATAL, GTEST_WARNING, GTestLog, Read, StrError, Write,
};
use crate::third_party::googletest::src::googletest::src::gtest::{IsTrue, SplitString};
use crate::third_party::googletest::src::googletest::src::gtest_internal::{
    GetUnitTestImpl, ParseNaturalNumber_i32, UnitTestImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest_port::{
    BoolFromGTestEnv, CaptureStderr, GetCapturedStderr, GetInjectableArgvs, GetThreadCount, StringFromGTestEnv,
};

//
// This file implements death tests.

// Constants.

/// The default death test style.
///
/// This is defined in internal/gtest-port.h as "fast", but can be overridden by
/// a definition in internal/custom/gtest-port.h. The recommended value, which is
/// used internally at Google, is "threadsafe".
pub static kDefaultDeathTestStyle: rt::Const<[i8; 5]> = rt::Const::new(rt::chars(b"fast"));

pub static FLAGS_gtest_death_test_style: rt::Global<basic_string<i8>> = rt::Global::zeroed();

pub unsafe fn start_FLAGS_gtest_death_test_style() {
    <basic_string<i8>>::ctor_0(
        FLAGS_gtest_death_test_style.p(),
        StringFromGTestEnv(c"death_test_style".as_ptr(), kDefaultDeathTestStyle.p() as *const i8),
        rt::zeroed!(allocator<i8>),
    );
    rt::at_exit!(FLAGS_gtest_death_test_style.p());
}

pub static FLAGS_gtest_death_test_use_fork: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_FLAGS_gtest_death_test_use_fork() {
    *FLAGS_gtest_death_test_use_fork.p() = BoolFromGTestEnv(c"death_test_use_fork".as_ptr(), false);
}

pub static FLAGS_gtest_internal_run_death_test: rt::Global<basic_string<i8>> = rt::Global::zeroed();

pub unsafe fn start_FLAGS_gtest_internal_run_death_test() {
    rt::at_exit!(FLAGS_gtest_internal_run_death_test.p());
}

// Valid only for fast death tests. Indicates the code is running in the
// child process of a fast style death test.

pub static g_in_fast_death_test_child: rt::Global<bool> = rt::Global::new(false);

/// Returns a Boolean value indicating whether the caller is currently
/// executing in the context of the death test child process.  Tools such as
/// Valgrind heap checkers may need this to modify their behavior in death
/// tests.  IMPORTANT: This is an internal utility.  Using it may break the
/// implementation of death tests.  User code MUST NOT use it.
pub unsafe fn InDeathTestChild() -> bool {
    if op_eq_i8_char_traits_i8_allocator_i8(FLAGS_gtest_death_test_style.p(), c"threadsafe".as_ptr()) {
        !<basic_string<i8>>::__Cr_empty_const_672c8(FLAGS_gtest_internal_run_death_test.p())
    } else {
        *g_in_fast_death_test_child.p()
    }
}

impl ExitedWithCode {
    /// ExitedWithCode constructor.
    pub unsafe fn ctor(this: *mut Self, exit_code: i32) { (*this).exit_code_ = exit_code; }

    /// ExitedWithCode function-call operator.
    pub unsafe fn call(this: *const Self, exit_status: i32) -> bool {
        (exit_status & 0x7f) == 0 && (exit_status & 0xff00) >> 8 == (*this).exit_code_
    }
}

impl KilledBySignal {
    /// KilledBySignal constructor.
    pub unsafe fn ctor(this: *mut Self, signum: i32) { (*this).signum_ = signum; }

    /// KilledBySignal function-call operator.
    pub unsafe fn call(this: *const Self, exit_status: i32) -> bool {
        (exit_status & 0x7f).wrapping_add(1) as i8 as i32 >> 1 > 0 && (exit_status & 0x7f) == (*this).signum_
    }
}

// Utilities needed for death tests.

/// Generates a textual description of a given exit code, in the format
/// specified by wait(2).
pub unsafe fn ExitSummary(ret: *mut basic_string<i8>, exit_code: i32) {
    rt::local!(m, Message);
    Message::ctor(m);
    let _m = rt::guard(m);
    if (exit_code & 0x7f) == 0 {
        Message::op_shl_i32(
            Message::op_shl_i8_array_ref::<25>(m, c"Exited with exit status ".as_ptr() as *const [i8; 25]),
            (exit_code & 0xff00) >> 8,
        );
    } else if (exit_code & 0x7f).wrapping_add(1) as i8 as i32 >> 1 > 0 {
        Message::op_shl_i32(
            Message::op_shl_i8_array_ref::<22>(m, c"Terminated by signal ".as_ptr() as *const [i8; 22]),
            exit_code & 0x7f,
        );
    }
    if (exit_code & 0x80) != 0 {
        Message::op_shl_i8_array_ref::<15>(m, c" (core dumped)".as_ptr() as *const [i8; 15]);
    }
    Message::GetString(ret, m);
}

/// Returns true if exit_status describes a process that was terminated
/// by a signal, or exited normally with a nonzero exit code.
pub unsafe fn ExitedUnsuccessfully(exit_status: i32) -> bool {
    let mut t_1 = rt::room!(ExitedWithCode);
    ExitedWithCode::ctor(&raw mut t_1, 0);
    !ExitedWithCode::call(&raw mut t_1, exit_status)
}

/// Generates a textual failure message when a death test finds more than
/// one thread running, or cannot determine the number of threads, prior
/// to executing the given statement.  It is the responsibility of the
/// caller not to pass a thread_count of 1.
pub unsafe fn DeathTestThreadWarning(ret: *mut basic_string<i8>, thread_count: usize) {
    rt::local!(msg, Message);
    Message::ctor(msg);
    let _msg = rt::guard(msg);
    Message::op_shl_i8_array_ref::<2>(
        Message::op_shl_i8_array_ref::<12>(
            Message::op_shl_i8_array_ref::<40>(
                Message::op_shl_i8_array_ref::<53>(
                    msg,
                    c"Death tests use fork(), which is unsafe particularly".as_ptr() as *const [i8; 53],
                ),
                c" in a threaded context. For this test, ".as_ptr() as *const [i8; 40],
            ),
            c"Google Test".as_ptr() as *const [i8; 12],
        ),
        c" ".as_ptr() as *const [i8; 2],
    );
    if thread_count == 0 {
        Message::op_shl_i8_array_ref::<39>(msg, c"couldn't detect the number of threads.".as_ptr() as *const [i8; 39]);
    } else {
        Message::op_shl_i8_array_ref::<10>(
            Message::op_shl_usize(
                Message::op_shl_i8_array_ref::<10>(msg, c"detected ".as_ptr() as *const [i8; 10]),
                thread_count,
            ),
            c" threads.".as_ptr() as *const [i8; 10],
        );
    }
    Message::op_shl_i8_array_ref::<62>(
        Message::op_shl_i8_array_ref::<61>(
            Message::op_shl_i8_array_ref::<93>(
                msg,
                c" See https://github.com/google/googletest/blob/main/docs/advanced.md#death-tests-and-threads".as_ptr()
                    as *const [i8; 93],
            ),
            c" for more explanation and suggested solutions, especially if".as_ptr() as *const [i8; 61],
        ),
        c" this is the last message you see before your test times out.".as_ptr() as *const [i8; 62],
    );
    Message::GetString(ret, msg);
}

/// Flag characters for reporting a death test that did not die.
pub const kDeathTestLived: i8 = b'L' as i8;

pub const kDeathTestReturned: i8 = b'R' as i8;

pub const kDeathTestThrew: i8 = b'T' as i8;

pub const kDeathTestInternalError: i8 = b'I' as i8;

/// An enumeration describing all of the possible ways that a death test can
/// conclude.  DIED means that the process died while executing the test
/// code; LIVED means that process lived beyond the end of the test code;
/// RETURNED means that the test statement attempted to execute a return
/// statement, which is not allowed; THREW means that the test statement
/// returned control by throwing an exception.  IN_PROGRESS means the test
/// has not yet concluded.
pub type DeathTestOutcome = u32;
pub const IN_PROGRESS: DeathTestOutcome = 0;
pub const DIED: DeathTestOutcome = 1;
pub const LIVED: DeathTestOutcome = 2;
pub const RETURNED: DeathTestOutcome = 3;
pub const THREW: DeathTestOutcome = 4;

pub unsafe fn DeathTestAbort(message: *const basic_string<i8>) -> ! {
    // On a POSIX system, this function may be called from a threadsafe-style
    // death test child process, which operates on a very small stack.  Use
    // the heap for any additional non-minuscule memory requirements.
    let flag = UnitTestImpl::internal_run_death_test_flag(GetUnitTestImpl());
    if !flag.is_null() {
        let parent = FDOpen(InternalRunDeathTestFlag::write_fd(flag), c"w".as_ptr());
        fputc(kDeathTestInternalError as i32, parent);
        rt::fprintf(parent, c"%s".as_ptr(), rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(message)));
        fflush(parent);
        _Exit(1)
    } else {
        rt::fprintf(*stderr.p(), c"%s".as_ptr(), rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(message)));
        fflush(*stderr.p());
        Abort()
    }
}

/// Returns the message describing the last system error in errno.
pub unsafe fn GetLastErrnoDescription(ret: *mut basic_string<i8>) {
    <basic_string<i8>>::ctor_0(
        ret,
        if *__errno_location() == 0 { rt::EMPTY.as_ptr() } else { StrError(*__errno_location()) },
        rt::zeroed!(allocator<i8>),
    );
}

/// This is called from a death test parent process to read a failure
/// message from the death test child process and log it with the FATAL
/// severity. On Windows, the message is read from a pipe handle. On other
/// platforms, it is read from a file descriptor.
pub unsafe fn FailFromInternalError(fd: i32) {
    rt::local!(error, Message);
    Message::ctor(error);
    let _error = rt::guard(error);
    rt::local!(buffer, [i8; 256]);
    let mut num_read: i32 = 0;
    loop {
        while {
            num_read = Read(fd, buffer as *mut rt::c_void, 255);
            num_read
        } > 0
        {
            *(buffer as *mut i8).offset(num_read as isize) = 0;
            Message::op_shl_i8_array_ref::<256>(error, buffer);
        }
        if !(num_read == -1 && *__errno_location() == 4) {
            break;
        }
    }
    if num_read == 0 {
        {
            rt::temp!(t_1, GTestLog);
            rt::temp!(t_2, basic_string<i8>);
            GTestLog::ctor(
                t_1.p(),
                GTEST_FATAL,
                c"../../third_party/googletest/src/googletest/src/gtest-death-test.cc".as_ptr(),
                367,
            );
            op_shl_i8_char_traits_i8_allocator_i8(GTestLog::GetStream(t_1.live()), {
                Message::GetString(t_2.p(), error);
                t_2.live()
            });
        }
    } else {
        let last_error = *__errno_location();
        {
            rt::temp!(t_3, GTestLog);
            rt::temp!(t_4, basic_string<i8>);
            GTestLog::ctor(
                t_3.p(),
                GTEST_FATAL,
                c"../../third_party/googletest/src/googletest/src/gtest-death-test.cc".as_ptr(),
                370,
            );
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_i32(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8_allocator_i8(
                            op_shl_char_traits_i8_i8_ptr(
                                GTestLog::GetStream(t_3.live()),
                                c"Error while reading death test internal: ".as_ptr(),
                            ),
                            {
                                GetLastErrnoDescription(t_4.p());
                                t_4.live()
                            },
                        ),
                        c" [".as_ptr(),
                    ),
                    last_error,
                ),
                c"]".as_ptr(),
            );
        }
    }
}

impl DeathTest {
    /// Death test constructor.  Increments the running death test count
    /// for the current test.
    pub unsafe fn ctor(this: *mut Self) {
        (*this).vptr = &raw const DeathTest_VTABLE.0.0.slots as *const rt::Table;
        let info = UnitTestImpl::current_test_info(GetUnitTestImpl());
        if info.is_null() {
            {
                rt::temp!(t_1, basic_string<i8>);
                <basic_string<i8>>::ctor_0(
                    t_1.p(),
                    c"Cannot run a death test outside of a TEST or TEST_F construct".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                DeathTestAbort(t_1.live())
            }
        }
    }

    /// Create returns false if there was an error determining the
    /// appropriate action to take for the current death test; for example,
    /// if the gtest_death_test_style flag is set to an invalid value.
    /// The LastMessage method will return a more detailed message in that
    /// case.  Otherwise, the DeathTest pointer pointed to by the "test"
    /// argument is set.  If the death test should be skipped, the pointer
    /// is set to NULL; otherwise, it is set to the address of a new concrete
    /// DeathTest object that controls the execution of the current test.
    /// Creates and returns a death test by dispatching to the current
    /// death test factory.
    pub unsafe fn Create(
        statement: *const i8,
        matcher: *mut Matcher_string_ref,
        file: *const i8,
        line: i32,
        test: *mut *mut Self,
    ) -> bool {
        let this_1 = UnitTestImpl::death_test_factory(GetUnitTestImpl());
        DefaultDeathTestFactory::Create(
            this_1 as *mut DefaultDeathTestFactory,
            statement,
            &mut rt::scoped(Matcher_string_ref::testing_new_Matcher_string_ref_ref_f8801(matcher)).0,
            file,
            line,
            test,
        )
    }

    /// Returns a human-readable outcome message regarding the outcome of
    /// the last death test.
    pub unsafe fn LastMessage() -> *const i8 {
        <basic_string<i8>>::__Cr_c_str_const_e0295(DeathTest_last_death_test_message_.p())
    }

    pub unsafe fn set_last_death_test_message(message: *const basic_string<i8>) {
        <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(DeathTest_last_death_test_message_.p(), message);
    }
}

pub static DeathTest_last_death_test_message_: rt::Global<basic_string<i8>> = rt::Global::zeroed();

pub unsafe fn start_DeathTest_last_death_test_message_() {
    rt::at_exit!(DeathTest_last_death_test_message_.p());
}

/// Provides cross platform implementation for some death functionality.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeathTestImpl {
    pub base: DeathTest,
    /// The textual content of the code this object is testing.  This class
    /// doesn't own this string and should not attempt to delete it.
    pub statement_: *const i8,
    /// A matcher that's expected to match the stderr output by the child process.
    pub matcher_: Matcher_string_ref,
    /// True if the death test child process has been successfully spawned.
    pub spawned_: bool,
    /// The exit status of the child process.
    pub status_: i32,
    /// How the death test concluded.
    pub outcome_: DeathTestOutcome,
    /// Descriptor to the read end of the pipe to the child process.  It is
    /// always -1 in the child process.  The child keeps its write end of the
    /// pipe in write_fd_.
    pub read_fd_: i32,
    /// Descriptor to the child's write end of the pipe to the parent process.
    /// It is always -1 in the parent process.  The parent keeps its end of the
    /// pipe in read_fd_.
    pub write_fd_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeathTestImpl_vtable {
    pub destroy: unsafe fn(*mut DeathTestImpl),
    pub delete: unsafe fn(*mut DeathTestImpl),
    pub AssumeRole: unsafe fn(*mut DeathTestImpl) -> DeathTest_TestRole,
    pub Wait: unsafe fn(*mut DeathTestImpl) -> i32,
    pub Passed: unsafe fn(*mut DeathTestImpl, bool) -> bool,
    pub Abort: unsafe fn(*mut DeathTestImpl, DeathTest_AbortReason),
    pub GetErrorLogs: unsafe fn(*mut basic_string<i8>, *mut DeathTestImpl),
}

pub static DeathTestImpl_VTABLE: rt::Const<(rt::VTable<DeathTestImpl_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeathTestImpl_vtable {
        destroy: DeathTestImpl::dtor,
        delete: |p0| unsafe {
            DeathTestImpl::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        AssumeRole: |p0| rt::pure_virtual(),
        Wait: |p0| rt::pure_virtual(),
        Passed: DeathTestImpl::Passed,
        Abort: DeathTestImpl::Abort,
        GetErrorLogs: DeathTestImpl::GetErrorLogs,
    },
},));

impl DeathTestImpl {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, a_statement: *const i8, matcher: *mut Matcher_string_ref) {
        DeathTest::ctor(this as *mut DeathTest);
        (*this).base.vptr = &raw const DeathTestImpl_VTABLE.0.0.slots as *const rt::Table;
        (*this).statement_ = a_statement;
        (*this).matcher_ = Matcher_string_ref::testing_new_Matcher_string_ref_ref_f8801(matcher);
        (*this).spawned_ = false;
        (*this).status_ = -1;
        (*this).outcome_ = IN_PROGRESS;
        (*this).read_fd_ = -1;
        (*this).write_fd_ = -1;
    }

    /// read_fd_ is expected to be closed and cleared by a derived class.
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const DeathTestImpl_VTABLE.0.0.slots as *const rt::Table;
        loop {
            if !IsTrue((*this).read_fd_ == -1) {
                {
                    rt::temp!(t_6, basic_string<i8>);
                    rt::temp!(t_5, basic_string<i8>);
                    rt::temp!(t_4, basic_string<i8>);
                    let t_8: i32 = 418;
                    rt::temp!(t_7, basic_string<i8>);
                    rt::temp!(t_3, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_1, basic_string<i8>);
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_1.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                t_2.p(),
                                {
                                    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                                        t_3.p(),
                                        {
                                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                                t_4.p(),
                                                {
                                                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(t_5.p(), {
                                        <basic_string<i8>>::ctor_0(t_6.p(), c"CHECK failed: File ".as_ptr(), rt::zeroed!(allocator<i8>));
                                        t_6.live()
                                    }, c"../../third_party/googletest/src/googletest/src/gtest-death-test.cc".as_ptr());
                                                    t_5.live()
                                                },
                                                c", line ".as_ptr(),
                                            );
                                            t_4.live()
                                        },
                                        {
                                            StreamableToString_i32(t_7.p(), &raw const t_8);
                                            t_7.live()
                                        },
                                    );
                                    t_3.live()
                                },
                                c": ".as_ptr(),
                            );
                            t_2.live()
                        },
                        c"read_fd_ == -1".as_ptr(),
                    );
                    DeathTestAbort(t_1.live())
                }
            }
            if !AlwaysFalse() {
                break;
            }
        }
        Matcher_string_ref::dtor(&raw mut (*this).matcher_);
        DeathTest::dtor(this as *mut DeathTest);
    }

    #[inline]
    pub unsafe fn statement(this: *const Self) -> *const i8 { (*this).statement_ }

    #[inline]
    pub unsafe fn spawned(this: *const Self) -> bool { (*this).spawned_ }

    #[inline]
    pub unsafe fn set_spawned(this: *mut Self, is_spawned: bool) { (*this).spawned_ = is_spawned; }

    #[inline]
    pub unsafe fn status(this: *const Self) -> i32 { (*this).status_ }

    #[inline]
    pub unsafe fn set_status(this: *mut Self, a_status: i32) { (*this).status_ = a_status; }

    #[inline]
    pub unsafe fn outcome(this: *const Self) -> DeathTestOutcome { (*this).outcome_ }

    #[inline]
    pub unsafe fn set_outcome(this: *mut Self, an_outcome: DeathTestOutcome) { (*this).outcome_ = an_outcome; }

    #[inline]
    pub unsafe fn read_fd(this: *const Self) -> i32 { (*this).read_fd_ }

    #[inline]
    pub unsafe fn set_read_fd(this: *mut Self, fd: i32) { (*this).read_fd_ = fd; }

    #[inline]
    pub unsafe fn write_fd(this: *const Self) -> i32 { (*this).write_fd_ }

    #[inline]
    pub unsafe fn set_write_fd(this: *mut Self, fd: i32) { (*this).write_fd_ = fd; }

    /// Called in the parent process only. Reads the result code of the death
    /// test child process via a pipe, interprets it to set the outcome_
    /// member, and closes read_fd_.  Outputs diagnostics and terminates in
    /// case of unexpected codes.
    pub unsafe fn ReadAndInterpretStatusByte(this: *mut Self) {
        let mut flag: i8 = 0;
        let mut bytes_read: i32 = 0;
        // The read() here blocks until data is available (signifying the
        // failure of the death test) or until the pipe is closed (signifying
        // its success), so it's okay to call this in the parent before
        // the child process has exited.
        loop {
            bytes_read = Read(Self::read_fd(this), &raw mut flag as *mut rt::c_void, 1);
            if !(bytes_read == -1 && *__errno_location() == 4) {
                break;
            }
        }
        if bytes_read == 0 {
            Self::set_outcome(this, DIED);
        } else if bytes_read == 1 {
            match flag {
                kDeathTestReturned => {
                    Self::set_outcome(this, RETURNED);
                }
                kDeathTestThrew => {
                    Self::set_outcome(this, THREW);
                }
                kDeathTestLived => {
                    Self::set_outcome(this, LIVED);
                }
                kDeathTestInternalError => {
                    FailFromInternalError(Self::read_fd(this)); // Does not return.
                }
                _ => {
                    rt::temp!(t_1, GTestLog);
                    GTestLog::ctor(
                        t_1.p(),
                        GTEST_FATAL,
                        c"../../third_party/googletest/src/googletest/src/gtest-death-test.cc".as_ptr(),
                        499,
                    );
                    op_shl_char_traits_i8_i8_ptr(
                        ostream::op_shl_u32(
                            op_shl_char_traits_i8_i8_ptr(
                                op_shl_char_traits_i8_i8_ptr(
                                    GTestLog::GetStream(t_1.live()),
                                    c"Death test child process reported ".as_ptr(),
                                ),
                                c"unexpected status byte (".as_ptr(),
                            ),
                            flag as u32,
                        ),
                        c")".as_ptr(),
                    );
                }
            }
        } else {
            {
                rt::temp!(t_2, GTestLog);
                rt::temp!(t_3, basic_string<i8>);
                GTestLog::ctor(
                    t_2.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/src/gtest-death-test.cc".as_ptr(),
                    504,
                );
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(
                        GTestLog::GetStream(t_2.live()),
                        c"Read from death test child process failed: ".as_ptr(),
                    ),
                    {
                        GetLastErrnoDescription(t_3.p());
                        t_3.live()
                    },
                );
            }
        }
        loop {
            let mut gtest_retval: i32 = 0;
            loop {
                gtest_retval = Close(Self::read_fd(this));
                if !(gtest_retval == -1 && *__errno_location() == 4) {
                    break;
                }
            }
            if gtest_retval == -1 {
                {
                    rt::temp!(t_10, basic_string<i8>);
                    rt::temp!(t_9, basic_string<i8>);
                    rt::temp!(t_8, basic_string<i8>);
                    let t_12: i32 = 507;
                    rt::temp!(t_11, basic_string<i8>);
                    rt::temp!(t_7, basic_string<i8>);
                    rt::temp!(t_6, basic_string<i8>);
                    rt::temp!(t_5, basic_string<i8>);
                    rt::temp!(t_4, basic_string<i8>);
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_4.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                t_5.p(),
                                {
                                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                        t_6.p(),
                                        {
                                            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                                                t_7.p(),
                                                {
                                                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                                        t_8.p(),
                                                        {
                                                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(t_9.p(), {
                                            <basic_string<i8>>::ctor_0(t_10.p(), c"CHECK failed: File ".as_ptr(), rt::zeroed!(allocator<i8>));
                                            t_10.live()
                                        }, c"../../third_party/googletest/src/googletest/src/gtest-death-test.cc".as_ptr());
                                                            t_9.live()
                                                        },
                                                        c", line ".as_ptr(),
                                                    );
                                                    t_8.live()
                                                },
                                                {
                                                    StreamableToString_i32(t_11.p(), &raw const t_12);
                                                    t_11.live()
                                                },
                                            );
                                            t_7.live()
                                        },
                                        c": ".as_ptr(),
                                    );
                                    t_6.live()
                                },
                                c"posix::Close(read_fd())".as_ptr(),
                            );
                            t_5.live()
                        },
                        c" != -1".as_ptr(),
                    );
                    DeathTestAbort(t_4.live())
                }
            }
            if !AlwaysFalse() {
                break;
            }
        }
        Self::set_read_fd(this, -1);
    }

    /// Returns stderr output from the child process.
    pub unsafe fn GetErrorLogs(ret: *mut basic_string<i8>, this: *mut Self) { GetCapturedStderr(ret); }

    /// Signals that the death test code which should have exited, didn't.
    /// Should be called only in a death test child process.
    /// Writes a status byte to the child's status file descriptor, then
    /// calls _Exit(1).
    pub unsafe fn Abort(this: *mut Self, reason: DeathTest_AbortReason) {
        // The parent process considers the death test to be a failure if
        // it finds any data in our pipe.  So, here we write a single flag byte
        // to the pipe, then exit.
        let status_ch: i8 = if reason == DeathTest::TEST_DID_NOT_DIE {
            kDeathTestLived
        } else if reason == DeathTest::TEST_THREW_EXCEPTION {
            kDeathTestThrew
        } else {
            kDeathTestReturned
        };
        loop {
            let mut gtest_retval: i32 = 0;
            loop {
                gtest_retval = Write(Self::write_fd(this), &raw const status_ch as *const rt::c_void, 1);
                if !(gtest_retval == -1 && *__errno_location() == 4) {
                    break;
                }
            }
            if gtest_retval == -1 {
                {
                    rt::temp!(t_7, basic_string<i8>);
                    rt::temp!(t_6, basic_string<i8>);
                    rt::temp!(t_5, basic_string<i8>);
                    let t_9: i32 = 525;
                    rt::temp!(t_8, basic_string<i8>);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_1, basic_string<i8>);
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_1.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                t_2.p(),
                                {
                                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                        t_3.p(),
                                        {
                                            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                                                t_4.p(),
                                                {
                                                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                                        t_5.p(),
                                                        {
                                                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(t_6.p(), {
                                            <basic_string<i8>>::ctor_0(t_7.p(), c"CHECK failed: File ".as_ptr(), rt::zeroed!(allocator<i8>));
                                            t_7.live()
                                        }, c"../../third_party/googletest/src/googletest/src/gtest-death-test.cc".as_ptr());
                                                            t_6.live()
                                                        },
                                                        c", line ".as_ptr(),
                                                    );
                                                    t_5.live()
                                                },
                                                {
                                                    StreamableToString_i32(t_8.p(), &raw const t_9);
                                                    t_8.live()
                                                },
                                            );
                                            t_4.live()
                                        },
                                        c": ".as_ptr(),
                                    );
                                    t_3.live()
                                },
                                c"posix::Write(write_fd(), &status_ch, 1)".as_ptr(),
                            );
                            t_2.live()
                        },
                        c" != -1".as_ptr(),
                    );
                    DeathTestAbort(t_1.live())
                }
            }
            if !AlwaysFalse() {
                break;
            }
        }
        // We are leaking the descriptor here because on some platforms (i.e.,
        // when built as Windows DLL), destructors of global objects will still
        // run after calling _Exit(). On such systems, write_fd_ will be
        // indirectly closed from the destructor of UnitTestImpl, causing double
        // close if it is also closed here. On debug configurations, double close
        // may assert. As there are no in-process buffers to flush here, we are
        // relying on the OS to close the descriptor after the process terminates
        // when the destructors are not run.
        // Exits w/o any normal exit hooks (we were supposed to crash)
        _Exit(1)
    }
}

/// Returns an indented copy of stderr output for a death test.
/// This makes distinguishing death test output lines from regular log lines
/// much easier.
pub unsafe fn FormatDeathTestOutput(ret: *mut basic_string<i8>, output: *const basic_string<i8>) {
    <basic_string<i8>>::ctor(ret);
    let _ret = rt::guard(ret);
    let mut at: usize = 0;
    loop {
        let line_end = <basic_string<i8>>::find(output, b'\n' as i8, at);
        <basic_string<i8>>::op_add_assign_i8_ptr(ret, c"[  DEATH   ] ".as_ptr());
        if line_end == usize::MAX {
            {
                rt::temp!(t_1, basic_string<i8>);
                <basic_string<i8>>::__Cr_substr_usize_usize_const_bd081(t_1.p(), output, at, usize::MAX);
                <basic_string<i8>>::op_add_assign_string_ref(ret, t_1.live());
            }
            break;
        }
        {
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::__Cr_substr_usize_usize_const_bd081(
                t_2.p(),
                output,
                at,
                line_end.wrapping_add(1).wrapping_sub(at),
            );
            <basic_string<i8>>::op_add_assign_string_ref(ret, t_2.live());
        }
        at = line_end.wrapping_add(1);
    }
    core::mem::forget(_ret);
}

impl DeathTestImpl {
    /// Assesses the success or failure of a death test, using both private
    /// members which have previously been set, and one argument:
    ///
    /// Private data members:
    ///   outcome:  An enumeration describing how the death test
    ///             concluded: DIED, LIVED, THREW, or RETURNED.  The death test
    ///             fails in the latter three cases.
    ///   status:   The exit status of the child process. On *nix, it is in the
    ///             in the format specified by wait(2). On Windows, this is the
    ///             value supplied to the ExitProcess() API or a numeric code
    ///             of the exception that terminated the program.
    ///   matcher_: A matcher that's expected to match the stderr output by the child
    ///             process.
    ///
    /// Argument:
    ///   status_ok: true if exit_status is acceptable in the context of
    ///              this particular death test, which fails if it is false
    ///
    /// Returns true if and only if all of the above conditions are met.  Otherwise,
    /// the first failing condition, in the order given above, is the one that is
    /// reported. Also sets the last death test message string.
    pub unsafe fn Passed(this: *mut Self, status_ok: bool) -> bool {
        if !Self::spawned(this) {
            return false;
        }
        rt::local!(error_message, basic_string<i8>);
        Self::GetErrorLogs(error_message, this);
        let _error_message = rt::guard(error_message);
        let mut success = false;
        rt::local!(buffer, Message);
        Message::ctor(buffer);
        let _buffer = rt::guard(buffer);
        Message::op_shl_i8_array_ref::<2>(
            Message::op_shl_const_i8(
                Message::op_shl_i8_array_ref::<13>(buffer, c"Death test: ".as_ptr() as *const [i8; 13]),
                Self::statement(this),
            ),
            c"\n".as_ptr() as *const [i8; 2],
        );
        match Self::outcome(this) {
            LIVED => {
                rt::temp!(t_2, basic_string<i8>);
                Message::op_shl_string(
                    Message::op_shl_i8_array_ref::<13>(
                        Message::op_shl_i8_array_ref::<28>(
                            buffer,
                            c"    Result: failed to die.\n".as_ptr() as *const [i8; 28],
                        ),
                        c" Error msg:\n".as_ptr() as *const [i8; 13],
                    ),
                    {
                        FormatDeathTestOutput(t_2.p(), error_message);
                        t_2.live()
                    },
                );
            }
            THREW => {
                rt::temp!(t_3, basic_string<i8>);
                Message::op_shl_string(
                    Message::op_shl_i8_array_ref::<13>(
                        Message::op_shl_i8_array_ref::<33>(
                            buffer,
                            c"    Result: threw an exception.\n".as_ptr() as *const [i8; 33],
                        ),
                        c" Error msg:\n".as_ptr() as *const [i8; 13],
                    ),
                    {
                        FormatDeathTestOutput(t_3.p(), error_message);
                        t_3.live()
                    },
                );
            }
            RETURNED => {
                rt::temp!(t_4, basic_string<i8>);
                Message::op_shl_string(
                    Message::op_shl_i8_array_ref::<13>(
                        Message::op_shl_i8_array_ref::<47>(
                            buffer,
                            c"    Result: illegal return in test statement.\n".as_ptr() as *const [i8; 47],
                        ),
                        c" Error msg:\n".as_ptr() as *const [i8; 13],
                    ),
                    {
                        FormatDeathTestOutput(t_4.p(), error_message);
                        t_4.live()
                    },
                );
            }
            DIED => {
                if status_ok {
                    if MatcherBase_string_ref::Matches(&raw const (*this).matcher_.base, error_message) {
                        success = true;
                    } else {
                        rt::local!(stream, ostringstream);
                        ostringstream::ctor(stream);
                        let _stream = rt::guard(stream);
                        MatcherBase_string_ref::internal_DescribeTo_ostream_ptr_const_16874(
                            &raw const (*this).matcher_.base,
                            stream as *mut ostream,
                        );
                        {
                            rt::temp!(t_5, basic_string<i8>);
                            rt::temp!(t_6, basic_string<i8>);
                            Message::op_shl_string(
                                Message::op_shl_i8_array_ref::<13>(
                                    Message::op_shl_i8_array_ref::<2>(
                                        Message::op_shl_string(
                                            Message::op_shl_i8_array_ref::<13>(
                                                Message::op_shl_i8_array_ref::<47>(
                                                    buffer,
                                                    c"    Result: died but not with expected error.\n".as_ptr()
                                                        as *const [i8; 47],
                                                ),
                                                c"  Expected: ".as_ptr() as *const [i8; 13],
                                            ),
                                            {
                                                ostringstream::str__const(t_5.p(), stream);
                                                t_5.live()
                                            },
                                        ),
                                        c"\n".as_ptr() as *const [i8; 2],
                                    ),
                                    c"Actual msg:\n".as_ptr() as *const [i8; 13],
                                ),
                                {
                                    FormatDeathTestOutput(t_6.p(), error_message);
                                    t_6.live()
                                },
                            );
                        }
                    }
                } else {
                    {
                        rt::temp!(t_7, basic_string<i8>);
                        rt::temp!(t_8, basic_string<i8>);
                        Message::op_shl_string(
                            Message::op_shl_i8_array_ref::<13>(
                                Message::op_shl_i8_array_ref::<2>(
                                    Message::op_shl_string(
                                        Message::op_shl_i8_array_ref::<13>(
                                            Message::op_shl_i8_array_ref::<51>(
                                                buffer,
                                                c"    Result: died but not with expected exit code:\n".as_ptr()
                                                    as *const [i8; 51],
                                            ),
                                            c"            ".as_ptr() as *const [i8; 13],
                                        ),
                                        {
                                            ExitSummary(t_7.p(), Self::status(this));
                                            t_7.live()
                                        },
                                    ),
                                    c"\n".as_ptr() as *const [i8; 2],
                                ),
                                c"Actual msg:\n".as_ptr() as *const [i8; 13],
                            ),
                            {
                                FormatDeathTestOutput(t_8.p(), error_message);
                                t_8.live()
                            },
                        );
                    }
                }
            }
            _ => {
                rt::temp!(t_9, GTestLog);
                GTestLog::ctor(
                    t_9.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/src/gtest-death-test.cc".as_ptr(),
                    622,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_9.live()),
                    c"DeathTest::Passed somehow called before conclusion of test".as_ptr(),
                );
            }
        }
        {
            rt::temp!(t_10, basic_string<i8>);
            Message::GetString(t_10.p(), buffer);
            DeathTest::set_last_death_test_message(t_10.live());
        }
        success
    }
}

/// Note: The return value points into args, so the return value's lifetime is
/// bound to that of args.
pub unsafe fn CreateArgvFromArgs(ret: *mut vector_i8_ptr, args: *mut vector_string) {
    *ret = vector_i8_ptr::new();
    let _result = rt::guard(ret);
    vector_i8_ptr::__Cr_reserve_usize_4df19(ret, vector_string::size(args).wrapping_add(1));
    for arg in rt::each(vector_string::begin(args).__i_, vector_string::end(args).__i_) {
        vector_i8_ptr::__Cr_push_back_T_780bf(ret, <basic_string<i8>>::__Cr_op_index_usize_7901d(arg, 0));
    }
    vector_i8_ptr::__Cr_push_back_T_780bf(ret, std::ptr::null_mut::<i8>()); // Extra null terminator.
    core::mem::forget(_result);
}

/// ForkingDeathTest provides implementations for most of the abstract
/// methods of the DeathTest interface.  Only the AssumeRole method is
/// left undefined.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ForkingDeathTest {
    pub base: DeathTest,
    /// The textual content of the code this object is testing.  This class
    /// doesn't own this string and should not attempt to delete it.
    pub statement_: *const i8,
    /// A matcher that's expected to match the stderr output by the child process.
    pub matcher_: Matcher_string_ref,
    /// True if the death test child process has been successfully spawned.
    pub spawned_: bool,
    /// The exit status of the child process.
    pub status_: i32,
    /// How the death test concluded.
    pub outcome_: DeathTestOutcome,
    /// Descriptor to the read end of the pipe to the child process.  It is
    /// always -1 in the child process.  The child keeps its write end of the
    /// pipe in write_fd_.
    pub read_fd_: i32,
    /// Descriptor to the child's write end of the pipe to the parent process.
    /// It is always -1 in the parent process.  The parent keeps its end of the
    /// pipe in read_fd_.
    pub write_fd_: i32,
    /// PID of child process during death test; 0 in the child process itself.
    pub child_pid_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ForkingDeathTest_vtable {
    pub destroy: unsafe fn(*mut ForkingDeathTest),
    pub delete: unsafe fn(*mut ForkingDeathTest),
    pub AssumeRole: unsafe fn(*mut ForkingDeathTest) -> DeathTest_TestRole,
    pub Wait: unsafe fn(*mut ForkingDeathTest) -> i32,
    pub Passed: unsafe fn(*mut ForkingDeathTest, bool) -> bool,
    pub Abort: unsafe fn(*mut ForkingDeathTest, DeathTest_AbortReason),
    pub GetErrorLogs: unsafe fn(*mut basic_string<i8>, *mut ForkingDeathTest),
}

pub static ForkingDeathTest_VTABLE: rt::Const<(rt::VTable<ForkingDeathTest_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ForkingDeathTest_vtable {
        destroy: ForkingDeathTest::dtor,
        delete: |p0| unsafe {
            ForkingDeathTest::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        AssumeRole: |p0| rt::pure_virtual(),
        Wait: ForkingDeathTest::Wait,
        Passed: |p0, p1| unsafe { DeathTestImpl::Passed(p0 as *mut DeathTestImpl, p1) },
        Abort: |p0, p1| unsafe { DeathTestImpl::Abort(p0 as *mut DeathTestImpl, p1) },
        GetErrorLogs: |p0, p1| unsafe { DeathTestImpl::GetErrorLogs(p0, p1 as *mut DeathTestImpl) },
    },
},));

impl ForkingDeathTest {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { DeathTestImpl::dtor(this as *mut DeathTestImpl); }

    #[inline]
    pub unsafe fn set_child_pid(this: *mut Self, child_pid: i32) { (*this).child_pid_ = child_pid; }

    /// Constructs a ForkingDeathTest.
    pub unsafe fn ctor(this: *mut Self, a_statement: *const i8, matcher: *mut Matcher_string_ref) {
        DeathTestImpl::ctor(
            this as *mut DeathTestImpl,
            a_statement,
            &mut rt::scoped(Matcher_string_ref::testing_new_Matcher_string_ref_ref_f8801(matcher)).0,
        );
        (*this).base.vptr = &raw const ForkingDeathTest_VTABLE.0.0.slots as *const rt::Table;
        (*this).child_pid_ = -1;
    }

    /// All of these virtual functions are inherited from DeathTest.
    /// Waits for the child in a death test to exit, returning its exit
    /// status, or 0 if no child process exists.  As a side effect, sets the
    /// outcome data member.
    pub unsafe fn Wait(this: *mut Self) -> i32 {
        if !DeathTestImpl::spawned(this as *const DeathTestImpl) {
            return 0;
        }
        DeathTestImpl::ReadAndInterpretStatusByte(this as *mut DeathTestImpl);
        let mut status_value: i32 = 0;
        loop {
            let mut gtest_retval: i32 = 0;
            loop {
                gtest_retval = waitpid((*this).child_pid_, &raw mut status_value, 0);
                if !(gtest_retval == -1 && *__errno_location() == 4) {
                    break;
                }
            }
            if gtest_retval == -1 {
                {
                    rt::temp!(t_7, basic_string<i8>);
                    rt::temp!(t_6, basic_string<i8>);
                    rt::temp!(t_5, basic_string<i8>);
                    let t_9: i32 = 1085;
                    rt::temp!(t_8, basic_string<i8>);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_1, basic_string<i8>);
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_1.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                t_2.p(),
                                {
                                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                        t_3.p(),
                                        {
                                            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                                                t_4.p(),
                                                {
                                                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                                        t_5.p(),
                                                        {
                                                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(t_6.p(), {
                                            <basic_string<i8>>::ctor_0(t_7.p(), c"CHECK failed: File ".as_ptr(), rt::zeroed!(allocator<i8>));
                                            t_7.live()
                                        }, c"../../third_party/googletest/src/googletest/src/gtest-death-test.cc".as_ptr());
                                                            t_6.live()
                                                        },
                                                        c", line ".as_ptr(),
                                                    );
                                                    t_5.live()
                                                },
                                                {
                                                    StreamableToString_i32(t_8.p(), &raw const t_9);
                                                    t_8.live()
                                                },
                                            );
                                            t_4.live()
                                        },
                                        c": ".as_ptr(),
                                    );
                                    t_3.live()
                                },
                                c"waitpid(child_pid_, &status_value, 0)".as_ptr(),
                            );
                            t_2.live()
                        },
                        c" != -1".as_ptr(),
                    );
                    DeathTestAbort(t_1.live())
                }
            }
            if !AlwaysFalse() {
                break;
            }
        }
        DeathTestImpl::set_status(this as *mut DeathTestImpl, status_value);
        status_value
    }
}

/// A concrete death test class that forks, then immediately runs the test
/// in the child process.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NoExecDeathTest {
    pub base: ForkingDeathTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NoExecDeathTest_vtable {
    pub destroy: unsafe fn(*mut NoExecDeathTest),
    pub delete: unsafe fn(*mut NoExecDeathTest),
    pub AssumeRole: unsafe fn(*mut NoExecDeathTest) -> DeathTest_TestRole,
    pub Wait: unsafe fn(*mut NoExecDeathTest) -> i32,
    pub Passed: unsafe fn(*mut NoExecDeathTest, bool) -> bool,
    pub Abort: unsafe fn(*mut NoExecDeathTest, DeathTest_AbortReason),
    pub GetErrorLogs: unsafe fn(*mut basic_string<i8>, *mut NoExecDeathTest),
}

pub static NoExecDeathTest_VTABLE: rt::Const<(rt::VTable<NoExecDeathTest_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: NoExecDeathTest_vtable {
        destroy: NoExecDeathTest::dtor,
        delete: |p0| unsafe {
            NoExecDeathTest::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        AssumeRole: NoExecDeathTest::AssumeRole,
        Wait: |p0| unsafe { ForkingDeathTest::Wait(p0 as *mut ForkingDeathTest) },
        Passed: |p0, p1| unsafe { DeathTestImpl::Passed(p0 as *mut DeathTestImpl, p1) },
        Abort: |p0, p1| unsafe { DeathTestImpl::Abort(p0 as *mut DeathTestImpl, p1) },
        GetErrorLogs: |p0, p1| unsafe { DeathTestImpl::GetErrorLogs(p0, p1 as *mut DeathTestImpl) },
    },
},));

impl NoExecDeathTest {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ForkingDeathTest::dtor(this as *mut ForkingDeathTest); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, a_statement: *const i8, matcher: *mut Matcher_string_ref) {
        ForkingDeathTest::ctor(
            this as *mut ForkingDeathTest,
            a_statement,
            &mut rt::scoped(Matcher_string_ref::testing_new_Matcher_string_ref_ref_f8801(matcher)).0,
        );
        (*this).base.base.vptr = &raw const NoExecDeathTest_VTABLE.0.0.slots as *const rt::Table;
    }

    /// The AssumeRole process for a fork-and-run death test.  It implements a
    /// straightforward fork, with a simple pipe to transmit the status byte.
    pub unsafe fn AssumeRole(this: *mut Self) -> DeathTest_TestRole {
        let thread_count = GetThreadCount();
        if thread_count != 1 {
            {
                rt::temp!(t_1, GTestLog);
                rt::temp!(t_2, basic_string<i8>);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_WARNING,
                    c"../../third_party/googletest/src/googletest/src/gtest-death-test.cc".as_ptr(),
                    1104,
                );
                op_shl_i8_char_traits_i8_allocator_i8(GTestLog::GetStream(t_1.live()), {
                    DeathTestThreadWarning(t_2.p(), thread_count);
                    t_2.live()
                });
            }
        }
        let mut pipe_fd = rt::room!([i32; 2]);
        loop {
            if !IsTrue(pipe(&raw mut pipe_fd as *mut i32) != -1) {
                {
                    rt::temp!(t_8, basic_string<i8>);
                    rt::temp!(t_7, basic_string<i8>);
                    rt::temp!(t_6, basic_string<i8>);
                    let t_10: i32 = 1108;
                    rt::temp!(t_9, basic_string<i8>);
                    rt::temp!(t_5, basic_string<i8>);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, basic_string<i8>);
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_3.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                t_4.p(),
                                {
                                    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                                        t_5.p(),
                                        {
                                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                                t_6.p(),
                                                {
                                                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(t_7.p(), {
                                        <basic_string<i8>>::ctor_0(t_8.p(), c"CHECK failed: File ".as_ptr(), rt::zeroed!(allocator<i8>));
                                        t_8.live()
                                    }, c"../../third_party/googletest/src/googletest/src/gtest-death-test.cc".as_ptr());
                                                    t_7.live()
                                                },
                                                c", line ".as_ptr(),
                                            );
                                            t_6.live()
                                        },
                                        {
                                            StreamableToString_i32(t_9.p(), &raw const t_10);
                                            t_9.live()
                                        },
                                    );
                                    t_5.live()
                                },
                                c": ".as_ptr(),
                            );
                            t_4.live()
                        },
                        c"pipe(pipe_fd) != -1".as_ptr(),
                    );
                    DeathTestAbort(t_3.live())
                }
            }
            if !AlwaysFalse() {
                break;
            }
        }
        {
            rt::temp!(t_11, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_11.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
            DeathTest::set_last_death_test_message(t_11.live());
        }
        CaptureStderr();
        // When we fork the process below, the log file buffers are copied, but the
        // file descriptors are shared.  We flush all log files here so that closing
        // the file descriptors in the child process doesn't throw off the
        // synchronization between descriptors and buffers in the parent process.
        // This is as close to the fork as possible to avoid a race condition in case
        // there are multiple threads running before the death test, and another
        // thread writes to the log file.
        FlushInfoLog();
        let child_pid = fork();
        loop {
            if !IsTrue(child_pid != -1) {
                {
                    rt::temp!(t_17, basic_string<i8>);
                    rt::temp!(t_16, basic_string<i8>);
                    rt::temp!(t_15, basic_string<i8>);
                    let t_19: i32 = 1122;
                    rt::temp!(t_18, basic_string<i8>);
                    rt::temp!(t_14, basic_string<i8>);
                    rt::temp!(t_13, basic_string<i8>);
                    rt::temp!(t_12, basic_string<i8>);
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_12.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                t_13.p(),
                                {
                                    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                                        t_14.p(),
                                        {
                                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                                t_15.p(),
                                                {
                                                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(t_16.p(), {
                                        <basic_string<i8>>::ctor_0(t_17.p(), c"CHECK failed: File ".as_ptr(), rt::zeroed!(allocator<i8>));
                                        t_17.live()
                                    }, c"../../third_party/googletest/src/googletest/src/gtest-death-test.cc".as_ptr());
                                                    t_16.live()
                                                },
                                                c", line ".as_ptr(),
                                            );
                                            t_15.live()
                                        },
                                        {
                                            StreamableToString_i32(t_18.p(), &raw const t_19);
                                            t_18.live()
                                        },
                                    );
                                    t_14.live()
                                },
                                c": ".as_ptr(),
                            );
                            t_13.live()
                        },
                        c"child_pid != -1".as_ptr(),
                    );
                    DeathTestAbort(t_12.live())
                }
            }
            if !AlwaysFalse() {
                break;
            }
        }
        ForkingDeathTest::set_child_pid(this as *mut ForkingDeathTest, child_pid);
        if child_pid == 0 {
            loop {
                let mut gtest_retval: i32 = 0;
                loop {
                    gtest_retval = close(pipe_fd[0]);
                    if !(gtest_retval == -1 && *__errno_location() == 4) {
                        break;
                    }
                }
                if gtest_retval == -1 {
                    {
                        rt::temp!(t_26, basic_string<i8>);
                        rt::temp!(t_25, basic_string<i8>);
                        rt::temp!(t_24, basic_string<i8>);
                        let t_28: i32 = 1125;
                        rt::temp!(t_27, basic_string<i8>);
                        rt::temp!(t_23, basic_string<i8>);
                        rt::temp!(t_22, basic_string<i8>);
                        rt::temp!(t_21, basic_string<i8>);
                        rt::temp!(t_20, basic_string<i8>);
                        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                            t_20.p(),
                            {
                                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                    t_21.p(),
                                    {
                                        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                            t_22.p(),
                                            {
                                                op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                                                    t_23.p(),
                                                    {
                                                        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                                            t_24.p(),
                                                            {
                                                                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(t_25.p(), {
                                                <basic_string<i8>>::ctor_0(t_26.p(), c"CHECK failed: File ".as_ptr(), rt::zeroed!(allocator<i8>));
                                                t_26.live()
                                            }, c"../../third_party/googletest/src/googletest/src/gtest-death-test.cc".as_ptr());
                                                                t_25.live()
                                                            },
                                                            c", line ".as_ptr(),
                                                        );
                                                        t_24.live()
                                                    },
                                                    {
                                                        StreamableToString_i32(t_27.p(), &raw const t_28);
                                                        t_27.live()
                                                    },
                                                );
                                                t_23.live()
                                            },
                                            c": ".as_ptr(),
                                        );
                                        t_22.live()
                                    },
                                    c"close(pipe_fd[0])".as_ptr(),
                                );
                                t_21.live()
                            },
                            c" != -1".as_ptr(),
                        );
                        DeathTestAbort(t_20.live())
                    }
                }
                if !AlwaysFalse() {
                    break;
                }
            }
            DeathTestImpl::set_write_fd(this as *mut DeathTestImpl, pipe_fd[1]);
            // Redirects all logging to stderr in the child process to prevent
            // concurrent writes to the log files.  We capture stderr in the parent
            // process and append the child process' output to a log.
            // Event forwarding to the listeners of event listener API mush be shut
            // down in death test subprocesses.
            TestEventListeners::SuppressEventForwarding(UnitTestImpl::listeners(GetUnitTestImpl()), true);
            *g_in_fast_death_test_child.p() = true;
            DeathTest::EXECUTE_TEST
        } else {
            loop {
                let mut gtest_retval: i32 = 0;
                loop {
                    gtest_retval = close(pipe_fd[1]);
                    if !(gtest_retval == -1 && *__errno_location() == 4) {
                        break;
                    }
                }
                if gtest_retval == -1 {
                    {
                        rt::temp!(t_35, basic_string<i8>);
                        rt::temp!(t_34, basic_string<i8>);
                        rt::temp!(t_33, basic_string<i8>);
                        let t_37: i32 = 1137;
                        rt::temp!(t_36, basic_string<i8>);
                        rt::temp!(t_32, basic_string<i8>);
                        rt::temp!(t_31, basic_string<i8>);
                        rt::temp!(t_30, basic_string<i8>);
                        rt::temp!(t_29, basic_string<i8>);
                        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                            t_29.p(),
                            {
                                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                    t_30.p(),
                                    {
                                        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                            t_31.p(),
                                            {
                                                op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                                                    t_32.p(),
                                                    {
                                                        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                                            t_33.p(),
                                                            {
                                                                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(t_34.p(), {
                                                <basic_string<i8>>::ctor_0(t_35.p(), c"CHECK failed: File ".as_ptr(), rt::zeroed!(allocator<i8>));
                                                t_35.live()
                                            }, c"../../third_party/googletest/src/googletest/src/gtest-death-test.cc".as_ptr());
                                                                t_34.live()
                                                            },
                                                            c", line ".as_ptr(),
                                                        );
                                                        t_33.live()
                                                    },
                                                    {
                                                        StreamableToString_i32(t_36.p(), &raw const t_37);
                                                        t_36.live()
                                                    },
                                                );
                                                t_32.live()
                                            },
                                            c": ".as_ptr(),
                                        );
                                        t_31.live()
                                    },
                                    c"close(pipe_fd[1])".as_ptr(),
                                );
                                t_30.live()
                            },
                            c" != -1".as_ptr(),
                        );
                        DeathTestAbort(t_29.live())
                    }
                }
                if !AlwaysFalse() {
                    break;
                }
            }
            DeathTestImpl::set_read_fd(this as *mut DeathTestImpl, pipe_fd[0]);
            DeathTestImpl::set_spawned(this as *mut DeathTestImpl, true);
            DeathTest::OVERSEE_TEST
        }
    }
}

/// A concrete death test class that forks and re-executes the main
/// program from the beginning, with command-line flags set that cause
/// only this specific death test to be run.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExecDeathTest {
    pub base: ForkingDeathTest,
    /// The name of the file in which the death test is located.
    pub file_: *const i8,
    /// The line number on which the death test is located.
    pub line_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExecDeathTest_vtable {
    pub destroy: unsafe fn(*mut ExecDeathTest),
    pub delete: unsafe fn(*mut ExecDeathTest),
    pub AssumeRole: unsafe fn(*mut ExecDeathTest) -> DeathTest_TestRole,
    pub Wait: unsafe fn(*mut ExecDeathTest) -> i32,
    pub Passed: unsafe fn(*mut ExecDeathTest, bool) -> bool,
    pub Abort: unsafe fn(*mut ExecDeathTest, DeathTest_AbortReason),
    pub GetErrorLogs: unsafe fn(*mut basic_string<i8>, *mut ExecDeathTest),
}

pub static ExecDeathTest_VTABLE: rt::Const<(rt::VTable<ExecDeathTest_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ExecDeathTest_vtable {
        destroy: ExecDeathTest::dtor,
        delete: |p0| unsafe {
            ExecDeathTest::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        AssumeRole: ExecDeathTest::AssumeRole,
        Wait: |p0| unsafe { ForkingDeathTest::Wait(p0 as *mut ForkingDeathTest) },
        Passed: |p0, p1| unsafe { DeathTestImpl::Passed(p0 as *mut DeathTestImpl, p1) },
        Abort: |p0, p1| unsafe { DeathTestImpl::Abort(p0 as *mut DeathTestImpl, p1) },
        GetErrorLogs: |p0, p1| unsafe { DeathTestImpl::GetErrorLogs(p0, p1 as *mut DeathTestImpl) },
    },
},));

impl ExecDeathTest {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ForkingDeathTest::dtor(this as *mut ForkingDeathTest); }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        a_statement: *const i8,
        matcher: *mut Matcher_string_ref,
        file: *const i8,
        line: i32,
    ) {
        ForkingDeathTest::ctor(
            this as *mut ForkingDeathTest,
            a_statement,
            &mut rt::scoped(Matcher_string_ref::testing_new_Matcher_string_ref_ref_f8801(matcher)).0,
        );
        (*this).base.base.vptr = &raw const ExecDeathTest_VTABLE.0.0.slots as *const rt::Table;
        (*this).file_ = file;
        (*this).line_ = line;
    }

    #[inline]
    pub unsafe fn GetArgvsForDeathTestChildProcess(ret: *mut vector_string) {
        GetInjectableArgvs(ret);
        let _args = rt::guard(ret);
        core::mem::forget(_args);
    }
}

/// A struct that encompasses the arguments to the child process of a
/// threadsafe-style death test process.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExecDeathTestArgs {
    /// Command-line arguments for the child's call to exec
    pub argv: *const *mut i8,
    /// File descriptor to close; the read end of a pipe
    pub close_fd: i32,
}

/// The main function for a threadsafe-style death test child process.
/// This function is called in a clone()-ed process and thus must avoid
/// any potentially unsafe operations like malloc or libc functions.
pub unsafe fn ExecDeathTestChildMain(child_arg: *mut rt::c_void) -> i32 {
    let args = child_arg as *mut ExecDeathTestArgs;
    loop {
        let mut gtest_retval: i32 = 0;
        loop {
            gtest_retval = close((*args).close_fd);
            if !(gtest_retval == -1 && *__errno_location() == 4) {
                break;
            }
        }
        if gtest_retval == -1 {
            {
                rt::temp!(t_7, basic_string<i8>);
                rt::temp!(t_6, basic_string<i8>);
                rt::temp!(t_5, basic_string<i8>);
                let t_9: i32 = 1187;
                rt::temp!(t_8, basic_string<i8>);
                rt::temp!(t_4, basic_string<i8>);
                rt::temp!(t_3, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_1, basic_string<i8>);
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                    t_1.p(),
                    {
                        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                            t_2.p(),
                            {
                                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                    t_3.p(),
                                    {
                                        op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                                            t_4.p(),
                                            {
                                                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                                    t_5.p(),
                                                    {
                                                        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(t_6.p(), {
                                        <basic_string<i8>>::ctor_0(t_7.p(), c"CHECK failed: File ".as_ptr(), rt::zeroed!(allocator<i8>));
                                        t_7.live()
                                    }, c"../../third_party/googletest/src/googletest/src/gtest-death-test.cc".as_ptr());
                                                        t_6.live()
                                                    },
                                                    c", line ".as_ptr(),
                                                );
                                                t_5.live()
                                            },
                                            {
                                                StreamableToString_i32(t_8.p(), &raw const t_9);
                                                t_8.live()
                                            },
                                        );
                                        t_4.live()
                                    },
                                    c": ".as_ptr(),
                                );
                                t_3.live()
                            },
                            c"close(args->close_fd)".as_ptr(),
                        );
                        t_2.live()
                    },
                    c" != -1".as_ptr(),
                );
                DeathTestAbort(t_1.live())
            }
        }
        if !AlwaysFalse() {
            break;
        }
    }
    // We need to execute the test program in the same environment where
    // it was originally invoked.  Therefore we change to the original
    // working directory first.
    let original_dir = UnitTest::original_working_dir(UnitTest::GetInstance());
    // We can safely call chdir() as it's a direct system call.
    if chdir(original_dir) != 0 {
        {
            rt::temp!(t_13, basic_string<i8>);
            rt::temp!(t_12, basic_string<i8>);
            rt::temp!(t_11, basic_string<i8>);
            rt::temp!(t_14, basic_string<i8>);
            rt::temp!(t_10, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                t_10.p(),
                {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_11.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                t_12.p(),
                                {
                                    <basic_string<i8>>::ctor_0(
                                        t_13.p(),
                                        c"chdir(\"".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                    t_13.live()
                                },
                                original_dir,
                            );
                            t_12.live()
                        },
                        c"\") failed: ".as_ptr(),
                    );
                    t_11.live()
                },
                {
                    GetLastErrnoDescription(t_14.p());
                    t_14.live()
                },
            );
            DeathTestAbort(t_10.live())
        }
    }
    // We can safely call execv() as it's almost a direct system call. We
    // cannot use execvp() as it's a libc function and thus potentially
    // unsafe.  Since execv() doesn't search the PATH, the user must
    // invoke the test program via a valid path that contains at least
    // one path separator.
    execv(*(*args).argv.add(0), (*args).argv);
    {
        rt::temp!(t_20, basic_string<i8>);
        rt::temp!(t_19, basic_string<i8>);
        rt::temp!(t_18, basic_string<i8>);
        rt::temp!(t_17, basic_string<i8>);
        rt::temp!(t_16, basic_string<i8>);
        rt::temp!(t_21, basic_string<i8>);
        rt::temp!(t_15, basic_string<i8>);
        op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
            t_15.p(),
            {
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                    t_16.p(),
                    {
                        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                            t_17.p(),
                            {
                                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                    t_18.p(),
                                    {
                                        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                            t_19.p(),
                                            {
                                                <basic_string<i8>>::ctor_0(
                                                    t_20.p(),
                                                    c"execv(".as_ptr(),
                                                    rt::zeroed!(allocator<i8>),
                                                );
                                                t_20.live()
                                            },
                                            *(*args).argv.add(0),
                                        );
                                        t_19.live()
                                    },
                                    c", ...) in ".as_ptr(),
                                );
                                t_18.live()
                            },
                            original_dir,
                        );
                        t_17.live()
                    },
                    c" failed: ".as_ptr(),
                );
                t_16.live()
            },
            {
                GetLastErrnoDescription(t_21.p());
                t_21.live()
            },
        );
        DeathTestAbort(t_15.live())
    }
}

/// Two utility routines that together determine the direction the stack
/// grows.
/// This could be accomplished more elegantly by a single recursive
/// function, but we want to guard against the unlikely possibility of
/// a smart compiler optimizing the recursion away.
///
/// GTEST_NO_INLINE_ is required to prevent GCC 4.6 from inlining
/// StackLowerThanAddress into StackGrowsDown, which then doesn't give
/// correct answer.
/// Make sure sanitizers do not tamper with the stack here.
/// Ideally, we want to use `__builtin_frame_address` instead of a local variable
/// address with sanitizer disabled, but it does not work when the
/// compiler optimizes the stack frame out, which happens on PowerPC targets.
/// HWAddressSanitizer add a random tag to the MSB of the local variable address,
/// making comparison result unpredictable.
#[inline(never)]
pub unsafe fn StackLowerThanAddress(ptr: *const rt::c_void, result: *mut bool) {
    let mut dummy: i32 = 0;
    *result = rt::zeroed!(__Cr_less_755af<*const rt::c_void>)
        .__Cr_call_T_T_const_a3153(&raw mut dummy as *const rt::c_void, ptr);
}

/// Make sure AddressSanitizer does not tamper with the stack here.
pub unsafe fn StackGrowsDown() -> bool {
    let mut dummy: i32 = 0;
    let mut result = false;
    StackLowerThanAddress(&raw mut dummy as *const rt::c_void, &raw mut result);
    result
}

/// Spawns a child process with the same executable as the current process in
/// a thread-safe manner and instructs it to run the death test.  The
/// implementation uses fork(2) + exec.  On systems where clone(2) is
/// available, it is used instead, being slightly more thread-safe.  On QNX,
/// fork supports only single-threaded environments, so this function uses
/// spawn(2) there instead.  The function dies with an error message if
/// anything goes wrong.
pub unsafe fn ExecDeathTestSpawnChild(argv: *const *mut i8, close_fd: i32) -> i32 {
    let mut args = ExecDeathTestArgs { argv, close_fd };
    let mut child_pid: i32 = -1;
    // When a SIGPROF signal is received while fork() or clone() are executing,
    // the process may hang. To avoid this, we ignore SIGPROF here and re-enable
    // it after the call to fork()/clone() is complete.
    rt::local!(saved_sigprof_action, sigaction);
    rt::local!(ignore_sigprof_action, sigaction);
    rt::memset_inline(ignore_sigprof_action as *mut rt::c_void, 0i32, size_of::<sigaction>());
    sigemptyset(&raw mut (*ignore_sigprof_action).sa_mask);
    (*ignore_sigprof_action).__sigaction_handler.sa_handler =
        rt::c_callback(rt::fn_from_address::<Option<unsafe fn(i32)>>(1));
    loop {
        let mut gtest_retval: i32 = 0;
        loop {
            gtest_retval = rt::sigaction(
                27i32,
                ignore_sigprof_action as *const rt::c_void,
                saved_sigprof_action as *mut rt::c_void,
            );
            if !(gtest_retval == -1 && *__errno_location() == 4) {
                break;
            }
        }
        if gtest_retval == -1 {
            {
                rt::temp!(t_7, basic_string<i8>);
                rt::temp!(t_6, basic_string<i8>);
                rt::temp!(t_5, basic_string<i8>);
                let t_9: i32 = 1301;
                rt::temp!(t_8, basic_string<i8>);
                rt::temp!(t_4, basic_string<i8>);
                rt::temp!(t_3, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_1, basic_string<i8>);
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                    t_1.p(),
                    {
                        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                            t_2.p(),
                            {
                                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                    t_3.p(),
                                    {
                                        op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                                            t_4.p(),
                                            {
                                                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                                    t_5.p(),
                                                    {
                                                        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(t_6.p(), {
                                        <basic_string<i8>>::ctor_0(t_7.p(), c"CHECK failed: File ".as_ptr(), rt::zeroed!(allocator<i8>));
                                        t_7.live()
                                    }, c"../../third_party/googletest/src/googletest/src/gtest-death-test.cc".as_ptr());
                                                        t_6.live()
                                                    },
                                                    c", line ".as_ptr(),
                                                );
                                                t_5.live()
                                            },
                                            {
                                                StreamableToString_i32(t_8.p(), &raw const t_9);
                                                t_8.live()
                                            },
                                        );
                                        t_4.live()
                                    },
                                    c": ".as_ptr(),
                                );
                                t_3.live()
                            },
                            c"sigaction(SIGPROF, &ignore_sigprof_action, &saved_sigprof_action)".as_ptr(),
                        );
                        t_2.live()
                    },
                    c" != -1".as_ptr(),
                );
                DeathTestAbort(t_1.live())
            }
        }
        if !AlwaysFalse() {
            break;
        }
    }
    let use_fork = *FLAGS_gtest_death_test_use_fork.p();
    if !use_fork {
        if ExecDeathTestSpawnChild_stack_grows_down_guard.begin() {
            *ExecDeathTestSpawnChild_stack_grows_down.start() = StackGrowsDown();
            ExecDeathTestSpawnChild_stack_grows_down_guard.end();
        }
        let stack_size = getpagesize().wrapping_mul(2) as usize;
        // MMAP_ANONYMOUS is not defined on Mac, so we use MAP_ANON instead.
        let stack = mmap(std::ptr::null_mut::<rt::c_void>(), stack_size, 1 | 2, 0x20 | 2, -1, 0);
        loop {
            if !IsTrue(stack != usize::MAX as *mut rt::c_void) {
                {
                    rt::temp!(t_15, basic_string<i8>);
                    rt::temp!(t_14, basic_string<i8>);
                    rt::temp!(t_13, basic_string<i8>);
                    let t_17: i32 = 1313;
                    rt::temp!(t_16, basic_string<i8>);
                    rt::temp!(t_12, basic_string<i8>);
                    rt::temp!(t_11, basic_string<i8>);
                    rt::temp!(t_10, basic_string<i8>);
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_10.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                t_11.p(),
                                {
                                    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                                        t_12.p(),
                                        {
                                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                                t_13.p(),
                                                {
                                                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(t_14.p(), {
                                        <basic_string<i8>>::ctor_0(t_15.p(), c"CHECK failed: File ".as_ptr(), rt::zeroed!(allocator<i8>));
                                        t_15.live()
                                    }, c"../../third_party/googletest/src/googletest/src/gtest-death-test.cc".as_ptr());
                                                    t_14.live()
                                                },
                                                c", line ".as_ptr(),
                                            );
                                            t_13.live()
                                        },
                                        {
                                            StreamableToString_i32(t_16.p(), &raw const t_17);
                                            t_16.live()
                                        },
                                    );
                                    t_12.live()
                                },
                                c": ".as_ptr(),
                            );
                            t_11.live()
                        },
                        c"stack != MAP_FAILED".as_ptr(),
                    );
                    DeathTestAbort(t_10.live())
                }
            }
            if !AlwaysFalse() {
                break;
            }
        }
        // Maximum stack alignment in bytes:  For a downward-growing stack, this
        // amount is subtracted from size of the stack space to get an address
        // that is within the stack space and is aligned on all systems we care
        // about.  As far as I know there is no ABI with stack alignment greater
        // than 64.  We assume stack and stack_size already have alignment of
        // kMaxStackAlignment.
        let kMaxStackAlignment: usize = 64;
        let stack_top = (stack as *mut i8).add(if *ExecDeathTestSpawnChild_stack_grows_down.p() {
            stack_size.wrapping_sub(kMaxStackAlignment)
        } else {
            0
        }) as *mut rt::c_void;
        loop {
            if !IsTrue(stack_size > kMaxStackAlignment && stack_top as usize % kMaxStackAlignment == 0) {
                {
                    rt::temp!(t_23, basic_string<i8>);
                    rt::temp!(t_22, basic_string<i8>);
                    rt::temp!(t_21, basic_string<i8>);
                    let t_25: i32 = 1327;
                    rt::temp!(t_24, basic_string<i8>);
                    rt::temp!(t_20, basic_string<i8>);
                    rt::temp!(t_19, basic_string<i8>);
                    rt::temp!(t_18, basic_string<i8>);
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(t_18.p(), {
                        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(t_19.p(), {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(t_20.p(), {
                                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(t_21.p(), {
                                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(t_22.p(), {
                                        <basic_string<i8>>::ctor_0(t_23.p(), c"CHECK failed: File ".as_ptr(), rt::zeroed!(allocator<i8>));
                                        t_23.live()
                                    }, c"../../third_party/googletest/src/googletest/src/gtest-death-test.cc".as_ptr());
                                    t_22.live()
                                }, c", line ".as_ptr());
                                t_21.live()
                            }, {
                                StreamableToString_i32(t_24.p(), &raw const t_25);
                                t_24.live()
                            });
                            t_20.live()
                        }, c": ".as_ptr());
                        t_19.live()
                    }, c"static_cast<size_t>(stack_size) > kMaxStackAlignment && reinterpret_cast<uintptr_t>(stack_top) % kMaxStackAlignment == 0".as_ptr());
                    DeathTestAbort(t_18.live())
                }
            }
            if !AlwaysFalse() {
                break;
            }
        }
        child_pid = clone(
            rt::c_callback(Some(ExecDeathTestChildMain as unsafe fn(*mut rt::c_void) -> i32)),
            stack_top,
            17,
            &raw mut args as *mut rt::c_void,
        );
        loop {
            if !IsTrue(munmap(stack, stack_size) != -1) {
                {
                    rt::temp!(t_31, basic_string<i8>);
                    rt::temp!(t_30, basic_string<i8>);
                    rt::temp!(t_29, basic_string<i8>);
                    let t_33: i32 = 1331;
                    rt::temp!(t_32, basic_string<i8>);
                    rt::temp!(t_28, basic_string<i8>);
                    rt::temp!(t_27, basic_string<i8>);
                    rt::temp!(t_26, basic_string<i8>);
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_26.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                t_27.p(),
                                {
                                    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                                        t_28.p(),
                                        {
                                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                                t_29.p(),
                                                {
                                                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(t_30.p(), {
                                        <basic_string<i8>>::ctor_0(t_31.p(), c"CHECK failed: File ".as_ptr(), rt::zeroed!(allocator<i8>));
                                        t_31.live()
                                    }, c"../../third_party/googletest/src/googletest/src/gtest-death-test.cc".as_ptr());
                                                    t_30.live()
                                                },
                                                c", line ".as_ptr(),
                                            );
                                            t_29.live()
                                        },
                                        {
                                            StreamableToString_i32(t_32.p(), &raw const t_33);
                                            t_32.live()
                                        },
                                    );
                                    t_28.live()
                                },
                                c": ".as_ptr(),
                            );
                            t_27.live()
                        },
                        c"munmap(stack, stack_size) != -1".as_ptr(),
                    );
                    DeathTestAbort(t_26.live())
                }
            }
            if !AlwaysFalse() {
                break;
            }
        }
    }
    if use_fork && {
        child_pid = fork();
        child_pid
    } == 0
    {
        _Exit(ExecDeathTestChildMain(&raw mut args as *mut rt::c_void));
    }
    loop {
        let mut gtest_retval: i32 = 0;
        loop {
            gtest_retval =
                rt::sigaction(27i32, saved_sigprof_action as *const rt::c_void, std::ptr::null_mut::<rt::c_void>());
            if !(gtest_retval == -1 && *__errno_location() == 4) {
                break;
            }
        }
        if gtest_retval == -1 {
            {
                rt::temp!(t_40, basic_string<i8>);
                rt::temp!(t_39, basic_string<i8>);
                rt::temp!(t_38, basic_string<i8>);
                let t_42: i32 = 1343;
                rt::temp!(t_41, basic_string<i8>);
                rt::temp!(t_37, basic_string<i8>);
                rt::temp!(t_36, basic_string<i8>);
                rt::temp!(t_35, basic_string<i8>);
                rt::temp!(t_34, basic_string<i8>);
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                    t_34.p(),
                    {
                        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                            t_35.p(),
                            {
                                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                    t_36.p(),
                                    {
                                        op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                                            t_37.p(),
                                            {
                                                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                                    t_38.p(),
                                                    {
                                                        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(t_39.p(), {
                                        <basic_string<i8>>::ctor_0(t_40.p(), c"CHECK failed: File ".as_ptr(), rt::zeroed!(allocator<i8>));
                                        t_40.live()
                                    }, c"../../third_party/googletest/src/googletest/src/gtest-death-test.cc".as_ptr());
                                                        t_39.live()
                                                    },
                                                    c", line ".as_ptr(),
                                                );
                                                t_38.live()
                                            },
                                            {
                                                StreamableToString_i32(t_41.p(), &raw const t_42);
                                                t_41.live()
                                            },
                                        );
                                        t_37.live()
                                    },
                                    c": ".as_ptr(),
                                );
                                t_36.live()
                            },
                            c"sigaction(SIGPROF, &saved_sigprof_action, nullptr)".as_ptr(),
                        );
                        t_35.live()
                    },
                    c" != -1".as_ptr(),
                );
                DeathTestAbort(t_34.live())
            }
        }
        if !AlwaysFalse() {
            break;
        }
    }
    loop {
        if !IsTrue(child_pid != -1) {
            {
                rt::temp!(t_48, basic_string<i8>);
                rt::temp!(t_47, basic_string<i8>);
                rt::temp!(t_46, basic_string<i8>);
                let t_50: i32 = 1346;
                rt::temp!(t_49, basic_string<i8>);
                rt::temp!(t_45, basic_string<i8>);
                rt::temp!(t_44, basic_string<i8>);
                rt::temp!(t_43, basic_string<i8>);
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                    t_43.p(),
                    {
                        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                            t_44.p(),
                            {
                                op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                                    t_45.p(),
                                    {
                                        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                            t_46.p(),
                                            {
                                                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(t_47.p(), {
                                    <basic_string<i8>>::ctor_0(t_48.p(), c"CHECK failed: File ".as_ptr(), rt::zeroed!(allocator<i8>));
                                    t_48.live()
                                }, c"../../third_party/googletest/src/googletest/src/gtest-death-test.cc".as_ptr());
                                                t_47.live()
                                            },
                                            c", line ".as_ptr(),
                                        );
                                        t_46.live()
                                    },
                                    {
                                        StreamableToString_i32(t_49.p(), &raw const t_50);
                                        t_49.live()
                                    },
                                );
                                t_45.live()
                            },
                            c": ".as_ptr(),
                        );
                        t_44.live()
                    },
                    c"child_pid != -1".as_ptr(),
                );
                DeathTestAbort(t_43.live())
            }
        }
        if !AlwaysFalse() {
            break;
        }
    }
    child_pid
}

pub static ExecDeathTestSpawnChild_stack_grows_down: rt::Late<bool> = rt::Late::zeroed();

pub static ExecDeathTestSpawnChild_stack_grows_down_guard: rt::StaticGuard = rt::StaticGuard::new();

impl ExecDeathTest {
    /// The AssumeRole process for a fork-and-exec death test.  It re-executes the
    /// main program from the beginning, setting the --gtest_filter
    /// and --gtest_internal_run_death_test flags to cause only the current
    /// death test to be re-run.
    pub unsafe fn AssumeRole(this: *mut Self) -> DeathTest_TestRole {
        let impl_ = GetUnitTestImpl() as *const UnitTestImpl;
        let flag = UnitTestImpl::internal_run_death_test_flag(impl_);
        let info = UnitTestImpl::current_test_info_const(impl_);
        let death_test_index = TestResult::death_test_count(TestInfo::result(info));
        if !flag.is_null() {
            DeathTestImpl::set_write_fd(this as *mut DeathTestImpl, InternalRunDeathTestFlag::write_fd(flag));
            return DeathTest::EXECUTE_TEST;
        }
        let mut pipe_fd = rt::room!([i32; 2]);
        loop {
            if !IsTrue(pipe(&raw mut pipe_fd as *mut i32) != -1) {
                {
                    rt::temp!(t_6, basic_string<i8>);
                    rt::temp!(t_5, basic_string<i8>);
                    rt::temp!(t_4, basic_string<i8>);
                    let t_8: i32 = 1367;
                    rt::temp!(t_7, basic_string<i8>);
                    rt::temp!(t_3, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_1, basic_string<i8>);
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_1.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                t_2.p(),
                                {
                                    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                                        t_3.p(),
                                        {
                                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                                t_4.p(),
                                                {
                                                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(t_5.p(), {
                                        <basic_string<i8>>::ctor_0(t_6.p(), c"CHECK failed: File ".as_ptr(), rt::zeroed!(allocator<i8>));
                                        t_6.live()
                                    }, c"../../third_party/googletest/src/googletest/src/gtest-death-test.cc".as_ptr());
                                                    t_5.live()
                                                },
                                                c", line ".as_ptr(),
                                            );
                                            t_4.live()
                                        },
                                        {
                                            StreamableToString_i32(t_7.p(), &raw const t_8);
                                            t_7.live()
                                        },
                                    );
                                    t_3.live()
                                },
                                c": ".as_ptr(),
                            );
                            t_2.live()
                        },
                        c"pipe(pipe_fd) != -1".as_ptr(),
                    );
                    DeathTestAbort(t_1.live())
                }
            }
            if !AlwaysFalse() {
                break;
            }
        }
        // Clear the close-on-exec flag on the write end of the pipe, lest
        // it be closed when the child process does an exec:
        loop {
            if !IsTrue(fcntl_c695b(pipe_fd[1], 2, 0) != -1) {
                {
                    rt::temp!(t_14, basic_string<i8>);
                    rt::temp!(t_13, basic_string<i8>);
                    rt::temp!(t_12, basic_string<i8>);
                    let t_16: i32 = 1370;
                    rt::temp!(t_15, basic_string<i8>);
                    rt::temp!(t_11, basic_string<i8>);
                    rt::temp!(t_10, basic_string<i8>);
                    rt::temp!(t_9, basic_string<i8>);
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_9.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                t_10.p(),
                                {
                                    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                                        t_11.p(),
                                        {
                                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                                t_12.p(),
                                                {
                                                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(t_13.p(), {
                                        <basic_string<i8>>::ctor_0(t_14.p(), c"CHECK failed: File ".as_ptr(), rt::zeroed!(allocator<i8>));
                                        t_14.live()
                                    }, c"../../third_party/googletest/src/googletest/src/gtest-death-test.cc".as_ptr());
                                                    t_13.live()
                                                },
                                                c", line ".as_ptr(),
                                            );
                                            t_12.live()
                                        },
                                        {
                                            StreamableToString_i32(t_15.p(), &raw const t_16);
                                            t_15.live()
                                        },
                                    );
                                    t_11.live()
                                },
                                c": ".as_ptr(),
                            );
                            t_10.live()
                        },
                        c"fcntl(pipe_fd[1], F_SETFD, 0) != -1".as_ptr(),
                    );
                    DeathTestAbort(t_9.live())
                }
            }
            if !AlwaysFalse() {
                break;
            }
        }
        let mut filter_flag = rt::room!(basic_string<i8>);
        {
            rt::temp!(t_21, basic_string<i8>);
            rt::temp!(t_20, basic_string<i8>);
            rt::temp!(t_19, basic_string<i8>);
            rt::temp!(t_18, basic_string<i8>);
            rt::temp!(t_17, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                t_17.p(),
                {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_18.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                t_19.p(),
                                {
                                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                        t_20.p(),
                                        {
                                            <basic_string<i8>>::ctor_0(
                                                t_21.p(),
                                                c"--".as_ptr(),
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t_21.live()
                                        },
                                        c"gtest_".as_ptr(),
                                    );
                                    t_20.live()
                                },
                                c"filter=".as_ptr(),
                            );
                            t_19.live()
                        },
                        TestInfo::test_suite_name(info),
                    );
                    t_18.live()
                },
                c".".as_ptr(),
            );
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                &raw mut filter_flag,
                t_17.live(),
                TestInfo::name(info),
            );
        }
        let _filter_flag = rt::guard(&raw mut filter_flag);
        let mut internal_flag = rt::room!(basic_string<i8>);
        {
            rt::temp!(t_30, basic_string<i8>);
            rt::temp!(t_29, basic_string<i8>);
            rt::temp!(t_28, basic_string<i8>);
            rt::temp!(t_27, basic_string<i8>);
            rt::temp!(t_26, basic_string<i8>);
            rt::temp!(t_31, basic_string<i8>);
            rt::temp!(t_25, basic_string<i8>);
            rt::temp!(t_24, basic_string<i8>);
            rt::temp!(t_32, basic_string<i8>);
            rt::temp!(t_23, basic_string<i8>);
            rt::temp!(t_22, basic_string<i8>);
            rt::temp!(t_33, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                t_22.p(),
                {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                        t_23.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                t_24.p(),
                                {
                                    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                                        t_25.p(),
                                        {
                                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                                t_26.p(),
                                                {
                                                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                                        t_27.p(),
                                                        {
                                                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(t_28.p(), {
                                        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(t_29.p(), {
                                            <basic_string<i8>>::ctor_0(t_30.p(), c"--".as_ptr(), rt::zeroed!(allocator<i8>));
                                            t_30.live()
                                        }, c"gtest_".as_ptr());
                                        t_29.live()
                                    }, c"internal_run_death_test=".as_ptr());
                                                            t_28.live()
                                                        },
                                                        (*this).file_,
                                                    );
                                                    t_27.live()
                                                },
                                                c"|".as_ptr(),
                                            );
                                            t_26.live()
                                        },
                                        {
                                            StreamableToString_i32(t_31.p(), &raw const (*this).line_);
                                            t_31.live()
                                        },
                                    );
                                    t_25.live()
                                },
                                c"|".as_ptr(),
                            );
                            t_24.live()
                        },
                        {
                            StreamableToString_i32(t_32.p(), &raw const death_test_index);
                            t_32.live()
                        },
                    );
                    t_23.live()
                },
                c"|".as_ptr(),
            );
            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(&raw mut internal_flag, t_22.live(), {
                StreamableToString_i32(t_33.p(), &raw const pipe_fd[1]);
                t_33.live()
            });
        }
        let _internal_flag = rt::guard(&raw mut internal_flag);
        let mut args = rt::room!(vector_string);
        Self::GetArgvsForDeathTestChildProcess(&raw mut args);
        let _args = rt::guard(&raw mut args);
        vector_string::__Cr_push_back_string_ref_ccded(&raw mut args, &raw const filter_flag);
        vector_string::__Cr_push_back_string_ref_ccded(&raw mut args, &raw const internal_flag);
        {
            rt::temp!(t_34, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_34.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
            DeathTest::set_last_death_test_message(t_34.live());
        }
        CaptureStderr();
        // See the comment in NoExecDeathTest::AssumeRole for why the next line
        // is necessary.
        FlushInfoLog();
        rt::local!(argv, vector_i8_ptr);
        CreateArgvFromArgs(argv, &raw mut args);
        let _argv = rt::guard(argv);
        let child_pid = ExecDeathTestSpawnChild(vector_i8_ptr::data(argv), pipe_fd[0]);
        loop {
            let mut gtest_retval: i32 = 0;
            loop {
                gtest_retval = close(pipe_fd[1]);
                if !(gtest_retval == -1 && *__errno_location() == 4) {
                    break;
                }
            }
            if gtest_retval == -1 {
                {
                    rt::temp!(t_41, basic_string<i8>);
                    rt::temp!(t_40, basic_string<i8>);
                    rt::temp!(t_39, basic_string<i8>);
                    let t_43: i32 = 1393;
                    rt::temp!(t_42, basic_string<i8>);
                    rt::temp!(t_38, basic_string<i8>);
                    rt::temp!(t_37, basic_string<i8>);
                    rt::temp!(t_36, basic_string<i8>);
                    rt::temp!(t_35, basic_string<i8>);
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_35.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                t_36.p(),
                                {
                                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                        t_37.p(),
                                        {
                                            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                                                t_38.p(),
                                                {
                                                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                                        t_39.p(),
                                                        {
                                                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(t_40.p(), {
                                            <basic_string<i8>>::ctor_0(t_41.p(), c"CHECK failed: File ".as_ptr(), rt::zeroed!(allocator<i8>));
                                            t_41.live()
                                        }, c"../../third_party/googletest/src/googletest/src/gtest-death-test.cc".as_ptr());
                                                            t_40.live()
                                                        },
                                                        c", line ".as_ptr(),
                                                    );
                                                    t_39.live()
                                                },
                                                {
                                                    StreamableToString_i32(t_42.p(), &raw const t_43);
                                                    t_42.live()
                                                },
                                            );
                                            t_38.live()
                                        },
                                        c": ".as_ptr(),
                                    );
                                    t_37.live()
                                },
                                c"close(pipe_fd[1])".as_ptr(),
                            );
                            t_36.live()
                        },
                        c" != -1".as_ptr(),
                    );
                    DeathTestAbort(t_35.live())
                }
            }
            if !AlwaysFalse() {
                break;
            }
        }
        ForkingDeathTest::set_child_pid(this as *mut ForkingDeathTest, child_pid);
        DeathTestImpl::set_read_fd(this as *mut DeathTestImpl, pipe_fd[0]);
        DeathTestImpl::set_spawned(this as *mut DeathTestImpl, true);
        DeathTest::OVERSEE_TEST
    }
}

impl DefaultDeathTestFactory {
    /// Creates a concrete DeathTest-derived class that depends on the
    /// --gtest_death_test_style flag, and sets the pointer pointed to
    /// by the "test" argument to its address.  If the test should be
    /// skipped, sets that pointer to NULL.  Returns true, unless the
    /// flag is set to an invalid value.
    pub unsafe fn Create(
        this: *mut Self,
        statement: *const i8,
        matcher: *mut Matcher_string_ref,
        file: *const i8,
        line: i32,
        test: *mut *mut DeathTest,
    ) -> bool {
        let impl_ = GetUnitTestImpl();
        let flag = UnitTestImpl::internal_run_death_test_flag(impl_);
        let death_test_index = TestInfo::increment_death_test_count(UnitTestImpl::current_test_info(impl_));
        if !flag.is_null() {
            if death_test_index > InternalRunDeathTestFlag::index(flag) {
                {
                    rt::temp!(t_5, basic_string<i8>);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, basic_string<i8>);
                    let mut t_7 = rt::room!(i32);
                    rt::temp!(t_6, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_1, basic_string<i8>);
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_1.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                                t_2.p(),
                                {
                                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                        t_3.p(),
                                        {
                                            op_add_i8_char_traits_i8_allocator_i8_3740(
                                                t_4.p(),
                                                c"Death test count (".as_ptr(),
                                                {
                                                    StreamableToString_i32(t_5.p(), &raw const death_test_index);
                                                    t_5.live()
                                                },
                                            );
                                            t_4.live()
                                        },
                                        c") somehow exceeded expected maximum (".as_ptr(),
                                    );
                                    t_3.live()
                                },
                                {
                                    StreamableToString_i32(t_6.p(), {
                                        t_7 = InternalRunDeathTestFlag::index(flag);
                                        &raw const t_7
                                    });
                                    t_6.live()
                                },
                            );
                            t_2.live()
                        },
                        c")".as_ptr(),
                    );
                    DeathTest::set_last_death_test_message(t_1.live());
                }
                return false;
            }
            if !(op_eq_i8_char_traits_i8_allocator_i8(InternalRunDeathTestFlag::file(flag), file)
                && InternalRunDeathTestFlag::line(flag) == line
                && InternalRunDeathTestFlag::index(flag) == death_test_index)
            {
                *test = std::ptr::null_mut::<DeathTest>();
                return true;
            }
        }
        // GTEST_OS_WINDOWS
        if op_eq_i8_char_traits_i8_allocator_i8(FLAGS_gtest_death_test_style.p(), c"threadsafe".as_ptr()) {
            {
                rt::temp!(t_9, Matcher_string_ref);
                let p_8 = rt::operator_new(size_of::<ExecDeathTest>()) as *mut ExecDeathTest;
                *t_9.p() = Matcher_string_ref::testing_new_Matcher_string_ref_ref_f8801(matcher);
                ExecDeathTest::ctor(p_8, statement, t_9.live(), file, line);
                *test = p_8 as *mut DeathTest;
            }
        } else if op_eq_i8_char_traits_i8_allocator_i8(FLAGS_gtest_death_test_style.p(), c"fast".as_ptr()) {
            {
                rt::temp!(t_11, Matcher_string_ref);
                let p_10 = rt::operator_new(size_of::<NoExecDeathTest>()) as *mut NoExecDeathTest;
                *t_11.p() = Matcher_string_ref::testing_new_Matcher_string_ref_ref_f8801(matcher);
                NoExecDeathTest::ctor(p_10, statement, t_11.live());
                *test = &raw mut (*p_10).base.base;
            }
        } else {
            // NOLINT - this is more readable than unbalanced brackets inside #if.
            {
                rt::temp!(t_13, basic_string<i8>);
                rt::temp!(t_12, basic_string<i8>);
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                    t_12.p(),
                    {
                        op_add_i8_char_traits_i8_allocator_i8(
                            t_13.p(),
                            c"Unknown death test style \"".as_ptr(),
                            FLAGS_gtest_death_test_style.p(),
                        );
                        t_13.live()
                    },
                    c"\" encountered".as_ptr(),
                );
                DeathTest::set_last_death_test_message(t_12.live());
            }
            return false;
        }
        true
    }
}

/// Returns a newly created InternalRunDeathTestFlag object with fields
/// initialized from the GTEST_FLAG(internal_run_death_test) flag if
/// the flag is specified; otherwise returns NULL.
pub unsafe fn ParseInternalRunDeathTestFlag() -> *mut InternalRunDeathTestFlag {
    if <basic_string<i8>>::__Cr_empty_const_672c8(FLAGS_gtest_internal_run_death_test.p()) {
        return std::ptr::null_mut::<InternalRunDeathTestFlag>();
    }
    // GTEST_HAS_DEATH_TEST implies that we have ::std::string, so we
    // can use it here.
    let mut line: i32 = -1;
    let mut index: i32 = -1;
    let mut fields = vector_string::new();
    let _fields = rt::guard(&raw mut fields);
    SplitString(FLAGS_gtest_internal_run_death_test.p(), b'|' as i8, &raw mut fields);
    let mut write_fd: i32 = -1;
    if vector_string::size(&raw const fields) != 4
        || !ParseNaturalNumber_i32(vector_string::op_index(&raw mut fields, 1), &raw mut line)
        || !ParseNaturalNumber_i32(vector_string::op_index(&raw mut fields, 2), &raw mut index)
        || !ParseNaturalNumber_i32(vector_string::op_index(&raw mut fields, 3), &raw mut write_fd)
    {
        {
            rt::temp!(t_1, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8(
                t_1.p(),
                c"Bad --gtest_internal_run_death_test flag: ".as_ptr(),
                FLAGS_gtest_internal_run_death_test.p(),
            );
            DeathTestAbort(t_1.live())
        }
    }
    let p_2 = rt::operator_new(size_of::<InternalRunDeathTestFlag>()) as *mut InternalRunDeathTestFlag;
    InternalRunDeathTestFlag::ctor(p_2, vector_string::op_index(&raw mut fields, 0), line, index, write_fd);
    p_2
}
