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

use crate::imports::{cerr, getenv, strncmp, strtod, strtol};
use crate::lib::ctype::{isalnum, tolower, toupper};
use crate::lib::map::MapStringBasicStringString;
use crate::lib::memory::{UniquePtrStringValueTypeString, allocator};
use crate::lib::ostream::{print_str, print_string};
use crate::lib::string::{add_str_copy, add_string, add_string_string, add_string_string_copy, eq_str, string};
use crate::lib::vector::vector;
use crate::test_::benchmarks::cpp::copies::lib::algorithm::transform;
use crate::third_party::google_benchmark_chrome::src::src::string_util::str_split;
use rt::{Place as _, Ptr, Text as _};

/// Parses 'str' for a 32-bit signed integer.  If successful, writes
/// the result to *value and returns true; otherwise leaves *value
/// unchanged and returns false.
pub unsafe fn parse_int32(src_text: Ptr<string>, str_: Ptr<i8>, value: Ptr<i32>) -> bool {
    // Parses the environment variable as a decimal integer.
    let mut end: Ptr<i8> = Ptr::null();
    let long_value = strtol(str_.raw(), end.p().raw(), 10); // NOLINT
    // Has strtol() consumed all characters in the string?
    if *end != 0 {
        // No - an invalid character was encountered.
        print_str(
            print_str(
                print_str(
                    print_str(print_string(cerr.p(), src_text), c" is expected to be a 32-bit integer, ".p()),
                    c"but actually has value \"".p(),
                ),
                str_,
            ),
            c"\".\n".p(),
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
                        print_str(print_string(cerr.p(), src_text), c" is expected to be a 32-bit integer, ".p()),
                        c"but actually has value \"".p(),
                    ),
                    str_,
                ),
                c"\", ".p(),
            ),
            c"which overflows.\n".p(),
        );
        return false;
    }
    *value.m() = result;
    true
}

/// Parses 'str' for a double.  If successful, writes the result to *value and
/// returns true; otherwise leaves *value unchanged and returns false.
pub unsafe fn parse_double(src_text: Ptr<string>, str_: Ptr<i8>, value: Ptr<f64>) -> bool {
    // Parses the environment variable as a decimal integer.
    let mut end: Ptr<i8> = Ptr::null();
    let double_value = strtod(str_.raw(), end.p().raw()); // NOLINT
    // Has strtol() consumed all characters in the string?
    if *end != 0 {
        // No - an invalid character was encountered.
        print_str(
            print_str(
                print_str(
                    print_str(print_string(cerr.p(), src_text), c" is expected to be a double, ".p()),
                    c"but actually has value \"".p(),
                ),
                str_,
            ),
            c"\".\n".p(),
        );
        return false;
    }
    *value.m() = double_value;
    true
}

/// Parses 'str' into KV pairs. If successful, writes the result to *value and
/// returns true; otherwise leaves *value unchanged and returns false.
pub unsafe fn parse_kv_pairs(src_text: Ptr<string>, str_: Ptr<i8>, value: Ptr<MapStringBasicStringString>) -> bool {
    rt::object!(kvs = MapStringBasicStringString::construct());
    {
        rt::object!(vector<string, allocator<string>>, range = str_split(Ptr::to(&mut rt::scoped(string::with_value(str_, rt::zeroed!(allocator<i8>))).0), b',' as i8));
        for kvpair in rt::each(range.begin_mut().__i, range.end_mut().__i) {
            rt::object!(vector<string, allocator<string>>, kv = str_split(kvpair, b'=' as i8));
            if kv.size() != 2 {
                print_str(
                    print_str(
                        print_str(
                            print_str(
                                print_string(cerr.p(), src_text),
                                c" is expected to be a comma-separated list of ".p(),
                            ),
                            c"<key>=<value> strings, but actually has value \"".p(),
                        ),
                        str_,
                    ),
                    c"\".\n".p(),
                );
                return false;
            }
            if !kvs.emplace_string::<Ptr<string>>(kv.index(0), kv.index(1)).second {
                print_str(
                    print_string(
                        print_str(
                            print_string(cerr.p(), src_text),
                            c" is expected to contain unique keys but key \"".p(),
                        ),
                        kv.index(0),
                    ),
                    c"\" was repeated.\n".p(),
                );
                return false;
            }
        }
    }
    value.assign::<UniquePtrStringValueTypeString>(kvs);
    true
}

/// Returns the name of the environment variable corresponding to the
/// given flag.  For example, flag_to_env_var("foo") will return
/// "BENCHMARK_FOO" in the open-source version.
pub unsafe fn flag_to_env_var(ret: Ptr<string>, flag: Ptr<i8>) {
    rt::scoped!(string, flag_str = string::with_value(flag, rt::zeroed!(allocator<i8>)));
    *ret.m() = string::new();
    let _env_var = rt::guard(ret);
    let mut i: usize = 0;
    while i != flag_str.length() {
        ret.add_assign_i8(toupper(*flag_str.c_str().add(i) as i32) as i8);
        i = i.wrapping_add(1);
    }
    core::mem::forget(_env_var);
}

pub unsafe fn bool_from_env(flag: Ptr<i8>, default_val: bool) -> bool {
    rt::object!(string, env_var = flag_to_env_var(flag));
    let value_str = Ptr::new(getenv(env_var.c_str().raw()));
    if value_str.is_null() {
        default_val
    } else {
        is_truthy_flag_value(Ptr::to(&mut rt::scoped(string::with_value(value_str, rt::zeroed!(allocator<i8>))).0))
    }
}

pub unsafe fn int32_from_env(flag: Ptr<i8>, default_val: i32) -> i32 {
    rt::object!(string, env_var = flag_to_env_var(flag));
    let value_str = Ptr::new(getenv(env_var.c_str().raw()));
    let mut value = default_val;
    if value_str.is_null() || {
        rt::scoped!(string, t = string::with_value(c"Environment variable ".p(), rt::zeroed!(allocator<i8>)));
        rt::object!(string, t_2 = add_string_string_copy(t.p(), env_var));
        !parse_int32(t_2, value_str, value.p())
    } {
        return default_val;
    }
    value
}

pub unsafe fn double_from_env(flag: Ptr<i8>, default_val: f64) -> f64 {
    rt::object!(string, env_var = flag_to_env_var(flag));
    let value_str = Ptr::new(getenv(env_var.c_str().raw()));
    let mut value = default_val;
    if value_str.is_null() || {
        rt::scoped!(string, t = string::with_value(c"Environment variable ".p(), rt::zeroed!(allocator<i8>)));
        rt::object!(string, t_2 = add_string_string_copy(t.p(), env_var));
        !parse_double(t_2, value_str, value.p())
    } {
        return default_val;
    }
    value
}

pub unsafe fn string_from_env(flag: Ptr<i8>, default_val: Ptr<i8>) -> Ptr<i8> {
    rt::object!(string, env_var = flag_to_env_var(flag));
    let value = Ptr::new(getenv(env_var.c_str().raw()));
    if value.is_null() { default_val } else { value }
}

pub unsafe fn kv_pairs_from_env(
    ret: Ptr<MapStringBasicStringString>,
    flag: Ptr<i8>,
    default_val: Ptr<MapStringBasicStringString>,
) {
    rt::object!(string, env_var = flag_to_env_var(flag));
    let value_str = Ptr::new(getenv(env_var.c_str().raw()));
    if value_str.is_null() {
        ret.construct_move(default_val);
        return;
    }
    rt::object!(value = MapStringBasicStringString::construct());
    if {
        rt::object!(string, t = add_str_copy(c"Environment variable ".p(), env_var));
        !parse_kv_pairs(t, value_str, value)
    } {
        ret.construct_move(default_val);
        return;
    }
    ret.construct_move(value);
}

/// Parses a string as a command line flag.  The string should have
/// the format "--flag=value".  When def_optional is true, the "=value"
/// part can be omitted.
///
/// Returns the value of the flag, or nullptr if the parsing failed.
pub unsafe fn parse_flag_value(str_: Ptr<i8>, flag: Ptr<i8>, def_optional: bool) -> Ptr<i8> {
    // str and flag must not be nullptr.
    if str_.is_null() || flag.is_null() {
        return Ptr::null();
    }
    // The flag must start with "--".
    rt::object!(string, mut flag_str = add_string_string(Ptr::to(&mut rt::scoped(string::with_value(c"--".p(), rt::zeroed!(allocator<i8>))).0), Ptr::to(&mut rt::scoped(string::with_value(flag, rt::zeroed!(allocator<i8>))).0)));
    let flag_len = flag_str.length();
    if strncmp(str_.raw(), flag_str.c_str().raw(), flag_len) != 0 {
        return Ptr::null();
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
        return Ptr::null();
    }
    // Returns the string after "=".
    flag_end.add(1)
}

pub unsafe fn parse_bool_flag(str_: Ptr<i8>, flag: Ptr<i8>, value: Ptr<bool>) -> bool {
    // Gets the value of the flag as a string.
    let value_str = parse_flag_value(str_, flag, true);
    // Aborts if the parsing failed.
    if value_str.is_null() {
        return false;
    }
    // Converts the string value to a bool.
    *value.m() =
        is_truthy_flag_value(Ptr::to(&mut rt::scoped(string::with_value(value_str, rt::zeroed!(allocator<i8>))).0));
    true
}

pub unsafe fn parse_int32_flag(str_: Ptr<i8>, flag: Ptr<i8>, value: Ptr<i32>) -> bool {
    // Gets the value of the flag as a string.
    let value_str = parse_flag_value(str_, flag, false);
    // Aborts if the parsing failed.
    if value_str.is_null() {
        return false;
    }
    // Sets *value to the value of the flag.
    rt::scoped!(string, t = string::with_value(c"The value of flag --".p(), rt::zeroed!(allocator<i8>)));
    rt::object!(string, t_2 = add_string(t.p(), flag));
    parse_int32(t_2, value_str, value)
}

pub unsafe fn parse_double_flag(str_: Ptr<i8>, flag: Ptr<i8>, value: Ptr<f64>) -> bool {
    // Gets the value of the flag as a string.
    let value_str = parse_flag_value(str_, flag, false);
    // Aborts if the parsing failed.
    if value_str.is_null() {
        return false;
    }
    // Sets *value to the value of the flag.
    rt::scoped!(string, t = string::with_value(c"The value of flag --".p(), rt::zeroed!(allocator<i8>)));
    rt::object!(string, t_2 = add_string(t.p(), flag));
    parse_double(t_2, value_str, value)
}

pub unsafe fn parse_string_flag(str_: Ptr<i8>, flag: Ptr<i8>, value: Ptr<string>) -> bool {
    // Gets the value of the flag as a string.
    let value_str = parse_flag_value(str_, flag, false);
    // Aborts if the parsing failed.
    if value_str.is_null() {
        return false;
    }
    value.assign_str_2(value_str);
    true
}

pub unsafe fn parse_key_value_flag(str_: Ptr<i8>, flag: Ptr<i8>, value: Ptr<MapStringBasicStringString>) -> bool {
    let value_str = parse_flag_value(str_, flag, false);
    if value_str.is_null() {
        return false;
    }
    {
        rt::object!(vector<string, allocator<string>>, range = str_split(Ptr::to(&mut rt::scoped(string::with_value(value_str, rt::zeroed!(allocator<i8>))).0), b',' as i8));
        for kvpair in rt::each(range.begin_mut().__i, range.end_mut().__i) {
            rt::object!(vector<string, allocator<string>>, kv = str_split(kvpair, b'=' as i8));
            if kv.size() != 2 {
                return false;
            }
            value.emplace_string::<Ptr<string>>(kv.index(0), kv.index(1));
        }
    }
    true
}

pub unsafe fn is_flag(str_: Ptr<i8>, flag: Ptr<i8>) -> bool { !parse_flag_value(str_, flag, true).is_null() }

pub unsafe fn is_truthy_flag_value(value: Ptr<string>) -> bool {
    if value.size() == 1 {
        let v = *value.index(0);
        return isalnum(v as i32) != 0
            && !(v as u8 == b'0' || v as u8 == b'f' || v as u8 == b'F' || v as u8 == b'n' || v as u8 == b'N');
    }
    if !value.empty() {
        rt::scoped!(string, value_lower = string::new_copy(value));
        transform(value_lower.begin_mut(), value_lower.end_mut(), value_lower.begin_mut(), |c: i8| {
            tolower(c as i32) as i8
        });
        return !(eq_str(value_lower.p(), c"false".p())
            || eq_str(value_lower.p(), c"no".p())
            || eq_str(value_lower.p(), c"off".p()));
    }
    true
}
