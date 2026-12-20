// Copyright 2015 Google Inc. All rights reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//     http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// From third_party/google_benchmark_chrome/src/src/commandlineflags.cc

use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, op_shl_i8_char_traits_i8_allocator_i8};
use crate::imports::{cerr, getenv, strncmp, strtod, strtol};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__vector::vector::vector_string;
use crate::lib::ctype::{isalnum, tolower, toupper};
use crate::lib::map::map_string_string;
use crate::lib::string::{
    basic_string, op_add_i8_char_traits_i8_allocator_i8, op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734, op_eq_i8_char_traits_i8_allocator_i8,
};
use crate::test_::benchmarks::cpp::copies::lib::__algorithm::transform::transform_575f;
use crate::third_party::google_benchmark_chrome::src::src::string_util::StrSplit;

/// Parses 'str' for a 32-bit signed integer.  If successful, writes
/// the result to *value and returns true; otherwise leaves *value
/// unchanged and returns false.
pub unsafe fn ParseInt32(src_text: *const basic_string<i8>, str_: *const i8, value: *mut i32) -> bool {
    // Parses the environment variable as a decimal integer.
    let mut end: *mut i8 = std::ptr::null_mut::<i8>();
    let long_value = strtol(str_, &raw mut end, 10); // NOLINT
    // Has strtol() consumed all characters in the string?
    if *end != 0 {
        // No - an invalid character was encountered.
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8_allocator_i8(cerr.p(), src_text),
                        c" is expected to be a 32-bit integer, ".as_ptr(),
                    ),
                    c"but actually has value \"".as_ptr(),
                ),
                str_,
            ),
            c"\".\n".as_ptr(),
        );
        return false;
    }
    // Is the parsed value in the range of an Int32?
    let result = long_value as i32;
    // The parsed value overflows as a long.  (strtol() returns
    // LONG_MAX or LONG_MIN when the input overflows.)
    // The parsed value overflows as an Int32.
    if long_value == isize::MAX || long_value == isize::MIN || result as isize != long_value {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_i8_char_traits_i8_allocator_i8(cerr.p(), src_text),
                            c" is expected to be a 32-bit integer, ".as_ptr(),
                        ),
                        c"but actually has value \"".as_ptr(),
                    ),
                    str_,
                ),
                c"\", ".as_ptr(),
            ),
            c"which overflows.\n".as_ptr(),
        );
        return false;
    }
    *value = result;
    true
}

/// Parses 'str' for a double.  If successful, writes the result to *value and
/// returns true; otherwise leaves *value unchanged and returns false.
pub unsafe fn ParseDouble(src_text: *const basic_string<i8>, str_: *const i8, value: *mut f64) -> bool {
    // Parses the environment variable as a decimal integer.
    let mut end: *mut i8 = std::ptr::null_mut::<i8>();
    let double_value = strtod(str_, &raw mut end); // NOLINT
    // Has strtol() consumed all characters in the string?
    if *end != 0 {
        // No - an invalid character was encountered.
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8_allocator_i8(cerr.p(), src_text),
                        c" is expected to be a double, ".as_ptr(),
                    ),
                    c"but actually has value \"".as_ptr(),
                ),
                str_,
            ),
            c"\".\n".as_ptr(),
        );
        return false;
    }
    *value = double_value;
    true
}

/// Parses 'str' into KV pairs. If successful, writes the result to *value and
/// returns true; otherwise leaves *value unchanged and returns false.
pub unsafe fn ParseKvPairs(src_text: *const basic_string<i8>, str_: *const i8, value: *mut map_string_string) -> bool {
    rt::local!(kvs, map_string_string);
    map_string_string::ctor(kvs);
    let _kvs = rt::guard(kvs);
    {
        rt::local!(range_1, vector_string);
        {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), str_, rt::zeroed!(allocator<i8>));
            StrSplit(range_1, t_1.live(), b',' as i8);
        }
        let _range_1 = rt::guard(range_1);
        for kvpair in rt::each(vector_string::begin(range_1).__i_, vector_string::end(range_1).__i_) {
            rt::local!(kv, vector_string);
            StrSplit(kv, kvpair, b'=' as i8);
            let _kv = rt::guard(kv);
            if vector_string::size(kv) != 2 {
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_char_traits_i8_i8_ptr(
                                op_shl_i8_char_traits_i8_allocator_i8(cerr.p(), src_text),
                                c" is expected to be a comma-separated list of ".as_ptr(),
                            ),
                            c"<key>=<value> strings, but actually has value \"".as_ptr(),
                        ),
                        str_,
                    ),
                    c"\".\n".as_ptr(),
                );
                return false;
            }
            if !map_string_string::__Cr_emplace_string_ref_string_ref_string_ref_string_ref_1185_0cf50(
                kvs,
                vector_string::op_index_const(kv, 0),
                vector_string::op_index_const(kv, 1),
            )
            .second
            {
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_i8_char_traits_i8_allocator_i8(cerr.p(), src_text),
                            c" is expected to contain unique keys but key \"".as_ptr(),
                        ),
                        vector_string::op_index_const(kv, 0),
                    ),
                    c"\" was repeated.\n".as_ptr(),
                );
                return false;
            }
        }
    }
    map_string_string::op_assign_map_string_string_ref(value, kvs);
    true
}

/// Returns the name of the environment variable corresponding to the
/// given flag.  For example, FlagToEnvVar("foo") will return
/// "BENCHMARK_FOO" in the open-source version.
pub unsafe fn FlagToEnvVar(ret: *mut basic_string<i8>, flag: *const i8) {
    rt::local!(flag_str, basic_string<i8>);
    <basic_string<i8>>::ctor_0(flag_str, flag, rt::zeroed!(allocator<i8>));
    let _flag_str = rt::guard(flag_str);
    <basic_string<i8>>::ctor(ret);
    let _env_var = rt::guard(ret);
    let mut i: usize = 0;
    while i != <basic_string<i8>>::__Cr_length_const_f9999(flag_str) {
        <basic_string<i8>>::op_add_assign(
            ret,
            toupper(*<basic_string<i8>>::__Cr_c_str_const_e0295(flag_str).add(i) as i32) as i8,
        );
        i = i.wrapping_add(1);
    }
    core::mem::forget(_env_var);
}

pub unsafe fn BoolFromEnv(flag: *const i8, default_val: bool) -> bool {
    rt::local!(env_var, basic_string<i8>);
    FlagToEnvVar(env_var, flag);
    let _env_var = rt::guard(env_var);
    let value_str = getenv(<basic_string<i8>>::__Cr_c_str_const_e0295(env_var)) as *const i8;
    {
        rt::temp!(t_1, basic_string<i8>);
        if value_str.is_null() {
            default_val
        } else {
            <basic_string<i8>>::ctor_0(t_1.p(), value_str, rt::zeroed!(allocator<i8>));
            IsTruthyFlagValue(t_1.live())
        }
    }
}

pub unsafe fn Int32FromEnv(flag: *const i8, default_val: i32) -> i32 {
    rt::local!(env_var, basic_string<i8>);
    FlagToEnvVar(env_var, flag);
    let _env_var = rt::guard(env_var);
    let value_str = getenv(<basic_string<i8>>::__Cr_c_str_const_e0295(env_var)) as *const i8;
    let mut value = default_val;
    if {
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_1, basic_string<i8>);
        value_str.is_null()
            || !ParseInt32(
                {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                        t_1.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_2.p(),
                                c"Environment variable ".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_2.live()
                        },
                        env_var,
                    );
                    t_1.live()
                },
                value_str,
                &raw mut value,
            )
    } {
        return default_val;
    }
    value
}

pub unsafe fn DoubleFromEnv(flag: *const i8, default_val: f64) -> f64 {
    rt::local!(env_var, basic_string<i8>);
    FlagToEnvVar(env_var, flag);
    let _env_var = rt::guard(env_var);
    let value_str = getenv(<basic_string<i8>>::__Cr_c_str_const_e0295(env_var)) as *const i8;
    let mut value = default_val;
    if {
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_1, basic_string<i8>);
        value_str.is_null()
            || !ParseDouble(
                {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                        t_1.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_2.p(),
                                c"Environment variable ".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_2.live()
                        },
                        env_var,
                    );
                    t_1.live()
                },
                value_str,
                &raw mut value,
            )
    } {
        return default_val;
    }
    value
}

pub unsafe fn StringFromEnv(flag: *const i8, default_val: *const i8) -> *const i8 {
    rt::local!(env_var, basic_string<i8>);
    FlagToEnvVar(env_var, flag);
    let _env_var = rt::guard(env_var);
    let value = getenv(<basic_string<i8>>::__Cr_c_str_const_e0295(env_var)) as *const i8;
    if value.is_null() { default_val } else { value }
}

pub unsafe fn KvPairsFromEnv(ret: *mut map_string_string, flag: *const i8, default_val: *mut map_string_string) {
    rt::local!(env_var, basic_string<i8>);
    FlagToEnvVar(env_var, flag);
    let _env_var = rt::guard(env_var);
    let value_str = getenv(<basic_string<i8>>::__Cr_c_str_const_e0295(env_var)) as *const i8;
    if value_str.is_null() {
        map_string_string::ctor_T(ret, default_val);
        return;
    }
    rt::local!(value, map_string_string);
    map_string_string::ctor(value);
    let _value = rt::guard(value);
    if {
        rt::temp!(t_1, basic_string<i8>);
        op_add_i8_char_traits_i8_allocator_i8(t_1.p(), c"Environment variable ".as_ptr(), env_var);
        !ParseKvPairs(t_1.live(), value_str, value)
    } {
        map_string_string::ctor_T(ret, default_val);
        return;
    }
    map_string_string::ctor_T(ret, value);
}

/// Parses a string as a command line flag.  The string should have
/// the format "--flag=value".  When def_optional is true, the "=value"
/// part can be omitted.
///
/// Returns the value of the flag, or nullptr if the parsing failed.
pub unsafe fn ParseFlagValue(str_: *const i8, flag: *const i8, def_optional: bool) -> *const i8 {
    // str and flag must not be nullptr.
    if str_.is_null() || flag.is_null() {
        return std::ptr::null::<i8>();
    }
    // The flag must start with "--".
    let mut flag_str = rt::room!(basic_string<i8>);
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        <basic_string<i8>>::ctor_0(t_1.p(), c"--".as_ptr(), rt::zeroed!(allocator<i8>));
        op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(&raw mut flag_str, t_1.live(), {
            <basic_string<i8>>::ctor_0(t_2.p(), flag, rt::zeroed!(allocator<i8>));
            t_2.live()
        });
    }
    let _flag_str = rt::guard(&raw mut flag_str);
    let flag_len = <basic_string<i8>>::__Cr_length_const_f9999(&raw const flag_str);
    if strncmp(str_, <basic_string<i8>>::__Cr_c_str_const_e0295(&raw const flag_str), flag_len) != 0 {
        return std::ptr::null::<i8>();
    }
    // Skips the flag name.
    let flag_end = str_.add(flag_len);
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

pub unsafe fn ParseBoolFlag(str_: *const i8, flag: *const i8, value: *mut bool) -> bool {
    // Gets the value of the flag as a string.
    let value_str = ParseFlagValue(str_, flag, true);
    // Aborts if the parsing failed.
    if value_str.is_null() {
        return false;
    }
    // Converts the string value to a bool.
    {
        rt::temp!(t_1, basic_string<i8>);
        <basic_string<i8>>::ctor_0(t_1.p(), value_str, rt::zeroed!(allocator<i8>));
        *value = IsTruthyFlagValue(t_1.live());
    }
    true
}

pub unsafe fn ParseInt32Flag(str_: *const i8, flag: *const i8, value: *mut i32) -> bool {
    // Gets the value of the flag as a string.
    let value_str = ParseFlagValue(str_, flag, false);
    // Aborts if the parsing failed.
    if value_str.is_null() {
        return false;
    }
    // Sets *value to the value of the flag.
    {
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_1, basic_string<i8>);
        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
            t_1.p(),
            {
                <basic_string<i8>>::ctor_0(t_2.p(), c"The value of flag --".as_ptr(), rt::zeroed!(allocator<i8>));
                t_2.live()
            },
            flag,
        );
        ParseInt32(t_1.live(), value_str, value)
    }
}

pub unsafe fn ParseDoubleFlag(str_: *const i8, flag: *const i8, value: *mut f64) -> bool {
    // Gets the value of the flag as a string.
    let value_str = ParseFlagValue(str_, flag, false);
    // Aborts if the parsing failed.
    if value_str.is_null() {
        return false;
    }
    // Sets *value to the value of the flag.
    {
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_1, basic_string<i8>);
        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
            t_1.p(),
            {
                <basic_string<i8>>::ctor_0(t_2.p(), c"The value of flag --".as_ptr(), rt::zeroed!(allocator<i8>));
                t_2.live()
            },
            flag,
        );
        ParseDouble(t_1.live(), value_str, value)
    }
}

pub unsafe fn ParseStringFlag(str_: *const i8, flag: *const i8, value: *mut basic_string<i8>) -> bool {
    // Gets the value of the flag as a string.
    let value_str = ParseFlagValue(str_, flag, false);
    // Aborts if the parsing failed.
    if value_str.is_null() {
        return false;
    }
    <basic_string<i8>>::op_assign_i8_ptr(value, value_str);
    true
}

pub unsafe fn ParseKeyValueFlag(str_: *const i8, flag: *const i8, value: *mut map_string_string) -> bool {
    let value_str = ParseFlagValue(str_, flag, false);
    if value_str.is_null() {
        return false;
    }
    {
        rt::local!(range_1, vector_string);
        {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), value_str, rt::zeroed!(allocator<i8>));
            StrSplit(range_1, t_1.live(), b',' as i8);
        }
        let _range_1 = rt::guard(range_1);
        for kvpair in rt::each(vector_string::begin(range_1).__i_, vector_string::end(range_1).__i_) {
            rt::local!(kv, vector_string);
            StrSplit(kv, kvpair, b'=' as i8);
            let _kv = rt::guard(kv);
            if vector_string::size(kv) != 2 {
                return false;
            }
            map_string_string::__Cr_emplace_string_ref_string_ref_string_ref_string_ref_1185_0cf50(
                value,
                vector_string::op_index_const(kv, 0),
                vector_string::op_index_const(kv, 1),
            );
        }
    }
    true
}

pub unsafe fn IsFlag(str_: *const i8, flag: *const i8) -> bool { !ParseFlagValue(str_, flag, true).is_null() }

pub unsafe fn IsTruthyFlagValue(value: *const basic_string<i8>) -> bool {
    if <basic_string<i8>>::__Cr_size_const_a6eef(value) == 1 {
        let v = *<basic_string<i8>>::__Cr_op_index_usize_const_95e27(value, 0);
        return isalnum(v as i32) != 0
            && !(v as u8 == b'0' || v as u8 == b'f' || v as u8 == b'F' || v as u8 == b'n' || v as u8 == b'N');
    }
    if !<basic_string<i8>>::__Cr_empty_const_672c8(value) {
        rt::local!(value_lower, basic_string<i8>);
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(value_lower, value);
        let _value_lower = rt::guard(value_lower);
        transform_575f(
            <basic_string<i8>>::__Cr_begin_97e26(value_lower),
            <basic_string<i8>>::end(value_lower),
            <basic_string<i8>>::__Cr_begin_97e26(value_lower),
            IsTruthyFlagValue_Lambda { _empty: 0 },
        );
        return !(op_eq_i8_char_traits_i8_allocator_i8(value_lower, c"false".as_ptr())
            || op_eq_i8_char_traits_i8_allocator_i8(value_lower, c"no".as_ptr())
            || op_eq_i8_char_traits_i8_allocator_i8(value_lower, c"off".as_ptr()));
    }
    true
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsTruthyFlagValue_Lambda {
    pub _empty: u8,
}

impl IsTruthyFlagValue_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, c: i8) -> i8 { tolower(c as i32) as i8 }
}
