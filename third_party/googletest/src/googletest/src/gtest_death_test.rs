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

use crate::imports;
use crate::imports::{
    __errno_location, _exit, chdir, clone, execv, fcntl_2, fflush, fork, fputc, getpagesize, mmap, munmap, pipe,
    sigemptyset, stderr, waitpid,
};
use crate::lib::functional::less;
use crate::lib::memory::allocator;
use crate::lib::ostream::{basic_ostream, print_str, print_string};
use crate::lib::sstream::basic_ostringstream;
use crate::lib::string::{add_move_move, add_move_str, add_str, add_str_move, basic_string, eq_str};
use crate::lib::vector::{VectorI8PtrAllocator, VectorStringAllocator};
use crate::lib::x86_64_linux_gnu::bits::sigaction::sigaction;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    TestEventListeners, TestInfo, TestResult, UnitTest,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_death_test::{ExitedWithCode, KilledBySignal};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::{MatcherBaseString, MatcherString};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::{Message, streamable_to_string};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_death_test_internal::{
    DEATH_TEST_VTABLE, DeathTest, DeathTestAbortReason, DefaultDeathTestFactory, InternalRunDeathTestFlag, TestRole,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::always_false;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_port::{
    GTestLog, GTestLogSeverity, abort, close, fd_open, flush_info_log, read, str_error, write,
};
use crate::third_party::googletest::src::googletest::src::gtest::{is_true, split_string};
use crate::third_party::googletest::src::googletest::src::gtest_internal::{
    UnitTestImpl, get_unit_test_impl, parse_natural_number,
};
use crate::third_party::googletest::src::googletest::src::gtest_port::{
    bool_from_g_test_env, capture_stderr, get_captured_stderr, get_injectable_argvs, get_thread_count,
    string_from_g_test_env,
};

//
// This file implements death tests.

// Constants.

/// The default death test style.
///
/// This is defined in internal/gtest-port.h as "fast", but can be overridden by
/// a definition in internal/custom/gtest-port.h. The recommended value, which is
/// used internally at Google, is "threadsafe".
pub static DEFAULT_DEATH_TEST_STYLE: rt::Const<[i8; 5]> = rt::Const::new(rt::chars(b"fast"));

pub static FLAGS_GTEST_DEATH_TEST_STYLE: rt::Global<basic_string<i8>> = rt::Global::zeroed();

pub unsafe fn start_flags_gtest_death_test_style() {
    <basic_string<i8>>::construct_with_s(
        FLAGS_GTEST_DEATH_TEST_STYLE.p(),
        string_from_g_test_env(c"death_test_style".as_ptr(), DEFAULT_DEATH_TEST_STYLE.p() as *const i8),
        rt::zeroed!(allocator<i8>),
    );
    rt::at_exit!(FLAGS_GTEST_DEATH_TEST_STYLE.p());
}

pub static FLAGS_GTEST_DEATH_TEST_USE_FORK: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_flags_gtest_death_test_use_fork() {
    *FLAGS_GTEST_DEATH_TEST_USE_FORK.p() = bool_from_g_test_env(c"death_test_use_fork".as_ptr(), false);
}

pub static FLAGS_GTEST_INTERNAL_RUN_DEATH_TEST: rt::Global<basic_string<i8>> = rt::Global::zeroed();

pub unsafe fn start_flags_gtest_internal_run_death_test() {
    rt::at_exit!(FLAGS_GTEST_INTERNAL_RUN_DEATH_TEST.p());
}

// Valid only for fast death tests. Indicates the code is running in the
// child process of a fast style death test.

pub static G_IN_FAST_DEATH_TEST_CHILD: rt::Global<bool> = rt::Global::new(false);

/// Returns a Boolean value indicating whether the caller is currently
/// executing in the context of the death test child process.  Tools such as
/// Valgrind heap checkers may need this to modify their behavior in death
/// tests.  IMPORTANT: This is an internal utility.  Using it may break the
/// implementation of death tests.  User code MUST NOT use it.
pub unsafe fn in_death_test_child() -> bool {
    if eq_str(FLAGS_GTEST_DEATH_TEST_STYLE.p(), c"threadsafe".as_ptr()) {
        !<basic_string<i8>>::empty(FLAGS_GTEST_INTERNAL_RUN_DEATH_TEST.p())
    } else {
        *G_IN_FAST_DEATH_TEST_CHILD.p()
    }
}

impl ExitedWithCode {
    /// ExitedWithCode constructor.
    pub unsafe fn construct(this: *mut Self, exit_code: i32) { (*this).exit_code = exit_code; }

    /// ExitedWithCode function-call operator.
    pub unsafe fn call(this: *const Self, exit_status: i32) -> bool {
        (exit_status & 0x7f) == 0 && (exit_status & 0xff00) >> 8 == (*this).exit_code
    }
}

impl KilledBySignal {
    /// KilledBySignal constructor.
    pub unsafe fn construct(this: *mut Self, signum: i32) { (*this).signum = signum; }

    /// KilledBySignal function-call operator.
    pub unsafe fn call(this: *const Self, exit_status: i32) -> bool {
        ((exit_status & 0x7f) + 1) as i8 as i32 >> 1 > 0 && (exit_status & 0x7f) == (*this).signum
    }
}

// Utilities needed for death tests.

/// Generates a textual description of a given exit code, in the format
/// specified by wait(2).
pub unsafe fn exit_summary(ret: *mut basic_string<i8>, exit_code: i32) {
    rt::object!(m = Message::construct());
    if (exit_code & 0x7f) == 0 {
        Message::shl::<i32>(
            Message::shl_i8_array::<25>(m, rt::literal(b"Exited with exit status \0")),
            (exit_code & 0xff00) >> 8,
        );
    } else if ((exit_code & 0x7f) + 1) as i8 as i32 >> 1 > 0 {
        Message::shl::<i32>(Message::shl_i8_array::<22>(m, rt::literal(b"Terminated by signal \0")), exit_code & 0x7f);
    }
    if (exit_code & 0x80) != 0 {
        Message::shl_i8_array::<15>(m, rt::literal(b" (core dumped)\0"));
    }
    Message::get_string(ret, m);
}

/// Returns true if exit_status describes a process that was terminated
/// by a signal, or exited normally with a nonzero exit code.
pub unsafe fn exited_unsuccessfully(exit_status: i32) -> bool {
    let mut t = rt::room!(ExitedWithCode);
    ExitedWithCode::construct(&raw mut t, 0);
    !ExitedWithCode::call(&raw mut t, exit_status)
}

/// Generates a textual failure message when a death test finds more than
/// one thread running, or cannot determine the number of threads, prior
/// to executing the given statement.  It is the responsibility of the
/// caller not to pass a thread_count of 1.
pub unsafe fn death_test_thread_warning(ret: *mut basic_string<i8>, thread_count: usize) {
    rt::object!(msg = Message::construct());
    Message::shl_i8_array::<2>(
        Message::shl_i8_array::<12>(
            Message::shl_i8_array::<40>(
                Message::shl_i8_array::<53>(
                    msg,
                    rt::literal(b"Death tests use fork(), which is unsafe particularly\0"),
                ),
                rt::literal(b" in a threaded context. For this test, \0"),
            ),
            rt::literal(b"Google Test\0"),
        ),
        rt::literal(b" \0"),
    );
    if thread_count == 0 {
        Message::shl_i8_array::<39>(msg, rt::literal(b"couldn't detect the number of threads.\0"));
    } else {
        Message::shl_i8_array::<10>(
            Message::shl::<usize>(Message::shl_i8_array::<10>(msg, rt::literal(b"detected \0")), thread_count),
            rt::literal(b" threads.\0"),
        );
    }
    Message::shl_i8_array::<62>(
        Message::shl_i8_array::<61>(
            Message::shl_i8_array::<93>(
                msg,
                rt::literal(
                    b" See https://github.com/google/googletest/blob/main/docs/advanced.md#death-tests-and-threads\0",
                ),
            ),
            rt::literal(b" for more explanation and suggested solutions, especially if\0"),
        ),
        rt::literal(b" this is the last message you see before your test times out.\0"),
    );
    Message::get_string(ret, msg);
}

/// Flag characters for reporting a death test that did not die.
pub const DEATH_TEST_LIVED: i8 = b'L' as i8;

pub const DEATH_TEST_RETURNED: i8 = b'R' as i8;

pub const DEATH_TEST_THREW: i8 = b'T' as i8;

pub const DEATH_TEST_INTERNAL_ERROR: i8 = b'I' as i8;

/// An enumeration describing all of the possible ways that a death test can
/// conclude.  DIED means that the process died while executing the test
/// code; LIVED means that process lived beyond the end of the test code;
/// RETURNED means that the test statement attempted to execute a return
/// statement, which is not allowed; THREW means that the test statement
/// returned control by throwing an exception.  IN_PROGRESS means the test
/// has not yet concluded.
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum DeathTestOutcome {
    IN_PROGRESS,
    DIED,
    LIVED,
    RETURNED,
    THREW,
}

pub unsafe fn death_test_abort(message: *const basic_string<i8>) -> ! {
    // On a POSIX system, this function may be called from a threadsafe-style
    // death test child process, which operates on a very small stack.  Use
    // the heap for any additional non-minuscule memory requirements.
    let flag = UnitTestImpl::internal_run_death_test_flag(get_unit_test_impl());
    if !flag.is_null() {
        let parent = fd_open(InternalRunDeathTestFlag::write_fd(flag), c"w".as_ptr());
        fputc(DEATH_TEST_INTERNAL_ERROR as i32, parent);
        rt::fprintf(parent, c"%s".as_ptr(), rt::va!(<basic_string<i8>>::c_str(message)));
        fflush(parent);
        _exit(1)
    } else {
        rt::fprintf(*stderr.p(), c"%s".as_ptr(), rt::va!(<basic_string<i8>>::c_str(message)));
        fflush(*stderr.p());
        abort()
    }
}

/// Returns the message describing the last system error in errno.
pub unsafe fn get_last_errno_description(ret: *mut basic_string<i8>) {
    <basic_string<i8>>::construct_with_s(
        ret,
        if *__errno_location() == 0 { rt::EMPTY.as_ptr() } else { str_error(*__errno_location()) },
        rt::zeroed!(allocator<i8>),
    );
}

/// This is called from a death test parent process to read a failure
/// message from the death test child process and log it with the FATAL
/// severity. On Windows, the message is read from a pipe handle. On other
/// platforms, it is read from a file descriptor.
pub unsafe fn fail_from_internal_error(fd: i32) {
    rt::object!(error = Message::construct());
    rt::local!(buffer, [i8; 256]);
    let mut num_read: i32 = 0;
    loop {
        while {
            num_read = read(fd, buffer as *mut rt::c_void, 255);
            num_read
        } > 0
        {
            *(buffer as *mut i8).offset(num_read as isize) = 0;
            Message::shl_i8_array::<256>(error, buffer);
        }
        if !(num_read == -1 && *__errno_location() == 4) {
            break;
        }
    }
    if num_read == 0 {
        {
            rt::temp!(t, GTestLog);
            rt::temp!(t_2, basic_string<i8>);
            GTestLog::construct(
                t.p(),
                GTestLogSeverity::GTEST_FATAL,
                c"../../third_party/googletest/src/googletest/src/gtest-death-test.cc".as_ptr(),
                367,
            );
            print_string(GTestLog::get_stream(t.live()), {
                Message::get_string(t_2.p(), error);
                t_2.live()
            });
        }
    } else {
        let last_error = *__errno_location();
        {
            rt::temp!(t, GTestLog);
            rt::temp!(t_2, basic_string<i8>);
            GTestLog::construct(
                t.p(),
                GTestLogSeverity::GTEST_FATAL,
                c"../../third_party/googletest/src/googletest/src/gtest-death-test.cc".as_ptr(),
                370,
            );
            print_str(
                basic_ostream::shl_i32(
                    print_str(
                        print_string(
                            print_str(
                                GTestLog::get_stream(t.live()),
                                c"Error while reading death test internal: ".as_ptr(),
                            ),
                            {
                                get_last_errno_description(t_2.p());
                                t_2.live()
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
    pub unsafe fn construct(this: *mut Self) {
        (*this).vptr = &raw const DEATH_TEST_VTABLE.0.0.slots as *const rt::Table;
        let info = UnitTestImpl::current_test_info(get_unit_test_impl());
        if info.is_null() {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    c"Cannot run a death test outside of a TEST or TEST_F construct".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                death_test_abort(t.live())
            }
        }
    }

    /// Create returns false if there was an error determining the
    /// appropriate action to take for the current death test; for example,
    /// if the gtest_death_test_style flag is set to an invalid value.
    /// The last_message method will return a more detailed message in that
    /// case.  Otherwise, the DeathTest pointer pointed to by the "test"
    /// argument is set.  If the death test should be skipped, the pointer
    /// is set to NULL; otherwise, it is set to the address of a new concrete
    /// DeathTest object that controls the execution of the current test.
    /// Creates and returns a death test by dispatching to the current
    /// death test factory.
    pub unsafe fn create(
        statement: *const i8,
        matcher: *mut MatcherString,
        file: *const i8,
        line: i32,
        test: *mut *mut Self,
    ) -> bool {
        let object = UnitTestImpl::death_test_factory(get_unit_test_impl());
        DefaultDeathTestFactory::create(
            object as *mut DefaultDeathTestFactory,
            statement,
            &mut rt::scoped(MatcherString::new_move(matcher)).0,
            file,
            line,
            test,
        )
    }

    /// Returns a human-readable outcome message regarding the outcome of
    /// the last death test.
    pub unsafe fn last_message() -> *const i8 { <basic_string<i8>>::c_str(LAST_DEATH_TEST_MESSAGE.p()) }

    pub unsafe fn set_last_death_test_message(message: *const basic_string<i8>) {
        <basic_string<i8>>::assign_str_str_2(LAST_DEATH_TEST_MESSAGE.p(), message);
    }
}

pub static LAST_DEATH_TEST_MESSAGE: rt::Global<basic_string<i8>> = rt::Global::zeroed();

pub unsafe fn start_last_death_test_message() {
    rt::at_exit!(LAST_DEATH_TEST_MESSAGE.p());
}

/// Provides cross platform implementation for some death functionality.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeathTestImpl {
    pub base: DeathTest,
    /// The textual content of the code this object is testing.  This class
    /// doesn't own this string and should not attempt to delete it.
    pub statement: *const i8,
    /// A matcher that's expected to match the stderr output by the child process.
    pub matcher: MatcherString,
    /// True if the death test child process has been successfully spawned.
    pub spawned: bool,
    /// The exit status of the child process.
    pub status: i32,
    /// How the death test concluded.
    pub outcome: DeathTestOutcome,
    /// Descriptor to the read end of the pipe to the child process.  It is
    /// always -1 in the child process.  The child keeps its write end of the
    /// pipe in write_fd.
    pub read_fd: i32,
    /// Descriptor to the child's write end of the pipe to the parent process.
    /// It is always -1 in the parent process.  The parent keeps its end of the
    /// pipe in read_fd.
    pub write_fd: i32,
}

impl DeathTestImpl {
    #[inline]
    pub unsafe fn construct(this: *mut Self, a_statement: *const i8, matcher: *mut MatcherString) {
        DeathTest::construct(this as *mut DeathTest);
        (*this).base.vptr = &raw const DEATH_TEST_IMPL_VTABLE.0.0.slots as *const rt::Table;
        (*this).statement = a_statement;
        (*this).matcher = MatcherString::new_move(matcher);
        (*this).spawned = false;
        (*this).status = -1;
        (*this).outcome = DeathTestOutcome::IN_PROGRESS;
        (*this).read_fd = -1;
        (*this).write_fd = -1;
    }

    /// read_fd is expected to be closed and cleared by a derived class.
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const DEATH_TEST_IMPL_VTABLE.0.0.slots as *const rt::Table;
        loop {
            if !is_true((*this).read_fd == -1) {
                {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_5, basic_string<i8>);
                    rt::temp!(t_4, basic_string<i8>);
                    let t_6: i32 = 418;
                    rt::temp!(t_7, basic_string<i8>);
                    rt::temp!(t_3, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_8, basic_string<i8>);
                    add_move_str(
                        t_8.p(),
                        {
                            add_move_str(
                                t_2.p(),
                                {
                                    add_move_move(
                                        t_3.p(),
                                        {
                                            add_move_str(
                                                t_4.p(),
                                                {
                                                    add_move_str(t_5.p(), {
                                        <basic_string<i8>>::construct_with_s(t.p(), c"CHECK failed: File ".as_ptr(), rt::zeroed!(allocator<i8>));
                                        t.live()
                                    }, c"../../third_party/googletest/src/googletest/src/gtest-death-test.cc".as_ptr());
                                                    t_5.live()
                                                },
                                                c", line ".as_ptr(),
                                            );
                                            t_4.live()
                                        },
                                        {
                                            streamable_to_string::<i32>(t_7.p(), &raw const t_6);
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
                    death_test_abort(t_8.live())
                }
            }
            if !always_false() {
                break;
            }
        }
        MatcherString::destroy(&raw mut (*this).matcher);
        DeathTest::destroy(this as *mut DeathTest);
    }

    #[inline]
    pub unsafe fn statement(this: *const Self) -> *const i8 { (*this).statement }

    #[inline]
    pub unsafe fn spawned(this: *const Self) -> bool { (*this).spawned }

    #[inline]
    pub unsafe fn set_spawned(this: *mut Self, is_spawned: bool) { (*this).spawned = is_spawned; }

    #[inline]
    pub unsafe fn status(this: *const Self) -> i32 { (*this).status }

    #[inline]
    pub unsafe fn set_status(this: *mut Self, a_status: i32) { (*this).status = a_status; }

    #[inline]
    pub unsafe fn outcome(this: *const Self) -> DeathTestOutcome { (*this).outcome }

    #[inline]
    pub unsafe fn set_outcome(this: *mut Self, an_outcome: DeathTestOutcome) { (*this).outcome = an_outcome; }

    #[inline]
    pub unsafe fn read_fd(this: *const Self) -> i32 { (*this).read_fd }

    #[inline]
    pub unsafe fn set_read_fd(this: *mut Self, fd: i32) { (*this).read_fd = fd; }

    #[inline]
    pub unsafe fn write_fd(this: *const Self) -> i32 { (*this).write_fd }

    #[inline]
    pub unsafe fn set_write_fd(this: *mut Self, fd: i32) { (*this).write_fd = fd; }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeathTestImplVtable {
    pub destroy: unsafe fn(*mut DeathTestImpl),
    pub delete: unsafe fn(*mut DeathTestImpl),
    pub assume_role: unsafe fn(*mut DeathTestImpl) -> u32,
    pub wait: unsafe fn(*mut DeathTestImpl) -> i32,
    pub passed: unsafe fn(*mut DeathTestImpl, bool) -> bool,
    pub abort: unsafe fn(*mut DeathTestImpl, u32),
    pub get_error_logs: unsafe fn(*mut basic_string<i8>, *mut DeathTestImpl),
}

pub static DEATH_TEST_IMPL_VTABLE: rt::Const<(rt::VTable<DeathTestImplVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeathTestImplVtable {
        destroy: DeathTestImpl::destroy,
        delete: |p0| unsafe {
            DeathTestImpl::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        assume_role: |p0| rt::pure_virtual(),
        wait: |p0| rt::pure_virtual(),
        passed: DeathTestImpl::passed,
        abort: |p0, p1| unsafe { DeathTestImpl::abort(p0, DeathTestAbortReason::abort_reason(p1)) },
        get_error_logs: DeathTestImpl::get_error_logs,
    },
},));

impl DeathTestImpl {
    /// Called in the parent process only. Reads the result code of the death
    /// test child process via a pipe, interprets it to set the outcome
    /// member, and closes read_fd.  Outputs diagnostics and terminates in
    /// case of unexpected codes.
    pub unsafe fn read_and_interpret_status_byte(this: *mut Self) {
        let mut flag: i8 = 0;
        let mut bytes_read: i32 = 0;
        // The read() here blocks until data is available (signifying the
        // failure of the death test) or until the pipe is closed (signifying
        // its success), so it's okay to call this in the parent before
        // the child process has exited.
        loop {
            bytes_read = read(Self::read_fd(this), &raw mut flag as *mut rt::c_void, 1);
            if !(bytes_read == -1 && *__errno_location() == 4) {
                break;
            }
        }
        if bytes_read == 0 {
            Self::set_outcome(this, DeathTestOutcome::DIED);
        } else if bytes_read == 1 {
            match flag {
                DEATH_TEST_RETURNED => {
                    Self::set_outcome(this, DeathTestOutcome::RETURNED);
                }
                DEATH_TEST_THREW => {
                    Self::set_outcome(this, DeathTestOutcome::THREW);
                }
                DEATH_TEST_LIVED => {
                    Self::set_outcome(this, DeathTestOutcome::LIVED);
                }
                DEATH_TEST_INTERNAL_ERROR => {
                    fail_from_internal_error(Self::read_fd(this)); // Does not return.
                }
                _ => {
                    rt::temp!(t, GTestLog);
                    GTestLog::construct(
                        t.p(),
                        GTestLogSeverity::GTEST_FATAL,
                        c"../../third_party/googletest/src/googletest/src/gtest-death-test.cc".as_ptr(),
                        499,
                    );
                    print_str(
                        basic_ostream::shl_u32(
                            print_str(
                                print_str(
                                    GTestLog::get_stream(t.live()),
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
                rt::temp!(t, GTestLog);
                rt::temp!(t_2, basic_string<i8>);
                GTestLog::construct(
                    t.p(),
                    GTestLogSeverity::GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/src/gtest-death-test.cc".as_ptr(),
                    504,
                );
                print_string(
                    print_str(GTestLog::get_stream(t.live()), c"Read from death test child process failed: ".as_ptr()),
                    {
                        get_last_errno_description(t_2.p());
                        t_2.live()
                    },
                );
            }
        }
        loop {
            let mut gtest_retval: i32 = 0;
            loop {
                gtest_retval = close(Self::read_fd(this));
                if !(gtest_retval == -1 && *__errno_location() == 4) {
                    break;
                }
            }
            if gtest_retval == -1 {
                {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, basic_string<i8>);
                    let t_8: i32 = 507;
                    rt::temp!(t_9, basic_string<i8>);
                    rt::temp!(t_7, basic_string<i8>);
                    rt::temp!(t_6, basic_string<i8>);
                    rt::temp!(t_5, basic_string<i8>);
                    rt::temp!(t_4, basic_string<i8>);
                    add_move_str(
                        t_4.p(),
                        {
                            add_move_str(
                                t_5.p(),
                                {
                                    add_move_str(
                                        t_6.p(),
                                        {
                                            add_move_move(
                                                t_7.p(),
                                                {
                                                    add_move_str(
                                                        t_3.p(),
                                                        {
                                                            add_move_str(t_2.p(), {
                                            <basic_string<i8>>::construct_with_s(t.p(), c"CHECK failed: File ".as_ptr(), rt::zeroed!(allocator<i8>));
                                            t.live()
                                        }, c"../../third_party/googletest/src/googletest/src/gtest-death-test.cc".as_ptr());
                                                            t_2.live()
                                                        },
                                                        c", line ".as_ptr(),
                                                    );
                                                    t_3.live()
                                                },
                                                {
                                                    streamable_to_string::<i32>(t_9.p(), &raw const t_8);
                                                    t_9.live()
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
                    death_test_abort(t_4.live())
                }
            }
            if !always_false() {
                break;
            }
        }
        Self::set_read_fd(this, -1);
    }

    /// Returns stderr output from the child process.
    pub unsafe fn get_error_logs(ret: *mut basic_string<i8>, this: *mut Self) { get_captured_stderr(ret); }

    /// Signals that the death test code which should have exited, didn't.
    /// Should be called only in a death test child process.
    /// Writes a status byte to the child's status file descriptor, then
    /// calls _Exit(1).
    pub unsafe fn abort(this: *mut Self, reason: DeathTestAbortReason) {
        // The parent process considers the death test to be a failure if
        // it finds any data in our pipe.  So, here we write a single flag byte
        // to the pipe, then exit.
        let status_ch: i8 = if matches!(reason, DeathTestAbortReason::TEST_DID_NOT_DIE) {
            DEATH_TEST_LIVED
        } else if matches!(reason, DeathTestAbortReason::TEST_THREW_EXCEPTION) {
            DEATH_TEST_THREW
        } else {
            DEATH_TEST_RETURNED
        };
        loop {
            let mut gtest_retval: i32 = 0;
            loop {
                gtest_retval = write(Self::write_fd(this), &raw const status_ch as *const rt::c_void, 1);
                if !(gtest_retval == -1 && *__errno_location() == 4) {
                    break;
                }
            }
            if gtest_retval == -1 {
                {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_6, basic_string<i8>);
                    rt::temp!(t_5, basic_string<i8>);
                    let t_7: i32 = 525;
                    rt::temp!(t_8, basic_string<i8>);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_9, basic_string<i8>);
                    add_move_str(
                        t_9.p(),
                        {
                            add_move_str(
                                t_2.p(),
                                {
                                    add_move_str(
                                        t_3.p(),
                                        {
                                            add_move_move(
                                                t_4.p(),
                                                {
                                                    add_move_str(
                                                        t_5.p(),
                                                        {
                                                            add_move_str(t_6.p(), {
                                            <basic_string<i8>>::construct_with_s(t.p(), c"CHECK failed: File ".as_ptr(), rt::zeroed!(allocator<i8>));
                                            t.live()
                                        }, c"../../third_party/googletest/src/googletest/src/gtest-death-test.cc".as_ptr());
                                                            t_6.live()
                                                        },
                                                        c", line ".as_ptr(),
                                                    );
                                                    t_5.live()
                                                },
                                                {
                                                    streamable_to_string::<i32>(t_8.p(), &raw const t_7);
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
                    death_test_abort(t_9.live())
                }
            }
            if !always_false() {
                break;
            }
        }
        // We are leaking the descriptor here because on some platforms (i.e.,
        // when built as Windows DLL), destructors of global objects will still
        // run after calling _Exit(). On such systems, write_fd will be
        // indirectly closed from the destructor of UnitTestImpl, causing double
        // close if it is also closed here. On debug configurations, double close
        // may assert. As there are no in-process buffers to flush here, we are
        // relying on the OS to close the descriptor after the process terminates
        // when the destructors are not run.
        // Exits w/o any normal exit hooks (we were supposed to crash)
        _exit(1)
    }
}

/// Returns an indented copy of stderr output for a death test.
/// This makes distinguishing death test output lines from regular log lines
/// much easier.
pub unsafe fn format_death_test_output(ret: *mut basic_string<i8>, output: *const basic_string<i8>) {
    <basic_string<i8>>::construct(ret);
    let _ret = rt::guard(ret);
    let mut at: usize = 0;
    loop {
        let line_end = <basic_string<i8>>::find_2(output, b'\n' as i8, at);
        <basic_string<i8>>::add_assign_2(ret, c"[  DEATH   ] ".as_ptr());
        if line_end == usize::MAX {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::substr(t.p(), output, at, usize::MAX);
                <basic_string<i8>>::add_assign(ret, t.live());
            }
            break;
        }
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::substr(t.p(), output, at, (line_end + 1).wrapping_sub(at));
            <basic_string<i8>>::add_assign(ret, t.live());
        }
        at = line_end + 1;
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
    ///             value supplied to the exit_process() API or a numeric code
    ///             of the exception that terminated the program.
    ///   matcher: A matcher that's expected to match the stderr output by the child
    ///             process.
    ///
    /// Argument:
    ///   status_ok: true if exit_status is acceptable in the context of
    ///              this particular death test, which fails if it is false
    ///
    /// Returns true if and only if all of the above conditions are met.  Otherwise,
    /// the first failing condition, in the order given above, is the one that is
    /// reported. Also sets the last death test message string.
    pub unsafe fn passed(this: *mut Self, status_ok: bool) -> bool {
        if !Self::spawned(this) {
            return false;
        }
        rt::local!(error_message, basic_string<i8>);
        Self::get_error_logs(error_message, this);
        let _error_message = rt::guard(error_message);
        let mut success = false;
        rt::object!(buffer = Message::construct());
        Message::shl_i8_array::<2>(
            Message::shl_i8_const(
                Message::shl_i8_array::<13>(buffer, rt::literal(b"Death test: \0")),
                Self::statement(this),
            ),
            rt::literal(b"\n\0"),
        );
        match Self::outcome(this) {
            DeathTestOutcome::LIVED => {
                rt::temp!(t, basic_string<i8>);
                Message::shl_string(
                    Message::shl_i8_array::<13>(
                        Message::shl_i8_array::<28>(buffer, rt::literal(b"    Result: failed to die.\n\0")),
                        rt::literal(b" Error msg:\n\0"),
                    ),
                    {
                        format_death_test_output(t.p(), error_message);
                        t.live()
                    },
                );
            }
            DeathTestOutcome::THREW => {
                rt::temp!(t, basic_string<i8>);
                Message::shl_string(
                    Message::shl_i8_array::<13>(
                        Message::shl_i8_array::<33>(buffer, rt::literal(b"    Result: threw an exception.\n\0")),
                        rt::literal(b" Error msg:\n\0"),
                    ),
                    {
                        format_death_test_output(t.p(), error_message);
                        t.live()
                    },
                );
            }
            DeathTestOutcome::RETURNED => {
                rt::temp!(t, basic_string<i8>);
                Message::shl_string(
                    Message::shl_i8_array::<13>(
                        Message::shl_i8_array::<47>(
                            buffer,
                            rt::literal(b"    Result: illegal return in test statement.\n\0"),
                        ),
                        rt::literal(b" Error msg:\n\0"),
                    ),
                    {
                        format_death_test_output(t.p(), error_message);
                        t.live()
                    },
                );
            }
            DeathTestOutcome::DIED => {
                if status_ok {
                    if MatcherBaseString::matches(&raw const (*this).matcher.base, error_message) {
                        success = true;
                    } else {
                        rt::object!(stream = basic_ostringstream::construct());
                        MatcherBaseString::describe_to(&raw const (*this).matcher.base, stream as *mut basic_ostream);
                        {
                            rt::temp!(t, basic_string<i8>);
                            rt::temp!(t_2, basic_string<i8>);
                            Message::shl_string(
                                Message::shl_i8_array::<13>(
                                    Message::shl_i8_array::<2>(
                                        Message::shl_string(
                                            Message::shl_i8_array::<13>(
                                                Message::shl_i8_array::<47>(
                                                    buffer,
                                                    rt::literal(b"    Result: died but not with expected error.\n\0"),
                                                ),
                                                rt::literal(b"  Expected: \0"),
                                            ),
                                            {
                                                basic_ostringstream::str(t.p(), stream);
                                                t.live()
                                            },
                                        ),
                                        rt::literal(b"\n\0"),
                                    ),
                                    rt::literal(b"Actual msg:\n\0"),
                                ),
                                {
                                    format_death_test_output(t_2.p(), error_message);
                                    t_2.live()
                                },
                            );
                        }
                    }
                } else {
                    {
                        rt::temp!(t, basic_string<i8>);
                        rt::temp!(t_2, basic_string<i8>);
                        Message::shl_string(
                            Message::shl_i8_array::<13>(
                                Message::shl_i8_array::<2>(
                                    Message::shl_string(
                                        Message::shl_i8_array::<13>(
                                            Message::shl_i8_array::<51>(
                                                buffer,
                                                rt::literal(b"    Result: died but not with expected exit code:\n\0"),
                                            ),
                                            rt::literal(b"            \0"),
                                        ),
                                        {
                                            exit_summary(t.p(), Self::status(this));
                                            t.live()
                                        },
                                    ),
                                    rt::literal(b"\n\0"),
                                ),
                                rt::literal(b"Actual msg:\n\0"),
                            ),
                            {
                                format_death_test_output(t_2.p(), error_message);
                                t_2.live()
                            },
                        );
                    }
                }
            }
            DeathTestOutcome::IN_PROGRESS => {
                rt::temp!(t, GTestLog);
                GTestLog::construct(
                    t.p(),
                    GTestLogSeverity::GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/src/gtest-death-test.cc".as_ptr(),
                    622,
                );
                print_str(
                    GTestLog::get_stream(t.live()),
                    c"DeathTest::Passed somehow called before conclusion of test".as_ptr(),
                );
            }
        }
        {
            rt::temp!(t, basic_string<i8>);
            Message::get_string(t.p(), buffer);
            DeathTest::set_last_death_test_message(t.live());
        }
        success
    }
}

/// Note: The return value points into args, so the return value's lifetime is
/// bound to that of args.
pub unsafe fn create_argv_from_args(ret: *mut VectorI8PtrAllocator, args: *mut VectorStringAllocator) {
    *ret = VectorI8PtrAllocator::new();
    let _result = rt::guard(ret);
    VectorI8PtrAllocator::reserve(ret, VectorStringAllocator::size(args).wrapping_add(1));
    for arg in rt::each(VectorStringAllocator::begin(args).__i, VectorStringAllocator::end(args).__i) {
        VectorI8PtrAllocator::push_back_move_move(ret, <basic_string<i8>>::index_mut(arg, 0));
    }
    VectorI8PtrAllocator::push_back_move_move(ret, std::ptr::null_mut::<i8>()); // Extra null terminator.
    core::mem::forget(_result);
}

/// ForkingDeathTest provides implementations for most of the abstract
/// methods of the DeathTest interface.  Only the assume_role method is
/// left undefined.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ForkingDeathTest {
    pub base: DeathTest,
    /// The textual content of the code this object is testing.  This class
    /// doesn't own this string and should not attempt to delete it.
    pub statement: *const i8,
    /// A matcher that's expected to match the stderr output by the child process.
    pub matcher: MatcherString,
    /// True if the death test child process has been successfully spawned.
    pub spawned: bool,
    /// The exit status of the child process.
    pub status: i32,
    /// How the death test concluded.
    pub outcome: DeathTestOutcome,
    /// Descriptor to the read end of the pipe to the child process.  It is
    /// always -1 in the child process.  The child keeps its write end of the
    /// pipe in write_fd.
    pub read_fd: i32,
    /// Descriptor to the child's write end of the pipe to the parent process.
    /// It is always -1 in the parent process.  The parent keeps its end of the
    /// pipe in read_fd.
    pub write_fd: i32,
    /// PID of child process during death test; 0 in the child process itself.
    pub child_pid: i32,
}

impl ForkingDeathTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { DeathTestImpl::destroy(this as *mut DeathTestImpl); }

    #[inline]
    pub unsafe fn set_child_pid(this: *mut Self, child_pid: i32) { (*this).child_pid = child_pid; }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ForkingDeathTestVtable {
    pub destroy: unsafe fn(*mut ForkingDeathTest),
    pub delete: unsafe fn(*mut ForkingDeathTest),
    pub assume_role: unsafe fn(*mut ForkingDeathTest) -> u32,
    pub wait: unsafe fn(*mut ForkingDeathTest) -> i32,
    pub passed: unsafe fn(*mut ForkingDeathTest, bool) -> bool,
    pub abort: unsafe fn(*mut ForkingDeathTest, u32),
    pub get_error_logs: unsafe fn(*mut basic_string<i8>, *mut ForkingDeathTest),
}

pub static FORKING_DEATH_TEST_VTABLE: rt::Const<(rt::VTable<ForkingDeathTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ForkingDeathTestVtable {
        destroy: ForkingDeathTest::destroy,
        delete: |p0| unsafe {
            ForkingDeathTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        assume_role: |p0| rt::pure_virtual(),
        wait: ForkingDeathTest::wait,
        passed: |p0, p1| unsafe { DeathTestImpl::passed(p0 as *mut DeathTestImpl, p1) },
        abort: |p0, p1| unsafe {
            DeathTestImpl::abort(p0 as *mut DeathTestImpl, DeathTestAbortReason::abort_reason(p1))
        },
        get_error_logs: |p0, p1| unsafe { DeathTestImpl::get_error_logs(p0, p1 as *mut DeathTestImpl) },
    },
},));

impl ForkingDeathTest {
    /// Constructs a ForkingDeathTest.
    pub unsafe fn construct(this: *mut Self, a_statement: *const i8, matcher: *mut MatcherString) {
        DeathTestImpl::construct(
            this as *mut DeathTestImpl,
            a_statement,
            &mut rt::scoped(MatcherString::new_move(matcher)).0,
        );
        (*this).base.vptr = &raw const FORKING_DEATH_TEST_VTABLE.0.0.slots as *const rt::Table;
        (*this).child_pid = -1;
    }

    /// All of these virtual functions are inherited from DeathTest.
    /// Waits for the child in a death test to exit, returning its exit
    /// status, or 0 if no child process exists.  As a side effect, sets the
    /// outcome data member.
    pub unsafe fn wait(this: *mut Self) -> i32 {
        if !DeathTestImpl::spawned(this as *const DeathTestImpl) {
            return 0;
        }
        DeathTestImpl::read_and_interpret_status_byte(this as *mut DeathTestImpl);
        let mut status_value: i32 = 0;
        loop {
            let mut gtest_retval: i32 = 0;
            loop {
                gtest_retval = waitpid((*this).child_pid, &raw mut status_value, 0);
                if !(gtest_retval == -1 && *__errno_location() == 4) {
                    break;
                }
            }
            if gtest_retval == -1 {
                {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_6, basic_string<i8>);
                    rt::temp!(t_5, basic_string<i8>);
                    let t_7: i32 = 1085;
                    rt::temp!(t_8, basic_string<i8>);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_9, basic_string<i8>);
                    add_move_str(
                        t_9.p(),
                        {
                            add_move_str(
                                t_2.p(),
                                {
                                    add_move_str(
                                        t_3.p(),
                                        {
                                            add_move_move(
                                                t_4.p(),
                                                {
                                                    add_move_str(
                                                        t_5.p(),
                                                        {
                                                            add_move_str(t_6.p(), {
                                            <basic_string<i8>>::construct_with_s(t.p(), c"CHECK failed: File ".as_ptr(), rt::zeroed!(allocator<i8>));
                                            t.live()
                                        }, c"../../third_party/googletest/src/googletest/src/gtest-death-test.cc".as_ptr());
                                                            t_6.live()
                                                        },
                                                        c", line ".as_ptr(),
                                                    );
                                                    t_5.live()
                                                },
                                                {
                                                    streamable_to_string::<i32>(t_8.p(), &raw const t_7);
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
                    death_test_abort(t_9.live())
                }
            }
            if !always_false() {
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

impl NoExecDeathTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ForkingDeathTest::destroy(this as *mut ForkingDeathTest); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, a_statement: *const i8, matcher: *mut MatcherString) {
        ForkingDeathTest::construct(
            this as *mut ForkingDeathTest,
            a_statement,
            &mut rt::scoped(MatcherString::new_move(matcher)).0,
        );
        (*this).base.base.vptr = &raw const NO_EXEC_DEATH_TEST_VTABLE.0.0.slots as *const rt::Table;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NoExecDeathTestVtable {
    pub destroy: unsafe fn(*mut NoExecDeathTest),
    pub delete: unsafe fn(*mut NoExecDeathTest),
    pub assume_role: unsafe fn(*mut NoExecDeathTest) -> u32,
    pub wait: unsafe fn(*mut NoExecDeathTest) -> i32,
    pub passed: unsafe fn(*mut NoExecDeathTest, bool) -> bool,
    pub abort: unsafe fn(*mut NoExecDeathTest, u32),
    pub get_error_logs: unsafe fn(*mut basic_string<i8>, *mut NoExecDeathTest),
}

pub static NO_EXEC_DEATH_TEST_VTABLE: rt::Const<(rt::VTable<NoExecDeathTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: NoExecDeathTestVtable {
        destroy: NoExecDeathTest::destroy,
        delete: |p0| unsafe {
            NoExecDeathTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        assume_role: |p0| unsafe { NoExecDeathTest::assume_role(p0) as u32 },
        wait: |p0| unsafe { ForkingDeathTest::wait(p0 as *mut ForkingDeathTest) },
        passed: |p0, p1| unsafe { DeathTestImpl::passed(p0 as *mut DeathTestImpl, p1) },
        abort: |p0, p1| unsafe {
            DeathTestImpl::abort(p0 as *mut DeathTestImpl, DeathTestAbortReason::abort_reason(p1))
        },
        get_error_logs: |p0, p1| unsafe { DeathTestImpl::get_error_logs(p0, p1 as *mut DeathTestImpl) },
    },
},));

impl NoExecDeathTest {
    /// The assume_role process for a fork-and-run death test.  It implements a
    /// straightforward fork, with a simple pipe to transmit the status byte.
    pub unsafe fn assume_role(this: *mut Self) -> TestRole {
        let thread_count = get_thread_count();
        if thread_count != 1 {
            {
                rt::temp!(t, GTestLog);
                rt::temp!(t_2, basic_string<i8>);
                GTestLog::construct(
                    t.p(),
                    GTestLogSeverity::GTEST_WARNING,
                    c"../../third_party/googletest/src/googletest/src/gtest-death-test.cc".as_ptr(),
                    1104,
                );
                print_string(GTestLog::get_stream(t.live()), {
                    death_test_thread_warning(t_2.p(), thread_count);
                    t_2.live()
                });
            }
        }
        let mut pipe_fd = rt::room!([i32; 2]);
        loop {
            if !is_true(pipe(&raw mut pipe_fd as *mut i32) != -1) {
                {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_6, basic_string<i8>);
                    let t_7: i32 = 1108;
                    rt::temp!(t_8, basic_string<i8>);
                    rt::temp!(t_5, basic_string<i8>);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, basic_string<i8>);
                    add_move_str(
                        t_3.p(),
                        {
                            add_move_str(
                                t_4.p(),
                                {
                                    add_move_move(
                                        t_5.p(),
                                        {
                                            add_move_str(
                                                t_6.p(),
                                                {
                                                    add_move_str(t_2.p(), {
                                        <basic_string<i8>>::construct_with_s(t.p(), c"CHECK failed: File ".as_ptr(), rt::zeroed!(allocator<i8>));
                                        t.live()
                                    }, c"../../third_party/googletest/src/googletest/src/gtest-death-test.cc".as_ptr());
                                                    t_2.live()
                                                },
                                                c", line ".as_ptr(),
                                            );
                                            t_6.live()
                                        },
                                        {
                                            streamable_to_string::<i32>(t_8.p(), &raw const t_7);
                                            t_8.live()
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
                    death_test_abort(t_3.live())
                }
            }
            if !always_false() {
                break;
            }
        }
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
            DeathTest::set_last_death_test_message(t.live());
        }
        capture_stderr();
        // When we fork the process below, the log file buffers are copied, but the
        // file descriptors are shared.  We flush all log files here so that closing
        // the file descriptors in the child process doesn't throw off the
        // synchronization between descriptors and buffers in the parent process.
        // This is as close to the fork as possible to avoid a race condition in case
        // there are multiple threads running before the death test, and another
        // thread writes to the log file.
        flush_info_log();
        let child_pid = fork();
        loop {
            if !is_true(child_pid != -1) {
                {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, basic_string<i8>);
                    let t_4: i32 = 1122;
                    rt::temp!(t_5, basic_string<i8>);
                    rt::temp!(t_6, basic_string<i8>);
                    rt::temp!(t_7, basic_string<i8>);
                    rt::temp!(t_8, basic_string<i8>);
                    add_move_str(
                        t_8.p(),
                        {
                            add_move_str(
                                t_7.p(),
                                {
                                    add_move_move(
                                        t_6.p(),
                                        {
                                            add_move_str(
                                                t_3.p(),
                                                {
                                                    add_move_str(t_2.p(), {
                                        <basic_string<i8>>::construct_with_s(t.p(), c"CHECK failed: File ".as_ptr(), rt::zeroed!(allocator<i8>));
                                        t.live()
                                    }, c"../../third_party/googletest/src/googletest/src/gtest-death-test.cc".as_ptr());
                                                    t_2.live()
                                                },
                                                c", line ".as_ptr(),
                                            );
                                            t_3.live()
                                        },
                                        {
                                            streamable_to_string::<i32>(t_5.p(), &raw const t_4);
                                            t_5.live()
                                        },
                                    );
                                    t_6.live()
                                },
                                c": ".as_ptr(),
                            );
                            t_7.live()
                        },
                        c"child_pid != -1".as_ptr(),
                    );
                    death_test_abort(t_8.live())
                }
            }
            if !always_false() {
                break;
            }
        }
        ForkingDeathTest::set_child_pid(this as *mut ForkingDeathTest, child_pid);
        if child_pid == 0 {
            loop {
                let mut gtest_retval: i32 = 0;
                loop {
                    gtest_retval = imports::close(pipe_fd[0]);
                    if !(gtest_retval == -1 && *__errno_location() == 4) {
                        break;
                    }
                }
                if gtest_retval == -1 {
                    {
                        rt::temp!(t, basic_string<i8>);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, basic_string<i8>);
                        let t_4: i32 = 1125;
                        rt::temp!(t_5, basic_string<i8>);
                        rt::temp!(t_6, basic_string<i8>);
                        rt::temp!(t_7, basic_string<i8>);
                        rt::temp!(t_8, basic_string<i8>);
                        rt::temp!(t_9, basic_string<i8>);
                        add_move_str(
                            t_9.p(),
                            {
                                add_move_str(
                                    t_8.p(),
                                    {
                                        add_move_str(
                                            t_7.p(),
                                            {
                                                add_move_move(
                                                    t_6.p(),
                                                    {
                                                        add_move_str(
                                                            t_3.p(),
                                                            {
                                                                add_move_str(t_2.p(), {
                                                <basic_string<i8>>::construct_with_s(t.p(), c"CHECK failed: File ".as_ptr(), rt::zeroed!(allocator<i8>));
                                                t.live()
                                            }, c"../../third_party/googletest/src/googletest/src/gtest-death-test.cc".as_ptr());
                                                                t_2.live()
                                                            },
                                                            c", line ".as_ptr(),
                                                        );
                                                        t_3.live()
                                                    },
                                                    {
                                                        streamable_to_string::<i32>(t_5.p(), &raw const t_4);
                                                        t_5.live()
                                                    },
                                                );
                                                t_6.live()
                                            },
                                            c": ".as_ptr(),
                                        );
                                        t_7.live()
                                    },
                                    c"close(pipe_fd[0])".as_ptr(),
                                );
                                t_8.live()
                            },
                            c" != -1".as_ptr(),
                        );
                        death_test_abort(t_9.live())
                    }
                }
                if !always_false() {
                    break;
                }
            }
            DeathTestImpl::set_write_fd(this as *mut DeathTestImpl, pipe_fd[1]);
            // Redirects all logging to stderr in the child process to prevent
            // concurrent writes to the log files.  We capture stderr in the parent
            // process and append the child process' output to a log.
            // Event forwarding to the listeners of event listener API mush be shut
            // down in death test subprocesses.
            TestEventListeners::suppress_event_forwarding(UnitTestImpl::listeners(get_unit_test_impl()), true);
            *G_IN_FAST_DEATH_TEST_CHILD.p() = true;
            TestRole::EXECUTE_TEST
        } else {
            loop {
                let mut gtest_retval: i32 = 0;
                loop {
                    gtest_retval = imports::close(pipe_fd[1]);
                    if !(gtest_retval == -1 && *__errno_location() == 4) {
                        break;
                    }
                }
                if gtest_retval == -1 {
                    {
                        rt::temp!(t, basic_string<i8>);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, basic_string<i8>);
                        let t_4: i32 = 1137;
                        rt::temp!(t_5, basic_string<i8>);
                        rt::temp!(t_6, basic_string<i8>);
                        rt::temp!(t_7, basic_string<i8>);
                        rt::temp!(t_8, basic_string<i8>);
                        rt::temp!(t_9, basic_string<i8>);
                        add_move_str(
                            t_9.p(),
                            {
                                add_move_str(
                                    t_8.p(),
                                    {
                                        add_move_str(
                                            t_7.p(),
                                            {
                                                add_move_move(
                                                    t_6.p(),
                                                    {
                                                        add_move_str(
                                                            t_3.p(),
                                                            {
                                                                add_move_str(t_2.p(), {
                                                <basic_string<i8>>::construct_with_s(t.p(), c"CHECK failed: File ".as_ptr(), rt::zeroed!(allocator<i8>));
                                                t.live()
                                            }, c"../../third_party/googletest/src/googletest/src/gtest-death-test.cc".as_ptr());
                                                                t_2.live()
                                                            },
                                                            c", line ".as_ptr(),
                                                        );
                                                        t_3.live()
                                                    },
                                                    {
                                                        streamable_to_string::<i32>(t_5.p(), &raw const t_4);
                                                        t_5.live()
                                                    },
                                                );
                                                t_6.live()
                                            },
                                            c": ".as_ptr(),
                                        );
                                        t_7.live()
                                    },
                                    c"close(pipe_fd[1])".as_ptr(),
                                );
                                t_8.live()
                            },
                            c" != -1".as_ptr(),
                        );
                        death_test_abort(t_9.live())
                    }
                }
                if !always_false() {
                    break;
                }
            }
            DeathTestImpl::set_read_fd(this as *mut DeathTestImpl, pipe_fd[0]);
            DeathTestImpl::set_spawned(this as *mut DeathTestImpl, true);
            TestRole::OVERSEE_TEST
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
    pub file: *const i8,
    /// The line number on which the death test is located.
    pub line: i32,
}

impl ExecDeathTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ForkingDeathTest::destroy(this as *mut ForkingDeathTest); }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        a_statement: *const i8,
        matcher: *mut MatcherString,
        file: *const i8,
        line: i32,
    ) {
        ForkingDeathTest::construct(
            this as *mut ForkingDeathTest,
            a_statement,
            &mut rt::scoped(MatcherString::new_move(matcher)).0,
        );
        (*this).base.base.vptr = &raw const EXEC_DEATH_TEST_VTABLE.0.0.slots as *const rt::Table;
        (*this).file = file;
        (*this).line = line;
    }

    #[inline]
    pub unsafe fn get_argvs_for_death_test_child_process(ret: *mut VectorStringAllocator) {
        get_injectable_argvs(ret);
        let _args = rt::guard(ret);
        core::mem::forget(_args);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExecDeathTestVtable {
    pub destroy: unsafe fn(*mut ExecDeathTest),
    pub delete: unsafe fn(*mut ExecDeathTest),
    pub assume_role: unsafe fn(*mut ExecDeathTest) -> u32,
    pub wait: unsafe fn(*mut ExecDeathTest) -> i32,
    pub passed: unsafe fn(*mut ExecDeathTest, bool) -> bool,
    pub abort: unsafe fn(*mut ExecDeathTest, u32),
    pub get_error_logs: unsafe fn(*mut basic_string<i8>, *mut ExecDeathTest),
}

pub static EXEC_DEATH_TEST_VTABLE: rt::Const<(rt::VTable<ExecDeathTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ExecDeathTestVtable {
        destroy: ExecDeathTest::destroy,
        delete: |p0| unsafe {
            ExecDeathTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        assume_role: |p0| unsafe { ExecDeathTest::assume_role(p0) as u32 },
        wait: |p0| unsafe { ForkingDeathTest::wait(p0 as *mut ForkingDeathTest) },
        passed: |p0, p1| unsafe { DeathTestImpl::passed(p0 as *mut DeathTestImpl, p1) },
        abort: |p0, p1| unsafe {
            DeathTestImpl::abort(p0 as *mut DeathTestImpl, DeathTestAbortReason::abort_reason(p1))
        },
        get_error_logs: |p0, p1| unsafe { DeathTestImpl::get_error_logs(p0, p1 as *mut DeathTestImpl) },
    },
},));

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
pub unsafe fn exec_death_test_child_main(child_arg: *mut rt::c_void) -> i32 {
    let args = child_arg as *mut ExecDeathTestArgs;
    loop {
        let mut gtest_retval: i32 = 0;
        loop {
            gtest_retval = imports::close((*args).close_fd);
            if !(gtest_retval == -1 && *__errno_location() == 4) {
                break;
            }
        }
        if gtest_retval == -1 {
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_6, basic_string<i8>);
                rt::temp!(t_5, basic_string<i8>);
                let t_7: i32 = 1187;
                rt::temp!(t_8, basic_string<i8>);
                rt::temp!(t_4, basic_string<i8>);
                rt::temp!(t_3, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_9, basic_string<i8>);
                add_move_str(
                    t_9.p(),
                    {
                        add_move_str(
                            t_2.p(),
                            {
                                add_move_str(
                                    t_3.p(),
                                    {
                                        add_move_move(
                                            t_4.p(),
                                            {
                                                add_move_str(
                                                    t_5.p(),
                                                    {
                                                        add_move_str(t_6.p(), {
                                        <basic_string<i8>>::construct_with_s(t.p(), c"CHECK failed: File ".as_ptr(), rt::zeroed!(allocator<i8>));
                                        t.live()
                                    }, c"../../third_party/googletest/src/googletest/src/gtest-death-test.cc".as_ptr());
                                                        t_6.live()
                                                    },
                                                    c", line ".as_ptr(),
                                                );
                                                t_5.live()
                                            },
                                            {
                                                streamable_to_string::<i32>(t_8.p(), &raw const t_7);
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
                death_test_abort(t_9.live())
            }
        }
        if !always_false() {
            break;
        }
    }
    // We need to execute the test program in the same environment where
    // it was originally invoked.  Therefore we change to the original
    // working directory first.
    let original_dir = UnitTest::original_working_dir(UnitTest::get_instance());
    // We can safely call chdir() as it's a direct system call.
    if chdir(original_dir) != 0 {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            add_move_move(
                t_5.p(),
                {
                    add_move_str(
                        t_3.p(),
                        {
                            add_move_str(
                                t_2.p(),
                                {
                                    <basic_string<i8>>::construct_with_s(
                                        t.p(),
                                        c"chdir(\"".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                    t.live()
                                },
                                original_dir,
                            );
                            t_2.live()
                        },
                        c"\") failed: ".as_ptr(),
                    );
                    t_3.live()
                },
                {
                    get_last_errno_description(t_4.p());
                    t_4.live()
                },
            );
            death_test_abort(t_5.live())
        }
    }
    // We can safely call execv() as it's almost a direct system call. We
    // cannot use execvp() as it's a libc function and thus potentially
    // unsafe.  Since execv() doesn't search the PATH, the user must
    // invoke the test program via a valid path that contains at least
    // one path separator.
    execv(*(*args).argv.add(0), (*args).argv);
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_4, basic_string<i8>);
        rt::temp!(t_5, basic_string<i8>);
        rt::temp!(t_6, basic_string<i8>);
        rt::temp!(t_7, basic_string<i8>);
        add_move_move(
            t_7.p(),
            {
                add_move_str(
                    t_5.p(),
                    {
                        add_move_str(
                            t_4.p(),
                            {
                                add_move_str(
                                    t_3.p(),
                                    {
                                        add_move_str(
                                            t_2.p(),
                                            {
                                                <basic_string<i8>>::construct_with_s(
                                                    t.p(),
                                                    c"execv(".as_ptr(),
                                                    rt::zeroed!(allocator<i8>),
                                                );
                                                t.live()
                                            },
                                            *(*args).argv.add(0),
                                        );
                                        t_2.live()
                                    },
                                    c", ...) in ".as_ptr(),
                                );
                                t_3.live()
                            },
                            original_dir,
                        );
                        t_4.live()
                    },
                    c" failed: ".as_ptr(),
                );
                t_5.live()
            },
            {
                get_last_errno_description(t_6.p());
                t_6.live()
            },
        );
        death_test_abort(t_7.live())
    }
}

/// Two utility routines that together determine the direction the stack
/// grows.
/// This could be accomplished more elegantly by a single recursive
/// function, but we want to guard against the unlikely possibility of
/// a smart compiler optimizing the recursion away.
///
/// GTEST_NO_INLINE_ is required to prevent GCC 4.6 from inlining
/// stack_lower_than_address into stack_grows_down, which then doesn't give
/// correct answer.
/// Make sure sanitizers do not tamper with the stack here.
/// Ideally, we want to use `__builtin_frame_address` instead of a local variable
/// address with sanitizer disabled, but it does not work when the
/// compiler optimizes the stack frame out, which happens on PowerPC targets.
/// HWAddressSanitizer add a random tag to the MSB of the local variable address,
/// making comparison result unpredictable.
#[inline(never)]
pub unsafe fn stack_lower_than_address(ptr: *const rt::c_void, result: *mut bool) {
    let mut dummy: i32 = 0;
    *result = rt::zeroed!(less<*const rt::c_void>).call_2(&raw mut dummy as *const rt::c_void, ptr);
}

/// Make sure AddressSanitizer does not tamper with the stack here.
pub unsafe fn stack_grows_down() -> bool {
    let mut dummy: i32 = 0;
    let mut result = false;
    stack_lower_than_address(&raw mut dummy as *const rt::c_void, &raw mut result);
    result
}

/// Spawns a child process with the same executable as the current process in
/// a thread-safe manner and instructs it to run the death test.  The
/// implementation uses fork(2) + exec.  On systems where clone(2) is
/// available, it is used instead, being slightly more thread-safe.  On QNX,
/// fork supports only single-threaded environments, so this function uses
/// spawn(2) there instead.  The function dies with an error message if
/// anything goes wrong.
pub unsafe fn exec_death_test_spawn_child(argv: *const *mut i8, close_fd: i32) -> i32 {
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
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_6, basic_string<i8>);
                rt::temp!(t_5, basic_string<i8>);
                let t_7: i32 = 1301;
                rt::temp!(t_8, basic_string<i8>);
                rt::temp!(t_4, basic_string<i8>);
                rt::temp!(t_3, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_9, basic_string<i8>);
                add_move_str(
                    t_9.p(),
                    {
                        add_move_str(
                            t_2.p(),
                            {
                                add_move_str(
                                    t_3.p(),
                                    {
                                        add_move_move(
                                            t_4.p(),
                                            {
                                                add_move_str(
                                                    t_5.p(),
                                                    {
                                                        add_move_str(t_6.p(), {
                                        <basic_string<i8>>::construct_with_s(t.p(), c"CHECK failed: File ".as_ptr(), rt::zeroed!(allocator<i8>));
                                        t.live()
                                    }, c"../../third_party/googletest/src/googletest/src/gtest-death-test.cc".as_ptr());
                                                        t_6.live()
                                                    },
                                                    c", line ".as_ptr(),
                                                );
                                                t_5.live()
                                            },
                                            {
                                                streamable_to_string::<i32>(t_8.p(), &raw const t_7);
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
                death_test_abort(t_9.live())
            }
        }
        if !always_false() {
            break;
        }
    }
    let use_fork = *FLAGS_GTEST_DEATH_TEST_USE_FORK.p();
    if !use_fork {
        if STACK_GROWS_DOWN_GUARD.begin() {
            *STACK_GROWS_DOWN.start() = stack_grows_down();
            STACK_GROWS_DOWN_GUARD.end();
        }
        let stack_size = getpagesize().wrapping_mul(2) as usize;
        // MMAP_ANONYMOUS is not defined on Mac, so we use MAP_ANON instead.
        let stack = mmap(std::ptr::null_mut::<rt::c_void>(), stack_size, 1 | 2, 0x20 | 2, -1, 0);
        loop {
            if !is_true(stack != usize::MAX as *mut rt::c_void) {
                {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, basic_string<i8>);
                    let t_4: i32 = 1313;
                    rt::temp!(t_5, basic_string<i8>);
                    rt::temp!(t_6, basic_string<i8>);
                    rt::temp!(t_7, basic_string<i8>);
                    rt::temp!(t_8, basic_string<i8>);
                    add_move_str(
                        t_8.p(),
                        {
                            add_move_str(
                                t_7.p(),
                                {
                                    add_move_move(
                                        t_6.p(),
                                        {
                                            add_move_str(
                                                t_3.p(),
                                                {
                                                    add_move_str(t_2.p(), {
                                        <basic_string<i8>>::construct_with_s(t.p(), c"CHECK failed: File ".as_ptr(), rt::zeroed!(allocator<i8>));
                                        t.live()
                                    }, c"../../third_party/googletest/src/googletest/src/gtest-death-test.cc".as_ptr());
                                                    t_2.live()
                                                },
                                                c", line ".as_ptr(),
                                            );
                                            t_3.live()
                                        },
                                        {
                                            streamable_to_string::<i32>(t_5.p(), &raw const t_4);
                                            t_5.live()
                                        },
                                    );
                                    t_6.live()
                                },
                                c": ".as_ptr(),
                            );
                            t_7.live()
                        },
                        c"stack != MAP_FAILED".as_ptr(),
                    );
                    death_test_abort(t_8.live())
                }
            }
            if !always_false() {
                break;
            }
        }
        // Maximum stack alignment in bytes:  For a downward-growing stack, this
        // amount is subtracted from size of the stack space to get an address
        // that is within the stack space and is aligned on all systems we care
        // about.  As far as I know there is no ABI with stack alignment greater
        // than 64.  We assume stack and stack_size already have alignment of
        // kMaxStackAlignment.
        let max_stack_alignment: usize = 64;
        let stack_top = (stack as *mut i8).add(if *STACK_GROWS_DOWN.p() {
            stack_size.wrapping_sub(max_stack_alignment)
        } else {
            0
        }) as *mut rt::c_void;
        loop {
            if !is_true(stack_size > max_stack_alignment && stack_top as usize % max_stack_alignment == 0) {
                {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, basic_string<i8>);
                    let t_4: i32 = 1327;
                    rt::temp!(t_5, basic_string<i8>);
                    rt::temp!(t_6, basic_string<i8>);
                    rt::temp!(t_7, basic_string<i8>);
                    rt::temp!(t_8, basic_string<i8>);
                    add_move_str(t_8.p(), {
                        add_move_str(t_7.p(), {
                            add_move_move(t_6.p(), {
                                add_move_str(t_3.p(), {
                                    add_move_str(t_2.p(), {
                                        <basic_string<i8>>::construct_with_s(t.p(), c"CHECK failed: File ".as_ptr(), rt::zeroed!(allocator<i8>));
                                        t.live()
                                    }, c"../../third_party/googletest/src/googletest/src/gtest-death-test.cc".as_ptr());
                                    t_2.live()
                                }, c", line ".as_ptr());
                                t_3.live()
                            }, {
                                streamable_to_string::<i32>(t_5.p(), &raw const t_4);
                                t_5.live()
                            });
                            t_6.live()
                        }, c": ".as_ptr());
                        t_7.live()
                    }, c"static_cast<size_t>(stack_size) > kMaxStackAlignment && reinterpret_cast<uintptr_t>(stack_top) % kMaxStackAlignment == 0".as_ptr());
                    death_test_abort(t_8.live())
                }
            }
            if !always_false() {
                break;
            }
        }
        child_pid = clone(
            rt::c_callback(Some(exec_death_test_child_main as unsafe fn(*mut rt::c_void) -> i32)),
            stack_top,
            17,
            &raw mut args as *mut rt::c_void,
        );
        loop {
            if !is_true(munmap(stack, stack_size) != -1) {
                {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, basic_string<i8>);
                    let t_4: i32 = 1331;
                    rt::temp!(t_5, basic_string<i8>);
                    rt::temp!(t_6, basic_string<i8>);
                    rt::temp!(t_7, basic_string<i8>);
                    rt::temp!(t_8, basic_string<i8>);
                    add_move_str(
                        t_8.p(),
                        {
                            add_move_str(
                                t_7.p(),
                                {
                                    add_move_move(
                                        t_6.p(),
                                        {
                                            add_move_str(
                                                t_3.p(),
                                                {
                                                    add_move_str(t_2.p(), {
                                        <basic_string<i8>>::construct_with_s(t.p(), c"CHECK failed: File ".as_ptr(), rt::zeroed!(allocator<i8>));
                                        t.live()
                                    }, c"../../third_party/googletest/src/googletest/src/gtest-death-test.cc".as_ptr());
                                                    t_2.live()
                                                },
                                                c", line ".as_ptr(),
                                            );
                                            t_3.live()
                                        },
                                        {
                                            streamable_to_string::<i32>(t_5.p(), &raw const t_4);
                                            t_5.live()
                                        },
                                    );
                                    t_6.live()
                                },
                                c": ".as_ptr(),
                            );
                            t_7.live()
                        },
                        c"munmap(stack, stack_size) != -1".as_ptr(),
                    );
                    death_test_abort(t_8.live())
                }
            }
            if !always_false() {
                break;
            }
        }
    }
    if use_fork && {
        child_pid = fork();
        child_pid
    } == 0
    {
        _exit(exec_death_test_child_main(&raw mut args as *mut rt::c_void));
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
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_3, basic_string<i8>);
                let t_4: i32 = 1343;
                rt::temp!(t_5, basic_string<i8>);
                rt::temp!(t_6, basic_string<i8>);
                rt::temp!(t_7, basic_string<i8>);
                rt::temp!(t_8, basic_string<i8>);
                rt::temp!(t_9, basic_string<i8>);
                add_move_str(
                    t_9.p(),
                    {
                        add_move_str(
                            t_8.p(),
                            {
                                add_move_str(
                                    t_7.p(),
                                    {
                                        add_move_move(
                                            t_6.p(),
                                            {
                                                add_move_str(
                                                    t_3.p(),
                                                    {
                                                        add_move_str(t_2.p(), {
                                        <basic_string<i8>>::construct_with_s(t.p(), c"CHECK failed: File ".as_ptr(), rt::zeroed!(allocator<i8>));
                                        t.live()
                                    }, c"../../third_party/googletest/src/googletest/src/gtest-death-test.cc".as_ptr());
                                                        t_2.live()
                                                    },
                                                    c", line ".as_ptr(),
                                                );
                                                t_3.live()
                                            },
                                            {
                                                streamable_to_string::<i32>(t_5.p(), &raw const t_4);
                                                t_5.live()
                                            },
                                        );
                                        t_6.live()
                                    },
                                    c": ".as_ptr(),
                                );
                                t_7.live()
                            },
                            c"sigaction(SIGPROF, &saved_sigprof_action, nullptr)".as_ptr(),
                        );
                        t_8.live()
                    },
                    c" != -1".as_ptr(),
                );
                death_test_abort(t_9.live())
            }
        }
        if !always_false() {
            break;
        }
    }
    loop {
        if !is_true(child_pid != -1) {
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_3, basic_string<i8>);
                let t_4: i32 = 1346;
                rt::temp!(t_5, basic_string<i8>);
                rt::temp!(t_6, basic_string<i8>);
                rt::temp!(t_7, basic_string<i8>);
                rt::temp!(t_8, basic_string<i8>);
                add_move_str(
                    t_8.p(),
                    {
                        add_move_str(
                            t_7.p(),
                            {
                                add_move_move(
                                    t_6.p(),
                                    {
                                        add_move_str(
                                            t_3.p(),
                                            {
                                                add_move_str(t_2.p(), {
                                    <basic_string<i8>>::construct_with_s(t.p(), c"CHECK failed: File ".as_ptr(), rt::zeroed!(allocator<i8>));
                                    t.live()
                                }, c"../../third_party/googletest/src/googletest/src/gtest-death-test.cc".as_ptr());
                                                t_2.live()
                                            },
                                            c", line ".as_ptr(),
                                        );
                                        t_3.live()
                                    },
                                    {
                                        streamable_to_string::<i32>(t_5.p(), &raw const t_4);
                                        t_5.live()
                                    },
                                );
                                t_6.live()
                            },
                            c": ".as_ptr(),
                        );
                        t_7.live()
                    },
                    c"child_pid != -1".as_ptr(),
                );
                death_test_abort(t_8.live())
            }
        }
        if !always_false() {
            break;
        }
    }
    child_pid
}

pub static STACK_GROWS_DOWN: rt::Late<bool> = rt::Late::zeroed();

pub static STACK_GROWS_DOWN_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl ExecDeathTest {
    /// The assume_role process for a fork-and-exec death test.  It re-executes the
    /// main program from the beginning, setting the --gtest_filter
    /// and --gtest_internal_run_death_test flags to cause only the current
    /// death test to be re-run.
    pub unsafe fn assume_role(this: *mut Self) -> TestRole {
        let impl_ = get_unit_test_impl() as *const UnitTestImpl;
        let flag = UnitTestImpl::internal_run_death_test_flag(impl_);
        let info = UnitTestImpl::current_test_info_const(impl_);
        let death_test_index = TestResult::death_test_count(TestInfo::result(info));
        if !flag.is_null() {
            DeathTestImpl::set_write_fd(this as *mut DeathTestImpl, InternalRunDeathTestFlag::write_fd(flag));
            return TestRole::EXECUTE_TEST;
        }
        let mut pipe_fd = rt::room!([i32; 2]);
        loop {
            if !is_true(pipe(&raw mut pipe_fd as *mut i32) != -1) {
                {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_5, basic_string<i8>);
                    rt::temp!(t_4, basic_string<i8>);
                    let t_6: i32 = 1367;
                    rt::temp!(t_7, basic_string<i8>);
                    rt::temp!(t_3, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_8, basic_string<i8>);
                    add_move_str(
                        t_8.p(),
                        {
                            add_move_str(
                                t_2.p(),
                                {
                                    add_move_move(
                                        t_3.p(),
                                        {
                                            add_move_str(
                                                t_4.p(),
                                                {
                                                    add_move_str(t_5.p(), {
                                        <basic_string<i8>>::construct_with_s(t.p(), c"CHECK failed: File ".as_ptr(), rt::zeroed!(allocator<i8>));
                                        t.live()
                                    }, c"../../third_party/googletest/src/googletest/src/gtest-death-test.cc".as_ptr());
                                                    t_5.live()
                                                },
                                                c", line ".as_ptr(),
                                            );
                                            t_4.live()
                                        },
                                        {
                                            streamable_to_string::<i32>(t_7.p(), &raw const t_6);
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
                    death_test_abort(t_8.live())
                }
            }
            if !always_false() {
                break;
            }
        }
        // Clear the close-on-exec flag on the write end of the pipe, lest
        // it be closed when the child process does an exec:
        loop {
            if !is_true(fcntl_2(pipe_fd[1], 2, 0) != -1) {
                {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, basic_string<i8>);
                    let t_4: i32 = 1370;
                    rt::temp!(t_5, basic_string<i8>);
                    rt::temp!(t_6, basic_string<i8>);
                    rt::temp!(t_7, basic_string<i8>);
                    rt::temp!(t_8, basic_string<i8>);
                    add_move_str(
                        t_8.p(),
                        {
                            add_move_str(
                                t_7.p(),
                                {
                                    add_move_move(
                                        t_6.p(),
                                        {
                                            add_move_str(
                                                t_3.p(),
                                                {
                                                    add_move_str(t_2.p(), {
                                        <basic_string<i8>>::construct_with_s(t.p(), c"CHECK failed: File ".as_ptr(), rt::zeroed!(allocator<i8>));
                                        t.live()
                                    }, c"../../third_party/googletest/src/googletest/src/gtest-death-test.cc".as_ptr());
                                                    t_2.live()
                                                },
                                                c", line ".as_ptr(),
                                            );
                                            t_3.live()
                                        },
                                        {
                                            streamable_to_string::<i32>(t_5.p(), &raw const t_4);
                                            t_5.live()
                                        },
                                    );
                                    t_6.live()
                                },
                                c": ".as_ptr(),
                            );
                            t_7.live()
                        },
                        c"fcntl(pipe_fd[1], F_SETFD, 0) != -1".as_ptr(),
                    );
                    death_test_abort(t_8.live())
                }
            }
            if !always_false() {
                break;
            }
        }
        let mut filter_flag = rt::room!(basic_string<i8>);
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            add_move_str(
                t_5.p(),
                {
                    add_move_str(
                        t_4.p(),
                        {
                            add_move_str(
                                t_3.p(),
                                {
                                    add_move_str(
                                        t_2.p(),
                                        {
                                            <basic_string<i8>>::construct_with_s(
                                                t.p(),
                                                c"--".as_ptr(),
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t.live()
                                        },
                                        c"gtest_".as_ptr(),
                                    );
                                    t_2.live()
                                },
                                c"filter=".as_ptr(),
                            );
                            t_3.live()
                        },
                        TestInfo::test_suite_name(info),
                    );
                    t_4.live()
                },
                c".".as_ptr(),
            );
            add_move_str(&raw mut filter_flag, t_5.live(), TestInfo::name(info));
        }
        let _filter_flag = rt::guard(&raw mut filter_flag);
        let mut internal_flag = rt::room!(basic_string<i8>);
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_7, basic_string<i8>);
            rt::temp!(t_8, basic_string<i8>);
            rt::temp!(t_9, basic_string<i8>);
            rt::temp!(t_10, basic_string<i8>);
            rt::temp!(t_11, basic_string<i8>);
            rt::temp!(t_12, basic_string<i8>);
            add_move_str(
                t_11.p(),
                {
                    add_move_move(
                        t_10.p(),
                        {
                            add_move_str(
                                t_8.p(),
                                {
                                    add_move_move(
                                        t_7.p(),
                                        {
                                            add_move_str(
                                                t_5.p(),
                                                {
                                                    add_move_str(
                                                        t_4.p(),
                                                        {
                                                            add_move_str(
                                                                t_3.p(),
                                                                {
                                                                    add_move_str(
                                                                        t_2.p(),
                                                                        {
                                                                            <basic_string<i8>>::construct_with_s(
                                                                                t.p(),
                                                                                c"--".as_ptr(),
                                                                                rt::zeroed!(allocator<i8>),
                                                                            );
                                                                            t.live()
                                                                        },
                                                                        c"gtest_".as_ptr(),
                                                                    );
                                                                    t_2.live()
                                                                },
                                                                c"internal_run_death_test=".as_ptr(),
                                                            );
                                                            t_3.live()
                                                        },
                                                        (*this).file,
                                                    );
                                                    t_4.live()
                                                },
                                                c"|".as_ptr(),
                                            );
                                            t_5.live()
                                        },
                                        {
                                            streamable_to_string::<i32>(t_6.p(), &raw const (*this).line);
                                            t_6.live()
                                        },
                                    );
                                    t_7.live()
                                },
                                c"|".as_ptr(),
                            );
                            t_8.live()
                        },
                        {
                            streamable_to_string::<i32>(t_9.p(), &raw const death_test_index);
                            t_9.live()
                        },
                    );
                    t_10.live()
                },
                c"|".as_ptr(),
            );
            add_move_move(&raw mut internal_flag, t_11.live(), {
                streamable_to_string::<i32>(t_12.p(), &raw const pipe_fd[1]);
                t_12.live()
            });
        }
        let _internal_flag = rt::guard(&raw mut internal_flag);
        let mut args = rt::room!(VectorStringAllocator);
        Self::get_argvs_for_death_test_child_process(&raw mut args);
        let _args = rt::guard(&raw mut args);
        VectorStringAllocator::push_back_string_basic_string_2(&raw mut args, &raw const filter_flag);
        VectorStringAllocator::push_back_string_basic_string_2(&raw mut args, &raw const internal_flag);
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
            DeathTest::set_last_death_test_message(t.live());
        }
        capture_stderr();
        // See the comment in NoExecDeathTest::assume_role for why the next line
        // is necessary.
        flush_info_log();
        rt::object!(VectorI8PtrAllocator, argv = create_argv_from_args(&raw mut args));
        let child_pid = exec_death_test_spawn_child(VectorI8PtrAllocator::data(argv), pipe_fd[0]);
        loop {
            let mut gtest_retval: i32 = 0;
            loop {
                gtest_retval = imports::close(pipe_fd[1]);
                if !(gtest_retval == -1 && *__errno_location() == 4) {
                    break;
                }
            }
            if gtest_retval == -1 {
                {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, basic_string<i8>);
                    let t_4: i32 = 1393;
                    rt::temp!(t_5, basic_string<i8>);
                    rt::temp!(t_6, basic_string<i8>);
                    rt::temp!(t_7, basic_string<i8>);
                    rt::temp!(t_8, basic_string<i8>);
                    rt::temp!(t_9, basic_string<i8>);
                    add_move_str(
                        t_9.p(),
                        {
                            add_move_str(
                                t_8.p(),
                                {
                                    add_move_str(
                                        t_7.p(),
                                        {
                                            add_move_move(
                                                t_6.p(),
                                                {
                                                    add_move_str(
                                                        t_3.p(),
                                                        {
                                                            add_move_str(t_2.p(), {
                                            <basic_string<i8>>::construct_with_s(t.p(), c"CHECK failed: File ".as_ptr(), rt::zeroed!(allocator<i8>));
                                            t.live()
                                        }, c"../../third_party/googletest/src/googletest/src/gtest-death-test.cc".as_ptr());
                                                            t_2.live()
                                                        },
                                                        c", line ".as_ptr(),
                                                    );
                                                    t_3.live()
                                                },
                                                {
                                                    streamable_to_string::<i32>(t_5.p(), &raw const t_4);
                                                    t_5.live()
                                                },
                                            );
                                            t_6.live()
                                        },
                                        c": ".as_ptr(),
                                    );
                                    t_7.live()
                                },
                                c"close(pipe_fd[1])".as_ptr(),
                            );
                            t_8.live()
                        },
                        c" != -1".as_ptr(),
                    );
                    death_test_abort(t_9.live())
                }
            }
            if !always_false() {
                break;
            }
        }
        ForkingDeathTest::set_child_pid(this as *mut ForkingDeathTest, child_pid);
        DeathTestImpl::set_read_fd(this as *mut DeathTestImpl, pipe_fd[0]);
        DeathTestImpl::set_spawned(this as *mut DeathTestImpl, true);
        TestRole::OVERSEE_TEST
    }
}

impl DefaultDeathTestFactory {
    /// Creates a concrete DeathTest-derived class that depends on the
    /// --gtest_death_test_style flag, and sets the pointer pointed to
    /// by the "test" argument to its address.  If the test should be
    /// skipped, sets that pointer to NULL.  Returns true, unless the
    /// flag is set to an invalid value.
    pub unsafe fn create(
        this: *mut Self,
        statement: *const i8,
        matcher: *mut MatcherString,
        file: *const i8,
        line: i32,
        test: *mut *mut DeathTest,
    ) -> bool {
        let impl_ = get_unit_test_impl();
        let flag = UnitTestImpl::internal_run_death_test_flag(impl_);
        let death_test_index = TestInfo::increment_death_test_count(UnitTestImpl::current_test_info(impl_));
        if !flag.is_null() {
            if death_test_index > InternalRunDeathTestFlag::index(flag) {
                {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, basic_string<i8>);
                    let mut t_5 = rt::room!(i32);
                    rt::temp!(t_6, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_7, basic_string<i8>);
                    add_move_str(
                        t_7.p(),
                        {
                            add_move_move(
                                t_2.p(),
                                {
                                    add_move_str(
                                        t_3.p(),
                                        {
                                            add_str_move(t_4.p(), c"Death test count (".as_ptr(), {
                                                streamable_to_string::<i32>(t.p(), &raw const death_test_index);
                                                t.live()
                                            });
                                            t_4.live()
                                        },
                                        c") somehow exceeded expected maximum (".as_ptr(),
                                    );
                                    t_3.live()
                                },
                                {
                                    streamable_to_string::<i32>(t_6.p(), {
                                        t_5 = InternalRunDeathTestFlag::index(flag);
                                        &raw const t_5
                                    });
                                    t_6.live()
                                },
                            );
                            t_2.live()
                        },
                        c")".as_ptr(),
                    );
                    DeathTest::set_last_death_test_message(t_7.live());
                }
                return false;
            }
            if !(eq_str(InternalRunDeathTestFlag::file(flag), file)
                && InternalRunDeathTestFlag::line(flag) == line
                && InternalRunDeathTestFlag::index(flag) == death_test_index)
            {
                *test = std::ptr::null_mut::<DeathTest>();
                return true;
            }
        }
        // GTEST_OS_WINDOWS
        if eq_str(FLAGS_GTEST_DEATH_TEST_STYLE.p(), c"threadsafe".as_ptr()) {
            {
                rt::temp!(t, MatcherString);
                let p = rt::operator_new(size_of::<ExecDeathTest>()) as *mut ExecDeathTest;
                *t.p() = MatcherString::new_move(matcher);
                ExecDeathTest::construct(p, statement, t.live(), file, line);
                *test = p as *mut DeathTest;
            }
        } else if eq_str(FLAGS_GTEST_DEATH_TEST_STYLE.p(), c"fast".as_ptr()) {
            {
                rt::temp!(t, MatcherString);
                let p = rt::operator_new(size_of::<NoExecDeathTest>()) as *mut NoExecDeathTest;
                *t.p() = MatcherString::new_move(matcher);
                NoExecDeathTest::construct(p, statement, t.live());
                *test = &raw mut (*p).base.base;
            }
        } else {
            // NOLINT - this is more readable than unbalanced brackets inside #if.
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                add_move_str(
                    t_2.p(),
                    {
                        add_str(t.p(), c"Unknown death test style \"".as_ptr(), FLAGS_GTEST_DEATH_TEST_STYLE.p());
                        t.live()
                    },
                    c"\" encountered".as_ptr(),
                );
                DeathTest::set_last_death_test_message(t_2.live());
            }
            return false;
        }
        true
    }
}

/// Returns a newly created InternalRunDeathTestFlag object with fields
/// initialized from the GTEST_FLAG(internal_run_death_test) flag if
/// the flag is specified; otherwise returns NULL.
pub unsafe fn parse_internal_run_death_test_flag() -> *mut InternalRunDeathTestFlag {
    if <basic_string<i8>>::empty(FLAGS_GTEST_INTERNAL_RUN_DEATH_TEST.p()) {
        return std::ptr::null_mut::<InternalRunDeathTestFlag>();
    }
    // GTEST_HAS_DEATH_TEST implies that we have ::std::string, so we
    // can use it here.
    let mut line: i32 = -1;
    let mut index: i32 = -1;
    rt::scoped!(VectorStringAllocator, fields = VectorStringAllocator::new());
    split_string(FLAGS_GTEST_INTERNAL_RUN_DEATH_TEST.p(), b'|' as i8, &raw mut fields);
    let mut write_fd: i32 = -1;
    if VectorStringAllocator::size(&raw const fields) != 4
        || !parse_natural_number(VectorStringAllocator::index(&raw mut fields, 1), &raw mut line)
        || !parse_natural_number(VectorStringAllocator::index(&raw mut fields, 2), &raw mut index)
        || !parse_natural_number(VectorStringAllocator::index(&raw mut fields, 3), &raw mut write_fd)
    {
        {
            rt::temp!(t, basic_string<i8>);
            add_str(
                t.p(),
                c"Bad --gtest_internal_run_death_test flag: ".as_ptr(),
                FLAGS_GTEST_INTERNAL_RUN_DEATH_TEST.p(),
            );
            death_test_abort(t.live())
        }
    }
    let p = rt::operator_new(size_of::<InternalRunDeathTestFlag>()) as *mut InternalRunDeathTestFlag;
    InternalRunDeathTestFlag::construct(p, VectorStringAllocator::index(&raw mut fields, 0), line, index, write_fd);
    p
}
