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

use std::ptr;
use crate::imports::{cerr, getenv, strncmp, strtod, strtol};
use crate::lib::ctype::{isalnum, tolower, toupper};
use crate::lib::map::{LazySynthThreeWayComparatorStringConst, MapStringBasicStringString};
use crate::lib::memory::{UniquePtrStringValueTypeString, allocator};
use crate::lib::ostream::{print_str, print_string};
use crate::lib::string::{add_str_copy, add_string, add_string_string, add_string_string_copy, eq_str, string};
use crate::lib::tree::TreeNodeStringConst;
use crate::lib::vector::vector;
use crate::test_::benchmarks::cpp::copies::lib::algorithm::transform;
use crate::third_party::google_benchmark_chrome::src::src::string_util::str_split;

/// Parses 'str' for a 32-bit signed integer.  If successful, writes
/// the result to *value and returns true; otherwise leaves *value
/// unchanged and returns false.
pub unsafe fn parse_int32(src_text: *const string, str_: *const i8, value: *mut i32) -> bool {
    // Parses the environment variable as a decimal integer.
    let mut end: *mut i8 = ptr::null_mut();
    let long_value = strtol(str_, &raw mut end, 10); // NOLINT
    // Has strtol() consumed all characters in the string?
    if *end != 0 {
        // No - an invalid character was encountered.
        print_str(
            print_str(
                print_str(
                    print_str(print_string(cerr.p(), src_text), c" is expected to be a 32-bit integer, ".as_ptr()),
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
        print_str(
            print_str(
                print_str(
                    print_str(
                        print_str(print_string(cerr.p(), src_text), c" is expected to be a 32-bit integer, ".as_ptr()),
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
pub unsafe fn parse_double(src_text: *const string, str_: *const i8, value: *mut f64) -> bool {
    // Parses the environment variable as a decimal integer.
    let mut end: *mut i8 = ptr::null_mut();
    let double_value = strtod(str_, &raw mut end); // NOLINT
    // Has strtol() consumed all characters in the string?
    if *end != 0 {
        // No - an invalid character was encountered.
        print_str(
            print_str(
                print_str(
                    print_str(print_string(cerr.p(), src_text), c" is expected to be a double, ".as_ptr()),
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
pub unsafe fn parse_kv_pairs(src_text: *const string, str_: *const i8, value: *mut MapStringBasicStringString) -> bool {
    rt::object!(kvs = MapStringBasicStringString::construct());
    {
        rt::object!(vector<string, allocator<string>>, range = str_split(&rt::scoped(string::with_value(str_, rt::zeroed!(allocator<i8>))).0, b',' as i8));
        for kvpair in rt::each(vector::begin_mut(range).__i, vector::end_mut(range).__i) {
            rt::object!(vector<string, allocator<string>>, kv = str_split(kvpair, b'=' as i8));
            if vector::<string, allocator<string>>::size_string(kv) != 2 {
                print_str(
                    print_str(
                        print_str(
                            print_str(
                                print_string(cerr.p(), src_text),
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
            if !MapStringBasicStringString::emplace::<
                *const string,
                *const string,
                _,
                _,
                TreeNodeStringConst,
                (),
                (),
                UniquePtrStringValueTypeString,
                LazySynthThreeWayComparatorStringConst,
            >(
                kvs,
                vector::<string, allocator<string>>::index_string(kv, 0),
                vector::<string, allocator<string>>::index_string(kv, 1),
            )
            .second
            {
                print_str(
                    print_string(
                        print_str(
                            print_string(cerr.p(), src_text),
                            c" is expected to contain unique keys but key \"".as_ptr(),
                        ),
                        vector::<string, allocator<string>>::index_string(kv, 0),
                    ),
                    c"\" was repeated.\n".as_ptr(),
                );
                return false;
            }
        }
    }
    MapStringBasicStringString::assign::<UniquePtrStringValueTypeString>(value, kvs);
    true
}

/// Returns the name of the environment variable corresponding to the
/// given flag.  For example, flag_to_env_var("foo") will return
/// "BENCHMARK_FOO" in the open-source version.
pub unsafe fn flag_to_env_var(ret: *mut string, flag: *const i8) {
    rt::scoped!(string, flag_str = string::with_value(flag, rt::zeroed!(allocator<i8>)));
    *ret = string::new();
    let _env_var = rt::guard(ret);
    let mut i: usize = 0;
    while i != string::length(&raw const flag_str) {
        string::add_assign_i8(ret, toupper(*string::c_str_i8(&raw const flag_str).add(i) as i32) as i8);
        i = i.wrapping_add(1);
    }
    core::mem::forget(_env_var);
}

pub unsafe fn bool_from_env(flag: *const i8, default_val: bool) -> bool {
    rt::object!(string, env_var = flag_to_env_var(flag));
    let value_str = getenv(string::c_str_i8(env_var)) as *const i8;
    if value_str.is_null() {
        default_val
    } else {
        is_truthy_flag_value(&rt::scoped(string::with_value(value_str, rt::zeroed!(allocator<i8>))).0)
    }
}

pub unsafe fn int32_from_env(flag: *const i8, default_val: i32) -> i32 {
    rt::object!(string, env_var = flag_to_env_var(flag));
    let value_str = getenv(string::c_str_i8(env_var)) as *const i8;
    let mut value = default_val;
    if {
        rt::temp!(t, string);
        rt::temp!(t_2, string);
        value_str.is_null()
            || !parse_int32(
                {
                    add_string_string_copy(
                        t_2.p(),
                        {
                            *t.p() = string::with_value(c"Environment variable ".as_ptr(), rt::zeroed!(allocator<i8>));
                            t.live()
                        },
                        env_var,
                    );
                    t_2.live()
                },
                value_str,
                &raw mut value,
            )
    } {
        return default_val;
    }
    value
}

pub unsafe fn double_from_env(flag: *const i8, default_val: f64) -> f64 {
    rt::object!(string, env_var = flag_to_env_var(flag));
    let value_str = getenv(string::c_str_i8(env_var)) as *const i8;
    let mut value = default_val;
    if {
        rt::temp!(t, string);
        rt::temp!(t_2, string);
        value_str.is_null()
            || !parse_double(
                {
                    add_string_string_copy(
                        t_2.p(),
                        {
                            *t.p() = string::with_value(c"Environment variable ".as_ptr(), rt::zeroed!(allocator<i8>));
                            t.live()
                        },
                        env_var,
                    );
                    t_2.live()
                },
                value_str,
                &raw mut value,
            )
    } {
        return default_val;
    }
    value
}

pub unsafe fn string_from_env(flag: *const i8, default_val: *const i8) -> *const i8 {
    rt::object!(string, env_var = flag_to_env_var(flag));
    let value = getenv(string::c_str_i8(env_var)) as *const i8;
    if value.is_null() { default_val } else { value }
}

pub unsafe fn kv_pairs_from_env(
    ret: *mut MapStringBasicStringString,
    flag: *const i8,
    default_val: *mut MapStringBasicStringString,
) {
    rt::object!(string, env_var = flag_to_env_var(flag));
    let value_str = getenv(string::c_str_i8(env_var)) as *const i8;
    if value_str.is_null() {
        MapStringBasicStringString::construct_move(ret, default_val);
        return;
    }
    rt::object!(value = MapStringBasicStringString::construct());
    if {
        rt::temp!(t, string);
        add_str_copy(t.p(), c"Environment variable ".as_ptr(), env_var);
        !parse_kv_pairs(t.live(), value_str, value)
    } {
        MapStringBasicStringString::construct_move(ret, default_val);
        return;
    }
    MapStringBasicStringString::construct_move(ret, value);
}

/// Parses a string as a command line flag.  The string should have
/// the format "--flag=value".  When def_optional is true, the "=value"
/// part can be omitted.
///
/// Returns the value of the flag, or nullptr if the parsing failed.
pub unsafe fn parse_flag_value(str_: *const i8, flag: *const i8, def_optional: bool) -> *const i8 {
    // str and flag must not be nullptr.
    if str_.is_null() || flag.is_null() {
        return ptr::null();
    }
    // The flag must start with "--".
    let mut flag_str = rt::room!(string);
    add_string_string(
        &raw mut flag_str,
        &mut rt::scoped(string::with_value(c"--".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        &mut rt::scoped(string::with_value(flag, rt::zeroed!(allocator<i8>))).0,
    );
    let _flag_str = rt::guard(&raw mut flag_str);
    let flag_len = string::length(&raw const flag_str);
    if strncmp(str_, string::c_str_i8(&raw const flag_str), flag_len) != 0 {
        return ptr::null();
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
        return ptr::null();
    }
    // Returns the string after "=".
    flag_end.add(1)
}

pub unsafe fn parse_bool_flag(str_: *const i8, flag: *const i8, value: *mut bool) -> bool {
    // Gets the value of the flag as a string.
    let value_str = parse_flag_value(str_, flag, true);
    // Aborts if the parsing failed.
    if value_str.is_null() {
        return false;
    }
    // Converts the string value to a bool.
    *value = is_truthy_flag_value(&rt::scoped(string::with_value(value_str, rt::zeroed!(allocator<i8>))).0);
    true
}

pub unsafe fn parse_int32_flag(str_: *const i8, flag: *const i8, value: *mut i32) -> bool {
    // Gets the value of the flag as a string.
    let value_str = parse_flag_value(str_, flag, false);
    // Aborts if the parsing failed.
    if value_str.is_null() {
        return false;
    }
    // Sets *value to the value of the flag.
    {
        rt::temp!(t, string);
        rt::temp!(t_2, string);
        add_string(
            t_2.p(),
            {
                *t.p() = string::with_value(c"The value of flag --".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            },
            flag,
        );
        parse_int32(t_2.live(), value_str, value)
    }
}

pub unsafe fn parse_double_flag(str_: *const i8, flag: *const i8, value: *mut f64) -> bool {
    // Gets the value of the flag as a string.
    let value_str = parse_flag_value(str_, flag, false);
    // Aborts if the parsing failed.
    if value_str.is_null() {
        return false;
    }
    // Sets *value to the value of the flag.
    {
        rt::temp!(t, string);
        rt::temp!(t_2, string);
        add_string(
            t_2.p(),
            {
                *t.p() = string::with_value(c"The value of flag --".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            },
            flag,
        );
        parse_double(t_2.live(), value_str, value)
    }
}

pub unsafe fn parse_string_flag(str_: *const i8, flag: *const i8, value: *mut string) -> bool {
    // Gets the value of the flag as a string.
    let value_str = parse_flag_value(str_, flag, false);
    // Aborts if the parsing failed.
    if value_str.is_null() {
        return false;
    }
    string::assign_str_2(value, value_str);
    true
}

pub unsafe fn parse_key_value_flag(str_: *const i8, flag: *const i8, value: *mut MapStringBasicStringString) -> bool {
    let value_str = parse_flag_value(str_, flag, false);
    if value_str.is_null() {
        return false;
    }
    {
        rt::object!(vector<string, allocator<string>>, range = str_split(&rt::scoped(string::with_value(value_str, rt::zeroed!(allocator<i8>))).0, b',' as i8));
        for kvpair in rt::each(vector::begin_mut(range).__i, vector::end_mut(range).__i) {
            rt::object!(vector<string, allocator<string>>, kv = str_split(kvpair, b'=' as i8));
            if vector::<string, allocator<string>>::size_string(kv) != 2 {
                return false;
            }
            MapStringBasicStringString::emplace::<
                *const string,
                *const string,
                _,
                _,
                TreeNodeStringConst,
                (),
                (),
                UniquePtrStringValueTypeString,
                LazySynthThreeWayComparatorStringConst,
            >(
                value,
                vector::<string, allocator<string>>::index_string(kv, 0),
                vector::<string, allocator<string>>::index_string(kv, 1),
            );
        }
    }
    true
}

pub unsafe fn is_flag(str_: *const i8, flag: *const i8) -> bool { !parse_flag_value(str_, flag, true).is_null() }

pub unsafe fn is_truthy_flag_value(value: *const string) -> bool {
    if string::size(value) == 1 {
        let v = *string::index(value, 0);
        return isalnum(v as i32) != 0
            && !(v as u8 == b'0' || v as u8 == b'f' || v as u8 == b'F' || v as u8 == b'n' || v as u8 == b'N');
    }
    if !string::empty(value) {
        rt::scoped!(string, value_lower = string::new_copy(value));
        transform(
            string::begin_mut(&raw mut value_lower),
            string::end_mut(&raw mut value_lower),
            string::begin_mut(&raw mut value_lower),
            |c: i8| tolower(c as i32) as i8,
        );
        return !(eq_str(&raw const value_lower, c"false".as_ptr())
            || eq_str(&raw const value_lower, c"no".as_ptr())
            || eq_str(&raw const value_lower, c"off".as_ptr()));
    }
    true
}
