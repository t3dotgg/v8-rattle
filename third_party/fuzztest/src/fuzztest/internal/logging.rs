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

use crate::imports::{
    WithPerror, abort, absl_lock, absl_unlock, ctor_i8_ptr_i32_i8_ptr, dup, dup2, fclose, fcntl_c695b, fcntl_cfb6d,
    fdopen, fileno, fopen, getenv, stderr, stdout, write,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string::basic_string;
use crate::lib::string_view::{basic_string_view, op_eq_i8_char_traits_i8_1};
use crate::lib::third_party::abseil_cpp::absl::log::internal::log_message::{LogMessage, LogMessageFatal};
use crate::lib::third_party::abseil_cpp::absl::log::internal::voidify::Voidify;
use crate::lib::third_party::abseil_cpp::absl::strings::string_view::NullSafeStringView;
use crate::lib::third_party::abseil_cpp::absl::synchronization::mutex::{Mutex, MutexLock};
use crate::lib::x86_64_linux_gnu::bits::types::struct_FILE::_IO_FILE;

/// Returns a duplicate of `fd` with the close-on-exec flag set, or returns -1
/// if duplication fails.
///
/// This function is signal-safe.
pub unsafe fn DupLocally(fd: i32) -> i32 {
    let dup_fd = dup(fd);
    // Error conditions below are extremely unlikely, so we don't spend too much
    // effort in handling/logging them.
    if dup_fd == -1 {
        write(2, DupLocally_msg_50.p() as *const rt::c_void, size_of::<[i8; 48]>() - 1);
        return -1;
    }
    let mut flags = fcntl_cfb6d(dup_fd, 1);
    if flags == -1 {
        write(2, DupLocally_msg_56.p() as *const rt::c_void, size_of::<[i8; 65]>() - 1);
        return dup_fd;
    }
    flags |= 1;
    if fcntl_c695b(dup_fd, 2, flags) == -1 {
        write(2, DupLocally_msg_64.p() as *const rt::c_void, size_of::<[i8; 65]>() - 1);
    }
    dup_fd
}

pub static DupLocally_msg_50: rt::Const<[i8; 48]> =
    rt::Const::new(rt::chars(b"[!] dup() failed in DupLocally(), returning -1\n"));

pub static DupLocally_msg_56: rt::Const<[i8; 65]> =
    rt::Const::new(rt::chars(b"[!] fcntl(F_GETFD) failed in DupLocally(), ignoring the error..\n"));

pub static DupLocally_msg_64: rt::Const<[i8; 65]> =
    rt::Const::new(rt::chars(b"[!] fcntl(F_SETFD) failed in DupLocally(), ignoring the error..\n"));

pub static stderr_file_guard_: rt::Global<Mutex> = rt::Global::zeroed();

pub static stderr_file_: rt::Global<*mut _IO_FILE> = rt::Global::zeroed();

/// Never accessed concurrently.
pub static stdout_file_: rt::Global<*mut _IO_FILE> = rt::Global::zeroed();

pub unsafe fn start_stdout_file_() { *stdout_file_.p() = *stdout.p(); }

// TODO(b/422182911): Remove this library.

/// Returns a dup-ed file descriptor pointing to the original stderr if possible.
/// Otherwise returns -1 (in which case the original stderr may be used, while it
/// can be silenced - see below).
///
/// This function is signal-safe.
pub unsafe fn GetStderrFdDup() -> i32 {
    if GetStderrFdDup_fd_guard.begin() {
        *GetStderrFdDup_fd.p() = DupLocally(2);
        GetStderrFdDup_fd_guard.end();
    }
    *GetStderrFdDup_fd.p()
}

pub static GetStderrFdDup_fd: rt::Global<i32> = rt::Global::zeroed();

pub static GetStderrFdDup_fd_guard: rt::StaticGuard = rt::StaticGuard::new();

/// Returns the current FILE pointing to the original stderr.
pub unsafe fn GetStderr() -> *mut _IO_FILE {
    rt::local!(lock, MutexLock);
    MutexLock::ctor(lock, stderr_file_guard_.p());
    let _lock = rt::guard(lock);
    if (*stderr_file_.p()).is_null() {
        *stderr_file_.p() = *stderr.p();
    }
    *stderr_file_.p()
}

pub unsafe fn GetStdoutFdDup() -> i32 {
    if GetStdoutFdDup_fd_guard.begin() {
        *GetStdoutFdDup_fd.p() = DupLocally(1);
        GetStdoutFdDup_fd_guard.end();
    }
    *GetStdoutFdDup_fd.p()
}

pub static GetStdoutFdDup_fd: rt::Global<i32> = rt::Global::zeroed();

pub static GetStdoutFdDup_fd_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static force_get_stderr_fd_dup_early: rt::Late<i32> = rt::Late::zeroed();

pub unsafe fn start_force_get_stderr_fd_dup_early() { *force_get_stderr_fd_dup_early.start() = GetStderrFdDup(); }

pub static force_get_stdout_fd_dup_early: rt::Late<i32> = rt::Late::zeroed();

pub unsafe fn start_force_get_stdout_fd_dup_early() { *force_get_stdout_fd_dup_early.start() = GetStdoutFdDup(); }

pub unsafe fn Silence(fd: i32) {
    let tmp = fopen(c"/dev/null".as_ptr(), c"w".as_ptr());
    {
        rt::temp!(t_1, LogMessageFatal);
        if tmp.is_null() {
            ctor_i8_ptr_i32_i8_ptr(
                t_1.p(),
                c"../../third_party/fuzztest/src/fuzztest/internal/logging.cc".as_ptr(),
                104,
                c"tmp".as_ptr(),
            );
            rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<14>(
                WithPerror(LogMessage::InternalStream(t_1.live() as *mut LogMessage)),
                c"fopen() error".as_ptr() as *const [i8; 14],
            ));
        }
    }
    {
        rt::temp!(t_2, LogMessageFatal);
        if dup2(fileno(tmp), fd) == -1 {
            ctor_i8_ptr_i32_i8_ptr(
                t_2.p(),
                c"../../third_party/fuzztest/src/fuzztest/internal/logging.cc".as_ptr(),
                105,
                c"dup2(fileno(tmp), fd) != -1".as_ptr(),
            );
            rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<13>(
                WithPerror(LogMessage::InternalStream(t_2.live() as *mut LogMessage)),
                c"dup2() error".as_ptr() as *const [i8; 13],
            ));
        }
    }
    {
        rt::temp!(t_3, LogMessageFatal);
        if fclose(tmp) != 0 {
            ctor_i8_ptr_i32_i8_ptr(
                t_3.p(),
                c"../../third_party/fuzztest/src/fuzztest/internal/logging.cc".as_ptr(),
                106,
                c"fclose(tmp) == 0".as_ptr(),
            );
            rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<15>(
                WithPerror(LogMessage::InternalStream(t_3.live() as *mut LogMessage)),
                c"fclose() error".as_ptr() as *const [i8; 15],
            ));
        }
    }
}

/// Only accepts 1 or 2 (stdout or stderr).
/// If it's stdout, silence it after duping it as a global temporary, which
/// will be used when restoring the stdout.
/// If it's a stderr, silence it after duping it as the global stderr, which
/// will be used internally to log and be used when restoring the stderr.
pub unsafe fn DupAndSilence(fd: i32) {
    {
        rt::temp!(t_1, LogMessageFatal);
        if !(fd == 1 || fd == 2) {
            ctor_i8_ptr_i32_i8_ptr(
                t_1.p(),
                c"../../third_party/fuzztest/src/fuzztest/internal/logging.cc".as_ptr(),
                115,
                c"fd == 1 || fd == 2".as_ptr(),
            );
            rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<45>(
                LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                c"DupAndSilence only accepts stderr or stdout.".as_ptr() as *const [i8; 45],
            ));
        }
    }
    if fd == 1 {
        {
            rt::temp!(t_2, LogMessageFatal);
            if GetStdoutFdDup() == -1 {
                ctor_i8_ptr_i32_i8_ptr(
                    t_2.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/logging.cc".as_ptr(),
                    118,
                    c"GetStdoutFdDup() != -1".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<24>(
                    LogMessage::InternalStream(t_2.live() as *mut LogMessage),
                    c"GetStdoutFdDup() fails.".as_ptr() as *const [i8; 24],
                ));
            }
        }
        *stdout_file_.p() = fdopen(GetStdoutFdDup(), c"w".as_ptr());
        {
            rt::temp!(t_3, LogMessageFatal);
            if (*stdout_file_.p()).is_null() {
                ctor_i8_ptr_i32_i8_ptr(
                    t_3.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/logging.cc".as_ptr(),
                    120,
                    c"stdout_file_".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<31>(
                    WithPerror(LogMessage::InternalStream(t_3.live() as *mut LogMessage)),
                    c"fdopen(GetStdoutFdDup()) error".as_ptr() as *const [i8; 31],
                ));
            }
        }
    } else {
        {
            rt::temp!(t_4, LogMessageFatal);
            if GetStderrFdDup() == -1 {
                ctor_i8_ptr_i32_i8_ptr(
                    t_4.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/logging.cc".as_ptr(),
                    122,
                    c"GetStderrFdDup() != -1".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<24>(
                    LogMessage::InternalStream(t_4.live() as *mut LogMessage),
                    c"GetStderrFdDup() fails.".as_ptr() as *const [i8; 24],
                ));
            }
        }
        let file = fdopen(GetStderrFdDup(), c"w".as_ptr());
        {
            rt::temp!(t_5, LogMessageFatal);
            if file.is_null() {
                ctor_i8_ptr_i32_i8_ptr(
                    t_5.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/logging.cc".as_ptr(),
                    124,
                    c"file".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<31>(
                    WithPerror(LogMessage::InternalStream(t_5.live() as *mut LogMessage)),
                    c"fdopen(GetStderrFdDup()) error".as_ptr() as *const [i8; 31],
                ));
            }
        }
        rt::local!(lock, MutexLock);
        MutexLock::ctor(lock, stderr_file_guard_.p());
        let _lock = rt::guard(lock);
        *stderr_file_.p() = file;
    }
    Silence(fd);
}

/// Silences all output sent to stdout and stderr, except the fuzzer's own log.
/// Fuzzer should log to GetStderrFdDup()/GetStderr().
pub unsafe fn SilenceTargetStdoutAndStderr() {
    DupAndSilence(1);
    DupAndSilence(2);
}

/// Revive the silenced stdout and stderr of target.
/// Also redirect GetStderr() to stderr.
pub unsafe fn RestoreTargetStdoutAndStderr() {
    // The CHECK-s below call GetStderr(), which accesses stderr_file_, which
    // would lead to a deadlock if we kept the guard locked and the CHECK-s
    // failed. To avoid this, we use a local variable.
    absl_lock(stderr_file_guard_.p());
    let silenced_stderr = *stderr_file_.p();
    *stderr_file_.p() = *stderr.p();
    absl_unlock(stderr_file_guard_.p());
    {
        rt::temp!(t_1, LogMessageFatal);
        if silenced_stderr == *stderr.p() {
            ctor_i8_ptr_i32_i8_ptr(
                t_1.p(),
                c"../../third_party/fuzztest/src/fuzztest/internal/logging.cc".as_ptr(),
                146,
                c"silenced_stderr != stderr".as_ptr(),
            );
            rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<68>(
                LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                c"RestoreStderr was called without calling DupandSilenceStderr first.".as_ptr() as *const [i8; 68],
            ));
        }
    }
    {
        rt::temp!(t_2, LogMessageFatal);
        if dup2(fileno(silenced_stderr), 2) == -1 {
            ctor_i8_ptr_i32_i8_ptr(
                t_2.p(),
                c"../../third_party/fuzztest/src/fuzztest/internal/logging.cc".as_ptr(),
                148,
                c"dup2(fileno(silenced_stderr), 2) != -1".as_ptr(),
            );
            rt::zeroed!(Voidify)
                .op_land_LogMessage_ref(WithPerror(LogMessage::InternalStream(t_2.live() as *mut LogMessage)));
        }
    }
    {
        rt::temp!(t_3, LogMessageFatal);
        if fclose(silenced_stderr) != 0 {
            ctor_i8_ptr_i32_i8_ptr(
                t_3.p(),
                c"../../third_party/fuzztest/src/fuzztest/internal/logging.cc".as_ptr(),
                149,
                c"fclose(silenced_stderr) == 0".as_ptr(),
            );
            rt::zeroed!(Voidify)
                .op_land_LogMessage_ref(WithPerror(LogMessage::InternalStream(t_3.live() as *mut LogMessage)));
        }
    }
    {
        rt::temp!(t_4, LogMessageFatal);
        if *stdout_file_.p() == *stdout.p() {
            ctor_i8_ptr_i32_i8_ptr(
                t_4.p(),
                c"../../third_party/fuzztest/src/fuzztest/internal/logging.cc".as_ptr(),
                150,
                c"stdout_file_ != stdout".as_ptr(),
            );
            rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_i8_array_ref::<68>(
                LogMessage::InternalStream(t_4.live() as *mut LogMessage),
                c"RestoreStdout was called without calling DupandSilenceStdout first.".as_ptr() as *const [i8; 68],
            ));
        }
    }
    {
        rt::temp!(t_5, LogMessageFatal);
        if dup2(fileno(*stdout_file_.p()), 1) == -1 {
            ctor_i8_ptr_i32_i8_ptr(
                t_5.p(),
                c"../../third_party/fuzztest/src/fuzztest/internal/logging.cc".as_ptr(),
                152,
                c"dup2(fileno(stdout_file_), 1) != -1".as_ptr(),
            );
            rt::zeroed!(Voidify)
                .op_land_LogMessage_ref(WithPerror(LogMessage::InternalStream(t_5.live() as *mut LogMessage)));
        }
    }
    {
        rt::temp!(t_6, LogMessageFatal);
        if fclose(*stdout_file_.p()) != 0 {
            ctor_i8_ptr_i32_i8_ptr(
                t_6.p(),
                c"../../third_party/fuzztest/src/fuzztest/internal/logging.cc".as_ptr(),
                153,
                c"fclose(stdout_file_) == 0".as_ptr(),
            );
            rt::zeroed!(Voidify)
                .op_land_LogMessage_ref(WithPerror(LogMessage::InternalStream(t_6.live() as *mut LogMessage)));
        }
    }
    *stdout_file_.p() = *stdout.p();
}

/// Check if FUZZTEST_SILENCE_TARGET env set.
pub unsafe fn IsSilenceTargetEnabled() -> bool {
    op_eq_i8_char_traits_i8_1(
        NullSafeStringView(getenv(c"FUZZTEST_SILENCE_TARGET".as_ptr())),
        basic_string_view::<i8, char_traits_i8> { __data_: c"1".as_ptr(), __size_: 1, _of: std::marker::PhantomData },
    )
}

pub unsafe fn Abort(file: *const i8, line: i32, message: *const basic_string<i8>) {
    rt::fprintf(
        GetStderr(),
        c"%s:%d: %s\n".as_ptr(),
        rt::va!(file, line, <basic_string<i8>>::__Cr_c_str_const_e0295(message)),
    );
    abort()
}

pub static test_abort_message: rt::Global<*const basic_string<i8>> =
    rt::Global::new(std::ptr::null::<basic_string<i8>>());

pub unsafe fn AbortInTest(message: *const basic_string<i8>) -> ! {
    // When we are within a test, we set the message here and call abort().
    // The signal handler will pickup the message and print it at the right time.
    rt::store_volatile(test_abort_message.p(), message);
    abort()
}
