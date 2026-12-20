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
// From third_party/google_benchmark_chrome/src/src/colorprint.cc, third_party/google_benchmark_chrome/src/src/colorprint.h

use crate::builtin::__va_list_tag;
use crate::copies::lib::__ostream::basic_ostream::{
    op_shl_char_traits_i8_i8_ptr, op_shl_i8_char_traits_i8_allocator_i8, ostream,
};
use crate::imports::{fileno, getenv, isatty, stdout, strcmp};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::unique_ptr_i8_array;
use crate::lib::string::basic_string;
use crate::lib::x86_64_linux_gnu::bits::stdio2::vsnprintf;
use crate::third_party::google_benchmark_chrome::src::src::log::GetNullLogInstance;

pub unsafe fn GetPlatformColorCode(color: LogColor) -> *const i8 {
    match color {
        COLOR_RED => c"1".as_ptr(),
        COLOR_GREEN => c"2".as_ptr(),
        COLOR_YELLOW => c"3".as_ptr(),
        COLOR_BLUE => c"4".as_ptr(),
        COLOR_MAGENTA => c"5".as_ptr(),
        COLOR_CYAN => c"6".as_ptr(),
        COLOR_WHITE => c"7".as_ptr(),
        _ => std::ptr::null::<i8>(),
    }
}

pub unsafe fn FormatString___va_list_tag_ptr(ret: *mut basic_string<i8>, msg: *const i8, args: *mut __va_list_tag) {
    // we might need a second shot at this, so pre-emptivly make a copy
    let mut args_cp = rt::room!([__va_list_tag; 1]);
    rt::va_copy(&raw mut args_cp as *mut rt::VaList, args as *mut rt::VaList);
    let mut size: usize = 256;
    rt::local!(local_buff, [i8; 256]);
    let mut ret_ = vsnprintf(local_buff as *mut i8, size, msg, &raw mut args_cp as *mut __va_list_tag);
    // currently there is no error handling for failure, so this is hack.
    GetNullLogInstance();
    if ret_ == 0 {
        // handle empty expansion
        <basic_string<i8>>::ctor(ret);
        return;
    }
    if (ret_ as usize) < size {
        <basic_string<i8>>::ctor_0(ret, local_buff as *const i8, rt::zeroed!(allocator<i8>));
        return;
    }
    // we did not provide a long enough buffer on our first attempt.
    size = (ret_ as usize).wrapping_add(1); // + 1 for the null byte
    let mut buff = unique_ptr_i8_array::new_445(rt::operator_new(rt::array_size::<i8>(size, 0)) as *mut i8);
    let _buff = rt::guard(&raw mut buff);
    let mut args_cp2 = rt::room!([__va_list_tag; 1]);
    rt::va_copy(&raw mut args_cp2 as *mut rt::VaList, args as *mut rt::VaList);
    ret_ = vsnprintf(buff.get(), size, msg, &raw mut args_cp2 as *mut __va_list_tag);
    GetNullLogInstance();
    <basic_string<i8>>::ctor_0(ret, buff.get(), rt::zeroed!(allocator<i8>));
}

pub unsafe fn FormatString(ret: *mut basic_string<i8>, msg: *const i8, va_: rt::Varargs) {
    let mut args = rt::room!([__va_list_tag; 1]);
    rt::va_start(&raw mut args as *mut rt::VaList, va_);
    FormatString___va_list_tag_ptr(ret, msg, &raw mut args as *mut __va_list_tag);
    let _tmp = rt::guard(ret);
    core::mem::forget(_tmp);
}

pub unsafe fn ColorPrintf(out: *mut ostream, color: LogColor, fmt: *const i8, va_: rt::Varargs) {
    let mut args = rt::room!([__va_list_tag; 1]);
    rt::va_start(&raw mut args as *mut rt::VaList, va_);
    ColorPrintf___va_list_tag_ptr(out, color, fmt, &raw mut args as *mut __va_list_tag);
}

pub unsafe fn ColorPrintf___va_list_tag_ptr(
    out: *mut ostream,
    color: LogColor,
    fmt: *const i8,
    args: *mut __va_list_tag,
) {
    let color_code = GetPlatformColorCode(color);
    if !color_code.is_null() {
        {
            rt::temp!(t_1, basic_string<i8>);
            FormatString(t_1.p(), c"\x1b[0;3%sm".as_ptr(), rt::va!(color_code));
            op_shl_i8_char_traits_i8_allocator_i8(out, t_1.live());
        }
    }
    {
        rt::temp!(t_2, basic_string<i8>);
        FormatString___va_list_tag_ptr(t_2.p(), fmt, args);
        op_shl_char_traits_i8_i8_ptr(op_shl_i8_char_traits_i8_allocator_i8(out, t_2.live()), c"\x1b[m".as_ptr());
    }
}

/// Returns true if stdout appears to be a terminal that supports colored
/// output, false otherwise.
pub unsafe fn IsColorTerminal() -> bool {
    // On non-Windows platforms, we rely on the TERM variable. This list of
    // supported TERM values is copied from Google Test:
    // <https://github.com/google/googletest/blob/v1.13.0/googletest/src/gtest.cc#L3225-L3259>.
    let term = getenv(c"TERM".as_ptr()) as *const i8;
    let mut term_supports_color = false;
    for candidate in rt::values_in(IsColorTerminal_SUPPORTED_TERM_VALUES.p()) {
        if !term.is_null() && 0 == strcmp(term, candidate) {
            term_supports_color = true;
            break;
        }
    }
    0 != isatty(fileno(*stdout.p())) && term_supports_color
}

/// On non-Windows platforms, we rely on the TERM variable. This list of
/// supported TERM values is copied from Google Test:
/// <https://github.com/google/googletest/blob/v1.13.0/googletest/src/gtest.cc#L3225-L3259>.
pub static IsColorTerminal_SUPPORTED_TERM_VALUES: rt::Const<[*const i8; 16]> = rt::Const::new([
    c"xterm".as_ptr(),
    c"xterm-color".as_ptr(),
    c"xterm-256color".as_ptr(),
    c"screen".as_ptr(),
    c"screen-256color".as_ptr(),
    c"tmux".as_ptr(),
    c"tmux-256color".as_ptr(),
    c"rxvt-unicode".as_ptr(),
    c"rxvt-unicode-256color".as_ptr(),
    c"linux".as_ptr(),
    c"cygwin".as_ptr(),
    c"xterm-kitty".as_ptr(),
    c"alacritty".as_ptr(),
    c"foot".as_ptr(),
    c"foot-extra".as_ptr(),
    c"wezterm".as_ptr(),
]);

pub type LogColor = u32;
pub const COLOR_DEFAULT: LogColor = 0;
pub const COLOR_RED: LogColor = 1;
pub const COLOR_GREEN: LogColor = 2;
pub const COLOR_YELLOW: LogColor = 3;
pub const COLOR_BLUE: LogColor = 4;
pub const COLOR_MAGENTA: LogColor = 5;
pub const COLOR_CYAN: LogColor = 6;
pub const COLOR_WHITE: LogColor = 7;
