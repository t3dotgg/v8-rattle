// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/engine/crash.cc, experimental/redline/engine/crash.h

use crate::experimental::redline::base::log::StringPrintf;
use crate::experimental::redline::copies::lib::__utility::pair::{get_0_const_string_usize, get_1_const_string_usize};
use crate::experimental::redline::exec::execution::Execution;
use crate::imports::__cxa_demangle;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__utility::pair::pair_const_string_usize;
use crate::lib::__vector::vector::vector_string;
use crate::lib::ctype::isspace;
use crate::lib::map::map_string_usize;
use crate::lib::string::{
    op_add_i8_char_traits_i8_allocator_i8, op_add_i8_char_traits_i8_allocator_i8_3740,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734, string,
};
use crate::lib::string_view::string_view;
use crate::src::copies::lib::__vector::vector::vector_string_view;
use crate::src::copies::lib::map::{__map_iterator_4b37, op_ne___map_iterator_4b37_ref};

pub unsafe fn Fnv1a(text: string_view) -> usize {
    let mut hash: usize = 0xcbf29ce484222325;
    for ch in rt::values(text.__Cr_begin_const_61e5c().__i_, text.__Cr_end_const_25be7().__i_) {
        let c = ch as u8;
        hash ^= c as usize;
        hash = (hash as u64).wrapping_mul(0x100000001b3) as usize;
    }
    hash
}

pub unsafe fn Trim(mut s: string_view) -> string_view {
    while !s.__Cr_empty_const_13357() && isspace(*s.front() as u8 as i32) != 0 {
        string_view::__Cr_remove_prefix_usize_12681(&raw mut s, 1);
    }
    while !s.__Cr_empty_const_13357() && isspace(*s.back() as u8 as i32) != 0 {
        string_view::remove_suffix(&raw mut s, 1);
    }
    s
}

pub unsafe fn Lines(ret: *mut vector_string_view, text: string_view) {
    *ret = vector_string_view::new();
    let _lines = rt::guard(ret);
    let mut start: usize = 0;
    while start < text.__Cr_size_const_ed89c() {
        let mut nl: usize = text.find(b'\n' as i8, start);
        if nl == usize::MAX {
            nl = text.__Cr_size_const_ed89c();
        }
        vector_string_view::__Cr_push_back_string_view_ref_3b6a1(
            ret,
            &mut Trim(text.__Cr_substr_usize_usize_const_620df(start, nl.wrapping_sub(start))),
        );
        start = nl.wrapping_add(1);
    }
    _lines.forget();
}

pub unsafe fn Basename(ret: *mut string, path: string_view) {
    let slash: usize = path.find_last_of(b'/' as i8, usize::MAX);
    string::ctor_string_view_0(
        ret,
        if slash == usize::MAX {
            path
        } else {
            path.__Cr_substr_usize_usize_const_620df(slash.wrapping_add(1), usize::MAX)
        },
        rt::zeroed!(allocator_i8),
    );
}

pub unsafe fn Truncated(ret: *mut string, text: string_view, limit: usize) {
    if text.__Cr_size_const_ed89c() <= limit {
        string::ctor_string_view_0(ret, text, rt::zeroed!(allocator_i8));
        return;
    }
    {
        rt::temp!(t_1, string);
        string::ctor_string_view_0(
            t_1.p(),
            text.__Cr_substr_usize_usize_const_620df(0, limit),
            rt::zeroed!(allocator_i8),
        );
        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(ret, t_1.live(), c"...".as_ptr());
    }
}

// Frames of the crash machinery itself, libc and the sanitizer runtime are
// not part of the signature.
pub unsafe fn IsNoiseFrame(function: *const string, module: string_view) -> bool {
    if string::empty(function) {
        return true;
    }
    if module.__Cr_find_i8_ptr_usize_const_47807(c"libc.so".as_ptr(), 0) != usize::MAX
        || module.__Cr_find_i8_ptr_usize_const_47807(c"libpthread".as_ptr(), 0) != usize::MAX
        || module.__Cr_find_i8_ptr_usize_const_47807(c"ld-linux".as_ptr(), 0) != usize::MAX
    {
        return true;
    }
    for prefix in rt::values_in(IsNoiseFrame_kPrefixes.p()) {
        if string::compare_usize_usize_i8_ptr_const(function, 0, rt::strlen(prefix), prefix) == 0 {
            return true;
        }
    }
    // The DCHECK/CHECK failure helpers between V8_Fatal and the real frame.
    if string::starts_with(function, c"v8::base::CheckFailed".as_ptr())
        || string::starts_with(function, c"v8::base::internal::PrintCheckOperand".as_ptr())
        || string::starts_with(function, c"v8::base::internal::MakeCheckOpString".as_ptr())
    {
        return true;
    }
    false
}

pub static IsNoiseFrame_kPrefixes: rt::Const<[*const i8; 18]> = rt::Const::new([
    c"v8::base::debug::".as_ptr(),
    c"v8::base::OS::Abort".as_ptr(),
    c"v8::base::OS::DebugBreak".as_ptr(),
    c"V8_Fatal".as_ptr(),
    c"v8::base::FatalOOM".as_ptr(),
    c"v8::base::(anonymous namespace)::".as_ptr(),
    c"v8::V8::FatalProcessOutOfMemory".as_ptr(),
    c"abort".as_ptr(),
    c"raise".as_ptr(),
    c"gsignal".as_ptr(),
    c"__GI_".as_ptr(),
    c"__libc_".as_ptr(),
    c"__restore_rt".as_ptr(),
    c"__asan".as_ptr(),
    c"__interceptor".as_ptr(),
    c"__sanitizer".as_ptr(),
    c"_start".as_ptr(),
    c"__libc_start".as_ptr(),
]);

// Parses one line of a glibc/V8 backtrace:
// "<module>(<symbol>+0x<off>)[0x<addr>]" or "<module>(<symbol>+0x<off>)
// [0x<addr>]". Returns false if the line is not a frame. `symbol` may be empty
// (no symbol for that address).
pub unsafe fn ParseBacktraceFrame(line: string_view, module: *mut string, symbol: *mut string) -> bool {
    let open: usize = line.find(b'(' as i8, 0);
    if open == usize::MAX {
        return false;
    }
    let bracket: usize = line.rfind(b'[' as i8, usize::MAX);
    if bracket == usize::MAX || bracket < open {
        return false;
    }
    let close: usize = line.rfind(b')' as i8, bracket);
    if close == usize::MAX || close < open {
        return false;
    }
    let inner: string_view =
        line.__Cr_substr_usize_usize_const_620df(open.wrapping_add(1), close.wrapping_sub(open).wrapping_sub(1));
    let plus: usize = inner.__Cr_rfind_i8_ptr_usize_const_7158e(c"+0x".as_ptr(), usize::MAX);
    if plus == usize::MAX {
        return false;
    }
    {
        rt::temp!(t_1, string);
        string::ctor_string_view_0(
            t_1.p(),
            line.__Cr_substr_usize_usize_const_620df(0, open),
            rt::zeroed!(allocator_i8),
        );
        string::__Cr_op_assign_string_ref_7549b(module, t_1.live())
    };
    {
        rt::temp!(t_2, string);
        string::ctor_string_view_0(
            t_2.p(),
            inner.__Cr_substr_usize_usize_const_620df(0, plus),
            rt::zeroed!(allocator_i8),
        );
        string::__Cr_op_assign_string_ref_7549b(symbol, t_2.live())
    };
    true
}

// Parses a sanitizer frame: "#3 0x7f... in v8::internal::Foo(...)
// file.cc:12:3".
pub unsafe fn ParseSanitizerFrame(line: string_view, symbol: *mut string) -> bool {
    if line.__Cr_empty_const_13357() || *line.__Cr_op_index_usize_const_fff00(0) as u8 != b'#' {
        return false;
    }
    let in_: usize = line.__Cr_find_i8_ptr_usize_const_47807(c" in ".as_ptr(), 0);
    if in_ == usize::MAX {
        return false;
    }
    let rest: string_view = line.__Cr_substr_usize_usize_const_620df(in_.wrapping_add(4), usize::MAX);
    // The function name ends at the parameter list or at the file position.
    let mut end: usize = 0;
    let mut depth: i32 = 0;
    while end < rest.__Cr_size_const_ed89c() {
        let c = *rest.__Cr_op_index_usize_const_fff00(end);
        if c as u8 == b'(' {
            depth = depth.wrapping_add(1);
        }
        if c as u8 == b')' {
            depth = depth.wrapping_sub(1);
        }
        if c as u8 == b' ' && depth <= 0 {
            break;
        }
        end = end.wrapping_add(1);
    }
    {
        rt::temp!(t_1, string);
        string::ctor_string_view_0(
            t_1.p(),
            rest.__Cr_substr_usize_usize_const_620df(0, end),
            rt::zeroed!(allocator_i8),
        );
        string::__Cr_op_assign_string_ref_7549b(symbol, t_1.live())
    };
    !string::empty(symbol)
}

pub unsafe fn ShortFunctionName(ret: *mut string, symbol: *const string) {
    string::__Cr_ctor_string_ref_366d5(ret, symbol);
    let _name = rt::guard(ret);
    if string::starts_with(ret, c"_Z".as_ptr()) {
        let mut status: i32 = 0;
        let demangled = __cxa_demangle(
            string::c_str(ret),
            std::ptr::null_mut::<i8>(),
            std::ptr::null_mut::<usize>(),
            &raw mut status,
        );
        if status == 0 && !demangled.is_null() {
            string::op_assign_i8_ptr(ret, demangled);
        }
        rt::free(demangled as *mut rt::c_void);
    }
    // Strip the parameter list (and anything after it), but keep "operator()".
    let mut paren = string::find(ret, b'(' as i8, 0);
    if paren != usize::MAX {
        if string::compare_usize_usize_i8_ptr_const(ret, paren, 10, c"(anonymous".as_ptr()) == 0 {
            let next = string::find(ret, b'(' as i8, paren.wrapping_add(1));
            paren = next;
        } else if paren >= 8
            && string::compare_usize_usize_i8_ptr_const(ret, paren.wrapping_sub(8), 8, c"operator".as_ptr()) == 0
        {
            let next = string::find(ret, b'(' as i8, paren.wrapping_add(2));
            paren = next;
        }
        if paren != usize::MAX {
            string::erase_usize(ret, paren, usize::MAX);
        }
    }
    // Drop a leading return type ("void v8::internal::Foo<int>" ->
    // "v8::internal::Foo<int>"): the last space outside of template arguments
    // separates the two, except for "operator new"/"operator delete".
    let mut depth: i32 = 0;
    let mut last_space: usize = usize::MAX;
    let mut i: usize = 0;
    while i < string::size(ret) {
        if *string::op_index(ret, i) as u8 == b'<' {
            depth = depth.wrapping_add(1);
        }
        if *string::op_index(ret, i) as u8 == b'>' {
            depth = depth.wrapping_sub(1);
        }
        if *string::op_index(ret, i) as u8 == b' ' && depth == 0 {
            last_space = i;
        }
        i = i.wrapping_add(1);
    }
    if last_space != usize::MAX && string::find_i8_ptr_usize_const(ret, c"operator ".as_ptr(), 0) == usize::MAX {
        string::erase_usize(ret, 0, last_space.wrapping_add(1));
    }
    _name.forget();
}

pub unsafe fn CrashFrames(ret: *mut vector_string, stderr_text: *const string) {
    *ret = vector_string::__Cr_new_5aa64();
    let _frames = rt::guard(ret);
    let mut module = rt::room!(string);
    string::ctor(&raw mut module);
    let _module = rt::guard(&raw mut module);
    let mut symbol = rt::room!(string);
    string::ctor(&raw mut symbol);
    let _symbol = rt::guard(&raw mut symbol);
    {
        let mut range_1 = rt::room!(vector_string_view);
        Lines(&raw mut range_1, string::to_string_view(stderr_text));
        let ___range1 = rt::guard(&raw mut range_1);
        for line in
            rt::values(vector_string_view::begin(&raw mut range_1).__i_, vector_string_view::end(&raw mut range_1).__i_)
        {
            if ParseBacktraceFrame(line, &raw mut module, &raw mut symbol) {
                let mut function = rt::room!(string);
                ShortFunctionName(&raw mut function, &raw const symbol);
                let _function = rt::guard(&raw mut function);
                if IsNoiseFrame(&raw const function, string::to_string_view(&raw const module)) {
                    continue;
                }
                vector_string::__Cr_push_back_string_ref_ccded(ret, &raw const function);
            } else if ParseSanitizerFrame(line, &raw mut symbol) {
                let mut function = rt::room!(string);
                ShortFunctionName(&raw mut function, &raw const symbol);
                let _function_2 = rt::guard(&raw mut function);
                if IsNoiseFrame(&raw const function, string_view { __data_: rt::EMPTY.as_ptr(), __size_: 0 }) {
                    continue;
                }
                vector_string::__Cr_push_back_string_ref_ccded(ret, &raw const function);
            }
        }
    }
    _frames.forget();
}

pub unsafe fn RecursionCycle(ret: *mut vector_string, frames: *const vector_string) {
    let mut counts = rt::room!(map_string_usize);
    map_string_usize::__Cr_ctor_b1dd9(&raw mut counts);
    let _counts = rt::guard(&raw mut counts);
    for frame in
        rt::each(vector_string::__Cr_begin_const_912fb(frames).__i_, vector_string::__Cr_end_const_a4519(frames).__i_)
    {
        let p_1 = map_string_usize::__Cr_op_index_string_ref_8ef5c(&raw mut counts, frame);
        *p_1 = (*p_1).wrapping_add(1);
    }
    let mut cycle = vector_string::__Cr_new_5aa64();
    let _cycle = rt::guard(&raw mut cycle);
    let mut covered: usize = 0;
    let mut begin_2 = map_string_usize::begin(&raw mut counts);
    let end_2 = map_string_usize::end(&raw mut counts);
    while op_ne___map_iterator_4b37_ref(begin_2, end_2) {
        let parts: *const pair_const_string_usize = __map_iterator_4b37::op_deref(&raw const begin_2);
        let function: *const string = get_0_const_string_usize(parts);
        let count: *const usize = get_1_const_string_usize(parts);
        if *count >= kMinRecursionRepeats {
            vector_string::__Cr_push_back_string_ref_ccded(&raw mut cycle, function);
            covered = covered.wrapping_add(*count);
        }
        __map_iterator_4b37::op_inc(&raw mut begin_2);
    }
    // The recursion has to dominate the (length-limited) trace; a function
    // that merely shows up a few times in a long trace is no recursion.
    if vector_string::__Cr_empty_const_18faa(&raw const cycle)
        || covered.wrapping_mul(2) < vector_string::__Cr_size_const_b1cb9(frames)
    {
        *ret = vector_string::__Cr_new_5aa64();
        return;
    }
    if vector_string::__Cr_size_const_b1cb9(&raw const cycle) > kMaxRecursionCycleFunctions {
        vector_string::__Cr_resize_usize_6cdf6(&raw mut cycle, kMaxRecursionCycleFunctions);
    }
    *ret = vector_string::__Cr_new_vector_string_ref_d24a5(&raw mut cycle);
}

impl CrashSignature {
    // static
    pub unsafe fn FromExecution(ret: *mut Self, execution: *const Execution) {
        Self::FromOutput(ret, (*execution).signal, (*execution).exit_code, &raw const (*execution).stderr_output);
    }

    // static
    pub unsafe fn FromOutput(ret: *mut Self, signal: i32, exit_code: i32, stderr_text: *const string) {
        Self::ctor(ret);
        let _signature = rt::guard(ret);
        let mut lines = rt::room!(vector_string_view);
        Lines(&raw mut lines, string::to_string_view(stderr_text));
        let _lines = rt::guard(&raw mut lines);
        let mut text = rt::room!(string);
        string::ctor(&raw mut text);
        let _text = rt::guard(&raw mut text);
        // 1. V8 fatal errors and out-of-memory.
        let mut i: usize = 0;
        while i < vector_string_view::size(&raw const lines) && string::empty(&raw const text) {
            let line = *vector_string_view::op_index(&raw mut lines, i);
            let oom_at: usize = line.find_string_view(*CrashSignature_FromOutput_kOom.p(), 0);
            if oom_at != usize::MAX {
                {
                    rt::temp!(t_2, string);
                    rt::temp!(t_1, string);
                    op_add_i8_char_traits_i8_allocator_i8_3740(t_1.p(), c"oom ".as_ptr(), {
                        Truncated(
                            t_2.p(),
                            Trim(line.__Cr_substr_usize_usize_const_620df(oom_at.wrapping_add(29), usize::MAX)),
                            60,
                        );
                        t_2.live()
                    });
                    string::__Cr_op_assign_string_ref_7549b(&raw mut text, t_1.live())
                };
            } else {
                let js_oom_at: usize = line.find_string_view(*CrashSignature_FromOutput_kJsOom.p(), 0);
                if js_oom_at != usize::MAX {
                    {
                        rt::temp!(t_4, string);
                        rt::temp!(t_3, string);
                        op_add_i8_char_traits_i8_allocator_i8_3740(t_3.p(), c"oom ".as_ptr(), {
                            Truncated(
                                t_4.p(),
                                Trim(line.__Cr_substr_usize_usize_const_620df(js_oom_at.wrapping_add(32), usize::MAX)),
                                60,
                            );
                            t_4.live()
                        });
                        string::__Cr_op_assign_string_ref_7549b(&raw mut text, t_3.live())
                    };
                } else if line.find_string_view(*CrashSignature_FromOutput_kJsInvalidSize.p(), 0) != usize::MAX {
                    string::op_assign_i8_ptr(&raw mut text, c"oom invalid size".as_ptr());
                } else {
                    let csa_at: usize = line.find_string_view(*CrashSignature_FromOutput_kCsaDcheck.p(), 0);
                    if csa_at != usize::MAX {
                        // "abort: CSA_DCHECK failed: MESSAGE [FILE:LINE] [FILE:LINE] ...". The
                        // last location is the generated builtin. Without it, every failed
                        // CSA_DCHECK gets the same signal signature.
                        let rest: string_view =
                            line.__Cr_substr_usize_usize_const_620df(csa_at.wrapping_add(26), usize::MAX);
                        let open: usize = rest.rfind(b'[' as i8, usize::MAX);
                        let close: usize = rest.rfind(b']' as i8, usize::MAX);
                        let mut location = rt::room!(string);
                        string::ctor(&raw mut location);
                        let _location = rt::guard(&raw mut location);
                        if open != usize::MAX && close != usize::MAX && close > open {
                            {
                                rt::temp!(t_5, string);
                                Basename(
                                    t_5.p(),
                                    rest.__Cr_substr_usize_usize_const_620df(
                                        open.wrapping_add(1),
                                        close.wrapping_sub(open).wrapping_sub(1),
                                    ),
                                );
                                string::__Cr_op_assign_string_ref_7549b(&raw mut location, t_5.live())
                            };
                        }
                        let first: usize = rest.__Cr_find_i8_ptr_usize_const_47807(c" [".as_ptr(), 0);
                        {
                            rt::temp!(t_8, string);
                            rt::temp!(t_7, string);
                            rt::temp!(t_9, string);
                            rt::temp!(t_6, string);
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                                t_6.p(),
                                {
                                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                        t_7.p(),
                                        {
                                            op_add_i8_char_traits_i8_allocator_i8(
                                                t_8.p(),
                                                c"csa ".as_ptr(),
                                                &raw const location,
                                            );
                                            t_8.live()
                                        },
                                        c" ".as_ptr(),
                                    );
                                    t_7.live()
                                },
                                {
                                    Truncated(t_9.p(), Trim(rest.__Cr_substr_usize_usize_const_620df(0, first)), 80);
                                    t_9.live()
                                },
                            );
                            string::__Cr_op_assign_string_ref_7549b(&raw mut text, t_6.live())
                        };
                    } else {
                        let fatal_at: usize = line.find_string_view(*CrashSignature_FromOutput_kFatal.p(), 0);
                        if fatal_at != usize::MAX {
                            let rest: string_view =
                                line.__Cr_substr_usize_usize_const_620df(fatal_at.wrapping_add(15), usize::MAX);
                            let comma: usize = rest.__Cr_find_i8_ptr_usize_const_47807(c", line ".as_ptr(), 0);
                            let mut location = rt::room!(string);
                            string::ctor(&raw mut location);
                            let _location_2 = rt::guard(&raw mut location);
                            if comma != usize::MAX {
                                {
                                    rt::temp!(t_12, string);
                                    rt::temp!(t_11, string);
                                    rt::temp!(t_13, string);
                                    rt::temp!(t_10, string);
                                    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                                        t_10.p(),
                                        {
                                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                                t_11.p(),
                                                {
                                                    Basename(
                                                        t_12.p(),
                                                        rest.__Cr_substr_usize_usize_const_620df(0, comma),
                                                    );
                                                    t_12.live()
                                                },
                                                c":".as_ptr(),
                                            );
                                            t_11.live()
                                        },
                                        {
                                            string::ctor_string_view_0(
                                                t_13.p(),
                                                Trim(rest.__Cr_substr_usize_usize_const_620df(
                                                    comma.wrapping_add(7),
                                                    usize::MAX,
                                                )),
                                                rt::zeroed!(allocator_i8),
                                            );
                                            t_13.live()
                                        },
                                    );
                                    string::__Cr_op_assign_string_ref_7549b(&raw mut location, t_10.live())
                                };
                            } else {
                                {
                                    rt::temp!(t_14, string);
                                    string::ctor_string_view_0(t_14.p(), Trim(rest), rt::zeroed!(allocator_i8));
                                    string::__Cr_op_assign_string_ref_7549b(&raw mut location, t_14.live())
                                };
                            }
                            {
                                rt::temp!(t_15, string);
                                op_add_i8_char_traits_i8_allocator_i8(
                                    t_15.p(),
                                    c"fatal ".as_ptr(),
                                    &raw const location,
                                );
                                string::__Cr_op_assign_string_ref_7549b(&raw mut text, t_15.live())
                            };
                            // The check that failed usually follows within a few lines.
                            let mut j: usize = i.wrapping_add(1);
                            while j < vector_string_view::size(&raw const lines) && j < i.wrapping_add(6) {
                                let next = *vector_string_view::op_index(&raw mut lines, j);
                                let at: usize = next.find_string_view(*CrashSignature_FromOutput_kCheck.p(), 0);
                                if at != usize::MAX {
                                    {
                                        rt::temp!(t_17, string);
                                        rt::temp!(t_16, string);
                                        op_add_i8_char_traits_i8_allocator_i8_3740(t_16.p(), c" ".as_ptr(), {
                                            Truncated(
                                                t_17.p(),
                                                Trim(next.__Cr_substr_usize_usize_const_620df(
                                                    at.wrapping_add(13),
                                                    usize::MAX,
                                                )),
                                                80,
                                            );
                                            t_17.live()
                                        });
                                        string::op_add_assign_string_ref(&raw mut text, t_16.live())
                                    };
                                    break;
                                }
                                if next.__Cr_find_i8_ptr_usize_const_47807(c"Sandbox violation".as_ptr(), 0)
                                    != usize::MAX
                                    || next.__Cr_find_i8_ptr_usize_const_47807(c"sandbox violation".as_ptr(), 0)
                                        != usize::MAX
                                {
                                    string::op_add_assign_i8_ptr(&raw mut text, c" sandbox violation".as_ptr());
                                    break;
                                }
                                j = j.wrapping_add(1);
                            }
                        }
                    }
                }
            }
            i = i.wrapping_add(1);
        }
        // 2. Sanitizer reports.
        if string::empty(&raw const text) {
            for line in
                rt::values(vector_string_view::begin(&raw mut lines).__i_, vector_string_view::end(&raw mut lines).__i_)
            {
                let pos: usize = line.__Cr_find_i8_ptr_usize_const_47807(c"ERROR: ".as_ptr(), 0);
                if pos == usize::MAX {
                    continue;
                }
                let rest: string_view = line.__Cr_substr_usize_usize_const_620df(pos.wrapping_add(7), usize::MAX);
                let colon: usize = rest.__Cr_find_i8_ptr_usize_const_47807(c": ".as_ptr(), 0);
                if colon == usize::MAX {
                    continue;
                }
                let tool: string_view = rest.__Cr_substr_usize_usize_const_620df(0, colon);
                if tool.__Cr_find_i8_ptr_usize_const_47807(c"Sanitizer".as_ptr(), 0) == usize::MAX {
                    continue;
                }
                let mut kind: string_view = rest.__Cr_substr_usize_usize_const_620df(colon.wrapping_add(2), usize::MAX);
                let space: usize = kind.find(b' ' as i8, 0);
                if space != usize::MAX {
                    kind = kind.__Cr_substr_usize_usize_const_620df(0, space);
                }
                {
                    rt::temp!(t_19, string);
                    rt::temp!(t_18, string);
                    op_add_i8_char_traits_i8_allocator_i8_3740(t_18.p(), c"asan ".as_ptr(), {
                        string::ctor_string_view_0(t_19.p(), kind, rt::zeroed!(allocator_i8));
                        t_19.live()
                    });
                    string::__Cr_op_assign_string_ref_7549b(&raw mut text, t_18.live())
                };
                let mut frames = rt::room!(vector_string);
                CrashFrames(&raw mut frames, stderr_text);
                let _frames = rt::guard(&raw mut frames);
                if !vector_string::__Cr_empty_const_18faa(&raw const frames) {
                    {
                        rt::temp!(t_20, string);
                        op_add_i8_char_traits_i8_allocator_i8(
                            t_20.p(),
                            c" ".as_ptr(),
                            vector_string::__Cr_op_index_usize_63c67(&raw mut frames, 0),
                        );
                        string::op_add_assign_string_ref(&raw mut text, t_20.live())
                    };
                }
                break;
            }
        }
        // 3. Signals with a stack trace.
        if string::empty(&raw const text) {
            let mut head = rt::room!(string);
            StringPrintf(&raw mut head, c"sig%d".as_ptr(), rt::va!(signal));
            let _head = rt::guard(&raw mut head);
            for line in
                rt::values(vector_string_view::begin(&raw mut lines).__i_, vector_string_view::end(&raw mut lines).__i_)
            {
                let pos: usize = line.find_string_view(*CrashSignature_FromOutput_kSignal.p(), 0);
                if pos == usize::MAX {
                    continue;
                }
                let rest: string_view = line.__Cr_substr_usize_usize_const_620df(pos.wrapping_add(16), usize::MAX);
                // "11 SEGV_MAPERR 000000000000" -> "sig11 SEGV_MAPERR" (the address is
                // not part of the signature).
                let space: usize = rest.find(b' ' as i8, 0);
                if space != usize::MAX {
                    let mut code: string_view =
                        rest.__Cr_substr_usize_usize_const_620df(space.wrapping_add(1), usize::MAX);
                    let end: usize = code.find(b' ' as i8, 0);
                    if end != usize::MAX {
                        code = code.__Cr_substr_usize_usize_const_620df(0, end);
                    }
                    {
                        rt::temp!(t_22, string);
                        rt::temp!(t_21, string);
                        op_add_i8_char_traits_i8_allocator_i8_3740(t_21.p(), c" ".as_ptr(), {
                            string::ctor_string_view_0(t_22.p(), code, rt::zeroed!(allocator_i8));
                            t_22.live()
                        });
                        string::op_add_assign_string_ref(&raw mut head, t_21.live())
                    };
                }
                break;
            }
            let mut frames = rt::room!(vector_string);
            CrashFrames(&raw mut frames, stderr_text);
            let _frames_2 = rt::guard(&raw mut frames);
            string::__Cr_op_assign_string_ref_d0e05(&raw mut text, &raw const head);
            let mut cycle = rt::room!(vector_string);
            RecursionCycle(&raw mut cycle, &raw const frames);
            let _cycle = rt::guard(&raw mut cycle);
            if !vector_string::__Cr_empty_const_18faa(&raw const cycle) {
                string::op_add_assign_i8_ptr(&raw mut text, c" stack-overflow".as_ptr());
                let mut i: usize = 0;
                while i < vector_string::__Cr_size_const_b1cb9(&raw const cycle) {
                    {
                        rt::temp!(t_23, string);
                        op_add_i8_char_traits_i8_allocator_i8(
                            t_23.p(),
                            if i == 0 { c" ".as_ptr() } else { c" | ".as_ptr() },
                            vector_string::__Cr_op_index_usize_63c67(&raw mut cycle, i),
                        );
                        string::op_add_assign_string_ref(&raw mut text, t_23.live())
                    };
                    i = i.wrapping_add(1);
                }
            }
            let mut i: usize = 0;
            while vector_string::__Cr_empty_const_18faa(&raw const cycle)
                && i < vector_string::__Cr_size_const_b1cb9(&raw const frames)
                && i < 3
            {
                {
                    rt::temp!(t_24, string);
                    op_add_i8_char_traits_i8_allocator_i8(
                        t_24.p(),
                        if i == 0 { c" ".as_ptr() } else { c" < ".as_ptr() },
                        vector_string::__Cr_op_index_usize_63c67(&raw mut frames, i),
                    );
                    string::op_add_assign_string_ref(&raw mut text, t_24.live())
                };
                i = i.wrapping_add(1);
            }
            if signal == 0 && vector_string::__Cr_empty_const_18faa(&raw const frames) {
                {
                    rt::temp!(t_25, string);
                    StringPrintf(t_25.p(), c"exit%d".as_ptr(), rt::va!(exit_code));
                    string::__Cr_op_assign_string_ref_7549b(&raw mut text, t_25.live())
                };
            }
        }
        string::__Cr_op_assign_string_ref_d0e05(&raw mut (*ret).text, &raw const text);
        (*ret).hash = Fnv1a(string::to_string_view(&raw const text));
        _signature.forget();
    }
}

pub static CrashSignature_FromOutput_kFatal: rt::Const<string_view> =
    rt::Const::new(string_view { __data_: c"Fatal error in ".as_ptr(), __size_: 15 });

pub static CrashSignature_FromOutput_kOom: rt::Const<string_view> =
    rt::Const::new(string_view { __data_: c"Fatal process out of memory: ".as_ptr(), __size_: 29 });

pub static CrashSignature_FromOutput_kJsOom: rt::Const<string_view> =
    rt::Const::new(string_view { __data_: c"Fatal JavaScript out of memory: ".as_ptr(), __size_: 32 });

pub static CrashSignature_FromOutput_kJsInvalidSize: rt::Const<string_view> =
    rt::Const::new(string_view { __data_: c"Fatal JavaScript invalid size error".as_ptr(), __size_: 35 });

pub static CrashSignature_FromOutput_kCsaDcheck: rt::Const<string_view> =
    rt::Const::new(string_view { __data_: c"abort: CSA_DCHECK failed: ".as_ptr(), __size_: 26 });

pub static CrashSignature_FromOutput_kCheck: rt::Const<string_view> =
    rt::Const::new(string_view { __data_: c"heck failed: ".as_ptr(), __size_: 13 });

pub static CrashSignature_FromOutput_kSignal: rt::Const<string_view> =
    rt::Const::new(string_view { __data_: c"Received signal ".as_ptr(), __size_: 16 });

pub unsafe fn MakeReprlBundle(header: *const string, scripts: *const vector_string, bundle: *mut string) -> bool {
    if string::find_i8_ptr_usize_const(header, kBundleMarkerPrefix.p() as *const i8, 0) != usize::MAX {
        return false;
    }
    // d8 accepts only white space and comments before the first marker.
    let mut start: usize = 0;
    while start < string::size(header) {
        let mut end = string::find(header, b'\n' as i8, start);
        if end == usize::MAX {
            end = string::size(header);
        }
        if end > start && string::compare_usize_usize_i8_ptr_const(header, start, 2, c"//".as_ptr()) != 0 {
            return false;
        }
        start = end.wrapping_add(1);
    }
    for script in
        rt::each(vector_string::__Cr_begin_const_912fb(scripts).__i_, vector_string::__Cr_end_const_a4519(scripts).__i_)
    {
        if string::find_i8_ptr_usize_const(script, kBundleMarkerPrefix.p() as *const i8, 0) != usize::MAX {
            return false;
        }
    }
    string::assign_string_ref(bundle, header);
    if !string::empty(bundle) && *string::back(bundle) as u8 != b'\n' {
        string::push_back(bundle, b'\n' as i8);
    }
    for script in
        rt::each(vector_string::__Cr_begin_const_912fb(scripts).__i_, vector_string::__Cr_end_const_a4519(scripts).__i_)
    {
        string::append_string_ref(
            string::append(string::append(bundle, kBundleScriptMarker.p() as *const i8), c"\n".as_ptr()),
            script,
        );
        if string::empty(script) || *string::back_const(script) as u8 != b'\n' {
            string::push_back(bundle, b'\n' as i8);
        }
    }
    true
}

// A stable summary of a crash, derived from what the target printed. Two
// crashes with the same signature are the same bug for the purpose of
// deduplication (the saved-crash budget, the per-signature statistics and
// the minimizer's oracle, which must not wander off into a different bug).
//
// Recognized formats (in this order):
//  - V8 fatal errors:  "# Fatal error in ../../src/foo.cc, line 123" plus
//    the following "Check failed: ..." / "Debug check failed: ..." line, if
//    any. Signature: "fatal foo.cc:123 <check>".
//  - Sanitizer reports: "ERROR: AddressSanitizer: heap-use-after-free ..."
//    plus the function of the first frame. Signature: "asan <kind> <fn>".
//  - Signals: "Received signal 11 SEGV_MAPERR ..." plus the first three
//    frames of the C stack trace that name a function (frames without a
//    symbol, the stack-trace machinery itself and libc are skipped).
//    Signature: "sig11 SEGV_MAPERR fn1 < fn2 < fn3".
//    A stack overflow faults wherever the stack runs out, so its first
//    frames differ from crash to crash; when the trace is dominated by
//    functions that repeat (see RecursionCycle), those name the crash
//    instead: "sig11 SEGV_MAPERR stack-overflow fnA | fnB | fnC".
//  - Anything else: "sig<N>" (or "exit<code>") alone.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CrashSignature {
    pub text: string,
    pub hash: usize,
}

impl rt::Destroy for CrashSignature {
    #[inline(always)]
    unsafe fn destroy(this: *mut CrashSignature) { CrashSignature::dtor(this) }
}

impl CrashSignature {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        string::ctor(&raw mut (*this).text);
        (*this).hash = 0;
    }

    #[inline]
    pub unsafe fn redline_op_assign_CrashSignature_ref_f3b61(this: *mut Self, p1: *const Self) -> *mut Self {
        string::__Cr_op_assign_string_ref_d0e05(&raw mut (*this).text, &raw const (*p1).text);
        (*this).hash = (*p1).hash;
        this
    }

    #[inline]
    pub unsafe fn redline_op_assign_CrashSignature_ref_144c6(this: *mut Self, p1: *mut Self) -> *mut Self {
        string::__Cr_op_assign_string_ref_7549b(&raw mut (*this).text, &raw mut (*p1).text);
        (*this).hash = (*p1).hash;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { string::dtor(&raw mut (*this).text); }

    #[inline]
    pub unsafe fn op_eq(this: *const Self, other: *const Self) -> bool { (*this).hash == (*other).hash }

    #[inline]
    pub unsafe fn op_ne(this: *const Self, other: *const Self) -> bool { (*this).hash != (*other).hash }
}

// A function counts as part of a recursion when it appears at least this
// many times among the frames of one trace.
pub const kMinRecursionRepeats: usize = 8;

pub const kMaxRecursionCycleFunctions: usize = 4;

// The marker prefix of the parts of a d8 bundle. d8 splits a bundle at each
// occurrence of this prefix.
pub static kBundleMarkerPrefix: rt::Const<[i8; 14]> = rt::Const::new(rt::chars(b"// JS_BUNDLE_"));

// The marker of a script part of a d8 bundle.
pub static kBundleScriptMarker: rt::Const<[i8; 20]> = rt::Const::new(rt::chars(b"// JS_BUNDLE_SCRIPT"));
