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
// From third_party/googletest/src/googlemock/src/gmock.cc

use crate::imports::strncmp;
use crate::lib::memory::allocator;
use crate::lib::string::{add_string, string};
use crate::third_party::googletest::src::googlemock::include::gmock::internal::gmock_internal_utils::WARNING_VERBOSITY;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::src::gtest_port::parse_int32;
use rt::{Place as _, Ptr, Text as _};

pub static FLAGS_GMOCK_CATCH_LEAKED_MOCKS: rt::Global<bool> = rt::Global::new(true);

pub static FLAGS_GMOCK_VERBOSE: rt::Global<string> = rt::Global::zeroed();

pub unsafe fn start_flags_gmock_verbose() {
    *FLAGS_GMOCK_VERBOSE.p().m() = string::with_value(WARNING_VERBOSITY.p().cast(), rt::zeroed!(allocator<i8>));
    rt::at_exit!(FLAGS_GMOCK_VERBOSE.p());
}

pub static FLAGS_GMOCK_DEFAULT_MOCK_BEHAVIOR: rt::Global<i32> = rt::Global::new(1);

/// Parses a string as a command line flag.  The string should have the
/// format "--gmock_flag=value".  When def_optional is true, the
/// "=value" part can be omitted.
///
/// Returns the value of the flag, or NULL if the parsing failed.
pub unsafe fn parse_google_mock_flag_value(str_: Ptr<i8>, flag_name: Ptr<i8>, def_optional: bool) -> Ptr<i8> {
    // str and flag must not be NULL.
    if str_.is_null() || flag_name.is_null() {
        return Ptr::null();
    }
    // The flag must start with "--gmock_".
    rt::object!(string, mut flag_name_str = add_string(Ptr::to(&mut rt::scoped(string::with_value(c"--gmock_".p(), rt::zeroed!(allocator<i8>))).0), flag_name));
    let flag_name_len = flag_name_str.length();
    if strncmp(str_.raw(), flag_name_str.c_str().raw(), flag_name_len) != 0 {
        return Ptr::null();
    }
    // Skips the flag name.
    let flag_end = str_.add(flag_name_len);
    // When def_optional is true, it's OK to not have a "=value" part.
    if def_optional && *flag_end.add(0) == 0 {
        return flag_end;
    }
    // If def_optional is true and there are more characters after the
    // flag name, or if def_optional is false, there must be a '=' after
    // the flag name.
    if *flag_end.add(0) as u8 != b'=' {
        return Ptr::null();
    }
    // Returns the string after "=".
    flag_end.add(1)
}

/// Parses a string for a Google Mock bool flag, in the form of
/// "--gmock_flag=value".
///
/// On success, stores the value of the flag in *value, and returns
/// true.  On failure, returns false without changing *value.
pub unsafe fn parse_google_mock_flag(str_: Ptr<i8>, flag_name: Ptr<i8>, value: Ptr<bool>) -> bool {
    // Gets the value of the flag as a string.
    let value_str = parse_google_mock_flag_value(str_, flag_name, true);
    // Aborts if the parsing failed.
    if value_str.is_null() {
        return false;
    }
    // Converts the string value to a bool.
    *value.m() = !(*value_str as u8 == b'0' || *value_str as u8 == b'f' || *value_str as u8 == b'F');
    true
}

/// Parses a string for a Google Mock string flag, in the form of
/// "--gmock_flag=value".
///
/// On success, stores the value of the flag in *value, and returns
/// true.  On failure, returns false without changing *value.
pub unsafe fn parse_google_mock_flag_string(str_: Ptr<i8>, flag_name: Ptr<i8>, value: Ptr<string>) -> bool {
    // Gets the value of the flag as a string.
    let value_str = parse_google_mock_flag_value(str_, flag_name, false);
    // Aborts if the parsing failed.
    if value_str.is_null() {
        return false;
    }
    // Sets *value to the value of the flag.
    value.assign_str_2(value_str);
    true
}

pub unsafe fn parse_google_mock_flag_i32(str_: Ptr<i8>, flag_name: Ptr<i8>, value: Ptr<i32>) -> bool {
    // Gets the value of the flag as a string.
    let value_str = parse_google_mock_flag_value(str_, flag_name, true);
    // Aborts if the parsing failed.
    if value_str.is_null() {
        return false;
    }
    // Sets *value to the value of the flag.
    rt::object!(t = Message::construct());
    parse_int32(
        t.shl_i8_array::<21>(Ptr::new(rt::literal(b"The value of flag --\0"))).shl_4(flag_name),
        value_str,
        value,
    )
}

/// The internal implementation of init_google_mock().
///
/// The type parameter CharType can be instantiated to either char or
/// wchar_t.
pub unsafe fn init_google_mock_impl<CharType: Copy>(argc: Ptr<i32>, argv: Ptr<Ptr<CharType>>)
where
    Ptr<i32>: InitGoogleTest<CharType>,
    Ptr<string>: StreamableToString<Ptr<CharType>>,
{
    // Makes sure Google Test is initialized.  InitGoogleTest() is
    // idempotent, so it's fine if the user has already called it.
    <Ptr<i32> as InitGoogleTest<CharType>>::init_google_test(argc, argv);
    if *argc <= 0 {
        return;
    }
    let mut i: i32 = 1;
    while i != *argc {
        {
            rt::object!(string, mut arg_string = <Ptr<string> as StreamableToString<Ptr<CharType>>>::streamable_to_string(argv.offset(i as isize)));
            let arg = arg_string.c_str();
            // Do we see a Google Mock flag?
            let mut found_gmock_flag = false;
            if !found_gmock_flag {
                let mut value = *FLAGS_GMOCK_CATCH_LEAKED_MOCKS.p();
                if parse_google_mock_flag(arg, c"catch_leaked_mocks".p(), value.p()) {
                    *FLAGS_GMOCK_CATCH_LEAKED_MOCKS.p().m() = value;
                    found_gmock_flag = true;
                }
            }
            if !found_gmock_flag {
                rt::scoped!(string, value = string::new_copy(FLAGS_GMOCK_VERBOSE.p()));
                if parse_google_mock_flag_string(arg, c"verbose".p(), value.p()) {
                    FLAGS_GMOCK_VERBOSE.p().assign_str_str_2(value.p());
                    found_gmock_flag = true;
                }
            }
            if !found_gmock_flag {
                let mut value = *FLAGS_GMOCK_DEFAULT_MOCK_BEHAVIOR.p();
                if parse_google_mock_flag_i32(arg, c"default_mock_behavior".p(), value.p()) {
                    *FLAGS_GMOCK_DEFAULT_MOCK_BEHAVIOR.p().m() = value;
                    found_gmock_flag = true;
                }
            }
            if found_gmock_flag {
                // Yes.  Shift the remainder of the argv list left by one.  Note
                // that argv has (*argc + 1) elements, the last one always being
                // NULL.  The following loop moves the trailing NULL element as
                // well.
                let mut j = i;
                while j != *argc {
                    *argv.offset(j as isize).m() = *argv.offset(j.wrapping_add(1) as isize);
                    j = j.wrapping_add(1);
                }
                // Decrements the argument count.
                *argc.m() = (*argc).wrapping_sub(1);
                // We also need to decrement the iterator as we just removed
                // an element.
                i = i.wrapping_sub(1);
            }
        }
        i = i.wrapping_add(1);
    }
}

pub trait StreamableToString<T>: Sized {
    unsafe fn streamable_to_string(ret: Ptr<string>, streamable: Ptr<T>);
}

pub trait InitGoogleTest<T>: Sized {
    unsafe fn init_google_test(argc: Ptr<i32>, argv: Ptr<Ptr<T>>);
}

pub unsafe fn init_google_mock_with_argc(argc: Ptr<i32>, argv: Ptr<Ptr<i8>>) { init_google_mock_impl(argc, argv); }

pub unsafe fn init_google_mock_with_argc_i32(argc: Ptr<i32>, argv: Ptr<Ptr<i32>>) { init_google_mock_impl(argc, argv); }

pub unsafe fn init_google_mock() {
    // Since Arduino doesn't have a command line, fake out the argc/argv arguments
    let mut argc: i32 = 1;
    let arg0 = c"dummy".p();
    let mut argv0 = arg0;
    let argv = argv0.p();
    init_google_mock_impl(argc.p(), argv);
}
