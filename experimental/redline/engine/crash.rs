// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/engine/crash.cc, experimental/redline/engine/crash.h

use std::marker::PhantomData;
use std::ptr;
use crate::experimental::redline::base::log::string_printf;
use crate::experimental::redline::exec::execution::Execution;
use crate::imports::__cxa_demangle;
use crate::lib::ctype::isspace;
use crate::lib::map::{MapUsizeString, ne};
use crate::lib::memory::allocator;
use crate::lib::string::{add_str, add_str_copy, add_string, add_string_string, string};
use crate::lib::string_view::string_view;
use crate::lib::vector::vector;
use rt::{Place as _, Ptr, Text as _};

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
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.text.assign_move(other.text.p());
        self.m().hash = other.hash;
        self.p()
    }

    #[inline]
    pub unsafe fn assign(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.text.assign_str_str_2(other.text.p());
        self.m().hash = other.hash;
        self.p()
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.text.destroy(); }

    #[inline]
    pub unsafe fn eq(&self, other: Ptr<Self>) -> bool { self.hash == other.hash }

    #[inline]
    pub unsafe fn ne(&self, other: Ptr<Self>) -> bool { self.hash != other.hash }
}

impl rt::Destroy for CrashSignature {
    #[inline(always)]
    unsafe fn destroy(this: *mut CrashSignature) { CrashSignature::destroy(&*this) }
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

pub unsafe fn trim(s: string_view) -> string_view {
    while !s.empty() && isspace(*s.front() as u8 as i32) != 0 {
        s.remove_prefix(1);
    }
    while !s.empty() && isspace(*s.back() as u8 as i32) != 0 {
        s.remove_suffix(1);
    }
    s
}

pub unsafe fn lines(ret: Ptr<vector<string_view, allocator<string_view>>>, text: string_view) {
    *ret.m() = vector::new();
    let _lines = rt::guard(ret);
    let mut start: usize = 0;
    while start < text.size() {
        let mut nl = text.find_i8(b'\n' as i8, start);
        if nl == usize::MAX {
            nl = text.size();
        }
        ret.push_back_move(trim(text.substr_i8(start, nl.wrapping_sub(start))));
        start = nl.wrapping_add(1);
    }
    core::mem::forget(_lines);
}

pub unsafe fn basename(ret: Ptr<string>, path: string_view) {
    let slash = path.find_last_of(b'/' as i8, usize::MAX);
    *ret.m() = string::with_string_view(
        if slash == usize::MAX { path } else { path.substr_i8(slash.wrapping_add(1), usize::MAX) },
        rt::zeroed!(allocator<i8>),
    );
}

pub unsafe fn truncated(ret: Ptr<string>, text: string_view, limit: usize) {
    if text.size() <= limit {
        *ret.m() = string::with_string_view(text, rt::zeroed!(allocator<i8>));
        return;
    }
    add_string(
        ret,
        Ptr::to(&mut rt::scoped(string::with_string_view(text.substr_i8(0, limit), rt::zeroed!(allocator<i8>))).0),
        c"...".p(),
    );
}

/// Frames of the crash machinery itself, libc and the sanitizer runtime are
/// not part of the signature.
pub unsafe fn is_noise_frame(function: Ptr<string>, module: string_view) -> bool {
    if function.empty() {
        return true;
    }
    if module.find_str_2(c"libc.so".p(), 0) != usize::MAX
        || module.find_str_2(c"libpthread".p(), 0) != usize::MAX
        || module.find_str_2(c"ld-linux".p(), 0) != usize::MAX
    {
        return true;
    }
    for prefix in rt::values_in(IS_NOISE_FRAME_PREFIXES.p()) {
        if function.compare_usize_value(0, rt::strlen(prefix), prefix) == 0 {
            return true;
        }
    }
    // The DCHECK/CHECK failure helpers between v8_fatal and the real frame.
    if function.starts_with_str(c"v8::base::CheckFailed".p())
        || function.starts_with_str(c"v8::base::internal::PrintCheckOperand".p())
        || function.starts_with_str(c"v8::base::internal::MakeCheckOpString".p())
    {
        return true;
    }
    false
}

pub static IS_NOISE_FRAME_PREFIXES: rt::Const<[Ptr<i8>; 18]> = rt::Const::new([
    Ptr::new(c"v8::base::debug::".as_ptr()),
    Ptr::new(c"v8::base::OS::Abort".as_ptr()),
    Ptr::new(c"v8::base::OS::DebugBreak".as_ptr()),
    Ptr::new(c"V8_Fatal".as_ptr()),
    Ptr::new(c"v8::base::FatalOOM".as_ptr()),
    Ptr::new(c"v8::base::(anonymous namespace)::".as_ptr()),
    Ptr::new(c"v8::V8::FatalProcessOutOfMemory".as_ptr()),
    Ptr::new(c"abort".as_ptr()),
    Ptr::new(c"raise".as_ptr()),
    Ptr::new(c"gsignal".as_ptr()),
    Ptr::new(c"__GI_".as_ptr()),
    Ptr::new(c"__libc_".as_ptr()),
    Ptr::new(c"__restore_rt".as_ptr()),
    Ptr::new(c"__asan".as_ptr()),
    Ptr::new(c"__interceptor".as_ptr()),
    Ptr::new(c"__sanitizer".as_ptr()),
    Ptr::new(c"_start".as_ptr()),
    Ptr::new(c"__libc_start".as_ptr()),
]);

/// Parses one line of a glibc/V8 backtrace:
/// "<module>(<symbol>+0x<off>)[0x<addr>]" or "<module>(<symbol>+0x<off>)
/// [0x<addr>]". Returns false if the line is not a frame. `symbol` may be empty
/// (no symbol for that address).
pub unsafe fn parse_backtrace_frame(line: string_view, module: Ptr<string>, symbol: Ptr<string>) -> bool {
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
    let inner = line.substr_i8(open.wrapping_add(1), close.wrapping_sub(open).wrapping_sub(1));
    let plus = inner.rfind_str_2(c"+0x".p(), usize::MAX);
    if plus == usize::MAX {
        return false;
    }
    module.assign_move(Ptr::to(
        &mut rt::scoped(string::with_string_view(line.substr_i8(0, open), rt::zeroed!(allocator<i8>))).0,
    ));
    symbol.assign_move(Ptr::to(
        &mut rt::scoped(string::with_string_view(inner.substr_i8(0, plus), rt::zeroed!(allocator<i8>))).0,
    ));
    true
}

/// Parses a sanitizer frame: "#3 0x7f... in v8::internal::Foo(...)
/// file.cc:12:3".
pub unsafe fn parse_sanitizer_frame(line: string_view, symbol: Ptr<string>) -> bool {
    if line.empty() || *line.index(0) as u8 != b'#' {
        return false;
    }
    let in_ = line.find_str_2(c" in ".p(), 0);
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
    symbol.assign_move(Ptr::to(
        &mut rt::scoped(string::with_string_view(rest.substr_i8(0, end), rt::zeroed!(allocator<i8>))).0,
    ));
    !symbol.empty()
}

/// Demangles an Itanium C++ symbol and strips the parameter list, so that
/// "_ZN2v88internal6Parser17GetBigIntAsSymbolEv" becomes
/// "v8::internal::Parser::get_bigint_as_symbol". Non-mangled input is returned
/// unchanged (minus a parameter list, if it has one).
pub unsafe fn short_function_name(ret: Ptr<string>, symbol: Ptr<string>) {
    *ret.m() = string::new_copy(symbol);
    let _name = rt::guard(ret);
    if ret.starts_with_str(c"_Z".p()) {
        let mut status: i32 = 0;
        let demangled = Ptr::new(__cxa_demangle(ret.c_str().raw(), ptr::null_mut(), ptr::null_mut(), status.p().raw()));
        if status == 0 && !demangled.is_null() {
            ret.assign_str_2(demangled);
        }
        rt::free(demangled.cast::<rt::c_void>());
    }
    // Strip the parameter list (and anything after it), but keep "operator()".
    let mut paren = ret.find_2(b'(' as i8, 0);
    if paren != usize::MAX {
        if ret.compare_usize_value(paren, 10, c"(anonymous".p()) == 0 {
            let next = ret.find_2(b'(' as i8, paren.wrapping_add(1));
            paren = next;
        } else if paren >= 8 && ret.compare_usize_value(paren - 8, 8, c"operator".p()) == 0 {
            let next = ret.find_2(b'(' as i8, paren.wrapping_add(2));
            paren = next;
        }
        if paren != usize::MAX {
            ret.erase_usize(paren, usize::MAX);
        }
    }
    // Drop a leading return type ("void v8::internal::Foo<int>" ->
    // "v8::internal::Foo<int>"): the last space outside of template arguments
    // separates the two, except for "operator new"/"operator delete".
    let mut depth: i32 = 0;
    let mut last_space: usize = usize::MAX;
    for i in 0..ret.size() {
        if *ret.index_mut(i) as u8 == b'<' {
            depth = depth.wrapping_add(1);
        }
        if *ret.index_mut(i) as u8 == b'>' {
            depth = depth.wrapping_sub(1);
        }
        if *ret.index_mut(i) as u8 == b' ' && depth == 0 {
            last_space = i;
        }
    }
    if last_space != usize::MAX && ret.find_str(c"operator ".p(), 0) == usize::MAX {
        ret.erase_usize(0, last_space.wrapping_add(1));
    }
    core::mem::forget(_name);
}

/// The frames of a V8 "==== C stack trace ====" block (or a sanitizer stack)
/// that name a function, innermost first, already shortened.
pub unsafe fn crash_frames(ret: Ptr<vector<string, allocator<string>>>, stderr_text: Ptr<string>) {
    *ret.m() = vector::new();
    let _frames = rt::guard(ret);
    rt::scoped!(string, module = string::new());
    rt::scoped!(string, symbol = string::new());
    {
        rt::object!(vector<string_view, allocator<string_view>>, range = lines(stderr_text.to_basic_string_view()));
        for line in rt::values(range.begin_mut().__i, range.end_mut().__i) {
            if parse_backtrace_frame(line, module.p(), symbol.p()) {
                rt::object!(string, function = short_function_name(symbol.p()));
                if is_noise_frame(function, module.to_basic_string_view()) {
                    continue;
                }
                ret.push_back_copy_3(function);
            } else if parse_sanitizer_frame(line, symbol.p()) {
                rt::object!(string, function = short_function_name(symbol.p()));
                if is_noise_frame(
                    function,
                    string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData },
                ) {
                    continue;
                }
                ret.push_back_copy_3(function);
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
    ret: Ptr<vector<string, allocator<string>>>,
    frames: Ptr<vector<string, allocator<string>>>,
) {
    rt::object!(counts = MapUsizeString::construct());
    for frame in rt::each(frames.begin().__i, frames.end().__i) {
        let p = counts.index_copy(frame);
        *p.m() = (*p).wrapping_add(1);
    }
    rt::scoped!(vector<string, allocator<string>>, cycle = vector::<string, allocator<string>>::new());
    let mut covered: usize = 0;
    // sorted by name
    let begin = counts.begin_mut();
    let end = counts.end_mut();
    while ne(begin, end) {
        let parts = begin.deref();
        let function = parts.first.p();
        let count = parts.second.p();
        if *count >= MIN_RECURSION_REPEATS {
            cycle.push_back_copy_3(function);
            covered = covered.wrapping_add(*count);
        }
        begin.inc();
    }
    // The recursion has to dominate the (length-limited) trace; a function
    // that merely shows up a few times in a long trace is no recursion.
    if cycle.empty() || covered.wrapping_mul(2) < frames.size() {
        *ret.m() = vector::new();
        return;
    }
    if cycle.size() > MAX_RECURSION_CYCLE_FUNCTIONS {
        cycle.resize_usize(MAX_RECURSION_CYCLE_FUNCTIONS);
    }
    *ret.m() = vector::new_move(cycle.p());
}

impl CrashSignature {
    pub unsafe fn from_execution(ret: Ptr<Self>, execution: Ptr<Execution>) {
        Self::from_output(ret, execution.signal, execution.exit_code, execution.stderr_output.p());
    }

    /// Also exposed for tests: builds the signature from the raw stderr text.
    pub unsafe fn from_output(ret: Ptr<Self>, signal: i32, exit_code: i32, stderr_text: Ptr<string>) {
        *ret.m() = Self::new();
        let _signature = rt::guard(ret);
        rt::object!(vector<string_view, allocator<string_view>>, lines = self::lines(stderr_text.to_basic_string_view()));
        rt::scoped!(string, text = string::new());
        // 1. V8 fatal errors and out-of-memory.
        let mut i: usize = 0;
        while i < lines.size() && text.empty() {
            let line = *lines.index_mut(i);
            let oom_at = line.find(*FROM_OUTPUT_OOM.p(), 0);
            if oom_at != usize::MAX {
                rt::object!(string, t = truncated(trim(line.substr_i8(oom_at.wrapping_add(29), usize::MAX)), 60));
                rt::object!(string, t_2 = add_str(c"oom ".p(), t));
                text.assign_move(t_2);
            } else {
                let js_oom_at = line.find(*JS_OOM.p(), 0);
                if js_oom_at != usize::MAX {
                    rt::object!(
                        string,
                        t = truncated(trim(line.substr_i8(js_oom_at.wrapping_add(32), usize::MAX)), 60)
                    );
                    rt::object!(string, t_2 = add_str(c"oom ".p(), t));
                    text.assign_move(t_2);
                } else if line.find(*JS_INVALID_SIZE.p(), 0) != usize::MAX {
                    text.assign_str_2(c"oom invalid size".p());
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
                            rt::object!(
                                string,
                                t = basename(rest.substr_i8(open + 1, close.wrapping_sub(open).wrapping_sub(1)))
                            );
                            location.assign_move(t);
                        }
                        let first = rest.find_str_2(c" [".p(), 0);
                        rt::object!(string, t = add_str_copy(c"csa ".p(), location.p()));
                        rt::object!(string, t_2 = add_string(t, c" ".p()));
                        rt::object!(string, t_3 = truncated(trim(rest.substr_i8(0, first)), 80));
                        rt::object!(string, t_4 = add_string_string(t_2, t_3));
                        text.assign_move(t_4);
                    } else {
                        let fatal_at = line.find(*FROM_OUTPUT_FATAL.p(), 0);
                        if fatal_at != usize::MAX {
                            let rest = line.substr_i8(fatal_at.wrapping_add(15), usize::MAX);
                            let comma = rest.find_str_2(c", line ".p(), 0);
                            rt::scoped!(string, location = string::new());
                            if comma != usize::MAX {
                                rt::object!(string, t = basename(rest.substr_i8(0, comma)));
                                rt::object!(string, t_2 = add_string(t, c":".p()));
                                rt::scoped!(
                                    string,
                                    t_3 = string::with_string_view(
                                        trim(rest.substr_i8(comma.wrapping_add(7), usize::MAX)),
                                        rt::zeroed!(allocator<i8>)
                                    )
                                );
                                rt::object!(string, t_4 = add_string_string(t_2, t_3.p()));
                                location.assign_move(t_4);
                            } else {
                                location.assign_move(Ptr::to(
                                    &mut rt::scoped(string::with_string_view(trim(rest), rt::zeroed!(allocator<i8>))).0,
                                ));
                            }
                            {
                                rt::object!(string, t = add_str_copy(c"fatal ".p(), location.p()));
                                text.assign_move(t);
                            }
                            // The check that failed usually follows within a few lines.
                            let mut j = i + 1;
                            while j < lines.size() && j < i.wrapping_add(6) {
                                let next = *lines.index_mut(j);
                                let at = next.find(*FROM_OUTPUT_CHECK.p(), 0);
                                if at != usize::MAX {
                                    {
                                        rt::object!(
                                            string,
                                            t = truncated(trim(next.substr_i8(at.wrapping_add(13), usize::MAX)), 80)
                                        );
                                        rt::object!(string, t_2 = add_str(c" ".p(), t));
                                        text.add_assign(t_2);
                                    }
                                    break;
                                }
                                if next.find_str_2(c"Sandbox violation".p(), 0) != usize::MAX
                                    || next.find_str_2(c"sandbox violation".p(), 0) != usize::MAX
                                {
                                    text.add_assign_2(c" sandbox violation".p());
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
        if text.empty() {
            for line in rt::values(lines.begin_mut().__i, lines.end_mut().__i) {
                let pos = line.find_str_2(c"ERROR: ".p(), 0);
                if pos == usize::MAX {
                    continue;
                }
                let rest = line.substr_i8(pos.wrapping_add(7), usize::MAX);
                let colon = rest.find_str_2(c": ".p(), 0);
                if colon == usize::MAX {
                    continue;
                }
                let tool = rest.substr_i8(0, colon);
                if tool.find_str_2(c"Sanitizer".p(), 0) == usize::MAX {
                    continue;
                }
                let mut kind = rest.substr_i8(colon.wrapping_add(2), usize::MAX);
                let space = kind.find_i8(b' ' as i8, 0);
                if space != usize::MAX {
                    kind = kind.substr_i8(0, space);
                }
                {
                    rt::scoped!(string, t = string::with_string_view(kind, rt::zeroed!(allocator<i8>)));
                    rt::object!(string, t_2 = add_str(c"asan ".p(), t.p()));
                    text.assign_move(t_2);
                }
                rt::object!(vector<string, allocator<string>>, frames = crash_frames(stderr_text));
                if !frames.empty() {
                    rt::object!(string, t = add_str_copy(c" ".p(), frames.index_mut(0)));
                    text.add_assign(t);
                }
                break;
            }
        }
        // 3. Signals with a stack trace.
        if text.empty() {
            rt::object!(string, head = string_printf(c"sig%d".p(), rt::va!(signal)));
            for line in rt::values(lines.begin_mut().__i, lines.end_mut().__i) {
                let pos = line.find(*FROM_OUTPUT_SIGNAL.p(), 0);
                if pos == usize::MAX {
                    continue;
                }
                let rest = line.substr_i8(pos.wrapping_add(16), usize::MAX);
                // "11 SEGV_MAPERR 000000000000" -> "sig11 SEGV_MAPERR" (the address is
                // not part of the signature).
                let space = rest.find_i8(b' ' as i8, 0);
                if space != usize::MAX {
                    let mut code = rest.substr_i8(space.wrapping_add(1), usize::MAX);
                    let end = code.find_i8(b' ' as i8, 0);
                    if end != usize::MAX {
                        code = code.substr_i8(0, end);
                    }
                    rt::scoped!(string, t = string::with_string_view(code, rt::zeroed!(allocator<i8>)));
                    rt::object!(string, t_2 = add_str(c" ".p(), t.p()));
                    head.add_assign(t_2);
                }
                break;
            }
            rt::object!(vector<string, allocator<string>>, frames = crash_frames(stderr_text));
            text.assign_str_str_2(head);
            rt::object!(vector<string, allocator<string>>, cycle = recursion_cycle(frames));
            if !cycle.empty() {
                text.add_assign_2(c" stack-overflow".p());
                let mut i: usize = 0;
                while i < cycle.size() {
                    {
                        rt::object!(
                            string,
                            t = add_str_copy(if i == 0 { c" ".p() } else { c" | ".p() }, cycle.index_mut(i))
                        );
                        text.add_assign(t);
                    }
                    i += 1;
                }
            }
            let mut i: usize = 0;
            while cycle.empty() && i < frames.size() && i < 3 {
                {
                    rt::object!(
                        string,
                        t = add_str_copy(if i == 0 { c" ".p() } else { c" < ".p() }, frames.index_mut(i))
                    );
                    text.add_assign(t);
                }
                i += 1;
            }
            if signal == 0 && frames.empty() {
                rt::object!(string, t = string_printf(c"exit%d".p(), rt::va!(exit_code)));
                text.assign_move(t);
            }
        }
        ret.text.assign_str_str_2(text.p());
        ret.m().hash = fnv1a(text.to_basic_string_view());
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
    header: Ptr<string>,
    scripts: Ptr<vector<string, allocator<string>>>,
    bundle: Ptr<string>,
) -> bool {
    if header.find_str(BUNDLE_MARKER_PREFIX.p().cast(), 0) != usize::MAX {
        return false;
    }
    // d8 accepts only white space and comments before the first marker.
    let mut start: usize = 0;
    while start < header.size() {
        let mut end = header.find_2(b'\n' as i8, start);
        if end == usize::MAX {
            end = header.size();
        }
        if end > start && header.compare_usize_value(start, 2, c"//".p()) != 0 {
            return false;
        }
        start = end.wrapping_add(1);
    }
    for script in rt::each(scripts.begin().__i, scripts.end().__i) {
        if script.find_str(BUNDLE_MARKER_PREFIX.p().cast(), 0) != usize::MAX {
            return false;
        }
    }
    bundle.assign_string(header);
    if !bundle.empty() && *bundle.back_mut() as u8 != b'\n' {
        bundle.push_back(b'\n' as i8);
    }
    for script in rt::each(scripts.begin().__i, scripts.end().__i) {
        bundle.append_i8(BUNDLE_SCRIPT_MARKER.p().cast()).append_i8(c"\n".p()).append(script);
        if script.empty() || *script.back() as u8 != b'\n' {
            bundle.push_back(b'\n' as i8);
        }
    }
    true
}
