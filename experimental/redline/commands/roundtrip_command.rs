// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/commands/roundtrip_command.cc

use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::experimental::redline::base::json_parser::Construct;
use crate::experimental::redline::fast::scope::RenameScope;
use crate::imports::{__errno_location, remove, stderr, strerror};
use crate::lib::atomic::{AtomicBaseTrue, AtomicUsize, MEMORY_ORDER_SEQ_CST};
use crate::lib::ctype::{isdigit, isspace};
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::{allocator, make_unique_2};
use crate::lib::string::{
    CharTraitsI8, add_move, add_move_move, add_move_str, add_str, add_str_move, add_str_string, basic_string, eq,
    eq_str,
};
use crate::lib::string_view::basic_string_view;
use crate::lib::vector::{VectorFileResult, VectorStringAllocator};
#[cfg(feature = "redline")]
use crate::experimental::redline::base::file_util::{
    base_name, file_exists, list_files, make_directories, read_file_to_string, write_string_to_file,
};
#[cfg(feature = "redline")]
use crate::experimental::redline::base::flags::Flags;
#[cfg(feature = "redline")]
use crate::experimental::redline::base::json::{JsonObject, JsonlWriter};
#[cfg(feature = "redline")]
use crate::experimental::redline::base::log::{LogLevel, log, redline_error, string_printf};
#[cfg(feature = "redline")]
use crate::experimental::redline::base::subprocess::{SubprocessResult, run_subprocess};
#[cfg(feature = "redline")]
use crate::experimental::redline::base::time_util::Stopwatch;
#[cfg(feature = "redline")]
use crate::experimental::redline::base::v8_runtime::{SyntaxChecker, initialize_v8};
#[cfg(feature = "redline")]
use crate::experimental::redline::commands::command::{Command, EXIT_FAILURE, EXIT_OK, EXIT_USAGE};
#[cfg(feature = "redline")]
use crate::experimental::redline::copies::lib::mutex::scoped_lock;
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::ast::{Node, count_nodes};
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::parser::{ParseError, ParseOptions, Parser};
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::printer::{PrintOptions, print};
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::scope::{ScopeAnalysis, rename_all_bindings};
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::tree::Tree;
#[cfg(feature = "redline")]
use crate::lib::memory::{UniquePtrScopeAnalysis, UniquePtrSyntaxChecker, UniquePtrTree};
#[cfg(feature = "v8")]
use crate::imports::{fputs, getenv, join, mkdtemp, rmdir};
#[cfg(feature = "v8")]
use crate::lib::algorithm::shuffle;
#[cfg(feature = "v8")]
use crate::lib::mutex::mutex;
#[cfg(feature = "v8")]
use crate::lib::random::MersenneTwisterEngine64;
#[cfg(feature = "v8")]
use crate::lib::vector::VectorThread;
#[cfg(feature = "v8")]
use crate::src::copies::lib::algorithm::sort_string;

// "redline roundtrip": measures how faithfully the FAST frontend handles real
// JavaScript. For every input file it answers, in this order:
//
//   1. Does V8 accept the file?  (in-process v8::ScriptCompiler, no execution)
//   2. Do we accept the file?    (fast::Parser)
//   3. Does printing round-trip? (print -> reparse -> print is a fixpoint)
//   4. Does V8 accept the printed program?
//   5. Does the printed program behave like the original? (both run on d8,
//      exit status + stdout + error lines compared; flaky inputs detected by
//      re-running the original)
//
// The verdict per file is one of the categories below; the summary reports
// counts and the key metrics: the false-reject rate (V8 accepts, we don't)
// and the semantic round-trip rate.

pub static LOG: rt::Const<*const i8> = rt::Const::new(c"roundtrip".as_ptr());

pub static USAGE: rt::Const<[i8; 1969]> = rt::Const::new(rt::chars(b"usage: redline roundtrip [flags] [--dir=DIR,...] [FILE...]\n\nParses every .js file, prints it back and checks (a) that V8 and the\nFAST parser agree on what is valid, (b) that printing is a fixpoint,\n(c) that V8 accepts the printed program and (d) that original and\nprinted program behave identically on d8.\n\ninput selection:\n  --dir=DIR,...         directories to scan recursively\n  --suffix=.js          file suffix to pick (default .js)\n  --max-files=N         only the first N files (after sorting)\n  --sample=N --seed=S   a random sample of N files instead\n\nchecks:\n  --rename[=all]        alpha-rename all variables (or also functions\n                        and classes) before printing: tests the scope\n                        analysis, since behaviour must not change\n  --no-v8-check         skip the in-process V8 syntax oracle\n  --no-run              skip the behavioural comparison on d8\n  --v8-flags=\"...\"      flags for the in-process V8 (default\n                        --allow-natives-syntax --js-staging --js-decorators)\n\nbehavioural comparison:\n  --d8=PATH             d8 to run (default out/x64.release/d8, $REDLINE_D8)\n  --d8-args=\"...\"       d8 flags (default --allow-natives-syntax); the\n                        '// Flags:' lines of each test are added\n  --preload=FILE,...    scripts loaded before each test (default:\n                        test/mjsunit/mjsunit.js when under test/mjsunit)\n  --files-base=DIR      base directory for '// Files:' lines\n  --timeout-ms=N        per d8 run (default 10000)\n  --work-dir=DIR        scratch directory (default /tmp/redline-roundtrip.PID)\n\noutput:\n  --jobs=N              worker threads (default 8)\n  --events=FILE.jsonl   one JSON record per file\n  --out-dir=DIR         keep original, printed program and outputs of\n                        every failing file\n  --list=N              failing files listed per category (default 20)\n  --max-failures=N      exit non-zero if more real failures (default 0)\n"));

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    /// everything agrees
    Ok,
    /// V8 and we reject (fine)
    BothReject,
    /// V8 accepts, we reject (the key metric)
    FalseReject,
    /// we accept, V8 rejects
    FalseAccept,
    /// our printed program does not reparse
    ReparseError,
    /// V8 rejects our printed program
    PrintedRejectedByV8,
    /// print(reparse(print(t))) != print(t)
    FixpointMismatch,
    /// d8 output differs
    BehaviourMismatch,
    /// original is not deterministic itself
    Flaky,
    /// original times out; nothing to compare
    Timeout,
    /// d8 could not run the original (bad flags, ...)
    EnvError,
    /// module / unreadable
    Skipped,
    Count,
}

impl Verdict {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn verdict(number: i32) -> Self {
        if !matches!(number, 0..=12) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

pub static VERDICT_NAMES: rt::Const<[*const i8; 12]> = rt::Const::new([
    c"ok".as_ptr(),
    c"both_reject".as_ptr(),
    c"false_reject".as_ptr(),
    c"false_accept".as_ptr(),
    c"reparse_error".as_ptr(),
    c"printed_rejected_by_v8".as_ptr(),
    c"fixpoint_mismatch".as_ptr(),
    c"behaviour_mismatch".as_ptr(),
    c"flaky".as_ptr(),
    c"timeout".as_ptr(),
    c"env_error".as_ptr(),
    c"skipped".as_ptr(),
]);

const _: () = assert!(size_of::<[*const i8; 12]>() / size_of::<*const i8>() == Verdict::Count as usize);

pub unsafe fn is_real_failure(v: Verdict) -> bool {
    match v {
        Verdict::FalseReject
        | Verdict::ReparseError
        | Verdict::PrintedRejectedByV8
        | Verdict::FixpointMismatch
        | Verdict::BehaviourMismatch => true,
        _ => false,
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Options {
    pub dirs: VectorStringAllocator,
    pub files: VectorStringAllocator,
    pub suffix: basic_string<i8>,
    pub max_files: isize,
    pub sample: isize,
    pub seed: usize,
    pub v8_check: bool,
    pub run: bool,
    pub rename: bool,
    pub rename_scope: RenameScope,
    pub v8_flags: basic_string<i8>,
    pub d8: basic_string<i8>,
    pub d8_args: VectorStringAllocator,
    pub preload: VectorStringAllocator,
    pub files_base: basic_string<i8>,
    pub timeout_ms: isize,
    pub work_dir: basic_string<i8>,
    pub jobs: i32,
    pub events_path: basic_string<i8>,
    pub out_dir: basic_string<i8>,
    pub list: isize,
    pub max_failures: isize,
}

impl Options {
    #[cfg(feature = "redline")]
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).dirs = VectorStringAllocator::new();
        (*this).files = VectorStringAllocator::new();
        <basic_string<i8>>::construct_with_s(&raw mut (*this).suffix, c".js".as_ptr(), rt::zeroed!(allocator<i8>));
        (*this).max_files = 0;
        (*this).sample = 0;
        (*this).seed = 1;
        (*this).v8_check = true;
        (*this).run = true;
        (*this).rename = false;
        (*this).rename_scope = RenameScope::Variables;
        <basic_string<i8>>::construct(&raw mut (*this).v8_flags);
        <basic_string<i8>>::construct(&raw mut (*this).d8);
        (*this).d8_args = VectorStringAllocator::new();
        (*this).preload = VectorStringAllocator::new();
        <basic_string<i8>>::construct(&raw mut (*this).files_base);
        (*this).timeout_ms = 10000;
        <basic_string<i8>>::construct(&raw mut (*this).work_dir);
        (*this).jobs = 8;
        <basic_string<i8>>::construct(&raw mut (*this).events_path);
        <basic_string<i8>>::construct(&raw mut (*this).out_dir);
        (*this).list = 20;
        (*this).max_failures = 0;
    }

    #[cfg(feature = "redline")]
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        VectorStringAllocator::construct_copy_string(&raw mut (*this).dirs, &raw const (*p1).dirs);
        VectorStringAllocator::construct_copy_string(&raw mut (*this).files, &raw const (*p1).files);
        <basic_string<i8>>::construct_copy(&raw mut (*this).suffix, &raw const (*p1).suffix);
        (*this).max_files = (*p1).max_files;
        (*this).sample = (*p1).sample;
        (*this).seed = (*p1).seed;
        (*this).v8_check = (*p1).v8_check;
        (*this).run = (*p1).run;
        (*this).rename = (*p1).rename;
        (*this).rename_scope = (*p1).rename_scope;
        <basic_string<i8>>::construct_copy(&raw mut (*this).v8_flags, &raw const (*p1).v8_flags);
        <basic_string<i8>>::construct_copy(&raw mut (*this).d8, &raw const (*p1).d8);
        VectorStringAllocator::construct_copy_string(&raw mut (*this).d8_args, &raw const (*p1).d8_args);
        VectorStringAllocator::construct_copy_string(&raw mut (*this).preload, &raw const (*p1).preload);
        <basic_string<i8>>::construct_copy(&raw mut (*this).files_base, &raw const (*p1).files_base);
        (*this).timeout_ms = (*p1).timeout_ms;
        <basic_string<i8>>::construct_copy(&raw mut (*this).work_dir, &raw const (*p1).work_dir);
        (*this).jobs = (*p1).jobs;
        <basic_string<i8>>::construct_copy(&raw mut (*this).events_path, &raw const (*p1).events_path);
        <basic_string<i8>>::construct_copy(&raw mut (*this).out_dir, &raw const (*p1).out_dir);
        (*this).list = (*p1).list;
        (*this).max_failures = (*p1).max_failures;
    }

    #[cfg(feature = "redline")]
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <basic_string<i8>>::destroy(&raw mut (*this).out_dir);
        <basic_string<i8>>::destroy(&raw mut (*this).events_path);
        <basic_string<i8>>::destroy(&raw mut (*this).work_dir);
        <basic_string<i8>>::destroy(&raw mut (*this).files_base);
        VectorStringAllocator::destroy_2(&raw mut (*this).preload);
        VectorStringAllocator::destroy_2(&raw mut (*this).d8_args);
        <basic_string<i8>>::destroy(&raw mut (*this).d8);
        <basic_string<i8>>::destroy(&raw mut (*this).v8_flags);
        <basic_string<i8>>::destroy(&raw mut (*this).suffix);
        VectorStringAllocator::destroy_2(&raw mut (*this).files);
        VectorStringAllocator::destroy_2(&raw mut (*this).dirs);
    }
}

#[cfg(feature = "redline")]
impl rt::Destroy for Options {
    #[inline(always)]
    unsafe fn destroy(this: *mut Options) { Options::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FileResult {
    pub verdict: Verdict,
    pub detail: basic_string<i8>,
    pub bytes: usize,
    pub nodes: usize,
    pub parse_ms: f64,
    pub print_ms: f64,
    pub run_ms: f64,
    pub original_exit_zero: bool,
}

impl FileResult {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).verdict = Verdict::Skipped;
        <basic_string<i8>>::construct(&raw mut (*this).detail);
        (*this).bytes = 0;
        (*this).nodes = 0;
        (*this).parse_ms = 0.0;
        (*this).print_ms = 0.0;
        (*this).run_ms = 0.0;
        (*this).original_exit_zero = false;
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *const Self) -> *mut Self {
        (*this).verdict = (*p1).verdict;
        <basic_string<i8>>::assign_str_str_2(&raw mut (*this).detail, &raw const (*p1).detail);
        (*this).bytes = (*p1).bytes;
        (*this).nodes = (*p1).nodes;
        (*this).parse_ms = (*p1).parse_ms;
        (*this).print_ms = (*p1).print_ms;
        (*this).run_ms = (*p1).run_ms;
        (*this).original_exit_zero = (*p1).original_exit_zero;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { <basic_string<i8>>::destroy(&raw mut (*this).detail); }
}

impl Construct for FileResult {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { FileResult::construct(this) }
}

impl Destroy<(), (), (), 0, 0, 0> for FileResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { FileResult::destroy(this) }
}

impl rt::Destroy for FileResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut FileResult) { FileResult::destroy(this) }
}

// --- test metadata ---------------------------------------------------------

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestMeta {
    /// from "// Flags:" lines
    pub flags: VectorStringAllocator,
    /// from "// Files:" lines
    pub files: VectorStringAllocator,
    pub is_module: bool,
    /// test262 "onlyStrict"
    pub only_strict: bool,
    /// test262 "raw"
    pub raw: bool,
}

impl TestMeta {
    #[cfg(feature = "redline")]
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            flags: VectorStringAllocator::new(),
            files: VectorStringAllocator::new(),
            is_module: false,
            only_strict: false,
            raw: false,
        }
    }

    #[cfg(feature = "redline")]
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        VectorStringAllocator::destroy_2(&raw mut (*this).files);
        VectorStringAllocator::destroy_2(&raw mut (*this).flags);
    }
}

#[cfg(feature = "redline")]
impl rt::Destroy for TestMeta {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestMeta) { TestMeta::destroy(this) }
}

#[cfg(feature = "redline")]
pub unsafe fn split_whitespace(ret: *mut VectorStringAllocator, text: basic_string_view<i8, CharTraitsI8>) {
    *ret = VectorStringAllocator::new();
    let _out = rt::guard(ret);
    let mut i: usize = 0;
    while i < text.size() {
        while i < text.size() && isspace(*text.index(i) as u8 as i32) != 0 {
            i += 1;
        }
        let start = i;
        while i < text.size() && isspace(*text.index(i) as u8 as i32) == 0 {
            i += 1;
        }
        if i > start {
            VectorStringAllocator::emplace_back_18::<basic_string_view<i8, CharTraitsI8>>(
                ret,
                &mut text.substr_i8(start, i.wrapping_sub(start)),
            );
        }
    }
    core::mem::forget(_out);
}

#[cfg(feature = "redline")]
pub unsafe fn extract_meta(ret: *mut TestMeta, source: *const basic_string<i8>, path: *const basic_string<i8>) {
    *ret = TestMeta::new();
    let _meta = rt::guard(ret);
    if <basic_string<i8>>::size(path) > 4 && <basic_string<i8>>::ends_with_str(path, c".mjs".as_ptr()) {
        (*ret).is_module = true;
    }
    let mut pos: usize = 0;
    while pos < <basic_string<i8>>::size(source) {
        let mut end = <basic_string<i8>>::find_2(source, b'\n' as i8, pos);
        if end == usize::MAX {
            end = <basic_string<i8>>::size(source);
        }
        let mut line = basic_string_view::<i8, CharTraitsI8>::with_s(
            <basic_string<i8>>::data(source).add(pos),
            end.wrapping_sub(pos),
        );
        pos = end.wrapping_add(1);
        let first = line.find_first_not_of(c" \t\r".as_ptr(), 0);
        if first == usize::MAX {
            continue;
        }
        line = line.substr_i8(first, usize::MAX);
        if line.starts_with_str_2(c"// Flags:".as_ptr()) {
            {
                rt::object!(VectorStringAllocator, range = split_whitespace(line.substr_i8(9, usize::MAX)));
                for flag in rt::each(VectorStringAllocator::begin(range).__i, VectorStringAllocator::end(range).__i) {
                    VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*ret).flags, flag);
                }
            }
        } else if line.starts_with_str_2(c"// Files:".as_ptr()) {
            {
                rt::object!(VectorStringAllocator, range = split_whitespace(line.substr_i8(9, usize::MAX)));
                for file in rt::each(VectorStringAllocator::begin(range).__i, VectorStringAllocator::end(range).__i) {
                    VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*ret).files, file);
                }
            }
        } else if line.starts_with_str_2(c"// MODULE".as_ptr()) {
            (*ret).is_module = true;
        }
    }
    // test262 front matter.
    let fm_start = <basic_string<i8>>::find_str(source, c"/*---".as_ptr(), 0);
    if fm_start != usize::MAX {
        let fm_end = <basic_string<i8>>::find_str(source, c"---*/".as_ptr(), fm_start);
        if fm_end != usize::MAX {
            let fm = basic_string_view::<i8, CharTraitsI8>::with_s(
                <basic_string<i8>>::data(source).add(fm_start),
                fm_end.wrapping_sub(fm_start),
            );
            let flags_pos = fm.find_str_2(c"flags:".as_ptr(), 0);
            if flags_pos != usize::MAX {
                let line_end = fm.find_i8(b'\n' as i8, flags_pos);
                let flags_line = fm.substr_i8(
                    flags_pos,
                    if line_end == usize::MAX { usize::MAX } else { line_end.wrapping_sub(flags_pos) },
                );
                if flags_line.find_str_2(c"module".as_ptr(), 0) != usize::MAX {
                    (*ret).is_module = true;
                }
                if flags_line.find_str_2(c"onlyStrict".as_ptr(), 0) != usize::MAX {
                    (*ret).only_strict = true;
                }
                if flags_line.find_str_2(c"raw".as_ptr(), 0) != usize::MAX {
                    (*ret).raw = true;
                }
            }
        }
    }
    core::mem::forget(_meta);
}

// --- output normalization ----------------------------------------------------

pub unsafe fn replace_all(text: *mut basic_string<i8>, from: *const basic_string<i8>, to: *const basic_string<i8>) {
    if <basic_string<i8>>::empty(from) {
        return;
    }
    let mut pos: usize = 0;
    while {
        pos = <basic_string<i8>>::find(text, from, pos);
        pos
    } != usize::MAX
    {
        <basic_string<i8>>::replace(text, pos, <basic_string<i8>>::size(from), to);
        pos = pos.wrapping_add(<basic_string<i8>>::size(to));
    }
}

/// Replaces "<script>:12:3", "<script>:12" and "<script> 12:3" (the format
/// of mjsunit's stack frames) by "<script>:L" / "<script> L" so that line
/// numbers, which legitimately differ after printing, do not count.
pub unsafe fn normalize_positions(text: *mut basic_string<i8>) {
    rt::object!(
        basic_string<i8>,
        marker = <basic_string<i8>>::construct_with_s(c"<script>".as_ptr(), rt::zeroed!(allocator<i8>))
    );
    let mut pos: usize = 0;
    while {
        pos = <basic_string<i8>>::find(text, marker, pos);
        pos
    } != usize::MAX
    {
        let mut i = pos.wrapping_add(<basic_string<i8>>::size(marker));
        if i >= <basic_string<i8>>::size(text)
            || (*<basic_string<i8>>::index_mut(text, i) as u8 != b':'
                && *<basic_string<i8>>::index_mut(text, i) as u8 != b' ')
        {
            pos = i;
            continue;
        }
        i += 1;
        let digits_start = i;
        while i < <basic_string<i8>>::size(text) && isdigit(*<basic_string<i8>>::index_mut(text, i) as u8 as i32) != 0 {
            i += 1;
        }
        if i == digits_start {
            pos = i;
            continue;
        }
        let mut j = i;
        if j < <basic_string<i8>>::size(text) && *<basic_string<i8>>::index_mut(text, j) as u8 == b':' {
            let mut k = j + 1;
            while k < <basic_string<i8>>::size(text)
                && isdigit(*<basic_string<i8>>::index_mut(text, k) as u8 as i32) != 0
            {
                k += 1;
            }
            if k > j.wrapping_add(1) {
                j = k;
            }
        }
        <basic_string<i8>>::replace_s(text, digits_start, j.wrapping_sub(digits_start), c"L".as_ptr());
        pos = digits_start.wrapping_add(1);
    }
}

/// d8 reports uncaught exceptions on stdout as
///   <script>:12: type_error: boom
///   <the source line>
///   <spaces and ^^^ carets>
/// The last two lines legitimately differ after printing; drop them.
#[cfg(feature = "redline")]
pub unsafe fn drop_source_echo_lines(ret: *mut basic_string<i8>, text: *const basic_string<i8>) {
    <basic_string<i8>>::construct(ret);
    let _out = rt::guard(ret);
    let mut pos: usize = 0;
    let mut skip: i32 = 0;
    while pos < <basic_string<i8>>::size(text) {
        let mut end = <basic_string<i8>>::find_2(text, b'\n' as i8, pos);
        if end == usize::MAX {
            end = <basic_string<i8>>::size(text);
        }
        let line = basic_string_view::<i8, CharTraitsI8>::with_s(
            <basic_string<i8>>::data(text).add(pos),
            end.wrapping_sub(pos),
        );
        pos = end.wrapping_add(1);
        if skip > 0 {
            skip -= 1;
            // Only the caret line is recognizable; be permissive about the echo.
            let caret_line = !line.empty() && line.find_first_not_of(c" ^".as_ptr(), 0) == usize::MAX;
            if skip == 0 && !caret_line {
                // The second line was not a caret line: keep it.
                <basic_string<i8>>::append_string_view(ret, line);
                <basic_string<i8>>::push_back(ret, b'\n' as i8);
            }
            continue;
        }
        <basic_string<i8>>::append_string_view(ret, line);
        <basic_string<i8>>::push_back(ret, b'\n' as i8);
        if line.starts_with_str_2(c"<script>:L: ".as_ptr()) && line.find_str_2(c"Error".as_ptr(), 0) != usize::MAX {
            skip = 2;
        }
    }
    core::mem::forget(_out);
}

#[cfg(feature = "redline")]
pub unsafe fn normalize_stdout(
    ret: *mut basic_string<i8>,
    text: *mut basic_string<i8>,
    path_a: *const basic_string<i8>,
    path_b: *const basic_string<i8>,
) {
    {
        rt::temp!(t, basic_string<i8>);
        <basic_string<i8>>::construct_with_s(t.p(), c"<script>".as_ptr(), rt::zeroed!(allocator<i8>));
        replace_all(text, path_a, t.live());
    }
    {
        rt::temp!(t, basic_string<i8>);
        <basic_string<i8>>::construct_with_s(t.p(), c"<script>".as_ptr(), rt::zeroed!(allocator<i8>));
        replace_all(text, path_b, t.live());
    }
    normalize_positions(text);
    drop_source_echo_lines(ret, text);
}

/// Keeps only the error lines of stderr: uncaught exception reports contain
/// a source echo and a caret line that differ after printing.
#[cfg(feature = "redline")]
pub unsafe fn normalize_stderr(
    ret: *mut basic_string<i8>,
    text: *mut basic_string<i8>,
    path_a: *const basic_string<i8>,
    path_b: *const basic_string<i8>,
) {
    {
        rt::temp!(t, basic_string<i8>);
        <basic_string<i8>>::construct_with_s(t.p(), c"<script>".as_ptr(), rt::zeroed!(allocator<i8>));
        replace_all(text, path_a, t.live());
    }
    {
        rt::temp!(t, basic_string<i8>);
        <basic_string<i8>>::construct_with_s(t.p(), c"<script>".as_ptr(), rt::zeroed!(allocator<i8>));
        replace_all(text, path_b, t.live());
    }
    normalize_positions(text);
    <basic_string<i8>>::construct(ret);
    let _out = rt::guard(ret);
    let mut pos: usize = 0;
    while pos < <basic_string<i8>>::size(text) {
        let mut end = <basic_string<i8>>::find_2(text, b'\n' as i8, pos);
        if end == usize::MAX {
            end = <basic_string<i8>>::size(text);
        }
        let line = basic_string_view::<i8, CharTraitsI8>::with_s(
            <basic_string<i8>>::data_mut(text).add(pos),
            end.wrapping_sub(pos),
        );
        pos = end.wrapping_add(1);
        if line.starts_with_str_2(c"    at ".as_ptr()) {
            continue;
        }
        let error_like = line.find_str_2(c"Error".as_ptr(), 0) != usize::MAX
            || line.find_str_2(c"error".as_ptr(), 0) != usize::MAX
            || line.find_str_2(c"Uncaught".as_ptr(), 0) != usize::MAX
            || line.find_str_2(c"Warning".as_ptr(), 0) != usize::MAX;
        if !error_like {
            continue;
        }
        <basic_string<i8>>::append_string_view(ret, line);
        <basic_string<i8>>::push_back(ret, b'\n' as i8);
    }
    core::mem::forget(_out);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunSummary {
    pub timed_out: bool,
    pub exit_code: i32,
    pub signal: i32,
    pub stdout_norm: basic_string<i8>,
    pub stderr_norm: basic_string<i8>,
    pub raw_stdout: basic_string<i8>,
    pub raw_stderr: basic_string<i8>,
}

impl RunSummary {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).timed_out = false;
        (*this).exit_code = -1;
        (*this).signal = 0;
        <basic_string<i8>>::construct(&raw mut (*this).stdout_norm);
        <basic_string<i8>>::construct(&raw mut (*this).stderr_norm);
        <basic_string<i8>>::construct(&raw mut (*this).raw_stdout);
        <basic_string<i8>>::construct(&raw mut (*this).raw_stderr);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <basic_string<i8>>::destroy(&raw mut (*this).raw_stderr);
        <basic_string<i8>>::destroy(&raw mut (*this).raw_stdout);
        <basic_string<i8>>::destroy(&raw mut (*this).stderr_norm);
        <basic_string<i8>>::destroy(&raw mut (*this).stdout_norm);
    }

    #[inline]
    pub unsafe fn eq(this: *const Self, other: *const Self) -> bool {
        (*this).timed_out == (*other).timed_out
            && (*this).exit_code == (*other).exit_code
            && (*this).signal == (*other).signal
            && eq(&raw const (*this).stdout_norm, &raw const (*other).stdout_norm)
            && eq(&raw const (*this).stderr_norm, &raw const (*other).stderr_norm)
    }

    #[cfg(feature = "redline")]
    #[inline]
    pub unsafe fn describe(ret: *mut basic_string<i8>, this: *const Self) {
        if (*this).timed_out {
            <basic_string<i8>>::construct_with_s(ret, c"timeout".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        if (*this).signal != 0 {
            string_printf(ret, c"signal %d".as_ptr(), rt::va!((*this).signal));
            return;
        }
        string_printf(ret, c"exit %d".as_ptr(), rt::va!((*this).exit_code));
    }
}

impl rt::Destroy for RunSummary {
    #[inline(always)]
    unsafe fn destroy(this: *mut RunSummary) { RunSummary::destroy(this) }
}

pub unsafe fn first_difference(ret: *mut basic_string<i8>, a: *const basic_string<i8>, b: *const basic_string<i8>) {
    let mut pos: usize = 0;
    let limit = <basic_string<i8>>::size(a).min(<basic_string<i8>>::size(b));
    while pos < limit && *<basic_string<i8>>::index(a, pos) == *<basic_string<i8>>::index(b, pos) {
        pos += 1;
    }
    let line_of = FirstDifferenceClosure { _empty: 0 };
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_4, basic_string<i8>);
        add_move_str(
            t_3.p(),
            {
                add_str_move(t_2.p(), c"original: ".as_ptr(), {
                    FirstDifferenceClosure::call(t.p(), &raw const line_of, a, pos);
                    t.live()
                });
                t_2.live()
            },
            c" | printed: ".as_ptr(),
        );
        add_move_move(ret, t_3.live(), {
            FirstDifferenceClosure::call(t_4.p(), &raw const line_of, b, pos);
            t_4.live()
        });
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FirstDifferenceClosure {
    pub _empty: u8,
}

impl FirstDifferenceClosure {
    #[inline]
    pub unsafe fn call(ret: *mut basic_string<i8>, this: *const Self, s: *const basic_string<i8>, p: usize) {
        let mut start = <basic_string<i8>>::rfind_2(s, b'\n' as i8, if p == 0 { 0 } else { p - 1 });
        start = if start == usize::MAX { 0 } else { start + 1 };
        let end = <basic_string<i8>>::find_2(s, b'\n' as i8, p);
        <basic_string<i8>>::substr(ret, s, start, if end == usize::MAX { usize::MAX } else { end.wrapping_sub(start) });
        let _line = rt::guard(ret);
        if <basic_string<i8>>::size(ret) > 160 {
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                add_move_str(
                    t_2.p(),
                    {
                        <basic_string<i8>>::substr(t.p(), ret, 0, 160);
                        t.live()
                    },
                    c"...".as_ptr(),
                );
                <basic_string<i8>>::assign_move(ret, t_2.live());
            }
        }
        core::mem::forget(_line);
    }
}

// --- the harness
// ---------------------------------------------------------------

#[cfg(feature = "redline")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Harness {
    pub options: Options,
    pub files: VectorStringAllocator,
    pub results: VectorFileResult,
    pub next: AtomicUsize,
    pub done: AtomicUsize,
    pub mutex: mutex,
    pub events: JsonlWriter,
    pub stopwatch: Stopwatch,
    pub last_progress_us: usize,
}

#[cfg(feature = "redline")]
impl Harness {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        JsonlWriter::destroy(&raw mut (*this).events);
        VectorFileResult::destroy_2(&raw mut (*this).results);
        VectorStringAllocator::destroy_2(&raw mut (*this).files);
        Options::destroy(&raw mut (*this).options);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, options: *const Options, files: *mut VectorStringAllocator) {
        Options::construct_copy(&raw mut (*this).options, options);
        (*this).files = VectorStringAllocator::new_move(files);
        VectorFileResult::construct(&raw mut (*this).results, VectorStringAllocator::size(&raw const (*this).files));
        (*this).next = AtomicUsize::from_d(0);
        (*this).done = AtomicUsize::from_d(0);
        (*this).mutex = mutex::new();
        (*this).events = JsonlWriter::new();
        (*this).stopwatch = Stopwatch::new();
        (*this).last_progress_us = 0;
    }
}

#[cfg(feature = "redline")]
impl rt::Destroy for Harness {
    #[inline(always)]
    unsafe fn destroy(this: *mut Harness) { Harness::destroy(this) }
}

#[cfg(feature = "redline")]
impl Harness {
    pub unsafe fn run(this: *mut Self) -> bool {
        if !<basic_string<i8>>::empty(&raw const (*this).options.events_path)
            && !JsonlWriter::open(
                &raw mut (*this).events,
                &raw const (*this).options.events_path,
                /* truncate= */ true,
            )
        {
            return false;
        }
        rt::object!(basic_string<i8>, error = <basic_string<i8>>::construct());
        let mut clean_work_dir = false;
        if (*this).options.run {
            if <basic_string<i8>>::empty(&raw const (*this).options.work_dir) {
                let mut tmpl: [i8; 30] = const { rt::chars(b"/tmp/redline-roundtrip.XXXXXX") };
                if mkdtemp(&raw mut tmpl as *mut i8).is_null() {
                    redline_error!(*LOG.p(), c"mkdtemp failed: %s".as_ptr(), strerror(*__errno_location()));
                    return false;
                }
                {
                    rt::temp!(t, basic_string<i8>);
                    <basic_string<i8>>::construct_with_s(t.p(), &raw mut tmpl as *const i8, rt::zeroed!(allocator<i8>));
                    <basic_string<i8>>::assign_move(&raw mut (*this).options.work_dir, t.live());
                }
                clean_work_dir = true;
            } else if !make_directories(&raw const (*this).options.work_dir, error) {
                redline_error!(*LOG.p(), c"%s".as_ptr(), <basic_string<i8>>::c_str(error));
                return false;
            }
        }
        if !<basic_string<i8>>::empty(&raw const (*this).options.out_dir)
            && !make_directories(&raw const (*this).options.out_dir, error)
        {
            redline_error!(*LOG.p(), c"%s".as_ptr(), <basic_string<i8>>::c_str(error));
            return false;
        }
        if (*this).options.v8_check && !initialize_v8(&raw const (*this).options.v8_flags, error) {
            redline_error!(*LOG.p(), c"%s".as_ptr(), <basic_string<i8>>::c_str(error));
            return false;
        }
        let jobs = (*this).options.jobs.min(VectorStringAllocator::size(&raw const (*this).files) as i32).max(1);
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            log(
                LogLevel::Info,
                *LOG.p(),
                c"%zu files, %d workers, v8-check=%s, run=%s%s".as_ptr(),
                rt::va!(
                    VectorStringAllocator::size(&raw const (*this).files),
                    jobs,
                    if (*this).options.v8_check { c"yes".as_ptr() } else { c"no".as_ptr() },
                    if (*this).options.run { c"yes".as_ptr() } else { c"no".as_ptr() },
                    if (*this).options.run {
                        add_move_str(
                            t_2.p(),
                            {
                                add_str(t.p(), c" (".as_ptr(), &raw const (*this).options.d8);
                                t.live()
                            },
                            c")".as_ptr(),
                        );
                        <basic_string<i8>>::c_str(t_2.live())
                    } else {
                        rt::EMPTY.as_ptr()
                    }
                ),
            );
        }
        rt::scoped!(VectorThread, threads = VectorThread::new());
        VectorThread::reserve_thread(&raw mut threads, jobs as usize);
        for i in 0..jobs {
            VectorThread::emplace_back_run_closure(&raw mut threads, &mut HarnessRunClosure { this_: this, i });
        }
        for thread in rt::each(VectorThread::begin(&raw mut threads).__i, VectorThread::end(&raw mut threads).__i) {
            join(thread);
        }
        if clean_work_dir {
            for i in 0..jobs {
                {
                    rt::temp!(t, basic_string<i8>);
                    string_printf(
                        t.p(),
                        c"%s/%d.a.js".as_ptr(),
                        rt::va!(<basic_string<i8>>::c_str(&raw const (*this).options.work_dir), i),
                    );
                    remove(<basic_string<i8>>::c_str(t.live()));
                }
                {
                    rt::temp!(t, basic_string<i8>);
                    string_printf(
                        t.p(),
                        c"%s/%d.b.js".as_ptr(),
                        rt::va!(<basic_string<i8>>::c_str(&raw const (*this).options.work_dir), i),
                    );
                    remove(<basic_string<i8>>::c_str(t.live()));
                }
            }
            rmdir(<basic_string<i8>>::c_str(&raw const (*this).options.work_dir));
        }
        JsonlWriter::flush(&raw mut (*this).events);
        true
    }
}

#[cfg(feature = "redline")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HarnessRunClosure {
    pub this_: *mut Harness,
    pub i: i32,
}

#[cfg(feature = "redline")]
impl HarnessRunClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) { Harness::worker((*this).this_, (*this).i); }
}

pub trait Call: Sized {
    unsafe fn call(this: *const Self);
}

#[cfg(feature = "redline")]
impl Call for HarnessRunClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) { HarnessRunClosure::call(this) }
}

#[cfg(feature = "redline")]
impl Harness {
    pub unsafe fn worker(this: *mut Self, worker_id: i32) {
        rt::scoped!(UniquePtrSyntaxChecker, checker = UniquePtrSyntaxChecker::new());
        if (*this).options.v8_check {
            UniquePtrSyntaxChecker::assign_move_unique_ptr_move(
                &raw mut checker,
                &mut rt::scoped(make_unique_2::<SyntaxChecker>()).0,
            );
        }
        loop {
            let index = AtomicBaseTrue::<usize>::fetch_add(&raw mut (*this).next.base, 1, MEMORY_ORDER_SEQ_CST);
            if index >= VectorStringAllocator::size(&raw const (*this).files) {
                break;
            }
            rt::object!(FileResult, result = Self::process_file(this, index, checker.get(), worker_id));
            FileResult::assign(VectorFileResult::index(&raw mut (*this).results, index), result);
            if JsonlWriter::is_open(&raw const (*this).events) {
                rt::object!(record = JsonObject::construct());
                JsonObject::add_bool(
                    JsonObject::add_f64(
                        JsonObject::add_f64(
                            JsonObject::add_f64(
                                JsonObject::add_usize(
                                    JsonObject::add_usize(
                                        JsonObject::add(
                                            JsonObject::add_str(
                                                JsonObject::add(
                                                    record,
                                                    basic_string_view::<i8, CharTraitsI8> {
                                                        __data: c"file".as_ptr(),
                                                        __size: 4,
                                                        _of: std::marker::PhantomData,
                                                    },
                                                    <basic_string<i8>>::to_string_view(VectorStringAllocator::index(
                                                        &raw mut (*this).files,
                                                        index,
                                                    )),
                                                ),
                                                basic_string_view::<i8, CharTraitsI8> {
                                                    __data: c"verdict".as_ptr(),
                                                    __size: 7,
                                                    _of: std::marker::PhantomData,
                                                },
                                                *(VERDICT_NAMES.p() as *const *const i8)
                                                    .offset((*result).verdict as isize),
                                            ),
                                            basic_string_view::<i8, CharTraitsI8> {
                                                __data: c"detail".as_ptr(),
                                                __size: 6,
                                                _of: std::marker::PhantomData,
                                            },
                                            <basic_string<i8>>::to_string_view(&raw const (*result).detail),
                                        ),
                                        basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"bytes".as_ptr(),
                                            __size: 5,
                                            _of: std::marker::PhantomData,
                                        },
                                        (*result).bytes,
                                    ),
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"nodes".as_ptr(),
                                        __size: 5,
                                        _of: std::marker::PhantomData,
                                    },
                                    (*result).nodes,
                                ),
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"parse_ms".as_ptr(),
                                    __size: 8,
                                    _of: std::marker::PhantomData,
                                },
                                (*result).parse_ms,
                            ),
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"print_ms".as_ptr(),
                                __size: 8,
                                _of: std::marker::PhantomData,
                            },
                            (*result).print_ms,
                        ),
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"run_ms".as_ptr(),
                            __size: 6,
                            _of: std::marker::PhantomData,
                        },
                        (*result).run_ms,
                    ),
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"original_exit_zero".as_ptr(),
                        __size: 18,
                        _of: std::marker::PhantomData,
                    },
                    (*result).original_exit_zero,
                );
                JsonlWriter::write(&raw mut (*this).events, record);
            }
            let done =
                AtomicBaseTrue::<usize>::fetch_add(&raw mut (*this).done.base, 1, MEMORY_ORDER_SEQ_CST).wrapping_add(1);
            let now = Stopwatch::elapsed_us(&raw const (*this).stopwatch);
            rt::object!(lock = scoped_lock::construct(&raw mut (*this).mutex));
            if is_real_failure((*result).verdict) {
                log(
                    LogLevel::Info,
                    *LOG.p(),
                    c"%s: %s: %s".as_ptr(),
                    rt::va!(
                        *(VERDICT_NAMES.p() as *const *const i8).offset((*result).verdict as isize),
                        <basic_string<i8>>::c_str(VectorStringAllocator::index(&raw mut (*this).files, index)),
                        <basic_string<i8>>::c_str(&raw const (*result).detail)
                    ),
                );
            }
            if now.wrapping_sub((*this).last_progress_us) > 5000000
                || done == VectorStringAllocator::size(&raw const (*this).files)
            {
                (*this).last_progress_us = now;
                log(
                    LogLevel::Info,
                    *LOG.p(),
                    c"%zu/%zu files (%.0f s)".as_ptr(),
                    rt::va!(done, VectorStringAllocator::size(&raw const (*this).files), now as f64 / 1e6),
                );
            }
        }
    }

    pub unsafe fn run_d8(
        ret: *mut RunSummary,
        this: *mut Self,
        argv: *const VectorStringAllocator,
        path_a: *const basic_string<i8>,
        path_b: *const basic_string<i8>,
        run_ms: *mut f64,
    ) {
        rt::object!(
            SubprocessResult,
            r = run_subprocess(
                argv,
                (*this).options.timeout_ms,
                &rt::scoped(VectorStringAllocator::new()).0,
                (1i32 << 20) as usize
            )
        );
        *run_ms += (*r).elapsed_us as f64 / 1000.0;
        RunSummary::construct(ret);
        let _summary = rt::guard(ret);
        (*ret).timed_out = (*r).timed_out;
        (*ret).exit_code = (*r).exit_code;
        (*ret).signal = (*r).signal;
        <basic_string<i8>>::assign_str_str_2(&raw mut (*ret).raw_stdout, &raw const (*r).stdout_data);
        <basic_string<i8>>::assign_str_str_2(&raw mut (*ret).raw_stderr, &raw const (*r).stderr_data);
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            normalize_stdout(
                t_2.p(),
                {
                    <basic_string<i8>>::construct_copy(t.p(), &raw const (*r).stdout_data);
                    t.live()
                },
                path_a,
                path_b,
            );
            <basic_string<i8>>::assign_move(&raw mut (*ret).stdout_norm, t_2.live());
        }
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            normalize_stderr(
                t_2.p(),
                {
                    <basic_string<i8>>::construct_copy(t.p(), &raw const (*r).stderr_data);
                    t.live()
                },
                path_a,
                path_b,
            );
            <basic_string<i8>>::assign_move(&raw mut (*ret).stderr_norm, t_2.live());
        }
        if !(*r).started {
            {
                rt::temp!(t, basic_string<i8>);
                add_str(t.p(), c"redline: ".as_ptr(), &raw const (*r).error);
                <basic_string<i8>>::assign_move(&raw mut (*ret).stderr_norm, t.live());
            }
        }
        core::mem::forget(_summary);
    }

    pub unsafe fn keep_failure(
        this: *mut Self,
        path: *const basic_string<i8>,
        source: *const basic_string<i8>,
        printed: *const basic_string<i8>,
        result: *const FileResult,
        a: *const RunSummary,
        b: *const RunSummary,
    ) {
        if <basic_string<i8>>::empty(&raw const (*this).options.out_dir) {
            return;
        }
        let mut base = rt::room!(basic_string<i8>);
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            add_str_string(t.p(), &raw const (*this).options.out_dir, c"/".as_ptr());
            add_move_move(&raw mut base, t.live(), {
                base_name(t_2.p(), path);
                t_2.live()
            });
        }
        let _base = rt::guard(&raw mut base);
        rt::object!(basic_string<i8>, error = <basic_string<i8>>::construct());
        write_string_to_file(&raw const base, <basic_string<i8>>::to_string_view(source), error);
        if !<basic_string<i8>>::empty(printed) {
            {
                rt::temp!(t, basic_string<i8>);
                add_str_string(t.p(), &raw const base, c".printed.js".as_ptr());
                write_string_to_file(t.live(), <basic_string<i8>>::to_string_view(printed), error);
            }
        }
        let mut report = rt::room!(basic_string<i8>);
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            add_move(
                t_3.p(),
                {
                    add_move_str(
                        t_2.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t.p(),
                                *(VERDICT_NAMES.p() as *const *const i8).offset((*result).verdict as isize),
                                rt::zeroed!(allocator<i8>),
                            );
                            t.live()
                        },
                        c": ".as_ptr(),
                    );
                    t_2.live()
                },
                &raw const (*result).detail,
            );
            add_move_str(&raw mut report, t_3.live(), c"\n".as_ptr());
        }
        let _report = rt::guard(&raw mut report);
        if !a.is_null() {
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_3, basic_string<i8>);
                rt::temp!(t_4, basic_string<i8>);
                rt::temp!(t_5, basic_string<i8>);
                rt::temp!(t_6, basic_string<i8>);
                add_move(
                    t_6.p(),
                    {
                        add_move_str(
                            t_5.p(),
                            {
                                add_move(
                                    t_4.p(),
                                    {
                                        add_move_str(
                                            t_3.p(),
                                            {
                                                add_str_move(t_2.p(), c"\n=== original: ".as_ptr(), {
                                                    RunSummary::describe(t.p(), a);
                                                    t.live()
                                                });
                                                t_2.live()
                                            },
                                            c"\n--- stdout\n".as_ptr(),
                                        );
                                        t_3.live()
                                    },
                                    &raw const (*a).raw_stdout,
                                );
                                t_4.live()
                            },
                            c"\n--- stderr\n".as_ptr(),
                        );
                        t_5.live()
                    },
                    &raw const (*a).raw_stderr,
                );
                <basic_string<i8>>::add_assign(&raw mut report, t_6.live());
            }
        }
        if !b.is_null() {
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_3, basic_string<i8>);
                rt::temp!(t_4, basic_string<i8>);
                rt::temp!(t_5, basic_string<i8>);
                rt::temp!(t_6, basic_string<i8>);
                add_move(
                    t_6.p(),
                    {
                        add_move_str(
                            t_5.p(),
                            {
                                add_move(
                                    t_4.p(),
                                    {
                                        add_move_str(
                                            t_3.p(),
                                            {
                                                add_str_move(t_2.p(), c"\n=== printed: ".as_ptr(), {
                                                    RunSummary::describe(t.p(), b);
                                                    t.live()
                                                });
                                                t_2.live()
                                            },
                                            c"\n--- stdout\n".as_ptr(),
                                        );
                                        t_3.live()
                                    },
                                    &raw const (*b).raw_stdout,
                                );
                                t_4.live()
                            },
                            c"\n--- stderr\n".as_ptr(),
                        );
                        t_5.live()
                    },
                    &raw const (*b).raw_stderr,
                );
                <basic_string<i8>>::add_assign(&raw mut report, t_6.live());
            }
        }
        {
            rt::temp!(t, basic_string<i8>);
            add_str_string(t.p(), &raw const base, c".report.txt".as_ptr());
            write_string_to_file(t.live(), <basic_string<i8>>::to_string_view(&raw const report), error);
        }
    }

    pub unsafe fn process_file(
        ret: *mut FileResult,
        this: *mut Self,
        index: usize,
        checker: *mut SyntaxChecker,
        worker_id: i32,
    ) {
        let path = VectorStringAllocator::index(&raw mut (*this).files, index) as *const basic_string<i8>;
        FileResult::construct(ret);
        let _result = rt::guard(ret);
        rt::object!(basic_string<i8>, source = <basic_string<i8>>::construct());
        rt::object!(basic_string<i8>, error = <basic_string<i8>>::construct());
        if !read_file_to_string(path, source, error) {
            (*ret).verdict = Verdict::Skipped;
            <basic_string<i8>>::assign_str_str_2(&raw mut (*ret).detail, error);
            core::mem::forget(_result);
            return;
        }
        (*ret).bytes = <basic_string<i8>>::size(source);
        rt::object!(TestMeta, meta = extract_meta(source, path));
        if (*meta).is_module {
            (*ret).verdict = Verdict::Skipped;
            <basic_string<i8>>::assign_str_2(&raw mut (*ret).detail, c"module".as_ptr());
            core::mem::forget(_result);
            return;
        }
        // test262 onlyStrict tests are run with a "use strict" prologue.
        rt::object!(basic_string<i8>, effective_source = <basic_string<i8>>::construct_copy(source));
        if (*meta).only_strict && !(*meta).raw {
            {
                rt::temp!(t, basic_string<i8>);
                add_str(t.p(), c"\"use strict\";\n".as_ptr(), source);
                <basic_string<i8>>::assign_move(effective_source, t.live());
            }
        }
        // 1. V8's verdict on the original.
        let mut v8_accepts = true;
        rt::object!(basic_string<i8>, v8_message = <basic_string<i8>>::construct());
        if !checker.is_null() {
            v8_accepts =
                SyntaxChecker::accepts(checker, <basic_string<i8>>::to_string_view(effective_source), v8_message);
        }
        // 2. Ours.
        let parse_options = ParseOptions::new();
        rt::object!(parse_error = ParseError::construct());
        let mut stopwatch = Stopwatch::new();
        rt::scoped!(
            UniquePtrTree,
            tree = Parser::parse_script(
                <basic_string<i8>>::to_string_view(effective_source),
                &raw const parse_options,
                parse_error
            )
        );
        (*ret).parse_ms = Stopwatch::elapsed_us(&raw const stopwatch) as f64 / 1000.0;
        if !tree.to_bool() {
            if !v8_accepts {
                (*ret).verdict = Verdict::BothReject;
                {
                    rt::temp!(t, basic_string<i8>);
                    ParseError::to_string(t.p(), parse_error);
                    <basic_string<i8>>::assign_move(&raw mut (*ret).detail, t.live());
                }
            } else {
                (*ret).verdict = Verdict::FalseReject;
                {
                    rt::temp!(t, basic_string<i8>);
                    ParseError::to_string(t.p(), parse_error);
                    <basic_string<i8>>::assign_move(&raw mut (*ret).detail, t.live());
                }
                {
                    rt::temp!(t, basic_string<i8>);
                    <basic_string<i8>>::construct_with_s(t.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                    Self::keep_failure(
                        this,
                        path,
                        source,
                        t.live(),
                        ret,
                        std::ptr::null::<RunSummary>(),
                        std::ptr::null::<RunSummary>(),
                    );
                }
            }
            core::mem::forget(_result);
            return;
        }
        (*ret).nodes = count_nodes(Tree::root(tree.arrow()) as *const Node);
        if !v8_accepts {
            (*ret).verdict = Verdict::FalseAccept;
            <basic_string<i8>>::assign_str_str_2(&raw mut (*ret).detail, v8_message);
            core::mem::forget(_result);
            return;
        }
        // 2b. Optionally rename every binding (scope analysis self-test).
        if (*this).options.rename {
            rt::scoped!(UniquePtrScopeAnalysis, analysis = ScopeAnalysis::analyze(tree.get()));
            rename_all_bindings(
                tree.get(),
                analysis.get(),
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"v".as_ptr(),
                    __size: 1,
                    _of: std::marker::PhantomData,
                },
                (*this).options.rename_scope,
            );
        }
        // 3. Print and check the fixpoint.
        Stopwatch::restart(&raw mut stopwatch);
        let print_options = PrintOptions::new();
        rt::object!(
            basic_string<i8>,
            printed = print(Tree::root(tree.arrow()) as *const Node, &raw const print_options)
        );
        (*ret).print_ms = Stopwatch::elapsed_us(&raw const stopwatch) as f64 / 1000.0;
        rt::object!(reparse_error = ParseError::construct());
        rt::scoped!(
            UniquePtrTree,
            second = Parser::parse_script(
                <basic_string<i8>>::to_string_view(printed),
                &raw const parse_options,
                reparse_error
            )
        );
        if !second.to_bool() {
            (*ret).verdict = Verdict::ReparseError;
            {
                rt::temp!(t, basic_string<i8>);
                ParseError::to_string(t.p(), reparse_error);
                <basic_string<i8>>::assign_move(&raw mut (*ret).detail, t.live());
            }
            Self::keep_failure(
                this,
                path,
                source,
                printed,
                ret,
                std::ptr::null::<RunSummary>(),
                std::ptr::null::<RunSummary>(),
            );
            core::mem::forget(_result);
            return;
        }
        rt::object!(
            basic_string<i8>,
            printed_again = print(Tree::root(second.arrow()) as *const Node, &raw const print_options)
        );
        if !eq(printed_again, printed) {
            (*ret).verdict = Verdict::FixpointMismatch;
            {
                rt::temp!(t, basic_string<i8>);
                first_difference(t.p(), printed, printed_again);
                <basic_string<i8>>::assign_move(&raw mut (*ret).detail, t.live());
            }
            Self::keep_failure(
                this,
                path,
                source,
                printed,
                ret,
                std::ptr::null::<RunSummary>(),
                std::ptr::null::<RunSummary>(),
            );
            core::mem::forget(_result);
            return;
        }
        // 4. V8's verdict on the printed program.
        if !checker.is_null()
            && !SyntaxChecker::accepts(checker, <basic_string<i8>>::to_string_view(printed), v8_message)
        {
            (*ret).verdict = Verdict::PrintedRejectedByV8;
            <basic_string<i8>>::assign_str_str_2(&raw mut (*ret).detail, v8_message);
            Self::keep_failure(
                this,
                path,
                source,
                printed,
                ret,
                std::ptr::null::<RunSummary>(),
                std::ptr::null::<RunSummary>(),
            );
            core::mem::forget(_result);
            return;
        }
        if !(*this).options.run {
            (*ret).verdict = Verdict::Ok;
            core::mem::forget(_result);
            return;
        }
        // 5. Behavioural comparison on d8.
        rt::object!(
            basic_string<i8>,
            path_a = string_printf(
                c"%s/%d.a.js".as_ptr(),
                rt::va!(<basic_string<i8>>::c_str(&raw const (*this).options.work_dir), worker_id)
            )
        );
        rt::object!(
            basic_string<i8>,
            path_b = string_printf(
                c"%s/%d.b.js".as_ptr(),
                rt::va!(<basic_string<i8>>::c_str(&raw const (*this).options.work_dir), worker_id)
            )
        );
        if !write_string_to_file(path_a, <basic_string<i8>>::to_string_view(effective_source), error)
            || !write_string_to_file(path_b, <basic_string<i8>>::to_string_view(printed), error)
        {
            (*ret).verdict = Verdict::EnvError;
            <basic_string<i8>>::assign_str_str_2(&raw mut (*ret).detail, error);
            core::mem::forget(_result);
            return;
        }
        rt::scoped!(VectorStringAllocator, argv = VectorStringAllocator::new());
        VectorStringAllocator::push_back_string_basic_string_2(&raw mut argv, &raw const (*this).options.d8);
        for arg in rt::each(
            VectorStringAllocator::begin(&raw mut (*this).options.d8_args).__i,
            VectorStringAllocator::end(&raw mut (*this).options.d8_args).__i,
        ) {
            VectorStringAllocator::push_back_string_basic_string_2(&raw mut argv, arg);
        }
        for flag in rt::each(
            VectorStringAllocator::begin(&raw mut (*meta).flags).__i,
            VectorStringAllocator::end(&raw mut (*meta).flags).__i,
        ) {
            VectorStringAllocator::push_back_string_basic_string_2(&raw mut argv, flag);
        }
        for preload in rt::each(
            VectorStringAllocator::begin(&raw mut (*this).options.preload).__i,
            VectorStringAllocator::end(&raw mut (*this).options.preload).__i,
        ) {
            VectorStringAllocator::push_back_string_basic_string_2(&raw mut argv, preload);
        }
        for file in rt::each(
            VectorStringAllocator::begin(&raw mut (*meta).files).__i,
            VectorStringAllocator::end(&raw mut (*meta).files).__i,
        ) {
            if <basic_string<i8>>::empty(file) || *<basic_string<i8>>::index(file, 0) as u8 == b'/' || file_exists(file)
            {
                VectorStringAllocator::push_back_string_basic_string_2(&raw mut argv, file);
            } else {
                {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    add_move(
                        t_2.p(),
                        {
                            add_str_string(t.p(), &raw const (*this).options.files_base, c"/".as_ptr());
                            t.live()
                        },
                        file,
                    );
                    VectorStringAllocator::push_back_move_string_basic_string(&raw mut argv, t_2.live());
                }
            }
        }
        VectorStringAllocator::push_back_string_basic_string_2(&raw mut argv, path_a);
        rt::object!(RunSummary, a = Self::run_d8(this, &raw const argv, path_a, path_b, &raw mut (*ret).run_ms));
        if (*a).timed_out {
            (*ret).verdict = Verdict::Timeout;
            {
                rt::temp!(t, basic_string<i8>);
                string_printf(
                    t.p(),
                    c"original timed out after %lld ms".as_ptr(),
                    rt::va!((*this).options.timeout_ms as i64),
                );
                <basic_string<i8>>::assign_move(&raw mut (*ret).detail, t.live());
            }
            core::mem::forget(_result);
            return;
        }
        if <basic_string<i8>>::find_str(&raw const (*a).raw_stderr, c"unrecognized flag".as_ptr(), 0) != usize::MAX
            || <basic_string<i8>>::find_str(&raw const (*a).raw_stderr, c"Error: unknown flag".as_ptr(), 0)
                != usize::MAX
            || <basic_string<i8>>::find_str(&raw const (*a).raw_stderr, c"Error loading file".as_ptr(), 0) != usize::MAX
        {
            (*ret).verdict = Verdict::EnvError;
            let end = <basic_string<i8>>::find_2(&raw const (*a).raw_stderr, b'\n' as i8, 0);
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::substr(t.p(), &raw const (*a).raw_stderr, 0, end);
                <basic_string<i8>>::assign_move(&raw mut (*ret).detail, t.live());
            }
            core::mem::forget(_result);
            return;
        }
        (*ret).original_exit_zero = (*a).exit_code == 0;
        <basic_string<i8>>::assign_str_str_2(VectorStringAllocator::back(&raw mut argv), path_b);
        rt::object!(RunSummary, b = Self::run_d8(this, &raw const argv, path_a, path_b, &raw mut (*ret).run_ms));
        if RunSummary::eq(a, b) {
            (*ret).verdict = Verdict::Ok;
            core::mem::forget(_result);
            return;
        }
        // Re-run both: is the test deterministic at all?
        <basic_string<i8>>::assign_str_str_2(VectorStringAllocator::back(&raw mut argv), path_a);
        rt::object!(RunSummary, a2 = Self::run_d8(this, &raw const argv, path_a, path_b, &raw mut (*ret).run_ms));
        if !RunSummary::eq(a, a2) {
            (*ret).verdict = Verdict::Flaky;
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_3, basic_string<i8>);
                rt::temp!(t_4, basic_string<i8>);
                rt::temp!(t_5, basic_string<i8>);
                add_move_move(
                    t_5.p(),
                    {
                        add_move_str(
                            t_3.p(),
                            {
                                add_str_move(t_2.p(), c"original differs from itself: ".as_ptr(), {
                                    RunSummary::describe(t.p(), a);
                                    t.live()
                                });
                                t_2.live()
                            },
                            c" vs ".as_ptr(),
                        );
                        t_3.live()
                    },
                    {
                        RunSummary::describe(t_4.p(), a2);
                        t_4.live()
                    },
                );
                <basic_string<i8>>::assign_move(&raw mut (*ret).detail, t_5.live());
            }
            core::mem::forget(_result);
            return;
        }
        <basic_string<i8>>::assign_str_str_2(VectorStringAllocator::back(&raw mut argv), path_b);
        rt::object!(RunSummary, b2 = Self::run_d8(this, &raw const argv, path_a, path_b, &raw mut (*ret).run_ms));
        if !RunSummary::eq(b, b2) {
            (*ret).verdict = Verdict::Flaky;
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_3, basic_string<i8>);
                rt::temp!(t_4, basic_string<i8>);
                rt::temp!(t_5, basic_string<i8>);
                add_move_move(
                    t_5.p(),
                    {
                        add_move_str(
                            t_3.p(),
                            {
                                add_str_move(t_2.p(), c"printed differs from itself: ".as_ptr(), {
                                    RunSummary::describe(t.p(), b);
                                    t.live()
                                });
                                t_2.live()
                            },
                            c" vs ".as_ptr(),
                        );
                        t_3.live()
                    },
                    {
                        RunSummary::describe(t_4.p(), b2);
                        t_4.live()
                    },
                );
                <basic_string<i8>>::assign_move(&raw mut (*ret).detail, t_5.live());
            }
            core::mem::forget(_result);
            return;
        }
        (*ret).verdict = Verdict::BehaviourMismatch;
        if (*a).timed_out != (*b).timed_out || (*a).exit_code != (*b).exit_code || (*a).signal != (*b).signal {
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_3, basic_string<i8>);
                rt::temp!(t_4, basic_string<i8>);
                rt::temp!(t_5, basic_string<i8>);
                add_move_move(
                    t_5.p(),
                    {
                        add_move_str(
                            t_3.p(),
                            {
                                add_str_move(t_2.p(), c"status ".as_ptr(), {
                                    RunSummary::describe(t.p(), a);
                                    t.live()
                                });
                                t_2.live()
                            },
                            c" vs ".as_ptr(),
                        );
                        t_3.live()
                    },
                    {
                        RunSummary::describe(t_4.p(), b);
                        t_4.live()
                    },
                );
                <basic_string<i8>>::assign_move(&raw mut (*ret).detail, t_5.live());
            }
            if !<basic_string<i8>>::empty(&raw const (*b).stderr_norm) {
                let end = <basic_string<i8>>::find_2(&raw const (*b).stderr_norm, b'\n' as i8, 0);
                {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, basic_string<i8>);
                    add_move_str(
                        t_3.p(),
                        {
                            add_str_move(t_2.p(), c" (".as_ptr(), {
                                <basic_string<i8>>::substr(t.p(), &raw const (*b).stderr_norm, 0, end);
                                t.live()
                            });
                            t_2.live()
                        },
                        c")".as_ptr(),
                    );
                    <basic_string<i8>>::add_assign(&raw mut (*ret).detail, t_3.live());
                }
            }
        } else if !eq(&raw const (*a).stdout_norm, &raw const (*b).stdout_norm) {
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                add_str_move(t_2.p(), c"stdout: ".as_ptr(), {
                    first_difference(t.p(), &raw const (*a).stdout_norm, &raw const (*b).stdout_norm);
                    t.live()
                });
                <basic_string<i8>>::assign_move(&raw mut (*ret).detail, t_2.live());
            }
        } else {
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                add_str_move(t_2.p(), c"stderr: ".as_ptr(), {
                    first_difference(t.p(), &raw const (*a).stderr_norm, &raw const (*b).stderr_norm);
                    t.live()
                });
                <basic_string<i8>>::assign_move(&raw mut (*ret).detail, t_2.live());
            }
        }
        Self::keep_failure(this, path, source, printed, ret, a, b);
        core::mem::forget(_result);
    }

    pub unsafe fn report(this: *mut Self) -> i32 {
        let mut counts: [usize; Verdict::Count as usize] = [0; Verdict::Count as usize];
        let mut ok_passing: usize = 0;
        let mut total_bytes: usize = 0;
        let mut total_parse_ms: f64 = 0.0;
        for r in rt::each(
            VectorFileResult::begin(&raw mut (*this).results).__i,
            VectorFileResult::end(&raw mut (*this).results).__i,
        ) {
            let p = (&raw mut counts as *mut usize).add((*r).verdict as usize);
            *p = (*p).wrapping_add(1);
            if matches!((*r).verdict, Verdict::Ok) && (*r).original_exit_zero {
                ok_passing = ok_passing.wrapping_add(1);
            }
            total_bytes = total_bytes.wrapping_add((*r).bytes);
            total_parse_ms += (*r).parse_ms;
        }
        let total = VectorFileResult::size(&raw const (*this).results);
        let mut v8_accepted: usize = 0;
        let mut real_failures: usize = 0;
        for v in 0..Verdict::Count as usize {
            let verdict = Verdict::verdict(v as i32);
            if !matches!(verdict, Verdict::BothReject | Verdict::FalseAccept | Verdict::Skipped) {
                v8_accepted = v8_accepted.wrapping_add(*(&raw mut counts as *mut usize).add(v));
            }
            if is_real_failure(verdict) {
                real_failures = real_failures.wrapping_add(*(&raw mut counts as *mut usize).add(v));
            }
        }
        let compared = counts[0].wrapping_add(counts[7]);
        rt::printf(
            c"\nroundtrip: %zu files, %.1f MB, %.1f s wall, parse %.0f ms total\n".as_ptr(),
            rt::va!(
                total,
                total_bytes as f64 / 1e6,
                Stopwatch::elapsed_seconds(&raw const (*this).stopwatch),
                total_parse_ms
            ),
        );
        for v in 0..Verdict::Count as usize {
            if *(&raw mut counts as *mut usize).add(v) == 0 && !is_real_failure(Verdict::verdict(v as i32)) {
                continue;
            }
            rt::printf(
                c"  %-24s %6zu".as_ptr(),
                rt::va!(*(VERDICT_NAMES.p() as *const *const i8).add(v), *(&raw mut counts as *mut usize).add(v)),
            );
            if matches!(Verdict::verdict(v as i32), Verdict::Ok) && (*this).options.run {
                rt::printf(c"   (%zu with exit 0)".as_ptr(), rt::va!(ok_passing));
            }
            rt::printf(c"\n".as_ptr(), rt::va!());
        }
        if v8_accepted > 0 {
            rt::printf(
                c"false-reject rate:   %zu / %zu V8-accepted files = %.2f%%\n".as_ptr(),
                rt::va!(counts[2], v8_accepted, 100.0 * counts[2] as f64 / v8_accepted as f64),
            );
        }
        if compared > 0 {
            rt::printf(
                c"semantic round-trip: %zu / %zu compared files = %.2f%%\n".as_ptr(),
                rt::va!(counts[0], compared, 100.0 * counts[0] as f64 / compared as f64),
            );
        }
        // List failing files per category.
        for v in 0..Verdict::Count as usize {
            let verdict = Verdict::verdict(v as i32);
            if !is_real_failure(verdict) && !matches!(verdict, Verdict::FalseAccept) {
                continue;
            }
            if *(&raw mut counts as *mut usize).add(v) == 0 {
                continue;
            }
            rt::printf(
                c"\n%s (%zu):\n".as_ptr(),
                rt::va!(*(VERDICT_NAMES.p() as *const *const i8).add(v), *(&raw mut counts as *mut usize).add(v)),
            );
            let mut listed: isize = 0;
            let mut i: usize = 0;
            while i < VectorFileResult::size(&raw const (*this).results) && listed < (*this).options.list {
                'next: {
                    if (*VectorFileResult::index(&raw mut (*this).results, i)).verdict != verdict {
                        break 'next;
                    }
                    rt::printf(
                        c"  %s: %s\n".as_ptr(),
                        rt::va!(
                            <basic_string<i8>>::c_str(VectorStringAllocator::index(&raw mut (*this).files, i)),
                            <basic_string<i8>>::c_str(
                                &raw const (*VectorFileResult::index(&raw mut (*this).results, i)).detail
                            )
                        ),
                    );
                    listed += 1;
                }
                i += 1;
            }
            if *(&raw mut counts as *mut usize).add(v) as isize > listed {
                rt::printf(
                    c"  ... %zu more\n".as_ptr(),
                    rt::va!((*(&raw mut counts as *mut usize).add(v)).wrapping_sub(listed as usize)),
                );
            }
        }
        let pass = real_failures as isize <= (*this).options.max_failures;
        rt::printf(
            c"\n%s: %zu real failures (max %lld)\n".as_ptr(),
            rt::va!(
                if pass { rt::literal(b"PASS\0") } else { rt::literal(b"FAIL\0") } as *const i8,
                real_failures,
                (*this).options.max_failures as i64
            ),
        );
        if pass { EXIT_OK } else { EXIT_FAILURE }
    }
}

#[cfg(feature = "redline")]
pub unsafe fn parse_options(flags: *const Flags, options: *mut Options) -> bool {
    {
        rt::temp!(t, VectorStringAllocator);
        Flags::get_list(
            t.p(),
            flags,
            basic_string_view::<i8, CharTraitsI8> { __data: c"dir".as_ptr(), __size: 3, _of: std::marker::PhantomData },
            b',' as i8,
        );
        VectorStringAllocator::assign_move_move(&raw mut (*options).dirs, t.live());
    }
    VectorStringAllocator::assign_x_string_basic_string(&raw mut (*options).files, Flags::positional(flags));
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        Flags::get_string(
            t_2.p(),
            flags,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"suffix".as_ptr(),
                __size: 6,
                _of: std::marker::PhantomData,
            },
            {
                <basic_string<i8>>::construct_with_s(t.p(), c".js".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            },
        );
        <basic_string<i8>>::assign_move(&raw mut (*options).suffix, t_2.live());
    }
    (*options).max_files = Flags::get_int(
        flags,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"max-files".as_ptr(),
            __size: 9,
            _of: std::marker::PhantomData,
        },
        0,
    );
    (*options).sample = Flags::get_int(
        flags,
        basic_string_view::<i8, CharTraitsI8> { __data: c"sample".as_ptr(), __size: 6, _of: std::marker::PhantomData },
        0,
    );
    (*options).seed = Flags::get_int(
        flags,
        basic_string_view::<i8, CharTraitsI8> { __data: c"seed".as_ptr(), __size: 4, _of: std::marker::PhantomData },
        1,
    ) as usize;
    (*options).v8_check = Flags::get_bool(
        flags,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"v8-check".as_ptr(),
            __size: 8,
            _of: std::marker::PhantomData,
        },
        true,
    );
    (*options).run = Flags::get_bool(
        flags,
        basic_string_view::<i8, CharTraitsI8> { __data: c"run".as_ptr(), __size: 3, _of: std::marker::PhantomData },
        true,
    );
    if Flags::has(
        flags,
        basic_string_view::<i8, CharTraitsI8> { __data: c"rename".as_ptr(), __size: 6, _of: std::marker::PhantomData },
    ) {
        (*options).rename = true;
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            Flags::get_string(
                t_2.p(),
                flags,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"rename".as_ptr(),
                    __size: 6,
                    _of: std::marker::PhantomData,
                },
                {
                    <basic_string<i8>>::construct_with_s(t.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
            );
            (*options).rename_scope =
                if eq_str(t_2.live(), c"all".as_ptr()) { RenameScope::All } else { RenameScope::Variables };
        }
    }
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        Flags::get_string(
            t_2.p(),
            flags,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"v8-flags".as_ptr(),
                __size: 8,
                _of: std::marker::PhantomData,
            },
            {
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    c"--allow-natives-syntax --js-staging --js-decorators".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                t.live()
            },
        );
        <basic_string<i8>>::assign_move(&raw mut (*options).v8_flags, t_2.live());
    }
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        Flags::get_string(
            t_2.p(),
            flags,
            basic_string_view::<i8, CharTraitsI8> { __data: c"d8".as_ptr(), __size: 2, _of: std::marker::PhantomData },
            {
                <basic_string<i8>>::construct_with_s(t.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            },
        );
        <basic_string<i8>>::assign_move(&raw mut (*options).d8, t_2.live());
    }
    if <basic_string<i8>>::empty(&raw const (*options).d8) {
        let env = getenv(c"REDLINE_D8".as_ptr()) as *const i8;
        if !env.is_null() && *env.add(0) != 0 {
            <basic_string<i8>>::assign_str_2(&raw mut (*options).d8, env);
        } else if {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"out/x64.release/d8".as_ptr(), rt::zeroed!(allocator<i8>));
            file_exists(t.live())
        } {
            <basic_string<i8>>::assign_str_2(&raw mut (*options).d8, c"out/x64.release/d8".as_ptr());
        }
    }
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, VectorStringAllocator);
        split_whitespace(
            t_3.p(),
            <basic_string<i8>>::to_string_view({
                Flags::get_string(
                    t_2.p(),
                    flags,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"d8-args".as_ptr(),
                        __size: 7,
                        _of: std::marker::PhantomData,
                    },
                    {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"--allow-natives-syntax".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    },
                );
                t_2.live()
            }),
        );
        VectorStringAllocator::assign_move_move(&raw mut (*options).d8_args, t_3.live());
    }
    {
        rt::temp!(t, VectorStringAllocator);
        Flags::get_list(
            t.p(),
            flags,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"preload".as_ptr(),
                __size: 7,
                _of: std::marker::PhantomData,
            },
            b',' as i8,
        );
        VectorStringAllocator::assign_move_move(&raw mut (*options).preload, t.live());
    }
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        Flags::get_string(
            t_2.p(),
            flags,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"files-base".as_ptr(),
                __size: 10,
                _of: std::marker::PhantomData,
            },
            {
                <basic_string<i8>>::construct_with_s(t.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            },
        );
        <basic_string<i8>>::assign_move(&raw mut (*options).files_base, t_2.live());
    }
    (*options).timeout_ms = Flags::get_int(
        flags,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"timeout-ms".as_ptr(),
            __size: 10,
            _of: std::marker::PhantomData,
        },
        10000,
    );
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        Flags::get_string(
            t_2.p(),
            flags,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"work-dir".as_ptr(),
                __size: 8,
                _of: std::marker::PhantomData,
            },
            {
                <basic_string<i8>>::construct_with_s(t.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            },
        );
        <basic_string<i8>>::assign_move(&raw mut (*options).work_dir, t_2.live());
    }
    (*options).jobs = Flags::get_int(
        flags,
        basic_string_view::<i8, CharTraitsI8> { __data: c"jobs".as_ptr(), __size: 4, _of: std::marker::PhantomData },
        8,
    ) as i32;
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        Flags::get_string(
            t_2.p(),
            flags,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"events".as_ptr(),
                __size: 6,
                _of: std::marker::PhantomData,
            },
            {
                <basic_string<i8>>::construct_with_s(t.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            },
        );
        <basic_string<i8>>::assign_move(&raw mut (*options).events_path, t_2.live());
    }
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        Flags::get_string(
            t_2.p(),
            flags,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"out-dir".as_ptr(),
                __size: 7,
                _of: std::marker::PhantomData,
            },
            {
                <basic_string<i8>>::construct_with_s(t.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            },
        );
        <basic_string<i8>>::assign_move(&raw mut (*options).out_dir, t_2.live());
    }
    (*options).list = Flags::get_int(
        flags,
        basic_string_view::<i8, CharTraitsI8> { __data: c"list".as_ptr(), __size: 4, _of: std::marker::PhantomData },
        20,
    );
    (*options).max_failures = Flags::get_int(
        flags,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"max-failures".as_ptr(),
            __size: 12,
            _of: std::marker::PhantomData,
        },
        0,
    );
    // mjsunit conventions.
    let mut under_mjsunit = false;
    for dir in rt::each(
        VectorStringAllocator::begin(&raw mut (*options).dirs).__i,
        VectorStringAllocator::end(&raw mut (*options).dirs).__i,
    ) {
        if <basic_string<i8>>::find_str(dir, c"mjsunit".as_ptr(), 0) != usize::MAX {
            under_mjsunit = true;
        }
    }
    for file in rt::each(
        VectorStringAllocator::begin(&raw mut (*options).files).__i,
        VectorStringAllocator::end(&raw mut (*options).files).__i,
    ) {
        if <basic_string<i8>>::find_str(file, c"mjsunit".as_ptr(), 0) != usize::MAX {
            under_mjsunit = true;
        }
    }
    if under_mjsunit {
        if {
            rt::temp!(t, basic_string<i8>);
            !Flags::has(
                flags,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"preload".as_ptr(),
                    __size: 7,
                    _of: std::marker::PhantomData,
                },
            ) && file_exists({
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    c"test/mjsunit/mjsunit.js".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                t.live()
            })
        } {
            {
                rt::temp!(t, [basic_string<i8>; 1]);
                <basic_string<i8>>::construct_with_s(
                    t.p() as *mut basic_string<i8>,
                    c"test/mjsunit/mjsunit.js".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                VectorStringAllocator::assign_initializer_list_string(
                    &raw mut (*options).preload,
                    initializer_list::<basic_string<i8>> { __begin: t.live() as *const basic_string<i8>, __size: 1 },
                );
            }
        }
        if <basic_string<i8>>::empty(&raw const (*options).files_base) {
            <basic_string<i8>>::assign_str_2(&raw mut (*options).files_base, c"test/mjsunit".as_ptr());
        }
    }
    if <basic_string<i8>>::empty(&raw const (*options).files_base)
        && !VectorStringAllocator::empty(&raw const (*options).dirs)
    {
        <basic_string<i8>>::assign_str_str_2(
            &raw mut (*options).files_base,
            VectorStringAllocator::index(&raw mut (*options).dirs, 0),
        );
    }
    if (*options).run && (<basic_string<i8>>::empty(&raw const (*options).d8) || !file_exists(&raw const (*options).d8))
    {
        log(
            LogLevel::Error,
            *LOG.p(),
            c"No d8 found (--d8=PATH or $REDLINE_D8); use --no-run to skip execution".as_ptr(),
            rt::va!(),
        );
        return false;
    }
    true
}

#[cfg(feature = "redline")]
pub unsafe fn run_roundtrip(flags: *const Flags) -> i32 {
    rt::object!(options = Options::construct());
    if !parse_options(flags, options) {
        return EXIT_USAGE;
    }
    rt::object!(files = VectorStringAllocator::construct_copy_string(&raw const (*options).files));
    for dir in rt::each(
        VectorStringAllocator::begin(&raw mut (*options).dirs).__i,
        VectorStringAllocator::end(&raw mut (*options).dirs).__i,
    ) {
        rt::object!(VectorStringAllocator, found = list_files(dir, &raw const (*options).suffix));
        if VectorStringAllocator::empty(found) {
            log(
                LogLevel::Warning,
                *LOG.p(),
                c"No %s files under %s".as_ptr(),
                rt::va!(<basic_string<i8>>::c_str(&raw const (*options).suffix), <basic_string<i8>>::c_str(dir)),
            );
        }
        VectorStringAllocator::insert_with_last_string_ptr___wrap_iter_2(
            files,
            __wrap_iter::<*const basic_string<i8>>::from_ptr(VectorStringAllocator::end(files)),
            VectorStringAllocator::begin(found),
            VectorStringAllocator::end(found),
        );
    }
    if VectorStringAllocator::empty(files) {
        fputs(USAGE.p() as *const i8, *stderr.p());
        return EXIT_USAGE;
    }
    if (*options).sample > 0 && ((*options).sample as usize) < VectorStringAllocator::size(files) {
        rt::local!(rng = MersenneTwisterEngine64::construct((*options).seed));
        shuffle::<basic_string<i8>, MersenneTwisterEngine64, usize>(
            VectorStringAllocator::begin(files),
            VectorStringAllocator::end(files),
            rng,
        );
        VectorStringAllocator::resize_usize_3(files, (*options).sample as usize);
        sort_string(VectorStringAllocator::begin(files), VectorStringAllocator::end(files));
    }
    if (*options).max_files > 0 && ((*options).max_files as usize) < VectorStringAllocator::size(files) {
        VectorStringAllocator::resize_usize_3(files, (*options).max_files as usize);
    }
    rt::object!(harness = Harness::construct(options, &mut rt::scoped(VectorStringAllocator::new_move(files)).0));
    if !Harness::run(harness) {
        return EXIT_FAILURE;
    }
    Harness::report(harness)
}

#[cfg(feature = "redline")]
pub static ROUNDTRIP_COMMAND: rt::Const<Command> = rt::Const::new(Command {
    name: c"roundtrip".as_ptr(),
    summary: c"Check parse/print fidelity of the FAST frontend on a corpus".as_ptr(),
    usage: USAGE.p() as *const i8,
    run: Some(run_roundtrip),
});
