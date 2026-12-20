// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/engine/crash.cc, experimental/redline/engine/crash.h

use crate::experimental::redline::base::log::string_printf;
use crate::experimental::redline::exec::execution::Execution;
use crate::imports::__cxa_demangle;
use crate::lib::ctype::isspace;
use crate::lib::map::{MapUsizeString, __map_iterator, ne};
use crate::lib::memory::allocator;
use crate::lib::string::{CharTraitsI8, add_move_move, add_move_str, add_str, add_str_move, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::tree::{TreeIteratorUsizeString, __tree_node};
use crate::lib::utility::PairStringBasicStringConstUsize;
use crate::lib::vector::{VectorStringAllocator, VectorStringViewAllocator};
use crate::opaque::ValueTypeUsize;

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
    pub text: basic_string<i8>,
    pub hash: usize,
}

impl CrashSignature {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <basic_string<i8>>::construct(&raw mut (*this).text);
        (*this).hash = 0;
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *const Self) -> *mut Self {
        <basic_string<i8>>::assign_str_str_2(&raw mut (*this).text, &raw const (*p1).text);
        (*this).hash = (*p1).hash;
        this
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self {
        <basic_string<i8>>::assign_move(&raw mut (*this).text, &raw mut (*p1).text);
        (*this).hash = (*p1).hash;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { <basic_string<i8>>::destroy(&raw mut (*this).text); }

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

pub unsafe fn fnv1a(text: basic_string_view<i8, CharTraitsI8>) -> usize {
    let mut hash: usize = 0xcbf29ce484222325;
    for ch in rt::values(text.begin().__i, text.end().__i) {
        let c = ch as u8;
        hash ^= c as usize;
        hash = hash.wrapping_mul(0x100000001b3);
    }
    hash
}

pub unsafe fn trim(mut s: basic_string_view<i8, CharTraitsI8>) -> basic_string_view<i8, CharTraitsI8> {
    while !s.empty() && isspace(*s.front() as u8 as i32) != 0 {
        basic_string_view::<i8, CharTraitsI8>::remove_prefix(&raw mut s, 1);
    }
    while !s.empty() && isspace(*s.back() as u8 as i32) != 0 {
        basic_string_view::<i8, CharTraitsI8>::remove_suffix(&raw mut s, 1);
    }
    s
}

pub unsafe fn lines(ret: *mut VectorStringViewAllocator, text: basic_string_view<i8, CharTraitsI8>) {
    *ret = VectorStringViewAllocator::new();
    let _lines = rt::guard(ret);
    let mut start: usize = 0;
    while start < text.size() {
        let mut nl = text.find_i8(b'\n' as i8, start);
        if nl == usize::MAX {
            nl = text.size();
        }
        VectorStringViewAllocator::push_back_move_move(ret, trim(text.substr_i8(start, nl.wrapping_sub(start))));
        start = nl.wrapping_add(1);
    }
    core::mem::forget(_lines);
}

pub unsafe fn basename(ret: *mut basic_string<i8>, path: basic_string_view<i8, CharTraitsI8>) {
    let slash = path.find_last_of(b'/' as i8, usize::MAX);
    <basic_string<i8>>::construct_with_t(
        ret,
        if slash == usize::MAX { path } else { path.substr_i8(slash + 1, usize::MAX) },
        rt::zeroed!(allocator<i8>),
    );
}

pub unsafe fn truncated(ret: *mut basic_string<i8>, text: basic_string_view<i8, CharTraitsI8>, limit: usize) {
    if text.size() <= limit {
        <basic_string<i8>>::construct_with_t(ret, text, rt::zeroed!(allocator<i8>));
        return;
    }
    {
        rt::temp!(t, basic_string<i8>);
        <basic_string<i8>>::construct_with_t(t.p(), text.substr_i8(0, limit), rt::zeroed!(allocator<i8>));
        add_move_str(ret, t.live(), c"...".as_ptr());
    }
}

/// Frames of the crash machinery itself, libc and the sanitizer runtime are
/// not part of the signature.
pub unsafe fn is_noise_frame(function: *const basic_string<i8>, module: basic_string_view<i8, CharTraitsI8>) -> bool {
    if <basic_string<i8>>::empty(function) {
        return true;
    }
    if module.find_str_2(c"libc.so".as_ptr(), 0) != usize::MAX
        || module.find_str_2(c"libpthread".as_ptr(), 0) != usize::MAX
        || module.find_str_2(c"ld-linux".as_ptr(), 0) != usize::MAX
    {
        return true;
    }
    for prefix in rt::values_in(IS_NOISE_FRAME_PREFIXES.p()) {
        if <basic_string<i8>>::compare_usize_s(function, 0, rt::strlen(prefix), prefix) == 0 {
            return true;
        }
    }
    // The DCHECK/CHECK failure helpers between v8_fatal and the real frame.
    if <basic_string<i8>>::starts_with_str(function, c"v8::base::CheckFailed".as_ptr())
        || <basic_string<i8>>::starts_with_str(function, c"v8::base::internal::PrintCheckOperand".as_ptr())
        || <basic_string<i8>>::starts_with_str(function, c"v8::base::internal::MakeCheckOpString".as_ptr())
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
pub unsafe fn parse_backtrace_frame(
    line: basic_string_view<i8, CharTraitsI8>,
    module: *mut basic_string<i8>,
    symbol: *mut basic_string<i8>,
) -> bool {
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
    {
        rt::temp!(t, basic_string<i8>);
        <basic_string<i8>>::construct_with_t(t.p(), line.substr_i8(0, open), rt::zeroed!(allocator<i8>));
        <basic_string<i8>>::assign_move(module, t.live());
    }
    {
        rt::temp!(t, basic_string<i8>);
        <basic_string<i8>>::construct_with_t(t.p(), inner.substr_i8(0, plus), rt::zeroed!(allocator<i8>));
        <basic_string<i8>>::assign_move(symbol, t.live());
    }
    true
}

/// Parses a sanitizer frame: "#3 0x7f... in v8::internal::Foo(...)
/// file.cc:12:3".
pub unsafe fn parse_sanitizer_frame(line: basic_string_view<i8, CharTraitsI8>, symbol: *mut basic_string<i8>) -> bool {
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
    {
        rt::temp!(t, basic_string<i8>);
        <basic_string<i8>>::construct_with_t(t.p(), rest.substr_i8(0, end), rt::zeroed!(allocator<i8>));
        <basic_string<i8>>::assign_move(symbol, t.live());
    }
    !<basic_string<i8>>::empty(symbol)
}

/// Demangles an Itanium C++ symbol and strips the parameter list, so that
/// "_ZN2v88internal6Parser17GetBigIntAsSymbolEv" becomes
/// "v8::internal::Parser::get_bigint_as_symbol". Non-mangled input is returned
/// unchanged (minus a parameter list, if it has one).
pub unsafe fn short_function_name(ret: *mut basic_string<i8>, symbol: *const basic_string<i8>) {
    <basic_string<i8>>::construct_copy(ret, symbol);
    let _name = rt::guard(ret);
    if <basic_string<i8>>::starts_with_str(ret, c"_Z".as_ptr()) {
        let mut status: i32 = 0;
        let demangled = __cxa_demangle(
            <basic_string<i8>>::c_str(ret),
            std::ptr::null_mut::<i8>(),
            std::ptr::null_mut::<usize>(),
            &raw mut status,
        );
        if status == 0 && !demangled.is_null() {
            <basic_string<i8>>::assign_str_2(ret, demangled);
        }
        rt::free(demangled as *mut rt::c_void);
    }
    // Strip the parameter list (and anything after it), but keep "operator()".
    let mut paren = <basic_string<i8>>::find_2(ret, b'(' as i8, 0);
    if paren != usize::MAX {
        if <basic_string<i8>>::compare_usize_s(ret, paren, 10, c"(anonymous".as_ptr()) == 0 {
            let next = <basic_string<i8>>::find_2(ret, b'(' as i8, paren.wrapping_add(1));
            paren = next;
        } else if paren >= 8 && <basic_string<i8>>::compare_usize_s(ret, paren - 8, 8, c"operator".as_ptr()) == 0 {
            let next = <basic_string<i8>>::find_2(ret, b'(' as i8, paren.wrapping_add(2));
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
    for i in 0..<basic_string<i8>>::size(ret) {
        if *<basic_string<i8>>::index_mut(ret, i) as u8 == b'<' {
            depth = depth.wrapping_add(1);
        }
        if *<basic_string<i8>>::index_mut(ret, i) as u8 == b'>' {
            depth = depth.wrapping_sub(1);
        }
        if *<basic_string<i8>>::index_mut(ret, i) as u8 == b' ' && depth == 0 {
            last_space = i;
        }
    }
    if last_space != usize::MAX && <basic_string<i8>>::find_str(ret, c"operator ".as_ptr(), 0) == usize::MAX {
        <basic_string<i8>>::erase_usize(ret, 0, last_space + 1);
    }
    core::mem::forget(_name);
}

/// The frames of a V8 "==== C stack trace ====" block (or a sanitizer stack)
/// that name a function, innermost first, already shortened.
pub unsafe fn crash_frames(ret: *mut VectorStringAllocator, stderr_text: *const basic_string<i8>) {
    *ret = VectorStringAllocator::new();
    let _frames = rt::guard(ret);
    rt::object!(basic_string<i8>, module = <basic_string<i8>>::construct());
    rt::object!(basic_string<i8>, symbol = <basic_string<i8>>::construct());
    {
        rt::object!(VectorStringViewAllocator, range = lines(<basic_string<i8>>::to_string_view(stderr_text)));
        for line in rt::values(VectorStringViewAllocator::begin(range).__i, VectorStringViewAllocator::end(range).__i) {
            if parse_backtrace_frame(line, module, symbol) {
                rt::object!(basic_string<i8>, function = short_function_name(symbol));
                if is_noise_frame(function, <basic_string<i8>>::to_string_view(module)) {
                    continue;
                }
                VectorStringAllocator::push_back_string_basic_string_2(ret, function);
            } else if parse_sanitizer_frame(line, symbol) {
                rt::object!(basic_string<i8>, function = short_function_name(symbol));
                if is_noise_frame(
                    function,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: rt::EMPTY.as_ptr(),
                        __size: 0,
                        _of: std::marker::PhantomData,
                    },
                ) {
                    continue;
                }
                VectorStringAllocator::push_back_string_basic_string_2(ret, function);
            }
        }
    }
    core::mem::forget(_frames);
}

/// The functions of a recursion that fills the trace: those appearing at least
/// MIN_RECURSION_REPEATS times, sorted by name (so the result does not depend
/// on where the stack ran out), at most MAX_RECURSION_CYCLE_FUNCTIONS of them.
/// Empty unless they make up at least half of the frames.
pub unsafe fn recursion_cycle(ret: *mut VectorStringAllocator, frames: *const VectorStringAllocator) {
    rt::object!(counts = MapUsizeString::construct());
    for frame in rt::each(VectorStringAllocator::begin_const(frames).__i, VectorStringAllocator::end_const(frames).__i)
    {
        let p = MapUsizeString::index(counts, frame);
        *p = (*p).wrapping_add(1);
    }
    rt::scoped!(VectorStringAllocator, cycle = VectorStringAllocator::new());
    let mut covered: usize = 0;
    // sorted by name
    let mut begin = MapUsizeString::begin(counts);
    let end = MapUsizeString::end(counts);
    while ne::<basic_string<i8>, usize, __tree_node<ValueTypeUsize, PairStringBasicStringConstUsize>>(begin, end) {
        let parts = __map_iterator::<TreeIteratorUsizeString>::deref(&raw const begin)
            as *const PairStringBasicStringConstUsize;
        let function = &raw const (*parts).first;
        let count = &raw const (*parts).second;
        if *count >= MIN_RECURSION_REPEATS {
            VectorStringAllocator::push_back_string_basic_string_2(&raw mut cycle, function);
            covered = covered.wrapping_add(*count);
        }
        __map_iterator::<TreeIteratorUsizeString>::inc(&raw mut begin);
    }
    // The recursion has to dominate the (length-limited) trace; a function
    // that merely shows up a few times in a long trace is no recursion.
    if VectorStringAllocator::empty(&raw const cycle) || covered.wrapping_mul(2) < VectorStringAllocator::size(frames) {
        *ret = VectorStringAllocator::new();
        return;
    }
    if VectorStringAllocator::size(&raw const cycle) > MAX_RECURSION_CYCLE_FUNCTIONS {
        VectorStringAllocator::resize_usize_3(&raw mut cycle, MAX_RECURSION_CYCLE_FUNCTIONS);
    }
    *ret = VectorStringAllocator::new_move(&raw mut cycle);
}

impl CrashSignature {
    pub unsafe fn from_execution(ret: *mut Self, execution: *const Execution) {
        Self::from_output(ret, (*execution).signal, (*execution).exit_code, &raw const (*execution).stderr_output);
    }

    /// Also exposed for tests: builds the signature from the raw stderr text.
    pub unsafe fn from_output(ret: *mut Self, signal: i32, exit_code: i32, stderr_text: *const basic_string<i8>) {
        Self::construct(ret);
        let _signature = rt::guard(ret);
        rt::object!(VectorStringViewAllocator, lines = self::lines(<basic_string<i8>>::to_string_view(stderr_text)));
        rt::object!(basic_string<i8>, text = <basic_string<i8>>::construct());
        // 1. V8 fatal errors and out-of-memory.
        let mut i: usize = 0;
        while i < VectorStringViewAllocator::size(lines) && <basic_string<i8>>::empty(text) {
            let line = *VectorStringViewAllocator::index(lines, i);
            let oom_at = line.find(*FROM_OUTPUT_OOM.p(), 0);
            if oom_at != usize::MAX {
                {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    add_str_move(t_2.p(), c"oom ".as_ptr(), {
                        truncated(t.p(), trim(line.substr_i8(oom_at.wrapping_add(29), usize::MAX)), 60);
                        t.live()
                    });
                    <basic_string<i8>>::assign_move(text, t_2.live());
                }
            } else {
                let js_oom_at = line.find(*JS_OOM.p(), 0);
                if js_oom_at != usize::MAX {
                    {
                        rt::temp!(t, basic_string<i8>);
                        rt::temp!(t_2, basic_string<i8>);
                        add_str_move(t_2.p(), c"oom ".as_ptr(), {
                            truncated(t.p(), trim(line.substr_i8(js_oom_at.wrapping_add(32), usize::MAX)), 60);
                            t.live()
                        });
                        <basic_string<i8>>::assign_move(text, t_2.live());
                    }
                } else if line.find(*JS_INVALID_SIZE.p(), 0) != usize::MAX {
                    <basic_string<i8>>::assign_str_2(text, c"oom invalid size".as_ptr());
                } else {
                    let csa_at = line.find(*CSA_DCHECK.p(), 0);
                    if csa_at != usize::MAX {
                        // "abort: CSA_DCHECK failed: MESSAGE [FILE:LINE] [FILE:LINE] ...". The
                        // last location is the generated builtin. Without it, every failed
                        // CSA_DCHECK gets the same signal signature.
                        let rest = line.substr_i8(csa_at.wrapping_add(26), usize::MAX);
                        let open = rest.rfind_i8(b'[' as i8, usize::MAX);
                        let close = rest.rfind_i8(b']' as i8, usize::MAX);
                        rt::object!(basic_string<i8>, location = <basic_string<i8>>::construct());
                        if open != usize::MAX && close != usize::MAX && close > open {
                            {
                                rt::temp!(t, basic_string<i8>);
                                basename(t.p(), rest.substr_i8(open + 1, close.wrapping_sub(open).wrapping_sub(1)));
                                <basic_string<i8>>::assign_move(location, t.live());
                            }
                        }
                        let first = rest.find_str_2(c" [".as_ptr(), 0);
                        {
                            rt::temp!(t, basic_string<i8>);
                            rt::temp!(t_2, basic_string<i8>);
                            rt::temp!(t_3, basic_string<i8>);
                            rt::temp!(t_4, basic_string<i8>);
                            add_move_move(
                                t_4.p(),
                                {
                                    add_move_str(
                                        t_2.p(),
                                        {
                                            add_str(t.p(), c"csa ".as_ptr(), location);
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
                            <basic_string<i8>>::assign_move(text, t_4.live());
                        }
                    } else {
                        let fatal_at = line.find(*FROM_OUTPUT_FATAL.p(), 0);
                        if fatal_at != usize::MAX {
                            let rest = line.substr_i8(fatal_at.wrapping_add(15), usize::MAX);
                            let comma = rest.find_str_2(c", line ".as_ptr(), 0);
                            rt::object!(basic_string<i8>, location = <basic_string<i8>>::construct());
                            if comma != usize::MAX {
                                {
                                    rt::temp!(t, basic_string<i8>);
                                    rt::temp!(t_2, basic_string<i8>);
                                    rt::temp!(t_3, basic_string<i8>);
                                    rt::temp!(t_4, basic_string<i8>);
                                    add_move_move(
                                        t_4.p(),
                                        {
                                            add_move_str(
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
                                            <basic_string<i8>>::construct_with_t(
                                                t_3.p(),
                                                trim(rest.substr_i8(comma.wrapping_add(7), usize::MAX)),
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t_3.live()
                                        },
                                    );
                                    <basic_string<i8>>::assign_move(location, t_4.live());
                                }
                            } else {
                                {
                                    rt::temp!(t, basic_string<i8>);
                                    <basic_string<i8>>::construct_with_t(t.p(), trim(rest), rt::zeroed!(allocator<i8>));
                                    <basic_string<i8>>::assign_move(location, t.live());
                                }
                            }
                            {
                                rt::temp!(t, basic_string<i8>);
                                add_str(t.p(), c"fatal ".as_ptr(), location);
                                <basic_string<i8>>::assign_move(text, t.live());
                            }
                            // The check that failed usually follows within a few lines.
                            let mut j = i + 1;
                            while j < VectorStringViewAllocator::size(lines) && j < i.wrapping_add(6) {
                                let next = *VectorStringViewAllocator::index(lines, j);
                                let at = next.find(*FROM_OUTPUT_CHECK.p(), 0);
                                if at != usize::MAX {
                                    {
                                        rt::temp!(t, basic_string<i8>);
                                        rt::temp!(t_2, basic_string<i8>);
                                        add_str_move(t_2.p(), c" ".as_ptr(), {
                                            truncated(t.p(), trim(next.substr_i8(at.wrapping_add(13), usize::MAX)), 80);
                                            t.live()
                                        });
                                        <basic_string<i8>>::add_assign(text, t_2.live());
                                    }
                                    break;
                                }
                                if next.find_str_2(c"Sandbox violation".as_ptr(), 0) != usize::MAX
                                    || next.find_str_2(c"sandbox violation".as_ptr(), 0) != usize::MAX
                                {
                                    <basic_string<i8>>::add_assign_2(text, c" sandbox violation".as_ptr());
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
        if <basic_string<i8>>::empty(text) {
            for line in
                rt::values(VectorStringViewAllocator::begin(lines).__i, VectorStringViewAllocator::end(lines).__i)
            {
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
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    add_str_move(t_2.p(), c"asan ".as_ptr(), {
                        <basic_string<i8>>::construct_with_t(t.p(), kind, rt::zeroed!(allocator<i8>));
                        t.live()
                    });
                    <basic_string<i8>>::assign_move(text, t_2.live());
                }
                rt::object!(VectorStringAllocator, frames = crash_frames(stderr_text));
                if !VectorStringAllocator::empty(frames) {
                    {
                        rt::temp!(t, basic_string<i8>);
                        add_str(t.p(), c" ".as_ptr(), VectorStringAllocator::index(frames, 0));
                        <basic_string<i8>>::add_assign(text, t.live());
                    }
                }
                break;
            }
        }
        // 3. Signals with a stack trace.
        if <basic_string<i8>>::empty(text) {
            rt::object!(basic_string<i8>, head = string_printf(c"sig%d".as_ptr(), rt::va!(signal)));
            for line in
                rt::values(VectorStringViewAllocator::begin(lines).__i, VectorStringViewAllocator::end(lines).__i)
            {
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
                        rt::temp!(t, basic_string<i8>);
                        rt::temp!(t_2, basic_string<i8>);
                        add_str_move(t_2.p(), c" ".as_ptr(), {
                            <basic_string<i8>>::construct_with_t(t.p(), code, rt::zeroed!(allocator<i8>));
                            t.live()
                        });
                        <basic_string<i8>>::add_assign(head, t_2.live());
                    }
                }
                break;
            }
            rt::object!(VectorStringAllocator, frames = crash_frames(stderr_text));
            <basic_string<i8>>::assign_str_str_2(text, head);
            rt::object!(VectorStringAllocator, cycle = recursion_cycle(frames));
            if !VectorStringAllocator::empty(cycle) {
                <basic_string<i8>>::add_assign_2(text, c" stack-overflow".as_ptr());
                let mut i: usize = 0;
                while i < VectorStringAllocator::size(cycle) {
                    {
                        rt::temp!(t, basic_string<i8>);
                        add_str(
                            t.p(),
                            if i == 0 { c" ".as_ptr() } else { c" | ".as_ptr() },
                            VectorStringAllocator::index(cycle, i),
                        );
                        <basic_string<i8>>::add_assign(text, t.live());
                    }
                    i += 1;
                }
            }
            let mut i: usize = 0;
            while VectorStringAllocator::empty(cycle) && i < VectorStringAllocator::size(frames) && i < 3 {
                {
                    rt::temp!(t, basic_string<i8>);
                    add_str(
                        t.p(),
                        if i == 0 { c" ".as_ptr() } else { c" < ".as_ptr() },
                        VectorStringAllocator::index(frames, i),
                    );
                    <basic_string<i8>>::add_assign(text, t.live());
                }
                i += 1;
            }
            if signal == 0 && VectorStringAllocator::empty(frames) {
                {
                    rt::temp!(t, basic_string<i8>);
                    string_printf(t.p(), c"exit%d".as_ptr(), rt::va!(exit_code));
                    <basic_string<i8>>::assign_move(text, t.live());
                }
            }
        }
        <basic_string<i8>>::assign_str_str_2(&raw mut (*ret).text, text);
        (*ret).hash = fnv1a(<basic_string<i8>>::to_string_view(text));
        core::mem::forget(_signature);
    }
}

pub static FROM_OUTPUT_FATAL: rt::Const<basic_string_view<i8, CharTraitsI8>> =
    rt::Const::new(basic_string_view::<i8, CharTraitsI8> {
        __data: c"Fatal error in ".as_ptr(),
        __size: 15,
        _of: std::marker::PhantomData,
    });

pub static FROM_OUTPUT_OOM: rt::Const<basic_string_view<i8, CharTraitsI8>> =
    rt::Const::new(basic_string_view::<i8, CharTraitsI8> {
        __data: c"Fatal process out of memory: ".as_ptr(),
        __size: 29,
        _of: std::marker::PhantomData,
    });

pub static JS_OOM: rt::Const<basic_string_view<i8, CharTraitsI8>> =
    rt::Const::new(basic_string_view::<i8, CharTraitsI8> {
        __data: c"Fatal JavaScript out of memory: ".as_ptr(),
        __size: 32,
        _of: std::marker::PhantomData,
    });

pub static JS_INVALID_SIZE: rt::Const<basic_string_view<i8, CharTraitsI8>> =
    rt::Const::new(basic_string_view::<i8, CharTraitsI8> {
        __data: c"Fatal JavaScript invalid size error".as_ptr(),
        __size: 35,
        _of: std::marker::PhantomData,
    });

pub static CSA_DCHECK: rt::Const<basic_string_view<i8, CharTraitsI8>> =
    rt::Const::new(basic_string_view::<i8, CharTraitsI8> {
        __data: c"abort: CSA_DCHECK failed: ".as_ptr(),
        __size: 26,
        _of: std::marker::PhantomData,
    });

pub static FROM_OUTPUT_CHECK: rt::Const<basic_string_view<i8, CharTraitsI8>> =
    rt::Const::new(basic_string_view::<i8, CharTraitsI8> {
        __data: c"heck failed: ".as_ptr(),
        __size: 13,
        _of: std::marker::PhantomData,
    });

pub static FROM_OUTPUT_SIGNAL: rt::Const<basic_string_view<i8, CharTraitsI8>> =
    rt::Const::new(basic_string_view::<i8, CharTraitsI8> {
        __data: c"Received signal ".as_ptr(),
        __size: 16,
        _of: std::marker::PhantomData,
    });

/// Makes a d8 bundle with one script part for each of `scripts`, in their
/// order. `d8 --bundle-reprl` runs each part in the same way as one REPRL
/// execution. Thus the bundle reproduces a crash that needs the earlier
/// programs of its target in one file. Each line of `header` must be a "//"
/// comment. Returns false if a script or the header contains
/// BUNDLE_MARKER_PREFIX, or if a header line is not a comment.
pub unsafe fn make_reprl_bundle(
    header: *const basic_string<i8>,
    scripts: *const VectorStringAllocator,
    bundle: *mut basic_string<i8>,
) -> bool {
    if <basic_string<i8>>::find_str(header, BUNDLE_MARKER_PREFIX.p() as *const i8, 0) != usize::MAX {
        return false;
    }
    // d8 accepts only white space and comments before the first marker.
    let mut start: usize = 0;
    while start < <basic_string<i8>>::size(header) {
        let mut end = <basic_string<i8>>::find_2(header, b'\n' as i8, start);
        if end == usize::MAX {
            end = <basic_string<i8>>::size(header);
        }
        if end > start && <basic_string<i8>>::compare_usize_s(header, start, 2, c"//".as_ptr()) != 0 {
            return false;
        }
        start = end.wrapping_add(1);
    }
    for script in
        rt::each(VectorStringAllocator::begin_const(scripts).__i, VectorStringAllocator::end_const(scripts).__i)
    {
        if <basic_string<i8>>::find_str(script, BUNDLE_MARKER_PREFIX.p() as *const i8, 0) != usize::MAX {
            return false;
        }
    }
    <basic_string<i8>>::assign_string(bundle, header);
    if !<basic_string<i8>>::empty(bundle) && *<basic_string<i8>>::back(bundle) as u8 != b'\n' {
        <basic_string<i8>>::push_back(bundle, b'\n' as i8);
    }
    for script in
        rt::each(VectorStringAllocator::begin_const(scripts).__i, VectorStringAllocator::end_const(scripts).__i)
    {
        <basic_string<i8>>::append(
            <basic_string<i8>>::append_i8(
                <basic_string<i8>>::append_i8(bundle, BUNDLE_SCRIPT_MARKER.p() as *const i8),
                c"\n".as_ptr(),
            ),
            script,
        );
        if <basic_string<i8>>::empty(script) || *<basic_string<i8>>::back_const(script) as u8 != b'\n' {
            <basic_string<i8>>::push_back(bundle, b'\n' as i8);
        }
    }
    true
}
