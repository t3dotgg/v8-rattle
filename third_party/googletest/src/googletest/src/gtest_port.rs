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

use std::ptr;
use crate::copies::lib::istream::istream;
use crate::imports::{dup, dup2, fflush, fseek, ftell, getpid, mkstemp, remove, stderr, stdout, strcmp, strtol};
use crate::lib::fstream::ifstream;
use crate::lib::ios::ios_base;
use crate::lib::memory::allocator;
use crate::lib::ostream::{print_str, print_string};
use crate::lib::regex::{ECMA_SCRIPT, MATCH_DEFAULT, regex};
use crate::lib::string::{add_string, add_string_copy, add_string_string, string};
use crate::lib::vector::vector;
use crate::lib::x86_64_linux_gnu::bits::stdio2::fread;
use crate::lib::x86_64_linux_gnu::bits::types::struct_FILE::IOFILE;
use crate::src::copies::lib::istream::shr;
use crate::src::copies::lib::ostream::endl_plain;
use crate::test_::common::copies::lib::regex::{regex_match, regex_search};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::{Message, streamable_to_string};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_port::{
    GTestLog, GTestLogSeverity, RE, abort, close, f_close, f_open, get_env, to_upper,
};
use crate::third_party::googletest::src::googletest::src::gtest::get_argvs;
use rt::{Place as _, Ptr, Text as _};

pub unsafe fn read_proc_file_field(filename: Ptr<string>, mut field: i32) -> usize {
    rt::scoped!(string, dummy = string::new());
    rt::object!(file = ifstream::construct_with_value(filename.c_str(), ios_base::IN));
    while {
        let v = field;
        field = v.wrapping_sub(1);
        v
    } > 0
    {
        shr(file.cast(), dummy.p());
    }
    let mut output: usize = 0;
    file.cast::<istream>().shr_usize(output.p());
    output
}

/// Returns the number of active threads, or 0 when there is an error.
pub unsafe fn get_thread_count() -> usize {
    rt::local!(filename, string);
    {
        rt::object!(t = Message::construct());
        t.shl_i8_array::<7>(Ptr::new(rt::literal(b"/proc/\0")))
            .shl(getpid())
            .shl_i8_array::<6>(Ptr::new(rt::literal(b"/stat\0")))
            .get_string(filename);
    }
    let _filename = rt::guard(filename);
    read_proc_file_field(filename, 19)
}

impl RE {
    pub unsafe fn destroy(&self) {
        self.regex.destroy();
        self.pattern.destroy();
    }

    /// Returns true if and only if regular expression re matches the entire str.
    pub unsafe fn full_match_str(str_: Ptr<i8>, re: Ptr<Self>) -> bool {
        if !re.is_valid || str_.is_null() {
            return false;
        }
        regex_match(str_, re.regex.p(), MATCH_DEFAULT)
    }

    /// Returns true if and only if regular expression re matches a substring of
    /// str (including str itself).
    pub unsafe fn partial_match_str(str_: Ptr<i8>, re: Ptr<Self>) -> bool {
        if !re.is_valid || str_.is_null() {
            return false;
        }
        regex_search(str_, re.regex.p(), MATCH_DEFAULT)
    }

    /// Initializes an RE from its string representation.
    pub unsafe fn init(&self, regex: Ptr<i8>) {
        self.pattern.assign_str_2(if regex.is_null() { Ptr::new(rt::EMPTY.as_ptr()) } else { regex });
        self.m().is_valid = false;
        if regex.is_null() {
            {
                rt::object!(t = Message::construct());
                let a = t.shl_i8_array::<40>(Ptr::new(rt::literal(b"NULL is not a valid regular expression.\0")));
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/googletest/src/googletest/src/gtest-port.cc".p(),
                        792,
                        c"Failed".p()
                    )
                );
                t_2.assign(a);
            }
            return;
        }
        {
            rt::object!(t = regex::construct_with_c_str(regex, ECMA_SCRIPT));
            self.regex.assign_move(t);
        }
        self.m().is_valid = true;
    }
}

pub static UNKNOWN_FILE: rt::Const<[i8; 13]> = rt::Const::new(rt::chars(b"unknown file"));

pub unsafe fn format_file_location(ret: Ptr<string>, file: Ptr<i8>, line: i32) {
    rt::scoped!(
        string,
        file_name =
            string::with_value(if file.is_null() { UNKNOWN_FILE.p().cast() } else { file }, rt::zeroed!(allocator<i8>))
    );
    if line < 0 {
        add_string_copy(ret, file_name.p(), c":".p());
        return;
    }
    rt::object!(string, t = add_string_copy(file_name.p(), c":".p()));
    rt::object!(string, t_2 = streamable_to_string::<i32, i32>(line.p()));
    rt::object!(string, t_3 = add_string_string(t, t_2));
    add_string(ret, t_3, c":".p());
}

pub unsafe fn format_compiler_independent_file_location(ret: Ptr<string>, file: Ptr<i8>, line: i32) {
    rt::scoped!(
        string,
        file_name =
            string::with_value(if file.is_null() { UNKNOWN_FILE.p().cast() } else { file }, rt::zeroed!(allocator<i8>))
    );
    if line < 0 {
        *ret.m() = string::new_copy(file_name.p());
    } else {
        rt::object!(string, t = add_string_copy(file_name.p(), c":".p()));
        rt::object!(string, t_2 = streamable_to_string::<i32, i32>(line.p()));
        add_string_string(ret, t, t_2);
    }
}

impl GTestLog {
    pub unsafe fn construct(&self, severity: GTestLogSeverity, file: Ptr<i8>, line: i32) {
        self.m().severity = severity;
        let marker = (if matches!(severity, GTestLogSeverity::GTEST_INFO) {
            Ptr::new(rt::literal(b"[  INFO ]\0"))
        } else if matches!(severity, GTestLogSeverity::GTEST_WARNING) {
            Ptr::new(rt::literal(b"[WARNING]\0"))
        } else if matches!(severity, GTestLogSeverity::GTEST_ERROR) {
            Ptr::new(rt::literal(b"[ ERROR ]\0"))
        } else {
            Ptr::new(rt::literal(b"[ FATAL ]\0"))
        })
        .cast::<i8>();
        let a = print_str(print_str(self.get_stream().shl(Some(endl_plain)), marker), c" ".p());
        rt::object!(string, t = format_file_location(file, line));
        print_str(print_str(a, t.c_str()), c": ".p());
    }

    /// Flushes the buffers and, if severity is GTEST_FATAL, aborts the program.
    pub unsafe fn destroy(&self) {
        self.get_stream().shl(Some(endl_plain));
        if matches!(self.severity, GTestLogSeverity::GTEST_FATAL) {
            fflush((*stderr.p()).raw());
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
    pub filename: string,
}

impl CapturedStream {
    /// The ctor redirects the stream to a temporary file.
    #[inline]
    pub unsafe fn new(fd: i32) -> Self {
        let this = Self { fd, uncaptured_fd: dup(fd), filename: string::new() };
        // There's no guarantee that a test has write access to the current
        // directory, so we create the temporary file in a temporary directory.
        rt::scoped!(string, name_template = string::new());
        name_template.assign_str_2(c"/tmp/".p());
        name_template.append_i8(c"gtest_captured_stream.XXXXXX".p());
        // mkstemp() modifies the string bytes in place, and does not go beyond the
        // string's length. This results in well-defined behavior in C++17.
        //
        // The const_cast is needed below C++17. The constraints on std::string
        // implementations in C++11 and above make assumption behind the const_cast
        // fairly safe.
        let captured_fd = mkstemp(name_template.data_mut().raw());
        if captured_fd == -1 {
            rt::temp!(t, GTestLog);
            t.p().construct(
                GTestLogSeverity::GTEST_WARNING,
                c"../../third_party/googletest/src/googletest/src/gtest-port.cc".p(),
                967,
            );
            print_str(
                print_string(print_str(t.live().get_stream(), c"Failed to create tmp file ".p()), name_template.p()),
                c" for test; does the test have access to the /tmp directory?".p(),
            );
        }
        this.filename.assign_move(name_template.p());
        fflush(ptr::null_mut());
        dup2(captured_fd, this.fd);
        close(captured_fd);
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        remove(self.filename.c_str().raw());
        self.filename.destroy();
    }

    #[inline]
    pub unsafe fn get_captured_string(&self, ret: Ptr<string>) {
        if self.uncaptured_fd != -1 {
            // Restores the original stream.
            fflush(ptr::null_mut());
            dup2(self.uncaptured_fd, self.fd);
            close(self.uncaptured_fd);
            self.m().uncaptured_fd = -1;
        }
        let file = f_open(self.filename.c_str(), c"r".p());
        if file.is_null() {
            rt::temp!(t, GTestLog);
            t.p().construct(
                GTestLogSeverity::GTEST_FATAL,
                c"../../third_party/googletest/src/googletest/src/gtest-port.cc".p(),
                999,
            );
            print_str(
                print_string(print_str(t.live().get_stream(), c"Failed to open tmp file ".p()), self.filename.p()),
                c" for capturing stream.".p(),
            );
        }
        read_entire_file(ret, file);
        let _content = rt::guard(ret);
        f_close(file);
        core::mem::forget(_content);
    }
}

pub static G_CAPTURED_STDERR: rt::Global<Ptr<CapturedStream>> = rt::Global::new(Ptr::null());

pub static G_CAPTURED_STDOUT: rt::Global<Ptr<CapturedStream>> = rt::Global::new(Ptr::null());

/// Starts capturing an output stream (stdout/stderr).
pub unsafe fn capture_stream(fd: i32, stream_name: Ptr<i8>, stream: Ptr<Ptr<CapturedStream>>) {
    if !(*stream).is_null() {
        rt::temp!(t, GTestLog);
        t.p().construct(
            GTestLogSeverity::GTEST_FATAL,
            c"../../third_party/googletest/src/googletest/src/gtest-port.cc".p(),
            1026,
        );
        print_str(
            print_str(print_str(t.live().get_stream(), c"Only one ".p()), stream_name),
            c" capturer can exist at a time.".p(),
        );
    }
    *stream.m() =
        rt::new_at(rt::operator_new(size_of::<CapturedStream>()).cast::<CapturedStream>(), CapturedStream::new(fd));
}

/// Stops capturing the output stream and returns the captured string.
pub unsafe fn get_captured_stream(ret: Ptr<string>, captured_stream: Ptr<Ptr<CapturedStream>>) {
    (*captured_stream).get_captured_string(ret);
    let _content = rt::guard(ret);
    if !(*captured_stream).is_null() {
        (*captured_stream).destroy();
        rt::operator_delete((*captured_stream).cast::<rt::c_void>());
    }
    *captured_stream.m() = Ptr::null();
    core::mem::forget(_content);
}

pub const STD_OUT_FILENO: i32 = 1;

pub const STD_ERR_FILENO: i32 = 2;

/// Starts capturing stdout.
pub unsafe fn capture_stdout() { capture_stream(STD_OUT_FILENO, c"stdout".p(), G_CAPTURED_STDOUT.p()); }

/// Starts capturing stderr.
pub unsafe fn capture_stderr() { capture_stream(STD_ERR_FILENO, c"stderr".p(), G_CAPTURED_STDERR.p()); }

/// Stops capturing stdout and returns the captured string.
pub unsafe fn get_captured_stdout(ret: Ptr<string>) { get_captured_stream(ret, G_CAPTURED_STDOUT.p()); }

/// Stops capturing stderr and returns the captured string.
pub unsafe fn get_captured_stderr(ret: Ptr<string>) { get_captured_stream(ret, G_CAPTURED_STDERR.p()); }

pub unsafe fn get_file_size(file: Ptr<IOFILE>) -> usize {
    fseek(file.raw(), 0, 2);
    ftell(file.raw()) as usize
}

pub unsafe fn read_entire_file(ret: Ptr<string>, file: Ptr<IOFILE>) {
    let file_size = get_file_size(file);
    let buffer = rt::operator_new_array(rt::array_size::<i8>(file_size, 0)).cast::<i8>();
    let mut bytes_last_read: usize = 0; // # of bytes read in the last fread()
    let mut bytes_read: usize = 0; // # of bytes read so far
    fseek(file.raw(), 0, 0);
    // Keeps reading the file until we cannot read further or the
    // pre-determined file size is reached.
    loop {
        bytes_last_read =
            fread(buffer.add(bytes_read).raw() as *mut rt::c_void, 1, file_size.wrapping_sub(bytes_read), file.raw());
        bytes_read = bytes_read.wrapping_add(bytes_last_read);
        if !(bytes_last_read > 0 && bytes_read < file_size) {
            break;
        }
    }
    *ret.m() = string::with_value_and_n(buffer, bytes_read, rt::zeroed!(allocator<i8>));
    let _content = rt::guard(ret);
    if !buffer.is_null() {
        rt::operator_delete_array(buffer.cast::<rt::c_void>());
    }
    core::mem::forget(_content);
}

/// Owned.
pub static G_INJECTED_TEST_ARGVS: rt::Global<Ptr<vector<string, allocator<string>>>> = rt::Global::new(Ptr::null());

pub unsafe fn get_injectable_argvs(ret: Ptr<vector<string, allocator<string>>>) {
    if !(*G_INJECTED_TEST_ARGVS.p()).is_null() {
        *ret.m() = vector::new_copy_vector(*G_INJECTED_TEST_ARGVS.p());
        return;
    }
    get_argvs(ret);
}

/// Deprecated: pass the args vector by value instead.
pub unsafe fn set_injectable_argvs(new_argvs: Ptr<vector<string, allocator<string>>>) {
    if *G_INJECTED_TEST_ARGVS.p() != new_argvs {
        let p = *G_INJECTED_TEST_ARGVS.p();
        if !p.is_null() {
            p.destroy_2();
            rt::operator_delete(p.cast::<rt::c_void>());
        }
    }
    *G_INJECTED_TEST_ARGVS.p().m() = new_argvs;
}

pub unsafe fn set_injectable_argvs_string(new_argvs: Ptr<vector<string, allocator<string>>>) {
    set_injectable_argvs(rt::new_at(
        rt::operator_new(size_of::<vector<string, allocator<string>>>()).cast::<vector<string, allocator<string>>>(),
        vector::<string, allocator<string>>::with_first_first_4(new_argvs.begin(), new_argvs.end()),
    ));
}

pub unsafe fn clear_injectable_argvs() {
    let p = *G_INJECTED_TEST_ARGVS.p();
    if !p.is_null() {
        p.destroy_2();
        rt::operator_delete(p.cast::<rt::c_void>());
    }
    *G_INJECTED_TEST_ARGVS.p().m() = Ptr::null();
}

/// Returns the name of the environment variable corresponding to the
/// given flag.  For example, flag_to_env_var("foo") will return
/// "GTEST_FOO" in the open-source version.
pub unsafe fn flag_to_env_var(ret: Ptr<string>, flag: Ptr<i8>) {
    rt::local!(full_flag, string);
    {
        rt::object!(t = Message::construct());
        t.shl_i8_array::<7>(Ptr::new(rt::literal(b"gtest_\0"))).shl_4(flag).get_string(full_flag);
    }
    let _full_flag = rt::guard(full_flag);
    rt::object!(env_var = Message::construct());
    let mut i: usize = 0;
    while i != full_flag.length() {
        env_var.shl_3(to_upper(*full_flag.index(i)));
        i = i.wrapping_add(1);
    }
    env_var.get_string(ret);
}

/// Parses 'str' for a 32-bit signed integer.  If successful, writes
/// the result to *value and returns true; otherwise leaves *value
/// unchanged and returns false.
pub unsafe fn parse_int32(src_text: Ptr<Message>, str_: Ptr<i8>, value: Ptr<i32>) -> bool {
    // Parses the environment variable as a decimal integer.
    let mut end: Ptr<i8> = Ptr::null();
    let long_value = strtol(str_.raw(), end.p().raw(), 10); // NOLINT
    // Has strtol() consumed all characters in the string?
    if *end != 0 {
        // No - an invalid character was encountered.
        rt::object!(msg = Message::construct());
        msg.shl_i8_array::<10>(Ptr::new(rt::literal(b"WARNING: \0")))
            .shl_2(src_text)
            .shl_i8_array::<50>(Ptr::new(rt::literal(b" is expected to be a 32-bit integer, but actually\0")))
            .shl_i8_array::<13>(Ptr::new(rt::literal(b" has value \"\0")))
            .shl_4(str_)
            .shl_i8_array::<4>(Ptr::new(rt::literal(b"\".\n\0")));
        {
            rt::object!(string, t = msg.get_string());
            rt::printf(c"%s".p(), rt::va!(t.c_str()));
        }
        fflush((*stdout.p()).raw());
        return false;
    }
    // Is the parsed value in the range of an int32_t?
    let result = long_value as i32;
    // The parsed value overflows as a long.  (strtol() returns
    // LONG_MAX or LONG_MIN when the input overflows.)
    // The parsed value overflows as an int32_t.
    if long_value == isize::MAX || long_value == -isize::MAX - 1 || result as isize != long_value {
        rt::object!(msg = Message::construct());
        msg.shl_i8_array::<10>(Ptr::new(rt::literal(b"WARNING: \0")))
            .shl_2(src_text)
            .shl_i8_array::<50>(Ptr::new(rt::literal(b" is expected to be a 32-bit integer, but actually\0")))
            .shl_i8_array::<12>(Ptr::new(rt::literal(b" has value \0")))
            .shl_4(str_)
            .shl_i8_array::<20>(Ptr::new(rt::literal(b", which overflows.\n\0")));
        {
            rt::object!(string, t = msg.get_string());
            rt::printf(c"%s".p(), rt::va!(t.c_str()));
        }
        fflush((*stdout.p()).raw());
        return false;
    }
    *value.m() = result;
    true
}

/// Parses a bool/int32_t/string from the environment variable
/// corresponding to the given Google Test flag.
/// Reads and returns the Boolean environment variable corresponding to
/// the given flag; if it's not set, returns default_value.
///
/// The value is considered true if and only if it's not "0".
pub unsafe fn bool_from_g_test_env(flag: Ptr<i8>, default_value: bool) -> bool {
    rt::object!(string, env_var = flag_to_env_var(flag));
    let string_value = get_env(env_var.c_str());
    if string_value.is_null() { default_value } else { strcmp(string_value.raw(), c"0".as_ptr()) != 0 }
}

/// Reads and returns a 32-bit integer stored in the environment
/// variable corresponding to the given flag; if it isn't set or
/// doesn't represent a valid 32-bit integer, returns default_value.
pub unsafe fn int32_from_g_test_env(flag: Ptr<i8>, default_value: i32) -> i32 {
    rt::object!(string, env_var = flag_to_env_var(flag));
    let string_value = get_env(env_var.c_str());
    if string_value.is_null() {
        // The environment variable is not set.
        return default_value;
    }
    let mut result = default_value;
    if {
        rt::object!(t = Message::construct());
        !parse_int32(
            t.shl_i8_array::<22>(Ptr::new(rt::literal(b"Environment variable \0"))).shl_string(env_var),
            string_value,
            result.p(),
        )
    } {
        {
            rt::object!(t = Message::construct());
            rt::object!(string, t_2 = t.shl(default_value).get_string());
            rt::printf(c"The default value %s is used.\n".p(), rt::va!(t_2.c_str()));
        }
        fflush((*stdout.p()).raw());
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
pub unsafe fn output_flag_also_check_env_var(ret: Ptr<string>) {
    *ret.m() = string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>));
    let _default_value_for_output_flag = rt::guard(ret);
    let xml_output_file_env = get_env(c"XML_OUTPUT_FILE".p());
    if !xml_output_file_env.is_null() {
        rt::scoped!(string, t = string::with_value(c"xml:".p(), rt::zeroed!(allocator<i8>)));
        rt::object!(string, t_2 = add_string(t.p(), xml_output_file_env));
        ret.assign_move(t_2);
    }
    core::mem::forget(_default_value_for_output_flag);
}

/// Reads and returns the string environment variable corresponding to
/// the given flag; if it's not set, returns default_value.
pub unsafe fn string_from_g_test_env(flag: Ptr<i8>, default_value: Ptr<i8>) -> Ptr<i8> {
    rt::object!(string, env_var = flag_to_env_var(flag));
    let value = get_env(env_var.c_str());
    if value.is_null() { default_value } else { value }
}
