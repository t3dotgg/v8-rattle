// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/engine/crash.cc, experimental/redline/engine/crash.h

use crate::experimental::redline::base::log::StringPrintf;
use crate::experimental::redline::exec::execution::Execution;
use crate::imports::__cxa_demangle;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__tree::{__Cr___tree_node_c55ed, __tree_iterator_846b};
use crate::lib::__utility::pair::{__Cr_get_T_604_94f2d, __Cr_get_T_604_b0417, pair_const_string_usize};
use crate::lib::__vector::vector::{vector_string, vector_string_view};
use crate::lib::ctype::isspace;
use crate::lib::map::{__Cr_op_ne_T_T_c0603, __map_iterator, map_string_usize};
use crate::lib::string::{
    basic_string, op_add_i8_char_traits_i8_allocator_i8, op_add_i8_char_traits_i8_allocator_i8_3740,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734,
};
use crate::lib::string_view::basic_string_view;
use crate::opaque::__value_type_string_usize;

pub unsafe fn Fnv1a(text: basic_string_view<i8, char_traits_i8>) -> usize {
    let mut hash: usize = 0xcbf29ce484222325;
    for ch in rt::values(text.begin().__i_, text.end().__i_) {
        let c = ch as u8;
        hash ^= c as usize;
        hash = hash.wrapping_mul(0x100000001b3);
    }
    hash
}

pub unsafe fn Trim(mut s: basic_string_view<i8, char_traits_i8>) -> basic_string_view<i8, char_traits_i8> {
    while !s.empty() && isspace(*s.front() as u8 as i32) != 0 {
        basic_string_view::<i8, char_traits_i8>::remove_prefix(&raw mut s, 1);
    }
    while !s.empty() && isspace(*s.back() as u8 as i32) != 0 {
        basic_string_view::<i8, char_traits_i8>::remove_suffix(&raw mut s, 1);
    }
    s
}

pub unsafe fn Lines(ret: *mut vector_string_view, text: basic_string_view<i8, char_traits_i8>) {
    *ret = vector_string_view::new();
    let _lines = rt::guard(ret);
    let mut start: usize = 0;
    while start < text.size() {
        let mut nl = text.find(b'\n' as i8, start);
        if nl == usize::MAX {
            nl = text.size();
        }
        vector_string_view::__Cr_push_back_T_780bf(
            ret,
            Trim(text.__Cr_substr_usize_usize_const_620df(start, nl.wrapping_sub(start))),
        );
        start = nl.wrapping_add(1);
    }
    core::mem::forget(_lines);
}

pub unsafe fn Basename(ret: *mut basic_string<i8>, path: basic_string_view<i8, char_traits_i8>) {
    let slash = path.find_last_of(b'/' as i8, usize::MAX);
    <basic_string<i8>>::ctor_string_view_0(
        ret,
        if slash == usize::MAX {
            path
        } else {
            path.__Cr_substr_usize_usize_const_620df(slash.wrapping_add(1), usize::MAX)
        },
        rt::zeroed!(allocator<i8>),
    );
}

pub unsafe fn Truncated(ret: *mut basic_string<i8>, text: basic_string_view<i8, char_traits_i8>, limit: usize) {
    if text.size() <= limit {
        <basic_string<i8>>::ctor_string_view_0(ret, text, rt::zeroed!(allocator<i8>));
        return;
    }
    {
        rt::temp!(t_1, basic_string<i8>);
        <basic_string<i8>>::ctor_string_view_0(
            t_1.p(),
            text.__Cr_substr_usize_usize_const_620df(0, limit),
            rt::zeroed!(allocator<i8>),
        );
        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(ret, t_1.live(), c"...".as_ptr());
    }
}

/// Frames of the crash machinery itself, libc and the sanitizer runtime are
/// not part of the signature.
pub unsafe fn IsNoiseFrame(function: *const basic_string<i8>, module: basic_string_view<i8, char_traits_i8>) -> bool {
    if <basic_string<i8>>::__Cr_empty_const_672c8(function) {
        return true;
    }
    if module.__Cr_find_i8_ptr_usize_const_47807(c"libc.so".as_ptr(), 0) != usize::MAX
        || module.__Cr_find_i8_ptr_usize_const_47807(c"libpthread".as_ptr(), 0) != usize::MAX
        || module.__Cr_find_i8_ptr_usize_const_47807(c"ld-linux".as_ptr(), 0) != usize::MAX
    {
        return true;
    }
    for prefix in rt::values_in(IsNoiseFrame_kPrefixes.p()) {
        if <basic_string<i8>>::compare_usize_usize_i8_ptr_const(function, 0, rt::strlen(prefix), prefix) == 0 {
            return true;
        }
    }
    // The DCHECK/CHECK failure helpers between V8_Fatal and the real frame.
    if <basic_string<i8>>::starts_with(function, c"v8::base::CheckFailed".as_ptr())
        || <basic_string<i8>>::starts_with(function, c"v8::base::internal::PrintCheckOperand".as_ptr())
        || <basic_string<i8>>::starts_with(function, c"v8::base::internal::MakeCheckOpString".as_ptr())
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

/// Parses one line of a glibc/V8 backtrace:
/// "<module>(<symbol>+0x<off>)[0x<addr>]" or "<module>(<symbol>+0x<off>)
/// [0x<addr>]". Returns false if the line is not a frame. `symbol` may be empty
/// (no symbol for that address).
pub unsafe fn ParseBacktraceFrame(
    line: basic_string_view<i8, char_traits_i8>,
    module: *mut basic_string<i8>,
    symbol: *mut basic_string<i8>,
) -> bool {
    let open = line.find(b'(' as i8, 0);
    if open == usize::MAX {
        return false;
    }
    let bracket = line.rfind(b'[' as i8, usize::MAX);
    if bracket == usize::MAX || bracket < open {
        return false;
    }
    let close = line.rfind(b')' as i8, bracket);
    if close == usize::MAX || close < open {
        return false;
    }
    let inner =
        line.__Cr_substr_usize_usize_const_620df(open.wrapping_add(1), close.wrapping_sub(open).wrapping_sub(1));
    let plus = inner.__Cr_rfind_i8_ptr_usize_const_7158e(c"+0x".as_ptr(), usize::MAX);
    if plus == usize::MAX {
        return false;
    }
    {
        rt::temp!(t_1, basic_string<i8>);
        <basic_string<i8>>::ctor_string_view_0(
            t_1.p(),
            line.__Cr_substr_usize_usize_const_620df(0, open),
            rt::zeroed!(allocator<i8>),
        );
        <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(module, t_1.live());
    }
    {
        rt::temp!(t_2, basic_string<i8>);
        <basic_string<i8>>::ctor_string_view_0(
            t_2.p(),
            inner.__Cr_substr_usize_usize_const_620df(0, plus),
            rt::zeroed!(allocator<i8>),
        );
        <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(symbol, t_2.live());
    }
    true
}

/// Parses a sanitizer frame: "#3 0x7f... in v8::internal::Foo(...)
/// file.cc:12:3".
pub unsafe fn ParseSanitizerFrame(line: basic_string_view<i8, char_traits_i8>, symbol: *mut basic_string<i8>) -> bool {
    if line.empty() || *line.op_index(0) as u8 != b'#' {
        return false;
    }
    let in_ = line.__Cr_find_i8_ptr_usize_const_47807(c" in ".as_ptr(), 0);
    if in_ == usize::MAX {
        return false;
    }
    let rest = line.__Cr_substr_usize_usize_const_620df(in_.wrapping_add(4), usize::MAX);
    // The function name ends at the parameter list or at the file position.
    let mut end: usize = 0;
    let mut depth: i32 = 0;
    while end < rest.size() {
        let c = *rest.op_index(end);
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
        rt::temp!(t_1, basic_string<i8>);
        <basic_string<i8>>::ctor_string_view_0(
            t_1.p(),
            rest.__Cr_substr_usize_usize_const_620df(0, end),
            rt::zeroed!(allocator<i8>),
        );
        <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(symbol, t_1.live());
    }
    !<basic_string<i8>>::__Cr_empty_const_672c8(symbol)
}

/// Demangles an Itanium C++ symbol and strips the parameter list, so that
/// "_ZN2v88internal6Parser17GetBigIntAsSymbolEv" becomes
/// "v8::internal::Parser::GetBigIntAsSymbol". Non-mangled input is returned
/// unchanged (minus a parameter list, if it has one).
pub unsafe fn ShortFunctionName(ret: *mut basic_string<i8>, symbol: *const basic_string<i8>) {
    <basic_string<i8>>::__Cr_ctor_string_ref_366d5(ret, symbol);
    let _name = rt::guard(ret);
    if <basic_string<i8>>::starts_with(ret, c"_Z".as_ptr()) {
        let mut status: i32 = 0;
        let demangled = __cxa_demangle(
            <basic_string<i8>>::__Cr_c_str_const_e0295(ret),
            std::ptr::null_mut::<i8>(),
            std::ptr::null_mut::<usize>(),
            &raw mut status,
        );
        if status == 0 && !demangled.is_null() {
            <basic_string<i8>>::op_assign_i8_ptr(ret, demangled);
        }
        rt::free(demangled as *mut rt::c_void);
    }
    // Strip the parameter list (and anything after it), but keep "operator()".
    let mut paren = <basic_string<i8>>::find(ret, b'(' as i8, 0);
    if paren != usize::MAX {
        if <basic_string<i8>>::compare_usize_usize_i8_ptr_const(ret, paren, 10, c"(anonymous".as_ptr()) == 0 {
            let next = <basic_string<i8>>::find(ret, b'(' as i8, paren.wrapping_add(1));
            paren = next;
        } else if paren >= 8
            && <basic_string<i8>>::compare_usize_usize_i8_ptr_const(ret, paren.wrapping_sub(8), 8, c"operator".as_ptr())
                == 0
        {
            let next = <basic_string<i8>>::find(ret, b'(' as i8, paren.wrapping_add(2));
            paren = next;
        }
        if paren != usize::MAX {
            <basic_string<i8>>::erase_usize(ret, paren, usize::MAX);
        }
    }
    // Drop a leading return type ("void v8::internal::Foo<int>" ->
    // "v8::internal::Foo<int>"): the last space outside of template arguments
    // separates the two, except for "operator new"/"operator delete".
    let mut depth: i32 = 0;
    let mut last_space: usize = usize::MAX;
    for i in 0..<basic_string<i8>>::__Cr_size_const_a6eef(ret) {
        if *<basic_string<i8>>::__Cr_op_index_usize_7901d(ret, i) as u8 == b'<' {
            depth = depth.wrapping_add(1);
        }
        if *<basic_string<i8>>::__Cr_op_index_usize_7901d(ret, i) as u8 == b'>' {
            depth = depth.wrapping_sub(1);
        }
        if *<basic_string<i8>>::__Cr_op_index_usize_7901d(ret, i) as u8 == b' ' && depth == 0 {
            last_space = i;
        }
    }
    if last_space != usize::MAX
        && <basic_string<i8>>::find_i8_ptr_usize_const(ret, c"operator ".as_ptr(), 0) == usize::MAX
    {
        <basic_string<i8>>::erase_usize(ret, 0, last_space.wrapping_add(1));
    }
    core::mem::forget(_name);
}

/// The frames of a V8 "==== C stack trace ====" block (or a sanitizer stack)
/// that name a function, innermost first, already shortened.
pub unsafe fn CrashFrames(ret: *mut vector_string, stderr_text: *const basic_string<i8>) {
    *ret = vector_string::new();
    let _frames = rt::guard(ret);
    rt::local!(module, basic_string<i8>);
    <basic_string<i8>>::ctor(module);
    let _module = rt::guard(module);
    rt::local!(symbol, basic_string<i8>);
    <basic_string<i8>>::ctor(symbol);
    let _symbol = rt::guard(symbol);
    {
        rt::local!(range_1, vector_string_view);
        Lines(range_1, <basic_string<i8>>::to_string_view(stderr_text));
        let _range_1 = rt::guard(range_1);
        for line in rt::values(vector_string_view::begin(range_1).__i_, vector_string_view::end(range_1).__i_) {
            if ParseBacktraceFrame(line, module, symbol) {
                rt::local!(function, basic_string<i8>);
                ShortFunctionName(function, symbol);
                let _function = rt::guard(function);
                if IsNoiseFrame(function, <basic_string<i8>>::to_string_view(module)) {
                    continue;
                }
                vector_string::__Cr_push_back_string_ref_ccded(ret, function);
            } else if ParseSanitizerFrame(line, symbol) {
                rt::local!(function, basic_string<i8>);
                ShortFunctionName(function, symbol);
                let _function_2 = rt::guard(function);
                if IsNoiseFrame(
                    function,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: rt::EMPTY.as_ptr(),
                        __size_: 0,
                        _of: std::marker::PhantomData,
                    },
                ) {
                    continue;
                }
                vector_string::__Cr_push_back_string_ref_ccded(ret, function);
            }
        }
    }
    core::mem::forget(_frames);
}

/// The functions of a recursion that fills the trace: those appearing at least
/// kMinRecursionRepeats times, sorted by name (so the result does not depend
/// on where the stack ran out), at most kMaxRecursionCycleFunctions of them.
/// Empty unless they make up at least half of the frames.
pub unsafe fn RecursionCycle(ret: *mut vector_string, frames: *const vector_string) {
    rt::local!(counts, map_string_usize);
    map_string_usize::ctor(counts);
    let _counts = rt::guard(counts);
    for frame in rt::each(vector_string::begin_const(frames).__i_, vector_string::end_const(frames).__i_) {
        let p_1 = map_string_usize::__Cr_op_index_string_ref_8ef5c(counts, frame);
        *p_1 = (*p_1).wrapping_add(1);
    }
    let mut cycle = vector_string::new();
    let _cycle = rt::guard(&raw mut cycle);
    let mut covered: usize = 0;
    // sorted by name
    let mut begin_2 =
        map_string_usize::begin::<__Cr___tree_node_c55ed<__value_type_string_usize, pair_const_string_usize>>(counts);
    let end_2 =
        map_string_usize::end::<__Cr___tree_node_c55ed<__value_type_string_usize, pair_const_string_usize>>(counts);
    while __Cr_op_ne_T_T_c0603::<
        basic_string<i8>,
        usize,
        __Cr___tree_node_c55ed<__value_type_string_usize, pair_const_string_usize>,
    >(begin_2, end_2)
    {
        let parts = __map_iterator::<__tree_iterator_846b>::__Cr_op_deref_const_c8ca7(&raw const begin_2)
            as *const pair_const_string_usize;
        let function = __Cr_get_T_604_b0417::<basic_string<i8>, usize>(parts);
        let count = __Cr_get_T_604_94f2d::<basic_string<i8>, usize>(parts);
        if *count >= kMinRecursionRepeats {
            vector_string::__Cr_push_back_string_ref_ccded(&raw mut cycle, function);
            covered = covered.wrapping_add(*count);
        }
        __map_iterator::<__tree_iterator_846b>::op_inc(&raw mut begin_2);
    }
    // The recursion has to dominate the (length-limited) trace; a function
    // that merely shows up a few times in a long trace is no recursion.
    if vector_string::empty(&raw const cycle) || covered.wrapping_mul(2) < vector_string::size(frames) {
        *ret = vector_string::new();
        return;
    }
    if vector_string::size(&raw const cycle) > kMaxRecursionCycleFunctions {
        vector_string::__Cr_resize_usize_6cdf6(&raw mut cycle, kMaxRecursionCycleFunctions);
    }
    *ret = vector_string::__Cr_new_T_8c437(&raw mut cycle);
}

impl CrashSignature {
    pub unsafe fn FromExecution(ret: *mut Self, execution: *const Execution) {
        Self::FromOutput(ret, (*execution).signal, (*execution).exit_code, &raw const (*execution).stderr_output);
    }

    /// Also exposed for tests: builds the signature from the raw stderr text.
    pub unsafe fn FromOutput(ret: *mut Self, signal: i32, exit_code: i32, stderr_text: *const basic_string<i8>) {
        Self::ctor(ret);
        let _signature = rt::guard(ret);
        rt::local!(lines, vector_string_view);
        Lines(lines, <basic_string<i8>>::to_string_view(stderr_text));
        let _lines = rt::guard(lines);
        rt::local!(text, basic_string<i8>);
        <basic_string<i8>>::ctor(text);
        let _text = rt::guard(text);
        // 1. V8 fatal errors and out-of-memory.
        let mut i: usize = 0;
        while i < vector_string_view::size(lines) && <basic_string<i8>>::__Cr_empty_const_672c8(text) {
            let line = *vector_string_view::op_index(lines, i);
            let oom_at = line.find_string_view(*CrashSignature_FromOutput_kOom.p(), 0);
            if oom_at != usize::MAX {
                {
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_1, basic_string<i8>);
                    op_add_i8_char_traits_i8_allocator_i8_3740(t_1.p(), c"oom ".as_ptr(), {
                        Truncated(
                            t_2.p(),
                            Trim(line.__Cr_substr_usize_usize_const_620df(oom_at.wrapping_add(29), usize::MAX)),
                            60,
                        );
                        t_2.live()
                    });
                    <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(text, t_1.live());
                }
            } else {
                let js_oom_at = line.find_string_view(*CrashSignature_FromOutput_kJsOom.p(), 0);
                if js_oom_at != usize::MAX {
                    {
                        rt::temp!(t_4, basic_string<i8>);
                        rt::temp!(t_3, basic_string<i8>);
                        op_add_i8_char_traits_i8_allocator_i8_3740(t_3.p(), c"oom ".as_ptr(), {
                            Truncated(
                                t_4.p(),
                                Trim(line.__Cr_substr_usize_usize_const_620df(js_oom_at.wrapping_add(32), usize::MAX)),
                                60,
                            );
                            t_4.live()
                        });
                        <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(text, t_3.live());
                    }
                } else if line.find_string_view(*CrashSignature_FromOutput_kJsInvalidSize.p(), 0) != usize::MAX {
                    <basic_string<i8>>::op_assign_i8_ptr(text, c"oom invalid size".as_ptr());
                } else {
                    let csa_at = line.find_string_view(*CrashSignature_FromOutput_kCsaDcheck.p(), 0);
                    if csa_at != usize::MAX {
                        // "abort: CSA_DCHECK failed: MESSAGE [FILE:LINE] [FILE:LINE] ...". The
                        // last location is the generated builtin. Without it, every failed
                        // CSA_DCHECK gets the same signal signature.
                        let rest = line.__Cr_substr_usize_usize_const_620df(csa_at.wrapping_add(26), usize::MAX);
                        let open = rest.rfind(b'[' as i8, usize::MAX);
                        let close = rest.rfind(b']' as i8, usize::MAX);
                        rt::local!(location, basic_string<i8>);
                        <basic_string<i8>>::ctor(location);
                        let _location = rt::guard(location);
                        if open != usize::MAX && close != usize::MAX && close > open {
                            {
                                rt::temp!(t_5, basic_string<i8>);
                                Basename(
                                    t_5.p(),
                                    rest.__Cr_substr_usize_usize_const_620df(
                                        open.wrapping_add(1),
                                        close.wrapping_sub(open).wrapping_sub(1),
                                    ),
                                );
                                <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(location, t_5.live());
                            }
                        }
                        let first = rest.__Cr_find_i8_ptr_usize_const_47807(c" [".as_ptr(), 0);
                        {
                            rt::temp!(t_8, basic_string<i8>);
                            rt::temp!(t_7, basic_string<i8>);
                            rt::temp!(t_9, basic_string<i8>);
                            rt::temp!(t_6, basic_string<i8>);
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                                t_6.p(),
                                {
                                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                        t_7.p(),
                                        {
                                            op_add_i8_char_traits_i8_allocator_i8(t_8.p(), c"csa ".as_ptr(), location);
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
                            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(text, t_6.live());
                        }
                    } else {
                        let fatal_at = line.find_string_view(*CrashSignature_FromOutput_kFatal.p(), 0);
                        if fatal_at != usize::MAX {
                            let rest = line.__Cr_substr_usize_usize_const_620df(fatal_at.wrapping_add(15), usize::MAX);
                            let comma = rest.__Cr_find_i8_ptr_usize_const_47807(c", line ".as_ptr(), 0);
                            rt::local!(location, basic_string<i8>);
                            <basic_string<i8>>::ctor(location);
                            let _location_2 = rt::guard(location);
                            if comma != usize::MAX {
                                {
                                    rt::temp!(t_12, basic_string<i8>);
                                    rt::temp!(t_11, basic_string<i8>);
                                    rt::temp!(t_13, basic_string<i8>);
                                    rt::temp!(t_10, basic_string<i8>);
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
                                            <basic_string<i8>>::ctor_string_view_0(
                                                t_13.p(),
                                                Trim(rest.__Cr_substr_usize_usize_const_620df(
                                                    comma.wrapping_add(7),
                                                    usize::MAX,
                                                )),
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t_13.live()
                                        },
                                    );
                                    <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(location, t_10.live());
                                }
                            } else {
                                {
                                    rt::temp!(t_14, basic_string<i8>);
                                    <basic_string<i8>>::ctor_string_view_0(
                                        t_14.p(),
                                        Trim(rest),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                    <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(location, t_14.live());
                                }
                            }
                            {
                                rt::temp!(t_15, basic_string<i8>);
                                op_add_i8_char_traits_i8_allocator_i8(t_15.p(), c"fatal ".as_ptr(), location);
                                <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(text, t_15.live());
                            }
                            // The check that failed usually follows within a few lines.
                            let mut j = i.wrapping_add(1);
                            while j < vector_string_view::size(lines) && j < i.wrapping_add(6) {
                                let next = *vector_string_view::op_index(lines, j);
                                let at = next.find_string_view(*CrashSignature_FromOutput_kCheck.p(), 0);
                                if at != usize::MAX {
                                    {
                                        rt::temp!(t_17, basic_string<i8>);
                                        rt::temp!(t_16, basic_string<i8>);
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
                                        <basic_string<i8>>::op_add_assign_string_ref(text, t_16.live());
                                    }
                                    break;
                                }
                                if next.__Cr_find_i8_ptr_usize_const_47807(c"Sandbox violation".as_ptr(), 0)
                                    != usize::MAX
                                    || next.__Cr_find_i8_ptr_usize_const_47807(c"sandbox violation".as_ptr(), 0)
                                        != usize::MAX
                                {
                                    <basic_string<i8>>::op_add_assign_i8_ptr(text, c" sandbox violation".as_ptr());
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
        if <basic_string<i8>>::__Cr_empty_const_672c8(text) {
            for line in rt::values(vector_string_view::begin(lines).__i_, vector_string_view::end(lines).__i_) {
                let pos = line.__Cr_find_i8_ptr_usize_const_47807(c"ERROR: ".as_ptr(), 0);
                if pos == usize::MAX {
                    continue;
                }
                let rest = line.__Cr_substr_usize_usize_const_620df(pos.wrapping_add(7), usize::MAX);
                let colon = rest.__Cr_find_i8_ptr_usize_const_47807(c": ".as_ptr(), 0);
                if colon == usize::MAX {
                    continue;
                }
                let tool = rest.__Cr_substr_usize_usize_const_620df(0, colon);
                if tool.__Cr_find_i8_ptr_usize_const_47807(c"Sanitizer".as_ptr(), 0) == usize::MAX {
                    continue;
                }
                let mut kind = rest.__Cr_substr_usize_usize_const_620df(colon.wrapping_add(2), usize::MAX);
                let space = kind.find(b' ' as i8, 0);
                if space != usize::MAX {
                    kind = kind.__Cr_substr_usize_usize_const_620df(0, space);
                }
                {
                    rt::temp!(t_19, basic_string<i8>);
                    rt::temp!(t_18, basic_string<i8>);
                    op_add_i8_char_traits_i8_allocator_i8_3740(t_18.p(), c"asan ".as_ptr(), {
                        <basic_string<i8>>::ctor_string_view_0(t_19.p(), kind, rt::zeroed!(allocator<i8>));
                        t_19.live()
                    });
                    <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(text, t_18.live());
                }
                rt::local!(frames, vector_string);
                CrashFrames(frames, stderr_text);
                let _frames = rt::guard(frames);
                if !vector_string::empty(frames) {
                    {
                        rt::temp!(t_20, basic_string<i8>);
                        op_add_i8_char_traits_i8_allocator_i8(
                            t_20.p(),
                            c" ".as_ptr(),
                            vector_string::op_index(frames, 0),
                        );
                        <basic_string<i8>>::op_add_assign_string_ref(text, t_20.live());
                    }
                }
                break;
            }
        }
        // 3. Signals with a stack trace.
        if <basic_string<i8>>::__Cr_empty_const_672c8(text) {
            rt::local!(head, basic_string<i8>);
            StringPrintf(head, c"sig%d".as_ptr(), rt::va!(signal));
            let _head = rt::guard(head);
            for line in rt::values(vector_string_view::begin(lines).__i_, vector_string_view::end(lines).__i_) {
                let pos = line.find_string_view(*CrashSignature_FromOutput_kSignal.p(), 0);
                if pos == usize::MAX {
                    continue;
                }
                let rest = line.__Cr_substr_usize_usize_const_620df(pos.wrapping_add(16), usize::MAX);
                // "11 SEGV_MAPERR 000000000000" -> "sig11 SEGV_MAPERR" (the address is
                // not part of the signature).
                let space = rest.find(b' ' as i8, 0);
                if space != usize::MAX {
                    let mut code = rest.__Cr_substr_usize_usize_const_620df(space.wrapping_add(1), usize::MAX);
                    let end = code.find(b' ' as i8, 0);
                    if end != usize::MAX {
                        code = code.__Cr_substr_usize_usize_const_620df(0, end);
                    }
                    {
                        rt::temp!(t_22, basic_string<i8>);
                        rt::temp!(t_21, basic_string<i8>);
                        op_add_i8_char_traits_i8_allocator_i8_3740(t_21.p(), c" ".as_ptr(), {
                            <basic_string<i8>>::ctor_string_view_0(t_22.p(), code, rt::zeroed!(allocator<i8>));
                            t_22.live()
                        });
                        <basic_string<i8>>::op_add_assign_string_ref(head, t_21.live());
                    }
                }
                break;
            }
            rt::local!(frames, vector_string);
            CrashFrames(frames, stderr_text);
            let _frames_2 = rt::guard(frames);
            <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(text, head);
            rt::local!(cycle, vector_string);
            RecursionCycle(cycle, frames);
            let _cycle = rt::guard(cycle);
            if !vector_string::empty(cycle) {
                <basic_string<i8>>::op_add_assign_i8_ptr(text, c" stack-overflow".as_ptr());
                let mut i: usize = 0;
                while i < vector_string::size(cycle) {
                    {
                        rt::temp!(t_23, basic_string<i8>);
                        op_add_i8_char_traits_i8_allocator_i8(
                            t_23.p(),
                            if i == 0 { c" ".as_ptr() } else { c" | ".as_ptr() },
                            vector_string::op_index(cycle, i),
                        );
                        <basic_string<i8>>::op_add_assign_string_ref(text, t_23.live());
                    }
                    i = i.wrapping_add(1);
                }
            }
            let mut i: usize = 0;
            while vector_string::empty(cycle) && i < vector_string::size(frames) && i < 3 {
                {
                    rt::temp!(t_24, basic_string<i8>);
                    op_add_i8_char_traits_i8_allocator_i8(
                        t_24.p(),
                        if i == 0 { c" ".as_ptr() } else { c" < ".as_ptr() },
                        vector_string::op_index(frames, i),
                    );
                    <basic_string<i8>>::op_add_assign_string_ref(text, t_24.live());
                }
                i = i.wrapping_add(1);
            }
            if signal == 0 && vector_string::empty(frames) {
                {
                    rt::temp!(t_25, basic_string<i8>);
                    StringPrintf(t_25.p(), c"exit%d".as_ptr(), rt::va!(exit_code));
                    <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(text, t_25.live());
                }
            }
        }
        <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(&raw mut (*ret).text, text);
        (*ret).hash = Fnv1a(<basic_string<i8>>::to_string_view(text));
        core::mem::forget(_signature);
    }
}

pub static CrashSignature_FromOutput_kFatal: rt::Const<basic_string_view<i8, char_traits_i8>> =
    rt::Const::new(basic_string_view::<i8, char_traits_i8> {
        __data_: c"Fatal error in ".as_ptr(),
        __size_: 15,
        _of: std::marker::PhantomData,
    });

pub static CrashSignature_FromOutput_kOom: rt::Const<basic_string_view<i8, char_traits_i8>> =
    rt::Const::new(basic_string_view::<i8, char_traits_i8> {
        __data_: c"Fatal process out of memory: ".as_ptr(),
        __size_: 29,
        _of: std::marker::PhantomData,
    });

pub static CrashSignature_FromOutput_kJsOom: rt::Const<basic_string_view<i8, char_traits_i8>> =
    rt::Const::new(basic_string_view::<i8, char_traits_i8> {
        __data_: c"Fatal JavaScript out of memory: ".as_ptr(),
        __size_: 32,
        _of: std::marker::PhantomData,
    });

pub static CrashSignature_FromOutput_kJsInvalidSize: rt::Const<basic_string_view<i8, char_traits_i8>> =
    rt::Const::new(basic_string_view::<i8, char_traits_i8> {
        __data_: c"Fatal JavaScript invalid size error".as_ptr(),
        __size_: 35,
        _of: std::marker::PhantomData,
    });

pub static CrashSignature_FromOutput_kCsaDcheck: rt::Const<basic_string_view<i8, char_traits_i8>> =
    rt::Const::new(basic_string_view::<i8, char_traits_i8> {
        __data_: c"abort: CSA_DCHECK failed: ".as_ptr(),
        __size_: 26,
        _of: std::marker::PhantomData,
    });

pub static CrashSignature_FromOutput_kCheck: rt::Const<basic_string_view<i8, char_traits_i8>> =
    rt::Const::new(basic_string_view::<i8, char_traits_i8> {
        __data_: c"heck failed: ".as_ptr(),
        __size_: 13,
        _of: std::marker::PhantomData,
    });

pub static CrashSignature_FromOutput_kSignal: rt::Const<basic_string_view<i8, char_traits_i8>> =
    rt::Const::new(basic_string_view::<i8, char_traits_i8> {
        __data_: c"Received signal ".as_ptr(),
        __size_: 16,
        _of: std::marker::PhantomData,
    });

/// Makes a d8 bundle with one script part for each of `scripts`, in their
/// order. `d8 --bundle-reprl` runs each part in the same way as one REPRL
/// execution. Thus the bundle reproduces a crash that needs the earlier
/// programs of its target in one file. Each line of `header` must be a "//"
/// comment. Returns false if a script or the header contains
/// kBundleMarkerPrefix, or if a header line is not a comment.
pub unsafe fn MakeReprlBundle(
    header: *const basic_string<i8>,
    scripts: *const vector_string,
    bundle: *mut basic_string<i8>,
) -> bool {
    if <basic_string<i8>>::find_i8_ptr_usize_const(header, kBundleMarkerPrefix.p() as *const i8, 0) != usize::MAX {
        return false;
    }
    // d8 accepts only white space and comments before the first marker.
    let mut start: usize = 0;
    while start < <basic_string<i8>>::__Cr_size_const_a6eef(header) {
        let mut end = <basic_string<i8>>::find(header, b'\n' as i8, start);
        if end == usize::MAX {
            end = <basic_string<i8>>::__Cr_size_const_a6eef(header);
        }
        if end > start && <basic_string<i8>>::compare_usize_usize_i8_ptr_const(header, start, 2, c"//".as_ptr()) != 0 {
            return false;
        }
        start = end.wrapping_add(1);
    }
    for script in rt::each(vector_string::begin_const(scripts).__i_, vector_string::end_const(scripts).__i_) {
        if <basic_string<i8>>::find_i8_ptr_usize_const(script, kBundleMarkerPrefix.p() as *const i8, 0) != usize::MAX {
            return false;
        }
    }
    <basic_string<i8>>::assign_string_ref(bundle, header);
    if !<basic_string<i8>>::__Cr_empty_const_672c8(bundle) && *<basic_string<i8>>::back(bundle) as u8 != b'\n' {
        <basic_string<i8>>::push_back(bundle, b'\n' as i8);
    }
    for script in rt::each(vector_string::begin_const(scripts).__i_, vector_string::end_const(scripts).__i_) {
        <basic_string<i8>>::append_string_ref(
            <basic_string<i8>>::append(
                <basic_string<i8>>::append(bundle, kBundleScriptMarker.p() as *const i8),
                c"\n".as_ptr(),
            ),
            script,
        );
        if <basic_string<i8>>::__Cr_empty_const_672c8(script) || *<basic_string<i8>>::back_const(script) as u8 != b'\n'
        {
            <basic_string<i8>>::push_back(bundle, b'\n' as i8);
        }
    }
    true
}

/// A stable summary of a crash, derived from what the target printed. Two
/// crashes with the same signature are the same bug for the purpose of
/// deduplication (the saved-crash budget, the per-signature statistics and
/// the minimizer's oracle, which must not wander off into a different bug).
///
/// Recognized formats (in this order):
///  - V8 fatal errors:  "# Fatal error in ../../src/foo.cc, line 123" plus
///    the following "Check failed: ..." / "Debug check failed: ..." line, if
///    any. Signature: "fatal foo.cc:123 <check>".
///  - Sanitizer reports: "ERROR: AddressSanitizer: heap-use-after-free ..."
///    plus the function of the first frame. Signature: "asan <kind> <fn>".
///  - Signals: "Received signal 11 SEGV_MAPERR ..." plus the first three
///    frames of the C stack trace that name a function (frames without a
///    symbol, the stack-trace machinery itself and libc are skipped).
///    Signature: "sig11 SEGV_MAPERR fn1 < fn2 < fn3".
///    A stack overflow faults wherever the stack runs out, so its first
///    frames differ from crash to crash; when the trace is dominated by
///    functions that repeat (see RecursionCycle), those name the crash
///    instead: "sig11 SEGV_MAPERR stack-overflow fnA | fnB | fnC".
///  - Anything else: "sig<N>" (or "exit<code>") alone.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CrashSignature {
    pub text: basic_string<i8>,
    pub hash: usize,
}

impl rt::Destroy for CrashSignature {
    #[inline(always)]
    unsafe fn destroy(this: *mut CrashSignature) { CrashSignature::dtor(this) }
}

impl CrashSignature {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        <basic_string<i8>>::ctor(&raw mut (*this).text);
        (*this).hash = 0;
    }

    #[inline]
    pub unsafe fn redline_op_assign_CrashSignature_ref_f3b61(this: *mut Self, p1: *const Self) -> *mut Self {
        <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(&raw mut (*this).text, &raw const (*p1).text);
        (*this).hash = (*p1).hash;
        this
    }

    #[inline]
    pub unsafe fn redline_op_assign_CrashSignature_ref_144c6(this: *mut Self, p1: *mut Self) -> *mut Self {
        <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*this).text, &raw mut (*p1).text);
        (*this).hash = (*p1).hash;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).text); }

    #[inline]
    pub unsafe fn op_eq(this: *const Self, other: *const Self) -> bool { (*this).hash == (*other).hash }

    #[inline]
    pub unsafe fn op_ne(this: *const Self, other: *const Self) -> bool { (*this).hash != (*other).hash }
}

/// A function counts as part of a recursion when it appears at least this
/// many times among the frames of one trace.
pub const kMinRecursionRepeats: usize = 8;

pub const kMaxRecursionCycleFunctions: usize = 4;

/// The marker prefix of the parts of a d8 bundle. d8 splits a bundle at each
/// occurrence of this prefix.
pub static kBundleMarkerPrefix: rt::Const<[i8; 14]> = rt::Const::new(rt::chars(b"// JS_BUNDLE_"));

/// The marker of a script part of a d8 bundle.
pub static kBundleScriptMarker: rt::Const<[i8; 20]> = rt::Const::new(rt::chars(b"// JS_BUNDLE_SCRIPT"));
