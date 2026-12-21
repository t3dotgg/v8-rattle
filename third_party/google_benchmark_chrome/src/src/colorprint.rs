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
use crate::imports::{fileno, getenv, isatty, stdout, strcmp};
use crate::lib::memory::{DefaultDeleteArray, UniquePtrArray, allocator};
use crate::lib::ostream::{ostream, print_str, print_string};
use crate::lib::string::string;
use crate::lib::x86_64_linux_gnu::bits::stdio2::vsnprintf;
use crate::third_party::google_benchmark_chrome::src::src::log::get_null_log_instance;
use rt::{Place as _, Ptr, Text as _};

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum LogColor {
    COLOR_DEFAULT,
    COLOR_RED,
    COLOR_GREEN,
    COLOR_YELLOW,
    COLOR_BLUE,
    COLOR_MAGENTA,
    COLOR_CYAN,
    COLOR_WHITE,
}

impl LogColor {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u32) -> Self {
        if number > Self::COLOR_WHITE as u32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

pub unsafe fn color_printf_plain(p0: *mut ostream, p1: u32, p2: *const i8, p3: rt::Varargs) {
    color_printf(Ptr::new(p0), LogColor::from_raw(p1), Ptr::new(p2), p3)
}

pub unsafe fn get_platform_color_code(color: LogColor) -> Ptr<i8> {
    match color {
        LogColor::COLOR_RED => c"1".p(),
        LogColor::COLOR_GREEN => c"2".p(),
        LogColor::COLOR_YELLOW => c"3".p(),
        LogColor::COLOR_BLUE => c"4".p(),
        LogColor::COLOR_MAGENTA => c"5".p(),
        LogColor::COLOR_CYAN => c"6".p(),
        LogColor::COLOR_WHITE => c"7".p(),
        _ => Ptr::null(),
    }
}

pub unsafe fn format_string_with_args(ret: Ptr<string>, msg: Ptr<i8>, args: Ptr<__va_list_tag>) {
    // we might need a second shot at this, so pre-emptivly make a copy
    let mut args_cp = rt::room!([__va_list_tag; 1]);
    rt::va_copy(args_cp.p().cast::<rt::VaList>(), args.cast::<rt::VaList>());
    let mut size: usize = 256;
    rt::local!(local_buff, [i8; 256]);
    let mut ret_ = vsnprintf(local_buff.raw() as *mut i8, size, msg.raw(), args_cp.p().raw() as *mut __va_list_tag);
    // currently there is no error handling for failure, so this is hack.
    get_null_log_instance();
    if ret_ == 0 {
        // handle empty expansion
        *ret.m() = string::new();
        return;
    }
    if (ret_ as usize) < size {
        *ret.m() = string::with_value(local_buff.cast(), rt::zeroed!(allocator<i8>));
        return;
    }
    // we did not provide a long enough buffer on our first attempt.
    size = (ret_ as usize).wrapping_add(1); // + 1 for the null byte
    rt::scoped!(
        UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8>,
        buff = UniquePtrArray::<DefaultDeleteArray<[i8; 0]>, i8>::with_ptr(
            rt::operator_new_array(rt::array_size::<i8>(size, 0)).cast()
        )
    );
    let mut args_cp2 = rt::room!([__va_list_tag; 1]);
    rt::va_copy(args_cp2.p().cast::<rt::VaList>(), args.cast::<rt::VaList>());
    ret_ = vsnprintf(buff.get().raw(), size, msg.raw(), args_cp2.p().raw() as *mut __va_list_tag);
    get_null_log_instance();
    *ret.m() = string::with_value(buff.get(), rt::zeroed!(allocator<i8>));
}

pub unsafe fn format_string(ret: Ptr<string>, msg: Ptr<i8>, va_: rt::Varargs) {
    let mut args = rt::room!([__va_list_tag; 1]);
    rt::va_start(args.p().cast::<rt::VaList>(), va_);
    format_string_with_args(ret, msg, args.p().cast());
    let _tmp = rt::guard(ret);
    core::mem::forget(_tmp);
}

pub unsafe fn color_printf(out: Ptr<ostream>, color: LogColor, fmt: Ptr<i8>, va_: rt::Varargs) {
    let mut args = rt::room!([__va_list_tag; 1]);
    rt::va_start(args.p().cast::<rt::VaList>(), va_);
    color_printf_with_args(out, color, fmt, args.p().cast());
}

pub unsafe fn color_printf_with_args(out: Ptr<ostream>, color: LogColor, fmt: Ptr<i8>, args: Ptr<__va_list_tag>) {
    let color_code = get_platform_color_code(color);
    if !color_code.is_null() {
        rt::object!(string, t = format_string(c"\x1b[0;3%sm".p(), rt::va!(color_code)));
        print_string(out, t);
    }
    rt::object!(string, t = format_string_with_args(fmt, args));
    print_str(print_string(out, t), c"\x1b[m".p());
}

/// Returns true if stdout appears to be a terminal that supports colored
/// output, false otherwise.
pub unsafe fn is_color_terminal() -> bool {
    // On non-Windows platforms, we rely on the TERM variable. This list of
    // supported TERM values is copied from Google Test:
    // <https://github.com/google/googletest/blob/v1.13.0/googletest/src/gtest.cc#L3225-L3259>.
    let term = Ptr::new(getenv(c"TERM".as_ptr()));
    let mut term_supports_color = false;
    for candidate in rt::values_in(SUPPORTED_TERM_VALUES.p()) {
        if !term.is_null() && 0 == strcmp(term.raw(), candidate.raw()) {
            term_supports_color = true;
            break;
        }
    }
    0 != isatty(fileno((*stdout.p()).raw())) && term_supports_color
}

/// On non-Windows platforms, we rely on the TERM variable. This list of
/// supported TERM values is copied from Google Test:
/// <https://github.com/google/googletest/blob/v1.13.0/googletest/src/gtest.cc#L3225-L3259>.
pub static SUPPORTED_TERM_VALUES: rt::Const<[Ptr<i8>; 16]> = rt::Const::new([
    Ptr::new(c"xterm".as_ptr()),
    Ptr::new(c"xterm-color".as_ptr()),
    Ptr::new(c"xterm-256color".as_ptr()),
    Ptr::new(c"screen".as_ptr()),
    Ptr::new(c"screen-256color".as_ptr()),
    Ptr::new(c"tmux".as_ptr()),
    Ptr::new(c"tmux-256color".as_ptr()),
    Ptr::new(c"rxvt-unicode".as_ptr()),
    Ptr::new(c"rxvt-unicode-256color".as_ptr()),
    Ptr::new(c"linux".as_ptr()),
    Ptr::new(c"cygwin".as_ptr()),
    Ptr::new(c"xterm-kitty".as_ptr()),
    Ptr::new(c"alacritty".as_ptr()),
    Ptr::new(c"foot".as_ptr()),
    Ptr::new(c"foot-extra".as_ptr()),
    Ptr::new(c"wezterm".as_ptr()),
]);
