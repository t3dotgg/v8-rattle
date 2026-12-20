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
use crate::lib::__memory::allocator::allocator;
use crate::lib::string::{basic_string, op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753};
use crate::third_party::googletest::src::googlemock::include::gmock::internal::gmock_internal_utils::kWarningVerbosity;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::{
    Message, StreamableToString_i32_ptr, StreamableToString_i8_ptr,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    InitGoogleTest_i32_ptr_i32_ptr_ptr, InitGoogleTest_i32_ptr_i8_ptr_ptr,
};
use crate::third_party::googletest::src::googletest::src::gtest_port::ParseInt32;

pub static FLAGS_gmock_catch_leaked_mocks: rt::Global<bool> = rt::Global::new(true);

pub static FLAGS_gmock_verbose: rt::Global<basic_string<i8>> = rt::Global::zeroed();

pub unsafe fn start_FLAGS_gmock_verbose() {
    <basic_string<i8>>::ctor_0(FLAGS_gmock_verbose.p(), kWarningVerbosity.p() as *const i8, rt::zeroed!(allocator<i8>));
    rt::at_exit!(FLAGS_gmock_verbose.p());
}

pub static FLAGS_gmock_default_mock_behavior: rt::Global<i32> = rt::Global::new(1);

/// Parses a string as a command line flag.  The string should have the
/// format "--gmock_flag=value".  When def_optional is true, the
/// "=value" part can be omitted.
///
/// Returns the value of the flag, or NULL if the parsing failed.
pub unsafe fn ParseGoogleMockFlagValue(str_: *const i8, flag_name: *const i8, def_optional: bool) -> *const i8 {
    // str and flag must not be NULL.
    if str_.is_null() || flag_name.is_null() {
        return std::ptr::null::<i8>();
    }
    // The flag must start with "--gmock_".
    let mut flag_name_str = rt::room!(basic_string<i8>);
    {
        rt::temp!(t_1, basic_string<i8>);
        <basic_string<i8>>::ctor_0(t_1.p(), c"--gmock_".as_ptr(), rt::zeroed!(allocator<i8>));
        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(&raw mut flag_name_str, t_1.live(), flag_name);
    }
    let _flag_name_str = rt::guard(&raw mut flag_name_str);
    let flag_name_len = <basic_string<i8>>::__Cr_length_const_f9999(&raw const flag_name_str);
    if strncmp(str_, <basic_string<i8>>::__Cr_c_str_const_e0295(&raw const flag_name_str), flag_name_len) != 0 {
        return std::ptr::null::<i8>();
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
        return std::ptr::null::<i8>();
    }
    // Returns the string after "=".
    flag_end.add(1)
}

/// Parses a string for a Google Mock bool flag, in the form of
/// "--gmock_flag=value".
///
/// On success, stores the value of the flag in *value, and returns
/// true.  On failure, returns false without changing *value.
pub unsafe fn ParseGoogleMockFlag_bool_ptr(str_: *const i8, flag_name: *const i8, value: *mut bool) -> bool {
    // Gets the value of the flag as a string.
    let value_str = ParseGoogleMockFlagValue(str_, flag_name, true);
    // Aborts if the parsing failed.
    if value_str.is_null() {
        return false;
    }
    // Converts the string value to a bool.
    *value = !(*value_str as u8 == b'0' || *value_str as u8 == b'f' || *value_str as u8 == b'F');
    true
}

/// Parses a string for a Google Mock string flag, in the form of
/// "--gmock_flag=value".
///
/// On success, stores the value of the flag in *value, and returns
/// true.  On failure, returns false without changing *value.
pub unsafe fn ParseGoogleMockFlag_string(str_: *const i8, flag_name: *const i8, value: *mut basic_string<i8>) -> bool {
    // Gets the value of the flag as a string.
    let value_str = ParseGoogleMockFlagValue(str_, flag_name, false);
    // Aborts if the parsing failed.
    if value_str.is_null() {
        return false;
    }
    // Sets *value to the value of the flag.
    <basic_string<i8>>::op_assign_i8_ptr(value, value_str);
    true
}

pub unsafe fn ParseGoogleMockFlag(str_: *const i8, flag_name: *const i8, value: *mut i32) -> bool {
    // Gets the value of the flag as a string.
    let value_str = ParseGoogleMockFlagValue(str_, flag_name, true);
    // Aborts if the parsing failed.
    if value_str.is_null() {
        return false;
    }
    // Sets *value to the value of the flag.
    {
        rt::temp!(t_1, Message);
        Message::ctor(t_1.p());
        ParseInt32(
            Message::op_shl_const_i8(
                Message::op_shl_i8_array_ref::<21>(t_1.live(), c"The value of flag --".as_ptr() as *const [i8; 21]),
                flag_name,
            ),
            value_str,
            value,
        )
    }
}

/// The internal implementation of InitGoogleMock().
///
/// The type parameter CharType can be instantiated to either char or
/// wchar_t.
pub unsafe fn InitGoogleMockImpl_i8(argc: *mut i32, argv: *mut *mut i8) {
    // Makes sure Google Test is initialized.  InitGoogleTest() is
    // idempotent, so it's fine if the user has already called it.
    InitGoogleTest_i32_ptr_i8_ptr_ptr(argc, argv);
    if *argc <= 0 {
        return;
    }
    let mut i: i32 = 1;
    while i != *argc {
        {
            let mut arg_string = rt::room!(basic_string<i8>);
            StreamableToString_i8_ptr(&raw mut arg_string, argv.offset(i as isize));
            let _arg_string = rt::guard(&raw mut arg_string);
            let arg = <basic_string<i8>>::__Cr_c_str_const_e0295(&raw const arg_string);
            // Do we see a Google Mock flag?
            let mut found_gmock_flag = false;
            if !found_gmock_flag {
                let mut value = *FLAGS_gmock_catch_leaked_mocks.p();
                if ParseGoogleMockFlag_bool_ptr(arg, c"catch_leaked_mocks".as_ptr(), &raw mut value) {
                    *FLAGS_gmock_catch_leaked_mocks.p() = value;
                    found_gmock_flag = true;
                }
            }
            if !found_gmock_flag {
                rt::local!(value, basic_string<i8>);
                <basic_string<i8>>::__Cr_ctor_string_ref_366d5(value, FLAGS_gmock_verbose.p());
                let _value = rt::guard(value);
                if ParseGoogleMockFlag_string(arg, c"verbose".as_ptr(), value) {
                    <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(FLAGS_gmock_verbose.p(), value);
                    found_gmock_flag = true;
                }
            }
            if !found_gmock_flag {
                let mut value = *FLAGS_gmock_default_mock_behavior.p();
                if ParseGoogleMockFlag(arg, c"default_mock_behavior".as_ptr(), &raw mut value) {
                    *FLAGS_gmock_default_mock_behavior.p() = value;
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
                    *argv.offset(j as isize) = *argv.offset(j.wrapping_add(1) as isize);
                    j = j.wrapping_add(1);
                }
                // Decrements the argument count.
                *argc = (*argc).wrapping_sub(1);
                // We also need to decrement the iterator as we just removed
                // an element.
                i = i.wrapping_sub(1);
            }
        }
        i = i.wrapping_add(1);
    }
}

pub unsafe fn InitGoogleMockImpl_i32(argc: *mut i32, argv: *mut *mut i32) {
    // Makes sure Google Test is initialized.  InitGoogleTest() is
    // idempotent, so it's fine if the user has already called it.
    InitGoogleTest_i32_ptr_i32_ptr_ptr(argc, argv);
    if *argc <= 0 {
        return;
    }
    let mut i: i32 = 1;
    while i != *argc {
        {
            let mut arg_string = rt::room!(basic_string<i8>);
            StreamableToString_i32_ptr(&raw mut arg_string, argv.offset(i as isize));
            let _arg_string = rt::guard(&raw mut arg_string);
            let arg = <basic_string<i8>>::__Cr_c_str_const_e0295(&raw const arg_string);
            // Do we see a Google Mock flag?
            let mut found_gmock_flag = false;
            if !found_gmock_flag {
                let mut value = *FLAGS_gmock_catch_leaked_mocks.p();
                if ParseGoogleMockFlag_bool_ptr(arg, c"catch_leaked_mocks".as_ptr(), &raw mut value) {
                    *FLAGS_gmock_catch_leaked_mocks.p() = value;
                    found_gmock_flag = true;
                }
            }
            if !found_gmock_flag {
                rt::local!(value, basic_string<i8>);
                <basic_string<i8>>::__Cr_ctor_string_ref_366d5(value, FLAGS_gmock_verbose.p());
                let _value = rt::guard(value);
                if ParseGoogleMockFlag_string(arg, c"verbose".as_ptr(), value) {
                    <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(FLAGS_gmock_verbose.p(), value);
                    found_gmock_flag = true;
                }
            }
            if !found_gmock_flag {
                let mut value = *FLAGS_gmock_default_mock_behavior.p();
                if ParseGoogleMockFlag(arg, c"default_mock_behavior".as_ptr(), &raw mut value) {
                    *FLAGS_gmock_default_mock_behavior.p() = value;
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
                    *argv.offset(j as isize) = *argv.offset(j.wrapping_add(1) as isize);
                    j = j.wrapping_add(1);
                }
                // Decrements the argument count.
                *argc = (*argc).wrapping_sub(1);
                // We also need to decrement the iterator as we just removed
                // an element.
                i = i.wrapping_sub(1);
            }
        }
        i = i.wrapping_add(1);
    }
}

pub unsafe fn InitGoogleMock_i32_ptr_i8_ptr_ptr(argc: *mut i32, argv: *mut *mut i8) {
    InitGoogleMockImpl_i8(argc, argv);
}

pub unsafe fn InitGoogleMock_i32_ptr_i32_ptr_ptr(argc: *mut i32, argv: *mut *mut i32) {
    InitGoogleMockImpl_i32(argc, argv);
}

pub unsafe fn InitGoogleMock() {
    // Since Arduino doesn't have a command line, fake out the argc/argv arguments
    let mut argc: i32 = 1;
    let arg0: *const i8 = c"dummy".as_ptr();
    let mut argv0 = arg0 as *mut i8;
    let argv = &raw mut argv0;
    InitGoogleMockImpl_i8(&raw mut argc, argv);
}
