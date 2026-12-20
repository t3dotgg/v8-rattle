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

use crate::copies::lib::istream::basic_istream;
use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::imports::{dup, dup2, fflush, fseek, ftell, getpid, mkstemp, remove, stderr, stdout, strcmp, strtol};
use crate::lib::fstream::basic_ifstream;
use crate::lib::ios::ios_base;
use crate::lib::memory::allocator;
use crate::lib::ostream::{basic_ostream, print_str, print_string};
use crate::lib::regex::{ECMA_SCRIPT, MATCH_DEFAULT, basic_regex};
use crate::lib::string::{CharTraitsI8, add_move_move, add_move_str, add_str_string, basic_string};
use crate::lib::vector::VectorStringAllocator;
use crate::lib::x86_64_linux_gnu::bits::stdio2::fread;
use crate::lib::x86_64_linux_gnu::bits::types::struct_FILE::IOFILE;
use crate::src::copies::lib::istream::shr;
use crate::src::copies::lib::ostream::endl;
use crate::test_::common::copies::lib::regex::{regex_match, regex_search};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::{Message, streamable_to_string};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_port::{
    GTestLog, GTestLogSeverity, RE, abort, close, f_close, f_open, get_env, to_upper,
};
use crate::third_party::googletest::src::googletest::src::gtest::get_argvs;

pub unsafe fn read_proc_file_field(filename: *const basic_string<i8>, mut field: i32) -> usize {
    rt::object!(basic_string<i8>, dummy = <basic_string<i8>>::construct());
    rt::object!(file = basic_ifstream::construct_with_s(<basic_string<i8>>::c_str(filename), ios_base::IN));
    while {
        let v = field;
        field = v.wrapping_sub(1);
        v
    } > 0
    {
        shr(file as *mut basic_istream, dummy);
    }
    let mut output: usize = 0;
    basic_istream::shr_usize(file as *mut basic_istream, &raw mut output);
    output
}

/// Returns the number of active threads, or 0 when there is an error.
pub unsafe fn get_thread_count() -> usize {
    rt::local!(filename, basic_string<i8>);
    {
        rt::temp!(t, Message);
        Message::construct(t.p());
        Message::get_string(
            filename,
            Message::shl_i8_array::<6>(
                Message::shl::<i32>(Message::shl_i8_array::<7>(t.live(), rt::literal(b"/proc/\0")), getpid()),
                rt::literal(b"/stat\0"),
            ),
        );
    }
    let _filename = rt::guard(filename);
    read_proc_file_field(filename, 19)
}

impl RE {
    pub unsafe fn destroy(this: *mut Self) {
        basic_regex::destroy(&raw mut (*this).regex);
        <basic_string<i8>>::destroy(&raw mut (*this).pattern);
    }
}

impl Destroy<(), (), (), 0, 0, 0> for RE {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { RE::destroy(this) }
}

impl RE {
    /// Returns true if and only if regular expression re matches the entire str.
    pub unsafe fn full_match_str(str_: *const i8, re: *const Self) -> bool {
        if !(*re).is_valid || str_.is_null() {
            return false;
        }
        regex_match(str_, &raw const (*re).regex, MATCH_DEFAULT)
    }

    /// Returns true if and only if regular expression re matches a substring of
    /// str (including str itself).
    pub unsafe fn partial_match_str(str_: *const i8, re: *const Self) -> bool {
        if !(*re).is_valid || str_.is_null() {
            return false;
        }
        regex_search(str_, &raw const (*re).regex, MATCH_DEFAULT)
    }

    /// Initializes an RE from its string representation.
    pub unsafe fn init(this: *mut Self, regex: *const i8) {
        <basic_string<i8>>::assign_str_2(
            &raw mut (*this).pattern,
            if regex.is_null() { rt::EMPTY.as_ptr() } else { regex },
        );
        (*this).is_valid = false;
        if regex.is_null() {
            {
                rt::temp!(t, Message);
                rt::temp!(t_2, AssertHelper);
                Message::construct(t.p());
                let a = Message::shl_i8_array::<40>(t.live(), rt::literal(b"NULL is not a valid regular expression.\0"))
                    as *const Message;
                AssertHelper::construct(
                    t_2.p(),
                    TestPartResultType::NonFatalFailure,
                    c"../../third_party/googletest/src/googletest/src/gtest-port.cc".as_ptr(),
                    792,
                    c"Failed".as_ptr(),
                );
                AssertHelper::assign(t_2.live(), a);
            }
            return;
        }
        {
            rt::temp!(t, basic_regex);
            basic_regex::construct_with_p(t.p(), regex, ECMA_SCRIPT);
            basic_regex::assign_move(&raw mut (*this).regex, t.live());
        }
        (*this).is_valid = true;
    }
}

pub static UNKNOWN_FILE: rt::Const<[i8; 13]> = rt::Const::new(rt::chars(b"unknown file"));

pub unsafe fn format_file_location(ret: *mut basic_string<i8>, file: *const i8, line: i32) {
    rt::object!(
        basic_string<i8>,
        file_name = <basic_string<i8>>::construct_with_s(
            if file.is_null() { UNKNOWN_FILE.p() as *const i8 } else { file },
            rt::zeroed!(allocator<i8>)
        )
    );
    if line < 0 {
        add_str_string(ret, file_name, c":".as_ptr());
        return;
    }
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        add_move_move(
            t_3.p(),
            {
                add_str_string(t.p(), file_name, c":".as_ptr());
                t.live()
            },
            {
                streamable_to_string::<i32>(t_2.p(), &raw const line);
                t_2.live()
            },
        );
        add_move_str(ret, t_3.live(), c":".as_ptr());
    }
}

pub unsafe fn format_compiler_independent_file_location(ret: *mut basic_string<i8>, file: *const i8, line: i32) {
    rt::object!(
        basic_string<i8>,
        file_name = <basic_string<i8>>::construct_with_s(
            if file.is_null() { UNKNOWN_FILE.p() as *const i8 } else { file },
            rt::zeroed!(allocator<i8>)
        )
    );
    if line < 0 {
        <basic_string<i8>>::construct_copy(ret, file_name);
    } else {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            add_str_string(t.p(), file_name, c":".as_ptr());
            add_move_move(ret, t.live(), {
                streamable_to_string::<i32>(t_2.p(), &raw const line);
                t_2.live()
            });
        }
    }
}

impl GTestLog {
    pub unsafe fn construct(this: *mut Self, severity: GTestLogSeverity, file: *const i8, line: i32) {
        (*this).severity = severity;
        let marker = if matches!(severity, GTestLogSeverity::GTEST_INFO) {
            rt::literal(b"[  INFO ]\0")
        } else if matches!(severity, GTestLogSeverity::GTEST_WARNING) {
            rt::literal(b"[WARNING]\0")
        } else if matches!(severity, GTestLogSeverity::GTEST_ERROR) {
            rt::literal(b"[ ERROR ]\0")
        } else {
            rt::literal(b"[ FATAL ]\0")
        } as *const i8;
        {
            rt::temp!(t, basic_string<i8>);
            print_str(
                print_str(
                    print_str(print_str(basic_ostream::shl(Self::get_stream(this), Some(endl)), marker), c" ".as_ptr()),
                    <basic_string<i8>>::c_str({
                        format_file_location(t.p(), file, line);
                        t.live()
                    }),
                ),
                c": ".as_ptr(),
            );
        }
    }

    /// Flushes the buffers and, if severity is GTEST_FATAL, aborts the program.
    pub unsafe fn destroy(this: *mut Self) {
        basic_ostream::shl(Self::get_stream(this), Some(endl));
        if matches!((*this).severity, GTestLogSeverity::GTEST_FATAL) {
            fflush(*stderr.p());
            abort();
        }
    }
}

/// Object that captures an output stream (stdout/stderr).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CapturedStream {
    /// A stream to capture.
    pub fd: i32,
    pub uncaptured_fd: i32,
    /// Name of the temporary file holding the stderr output.
    pub filename: basic_string<i8>,
}

impl CapturedStream {
    /// The ctor redirects the stream to a temporary file.
    #[inline]
    pub unsafe fn construct(this: *mut Self, fd: i32) {
        (*this).fd = fd;
        (*this).uncaptured_fd = dup(fd);
        <basic_string<i8>>::construct(&raw mut (*this).filename);
        // There's no guarantee that a test has write access to the current
        // directory, so we create the temporary file in a temporary directory.
        rt::object!(basic_string<i8>, name_template = <basic_string<i8>>::construct());
        <basic_string<i8>>::assign_str_2(name_template, c"/tmp/".as_ptr());
        <basic_string<i8>>::append_i8(name_template, c"gtest_captured_stream.XXXXXX".as_ptr());
        // mkstemp() modifies the string bytes in place, and does not go beyond the
        // string's length. This results in well-defined behavior in C++17.
        //
        // The const_cast is needed below C++17. The constraints on std::string
        // implementations in C++11 and above make assumption behind the const_cast
        // fairly safe.
        let captured_fd = mkstemp(<basic_string<i8>>::data_mut(name_template));
        if captured_fd == -1 {
            {
                rt::temp!(t, GTestLog);
                GTestLog::construct(
                    t.p(),
                    GTestLogSeverity::GTEST_WARNING,
                    c"../../third_party/googletest/src/googletest/src/gtest-port.cc".as_ptr(),
                    967,
                );
                print_str(
                    print_string(
                        print_str(GTestLog::get_stream(t.live()), c"Failed to create tmp file ".as_ptr()),
                        name_template,
                    ),
                    c" for test; does the test have access to the /tmp directory?".as_ptr(),
                );
            }
        }
        <basic_string<i8>>::assign_move(&raw mut (*this).filename, name_template);
        fflush(std::ptr::null_mut::<IOFILE>());
        dup2(captured_fd, (*this).fd);
        close(captured_fd);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        remove(<basic_string<i8>>::c_str(&raw const (*this).filename));
        <basic_string<i8>>::destroy(&raw mut (*this).filename);
    }

    #[inline]
    pub unsafe fn get_captured_string(ret: *mut basic_string<i8>, this: *mut Self) {
        if (*this).uncaptured_fd != -1 {
            // Restores the original stream.
            fflush(std::ptr::null_mut::<IOFILE>());
            dup2((*this).uncaptured_fd, (*this).fd);
            close((*this).uncaptured_fd);
            (*this).uncaptured_fd = -1;
        }
        let file = f_open(<basic_string<i8>>::c_str(&raw const (*this).filename), c"r".as_ptr());
        if file.is_null() {
            {
                rt::temp!(t, GTestLog);
                GTestLog::construct(
                    t.p(),
                    GTestLogSeverity::GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/src/gtest-port.cc".as_ptr(),
                    999,
                );
                print_str(
                    print_string(
                        print_str(GTestLog::get_stream(t.live()), c"Failed to open tmp file ".as_ptr()),
                        &raw const (*this).filename,
                    ),
                    c" for capturing stream.".as_ptr(),
                );
            }
        }
        read_entire_file(ret, file);
        let _content = rt::guard(ret);
        f_close(file);
        core::mem::forget(_content);
    }
}

pub static G_CAPTURED_STDERR: rt::Global<*mut CapturedStream> = rt::Global::new(std::ptr::null_mut::<CapturedStream>());

pub static G_CAPTURED_STDOUT: rt::Global<*mut CapturedStream> = rt::Global::new(std::ptr::null_mut::<CapturedStream>());

/// Starts capturing an output stream (stdout/stderr).
pub unsafe fn capture_stream(fd: i32, stream_name: *const i8, stream: *mut *mut CapturedStream) {
    if !(*stream).is_null() {
        {
            rt::temp!(t, GTestLog);
            GTestLog::construct(
                t.p(),
                GTestLogSeverity::GTEST_FATAL,
                c"../../third_party/googletest/src/googletest/src/gtest-port.cc".as_ptr(),
                1026,
            );
            print_str(
                print_str(print_str(GTestLog::get_stream(t.live()), c"Only one ".as_ptr()), stream_name),
                c" capturer can exist at a time.".as_ptr(),
            );
        }
    }
    let p = rt::operator_new(size_of::<CapturedStream>()) as *mut CapturedStream;
    CapturedStream::construct(p, fd);
    *stream = p;
}

/// Stops capturing the output stream and returns the captured string.
pub unsafe fn get_captured_stream(ret: *mut basic_string<i8>, captured_stream: *mut *mut CapturedStream) {
    CapturedStream::get_captured_string(ret, *captured_stream);
    let _content = rt::guard(ret);
    if !(*captured_stream).is_null() {
        CapturedStream::destroy(*captured_stream);
        rt::operator_delete(*captured_stream as *mut rt::c_void);
    }
    *captured_stream = std::ptr::null_mut::<CapturedStream>();
    core::mem::forget(_content);
}

pub const STD_OUT_FILENO: i32 = 1;

pub const STD_ERR_FILENO: i32 = 2;

/// Starts capturing stdout.
pub unsafe fn capture_stdout() { capture_stream(STD_OUT_FILENO, c"stdout".as_ptr(), G_CAPTURED_STDOUT.p()); }

/// Starts capturing stderr.
pub unsafe fn capture_stderr() { capture_stream(STD_ERR_FILENO, c"stderr".as_ptr(), G_CAPTURED_STDERR.p()); }

/// Stops capturing stdout and returns the captured string.
pub unsafe fn get_captured_stdout(ret: *mut basic_string<i8>) { get_captured_stream(ret, G_CAPTURED_STDOUT.p()); }

/// Stops capturing stderr and returns the captured string.
pub unsafe fn get_captured_stderr(ret: *mut basic_string<i8>) { get_captured_stream(ret, G_CAPTURED_STDERR.p()); }

pub unsafe fn get_file_size(file: *mut IOFILE) -> usize {
    fseek(file, 0, 2);
    ftell(file) as usize
}

pub unsafe fn read_entire_file(ret: *mut basic_string<i8>, file: *mut IOFILE) {
    let file_size = get_file_size(file);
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
    <basic_string<i8>>::construct_with_s_and_n(ret, buffer, bytes_read, rt::zeroed!(allocator<i8>));
    let _content = rt::guard(ret);
    if !buffer.is_null() {
        rt::operator_delete(buffer as *mut rt::c_void);
    }
    core::mem::forget(_content);
}

/// Owned.
pub static G_INJECTED_TEST_ARGVS: rt::Global<*const VectorStringAllocator> =
    rt::Global::new(std::ptr::null::<VectorStringAllocator>());

pub unsafe fn get_injectable_argvs(ret: *mut VectorStringAllocator) {
    if !(*G_INJECTED_TEST_ARGVS.p()).is_null() {
        VectorStringAllocator::construct_copy_string(ret, *G_INJECTED_TEST_ARGVS.p());
        return;
    }
    get_argvs(ret);
}

/// Deprecated: pass the args vector by value instead.
pub unsafe fn set_injectable_argvs(new_argvs: *const VectorStringAllocator) {
    if *G_INJECTED_TEST_ARGVS.p() != new_argvs {
        let p = *G_INJECTED_TEST_ARGVS.p() as *mut VectorStringAllocator;
        if !p.is_null() {
            VectorStringAllocator::destroy_2(p);
            rt::operator_delete(p as *mut rt::c_void);
        }
    }
    *G_INJECTED_TEST_ARGVS.p() = new_argvs;
}

pub unsafe fn set_injectable_argvs_string(new_argvs: *const VectorStringAllocator) {
    let p = rt::operator_new(size_of::<VectorStringAllocator>()) as *mut VectorStringAllocator;
    VectorStringAllocator::construct_with_first_first_string_ptr___wrap_iter_2(
        p,
        VectorStringAllocator::begin_const(new_argvs),
        VectorStringAllocator::end_const(new_argvs),
    );
    set_injectable_argvs(p);
}

pub unsafe fn clear_injectable_argvs() {
    let p = *G_INJECTED_TEST_ARGVS.p() as *mut VectorStringAllocator;
    if !p.is_null() {
        VectorStringAllocator::destroy_2(p);
        rt::operator_delete(p as *mut rt::c_void);
    }
    *G_INJECTED_TEST_ARGVS.p() = std::ptr::null::<VectorStringAllocator>();
}

/// Returns the name of the environment variable corresponding to the
/// given flag.  For example, flag_to_env_var("foo") will return
/// "GTEST_FOO" in the open-source version.
pub unsafe fn flag_to_env_var(ret: *mut basic_string<i8>, flag: *const i8) {
    rt::local!(full_flag, basic_string<i8>);
    {
        rt::temp!(t, Message);
        Message::construct(t.p());
        Message::get_string(
            full_flag,
            Message::shl_i8_const(Message::shl_i8_array::<7>(t.live(), rt::literal(b"gtest_\0")), flag),
        );
    }
    let _full_flag = rt::guard(full_flag);
    rt::object!(env_var = Message::construct());
    let mut i: usize = 0;
    while i != <basic_string<i8>>::length(full_flag) {
        Message::shl_2::<i8, CharTraitsI8>(env_var, to_upper(*<basic_string<i8>>::index(full_flag, i)));
        i = i.wrapping_add(1);
    }
    Message::get_string(ret, env_var);
}

/// Parses 'str' for a 32-bit signed integer.  If successful, writes
/// the result to *value and returns true; otherwise leaves *value
/// unchanged and returns false.
pub unsafe fn parse_int32(src_text: *const Message, str_: *const i8, value: *mut i32) -> bool {
    // Parses the environment variable as a decimal integer.
    let mut end: *mut i8 = std::ptr::null_mut::<i8>();
    let long_value = strtol(str_, &raw mut end, 10); // NOLINT
    // Has strtol() consumed all characters in the string?
    if *end != 0 {
        // No - an invalid character was encountered.
        rt::object!(msg = Message::construct());
        Message::shl_i8_array::<4>(
            Message::shl_i8_const(
                Message::shl_i8_array::<13>(
                    Message::shl_i8_array::<50>(
                        Message::shl_3::<*const Message>(
                            Message::shl_i8_array::<10>(msg, rt::literal(b"WARNING: \0")),
                            src_text,
                        ),
                        rt::literal(b" is expected to be a 32-bit integer, but actually\0"),
                    ),
                    rt::literal(b" has value \"\0"),
                ),
                str_,
            ),
            rt::literal(b"\".\n\0"),
        );
        {
            rt::temp!(t, basic_string<i8>);
            rt::printf(
                c"%s".as_ptr(),
                rt::va!(<basic_string<i8>>::c_str({
                    Message::get_string(t.p(), msg);
                    t.live()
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
    if long_value == isize::MAX || long_value == -isize::MAX - 1 || result as isize != long_value {
        rt::object!(msg = Message::construct());
        Message::shl_i8_array::<20>(
            Message::shl_i8_const(
                Message::shl_i8_array::<12>(
                    Message::shl_i8_array::<50>(
                        Message::shl_3::<*const Message>(
                            Message::shl_i8_array::<10>(msg, rt::literal(b"WARNING: \0")),
                            src_text,
                        ),
                        rt::literal(b" is expected to be a 32-bit integer, but actually\0"),
                    ),
                    rt::literal(b" has value \0"),
                ),
                str_,
            ),
            rt::literal(b", which overflows.\n\0"),
        );
        {
            rt::temp!(t, basic_string<i8>);
            rt::printf(
                c"%s".as_ptr(),
                rt::va!(<basic_string<i8>>::c_str({
                    Message::get_string(t.p(), msg);
                    t.live()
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
pub unsafe fn bool_from_g_test_env(flag: *const i8, default_value: bool) -> bool {
    rt::object!(basic_string<i8>, env_var = flag_to_env_var(flag));
    let string_value = get_env(<basic_string<i8>>::c_str(env_var));
    if string_value.is_null() { default_value } else { strcmp(string_value, c"0".as_ptr()) != 0 }
}

/// Reads and returns a 32-bit integer stored in the environment
/// variable corresponding to the given flag; if it isn't set or
/// doesn't represent a valid 32-bit integer, returns default_value.
pub unsafe fn int32_from_g_test_env(flag: *const i8, default_value: i32) -> i32 {
    rt::object!(basic_string<i8>, env_var = flag_to_env_var(flag));
    let string_value = get_env(<basic_string<i8>>::c_str(env_var));
    if string_value.is_null() {
        // The environment variable is not set.
        return default_value;
    }
    let mut result = default_value;
    if {
        rt::temp!(t, Message);
        Message::construct(t.p());
        !parse_int32(
            Message::shl_string(
                Message::shl_i8_array::<22>(t.live(), rt::literal(b"Environment variable \0")),
                env_var,
            ),
            string_value,
            &raw mut result,
        )
    } {
        {
            rt::temp!(t, Message);
            rt::temp!(t_2, basic_string<i8>);
            rt::printf(
                c"The default value %s is used.\n".as_ptr(),
                rt::va!(<basic_string<i8>>::c_str({
                    Message::get_string(
                        t_2.p(),
                        Message::shl::<i32>(
                            {
                                Message::construct(t.p());
                                t.live()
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
pub unsafe fn output_flag_also_check_env_var(ret: *mut basic_string<i8>) {
    <basic_string<i8>>::construct_with_s(ret, rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
    let _default_value_for_output_flag = rt::guard(ret);
    let xml_output_file_env = get_env(c"XML_OUTPUT_FILE".as_ptr());
    if !xml_output_file_env.is_null() {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            add_move_str(
                t_2.p(),
                {
                    <basic_string<i8>>::construct_with_s(t.p(), c"xml:".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
                xml_output_file_env,
            );
            <basic_string<i8>>::assign_move(ret, t_2.live());
        }
    }
    core::mem::forget(_default_value_for_output_flag);
}

/// Reads and returns the string environment variable corresponding to
/// the given flag; if it's not set, returns default_value.
pub unsafe fn string_from_g_test_env(flag: *const i8, default_value: *const i8) -> *const i8 {
    rt::object!(basic_string<i8>, env_var = flag_to_env_var(flag));
    let value = get_env(<basic_string<i8>>::c_str(env_var));
    if value.is_null() { default_value } else { value }
}
