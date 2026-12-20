// Copyright 2008, Google Inc.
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
// From third_party/googletest/src/googletest/src/gtest-port.cc

use crate::copies::lib::__ostream::basic_ostream::{
    op_shl_char_traits_i8_i8_ptr, op_shl_i8_char_traits_i8_allocator_i8, ostream,
};
use crate::imports::{dup, dup2, fflush, fseek, ftell, getpid, mkstemp, remove, stderr, stdout, strcmp, strtol};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__ostream::basic_ostream::endl_i8_char_traits_i8;
use crate::lib::__vector::vector::vector_string;
use crate::lib::fstream::ifstream;
use crate::lib::ios::ios_base;
use crate::lib::istream::istream;
use crate::lib::regex::{ECMAScript, match_default, regex};
use crate::lib::string::{
    basic_string, op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734,
};
use crate::lib::x86_64_linux_gnu::bits::stdio2::fread;
use crate::lib::x86_64_linux_gnu::bits::types::struct_FILE::_IO_FILE;
use crate::src::copies::lib::istream::op_shr_i8_char_traits_i8_allocator_i8;
use crate::test_::common::copies::lib::regex::{regex_match_i8_regex_traits_i8, regex_search_i8_regex_traits_i8};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::{Message, StreamableToString_i32};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_port::{
    Abort, Close, FClose, FOpen, GTEST_ERROR, GTEST_FATAL, GTEST_INFO, GTEST_WARNING, GTestLog, GTestLogSeverity,
    GetEnv, RE, ToUpper,
};
use crate::third_party::googletest::src::googletest::src::gtest::GetArgvs;

pub unsafe fn ReadProcFileField_usize(filename: *const basic_string<i8>, mut field: i32) -> usize {
    rt::local!(dummy, basic_string<i8>);
    <basic_string<i8>>::ctor(dummy);
    let _dummy = rt::guard(dummy);
    rt::local!(file, ifstream);
    ifstream::ctor(file, <basic_string<i8>>::__Cr_c_str_const_e0295(filename), ios_base::in_);
    let _file = rt::guard(file);
    while {
        let v_1 = field;
        field = v_1.wrapping_sub(1);
        v_1
    } > 0
    {
        op_shr_i8_char_traits_i8_allocator_i8(file as *mut istream, dummy);
    }
    let mut output: usize = 0;
    istream::op_shr_usize_ref(file as *mut istream, &raw mut output);
    output
}

/// Returns the number of active threads, or 0 when there is an error.
pub unsafe fn GetThreadCount() -> usize {
    rt::local!(filename, basic_string<i8>);
    {
        rt::temp!(t_1, Message);
        Message::ctor(t_1.p());
        Message::GetString(
            filename,
            Message::op_shl_i8_array_ref::<6>(
                Message::op_shl_i32(
                    Message::op_shl_i8_array_ref::<7>(t_1.live(), c"/proc/".as_ptr() as *const [i8; 7]),
                    getpid(),
                ),
                c"/stat".as_ptr() as *const [i8; 6],
            ),
        );
    }
    let _filename = rt::guard(filename);
    ReadProcFileField_usize(filename, 19)
}

impl RE {
    pub unsafe fn dtor(this: *mut Self) {
        regex::dtor(&raw mut (*this).regex_);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).pattern_);
    }

    /// Returns true if and only if regular expression re matches the entire str.
    pub unsafe fn FullMatch(str_: *const i8, re: *const Self) -> bool {
        if !(*re).is_valid_ || str_.is_null() {
            return false;
        }
        regex_match_i8_regex_traits_i8(str_, &raw const (*re).regex_, match_default)
    }

    /// Returns true if and only if regular expression re matches a substring of
    /// str (including str itself).
    pub unsafe fn PartialMatch(str_: *const i8, re: *const Self) -> bool {
        if !(*re).is_valid_ || str_.is_null() {
            return false;
        }
        regex_search_i8_regex_traits_i8(str_, &raw const (*re).regex_, match_default)
    }

    /// Initializes an RE from its string representation.
    pub unsafe fn Init(this: *mut Self, regex: *const i8) {
        <basic_string<i8>>::op_assign_i8_ptr(
            &raw mut (*this).pattern_,
            if regex.is_null() { rt::EMPTY.as_ptr() } else { regex },
        );
        (*this).is_valid_ = false;
        if regex.is_null() {
            {
                rt::temp!(t_1, Message);
                rt::temp!(t_3, AssertHelper);
                Message::ctor(t_1.p());
                let a_2 = Message::op_shl_i8_array_ref::<40>(
                    t_1.live(),
                    c"NULL is not a valid regular expression.".as_ptr() as *const [i8; 40],
                ) as *const Message;
                AssertHelper::ctor(
                    t_3.p(),
                    TestPartResult::kNonFatalFailure,
                    c"../../third_party/googletest/src/googletest/src/gtest-port.cc".as_ptr(),
                    792,
                    c"Failed".as_ptr(),
                );
                AssertHelper::op_assign(t_3.live(), a_2);
            }
            return;
        }
        {
            rt::temp!(t_4, regex);
            regex::ctor_i8_ptr(t_4.p(), regex, ECMAScript);
            regex::op_assign(&raw mut (*this).regex_, t_4.live());
        }
        (*this).is_valid_ = true;
    }
}

pub static kUnknownFile: rt::Const<[i8; 13]> = rt::Const::new(rt::chars(b"unknown file"));

pub unsafe fn FormatFileLocation(ret: *mut basic_string<i8>, file: *const i8, line: i32) {
    rt::local!(file_name, basic_string<i8>);
    <basic_string<i8>>::ctor_0(
        file_name,
        if file.is_null() { kUnknownFile.p() as *const i8 } else { file },
        rt::zeroed!(allocator<i8>),
    );
    let _file_name = rt::guard(file_name);
    if line < 0 {
        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(ret, file_name, c":".as_ptr());
        return;
    }
    {
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_1, basic_string<i8>);
        op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
            t_1.p(),
            {
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(t_2.p(), file_name, c":".as_ptr());
                t_2.live()
            },
            {
                StreamableToString_i32(t_3.p(), &raw const line);
                t_3.live()
            },
        );
        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(ret, t_1.live(), c":".as_ptr());
    }
}

pub unsafe fn FormatCompilerIndependentFileLocation(ret: *mut basic_string<i8>, file: *const i8, line: i32) {
    rt::local!(file_name, basic_string<i8>);
    <basic_string<i8>>::ctor_0(
        file_name,
        if file.is_null() { kUnknownFile.p() as *const i8 } else { file },
        rt::zeroed!(allocator<i8>),
    );
    let _file_name = rt::guard(file_name);
    if line < 0 {
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(ret, file_name);
    } else {
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(t_1.p(), file_name, c":".as_ptr());
            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(ret, t_1.live(), {
                StreamableToString_i32(t_2.p(), &raw const line);
                t_2.live()
            });
        }
    }
}

impl GTestLog {
    pub unsafe fn ctor(this: *mut Self, severity: GTestLogSeverity, file: *const i8, line: i32) {
        (*this).severity_ = severity;
        let marker = if severity == GTEST_INFO {
            c"[  INFO ]".as_ptr() as *const [i8; 10]
        } else if severity == GTEST_WARNING {
            c"[WARNING]".as_ptr() as *const [i8; 10]
        } else if severity == GTEST_ERROR {
            c"[ ERROR ]".as_ptr() as *const [i8; 10]
        } else {
            c"[ FATAL ]".as_ptr() as *const [i8; 10]
        } as *const i8;
        {
            rt::temp!(t_1, basic_string<i8>);
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            ostream::__Cr_op_shl_fn_54236(Self::GetStream(this), Some(endl_i8_char_traits_i8)),
                            marker,
                        ),
                        c" ".as_ptr(),
                    ),
                    <basic_string<i8>>::__Cr_c_str_const_e0295({
                        FormatFileLocation(t_1.p(), file, line);
                        t_1.live()
                    }),
                ),
                c": ".as_ptr(),
            );
        }
    }

    /// Flushes the buffers and, if severity is GTEST_FATAL, aborts the program.
    pub unsafe fn dtor(this: *mut Self) {
        ostream::__Cr_op_shl_fn_54236(Self::GetStream(this), Some(endl_i8_char_traits_i8));
        if (*this).severity_ == GTEST_FATAL {
            fflush(*stderr.p());
            Abort();
        }
    }
}

/// Object that captures an output stream (stdout/stderr).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CapturedStream {
    /// A stream to capture.
    pub fd_: i32,
    pub uncaptured_fd_: i32,
    /// Name of the temporary file holding the stderr output.
    pub filename_: basic_string<i8>,
}

impl CapturedStream {
    /// The ctor redirects the stream to a temporary file.
    #[inline]
    pub unsafe fn ctor(this: *mut Self, fd: i32) {
        (*this).fd_ = fd;
        (*this).uncaptured_fd_ = dup(fd);
        <basic_string<i8>>::ctor(&raw mut (*this).filename_);
        // There's no guarantee that a test has write access to the current
        // directory, so we create the temporary file in a temporary directory.
        rt::local!(name_template, basic_string<i8>);
        <basic_string<i8>>::ctor(name_template);
        let _name_template = rt::guard(name_template);
        <basic_string<i8>>::op_assign_i8_ptr(name_template, c"/tmp/".as_ptr());
        <basic_string<i8>>::append(name_template, c"gtest_captured_stream.XXXXXX".as_ptr());
        // mkstemp() modifies the string bytes in place, and does not go beyond the
        // string's length. This results in well-defined behavior in C++17.
        //
        // The const_cast is needed below C++17. The constraints on std::string
        // implementations in C++11 and above make assumption behind the const_cast
        // fairly safe.
        let captured_fd = mkstemp(<basic_string<i8>>::__Cr_data_2ff9e(name_template));
        if captured_fd == -1 {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_WARNING,
                    c"../../third_party/googletest/src/googletest/src/gtest-port.cc".as_ptr(),
                    967,
                );
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(
                        op_shl_char_traits_i8_i8_ptr(
                            GTestLog::GetStream(t_1.live()),
                            c"Failed to create tmp file ".as_ptr(),
                        ),
                        name_template,
                    ),
                    c" for test; does the test have access to the /tmp directory?".as_ptr(),
                );
            }
        }
        <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*this).filename_, name_template);
        fflush(std::ptr::null_mut::<_IO_FILE>());
        dup2(captured_fd, (*this).fd_);
        Close(captured_fd);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        remove(<basic_string<i8>>::__Cr_c_str_const_e0295(&raw const (*this).filename_));
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).filename_);
    }

    #[inline]
    pub unsafe fn GetCapturedString(ret: *mut basic_string<i8>, this: *mut Self) {
        if (*this).uncaptured_fd_ != -1 {
            // Restores the original stream.
            fflush(std::ptr::null_mut::<_IO_FILE>());
            dup2((*this).uncaptured_fd_, (*this).fd_);
            Close((*this).uncaptured_fd_);
            (*this).uncaptured_fd_ = -1;
        }
        let file = FOpen(<basic_string<i8>>::__Cr_c_str_const_e0295(&raw const (*this).filename_), c"r".as_ptr());
        if file.is_null() {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/src/gtest-port.cc".as_ptr(),
                    999,
                );
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(
                        op_shl_char_traits_i8_i8_ptr(
                            GTestLog::GetStream(t_1.live()),
                            c"Failed to open tmp file ".as_ptr(),
                        ),
                        &raw const (*this).filename_,
                    ),
                    c" for capturing stream.".as_ptr(),
                );
            }
        }
        ReadEntireFile(ret, file);
        let _content = rt::guard(ret);
        FClose(file);
        core::mem::forget(_content);
    }
}

pub static g_captured_stderr: rt::Global<*mut CapturedStream> = rt::Global::new(std::ptr::null_mut::<CapturedStream>());

pub static g_captured_stdout: rt::Global<*mut CapturedStream> = rt::Global::new(std::ptr::null_mut::<CapturedStream>());

/// Starts capturing an output stream (stdout/stderr).
pub unsafe fn CaptureStream(fd: i32, stream_name: *const i8, stream: *mut *mut CapturedStream) {
    if !(*stream).is_null() {
        {
            rt::temp!(t_1, GTestLog);
            GTestLog::ctor(
                t_1.p(),
                GTEST_FATAL,
                c"../../third_party/googletest/src/googletest/src/gtest-port.cc".as_ptr(),
                1026,
            );
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(GTestLog::GetStream(t_1.live()), c"Only one ".as_ptr()),
                    stream_name,
                ),
                c" capturer can exist at a time.".as_ptr(),
            );
        }
    }
    let p_2 = rt::operator_new(size_of::<CapturedStream>()) as *mut CapturedStream;
    CapturedStream::ctor(p_2, fd);
    *stream = p_2;
}

/// Stops capturing the output stream and returns the captured string.
pub unsafe fn GetCapturedStream(ret: *mut basic_string<i8>, captured_stream: *mut *mut CapturedStream) {
    CapturedStream::GetCapturedString(ret, *captured_stream);
    let _content = rt::guard(ret);
    if !(*captured_stream).is_null() {
        CapturedStream::dtor(*captured_stream);
        rt::operator_delete(*captured_stream as *mut rt::c_void);
    }
    *captured_stream = std::ptr::null_mut::<CapturedStream>();
    core::mem::forget(_content);
}

pub const kStdOutFileno: i32 = 1;

pub const kStdErrFileno: i32 = 2;

/// Starts capturing stdout.
pub unsafe fn CaptureStdout() { CaptureStream(kStdOutFileno, c"stdout".as_ptr(), g_captured_stdout.p()); }

/// Starts capturing stderr.
pub unsafe fn CaptureStderr() { CaptureStream(kStdErrFileno, c"stderr".as_ptr(), g_captured_stderr.p()); }

/// Stops capturing stdout and returns the captured string.
pub unsafe fn GetCapturedStdout(ret: *mut basic_string<i8>) { GetCapturedStream(ret, g_captured_stdout.p()); }

/// Stops capturing stderr and returns the captured string.
pub unsafe fn GetCapturedStderr(ret: *mut basic_string<i8>) { GetCapturedStream(ret, g_captured_stderr.p()); }

pub unsafe fn GetFileSize(file: *mut _IO_FILE) -> usize {
    fseek(file, 0, 2);
    ftell(file) as usize
}

pub unsafe fn ReadEntireFile(ret: *mut basic_string<i8>, file: *mut _IO_FILE) {
    let file_size = GetFileSize(file);
    let buffer = rt::operator_new(rt::array_size::<i8>(file_size, 0)) as *mut i8;
    let mut bytes_last_read: usize = 0; // # of bytes read in the last fread()
    let mut bytes_read: usize = 0; // # of bytes read so far
    fseek(file, 0, 0);
    // Keeps reading the file until we cannot read further or the
    // pre-determined file size is reached.
    loop {
        bytes_last_read = fread(buffer.add(bytes_read) as *mut rt::c_void, 1, file_size.wrapping_sub(bytes_read), file);
        bytes_read = bytes_read.wrapping_add(bytes_last_read);
        if !(bytes_last_read > 0 && bytes_read < file_size) {
            break;
        }
    }
    <basic_string<i8>>::ctor_i8_ptr(ret, buffer, bytes_read, rt::zeroed!(allocator<i8>));
    let _content = rt::guard(ret);
    if !buffer.is_null() {
        rt::operator_delete(buffer as *mut rt::c_void);
    }
    core::mem::forget(_content);
}

/// Owned.
pub static g_injected_test_argvs: rt::Global<*const vector_string> = rt::Global::new(std::ptr::null::<vector_string>());

pub unsafe fn GetInjectableArgvs(ret: *mut vector_string) {
    if !(*g_injected_test_argvs.p()).is_null() {
        vector_string::__Cr_ctor_vector_string_ref_80f08(ret, *g_injected_test_argvs.p());
        return;
    }
    GetArgvs(ret);
}

/// Deprecated: pass the args vector by value instead.
pub unsafe fn SetInjectableArgvs(new_argvs: *const vector_string) {
    if *g_injected_test_argvs.p() != new_argvs {
        let p_1 = *g_injected_test_argvs.p() as *mut vector_string;
        if !p_1.is_null() {
            vector_string::__Cr_dtor_617c0(p_1);
            rt::operator_delete(p_1 as *mut rt::c_void);
        }
    }
    *g_injected_test_argvs.p() = new_argvs;
}

pub unsafe fn SetInjectableArgvs_vector_string_ref(new_argvs: *const vector_string) {
    let p_1 = rt::operator_new(size_of::<vector_string>()) as *mut vector_string;
    vector_string::__Cr_ctor___wrap_iter_const_string_ptr_0___wrap_iter_const_string_ptr___wrap_iter_const__d0983(
        p_1,
        vector_string::begin_const(new_argvs),
        vector_string::end_const(new_argvs),
    );
    SetInjectableArgvs(p_1);
}

pub unsafe fn ClearInjectableArgvs() {
    let p_1 = *g_injected_test_argvs.p() as *mut vector_string;
    if !p_1.is_null() {
        vector_string::__Cr_dtor_617c0(p_1);
        rt::operator_delete(p_1 as *mut rt::c_void);
    }
    *g_injected_test_argvs.p() = std::ptr::null::<vector_string>();
}

/// Returns the name of the environment variable corresponding to the
/// given flag.  For example, FlagToEnvVar("foo") will return
/// "GTEST_FOO" in the open-source version.
pub unsafe fn FlagToEnvVar(ret: *mut basic_string<i8>, flag: *const i8) {
    rt::local!(full_flag, basic_string<i8>);
    {
        rt::temp!(t_1, Message);
        Message::ctor(t_1.p());
        Message::GetString(
            full_flag,
            Message::op_shl_const_i8(
                Message::op_shl_i8_array_ref::<7>(t_1.live(), c"gtest_".as_ptr() as *const [i8; 7]),
                flag,
            ),
        );
    }
    let _full_flag = rt::guard(full_flag);
    rt::local!(env_var, Message);
    Message::ctor(env_var);
    let _env_var = rt::guard(env_var);
    let mut i: usize = 0;
    while i != <basic_string<i8>>::__Cr_length_const_f9999(full_flag) {
        Message::testing_op_shl_i8_i8_ref_132_fc2ee(
            env_var,
            ToUpper(*<basic_string<i8>>::__Cr_op_index_usize_const_95e27(full_flag, i)),
        );
        i = i.wrapping_add(1);
    }
    Message::GetString(ret, env_var);
}

/// Parses 'str' for a 32-bit signed integer.  If successful, writes
/// the result to *value and returns true; otherwise leaves *value
/// unchanged and returns false.
pub unsafe fn ParseInt32(src_text: *const Message, str_: *const i8, value: *mut i32) -> bool {
    // Parses the environment variable as a decimal integer.
    let mut end: *mut i8 = std::ptr::null_mut::<i8>();
    let long_value = strtol(str_, &raw mut end, 10); // NOLINT
    // Has strtol() consumed all characters in the string?
    if *end != 0 {
        // No - an invalid character was encountered.
        rt::local!(msg, Message);
        Message::ctor(msg);
        let _msg = rt::guard(msg);
        Message::op_shl_i8_array_ref::<4>(
            Message::op_shl_const_i8(
                Message::op_shl_i8_array_ref::<13>(
                    Message::op_shl_i8_array_ref::<50>(
                        Message::op_shl_Message(
                            Message::op_shl_i8_array_ref::<10>(msg, c"WARNING: ".as_ptr() as *const [i8; 10]),
                            src_text,
                        ),
                        c" is expected to be a 32-bit integer, but actually".as_ptr() as *const [i8; 50],
                    ),
                    c" has value \"".as_ptr() as *const [i8; 13],
                ),
                str_,
            ),
            c"\".\n".as_ptr() as *const [i8; 4],
        );
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::printf(
                c"%s".as_ptr(),
                rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295({
                    Message::GetString(t_1.p(), msg);
                    t_1.live()
                })),
            );
        }
        fflush(*stdout.p());
        return false;
    }
    // Is the parsed value in the range of an int32_t?
    let result = long_value as i32;
    // The parsed value overflows as a long.  (strtol() returns
    // LONG_MAX or LONG_MIN when the input overflows.)
    // The parsed value overflows as an int32_t.
    if long_value == isize::MAX || long_value == (-isize::MAX).wrapping_sub(1) || result as isize != long_value {
        rt::local!(msg, Message);
        Message::ctor(msg);
        let _msg_2 = rt::guard(msg);
        Message::op_shl_i8_array_ref::<20>(
            Message::op_shl_const_i8(
                Message::op_shl_i8_array_ref::<12>(
                    Message::op_shl_i8_array_ref::<50>(
                        Message::op_shl_Message(
                            Message::op_shl_i8_array_ref::<10>(msg, c"WARNING: ".as_ptr() as *const [i8; 10]),
                            src_text,
                        ),
                        c" is expected to be a 32-bit integer, but actually".as_ptr() as *const [i8; 50],
                    ),
                    c" has value ".as_ptr() as *const [i8; 12],
                ),
                str_,
            ),
            c", which overflows.\n".as_ptr() as *const [i8; 20],
        );
        {
            rt::temp!(t_2, basic_string<i8>);
            rt::printf(
                c"%s".as_ptr(),
                rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295({
                    Message::GetString(t_2.p(), msg);
                    t_2.live()
                })),
            );
        }
        fflush(*stdout.p());
        return false;
    }
    *value = result;
    true
}

/// Parses a bool/int32_t/string from the environment variable
/// corresponding to the given Google Test flag.
/// Reads and returns the Boolean environment variable corresponding to
/// the given flag; if it's not set, returns default_value.
///
/// The value is considered true if and only if it's not "0".
pub unsafe fn BoolFromGTestEnv(flag: *const i8, default_value: bool) -> bool {
    rt::local!(env_var, basic_string<i8>);
    FlagToEnvVar(env_var, flag);
    let _env_var = rt::guard(env_var);
    let string_value = GetEnv(<basic_string<i8>>::__Cr_c_str_const_e0295(env_var));
    if string_value.is_null() { default_value } else { strcmp(string_value, c"0".as_ptr()) != 0 }
}

/// Reads and returns a 32-bit integer stored in the environment
/// variable corresponding to the given flag; if it isn't set or
/// doesn't represent a valid 32-bit integer, returns default_value.
pub unsafe fn Int32FromGTestEnv(flag: *const i8, default_value: i32) -> i32 {
    rt::local!(env_var, basic_string<i8>);
    FlagToEnvVar(env_var, flag);
    let _env_var = rt::guard(env_var);
    let string_value = GetEnv(<basic_string<i8>>::__Cr_c_str_const_e0295(env_var));
    if string_value.is_null() {
        // The environment variable is not set.
        return default_value;
    }
    let mut result = default_value;
    if {
        rt::temp!(t_1, Message);
        Message::ctor(t_1.p());
        !ParseInt32(
            Message::op_shl_string(
                Message::op_shl_i8_array_ref::<22>(t_1.live(), c"Environment variable ".as_ptr() as *const [i8; 22]),
                env_var,
            ),
            string_value,
            &raw mut result,
        )
    } {
        {
            rt::temp!(t_3, Message);
            rt::temp!(t_2, basic_string<i8>);
            rt::printf(
                c"The default value %s is used.\n".as_ptr(),
                rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295({
                    Message::GetString(
                        t_2.p(),
                        Message::op_shl_i32(
                            {
                                Message::ctor(t_3.p());
                                t_3.live()
                            },
                            default_value,
                        ),
                    );
                    t_2.live()
                })),
            );
        }
        fflush(*stdout.p());
        return default_value;
    }
    result
}

/// As a special case for the 'output' flag, if GTEST_OUTPUT is not
/// set, we look for XML_OUTPUT_FILE, which is set by the Bazel build
/// system.  The value of XML_OUTPUT_FILE is a filename without the
/// "xml:" prefix of GTEST_OUTPUT.
/// Note that this is meant to be called at the call site so it does
/// not check that the flag is 'output'
/// In essence this checks an env variable called XML_OUTPUT_FILE
/// and if it is set we prepend "xml:" to its value, if it not set we return ""
pub unsafe fn OutputFlagAlsoCheckEnvVar(ret: *mut basic_string<i8>) {
    <basic_string<i8>>::ctor_0(ret, rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
    let _default_value_for_output_flag = rt::guard(ret);
    let xml_output_file_env = GetEnv(c"XML_OUTPUT_FILE".as_ptr());
    if !xml_output_file_env.is_null() {
        {
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_1, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                t_1.p(),
                {
                    <basic_string<i8>>::ctor_0(t_2.p(), c"xml:".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                xml_output_file_env,
            );
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(ret, t_1.live());
        }
    }
    core::mem::forget(_default_value_for_output_flag);
}

/// Reads and returns the string environment variable corresponding to
/// the given flag; if it's not set, returns default_value.
pub unsafe fn StringFromGTestEnv(flag: *const i8, default_value: *const i8) -> *const i8 {
    rt::local!(env_var, basic_string<i8>);
    FlagToEnvVar(env_var, flag);
    let _env_var = rt::guard(env_var);
    let value = GetEnv(<basic_string<i8>>::__Cr_c_str_const_e0295(env_var));
    if value.is_null() { default_value } else { value }
}
