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

use std::ptr;
use crate::imports;
use crate::imports::{
    __errno_location, _exit, chdir, clone_mut, execv, fcntl_2, fflush, fork, fputc, getpagesize, mmap, munmap, pipe,
    sigemptyset, stderr, waitpid,
};
use crate::lib::functional::less;
use crate::lib::memory::allocator;
use crate::lib::ostream::{print_str, print_string};
use crate::lib::sstream::ostringstream;
use crate::lib::string::{add_str, add_str_copy, add_string, add_string_string, eq_str, string};
use crate::lib::vector::vector;
use crate::lib::x86_64_linux_gnu::bits::sigaction::sigaction;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::UnitTest;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_death_test::{ExitedWithCode, KilledBySignal};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::MatcherString;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::{Message, streamable_to_string};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_death_test_internal::{
    DEATH_TEST_VTABLE, DeathTest, DeathTestAbortReason, DefaultDeathTestFactory, InternalRunDeathTestFlag, TestRole,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::always_false;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_port::{
    GTestLog, GTestLogSeverity, abort, close, fd_open, flush_info_log, read, str_error, write,
};
use crate::third_party::googletest::src::googletest::src::gtest::{is_true, split_string};
use crate::third_party::googletest::src::googletest::src::gtest_internal::{get_unit_test_impl, parse_natural_number};
use crate::third_party::googletest::src::googletest::src::gtest_port::{
    bool_from_g_test_env, capture_stderr, get_captured_stderr, get_injectable_argvs, get_thread_count,
    string_from_g_test_env,
};
use rt::{Place as _, Ptr, Text as _};

//
// This file implements death tests.

// Constants.

/// The default death test style.
///
/// This is defined in internal/gtest-port.h as "fast", but can be overridden by
/// a definition in internal/custom/gtest-port.h. The recommended value, which is
/// used internally at Google, is "threadsafe".
pub static DEFAULT_DEATH_TEST_STYLE: rt::Const<[i8; 5]> = rt::Const::new(rt::chars(b"fast"));

pub static FLAGS_GTEST_DEATH_TEST_STYLE: rt::Global<string> = rt::Global::zeroed();

pub unsafe fn start_flags_gtest_death_test_style() {
    *FLAGS_GTEST_DEATH_TEST_STYLE.p().m() = string::with_value(
        string_from_g_test_env(c"death_test_style".p(), DEFAULT_DEATH_TEST_STYLE.p().cast()),
        rt::zeroed!(allocator<i8>),
    );
    rt::at_exit!(FLAGS_GTEST_DEATH_TEST_STYLE.p());
}

pub static FLAGS_GTEST_DEATH_TEST_USE_FORK: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn start_flags_gtest_death_test_use_fork() {
    *FLAGS_GTEST_DEATH_TEST_USE_FORK.p().m() = bool_from_g_test_env(c"death_test_use_fork".p(), false);
}

pub static FLAGS_GTEST_INTERNAL_RUN_DEATH_TEST: rt::Global<string> = rt::Global::zeroed();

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
    if eq_str(FLAGS_GTEST_DEATH_TEST_STYLE.p(), c"threadsafe".p()) {
        !FLAGS_GTEST_INTERNAL_RUN_DEATH_TEST.p().empty()
    } else {
        *G_IN_FAST_DEATH_TEST_CHILD.p()
    }
}

impl ExitedWithCode {
    /// ExitedWithCode constructor.
    pub unsafe fn construct(&self, exit_code: i32) { self.m().exit_code = exit_code; }

    /// ExitedWithCode function-call operator.
    pub unsafe fn call(&self, exit_status: i32) -> bool {
        (exit_status & 0x7f) == 0 && (exit_status & 0xff00) >> 8 == self.exit_code
    }
}

impl KilledBySignal {
    /// KilledBySignal constructor.
    pub unsafe fn construct(&self, signum: i32) { self.m().signum = signum; }

    /// KilledBySignal function-call operator.
    pub unsafe fn call(&self, exit_status: i32) -> bool {
        ((exit_status & 0x7f) + 1) as i8 as i32 >> 1 > 0 && (exit_status & 0x7f) == self.signum
    }
}

// Utilities needed for death tests.

/// Generates a textual description of a given exit code, in the format
/// specified by wait(2).
pub unsafe fn exit_summary(ret: Ptr<string>, exit_code: i32) {
    rt::object!(m = Message::construct());
    if (exit_code & 0x7f) == 0 {
        m.shl_i8_array::<25>(Ptr::new(rt::literal(b"Exited with exit status \0"))).shl((exit_code & 0xff00) >> 8);
    } else if ((exit_code & 0x7f) + 1) as i8 as i32 >> 1 > 0 {
        m.shl_i8_array::<22>(Ptr::new(rt::literal(b"Terminated by signal \0"))).shl(exit_code & 0x7f);
    }
    if (exit_code & 0x80) != 0 {
        m.shl_i8_array::<15>(Ptr::new(rt::literal(b" (core dumped)\0")));
    }
    m.get_string(ret);
}

/// Returns true if exit_status describes a process that was terminated
/// by a signal, or exited normally with a nonzero exit code.
pub unsafe fn exited_unsuccessfully(exit_status: i32) -> bool {
    let t = rt::room!(ExitedWithCode);
    t.construct(0);
    !t.call(exit_status)
}

/// Generates a textual failure message when a death test finds more than
/// one thread running, or cannot determine the number of threads, prior
/// to executing the given statement.  It is the responsibility of the
/// caller not to pass a thread_count of 1.
pub unsafe fn death_test_thread_warning(ret: Ptr<string>, thread_count: usize) {
    rt::object!(msg = Message::construct());
    msg.shl_i8_array::<53>(Ptr::new(rt::literal(b"Death tests use fork(), which is unsafe particularly\0")))
        .shl_i8_array::<40>(Ptr::new(rt::literal(b" in a threaded context. For this test, \0")))
        .shl_i8_array::<12>(Ptr::new(rt::literal(b"Google Test\0")))
        .shl_i8_array::<2>(Ptr::new(rt::literal(b" \0")));
    if thread_count == 0 {
        msg.shl_i8_array::<39>(Ptr::new(rt::literal(b"couldn't detect the number of threads.\0")));
    } else {
        msg.shl_i8_array::<10>(Ptr::new(rt::literal(b"detected \0")))
            .shl(thread_count)
            .shl_i8_array::<10>(Ptr::new(rt::literal(b" threads.\0")));
    }
    msg.shl_i8_array::<93>(Ptr::new(rt::literal(
        b" See https://github.com/google/googletest/blob/main/docs/advanced.md#death-tests-and-threads\0",
    )))
    .shl_i8_array::<61>(Ptr::new(rt::literal(b" for more explanation and suggested solutions, especially if\0")))
    .shl_i8_array::<62>(Ptr::new(rt::literal(b" this is the last message you see before your test times out.\0")));
    msg.get_string(ret);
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

pub unsafe fn death_test_abort(message: Ptr<string>) -> ! {
    // On a POSIX system, this function may be called from a threadsafe-style
    // death test child process, which operates on a very small stack.  Use
    // the heap for any additional non-minuscule memory requirements.
    let flag = get_unit_test_impl().internal_run_death_test_flag();
    if !flag.is_null() {
        let parent = fd_open(flag.write_fd(), c"w".p());
        fputc(DEATH_TEST_INTERNAL_ERROR as i32, parent.raw());
        rt::fprintf(parent, c"%s".p(), rt::va!(message.c_str()));
        fflush(parent.raw());
        _exit(1)
    } else {
        rt::fprintf(*stderr.p(), c"%s".p(), rt::va!(message.c_str()));
        fflush((*stderr.p()).raw());
        abort()
    }
}

/// Returns the message describing the last system error in errno.
pub unsafe fn get_last_errno_description(ret: Ptr<string>) {
    *ret.m() = string::with_value(
        if *__errno_location() == 0 { Ptr::new(rt::EMPTY.as_ptr()) } else { str_error(*__errno_location()) },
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
            num_read = read(fd, buffer.cast(), 255);
            num_read
        } > 0
        {
            *buffer.cast::<i8>().offset(num_read as isize).m() = 0;
            error.shl_i8_array(buffer);
        }
        if !(num_read == -1 && *__errno_location() == 4) {
            break;
        }
    }
    if num_read == 0 {
        rt::temp!(t, GTestLog);
        t.p().construct(
            GTestLogSeverity::GTEST_FATAL,
            c"../../third_party/googletest/src/googletest/src/gtest-death-test.cc".p(),
            367,
        );
        let a = t.live().get_stream();
        rt::object!(string, t_2 = error.get_string());
        print_string(a, t_2);
    } else {
        let last_error = *__errno_location();
        rt::temp!(t, GTestLog);
        t.p().construct(
            GTestLogSeverity::GTEST_FATAL,
            c"../../third_party/googletest/src/googletest/src/gtest-death-test.cc".p(),
            370,
        );
        let a = print_str(t.live().get_stream(), c"Error while reading death test internal: ".p());
        rt::object!(string, t_2 = get_last_errno_description());
        print_str(print_str(print_string(a, t_2), c" [".p()).shl_i32(last_error), c"]".p());
    }
}

impl DeathTest {
    /// Death test constructor.  Increments the running death test count
    /// for the current test.
    pub unsafe fn construct(&self) {
        self.m().vptr = Ptr::new(rt::table!(DEATH_TEST_VTABLE));
        let info = get_unit_test_impl().current_test_info_mut();
        if info.is_null() {
            death_test_abort(Ptr::to(
                &mut rt::scoped(string::with_value(
                    c"Cannot run a death test outside of a TEST or TEST_F construct".p(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            ));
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
        statement: Ptr<i8>,
        matcher: Ptr<MatcherString>,
        file: Ptr<i8>,
        line: i32,
        test: Ptr<Ptr<Self>>,
    ) -> bool {
        get_unit_test_impl().death_test_factory().cast::<DefaultDeathTestFactory>().create(
            statement,
            Ptr::to(&mut rt::scoped(MatcherString::new_move(matcher)).0),
            file,
            line,
            test,
        )
    }

    /// Returns a human-readable outcome message regarding the outcome of
    /// the last death test.
    pub unsafe fn last_message() -> Ptr<i8> { LAST_DEATH_TEST_MESSAGE.p().c_str() }

    pub unsafe fn set_last_death_test_message(message: Ptr<string>) {
        LAST_DEATH_TEST_MESSAGE.p().assign_str_str_2(message);
    }
}

pub static LAST_DEATH_TEST_MESSAGE: rt::Global<string> = rt::Global::zeroed();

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
    pub statement: Ptr<i8>,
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

rt::derives!(DeathTestImpl, base: DeathTest);

impl DeathTestImpl {
    #[inline]
    pub unsafe fn construct(&self, a_statement: Ptr<i8>, matcher: Ptr<MatcherString>) {
        DeathTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(DEATH_TEST_IMPL_VTABLE));
        self.m().statement = a_statement;
        self.m().matcher = MatcherString::new_move(matcher);
        self.m().spawned = false;
        self.m().status = -1;
        self.m().outcome = DeathTestOutcome::IN_PROGRESS;
        self.m().read_fd = -1;
        self.m().write_fd = -1;
    }

    /// read_fd is expected to be closed and cleared by a derived class.
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(DEATH_TEST_IMPL_VTABLE));
        loop {
            if !is_true(self.read_fd == -1) {
                {
                    let mut t: i32 = 418;
                    rt::scoped!(
                        string,
                        t_7 = string::with_value(c"CHECK failed: File ".p(), rt::zeroed!(allocator<i8>))
                    );
                    rt::object!(
                        string,
                        t_5 = add_string(
                            t_7.p(),
                            c"../../third_party/googletest/src/googletest/src/gtest-death-test.cc".p()
                        )
                    );
                    rt::object!(string, t_4 = add_string(t_5, c", line ".p()));
                    rt::object!(string, t_6 = streamable_to_string::<i32, i32>(t.p()));
                    rt::object!(string, t_3 = add_string_string(t_4, t_6));
                    rt::object!(string, t_2 = add_string(t_3, c": ".p()));
                    rt::object!(string, t_8 = add_string(t_2, c"read_fd_ == -1".p()));
                    death_test_abort(t_8)
                }
            }
            if !always_false() {
                break;
            }
        }
        self.matcher.destroy();
        DeathTest::destroy(self);
    }

    #[inline]
    pub unsafe fn statement(&self) -> Ptr<i8> { self.statement }

    #[inline]
    pub unsafe fn spawned(&self) -> bool { self.spawned }

    #[inline]
    pub unsafe fn set_spawned(&self, is_spawned: bool) { self.m().spawned = is_spawned; }

    #[inline]
    pub unsafe fn status(&self) -> i32 { self.status }

    #[inline]
    pub unsafe fn set_status(&self, a_status: i32) { self.m().status = a_status; }

    #[inline]
    pub unsafe fn outcome(&self) -> DeathTestOutcome { self.outcome }

    #[inline]
    pub unsafe fn set_outcome(&self, an_outcome: DeathTestOutcome) { self.m().outcome = an_outcome; }

    #[inline]
    pub unsafe fn read_fd(&self) -> i32 { self.read_fd }

    #[inline]
    pub unsafe fn set_read_fd(&self, fd: i32) { self.m().read_fd = fd; }

    #[inline]
    pub unsafe fn write_fd(&self) -> i32 { self.write_fd }

    #[inline]
    pub unsafe fn set_write_fd(&self, fd: i32) { self.m().write_fd = fd; }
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
    pub get_error_logs: unsafe fn(*mut string, *mut DeathTestImpl),
}

pub static DEATH_TEST_IMPL_VTABLE: rt::Const<(rt::VTable<DeathTestImplVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DeathTestImplVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        assume_role: |p0| rt::pure_virtual(),
        wait: |p0| rt::pure_virtual(),
        passed: |p0, p1| unsafe { (*p0).passed(p1) },
        abort: |p0, p1| unsafe { (*p0).abort(DeathTestAbortReason::from_raw(p1)) },
        get_error_logs: |p0, p1| unsafe { (*p1).get_error_logs(Ptr::new(p0)) },
    },
},));

impl DeathTestImpl {
    /// Called in the parent process only. Reads the result code of the death
    /// test child process via a pipe, interprets it to set the outcome
    /// member, and closes read_fd.  Outputs diagnostics and terminates in
    /// case of unexpected codes.
    pub unsafe fn read_and_interpret_status_byte(&self) {
        let mut flag: i8 = 0;
        let mut bytes_read: i32 = 0;
        // The read() here blocks until data is available (signifying the
        // failure of the death test) or until the pipe is closed (signifying
        // its success), so it's okay to call this in the parent before
        // the child process has exited.
        loop {
            bytes_read = read(self.read_fd(), flag.p().cast(), 1);
            if !(bytes_read == -1 && *__errno_location() == 4) {
                break;
            }
        }
        if bytes_read == 0 {
            self.set_outcome(DeathTestOutcome::DIED);
        } else if bytes_read == 1 {
            match flag {
                DEATH_TEST_RETURNED => {
                    self.set_outcome(DeathTestOutcome::RETURNED);
                }
                DEATH_TEST_THREW => {
                    self.set_outcome(DeathTestOutcome::THREW);
                }
                DEATH_TEST_LIVED => {
                    self.set_outcome(DeathTestOutcome::LIVED);
                }
                DEATH_TEST_INTERNAL_ERROR => {
                    fail_from_internal_error(self.read_fd()); // Does not return.
                }
                _ => {
                    rt::temp!(t, GTestLog);
                    t.p().construct(
                        GTestLogSeverity::GTEST_FATAL,
                        c"../../third_party/googletest/src/googletest/src/gtest-death-test.cc".p(),
                        499,
                    );
                    print_str(
                        print_str(
                            print_str(t.live().get_stream(), c"Death test child process reported ".p()),
                            c"unexpected status byte (".p(),
                        )
                        .shl_u32(flag as u32),
                        c")".p(),
                    );
                }
            }
        } else {
            rt::temp!(t, GTestLog);
            t.p().construct(
                GTestLogSeverity::GTEST_FATAL,
                c"../../third_party/googletest/src/googletest/src/gtest-death-test.cc".p(),
                504,
            );
            let a = print_str(t.live().get_stream(), c"Read from death test child process failed: ".p());
            rt::object!(string, t_2 = get_last_errno_description());
            print_string(a, t_2);
        }
        loop {
            let mut gtest_retval: i32 = 0;
            loop {
                gtest_retval = close(self.read_fd());
                if !(gtest_retval == -1 && *__errno_location() == 4) {
                    break;
                }
            }
            if gtest_retval == -1 {
                {
                    let mut t: i32 = 507;
                    rt::scoped!(
                        string,
                        t_2 = string::with_value(c"CHECK failed: File ".p(), rt::zeroed!(allocator<i8>))
                    );
                    rt::object!(
                        string,
                        t_3 = add_string(
                            t_2.p(),
                            c"../../third_party/googletest/src/googletest/src/gtest-death-test.cc".p()
                        )
                    );
                    rt::object!(string, t_8 = add_string(t_3, c", line ".p()));
                    rt::object!(string, t_9 = streamable_to_string::<i32, i32>(t.p()));
                    rt::object!(string, t_7 = add_string_string(t_8, t_9));
                    rt::object!(string, t_6 = add_string(t_7, c": ".p()));
                    rt::object!(string, t_5 = add_string(t_6, c"posix::Close(read_fd())".p()));
                    rt::object!(string, t_4 = add_string(t_5, c" != -1".p()));
                    death_test_abort(t_4)
                }
            }
            if !always_false() {
                break;
            }
        }
        self.set_read_fd(-1);
    }

    /// Returns stderr output from the child process.
    pub unsafe fn get_error_logs(&self, ret: Ptr<string>) { get_captured_stderr(ret); }

    /// Signals that the death test code which should have exited, didn't.
    /// Should be called only in a death test child process.
    /// Writes a status byte to the child's status file descriptor, then
    /// calls _Exit(1).
    pub unsafe fn abort(&self, reason: DeathTestAbortReason) {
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
                gtest_retval = write(self.write_fd(), status_ch.p().cast(), 1);
                if !(gtest_retval == -1 && *__errno_location() == 4) {
                    break;
                }
            }
            if gtest_retval == -1 {
                {
                    let mut t: i32 = 525;
                    rt::scoped!(
                        string,
                        t_8 = string::with_value(c"CHECK failed: File ".p(), rt::zeroed!(allocator<i8>))
                    );
                    rt::object!(
                        string,
                        t_6 = add_string(
                            t_8.p(),
                            c"../../third_party/googletest/src/googletest/src/gtest-death-test.cc".p()
                        )
                    );
                    rt::object!(string, t_5 = add_string(t_6, c", line ".p()));
                    rt::object!(string, t_7 = streamable_to_string::<i32, i32>(t.p()));
                    rt::object!(string, t_4 = add_string_string(t_5, t_7));
                    rt::object!(string, t_3 = add_string(t_4, c": ".p()));
                    rt::object!(string, t_2 = add_string(t_3, c"posix::Write(write_fd(), &status_ch, 1)".p()));
                    rt::object!(string, t_9 = add_string(t_2, c" != -1".p()));
                    death_test_abort(t_9)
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
pub unsafe fn format_death_test_output(ret: Ptr<string>, output: Ptr<string>) {
    *ret.m() = string::new();
    let _ret = rt::guard(ret);
    let mut at: usize = 0;
    loop {
        let line_end = output.find_2(b'\n' as i8, at);
        ret.add_assign_2(c"[  DEATH   ] ".p());
        if line_end == usize::MAX {
            {
                rt::object!(string, t = output.substr(at, usize::MAX));
                ret.add_assign(t);
            }
            break;
        }
        {
            rt::object!(string, t = output.substr(at, line_end.wrapping_add(1).wrapping_sub(at)));
            ret.add_assign(t);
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
    pub unsafe fn passed(&self, status_ok: bool) -> bool {
        if !self.spawned() {
            return false;
        }
        rt::local!(error_message, string);
        self.get_error_logs(error_message);
        let _error_message = rt::guard(error_message);
        let mut success = false;
        rt::object!(buffer = Message::construct());
        buffer
            .shl_i8_array::<13>(Ptr::new(rt::literal(b"Death test: \0")))
            .shl_4(self.statement())
            .shl_i8_array::<2>(Ptr::new(rt::literal(b"\n\0")));
        match self.outcome() {
            DeathTestOutcome::LIVED => {
                rt::temp!(t, string);
                buffer
                    .shl_i8_array::<28>(Ptr::new(rt::literal(b"    Result: failed to die.\n\0")))
                    .shl_i8_array::<13>(Ptr::new(rt::literal(b" Error msg:\n\0")))
                    .shl_string({
                        format_death_test_output(t.p(), error_message);
                        t.live()
                    });
            }
            DeathTestOutcome::THREW => {
                rt::temp!(t, string);
                buffer
                    .shl_i8_array::<33>(Ptr::new(rt::literal(b"    Result: threw an exception.\n\0")))
                    .shl_i8_array::<13>(Ptr::new(rt::literal(b" Error msg:\n\0")))
                    .shl_string({
                        format_death_test_output(t.p(), error_message);
                        t.live()
                    });
            }
            DeathTestOutcome::RETURNED => {
                rt::temp!(t, string);
                buffer
                    .shl_i8_array::<47>(Ptr::new(rt::literal(b"    Result: illegal return in test statement.\n\0")))
                    .shl_i8_array::<13>(Ptr::new(rt::literal(b" Error msg:\n\0")))
                    .shl_string({
                        format_death_test_output(t.p(), error_message);
                        t.live()
                    });
            }
            DeathTestOutcome::DIED => {
                if status_ok {
                    if self.matcher.matches(error_message) {
                        success = true;
                    } else {
                        rt::object!(stream = ostringstream::construct());
                        self.matcher.describe_to(stream.cast());
                        rt::temp!(t, string);
                        rt::temp!(t_2, string);
                        buffer
                            .shl_i8_array::<47>(Ptr::new(rt::literal(
                                b"    Result: died but not with expected error.\n\0",
                            )))
                            .shl_i8_array::<13>(Ptr::new(rt::literal(b"  Expected: \0")))
                            .shl_string({
                                stream.str(t.p());
                                t.live()
                            })
                            .shl_i8_array::<2>(Ptr::new(rt::literal(b"\n\0")))
                            .shl_i8_array::<13>(Ptr::new(rt::literal(b"Actual msg:\n\0")))
                            .shl_string({
                                format_death_test_output(t_2.p(), error_message);
                                t_2.live()
                            });
                    }
                } else {
                    rt::temp!(t, string);
                    rt::temp!(t_2, string);
                    buffer
                        .shl_i8_array::<51>(Ptr::new(rt::literal(
                            b"    Result: died but not with expected exit code:\n\0",
                        )))
                        .shl_i8_array::<13>(Ptr::new(rt::literal(b"            \0")))
                        .shl_string({
                            exit_summary(t.p(), self.status());
                            t.live()
                        })
                        .shl_i8_array::<2>(Ptr::new(rt::literal(b"\n\0")))
                        .shl_i8_array::<13>(Ptr::new(rt::literal(b"Actual msg:\n\0")))
                        .shl_string({
                            format_death_test_output(t_2.p(), error_message);
                            t_2.live()
                        });
                }
            }
            DeathTestOutcome::IN_PROGRESS => {
                rt::temp!(t, GTestLog);
                t.p().construct(
                    GTestLogSeverity::GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/src/gtest-death-test.cc".p(),
                    622,
                );
                print_str(t.live().get_stream(), c"DeathTest::Passed somehow called before conclusion of test".p());
            }
        }
        {
            rt::object!(string, t = buffer.get_string());
            DeathTest::set_last_death_test_message(t);
        }
        success
    }
}

/// Note: The return value points into args, so the return value's lifetime is
/// bound to that of args.
pub unsafe fn create_argv_from_args(
    ret: Ptr<vector<Ptr<i8>, allocator<Ptr<i8>>>>,
    args: Ptr<vector<string, allocator<string>>>,
) {
    *ret.m() = vector::new();
    let _result = rt::guard(ret);
    ret.reserve(args.size().wrapping_add(1));
    for arg in rt::each(args.begin_mut().__i, args.end_mut().__i) {
        ret.push_back_move(arg.index_mut(0));
    }
    ret.push_back_move(Ptr::null()); // Extra null terminator.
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
    pub statement: Ptr<i8>,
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

rt::derives!(ForkingDeathTest, base: DeathTest);

impl ForkingDeathTest {
    #[inline]
    pub unsafe fn destroy(&self) { self.p().cast::<DeathTestImpl>().destroy(); }

    #[inline]
    pub unsafe fn set_child_pid(&self, child_pid: i32) { self.m().child_pid = child_pid; }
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
    pub get_error_logs: unsafe fn(*mut string, *mut ForkingDeathTest),
}

pub static FORKING_DEATH_TEST_VTABLE: rt::Const<(rt::VTable<ForkingDeathTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ForkingDeathTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        assume_role: |p0| rt::pure_virtual(),
        wait: |p0| unsafe { (*p0).wait() },
        passed: |p0, p1| unsafe { Ptr::new(p0 as *mut DeathTestImpl).passed(p1) },
        abort: |p0, p1| unsafe { Ptr::new(p0 as *mut DeathTestImpl).abort(DeathTestAbortReason::from_raw(p1)) },
        get_error_logs: |p0, p1| unsafe { Ptr::new(p1 as *mut DeathTestImpl).get_error_logs(Ptr::new(p0)) },
    },
},));

impl ForkingDeathTest {
    /// Constructs a ForkingDeathTest.
    pub unsafe fn construct(&self, a_statement: Ptr<i8>, matcher: Ptr<MatcherString>) {
        self.p()
            .cast::<DeathTestImpl>()
            .construct(a_statement, Ptr::to(&mut rt::scoped(MatcherString::new_move(matcher)).0));
        self.m().vptr = Ptr::new(rt::table!(FORKING_DEATH_TEST_VTABLE));
        self.m().child_pid = -1;
    }

    /// All of these virtual functions are inherited from DeathTest.
    /// Waits for the child in a death test to exit, returning its exit
    /// status, or 0 if no child process exists.  As a side effect, sets the
    /// outcome data member.
    pub unsafe fn wait(&self) -> i32 {
        if !self.p().cast::<DeathTestImpl>().spawned() {
            return 0;
        }
        self.p().cast::<DeathTestImpl>().read_and_interpret_status_byte();
        let mut status_value: i32 = 0;
        loop {
            let mut gtest_retval: i32 = 0;
            loop {
                gtest_retval = waitpid(self.child_pid, status_value.p().raw(), 0);
                if !(gtest_retval == -1 && *__errno_location() == 4) {
                    break;
                }
            }
            if gtest_retval == -1 {
                {
                    let mut t: i32 = 1085;
                    rt::scoped!(
                        string,
                        t_8 = string::with_value(c"CHECK failed: File ".p(), rt::zeroed!(allocator<i8>))
                    );
                    rt::object!(
                        string,
                        t_6 = add_string(
                            t_8.p(),
                            c"../../third_party/googletest/src/googletest/src/gtest-death-test.cc".p()
                        )
                    );
                    rt::object!(string, t_5 = add_string(t_6, c", line ".p()));
                    rt::object!(string, t_7 = streamable_to_string::<i32, i32>(t.p()));
                    rt::object!(string, t_4 = add_string_string(t_5, t_7));
                    rt::object!(string, t_3 = add_string(t_4, c": ".p()));
                    rt::object!(string, t_2 = add_string(t_3, c"waitpid(child_pid_, &status_value, 0)".p()));
                    rt::object!(string, t_9 = add_string(t_2, c" != -1".p()));
                    death_test_abort(t_9)
                }
            }
            if !always_false() {
                break;
            }
        }
        self.p().cast::<DeathTestImpl>().set_status(status_value);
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

rt::derives!(NoExecDeathTest, base: ForkingDeathTest);

impl NoExecDeathTest {
    #[inline]
    pub unsafe fn destroy(&self) { ForkingDeathTest::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, a_statement: Ptr<i8>, matcher: Ptr<MatcherString>) {
        ForkingDeathTest::construct(self, a_statement, Ptr::to(&mut rt::scoped(MatcherString::new_move(matcher)).0));
        self.m().vptr = Ptr::new(rt::table!(NO_EXEC_DEATH_TEST_VTABLE));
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
    pub get_error_logs: unsafe fn(*mut string, *mut NoExecDeathTest),
}

pub static NO_EXEC_DEATH_TEST_VTABLE: rt::Const<(rt::VTable<NoExecDeathTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: NoExecDeathTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        assume_role: |p0| unsafe { (*p0).assume_role() as u32 },
        wait: |p0| unsafe { Ptr::new(p0 as *mut ForkingDeathTest).wait() },
        passed: |p0, p1| unsafe { Ptr::new(p0 as *mut DeathTestImpl).passed(p1) },
        abort: |p0, p1| unsafe { Ptr::new(p0 as *mut DeathTestImpl).abort(DeathTestAbortReason::from_raw(p1)) },
        get_error_logs: |p0, p1| unsafe { Ptr::new(p1 as *mut DeathTestImpl).get_error_logs(Ptr::new(p0)) },
    },
},));

impl NoExecDeathTest {
    /// The assume_role process for a fork-and-run death test.  It implements a
    /// straightforward fork, with a simple pipe to transmit the status byte.
    pub unsafe fn assume_role(&self) -> TestRole {
        let thread_count = get_thread_count();
        if thread_count != 1 {
            rt::temp!(t, GTestLog);
            t.p().construct(
                GTestLogSeverity::GTEST_WARNING,
                c"../../third_party/googletest/src/googletest/src/gtest-death-test.cc".p(),
                1104,
            );
            let a = t.live().get_stream();
            rt::object!(string, t_2 = death_test_thread_warning(thread_count));
            print_string(a, t_2);
        }
        let mut pipe_fd = rt::room!([i32; 2]);
        loop {
            if !is_true(pipe(pipe_fd.p().raw() as *mut i32) != -1) {
                {
                    let mut t: i32 = 1108;
                    rt::scoped!(
                        string,
                        t_2 = string::with_value(c"CHECK failed: File ".p(), rt::zeroed!(allocator<i8>))
                    );
                    rt::object!(
                        string,
                        t_7 = add_string(
                            t_2.p(),
                            c"../../third_party/googletest/src/googletest/src/gtest-death-test.cc".p()
                        )
                    );
                    rt::object!(string, t_6 = add_string(t_7, c", line ".p()));
                    rt::object!(string, t_8 = streamable_to_string::<i32, i32>(t.p()));
                    rt::object!(string, t_5 = add_string_string(t_6, t_8));
                    rt::object!(string, t_4 = add_string(t_5, c": ".p()));
                    rt::object!(string, t_3 = add_string(t_4, c"pipe(pipe_fd) != -1".p()));
                    death_test_abort(t_3)
                }
            }
            if !always_false() {
                break;
            }
        }
        DeathTest::set_last_death_test_message(Ptr::to(
            &mut rt::scoped(string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>))).0,
        ));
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
                    let mut t: i32 = 1122;
                    rt::scoped!(
                        string,
                        t_2 = string::with_value(c"CHECK failed: File ".p(), rt::zeroed!(allocator<i8>))
                    );
                    rt::object!(
                        string,
                        t_3 = add_string(
                            t_2.p(),
                            c"../../third_party/googletest/src/googletest/src/gtest-death-test.cc".p()
                        )
                    );
                    rt::object!(string, t_4 = add_string(t_3, c", line ".p()));
                    rt::object!(string, t_5 = streamable_to_string::<i32, i32>(t.p()));
                    rt::object!(string, t_6 = add_string_string(t_4, t_5));
                    rt::object!(string, t_7 = add_string(t_6, c": ".p()));
                    rt::object!(string, t_8 = add_string(t_7, c"child_pid != -1".p()));
                    death_test_abort(t_8)
                }
            }
            if !always_false() {
                break;
            }
        }
        self.set_child_pid(child_pid);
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
                        let mut t: i32 = 1125;
                        rt::scoped!(
                            string,
                            t_2 = string::with_value(c"CHECK failed: File ".p(), rt::zeroed!(allocator<i8>))
                        );
                        rt::object!(
                            string,
                            t_3 = add_string(
                                t_2.p(),
                                c"../../third_party/googletest/src/googletest/src/gtest-death-test.cc".p()
                            )
                        );
                        rt::object!(string, t_4 = add_string(t_3, c", line ".p()));
                        rt::object!(string, t_5 = streamable_to_string::<i32, i32>(t.p()));
                        rt::object!(string, t_6 = add_string_string(t_4, t_5));
                        rt::object!(string, t_7 = add_string(t_6, c": ".p()));
                        rt::object!(string, t_8 = add_string(t_7, c"close(pipe_fd[0])".p()));
                        rt::object!(string, t_9 = add_string(t_8, c" != -1".p()));
                        death_test_abort(t_9)
                    }
                }
                if !always_false() {
                    break;
                }
            }
            self.p().cast::<DeathTestImpl>().set_write_fd(pipe_fd[1]);
            // Redirects all logging to stderr in the child process to prevent
            // concurrent writes to the log files.  We capture stderr in the parent
            // process and append the child process' output to a log.
            // Event forwarding to the listeners of event listener API mush be shut
            // down in death test subprocesses.
            get_unit_test_impl().listeners().suppress_event_forwarding(true);
            *G_IN_FAST_DEATH_TEST_CHILD.p().m() = true;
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
                        let mut t: i32 = 1137;
                        rt::scoped!(
                            string,
                            t_2 = string::with_value(c"CHECK failed: File ".p(), rt::zeroed!(allocator<i8>))
                        );
                        rt::object!(
                            string,
                            t_3 = add_string(
                                t_2.p(),
                                c"../../third_party/googletest/src/googletest/src/gtest-death-test.cc".p()
                            )
                        );
                        rt::object!(string, t_4 = add_string(t_3, c", line ".p()));
                        rt::object!(string, t_5 = streamable_to_string::<i32, i32>(t.p()));
                        rt::object!(string, t_6 = add_string_string(t_4, t_5));
                        rt::object!(string, t_7 = add_string(t_6, c": ".p()));
                        rt::object!(string, t_8 = add_string(t_7, c"close(pipe_fd[1])".p()));
                        rt::object!(string, t_9 = add_string(t_8, c" != -1".p()));
                        death_test_abort(t_9)
                    }
                }
                if !always_false() {
                    break;
                }
            }
            self.p().cast::<DeathTestImpl>().set_read_fd(pipe_fd[0]);
            self.p().cast::<DeathTestImpl>().set_spawned(true);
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
    pub file: Ptr<i8>,
    /// The line number on which the death test is located.
    pub line: i32,
}

rt::derives!(ExecDeathTest, base: ForkingDeathTest);

impl ExecDeathTest {
    #[inline]
    pub unsafe fn destroy(&self) { ForkingDeathTest::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, a_statement: Ptr<i8>, matcher: Ptr<MatcherString>, file: Ptr<i8>, line: i32) {
        ForkingDeathTest::construct(self, a_statement, Ptr::to(&mut rt::scoped(MatcherString::new_move(matcher)).0));
        self.m().vptr = Ptr::new(rt::table!(EXEC_DEATH_TEST_VTABLE));
        self.m().file = file;
        self.m().line = line;
    }

    #[inline]
    pub unsafe fn get_argvs_for_death_test_child_process(ret: Ptr<vector<string, allocator<string>>>) {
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
    pub get_error_logs: unsafe fn(*mut string, *mut ExecDeathTest),
}

pub static EXEC_DEATH_TEST_VTABLE: rt::Const<(rt::VTable<ExecDeathTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ExecDeathTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        assume_role: |p0| unsafe { (*p0).assume_role() as u32 },
        wait: |p0| unsafe { Ptr::new(p0 as *mut ForkingDeathTest).wait() },
        passed: |p0, p1| unsafe { Ptr::new(p0 as *mut DeathTestImpl).passed(p1) },
        abort: |p0, p1| unsafe { Ptr::new(p0 as *mut DeathTestImpl).abort(DeathTestAbortReason::from_raw(p1)) },
        get_error_logs: |p0, p1| unsafe { Ptr::new(p1 as *mut DeathTestImpl).get_error_logs(Ptr::new(p0)) },
    },
},));

/// A struct that encompasses the arguments to the child process of a
/// threadsafe-style death test process.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExecDeathTestArgs {
    /// Command-line arguments for the child's call to exec
    pub argv: Ptr<Ptr<i8>>,
    /// File descriptor to close; the read end of a pipe
    pub close_fd: i32,
}

/// The main function for a threadsafe-style death test child process.
/// This function is called in a clone()-ed process and thus must avoid
/// any potentially unsafe operations like malloc or libc functions.
pub unsafe fn exec_death_test_child_main(child_arg: Ptr<rt::c_void>) -> i32 {
    let args = child_arg.cast::<ExecDeathTestArgs>();
    loop {
        let mut gtest_retval: i32 = 0;
        loop {
            gtest_retval = imports::close(args.close_fd);
            if !(gtest_retval == -1 && *__errno_location() == 4) {
                break;
            }
        }
        if gtest_retval == -1 {
            {
                let mut t: i32 = 1187;
                rt::scoped!(string, t_8 = string::with_value(c"CHECK failed: File ".p(), rt::zeroed!(allocator<i8>)));
                rt::object!(
                    string,
                    t_6 =
                        add_string(t_8.p(), c"../../third_party/googletest/src/googletest/src/gtest-death-test.cc".p())
                );
                rt::object!(string, t_5 = add_string(t_6, c", line ".p()));
                rt::object!(string, t_7 = streamable_to_string::<i32, i32>(t.p()));
                rt::object!(string, t_4 = add_string_string(t_5, t_7));
                rt::object!(string, t_3 = add_string(t_4, c": ".p()));
                rt::object!(string, t_2 = add_string(t_3, c"close(args->close_fd)".p()));
                rt::object!(string, t_9 = add_string(t_2, c" != -1".p()));
                death_test_abort(t_9)
            }
        }
        if !always_false() {
            break;
        }
    }
    // We need to execute the test program in the same environment where
    // it was originally invoked.  Therefore we change to the original
    // working directory first.
    let original_dir = UnitTest::get_instance().original_working_dir();
    // We can safely call chdir() as it's a direct system call.
    if chdir(original_dir.raw()) != 0 {
        {
            rt::scoped!(string, t = string::with_value(c"chdir(\"".p(), rt::zeroed!(allocator<i8>)));
            rt::object!(string, t_2 = add_string(t.p(), original_dir));
            rt::object!(string, t_3 = add_string(t_2, c"\") failed: ".p()));
            rt::object!(string, t_4 = get_last_errno_description());
            rt::object!(string, t_5 = add_string_string(t_3, t_4));
            death_test_abort(t_5)
        }
    }
    // We can safely call execv() as it's almost a direct system call. We
    // cannot use execvp() as it's a libc function and thus potentially
    // unsafe.  Since execv() doesn't search the PATH, the user must
    // invoke the test program via a valid path that contains at least
    // one path separator.
    execv((*args.argv.add(0)).raw(), args.argv.raw());
    {
        rt::scoped!(string, t = string::with_value(c"execv(".p(), rt::zeroed!(allocator<i8>)));
        rt::object!(string, t_2 = add_string(t.p(), *args.argv.add(0)));
        rt::object!(string, t_3 = add_string(t_2, c", ...) in ".p()));
        rt::object!(string, t_4 = add_string(t_3, original_dir));
        rt::object!(string, t_5 = add_string(t_4, c" failed: ".p()));
        rt::object!(string, t_6 = get_last_errno_description());
        rt::object!(string, t_7 = add_string_string(t_5, t_6));
        death_test_abort(t_7)
    }
}

pub unsafe fn exec_death_test_child_main_plain(p0: *mut rt::c_void) -> i32 { exec_death_test_child_main(Ptr::new(p0)) }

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
#[cfg_attr(sanitizer, sanitize(address = "off"))]
pub unsafe fn stack_lower_than_address(ptr: Ptr<rt::c_void>, result: Ptr<bool>) {
    let mut dummy: i32 = 0;
    *result.m() = rt::zeroed!(less<Ptr<rt::c_void>>).call(dummy.p().cast(), ptr);
}

/// Make sure AddressSanitizer does not tamper with the stack here.
#[cfg_attr(sanitizer, sanitize(address = "off"))]
pub unsafe fn stack_grows_down() -> bool {
    let mut dummy: i32 = 0;
    let mut result = false;
    stack_lower_than_address(dummy.p().cast(), result.p());
    result
}

/// Spawns a child process with the same executable as the current process in
/// a thread-safe manner and instructs it to run the death test.  The
/// implementation uses fork(2) + exec.  On systems where clone(2) is
/// available, it is used instead, being slightly more thread-safe.  On QNX,
/// fork supports only single-threaded environments, so this function uses
/// spawn(2) there instead.  The function dies with an error message if
/// anything goes wrong.
pub unsafe fn exec_death_test_spawn_child(argv: Ptr<Ptr<i8>>, close_fd: i32) -> i32 {
    let mut args = ExecDeathTestArgs { argv, close_fd };
    let mut child_pid: i32 = -1;
    // When a SIGPROF signal is received while fork() or clone() are executing,
    // the process may hang. To avoid this, we ignore SIGPROF here and re-enable
    // it after the call to fork()/clone() is complete.
    rt::local!(saved_sigprof_action, sigaction);
    rt::local!(ignore_sigprof_action, sigaction);
    rt::memset_inline(ignore_sigprof_action.cast::<rt::c_void>(), 0i32, size_of::<sigaction>());
    sigemptyset(ignore_sigprof_action.sa_mask.p().raw());
    ignore_sigprof_action.m().__sigaction_handler.sa_handler =
        rt::c_callback(rt::fn_from_address::<Option<unsafe fn(i32)>>(1));
    loop {
        let mut gtest_retval: i32 = 0;
        loop {
            gtest_retval = rt::sigaction(
                27i32,
                ignore_sigprof_action.raw() as *mut rt::c_void,
                saved_sigprof_action.raw() as *mut rt::c_void,
            );
            if !(gtest_retval == -1 && *__errno_location() == 4) {
                break;
            }
        }
        if gtest_retval == -1 {
            {
                let mut t: i32 = 1301;
                rt::scoped!(string, t_8 = string::with_value(c"CHECK failed: File ".p(), rt::zeroed!(allocator<i8>)));
                rt::object!(
                    string,
                    t_6 =
                        add_string(t_8.p(), c"../../third_party/googletest/src/googletest/src/gtest-death-test.cc".p())
                );
                rt::object!(string, t_5 = add_string(t_6, c", line ".p()));
                rt::object!(string, t_7 = streamable_to_string::<i32, i32>(t.p()));
                rt::object!(string, t_4 = add_string_string(t_5, t_7));
                rt::object!(string, t_3 = add_string(t_4, c": ".p()));
                rt::object!(
                    string,
                    t_2 = add_string(t_3, c"sigaction(SIGPROF, &ignore_sigprof_action, &saved_sigprof_action)".p())
                );
                rt::object!(string, t_9 = add_string(t_2, c" != -1".p()));
                death_test_abort(t_9)
            }
        }
        if !always_false() {
            break;
        }
    }
    let use_fork = *FLAGS_GTEST_DEATH_TEST_USE_FORK.p();
    if !use_fork {
        if STACK_GROWS_DOWN_GUARD.begin() {
            *STACK_GROWS_DOWN.start().m() = stack_grows_down();
            STACK_GROWS_DOWN_GUARD.end();
        }
        let stack_size = getpagesize().wrapping_mul(2) as usize;
        // MMAP_ANONYMOUS is not defined on Mac, so we use MAP_ANON instead.
        let stack = Ptr::new(mmap(ptr::null_mut(), stack_size, 1 | 2, 0x20 | 2, -1, 0));
        loop {
            if !is_true(stack != Ptr::new(usize::MAX as *mut rt::c_void)) {
                {
                    let mut t: i32 = 1313;
                    rt::scoped!(
                        string,
                        t_2 = string::with_value(c"CHECK failed: File ".p(), rt::zeroed!(allocator<i8>))
                    );
                    rt::object!(
                        string,
                        t_3 = add_string(
                            t_2.p(),
                            c"../../third_party/googletest/src/googletest/src/gtest-death-test.cc".p()
                        )
                    );
                    rt::object!(string, t_4 = add_string(t_3, c", line ".p()));
                    rt::object!(string, t_5 = streamable_to_string::<i32, i32>(t.p()));
                    rt::object!(string, t_6 = add_string_string(t_4, t_5));
                    rt::object!(string, t_7 = add_string(t_6, c": ".p()));
                    rt::object!(string, t_8 = add_string(t_7, c"stack != MAP_FAILED".p()));
                    death_test_abort(t_8)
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
        let stack_top = stack
            .cast::<i8>()
            .add(if *STACK_GROWS_DOWN.p() { stack_size.wrapping_sub(max_stack_alignment) } else { 0 })
            .cast::<rt::c_void>();
        loop {
            if !is_true(stack_size > max_stack_alignment && stack_top.raw() as usize % max_stack_alignment == 0) {
                {
                    let mut t: i32 = 1327;
                    rt::scoped!(
                        string,
                        t_2 = string::with_value(c"CHECK failed: File ".p(), rt::zeroed!(allocator<i8>))
                    );
                    rt::object!(
                        string,
                        t_3 = add_string(
                            t_2.p(),
                            c"../../third_party/googletest/src/googletest/src/gtest-death-test.cc".p()
                        )
                    );
                    rt::object!(string, t_4 = add_string(t_3, c", line ".p()));
                    rt::object!(string, t_5 = streamable_to_string::<i32, i32>(t.p()));
                    rt::object!(string, t_6 = add_string_string(t_4, t_5));
                    rt::object!(string, t_7 = add_string(t_6, c": ".p()));
                    rt::object!(string, t_8 = add_string(t_7, c"static_cast<size_t>(stack_size) > kMaxStackAlignment && reinterpret_cast<uintptr_t>(stack_top) % kMaxStackAlignment == 0".p()));
                    death_test_abort(t_8)
                }
            }
            if !always_false() {
                break;
            }
        }
        child_pid = clone_mut(
            rt::c_callback(Some(exec_death_test_child_main_plain as unsafe fn(*mut rt::c_void) -> i32)),
            stack_top.raw(),
            17,
            args.p().raw() as *mut rt::c_void,
        );
        loop {
            if !is_true(munmap(stack.raw(), stack_size) != -1) {
                {
                    let mut t: i32 = 1331;
                    rt::scoped!(
                        string,
                        t_2 = string::with_value(c"CHECK failed: File ".p(), rt::zeroed!(allocator<i8>))
                    );
                    rt::object!(
                        string,
                        t_3 = add_string(
                            t_2.p(),
                            c"../../third_party/googletest/src/googletest/src/gtest-death-test.cc".p()
                        )
                    );
                    rt::object!(string, t_4 = add_string(t_3, c", line ".p()));
                    rt::object!(string, t_5 = streamable_to_string::<i32, i32>(t.p()));
                    rt::object!(string, t_6 = add_string_string(t_4, t_5));
                    rt::object!(string, t_7 = add_string(t_6, c": ".p()));
                    rt::object!(string, t_8 = add_string(t_7, c"munmap(stack, stack_size) != -1".p()));
                    death_test_abort(t_8)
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
        _exit(exec_death_test_child_main(args.p().cast()));
    }
    loop {
        let mut gtest_retval: i32 = 0;
        loop {
            gtest_retval =
                rt::sigaction(27i32, saved_sigprof_action.raw() as *mut rt::c_void, ptr::null_mut::<rt::c_void>());
            if !(gtest_retval == -1 && *__errno_location() == 4) {
                break;
            }
        }
        if gtest_retval == -1 {
            {
                let mut t: i32 = 1343;
                rt::scoped!(string, t_2 = string::with_value(c"CHECK failed: File ".p(), rt::zeroed!(allocator<i8>)));
                rt::object!(
                    string,
                    t_3 =
                        add_string(t_2.p(), c"../../third_party/googletest/src/googletest/src/gtest-death-test.cc".p())
                );
                rt::object!(string, t_4 = add_string(t_3, c", line ".p()));
                rt::object!(string, t_5 = streamable_to_string::<i32, i32>(t.p()));
                rt::object!(string, t_6 = add_string_string(t_4, t_5));
                rt::object!(string, t_7 = add_string(t_6, c": ".p()));
                rt::object!(string, t_8 = add_string(t_7, c"sigaction(SIGPROF, &saved_sigprof_action, nullptr)".p()));
                rt::object!(string, t_9 = add_string(t_8, c" != -1".p()));
                death_test_abort(t_9)
            }
        }
        if !always_false() {
            break;
        }
    }
    loop {
        if !is_true(child_pid != -1) {
            {
                let mut t: i32 = 1346;
                rt::scoped!(string, t_2 = string::with_value(c"CHECK failed: File ".p(), rt::zeroed!(allocator<i8>)));
                rt::object!(
                    string,
                    t_3 =
                        add_string(t_2.p(), c"../../third_party/googletest/src/googletest/src/gtest-death-test.cc".p())
                );
                rt::object!(string, t_4 = add_string(t_3, c", line ".p()));
                rt::object!(string, t_5 = streamable_to_string::<i32, i32>(t.p()));
                rt::object!(string, t_6 = add_string_string(t_4, t_5));
                rt::object!(string, t_7 = add_string(t_6, c": ".p()));
                rt::object!(string, t_8 = add_string(t_7, c"child_pid != -1".p()));
                death_test_abort(t_8)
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
    pub unsafe fn assume_role(&self) -> TestRole {
        let impl_ = get_unit_test_impl();
        let flag = impl_.internal_run_death_test_flag();
        let info = impl_.current_test_info();
        let death_test_index = info.result().death_test_count();
        if !flag.is_null() {
            self.p().cast::<DeathTestImpl>().set_write_fd(flag.write_fd());
            return TestRole::EXECUTE_TEST;
        }
        let mut pipe_fd = rt::room!([i32; 2]);
        loop {
            if !is_true(pipe(pipe_fd.p().raw() as *mut i32) != -1) {
                {
                    let mut t: i32 = 1367;
                    rt::scoped!(
                        string,
                        t_7 = string::with_value(c"CHECK failed: File ".p(), rt::zeroed!(allocator<i8>))
                    );
                    rt::object!(
                        string,
                        t_5 = add_string(
                            t_7.p(),
                            c"../../third_party/googletest/src/googletest/src/gtest-death-test.cc".p()
                        )
                    );
                    rt::object!(string, t_4 = add_string(t_5, c", line ".p()));
                    rt::object!(string, t_6 = streamable_to_string::<i32, i32>(t.p()));
                    rt::object!(string, t_3 = add_string_string(t_4, t_6));
                    rt::object!(string, t_2 = add_string(t_3, c": ".p()));
                    rt::object!(string, t_8 = add_string(t_2, c"pipe(pipe_fd) != -1".p()));
                    death_test_abort(t_8)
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
                    let mut t: i32 = 1370;
                    rt::scoped!(
                        string,
                        t_2 = string::with_value(c"CHECK failed: File ".p(), rt::zeroed!(allocator<i8>))
                    );
                    rt::object!(
                        string,
                        t_3 = add_string(
                            t_2.p(),
                            c"../../third_party/googletest/src/googletest/src/gtest-death-test.cc".p()
                        )
                    );
                    rt::object!(string, t_4 = add_string(t_3, c", line ".p()));
                    rt::object!(string, t_5 = streamable_to_string::<i32, i32>(t.p()));
                    rt::object!(string, t_6 = add_string_string(t_4, t_5));
                    rt::object!(string, t_7 = add_string(t_6, c": ".p()));
                    rt::object!(string, t_8 = add_string(t_7, c"fcntl(pipe_fd[1], F_SETFD, 0) != -1".p()));
                    death_test_abort(t_8)
                }
            }
            if !always_false() {
                break;
            }
        }
        let mut filter_flag = rt::room!(string);
        {
            rt::scoped!(string, t = string::with_value(c"--".p(), rt::zeroed!(allocator<i8>)));
            rt::object!(string, t_2 = add_string(t.p(), c"gtest_".p()));
            rt::object!(string, t_3 = add_string(t_2, c"filter=".p()));
            rt::object!(string, t_4 = add_string(t_3, info.test_suite_name()));
            rt::object!(string, t_5 = add_string(t_4, c".".p()));
            add_string(filter_flag.p(), t_5, info.name());
        }
        let _filter_flag = rt::guard(filter_flag.p());
        let mut internal_flag = rt::room!(string);
        {
            rt::scoped!(string, t = string::with_value(c"--".p(), rt::zeroed!(allocator<i8>)));
            rt::object!(string, t_2 = add_string(t.p(), c"gtest_".p()));
            rt::object!(string, t_3 = add_string(t_2, c"internal_run_death_test=".p()));
            rt::object!(string, t_4 = add_string(t_3, self.file));
            rt::object!(string, t_5 = add_string(t_4, c"|".p()));
            rt::object!(string, t_6 = streamable_to_string::<i32, i32>(self.line.p()));
            rt::object!(string, t_7 = add_string_string(t_5, t_6));
            rt::object!(string, t_8 = add_string(t_7, c"|".p()));
            rt::object!(string, t_9 = streamable_to_string::<i32, i32>(death_test_index.p()));
            rt::object!(string, t_10 = add_string_string(t_8, t_9));
            rt::object!(string, t_11 = add_string(t_10, c"|".p()));
            rt::object!(string, t_12 = streamable_to_string::<i32, i32>(pipe_fd[1].p()));
            add_string_string(internal_flag.p(), t_11, t_12);
        }
        let _internal_flag = rt::guard(internal_flag.p());
        rt::object!(vector<string, allocator<string>>, mut args = Self::get_argvs_for_death_test_child_process());
        args.push_back_copy_3(filter_flag.p());
        args.push_back_copy_3(internal_flag.p());
        DeathTest::set_last_death_test_message(Ptr::to(
            &mut rt::scoped(string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>))).0,
        ));
        capture_stderr();
        // See the comment in NoExecDeathTest::assume_role for why the next line
        // is necessary.
        flush_info_log();
        rt::object!(vector<Ptr<i8>, allocator<Ptr<i8>>>, argv = create_argv_from_args(args.p()));
        let child_pid = exec_death_test_spawn_child(argv.data_mut(), pipe_fd[0]);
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
                    let mut t: i32 = 1393;
                    rt::scoped!(
                        string,
                        t_2 = string::with_value(c"CHECK failed: File ".p(), rt::zeroed!(allocator<i8>))
                    );
                    rt::object!(
                        string,
                        t_3 = add_string(
                            t_2.p(),
                            c"../../third_party/googletest/src/googletest/src/gtest-death-test.cc".p()
                        )
                    );
                    rt::object!(string, t_4 = add_string(t_3, c", line ".p()));
                    rt::object!(string, t_5 = streamable_to_string::<i32, i32>(t.p()));
                    rt::object!(string, t_6 = add_string_string(t_4, t_5));
                    rt::object!(string, t_7 = add_string(t_6, c": ".p()));
                    rt::object!(string, t_8 = add_string(t_7, c"close(pipe_fd[1])".p()));
                    rt::object!(string, t_9 = add_string(t_8, c" != -1".p()));
                    death_test_abort(t_9)
                }
            }
            if !always_false() {
                break;
            }
        }
        self.set_child_pid(child_pid);
        self.p().cast::<DeathTestImpl>().set_read_fd(pipe_fd[0]);
        self.p().cast::<DeathTestImpl>().set_spawned(true);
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
        &self,
        statement: Ptr<i8>,
        matcher: Ptr<MatcherString>,
        file: Ptr<i8>,
        line: i32,
        test: Ptr<Ptr<DeathTest>>,
    ) -> bool {
        let impl_ = get_unit_test_impl();
        let flag = impl_.internal_run_death_test_flag();
        let death_test_index = impl_.current_test_info_mut().increment_death_test_count();
        if !flag.is_null() {
            if death_test_index > flag.index() {
                {
                    rt::object!(string, t = streamable_to_string::<i32, i32>(death_test_index.p()));
                    rt::object!(string, t_4 = add_str(c"Death test count (".p(), t));
                    rt::object!(string, t_3 = add_string(t_4, c") somehow exceeded expected maximum (".p()));
                    let mut t_5 = flag.index();
                    rt::object!(string, t_6 = streamable_to_string::<i32, i32>(t_5.p()));
                    rt::object!(string, t_2 = add_string_string(t_3, t_6));
                    rt::object!(string, t_7 = add_string(t_2, c")".p()));
                    DeathTest::set_last_death_test_message(t_7);
                }
                return false;
            }
            if !(eq_str(flag.file(), file) && flag.line() == line && flag.index() == death_test_index) {
                *test.m() = Ptr::null();
                return true;
            }
        }
        // GTEST_OS_WINDOWS
        if eq_str(FLAGS_GTEST_DEATH_TEST_STYLE.p(), c"threadsafe".p()) {
            let p = rt::operator_new(size_of::<ExecDeathTest>()).cast::<ExecDeathTest>();
            rt::scoped!(MatcherString, t = MatcherString::new_move(matcher));
            p.construct(statement, t.p(), file, line);
            *test.m() = p.cast();
        } else if eq_str(FLAGS_GTEST_DEATH_TEST_STYLE.p(), c"fast".p()) {
            let p = rt::operator_new(size_of::<NoExecDeathTest>()).cast::<NoExecDeathTest>();
            rt::scoped!(MatcherString, t = MatcherString::new_move(matcher));
            p.construct(statement, t.p());
            *test.m() = p.base.base.p();
        } else {
            // NOLINT - this is more readable than unbalanced brackets inside #if.
            {
                rt::object!(
                    string,
                    t = add_str_copy(c"Unknown death test style \"".p(), FLAGS_GTEST_DEATH_TEST_STYLE.p())
                );
                rt::object!(string, t_2 = add_string(t, c"\" encountered".p()));
                DeathTest::set_last_death_test_message(t_2);
            }
            return false;
        }
        true
    }
}

/// Returns a newly created InternalRunDeathTestFlag object with fields
/// initialized from the GTEST_FLAG(internal_run_death_test) flag if
/// the flag is specified; otherwise returns NULL.
pub unsafe fn parse_internal_run_death_test_flag() -> Ptr<InternalRunDeathTestFlag> {
    if FLAGS_GTEST_INTERNAL_RUN_DEATH_TEST.p().empty() {
        return Ptr::null();
    }
    // GTEST_HAS_DEATH_TEST implies that we have ::std::string, so we
    // can use it here.
    let mut line: i32 = -1;
    let mut index: i32 = -1;
    rt::scoped!(vector<string, allocator<string>>, fields = vector::<string, allocator<string>>::new());
    split_string(FLAGS_GTEST_INTERNAL_RUN_DEATH_TEST.p(), b'|' as i8, fields.p());
    let mut write_fd: i32 = -1;
    if fields.size() != 4
        || !parse_natural_number(fields.index_mut(1), line.p())
        || !parse_natural_number(fields.index_mut(2), index.p())
        || !parse_natural_number(fields.index_mut(3), write_fd.p())
    {
        {
            rt::object!(
                string,
                t = add_str_copy(
                    c"Bad --gtest_internal_run_death_test flag: ".p(),
                    FLAGS_GTEST_INTERNAL_RUN_DEATH_TEST.p()
                )
            );
            death_test_abort(t)
        }
    }
    rt::new_at(
        rt::operator_new(size_of::<InternalRunDeathTestFlag>()).cast::<InternalRunDeathTestFlag>(),
        InternalRunDeathTestFlag::new(fields.index_mut(0), line, index, write_fd),
    )
}
