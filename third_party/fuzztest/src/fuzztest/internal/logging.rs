// Copyright 2022 Google LLC
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//      http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// From third_party/fuzztest/src/fuzztest/internal/logging.cc

use crate::imports;
use crate::imports::{
    construct_with_file_and_failure_msg, dup, dup2, fclose, fcntl, fcntl_2, fdopen, fileno, fopen, getenv, lock,
    stderr, stdout, unlock, with_perror, write,
};
use crate::lib::absl::log::internal::log_message::{LogMessage, LogMessageFatal};
use crate::lib::absl::log::internal::voidify::Voidify;
use crate::lib::absl::strings::string_view::null_safe_string_view;
use crate::lib::absl::synchronization::mutex::{Mutex, MutexLock};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::{basic_string_view, eq};
use crate::lib::x86_64_linux_gnu::bits::types::struct_FILE::IOFILE;

/// Returns a duplicate of `fd` with the close-on-exec flag set, or returns -1
/// if duplication fails.
///
/// This function is signal-safe.
pub unsafe fn dup_locally(fd: i32) -> i32 {
    let dup_fd = dup(fd);
    // Error conditions below are extremely unlikely, so we don't spend too much
    // effort in handling/logging them.
    if dup_fd == -1 {
        write(2, DUP_LOCALLY_MSG.p() as *const rt::c_void, size_of::<[i8; 48]>() - 1);
        return -1;
    }
    let mut flags = fcntl(dup_fd, 1);
    if flags == -1 {
        write(2, DUP_LOCALLY_MSG_2.p() as *const rt::c_void, size_of::<[i8; 65]>() - 1);
        return dup_fd;
    }
    flags |= 1;
    if fcntl_2(dup_fd, 2, flags) == -1 {
        write(2, DUP_LOCALLY_MSG_3.p() as *const rt::c_void, size_of::<[i8; 65]>() - 1);
    }
    dup_fd
}

pub static DUP_LOCALLY_MSG: rt::Const<[i8; 48]> =
    rt::Const::new(rt::chars(b"[!] dup() failed in DupLocally(), returning -1\n"));

pub static DUP_LOCALLY_MSG_2: rt::Const<[i8; 65]> =
    rt::Const::new(rt::chars(b"[!] fcntl(F_GETFD) failed in DupLocally(), ignoring the error..\n"));

pub static DUP_LOCALLY_MSG_3: rt::Const<[i8; 65]> =
    rt::Const::new(rt::chars(b"[!] fcntl(F_SETFD) failed in DupLocally(), ignoring the error..\n"));

pub static STDERR_FILE_GUARD: rt::Global<Mutex> = rt::Global::zeroed();

pub static STDERR_FILE: rt::Global<*mut IOFILE> = rt::Global::zeroed();

/// Never accessed concurrently.
pub static STDOUT_FILE: rt::Global<*mut IOFILE> = rt::Global::zeroed();

pub unsafe fn start_stdout_file() { *STDOUT_FILE.p() = *stdout.p(); }

// TODO(b/422182911): Remove this library.

/// Returns a dup-ed file descriptor pointing to the original stderr if possible.
/// Otherwise returns -1 (in which case the original stderr may be used, while it
/// can be silenced - see below).
///
/// This function is signal-safe.
pub unsafe fn get_stderr_fd_dup() -> i32 {
    if GET_STDERR_FD_DUP_FD_GUARD.begin() {
        *GET_STDERR_FD_DUP_FD.p() = dup_locally(2);
        GET_STDERR_FD_DUP_FD_GUARD.end();
    }
    *GET_STDERR_FD_DUP_FD.p()
}

pub static GET_STDERR_FD_DUP_FD: rt::Global<i32> = rt::Global::zeroed();

pub static GET_STDERR_FD_DUP_FD_GUARD: rt::StaticGuard = rt::StaticGuard::new();

/// Returns the current FILE pointing to the original stderr.
pub unsafe fn get_stderr() -> *mut IOFILE {
    rt::object!(lock = MutexLock::construct(STDERR_FILE_GUARD.p()));
    if (*STDERR_FILE.p()).is_null() {
        *STDERR_FILE.p() = *stderr.p();
    }
    *STDERR_FILE.p()
}

pub unsafe fn get_stdout_fd_dup() -> i32 {
    if GET_STDOUT_FD_DUP_FD_GUARD.begin() {
        *GET_STDOUT_FD_DUP_FD.p() = dup_locally(1);
        GET_STDOUT_FD_DUP_FD_GUARD.end();
    }
    *GET_STDOUT_FD_DUP_FD.p()
}

pub static GET_STDOUT_FD_DUP_FD: rt::Global<i32> = rt::Global::zeroed();

pub static GET_STDOUT_FD_DUP_FD_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static FORCE_GET_STDERR_FD_DUP_EARLY: rt::Late<i32> = rt::Late::zeroed();

pub unsafe fn start_force_get_stderr_fd_dup_early() { *FORCE_GET_STDERR_FD_DUP_EARLY.start() = get_stderr_fd_dup(); }

pub static FORCE_GET_STDOUT_FD_DUP_EARLY: rt::Late<i32> = rt::Late::zeroed();

pub unsafe fn start_force_get_stdout_fd_dup_early() { *FORCE_GET_STDOUT_FD_DUP_EARLY.start() = get_stdout_fd_dup(); }

pub unsafe fn silence(fd: i32) {
    let tmp = fopen(c"/dev/null".as_ptr(), c"w".as_ptr());
    {
        rt::temp!(t, LogMessageFatal);
        if tmp.is_null() {
            construct_with_file_and_failure_msg(
                t.p(),
                c"../../third_party/fuzztest/src/fuzztest/internal/logging.cc".as_ptr(),
                104,
                c"tmp".as_ptr(),
            );
            rt::zeroed!(Voidify).and(LogMessage::shl_i8::<14>(
                with_perror(LogMessage::internal_stream(t.live() as *mut LogMessage)),
                rt::literal(b"fopen() error\0"),
            ));
        }
    }
    {
        rt::temp!(t, LogMessageFatal);
        if !(dup2(fileno(tmp), fd) != -1) {
            construct_with_file_and_failure_msg(
                t.p(),
                c"../../third_party/fuzztest/src/fuzztest/internal/logging.cc".as_ptr(),
                105,
                c"dup2(fileno(tmp), fd) != -1".as_ptr(),
            );
            rt::zeroed!(Voidify).and(LogMessage::shl_i8::<13>(
                with_perror(LogMessage::internal_stream(t.live() as *mut LogMessage)),
                rt::literal(b"dup2() error\0"),
            ));
        }
    }
    {
        rt::temp!(t, LogMessageFatal);
        if !(fclose(tmp) == 0) {
            construct_with_file_and_failure_msg(
                t.p(),
                c"../../third_party/fuzztest/src/fuzztest/internal/logging.cc".as_ptr(),
                106,
                c"fclose(tmp) == 0".as_ptr(),
            );
            rt::zeroed!(Voidify).and(LogMessage::shl_i8::<15>(
                with_perror(LogMessage::internal_stream(t.live() as *mut LogMessage)),
                rt::literal(b"fclose() error\0"),
            ));
        }
    }
}

/// Only accepts 1 or 2 (stdout or stderr).
/// If it's stdout, silence it after duping it as a global temporary, which
/// will be used when restoring the stdout.
/// If it's a stderr, silence it after duping it as the global stderr, which
/// will be used internally to log and be used when restoring the stderr.
pub unsafe fn dup_and_silence(fd: i32) {
    {
        rt::temp!(t, LogMessageFatal);
        if !(fd == 1 || fd == 2) {
            construct_with_file_and_failure_msg(
                t.p(),
                c"../../third_party/fuzztest/src/fuzztest/internal/logging.cc".as_ptr(),
                115,
                c"fd == 1 || fd == 2".as_ptr(),
            );
            rt::zeroed!(Voidify).and(LogMessage::shl_i8::<45>(
                LogMessage::internal_stream(t.live() as *mut LogMessage),
                rt::literal(b"DupAndSilence only accepts stderr or stdout.\0"),
            ));
        }
    }
    if fd == 1 {
        {
            rt::temp!(t, LogMessageFatal);
            if !(get_stdout_fd_dup() != -1) {
                construct_with_file_and_failure_msg(
                    t.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/logging.cc".as_ptr(),
                    118,
                    c"GetStdoutFdDup() != -1".as_ptr(),
                );
                rt::zeroed!(Voidify).and(LogMessage::shl_i8::<24>(
                    LogMessage::internal_stream(t.live() as *mut LogMessage),
                    rt::literal(b"GetStdoutFdDup() fails.\0"),
                ));
            }
        }
        *STDOUT_FILE.p() = fdopen(get_stdout_fd_dup(), c"w".as_ptr());
        {
            rt::temp!(t, LogMessageFatal);
            if (*STDOUT_FILE.p()).is_null() {
                construct_with_file_and_failure_msg(
                    t.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/logging.cc".as_ptr(),
                    120,
                    c"stdout_file_".as_ptr(),
                );
                rt::zeroed!(Voidify).and(LogMessage::shl_i8::<31>(
                    with_perror(LogMessage::internal_stream(t.live() as *mut LogMessage)),
                    rt::literal(b"fdopen(GetStdoutFdDup()) error\0"),
                ));
            }
        }
    } else {
        {
            rt::temp!(t, LogMessageFatal);
            if !(get_stderr_fd_dup() != -1) {
                construct_with_file_and_failure_msg(
                    t.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/logging.cc".as_ptr(),
                    122,
                    c"GetStderrFdDup() != -1".as_ptr(),
                );
                rt::zeroed!(Voidify).and(LogMessage::shl_i8::<24>(
                    LogMessage::internal_stream(t.live() as *mut LogMessage),
                    rt::literal(b"GetStderrFdDup() fails.\0"),
                ));
            }
        }
        let file = fdopen(get_stderr_fd_dup(), c"w".as_ptr());
        {
            rt::temp!(t, LogMessageFatal);
            if file.is_null() {
                construct_with_file_and_failure_msg(
                    t.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/logging.cc".as_ptr(),
                    124,
                    c"file".as_ptr(),
                );
                rt::zeroed!(Voidify).and(LogMessage::shl_i8::<31>(
                    with_perror(LogMessage::internal_stream(t.live() as *mut LogMessage)),
                    rt::literal(b"fdopen(GetStderrFdDup()) error\0"),
                ));
            }
        }
        rt::object!(lock = MutexLock::construct(STDERR_FILE_GUARD.p()));
        *STDERR_FILE.p() = file;
    }
    silence(fd);
}

/// Silences all output sent to stdout and stderr, except the fuzzer's own log.
/// Fuzzer should log to get_stderr_fd_dup()/GetStderr().
pub unsafe fn silence_target_stdout_and_stderr() {
    dup_and_silence(1);
    dup_and_silence(2);
}

/// Revive the silenced stdout and stderr of target.
/// Also redirect get_stderr() to stderr.
pub unsafe fn restore_target_stdout_and_stderr() {
    // The CHECK-s below call get_stderr(), which accesses stderr_file, which
    // would lead to a deadlock if we kept the guard locked and the CHECK-s
    // failed. To avoid this, we use a local variable.
    lock(STDERR_FILE_GUARD.p());
    let silenced_stderr = *STDERR_FILE.p();
    *STDERR_FILE.p() = *stderr.p();
    unlock(STDERR_FILE_GUARD.p());
    {
        rt::temp!(t, LogMessageFatal);
        if !(silenced_stderr != *stderr.p()) {
            construct_with_file_and_failure_msg(
                t.p(),
                c"../../third_party/fuzztest/src/fuzztest/internal/logging.cc".as_ptr(),
                146,
                c"silenced_stderr != stderr".as_ptr(),
            );
            rt::zeroed!(Voidify).and(LogMessage::shl_i8::<68>(
                LogMessage::internal_stream(t.live() as *mut LogMessage),
                rt::literal(b"RestoreStderr was called without calling DupandSilenceStderr first.\0"),
            ));
        }
    }
    {
        rt::temp!(t, LogMessageFatal);
        if !(dup2(fileno(silenced_stderr), 2) != -1) {
            construct_with_file_and_failure_msg(
                t.p(),
                c"../../third_party/fuzztest/src/fuzztest/internal/logging.cc".as_ptr(),
                148,
                c"dup2(fileno(silenced_stderr), 2) != -1".as_ptr(),
            );
            rt::zeroed!(Voidify).and(with_perror(LogMessage::internal_stream(t.live() as *mut LogMessage)));
        }
    }
    {
        rt::temp!(t, LogMessageFatal);
        if !(fclose(silenced_stderr) == 0) {
            construct_with_file_and_failure_msg(
                t.p(),
                c"../../third_party/fuzztest/src/fuzztest/internal/logging.cc".as_ptr(),
                149,
                c"fclose(silenced_stderr) == 0".as_ptr(),
            );
            rt::zeroed!(Voidify).and(with_perror(LogMessage::internal_stream(t.live() as *mut LogMessage)));
        }
    }
    {
        rt::temp!(t, LogMessageFatal);
        if !(*STDOUT_FILE.p() != *stdout.p()) {
            construct_with_file_and_failure_msg(
                t.p(),
                c"../../third_party/fuzztest/src/fuzztest/internal/logging.cc".as_ptr(),
                150,
                c"stdout_file_ != stdout".as_ptr(),
            );
            rt::zeroed!(Voidify).and(LogMessage::shl_i8::<68>(
                LogMessage::internal_stream(t.live() as *mut LogMessage),
                rt::literal(b"RestoreStdout was called without calling DupandSilenceStdout first.\0"),
            ));
        }
    }
    {
        rt::temp!(t, LogMessageFatal);
        if !(dup2(fileno(*STDOUT_FILE.p()), 1) != -1) {
            construct_with_file_and_failure_msg(
                t.p(),
                c"../../third_party/fuzztest/src/fuzztest/internal/logging.cc".as_ptr(),
                152,
                c"dup2(fileno(stdout_file_), 1) != -1".as_ptr(),
            );
            rt::zeroed!(Voidify).and(with_perror(LogMessage::internal_stream(t.live() as *mut LogMessage)));
        }
    }
    {
        rt::temp!(t, LogMessageFatal);
        if !(fclose(*STDOUT_FILE.p()) == 0) {
            construct_with_file_and_failure_msg(
                t.p(),
                c"../../third_party/fuzztest/src/fuzztest/internal/logging.cc".as_ptr(),
                153,
                c"fclose(stdout_file_) == 0".as_ptr(),
            );
            rt::zeroed!(Voidify).and(with_perror(LogMessage::internal_stream(t.live() as *mut LogMessage)));
        }
    }
    *STDOUT_FILE.p() = *stdout.p();
}

/// Check if FUZZTEST_SILENCE_TARGET env set.
pub unsafe fn is_silence_target_enabled() -> bool {
    eq(
        null_safe_string_view(getenv(c"FUZZTEST_SILENCE_TARGET".as_ptr())),
        basic_string_view::<i8, CharTraitsI8> { __data: c"1".as_ptr(), __size: 1, _of: std::marker::PhantomData },
    )
}

pub unsafe fn abort(file: *const i8, line: i32, message: *const basic_string<i8>) {
    rt::fprintf(get_stderr(), c"%s:%d: %s\n".as_ptr(), rt::va!(file, line, <basic_string<i8>>::c_str(message)));
    imports::abort()
}

pub static TEST_ABORT_MESSAGE: rt::Global<*const basic_string<i8>> =
    rt::Global::new(std::ptr::null::<basic_string<i8>>());

pub unsafe fn abort_in_test(message: *const basic_string<i8>) -> ! {
    // When we are within a test, we set the message here and call abort().
    // The signal handler will pickup the message and print it at the right time.
    rt::store_volatile(TEST_ABORT_MESSAGE.p(), message);
    imports::abort()
}
