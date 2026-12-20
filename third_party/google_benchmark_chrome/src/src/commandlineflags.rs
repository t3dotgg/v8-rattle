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
use crate::lib::memory::{UniquePtrStringValueTypeTreeNodeStringBasicString, allocator};
use crate::lib::ostream::{print_str, print_string};
use crate::lib::string::{add_move, add_move_move, add_move_str, add_str, basic_string, eq_str};
use crate::lib::tree::__tree_node;
use crate::lib::utility::PairStringBasicStringConstStringBasicStringConst;
use crate::lib::vector::VectorStringAllocator;
use crate::opaque::ValueTypeStringBasicStringConst;
use crate::test_::benchmarks::cpp::copies::lib::algorithm::transform;
use crate::third_party::google_benchmark_chrome::src::src::string_util::str_split;

/// Parses 'str' for a 32-bit signed integer.  If successful, writes
/// the result to *value and returns true; otherwise leaves *value
/// unchanged and returns false.
pub unsafe fn parse_int32(src_text: *const basic_string<i8>, str_: *const i8, value: *mut i32) -> bool {
    // Parses the environment variable as a decimal integer.
    let mut end: *mut i8 = std::ptr::null_mut::<i8>();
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
pub unsafe fn parse_double(src_text: *const basic_string<i8>, str_: *const i8, value: *mut f64) -> bool {
    // Parses the environment variable as a decimal integer.
    let mut end: *mut i8 = std::ptr::null_mut::<i8>();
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
pub unsafe fn parse_kv_pairs(
    src_text: *const basic_string<i8>,
    str_: *const i8,
    value: *mut MapStringBasicStringString,
) -> bool {
    rt::object!(kvs = MapStringBasicStringString::construct());
    {
        rt::local!(range, VectorStringAllocator);
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), str_, rt::zeroed!(allocator<i8>));
            str_split(range, t.live(), b',' as i8);
        }
        let _range = rt::guard(range);
        for kvpair in rt::each(VectorStringAllocator::begin(range).__i, VectorStringAllocator::end(range).__i) {
            rt::object!(VectorStringAllocator, kv = str_split(kvpair, b'=' as i8));
            if VectorStringAllocator::size(kv) != 2 {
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
                *const basic_string<i8>,
                *const basic_string<i8>,
                __tree_node<ValueTypeStringBasicStringConst, PairStringBasicStringConstStringBasicStringConst>,
                *const basic_string<i8>,
                *const basic_string<i8>,
                (),
                (),
                UniquePtrStringValueTypeTreeNodeStringBasicString,
            >(kvs, VectorStringAllocator::index_const(kv, 0), VectorStringAllocator::index_const(kv, 1))
            .second
            {
                print_str(
                    print_string(
                        print_str(
                            print_string(cerr.p(), src_text),
                            c" is expected to contain unique keys but key \"".as_ptr(),
                        ),
                        VectorStringAllocator::index_const(kv, 0),
                    ),
                    c"\" was repeated.\n".as_ptr(),
                );
                return false;
            }
        }
    }
    MapStringBasicStringString::assign::<UniquePtrStringValueTypeTreeNodeStringBasicString>(value, kvs);
    true
}

/// Returns the name of the environment variable corresponding to the
/// given flag.  For example, flag_to_env_var("foo") will return
/// "BENCHMARK_FOO" in the open-source version.
pub unsafe fn flag_to_env_var(ret: *mut basic_string<i8>, flag: *const i8) {
    rt::object!(basic_string<i8>, flag_str = <basic_string<i8>>::construct_with_s(flag, rt::zeroed!(allocator<i8>)));
    <basic_string<i8>>::construct(ret);
    let _env_var = rt::guard(ret);
    let mut i: usize = 0;
    while i != <basic_string<i8>>::length(flag_str) {
        <basic_string<i8>>::add_assign_i8(ret, toupper(*<basic_string<i8>>::c_str(flag_str).add(i) as i32) as i8);
        i = i.wrapping_add(1);
    }
    core::mem::forget(_env_var);
}

pub unsafe fn bool_from_env(flag: *const i8, default_val: bool) -> bool {
    rt::object!(basic_string<i8>, env_var = flag_to_env_var(flag));
    let value_str = getenv(<basic_string<i8>>::c_str(env_var)) as *const i8;
    {
        rt::temp!(t, basic_string<i8>);
        if value_str.is_null() {
            default_val
        } else {
            <basic_string<i8>>::construct_with_s(t.p(), value_str, rt::zeroed!(allocator<i8>));
            is_truthy_flag_value(t.live())
        }
    }
}

pub unsafe fn int32_from_env(flag: *const i8, default_val: i32) -> i32 {
    rt::object!(basic_string<i8>, env_var = flag_to_env_var(flag));
    let value_str = getenv(<basic_string<i8>>::c_str(env_var)) as *const i8;
    let mut value = default_val;
    if {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        value_str.is_null()
            || !parse_int32(
                {
                    add_move(
                        t_2.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t.p(),
                                c"Environment variable ".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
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
    rt::object!(basic_string<i8>, env_var = flag_to_env_var(flag));
    let value_str = getenv(<basic_string<i8>>::c_str(env_var)) as *const i8;
    let mut value = default_val;
    if {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        value_str.is_null()
            || !parse_double(
                {
                    add_move(
                        t_2.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t.p(),
                                c"Environment variable ".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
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
    rt::object!(basic_string<i8>, env_var = flag_to_env_var(flag));
    let value = getenv(<basic_string<i8>>::c_str(env_var)) as *const i8;
    if value.is_null() { default_val } else { value }
}

pub unsafe fn kv_pairs_from_env(
    ret: *mut MapStringBasicStringString,
    flag: *const i8,
    default_val: *mut MapStringBasicStringString,
) {
    rt::object!(basic_string<i8>, env_var = flag_to_env_var(flag));
    let value_str = getenv(<basic_string<i8>>::c_str(env_var)) as *const i8;
    if value_str.is_null() {
        MapStringBasicStringString::construct_move(ret, default_val);
        return;
    }
    rt::object!(value = MapStringBasicStringString::construct());
    if {
        rt::temp!(t, basic_string<i8>);
        add_str(t.p(), c"Environment variable ".as_ptr(), env_var);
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
        return std::ptr::null::<i8>();
    }
    // The flag must start with "--".
    let mut flag_str = rt::room!(basic_string<i8>);
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        <basic_string<i8>>::construct_with_s(t.p(), c"--".as_ptr(), rt::zeroed!(allocator<i8>));
        add_move_move(&raw mut flag_str, t.live(), {
            <basic_string<i8>>::construct_with_s(t_2.p(), flag, rt::zeroed!(allocator<i8>));
            t_2.live()
        });
    }
    let _flag_str = rt::guard(&raw mut flag_str);
    let flag_len = <basic_string<i8>>::length(&raw const flag_str);
    if strncmp(str_, <basic_string<i8>>::c_str(&raw const flag_str), flag_len) != 0 {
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

pub unsafe fn parse_bool_flag(str_: *const i8, flag: *const i8, value: *mut bool) -> bool {
    // Gets the value of the flag as a string.
    let value_str = parse_flag_value(str_, flag, true);
    // Aborts if the parsing failed.
    if value_str.is_null() {
        return false;
    }
    // Converts the string value to a bool.
    {
        rt::temp!(t, basic_string<i8>);
        <basic_string<i8>>::construct_with_s(t.p(), value_str, rt::zeroed!(allocator<i8>));
        *value = is_truthy_flag_value(t.live());
    }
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        add_move_str(
            t_2.p(),
            {
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    c"The value of flag --".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        add_move_str(
            t_2.p(),
            {
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    c"The value of flag --".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                t.live()
            },
            flag,
        );
        parse_double(t_2.live(), value_str, value)
    }
}

pub unsafe fn parse_string_flag(str_: *const i8, flag: *const i8, value: *mut basic_string<i8>) -> bool {
    // Gets the value of the flag as a string.
    let value_str = parse_flag_value(str_, flag, false);
    // Aborts if the parsing failed.
    if value_str.is_null() {
        return false;
    }
    <basic_string<i8>>::assign_str_2(value, value_str);
    true
}

pub unsafe fn parse_key_value_flag(str_: *const i8, flag: *const i8, value: *mut MapStringBasicStringString) -> bool {
    let value_str = parse_flag_value(str_, flag, false);
    if value_str.is_null() {
        return false;
    }
    {
        rt::local!(range, VectorStringAllocator);
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), value_str, rt::zeroed!(allocator<i8>));
            str_split(range, t.live(), b',' as i8);
        }
        let _range = rt::guard(range);
        for kvpair in rt::each(VectorStringAllocator::begin(range).__i, VectorStringAllocator::end(range).__i) {
            rt::object!(VectorStringAllocator, kv = str_split(kvpair, b'=' as i8));
            if VectorStringAllocator::size(kv) != 2 {
                return false;
            }
            MapStringBasicStringString::emplace::<
                *const basic_string<i8>,
                *const basic_string<i8>,
                __tree_node<ValueTypeStringBasicStringConst, PairStringBasicStringConstStringBasicStringConst>,
                *const basic_string<i8>,
                *const basic_string<i8>,
                (),
                (),
                UniquePtrStringValueTypeTreeNodeStringBasicString,
            >(value, VectorStringAllocator::index_const(kv, 0), VectorStringAllocator::index_const(kv, 1));
        }
    }
    true
}

pub unsafe fn is_flag(str_: *const i8, flag: *const i8) -> bool { !parse_flag_value(str_, flag, true).is_null() }

pub unsafe fn is_truthy_flag_value(value: *const basic_string<i8>) -> bool {
    if <basic_string<i8>>::size(value) == 1 {
        let v = *<basic_string<i8>>::index(value, 0);
        return isalnum(v as i32) != 0
            && !(v as u8 == b'0' || v as u8 == b'f' || v as u8 == b'F' || v as u8 == b'n' || v as u8 == b'N');
    }
    if !<basic_string<i8>>::empty(value) {
        rt::object!(basic_string<i8>, value_lower = <basic_string<i8>>::construct_copy(value));
        transform(
            <basic_string<i8>>::begin(value_lower),
            <basic_string<i8>>::end(value_lower),
            <basic_string<i8>>::begin(value_lower),
            IsTruthyFlagValueClosure { _empty: 0 },
        );
        return !(eq_str(value_lower, c"false".as_ptr())
            || eq_str(value_lower, c"no".as_ptr())
            || eq_str(value_lower, c"off".as_ptr()));
    }
    true
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsTruthyFlagValueClosure {
    pub _empty: u8,
}

impl IsTruthyFlagValueClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, c: i8) -> i8 { tolower(c as i32) as i8 }
}
