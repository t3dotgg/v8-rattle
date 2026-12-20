// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/engine/crash.cc, experimental/redline/engine/crash.h

use crate::experimental::redline::base::log::string_printf;
use crate::experimental::redline::exec::execution::Execution;
use crate::imports::__cxa_demangle;
use crate::lib::ctype::isspace;
use crate::lib::map::{MapIteratorUsizeString, MapUsizeString, ne};
use crate::lib::memory::allocator;
use crate::lib::string::{add, add_str, add_str_copy, add_str_string, string};
use crate::lib::string_view::string_view;
use crate::lib::tree::TreeNodeUsizeString;
use crate::lib::utility::pair;
use crate::lib::vector::vector;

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
///    functions that repeat (see recursion_cycle), those name the crash
///    instead: "sig11 SEGV_MAPERR stack-overflow fnA | fnB | fnC".
///  - Anything else: "sig<N>" (or "exit<code>") alone.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CrashSignature {
    pub text: string,
    pub hash: usize,
}

impl CrashSignature {
    #[inline]
    pub unsafe fn new() -> Self { Self { text: string::new(), hash: 0 } }

    #[inline]
    pub unsafe fn assign(this: *mut Self, other: *const Self) -> *mut Self {
        string::assign_str_str_2(&raw mut (*this).text, &raw const (*other).text);
        (*this).hash = (*other).hash;
        this
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        string::assign_move(&raw mut (*this).text, &raw mut (*other).text);
        (*this).hash = (*other).hash;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { string::destroy(&raw mut (*this).text); }

    #[inline]
    pub unsafe fn eq(this: *const Self, other: *const Self) -> bool { (*this).hash == (*other).hash }

    #[inline]
    pub unsafe fn ne(this: *const Self, other: *const Self) -> bool { (*this).hash != (*other).hash }
}

impl rt::Destroy for CrashSignature {
    #[inline(always)]
    unsafe fn destroy(this: *mut CrashSignature) { CrashSignature::destroy(this) }
}

/// A function counts as part of a recursion when it appears at least this
/// many times among the frames of one trace.
pub const MIN_RECURSION_REPEATS: usize = 8;

pub const MAX_RECURSION_CYCLE_FUNCTIONS: usize = 4;

/// The marker prefix of the parts of a d8 bundle. d8 splits a bundle at each
/// occurrence of this prefix.
pub static BUNDLE_MARKER_PREFIX: rt::Const<[i8; 14]> = rt::Const::new(rt::chars(b"// JS_BUNDLE_"));

/// The marker of a script part of a d8 bundle.
pub static BUNDLE_SCRIPT_MARKER: rt::Const<[i8; 20]> = rt::Const::new(rt::chars(b"// JS_BUNDLE_SCRIPT"));

pub unsafe fn fnv1a(text: string_view) -> usize {
    let mut hash: usize = 0xcbf29ce484222325;
    for ch in rt::values(text.begin().__i, text.end().__i) {
        let c = ch as u8;
        hash ^= c as usize;
        hash = hash.wrapping_mul(0x100000001b3);
    }
    hash
}

pub unsafe fn trim(mut s: string_view) -> string_view {
    while !s.empty() && isspace(*s.front() as u8 as i32) != 0 {
        string_view::remove_prefix(&raw mut s, 1);
    }
    while !s.empty() && isspace(*s.back() as u8 as i32) != 0 {
        string_view::remove_suffix(&raw mut s, 1);
    }
    s
}

pub unsafe fn lines(ret: *mut vector<string_view, allocator<string_view>>, text: string_view) {
    *ret = vector::<string_view, allocator<string_view>>::new();
    let _lines = rt::guard(ret);
    let mut start: usize = 0;
    while start < text.size() {
        let mut nl = text.find_i8(b'\n' as i8, start);
        if nl == usize::MAX {
            nl = text.size();
        }
        vector::<string_view, allocator<string_view>>::push_back_move(
            ret,
            trim(text.substr_i8(start, nl.wrapping_sub(start))),
        );
        start = nl.wrapping_add(1);
    }
    core::mem::forget(_lines);
}

pub unsafe fn basename(ret: *mut string, path: string_view) {
    let slash = path.find_last_of(b'/' as i8, usize::MAX);
    *ret = string::with_t(
        if slash == usize::MAX { path } else { path.substr_i8(slash + 1, usize::MAX) },
        rt::zeroed!(allocator<i8>),
    );
}

pub unsafe fn truncated(ret: *mut string, text: string_view, limit: usize) {
    if text.size() <= limit {
        *ret = string::with_t(text, rt::zeroed!(allocator<i8>));
        return;
    }
    add_str_string(
        ret,
        &mut rt::scoped(string::with_t(text.substr_i8(0, limit), rt::zeroed!(allocator<i8>))).0,
        c"...".as_ptr(),
    );
}

/// Frames of the crash machinery itself, libc and the sanitizer runtime are
/// not part of the signature.
pub unsafe fn is_noise_frame(function: *const string, module: string_view) -> bool {
    if string::empty(function) {
        return true;
    }
    if module.find_str_2(c"libc.so".as_ptr(), 0) != usize::MAX
        || module.find_str_2(c"libpthread".as_ptr(), 0) != usize::MAX
        || module.find_str_2(c"ld-linux".as_ptr(), 0) != usize::MAX
    {
        return true;
    }
    for prefix in rt::values_in(IS_NOISE_FRAME_PREFIXES.p()) {
        if string::compare_usize_s(function, 0, rt::strlen(prefix), prefix) == 0 {
            return true;
        }
    }
    // The DCHECK/CHECK failure helpers between v8_fatal and the real frame.
    if string::starts_with_str(function, c"v8::base::CheckFailed".as_ptr())
        || string::starts_with_str(function, c"v8::base::internal::PrintCheckOperand".as_ptr())
        || string::starts_with_str(function, c"v8::base::internal::MakeCheckOpString".as_ptr())
    {
        return true;
    }
    false
}

pub static IS_NOISE_FRAME_PREFIXES: rt::Const<[*const i8; 18]> = rt::Const::new([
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
pub unsafe fn parse_backtrace_frame(line: string_view, module: *mut string, symbol: *mut string) -> bool {
    let open = line.find_i8(b'(' as i8, 0);
    if open == usize::MAX {
        return false;
    }
    let bracket = line.rfind_i8(b'[' as i8, usize::MAX);
    if bracket == usize::MAX || bracket < open {
        return false;
    }
    let close = line.rfind_i8(b')' as i8, bracket);
    if close == usize::MAX || close < open {
        return false;
    }
    let inner = line.substr_i8(open + 1, close.wrapping_sub(open).wrapping_sub(1));
    let plus = inner.rfind_str_2(c"+0x".as_ptr(), usize::MAX);
    if plus == usize::MAX {
        return false;
    }
    string::assign_move(module, &mut rt::scoped(string::with_t(line.substr_i8(0, open), rt::zeroed!(allocator<i8>))).0);
    string::assign_move(
        symbol,
        &mut rt::scoped(string::with_t(inner.substr_i8(0, plus), rt::zeroed!(allocator<i8>))).0,
    );
    true
}

/// Parses a sanitizer frame: "#3 0x7f... in v8::internal::Foo(...)
/// file.cc:12:3".
pub unsafe fn parse_sanitizer_frame(line: string_view, symbol: *mut string) -> bool {
    if line.empty() || *line.index(0) as u8 != b'#' {
        return false;
    }
    let in_ = line.find_str_2(c" in ".as_ptr(), 0);
    if in_ == usize::MAX {
        return false;
    }
    let rest = line.substr_i8(in_.wrapping_add(4), usize::MAX);
    // The function name ends at the parameter list or at the file position.
    let mut end: usize = 0;
    let mut depth: i32 = 0;
    while end < rest.size() {
        let c = *rest.index(end);
        if c as u8 == b'(' {
            depth = depth.wrapping_add(1);
        }
        if c as u8 == b')' {
            depth = depth.wrapping_sub(1);
        }
        if c as u8 == b' ' && depth <= 0 {
            break;
        }
        end += 1;
    }
    string::assign_move(symbol, &mut rt::scoped(string::with_t(rest.substr_i8(0, end), rt::zeroed!(allocator<i8>))).0);
    !string::empty(symbol)
}

/// Demangles an Itanium C++ symbol and strips the parameter list, so that
/// "_ZN2v88internal6Parser17GetBigIntAsSymbolEv" becomes
/// "v8::internal::Parser::get_bigint_as_symbol". Non-mangled input is returned
/// unchanged (minus a parameter list, if it has one).
pub unsafe fn short_function_name(ret: *mut string, symbol: *const string) {
    *ret = string::new_copy(symbol);
    let _name = rt::guard(ret);
    if string::starts_with_str(ret, c"_Z".as_ptr()) {
        let mut status: i32 = 0;
        let demangled = __cxa_demangle(
            string::c_str(ret),
            std::ptr::null_mut::<i8>(),
            std::ptr::null_mut::<usize>(),
            &raw mut status,
        );
        if status == 0 && !demangled.is_null() {
            string::assign_str_2(ret, demangled);
        }
        rt::free(demangled as *mut rt::c_void);
    }
    // Strip the parameter list (and anything after it), but keep "operator()".
    let mut paren = string::find_2(ret, b'(' as i8, 0);
    if paren != usize::MAX {
        if string::compare_usize_s(ret, paren, 10, c"(anonymous".as_ptr()) == 0 {
            let next = string::find_2(ret, b'(' as i8, paren.wrapping_add(1));
            paren = next;
        } else if paren >= 8 && string::compare_usize_s(ret, paren - 8, 8, c"operator".as_ptr()) == 0 {
            let next = string::find_2(ret, b'(' as i8, paren.wrapping_add(2));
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
    for i in 0..string::size(ret) {
        if *string::index_mut(ret, i) as u8 == b'<' {
            depth = depth.wrapping_add(1);
        }
        if *string::index_mut(ret, i) as u8 == b'>' {
            depth = depth.wrapping_sub(1);
        }
        if *string::index_mut(ret, i) as u8 == b' ' && depth == 0 {
            last_space = i;
        }
    }
    if last_space != usize::MAX && string::find_str(ret, c"operator ".as_ptr(), 0) == usize::MAX {
        string::erase_usize(ret, 0, last_space + 1);
    }
    core::mem::forget(_name);
}

/// The frames of a V8 "==== C stack trace ====" block (or a sanitizer stack)
/// that name a function, innermost first, already shortened.
pub unsafe fn crash_frames(ret: *mut vector<string, allocator<string>>, stderr_text: *const string) {
    *ret = vector::<string, allocator<string>>::new();
    let _frames = rt::guard(ret);
    rt::scoped!(string, module = string::new());
    rt::scoped!(string, symbol = string::new());
    {
        rt::object!(vector<string_view, allocator<string_view>>, range = lines(string::to_string_view(stderr_text)));
        for line in rt::values(
            vector::<string_view, allocator<string_view>>::begin_mut(range).__i,
            vector::<string_view, allocator<string_view>>::end_mut(range).__i,
        ) {
            if parse_backtrace_frame(line, &raw mut module, &raw mut symbol) {
                rt::object!(string, function = short_function_name(&raw const symbol));
                if is_noise_frame(function, string::to_string_view(&raw const module)) {
                    continue;
                }
                vector::<string, allocator<string>>::push_back_copy_string_basic_string_2(ret, function);
            } else if parse_sanitizer_frame(line, &raw mut symbol) {
                rt::object!(string, function = short_function_name(&raw const symbol));
                if is_noise_frame(
                    function,
                    string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData },
                ) {
                    continue;
                }
                vector::<string, allocator<string>>::push_back_copy_string_basic_string_2(ret, function);
            }
        }
    }
    core::mem::forget(_frames);
}

/// The functions of a recursion that fills the trace: those appearing at least
/// MIN_RECURSION_REPEATS times, sorted by name (so the result does not depend
/// on where the stack ran out), at most MAX_RECURSION_CYCLE_FUNCTIONS of them.
/// Empty unless they make up at least half of the frames.
pub unsafe fn recursion_cycle(
    ret: *mut vector<string, allocator<string>>,
    frames: *const vector<string, allocator<string>>,
) {
    rt::object!(counts = MapUsizeString::construct());
    for frame in rt::each(
        vector::<string, allocator<string>>::begin(frames).__i,
        vector::<string, allocator<string>>::end(frames).__i,
    ) {
        let p = MapUsizeString::index_copy_usize(counts, frame);
        *p = (*p).wrapping_add(1);
    }
    rt::scoped!(vector<string, allocator<string>>, cycle = vector::<string, allocator<string>>::new());
    let mut covered: usize = 0;
    // sorted by name
    let mut begin = MapUsizeString::begin_mut(counts);
    let end = MapUsizeString::end_mut(counts);
    while ne::<string, usize, TreeNodeUsizeString>(begin, end) {
        let parts = MapIteratorUsizeString::deref(&raw const begin) as *const pair<string, usize>;
        let function = &raw const (*parts).first;
        let count = &raw const (*parts).second;
        if *count >= MIN_RECURSION_REPEATS {
            vector::<string, allocator<string>>::push_back_copy_string_basic_string_2(&raw mut cycle, function);
            covered = covered.wrapping_add(*count);
        }
        MapIteratorUsizeString::inc(&raw mut begin);
    }
    // The recursion has to dominate the (length-limited) trace; a function
    // that merely shows up a few times in a long trace is no recursion.
    if vector::<string, allocator<string>>::empty(&raw const cycle)
        || covered.wrapping_mul(2) < vector::<string, allocator<string>>::size(frames)
    {
        *ret = vector::<string, allocator<string>>::new();
        return;
    }
    if vector::<string, allocator<string>>::size(&raw const cycle) > MAX_RECURSION_CYCLE_FUNCTIONS {
        vector::<string, allocator<string>>::resize_usize_2(&raw mut cycle, MAX_RECURSION_CYCLE_FUNCTIONS);
    }
    *ret = vector::<string, allocator<string>>::new_move(&raw mut cycle);
}

impl CrashSignature {
    pub unsafe fn from_execution(ret: *mut Self, execution: *const Execution) {
        Self::from_output(ret, (*execution).signal, (*execution).exit_code, &raw const (*execution).stderr_output);
    }

    /// Also exposed for tests: builds the signature from the raw stderr text.
    pub unsafe fn from_output(ret: *mut Self, signal: i32, exit_code: i32, stderr_text: *const string) {
        *ret = Self::new();
        let _signature = rt::guard(ret);
        rt::object!(vector<string_view, allocator<string_view>>, lines = self::lines(string::to_string_view(stderr_text)));
        rt::scoped!(string, text = string::new());
        // 1. V8 fatal errors and out-of-memory.
        let mut i: usize = 0;
        while i < vector::<string_view, allocator<string_view>>::size(lines) && string::empty(&raw const text) {
            let line = *vector::<string_view, allocator<string_view>>::index_mut(lines, i);
            let oom_at = line.find(*FROM_OUTPUT_OOM.p(), 0);
            if oom_at != usize::MAX {
                {
                    rt::temp!(t, string);
                    rt::temp!(t_2, string);
                    add_str(t_2.p(), c"oom ".as_ptr(), {
                        truncated(t.p(), trim(line.substr_i8(oom_at.wrapping_add(29), usize::MAX)), 60);
                        t.live()
                    });
                    string::assign_move(&raw mut text, t_2.live());
                }
            } else {
                let js_oom_at = line.find(*JS_OOM.p(), 0);
                if js_oom_at != usize::MAX {
                    {
                        rt::temp!(t, string);
                        rt::temp!(t_2, string);
                        add_str(t_2.p(), c"oom ".as_ptr(), {
                            truncated(t.p(), trim(line.substr_i8(js_oom_at.wrapping_add(32), usize::MAX)), 60);
                            t.live()
                        });
                        string::assign_move(&raw mut text, t_2.live());
                    }
                } else if line.find(*JS_INVALID_SIZE.p(), 0) != usize::MAX {
                    string::assign_str_2(&raw mut text, c"oom invalid size".as_ptr());
                } else {
                    let csa_at = line.find(*CSA_DCHECK.p(), 0);
                    if csa_at != usize::MAX {
                        // "abort: CSA_DCHECK failed: MESSAGE [FILE:LINE] [FILE:LINE] ...". The
                        // last location is the generated builtin. Without it, every failed
                        // CSA_DCHECK gets the same signal signature.
                        let rest = line.substr_i8(csa_at.wrapping_add(26), usize::MAX);
                        let open = rest.rfind_i8(b'[' as i8, usize::MAX);
                        let close = rest.rfind_i8(b']' as i8, usize::MAX);
                        rt::scoped!(string, location = string::new());
                        if open != usize::MAX && close != usize::MAX && close > open {
                            {
                                rt::temp!(t, string);
                                basename(t.p(), rest.substr_i8(open + 1, close.wrapping_sub(open).wrapping_sub(1)));
                                string::assign_move(&raw mut location, t.live());
                            }
                        }
                        let first = rest.find_str_2(c" [".as_ptr(), 0);
                        {
                            rt::temp!(t, string);
                            rt::temp!(t_2, string);
                            rt::temp!(t_3, string);
                            rt::temp!(t_4, string);
                            add(
                                t_4.p(),
                                {
                                    add_str_string(
                                        t_2.p(),
                                        {
                                            add_str_copy(t.p(), c"csa ".as_ptr(), &raw const location);
                                            t.live()
                                        },
                                        c" ".as_ptr(),
                                    );
                                    t_2.live()
                                },
                                {
                                    truncated(t_3.p(), trim(rest.substr_i8(0, first)), 80);
                                    t_3.live()
                                },
                            );
                            string::assign_move(&raw mut text, t_4.live());
                        }
                    } else {
                        let fatal_at = line.find(*FROM_OUTPUT_FATAL.p(), 0);
                        if fatal_at != usize::MAX {
                            let rest = line.substr_i8(fatal_at.wrapping_add(15), usize::MAX);
                            let comma = rest.find_str_2(c", line ".as_ptr(), 0);
                            rt::scoped!(string, location = string::new());
                            if comma != usize::MAX {
                                {
                                    rt::temp!(t, string);
                                    rt::temp!(t_2, string);
                                    rt::temp!(t_3, string);
                                    rt::temp!(t_4, string);
                                    add(
                                        t_4.p(),
                                        {
                                            add_str_string(
                                                t_2.p(),
                                                {
                                                    basename(t.p(), rest.substr_i8(0, comma));
                                                    t.live()
                                                },
                                                c":".as_ptr(),
                                            );
                                            t_2.live()
                                        },
                                        {
                                            *t_3.p() = string::with_t(
                                                trim(rest.substr_i8(comma.wrapping_add(7), usize::MAX)),
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t_3.live()
                                        },
                                    );
                                    string::assign_move(&raw mut location, t_4.live());
                                }
                            } else {
                                string::assign_move(
                                    &raw mut location,
                                    &mut rt::scoped(string::with_t(trim(rest), rt::zeroed!(allocator<i8>))).0,
                                );
                            }
                            {
                                rt::temp!(t, string);
                                add_str_copy(t.p(), c"fatal ".as_ptr(), &raw const location);
                                string::assign_move(&raw mut text, t.live());
                            }
                            // The check that failed usually follows within a few lines.
                            let mut j = i + 1;
                            while j < vector::<string_view, allocator<string_view>>::size(lines)
                                && j < i.wrapping_add(6)
                            {
                                let next = *vector::<string_view, allocator<string_view>>::index_mut(lines, j);
                                let at = next.find(*FROM_OUTPUT_CHECK.p(), 0);
                                if at != usize::MAX {
                                    {
                                        rt::temp!(t, string);
                                        rt::temp!(t_2, string);
                                        add_str(t_2.p(), c" ".as_ptr(), {
                                            truncated(t.p(), trim(next.substr_i8(at.wrapping_add(13), usize::MAX)), 80);
                                            t.live()
                                        });
                                        string::add_assign(&raw mut text, t_2.live());
                                    }
                                    break;
                                }
                                if next.find_str_2(c"Sandbox violation".as_ptr(), 0) != usize::MAX
                                    || next.find_str_2(c"sandbox violation".as_ptr(), 0) != usize::MAX
                                {
                                    string::add_assign_2(&raw mut text, c" sandbox violation".as_ptr());
                                    break;
                                }
                                j += 1;
                            }
                        }
                    }
                }
            }
            i += 1;
        }
        // 2. Sanitizer reports.
        if string::empty(&raw const text) {
            for line in rt::values(
                vector::<string_view, allocator<string_view>>::begin_mut(lines).__i,
                vector::<string_view, allocator<string_view>>::end_mut(lines).__i,
            ) {
                let pos = line.find_str_2(c"ERROR: ".as_ptr(), 0);
                if pos == usize::MAX {
                    continue;
                }
                let rest = line.substr_i8(pos.wrapping_add(7), usize::MAX);
                let colon = rest.find_str_2(c": ".as_ptr(), 0);
                if colon == usize::MAX {
                    continue;
                }
                let tool = rest.substr_i8(0, colon);
                if tool.find_str_2(c"Sanitizer".as_ptr(), 0) == usize::MAX {
                    continue;
                }
                let mut kind = rest.substr_i8(colon.wrapping_add(2), usize::MAX);
                let space = kind.find_i8(b' ' as i8, 0);
                if space != usize::MAX {
                    kind = kind.substr_i8(0, space);
                }
                {
                    rt::temp!(t, string);
                    rt::temp!(t_2, string);
                    add_str(t_2.p(), c"asan ".as_ptr(), {
                        *t.p() = string::with_t(kind, rt::zeroed!(allocator<i8>));
                        t.live()
                    });
                    string::assign_move(&raw mut text, t_2.live());
                }
                rt::object!(vector<string, allocator<string>>, frames = crash_frames(stderr_text));
                if !vector::<string, allocator<string>>::empty(frames) {
                    {
                        rt::temp!(t, string);
                        add_str_copy(t.p(), c" ".as_ptr(), vector::<string, allocator<string>>::index_mut(frames, 0));
                        string::add_assign(&raw mut text, t.live());
                    }
                }
                break;
            }
        }
        // 3. Signals with a stack trace.
        if string::empty(&raw const text) {
            rt::object!(string, head = string_printf(c"sig%d".as_ptr(), rt::va!(signal)));
            for line in rt::values(
                vector::<string_view, allocator<string_view>>::begin_mut(lines).__i,
                vector::<string_view, allocator<string_view>>::end_mut(lines).__i,
            ) {
                let pos = line.find(*FROM_OUTPUT_SIGNAL.p(), 0);
                if pos == usize::MAX {
                    continue;
                }
                let rest = line.substr_i8(pos.wrapping_add(16), usize::MAX);
                // "11 SEGV_MAPERR 000000000000" -> "sig11 SEGV_MAPERR" (the address is
                // not part of the signature).
                let space = rest.find_i8(b' ' as i8, 0);
                if space != usize::MAX {
                    let mut code = rest.substr_i8(space + 1, usize::MAX);
                    let end = code.find_i8(b' ' as i8, 0);
                    if end != usize::MAX {
                        code = code.substr_i8(0, end);
                    }
                    {
                        rt::temp!(t, string);
                        rt::temp!(t_2, string);
                        add_str(t_2.p(), c" ".as_ptr(), {
                            *t.p() = string::with_t(code, rt::zeroed!(allocator<i8>));
                            t.live()
                        });
                        string::add_assign(head, t_2.live());
                    }
                }
                break;
            }
            rt::object!(vector<string, allocator<string>>, frames = crash_frames(stderr_text));
            string::assign_str_str_2(&raw mut text, head);
            rt::object!(vector<string, allocator<string>>, cycle = recursion_cycle(frames));
            if !vector::<string, allocator<string>>::empty(cycle) {
                string::add_assign_2(&raw mut text, c" stack-overflow".as_ptr());
                let mut i: usize = 0;
                while i < vector::<string, allocator<string>>::size(cycle) {
                    {
                        rt::temp!(t, string);
                        add_str_copy(
                            t.p(),
                            if i == 0 { c" ".as_ptr() } else { c" | ".as_ptr() },
                            vector::<string, allocator<string>>::index_mut(cycle, i),
                        );
                        string::add_assign(&raw mut text, t.live());
                    }
                    i += 1;
                }
            }
            let mut i: usize = 0;
            while vector::<string, allocator<string>>::empty(cycle)
                && i < vector::<string, allocator<string>>::size(frames)
                && i < 3
            {
                {
                    rt::temp!(t, string);
                    add_str_copy(
                        t.p(),
                        if i == 0 { c" ".as_ptr() } else { c" < ".as_ptr() },
                        vector::<string, allocator<string>>::index_mut(frames, i),
                    );
                    string::add_assign(&raw mut text, t.live());
                }
                i += 1;
            }
            if signal == 0 && vector::<string, allocator<string>>::empty(frames) {
                {
                    rt::temp!(t, string);
                    string_printf(t.p(), c"exit%d".as_ptr(), rt::va!(exit_code));
                    string::assign_move(&raw mut text, t.live());
                }
            }
        }
        string::assign_str_str_2(&raw mut (*ret).text, &raw const text);
        (*ret).hash = fnv1a(string::to_string_view(&raw const text));
        core::mem::forget(_signature);
    }
}

pub static FROM_OUTPUT_FATAL: rt::Const<string_view> = rt::Const::new(string_view::of(c"Fatal error in "));

pub static FROM_OUTPUT_OOM: rt::Const<string_view> = rt::Const::new(string_view::of(c"Fatal process out of memory: "));

pub static JS_OOM: rt::Const<string_view> = rt::Const::new(string_view::of(c"Fatal JavaScript out of memory: "));

pub static JS_INVALID_SIZE: rt::Const<string_view> =
    rt::Const::new(string_view::of(c"Fatal JavaScript invalid size error"));

pub static CSA_DCHECK: rt::Const<string_view> = rt::Const::new(string_view::of(c"abort: CSA_DCHECK failed: "));

pub static FROM_OUTPUT_CHECK: rt::Const<string_view> = rt::Const::new(string_view::of(c"heck failed: "));

pub static FROM_OUTPUT_SIGNAL: rt::Const<string_view> = rt::Const::new(string_view::of(c"Received signal "));

/// Makes a d8 bundle with one script part for each of `scripts`, in their
/// order. `d8 --bundle-reprl` runs each part in the same way as one REPRL
/// execution. Thus the bundle reproduces a crash that needs the earlier
/// programs of its target in one file. Each line of `header` must be a "//"
/// comment. Returns false if a script or the header contains
/// BUNDLE_MARKER_PREFIX, or if a header line is not a comment.
pub unsafe fn make_reprl_bundle(
    header: *const string,
    scripts: *const vector<string, allocator<string>>,
    bundle: *mut string,
) -> bool {
    if string::find_str(header, BUNDLE_MARKER_PREFIX.p() as *const i8, 0) != usize::MAX {
        return false;
    }
    // d8 accepts only white space and comments before the first marker.
    let mut start: usize = 0;
    while start < string::size(header) {
        let mut end = string::find_2(header, b'\n' as i8, start);
        if end == usize::MAX {
            end = string::size(header);
        }
        if end > start && string::compare_usize_s(header, start, 2, c"//".as_ptr()) != 0 {
            return false;
        }
        start = end.wrapping_add(1);
    }
    for script in rt::each(
        vector::<string, allocator<string>>::begin(scripts).__i,
        vector::<string, allocator<string>>::end(scripts).__i,
    ) {
        if string::find_str(script, BUNDLE_MARKER_PREFIX.p() as *const i8, 0) != usize::MAX {
            return false;
        }
    }
    string::assign_string(bundle, header);
    if !string::empty(bundle) && *string::back_mut(bundle) as u8 != b'\n' {
        string::push_back(bundle, b'\n' as i8);
    }
    for script in rt::each(
        vector::<string, allocator<string>>::begin(scripts).__i,
        vector::<string, allocator<string>>::end(scripts).__i,
    ) {
        string::append(
            string::append_i8(string::append_i8(bundle, BUNDLE_SCRIPT_MARKER.p() as *const i8), c"\n".as_ptr()),
            script,
        );
        if string::empty(script) || *string::back(script) as u8 != b'\n' {
            string::push_back(bundle, b'\n' as i8);
        }
    }
    true
}
