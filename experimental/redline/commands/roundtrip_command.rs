// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/commands/roundtrip_command.cc

use crate::experimental::redline::base::file_util::{
    base_name, file_exists, list_files, make_directories, read_file_to_string, write_string_to_file,
};
use crate::experimental::redline::base::flags::Flags;
use crate::experimental::redline::base::json::{JsonObject, JsonlWriter};
use crate::experimental::redline::base::log::{LogLevel, log, redline_error, string_printf};
use crate::experimental::redline::base::subprocess::{SubprocessResult, run_subprocess};
use crate::experimental::redline::base::time_util::Stopwatch;
use crate::experimental::redline::base::v8_runtime::{SyntaxChecker, initialize_v8};
use crate::experimental::redline::commands::command::{Command, EXIT_FAILURE, EXIT_OK, EXIT_USAGE};
use crate::experimental::redline::copies::lib::memory::make_unique_syntax_checker;
use crate::experimental::redline::copies::lib::mutex::scoped_lock;
use crate::experimental::redline::fast::ast::count_nodes;
use crate::experimental::redline::fast::parser::{ParseError, ParseOptions, Parser};
use crate::experimental::redline::fast::printer::{PrintOptions, print};
use crate::experimental::redline::fast::scope::{RenameScope, ScopeAnalysis, rename_all_bindings};
use crate::experimental::redline::fast::tree::Tree;
use crate::imports::{__errno_location, fputs, getenv, join, mkdtemp, remove, rmdir, stderr, strerror};
use crate::include::v8_maybe::New;
use crate::lib::algorithm::{__unwrap_iter_impl, shuffle, sort};
use crate::lib::atomic::{MEMORY_ORDER_SEQ_CST, __atomic_base, atomic};
use crate::lib::ctype::{isdigit, isspace};
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::{allocator, default_delete, unique_ptr};
use crate::lib::mutex::mutex;
use crate::lib::random::Mt19937_64;
use crate::lib::string::{
    add_str, add_str_copy, add_string, add_string_copy, add_string_string, add_string_string_copy, eq, eq_str, string,
};
use crate::lib::string_view::string_view;
use crate::lib::thread::thread;
use crate::lib::vector::vector;
use rt::{Place as _, Ptr, Text as _};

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

pub static LOG: rt::Const<Ptr<i8>> = rt::Const::new(Ptr::new(c"roundtrip".as_ptr()));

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
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::Ok as i32 || number > Self::Count as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

pub static VERDICT_NAMES: rt::Const<[Ptr<i8>; 12]> = rt::Const::new([
    Ptr::new(c"ok".as_ptr()),
    Ptr::new(c"both_reject".as_ptr()),
    Ptr::new(c"false_reject".as_ptr()),
    Ptr::new(c"false_accept".as_ptr()),
    Ptr::new(c"reparse_error".as_ptr()),
    Ptr::new(c"printed_rejected_by_v8".as_ptr()),
    Ptr::new(c"fixpoint_mismatch".as_ptr()),
    Ptr::new(c"behaviour_mismatch".as_ptr()),
    Ptr::new(c"flaky".as_ptr()),
    Ptr::new(c"timeout".as_ptr()),
    Ptr::new(c"env_error".as_ptr()),
    Ptr::new(c"skipped".as_ptr()),
]);

const _: () = assert!(rt::len(VERDICT_NAMES.p()) == Verdict::Count as usize);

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
    pub dirs: vector<string, allocator<string>>,
    pub files: vector<string, allocator<string>>,
    pub suffix: string,
    pub max_files: isize,
    pub sample: isize,
    pub seed: usize,
    pub v8_check: bool,
    pub run: bool,
    pub rename: bool,
    pub rename_scope: RenameScope,
    pub v8_flags: string,
    pub d8: string,
    pub d8_args: vector<string, allocator<string>>,
    pub preload: vector<string, allocator<string>>,
    pub files_base: string,
    pub timeout_ms: isize,
    pub work_dir: string,
    pub jobs: i32,
    pub events_path: string,
    pub out_dir: string,
    pub list: isize,
    pub max_failures: isize,
}

impl Options {
    #[inline]
    pub unsafe fn construct(&self) {
        self.m().dirs = vector::<string, allocator<string>>::new();
        self.m().files = vector::<string, allocator<string>>::new();
        self.m().suffix = string::with_value(c".js".p(), rt::zeroed!(allocator<i8>));
        self.m().max_files = 0;
        self.m().sample = 0;
        self.m().seed = 1;
        self.m().v8_check = true;
        self.m().run = true;
        self.m().rename = false;
        self.m().rename_scope = RenameScope::Variables;
        self.m().v8_flags = string::new();
        self.m().d8 = string::new();
        self.m().d8_args = vector::<string, allocator<string>>::new();
        self.m().preload = vector::<string, allocator<string>>::new();
        self.m().files_base = string::new();
        self.m().timeout_ms = 10000;
        self.m().work_dir = string::new();
        self.m().jobs = 8;
        self.m().events_path = string::new();
        self.m().out_dir = string::new();
        self.m().list = 20;
        self.m().max_failures = 0;
    }

    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) {
        self.m().dirs = vector::new_copy_vector(other.dirs.p());
        self.m().files = vector::new_copy_vector(other.files.p());
        self.m().suffix = string::new_copy(other.suffix.p());
        self.m().max_files = other.max_files;
        self.m().sample = other.sample;
        self.m().seed = other.seed;
        self.m().v8_check = other.v8_check;
        self.m().run = other.run;
        self.m().rename = other.rename;
        self.m().rename_scope = other.rename_scope;
        self.m().v8_flags = string::new_copy(other.v8_flags.p());
        self.m().d8 = string::new_copy(other.d8.p());
        self.m().d8_args = vector::new_copy_vector(other.d8_args.p());
        self.m().preload = vector::new_copy_vector(other.preload.p());
        self.m().files_base = string::new_copy(other.files_base.p());
        self.m().timeout_ms = other.timeout_ms;
        self.m().work_dir = string::new_copy(other.work_dir.p());
        self.m().jobs = other.jobs;
        self.m().events_path = string::new_copy(other.events_path.p());
        self.m().out_dir = string::new_copy(other.out_dir.p());
        self.m().list = other.list;
        self.m().max_failures = other.max_failures;
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.out_dir.destroy();
        self.events_path.destroy();
        self.work_dir.destroy();
        self.files_base.destroy();
        self.preload.destroy_2();
        self.d8_args.destroy_2();
        self.d8.destroy();
        self.v8_flags.destroy();
        self.suffix.destroy();
        self.files.destroy_2();
        self.dirs.destroy_2();
    }
}

impl rt::Destroy for Options {
    #[inline(always)]
    unsafe fn destroy(this: *mut Options) { Options::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FileResult {
    pub verdict: Verdict,
    pub detail: string,
    pub bytes: usize,
    pub nodes: usize,
    pub parse_ms: f64,
    pub print_ms: f64,
    pub run_ms: f64,
    pub original_exit_zero: bool,
}

impl FileResult {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            verdict: Verdict::Skipped,
            detail: string::new(),
            bytes: 0,
            nodes: 0,
            parse_ms: 0.0,
            print_ms: 0.0,
            run_ms: 0.0,
            original_exit_zero: false,
        }
    }

    #[inline]
    pub unsafe fn assign(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.m().verdict = other.verdict;
        self.detail.assign_str_str_2(other.detail.p());
        self.m().bytes = other.bytes;
        self.m().nodes = other.nodes;
        self.m().parse_ms = other.parse_ms;
        self.m().print_ms = other.print_ms;
        self.m().run_ms = other.run_ms;
        self.m().original_exit_zero = other.original_exit_zero;
        self.p()
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.detail.destroy(); }
}

rt::forward!(FileResult as New: new() -> Self = Self::new);

impl rt::Destroy for FileResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut FileResult) { FileResult::destroy(&*this) }
}

// --- test metadata ---------------------------------------------------------

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestMeta {
    /// from "// Flags:" lines
    pub flags: vector<string, allocator<string>>,
    /// from "// Files:" lines
    pub files: vector<string, allocator<string>>,
    pub is_module: bool,
    /// test262 "onlyStrict"
    pub only_strict: bool,
    /// test262 "raw"
    pub raw: bool,
}

impl TestMeta {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { flags: vector::new(), files: vector::new(), is_module: false, only_strict: false, raw: false }
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.files.destroy_2();
        self.flags.destroy_2();
    }
}

impl rt::Destroy for TestMeta {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestMeta) { TestMeta::destroy(&*this) }
}

pub unsafe fn split_whitespace(ret: Ptr<vector<string, allocator<string>>>, text: string_view) {
    *ret.m() = vector::new();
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
            ret.emplace_back_with_arg_3::<string_view, _>(Ptr::to(&mut text.substr_i8(start, i.wrapping_sub(start))));
        }
    }
    core::mem::forget(_out);
}

pub unsafe fn extract_meta(ret: Ptr<TestMeta>, source: Ptr<string>, path: Ptr<string>) {
    *ret.m() = TestMeta::new();
    let _meta = rt::guard(ret);
    if path.size() > 4 && path.ends_with_str(c".mjs".p()) {
        ret.m().is_module = true;
    }
    let mut pos: usize = 0;
    while pos < source.size() {
        let mut end = source.find_2(b'\n' as i8, pos);
        if end == usize::MAX {
            end = source.size();
        }
        let mut line = string_view::with_value(source.data().add(pos), end.wrapping_sub(pos));
        pos = end.wrapping_add(1);
        let first = line.find_first_not_of(c" \t\r".p(), 0);
        if first == usize::MAX {
            continue;
        }
        line = line.substr_i8(first, usize::MAX);
        if line.starts_with_str_2(c"// Flags:".p()) {
            rt::object!(vector<string, allocator<string>>, range = split_whitespace(line.substr_i8(9, usize::MAX)));
            for flag in rt::each(range.begin_mut().__i, range.end_mut().__i) {
                ret.flags.push_back(flag);
            }
        } else if line.starts_with_str_2(c"// Files:".p()) {
            rt::object!(vector<string, allocator<string>>, range = split_whitespace(line.substr_i8(9, usize::MAX)));
            for file in rt::each(range.begin_mut().__i, range.end_mut().__i) {
                ret.files.push_back(file);
            }
        } else if line.starts_with_str_2(c"// MODULE".p()) {
            ret.m().is_module = true;
        }
    }
    // test262 front matter.
    let fm_start = source.find_str(c"/*---".p(), 0);
    if fm_start != usize::MAX {
        let fm_end = source.find_str(c"---*/".p(), fm_start);
        if fm_end != usize::MAX {
            let fm = string_view::with_value(source.data().add(fm_start), fm_end.wrapping_sub(fm_start));
            let flags_pos = fm.find_str_2(c"flags:".p(), 0);
            if flags_pos != usize::MAX {
                let line_end = fm.find_i8(b'\n' as i8, flags_pos);
                let flags_line = fm.substr_i8(
                    flags_pos,
                    if line_end == usize::MAX { usize::MAX } else { line_end.wrapping_sub(flags_pos) },
                );
                if flags_line.find_str_2(c"module".p(), 0) != usize::MAX {
                    ret.m().is_module = true;
                }
                if flags_line.find_str_2(c"onlyStrict".p(), 0) != usize::MAX {
                    ret.m().only_strict = true;
                }
                if flags_line.find_str_2(c"raw".p(), 0) != usize::MAX {
                    ret.m().raw = true;
                }
            }
        }
    }
    core::mem::forget(_meta);
}

// --- output normalization ----------------------------------------------------

pub unsafe fn replace_all(text: Ptr<string>, from: Ptr<string>, to: Ptr<string>) {
    if from.empty() {
        return;
    }
    let mut pos: usize = 0;
    while {
        pos = text.find(from, pos);
        pos
    } != usize::MAX
    {
        text.replace(pos, from.size(), to);
        pos = pos.wrapping_add(to.size());
    }
}

/// Replaces "<script>:12:3", "<script>:12" and "<script> 12:3" (the format
/// of mjsunit's stack frames) by "<script>:L" / "<script> L" so that line
/// numbers, which legitimately differ after printing, do not count.
pub unsafe fn normalize_positions(text: Ptr<string>) {
    rt::scoped!(string, marker = string::with_value(c"<script>".p(), rt::zeroed!(allocator<i8>)));
    let mut pos: usize = 0;
    while {
        pos = text.find(marker.p(), pos);
        pos
    } != usize::MAX
    {
        let mut i = pos.wrapping_add(marker.size());
        if i >= text.size() || (*text.index_mut(i) as u8 != b':' && *text.index_mut(i) as u8 != b' ') {
            pos = i;
            continue;
        }
        i += 1;
        let digits_start = i;
        while i < text.size() && isdigit(*text.index_mut(i) as u8 as i32) != 0 {
            i += 1;
        }
        if i == digits_start {
            pos = i;
            continue;
        }
        let mut j = i;
        if j < text.size() && *text.index_mut(j) as u8 == b':' {
            let mut k = j + 1;
            while k < text.size() && isdigit(*text.index_mut(k) as u8 as i32) != 0 {
                k += 1;
            }
            if k > j.wrapping_add(1) {
                j = k;
            }
        }
        text.replace_value(digits_start, j.wrapping_sub(digits_start), c"L".p());
        pos = digits_start.wrapping_add(1);
    }
}

/// d8 reports uncaught exceptions on stdout as
///   <script>:12: type_error: boom
///   <the source line>
///   <spaces and ^^^ carets>
/// The last two lines legitimately differ after printing; drop them.
pub unsafe fn drop_source_echo_lines(ret: Ptr<string>, text: Ptr<string>) {
    *ret.m() = string::new();
    let _out = rt::guard(ret);
    let mut pos: usize = 0;
    let mut skip: i32 = 0;
    while pos < text.size() {
        let mut end = text.find_2(b'\n' as i8, pos);
        if end == usize::MAX {
            end = text.size();
        }
        let line = string_view::with_value(text.data().add(pos), end.wrapping_sub(pos));
        pos = end.wrapping_add(1);
        if skip > 0 {
            skip -= 1;
            // Only the caret line is recognizable; be permissive about the echo.
            let caret_line = !line.empty() && line.find_first_not_of(c" ^".p(), 0) == usize::MAX;
            if skip == 0 && !caret_line {
                // The second line was not a caret line: keep it.
                ret.append_string_view(line);
                ret.push_back(b'\n' as i8);
            }
            continue;
        }
        ret.append_string_view(line);
        ret.push_back(b'\n' as i8);
        if line.starts_with_str_2(c"<script>:L: ".p()) && line.find_str_2(c"Error".p(), 0) != usize::MAX {
            skip = 2;
        }
    }
    core::mem::forget(_out);
}

pub unsafe fn normalize_stdout(ret: Ptr<string>, text: Ptr<string>, path_a: Ptr<string>, path_b: Ptr<string>) {
    replace_all(
        text,
        path_a,
        Ptr::to(&mut rt::scoped(string::with_value(c"<script>".p(), rt::zeroed!(allocator<i8>))).0),
    );
    replace_all(
        text,
        path_b,
        Ptr::to(&mut rt::scoped(string::with_value(c"<script>".p(), rt::zeroed!(allocator<i8>))).0),
    );
    normalize_positions(text);
    drop_source_echo_lines(ret, text);
}

/// Keeps only the error lines of stderr: uncaught exception reports contain
/// a source echo and a caret line that differ after printing.
pub unsafe fn normalize_stderr(ret: Ptr<string>, text: Ptr<string>, path_a: Ptr<string>, path_b: Ptr<string>) {
    replace_all(
        text,
        path_a,
        Ptr::to(&mut rt::scoped(string::with_value(c"<script>".p(), rt::zeroed!(allocator<i8>))).0),
    );
    replace_all(
        text,
        path_b,
        Ptr::to(&mut rt::scoped(string::with_value(c"<script>".p(), rt::zeroed!(allocator<i8>))).0),
    );
    normalize_positions(text);
    *ret.m() = string::new();
    let _out = rt::guard(ret);
    let mut pos: usize = 0;
    while pos < text.size() {
        let mut end = text.find_2(b'\n' as i8, pos);
        if end == usize::MAX {
            end = text.size();
        }
        let line = string_view::with_value(text.data_mut().add(pos), end.wrapping_sub(pos));
        pos = end.wrapping_add(1);
        if line.starts_with_str_2(c"    at ".p()) {
            continue;
        }
        let error_like = line.find_str_2(c"Error".p(), 0) != usize::MAX
            || line.find_str_2(c"error".p(), 0) != usize::MAX
            || line.find_str_2(c"Uncaught".p(), 0) != usize::MAX
            || line.find_str_2(c"Warning".p(), 0) != usize::MAX;
        if !error_like {
            continue;
        }
        ret.append_string_view(line);
        ret.push_back(b'\n' as i8);
    }
    core::mem::forget(_out);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunSummary {
    pub timed_out: bool,
    pub exit_code: i32,
    pub signal: i32,
    pub stdout_norm: string,
    pub stderr_norm: string,
    pub raw_stdout: string,
    pub raw_stderr: string,
}

impl RunSummary {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            timed_out: false,
            exit_code: -1,
            signal: 0,
            stdout_norm: string::new(),
            stderr_norm: string::new(),
            raw_stdout: string::new(),
            raw_stderr: string::new(),
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.raw_stderr.destroy();
        self.raw_stdout.destroy();
        self.stderr_norm.destroy();
        self.stdout_norm.destroy();
    }

    #[inline]
    pub unsafe fn eq(&self, other: Ptr<Self>) -> bool {
        self.timed_out == other.timed_out
            && self.exit_code == other.exit_code
            && self.signal == other.signal
            && eq(self.stdout_norm.p(), other.stdout_norm.p())
            && eq(self.stderr_norm.p(), other.stderr_norm.p())
    }

    #[inline]
    pub unsafe fn describe(&self, ret: Ptr<string>) {
        if self.timed_out {
            *ret.m() = string::with_value(c"timeout".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        if self.signal != 0 {
            string_printf(ret, c"signal %d".p(), rt::va!(self.signal));
            return;
        }
        string_printf(ret, c"exit %d".p(), rt::va!(self.exit_code));
    }
}

impl rt::Destroy for RunSummary {
    #[inline(always)]
    unsafe fn destroy(this: *mut RunSummary) { RunSummary::destroy(&*this) }
}

pub unsafe fn first_difference(ret: Ptr<string>, a: Ptr<string>, b: Ptr<string>) {
    let mut pos: usize = 0;
    let limit = a.size().min(b.size());
    while pos < limit && *a.index(pos) == *b.index(pos) {
        pos += 1;
    }
    let line_of = |ret: Ptr<string>, s: Ptr<string>, p: usize| {
        let mut start = s.rfind_2(b'\n' as i8, if p == 0 { 0 } else { p - 1 });
        start = if start == usize::MAX { 0 } else { start.wrapping_add(1) };
        let end = s.find_2(b'\n' as i8, p);
        s.substr(ret, start, if end == usize::MAX { usize::MAX } else { end.wrapping_sub(start) });
        let _line = rt::guard(ret);
        if ret.size() > 160 {
            rt::object!(string, t = ret.substr(0, 160));
            rt::object!(string, t_2 = add_string(t, c"...".p()));
            ret.assign_move(t_2);
        }
        core::mem::forget(_line);
    };
    rt::temp!(t, string);
    line_of(t.p(), a, pos);
    rt::object!(string, t_2 = add_str(c"original: ".p(), t.live()));
    rt::object!(string, t_3 = add_string(t_2, c" | printed: ".p()));
    rt::temp!(t_4, string);
    add_string_string(ret, t_3, {
        line_of(t_4.p(), b, pos);
        t_4.live()
    });
}

// --- the harness
// ---------------------------------------------------------------

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Harness {
    pub options: Options,
    pub files: vector<string, allocator<string>>,
    pub results: vector<FileResult, allocator<FileResult>>,
    pub next: atomic<usize, __atomic_base<usize>>,
    pub done: atomic<usize, __atomic_base<usize>>,
    pub mutex: mutex,
    pub events: JsonlWriter,
    pub stopwatch: Stopwatch,
    pub last_progress_us: usize,
}

impl Harness {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.events.destroy();
        self.results.destroy_2();
        self.files.destroy_2();
        self.options.destroy();
    }

    #[inline]
    pub unsafe fn construct(&self, options: Ptr<Options>, files: Ptr<vector<string, allocator<string>>>) {
        self.options.construct_copy(options);
        self.m().files = vector::new_move(files);
        self.m().results = vector::<FileResult, allocator<FileResult>>::with_n(self.files.size());
        self.m().next = atomic::<usize, __atomic_base<usize>>::from_value(0);
        self.m().done = atomic::<usize, __atomic_base<usize>>::from_value(0);
        self.m().mutex = mutex::new();
        self.m().events = JsonlWriter::new();
        self.m().stopwatch = Stopwatch::new();
        self.m().last_progress_us = 0;
    }
}

impl rt::Destroy for Harness {
    #[inline(always)]
    unsafe fn destroy(this: *mut Harness) { Harness::destroy(&*this) }
}

impl Harness {
    pub unsafe fn run(&self) -> bool {
        if !self.options.events_path.empty()
            && !self.events.open(self.options.events_path.p(), /* truncate= */ true)
        {
            return false;
        }
        rt::scoped!(string, error = string::new());
        let mut clean_work_dir = false;
        if self.options.run {
            if self.options.work_dir.empty() {
                let mut tmpl: [i8; 30] = const { rt::chars(b"/tmp/redline-roundtrip.XXXXXX") };
                if Ptr::new(mkdtemp(tmpl.p().raw() as *mut i8)).is_null() {
                    redline_error!(*LOG.p(), c"mkdtemp failed: %s".p(), Ptr::new(strerror(*__errno_location())));
                    return false;
                }
                self.options.work_dir.assign_move(Ptr::to(
                    &mut rt::scoped(string::with_value(tmpl.p().cast(), rt::zeroed!(allocator<i8>))).0,
                ));
                clean_work_dir = true;
            } else if !make_directories(self.options.work_dir.p(), error.p()) {
                redline_error!(*LOG.p(), c"%s".p(), error.c_str());
                return false;
            }
        }
        if !self.options.out_dir.empty() && !make_directories(self.options.out_dir.p(), error.p()) {
            redline_error!(*LOG.p(), c"%s".p(), error.c_str());
            return false;
        }
        if self.options.v8_check && !initialize_v8(self.options.v8_flags.p(), error.p()) {
            redline_error!(*LOG.p(), c"%s".p(), error.c_str());
            return false;
        }
        let jobs = self.options.jobs.min(self.files.size() as i32).max(1);
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            log(
                LogLevel::Info,
                *LOG.p(),
                c"%zu files, %d workers, v8-check=%s, run=%s%s".p(),
                rt::va!(
                    self.files.size(),
                    jobs,
                    if self.options.v8_check { c"yes".p() } else { c"no".p() },
                    if self.options.run { c"yes".p() } else { c"no".p() },
                    if self.options.run {
                        add_str_copy(t.p(), c" (".p(), self.options.d8.p());
                        add_string(t_2.p(), t.live(), c")".p());
                        t_2.live().c_str()
                    } else {
                        Ptr::new(rt::EMPTY.as_ptr())
                    }
                ),
            );
        }
        rt::scoped!(vector<thread, allocator<thread>>, threads = vector::<thread, allocator<thread>>::new());
        threads.reserve_2(jobs as usize);
        for i in 0..jobs {
            threads.emplace_back_with_arg_2::<HarnessRunClosure, HarnessRunClosure>(Ptr::to(&mut HarnessRunClosure {
                this_: self.p(),
                i,
            }));
        }
        for thread in rt::each(threads.begin_mut().__i, threads.end_mut().__i) {
            join(thread.raw());
        }
        if clean_work_dir {
            for i in 0..jobs {
                {
                    rt::object!(
                        string,
                        t = string_printf(c"%s/%d.a.js".p(), rt::va!(self.options.work_dir.c_str(), i))
                    );
                    remove(t.c_str().raw());
                }
                rt::object!(string, t = string_printf(c"%s/%d.b.js".p(), rt::va!(self.options.work_dir.c_str(), i)));
                remove(t.c_str().raw());
            }
            rmdir(self.options.work_dir.c_str().raw());
        }
        self.events.flush();
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HarnessRunClosure {
    pub this_: Ptr<Harness>,
    pub i: i32,
}

impl HarnessRunClosure {
    #[inline]
    pub unsafe fn call(&self) { self.this_.worker(self.i); }
}

impl Harness {
    pub unsafe fn worker(&self, worker_id: i32) {
        rt::scoped!(unique_ptr<SyntaxChecker, default_delete<SyntaxChecker>>, checker = unique_ptr::<SyntaxChecker, default_delete<SyntaxChecker>>::new());
        if self.options.v8_check {
            checker.assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(make_unique_syntax_checker()).0));
        }
        loop {
            let index = self.next.fetch_add(1, MEMORY_ORDER_SEQ_CST);
            if index >= self.files.size() {
                break;
            }
            rt::object!(FileResult, result = self.process_file(index, checker.get(), worker_id));
            self.results.index_mut(index).assign(result);
            if self.events.is_open() {
                rt::scoped!(JsonObject, record = JsonObject::new());
                (*(*(*(*(*(*(*(*record
                    .add(string_view::of(c"file"), self.files.index_mut(index).to_basic_string_view()))
                .add_str(
                    string_view::of(c"verdict"),
                    *VERDICT_NAMES.p().cast::<Ptr<i8>>().offset(result.verdict as isize),
                ))
                .add(string_view::of(c"detail"), result.detail.to_basic_string_view()))
                .add_usize(string_view::of(c"bytes"), result.bytes))
                .add_usize(string_view::of(c"nodes"), result.nodes))
                .add_f64(string_view::of(c"parse_ms"), result.parse_ms))
                .add_f64(string_view::of(c"print_ms"), result.print_ms))
                .add_f64(string_view::of(c"run_ms"), result.run_ms))
                .add_bool(string_view::of(c"original_exit_zero"), result.original_exit_zero);
                self.events.write(record.p());
            }
            let done = self.done.fetch_add(1, MEMORY_ORDER_SEQ_CST).wrapping_add(1);
            let now = self.stopwatch.elapsed_us();
            rt::object!(lock = scoped_lock::construct(self.mutex.p()));
            if is_real_failure(result.verdict) {
                log(
                    LogLevel::Info,
                    *LOG.p(),
                    c"%s: %s: %s".p(),
                    rt::va!(
                        *VERDICT_NAMES.p().cast::<Ptr<i8>>().offset(result.verdict as isize),
                        self.files.index_mut(index).c_str(),
                        result.detail.c_str()
                    ),
                );
            }
            if now.wrapping_sub(self.last_progress_us) > 5000000 || done == self.files.size() {
                self.m().last_progress_us = now;
                log(
                    LogLevel::Info,
                    *LOG.p(),
                    c"%zu/%zu files (%.0f s)".p(),
                    rt::va!(done, self.files.size(), now as f64 / 1e6),
                );
            }
        }
    }

    pub unsafe fn run_d8(
        &self,
        ret: Ptr<RunSummary>,
        argv: Ptr<vector<string, allocator<string>>>,
        path_a: Ptr<string>,
        path_b: Ptr<string>,
        run_ms: Ptr<f64>,
    ) {
        rt::object!(
            SubprocessResult,
            r = run_subprocess(
                argv,
                self.options.timeout_ms,
                Ptr::to(&mut rt::scoped(vector::<string, allocator<string>>::new()).0),
                (1i32 << 20) as usize
            )
        );
        *run_ms.m() += r.elapsed_us as f64 / 1000.0;
        *ret.m() = RunSummary::new();
        let _summary = rt::guard(ret);
        ret.m().timed_out = r.timed_out;
        ret.m().exit_code = r.exit_code;
        ret.m().signal = r.signal;
        ret.raw_stdout.assign_str_str_2(r.stdout_data.p());
        ret.raw_stderr.assign_str_str_2(r.stderr_data.p());
        {
            rt::scoped!(string, t = string::new_copy(r.stdout_data.p()));
            rt::object!(string, t_2 = normalize_stdout(t.p(), path_a, path_b));
            ret.stdout_norm.assign_move(t_2);
        }
        {
            rt::scoped!(string, t = string::new_copy(r.stderr_data.p()));
            rt::object!(string, t_2 = normalize_stderr(t.p(), path_a, path_b));
            ret.stderr_norm.assign_move(t_2);
        }
        if !r.started {
            rt::object!(string, t = add_str_copy(c"redline: ".p(), r.error.p()));
            ret.stderr_norm.assign_move(t);
        }
        core::mem::forget(_summary);
    }

    pub unsafe fn keep_failure(
        &self,
        path: Ptr<string>,
        source: Ptr<string>,
        printed: Ptr<string>,
        result: Ptr<FileResult>,
        a: Ptr<RunSummary>,
        b: Ptr<RunSummary>,
    ) {
        if self.options.out_dir.empty() {
            return;
        }
        let mut base = rt::room!(string);
        {
            rt::object!(string, t = add_string_copy(self.options.out_dir.p(), c"/".p()));
            rt::object!(string, t_2 = base_name(path));
            add_string_string(base.p(), t, t_2);
        }
        let _base = rt::guard(base.p());
        rt::scoped!(string, error = string::new());
        write_string_to_file(base.p(), source.to_basic_string_view(), error.p());
        if !printed.empty() {
            rt::object!(string, t = add_string_copy(base.p(), c".printed.js".p()));
            write_string_to_file(t, printed.to_basic_string_view(), error.p());
        }
        let mut report = rt::room!(string);
        {
            rt::scoped!(
                string,
                t = string::with_value(
                    *VERDICT_NAMES.p().cast::<Ptr<i8>>().offset(result.verdict as isize),
                    rt::zeroed!(allocator<i8>)
                )
            );
            rt::object!(string, t_2 = add_string(t.p(), c": ".p()));
            rt::object!(string, t_3 = add_string_string_copy(t_2, result.detail.p()));
            add_string(report.p(), t_3, c"\n".p());
        }
        let _report = rt::guard(report.p());
        if !a.is_null() {
            rt::object!(string, t = a.describe());
            rt::object!(string, t_2 = add_str(c"\n=== original: ".p(), t));
            rt::object!(string, t_3 = add_string(t_2, c"\n--- stdout\n".p()));
            rt::object!(string, t_4 = add_string_string_copy(t_3, a.raw_stdout.p()));
            rt::object!(string, t_5 = add_string(t_4, c"\n--- stderr\n".p()));
            rt::object!(string, t_6 = add_string_string_copy(t_5, a.raw_stderr.p()));
            report.add_assign(t_6);
        }
        if !b.is_null() {
            rt::object!(string, t = b.describe());
            rt::object!(string, t_2 = add_str(c"\n=== printed: ".p(), t));
            rt::object!(string, t_3 = add_string(t_2, c"\n--- stdout\n".p()));
            rt::object!(string, t_4 = add_string_string_copy(t_3, b.raw_stdout.p()));
            rt::object!(string, t_5 = add_string(t_4, c"\n--- stderr\n".p()));
            rt::object!(string, t_6 = add_string_string_copy(t_5, b.raw_stderr.p()));
            report.add_assign(t_6);
        }
        rt::object!(string, t = add_string_copy(base.p(), c".report.txt".p()));
        write_string_to_file(t, report.to_basic_string_view(), error.p());
    }

    pub unsafe fn process_file(&self, ret: Ptr<FileResult>, index: usize, checker: Ptr<SyntaxChecker>, worker_id: i32) {
        let path = self.files.index_mut(index);
        *ret.m() = FileResult::new();
        let _result = rt::guard(ret);
        rt::scoped!(string, source = string::new());
        rt::scoped!(string, error = string::new());
        if !read_file_to_string(path, source.p(), error.p()) {
            ret.m().verdict = Verdict::Skipped;
            ret.detail.assign_str_str_2(error.p());
            core::mem::forget(_result);
            return;
        }
        ret.m().bytes = source.size();
        rt::object!(TestMeta, meta = extract_meta(source.p(), path));
        if meta.is_module {
            ret.m().verdict = Verdict::Skipped;
            ret.detail.assign_str_2(c"module".p());
            core::mem::forget(_result);
            return;
        }
        // test262 onlyStrict tests are run with a "use strict" prologue.
        rt::scoped!(string, effective_source = string::new_copy(source.p()));
        if meta.only_strict && !meta.raw {
            rt::object!(string, t = add_str_copy(c"\"use strict\";\n".p(), source.p()));
            effective_source.assign_move(t);
        }
        // 1. V8's verdict on the original.
        let mut v8_accepts = true;
        rt::scoped!(string, v8_message = string::new());
        if !checker.is_null() {
            v8_accepts = checker.accepts(effective_source.to_basic_string_view(), v8_message.p());
        }
        // 2. Ours.
        let parse_options = ParseOptions::new();
        rt::scoped!(ParseError, parse_error = ParseError::new());
        let stopwatch = Stopwatch::new();
        rt::scoped!(unique_ptr<Tree, default_delete<Tree>>, tree = Parser::parse_script(effective_source.to_basic_string_view(), parse_options.p(), parse_error.p()));
        ret.m().parse_ms = stopwatch.elapsed_us() as f64 / 1000.0;
        if !tree.to_bool() {
            if !v8_accepts {
                ret.m().verdict = Verdict::BothReject;
                rt::object!(string, t = parse_error.to_string());
                ret.detail.assign_move(t);
            } else {
                ret.m().verdict = Verdict::FalseReject;
                {
                    rt::object!(string, t = parse_error.to_string());
                    ret.detail.assign_move(t);
                }
                self.keep_failure(
                    path,
                    source.p(),
                    Ptr::to(
                        &mut rt::scoped(string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>))).0,
                    ),
                    ret,
                    Ptr::null(),
                    Ptr::null(),
                );
            }
            core::mem::forget(_result);
            return;
        }
        ret.m().nodes = count_nodes(tree.root().cast());
        if !v8_accepts {
            ret.m().verdict = Verdict::FalseAccept;
            ret.detail.assign_str_str_2(v8_message.p());
            core::mem::forget(_result);
            return;
        }
        // 2b. Optionally rename every binding (scope analysis self-test).
        if self.options.rename {
            rt::scoped!(unique_ptr<ScopeAnalysis, default_delete<ScopeAnalysis>>, analysis = ScopeAnalysis::analyze(tree.get()));
            rename_all_bindings(tree.get(), analysis.get(), string_view::of(c"v"), self.options.rename_scope);
        }
        // 3. Print and check the fixpoint.
        stopwatch.restart();
        let print_options = PrintOptions::new();
        rt::object!(string, printed = print(tree.root().cast(), print_options.p()));
        ret.m().print_ms = stopwatch.elapsed_us() as f64 / 1000.0;
        rt::scoped!(ParseError, reparse_error = ParseError::new());
        rt::scoped!(unique_ptr<Tree, default_delete<Tree>>, second = Parser::parse_script(printed.to_basic_string_view(), parse_options.p(), reparse_error.p()));
        if !second.to_bool() {
            ret.m().verdict = Verdict::ReparseError;
            {
                rt::object!(string, t = reparse_error.to_string());
                ret.detail.assign_move(t);
            }
            self.keep_failure(path, source.p(), printed, ret, Ptr::null(), Ptr::null());
            core::mem::forget(_result);
            return;
        }
        rt::object!(string, printed_again = print(second.root().cast(), print_options.p()));
        if !eq(printed_again, printed) {
            ret.m().verdict = Verdict::FixpointMismatch;
            {
                rt::object!(string, t = first_difference(printed, printed_again));
                ret.detail.assign_move(t);
            }
            self.keep_failure(path, source.p(), printed, ret, Ptr::null(), Ptr::null());
            core::mem::forget(_result);
            return;
        }
        // 4. V8's verdict on the printed program.
        if !checker.is_null() && !checker.accepts(printed.to_basic_string_view(), v8_message.p()) {
            ret.m().verdict = Verdict::PrintedRejectedByV8;
            ret.detail.assign_str_str_2(v8_message.p());
            self.keep_failure(path, source.p(), printed, ret, Ptr::null(), Ptr::null());
            core::mem::forget(_result);
            return;
        }
        if !self.options.run {
            ret.m().verdict = Verdict::Ok;
            core::mem::forget(_result);
            return;
        }
        // 5. Behavioural comparison on d8.
        rt::object!(
            string,
            path_a = string_printf(c"%s/%d.a.js".p(), rt::va!(self.options.work_dir.c_str(), worker_id))
        );
        rt::object!(
            string,
            path_b = string_printf(c"%s/%d.b.js".p(), rt::va!(self.options.work_dir.c_str(), worker_id))
        );
        if !write_string_to_file(path_a, effective_source.to_basic_string_view(), error.p())
            || !write_string_to_file(path_b, printed.to_basic_string_view(), error.p())
        {
            ret.m().verdict = Verdict::EnvError;
            ret.detail.assign_str_str_2(error.p());
            core::mem::forget(_result);
            return;
        }
        rt::scoped!(vector<string, allocator<string>>, argv = vector::<string, allocator<string>>::new());
        argv.push_back_copy_3(self.options.d8.p());
        for arg in rt::each(self.options.d8_args.begin_mut().__i, self.options.d8_args.end_mut().__i) {
            argv.push_back_copy_3(arg);
        }
        for flag in rt::each(meta.flags.begin_mut().__i, meta.flags.end_mut().__i) {
            argv.push_back_copy_3(flag);
        }
        for preload in rt::each(self.options.preload.begin_mut().__i, self.options.preload.end_mut().__i) {
            argv.push_back_copy_3(preload);
        }
        for file in rt::each(meta.files.begin_mut().__i, meta.files.end_mut().__i) {
            if file.empty() || *file.index(0) as u8 == b'/' || file_exists(file) {
                argv.push_back_copy_3(file);
            } else {
                rt::object!(string, t = add_string_copy(self.options.files_base.p(), c"/".p()));
                rt::object!(string, t_2 = add_string_string_copy(t, file));
                argv.push_back(t_2);
            }
        }
        argv.push_back_copy_3(path_a);
        rt::object!(RunSummary, a = self.run_d8(argv.p(), path_a, path_b, ret.run_ms.p()));
        if a.timed_out {
            ret.m().verdict = Verdict::Timeout;
            {
                rt::object!(
                    string,
                    t = string_printf(c"original timed out after %lld ms".p(), rt::va!(self.options.timeout_ms as i64))
                );
                ret.detail.assign_move(t);
            }
            core::mem::forget(_result);
            return;
        }
        if a.raw_stderr.find_str(c"unrecognized flag".p(), 0) != usize::MAX
            || a.raw_stderr.find_str(c"Error: unknown flag".p(), 0) != usize::MAX
            || a.raw_stderr.find_str(c"Error loading file".p(), 0) != usize::MAX
        {
            ret.m().verdict = Verdict::EnvError;
            let end = a.raw_stderr.find_2(b'\n' as i8, 0);
            {
                rt::object!(string, t = a.raw_stderr.substr(0, end));
                ret.detail.assign_move(t);
            }
            core::mem::forget(_result);
            return;
        }
        ret.m().original_exit_zero = a.exit_code == 0;
        argv.back_mut().assign_str_str_2(path_b);
        rt::object!(RunSummary, b = self.run_d8(argv.p(), path_a, path_b, ret.run_ms.p()));
        if (*a).eq(b) {
            ret.m().verdict = Verdict::Ok;
            core::mem::forget(_result);
            return;
        }
        // Re-run both: is the test deterministic at all?
        argv.back_mut().assign_str_str_2(path_a);
        rt::object!(RunSummary, a2 = self.run_d8(argv.p(), path_a, path_b, ret.run_ms.p()));
        if !(*a).eq(a2) {
            ret.m().verdict = Verdict::Flaky;
            {
                rt::object!(string, t = a.describe());
                rt::object!(string, t_2 = add_str(c"original differs from itself: ".p(), t));
                rt::object!(string, t_3 = add_string(t_2, c" vs ".p()));
                rt::object!(string, t_4 = a2.describe());
                rt::object!(string, t_5 = add_string_string(t_3, t_4));
                ret.detail.assign_move(t_5);
            }
            core::mem::forget(_result);
            return;
        }
        argv.back_mut().assign_str_str_2(path_b);
        rt::object!(RunSummary, b2 = self.run_d8(argv.p(), path_a, path_b, ret.run_ms.p()));
        if !(*b).eq(b2) {
            ret.m().verdict = Verdict::Flaky;
            {
                rt::object!(string, t = b.describe());
                rt::object!(string, t_2 = add_str(c"printed differs from itself: ".p(), t));
                rt::object!(string, t_3 = add_string(t_2, c" vs ".p()));
                rt::object!(string, t_4 = b2.describe());
                rt::object!(string, t_5 = add_string_string(t_3, t_4));
                ret.detail.assign_move(t_5);
            }
            core::mem::forget(_result);
            return;
        }
        ret.m().verdict = Verdict::BehaviourMismatch;
        if a.timed_out != b.timed_out || a.exit_code != b.exit_code || a.signal != b.signal {
            {
                rt::object!(string, t = a.describe());
                rt::object!(string, t_2 = add_str(c"status ".p(), t));
                rt::object!(string, t_3 = add_string(t_2, c" vs ".p()));
                rt::object!(string, t_4 = b.describe());
                rt::object!(string, t_5 = add_string_string(t_3, t_4));
                ret.detail.assign_move(t_5);
            }
            if !b.stderr_norm.empty() {
                let end = b.stderr_norm.find_2(b'\n' as i8, 0);
                rt::object!(string, t = b.stderr_norm.substr(0, end));
                rt::object!(string, t_2 = add_str(c" (".p(), t));
                rt::object!(string, t_3 = add_string(t_2, c")".p()));
                ret.detail.add_assign(t_3);
            }
        } else if !eq(a.stdout_norm.p(), b.stdout_norm.p()) {
            rt::object!(string, t = first_difference(a.stdout_norm.p(), b.stdout_norm.p()));
            rt::object!(string, t_2 = add_str(c"stdout: ".p(), t));
            ret.detail.assign_move(t_2);
        } else {
            rt::object!(string, t = first_difference(a.stderr_norm.p(), b.stderr_norm.p()));
            rt::object!(string, t_2 = add_str(c"stderr: ".p(), t));
            ret.detail.assign_move(t_2);
        }
        self.keep_failure(path, source.p(), printed, ret, a, b);
        core::mem::forget(_result);
    }

    pub unsafe fn report(&self) -> i32 {
        let mut counts: [usize; Verdict::Count as usize] = [0; Verdict::Count as usize];
        let mut ok_passing: usize = 0;
        let mut total_bytes: usize = 0;
        let mut total_parse_ms: f64 = 0.0;
        for r in rt::each(self.results.begin_mut().__i, self.results.end_mut().__i) {
            let p = counts.p().cast::<usize>().add(r.verdict as usize);
            *p.m() = (*p).wrapping_add(1);
            if matches!(r.verdict, Verdict::Ok) && r.original_exit_zero {
                ok_passing = ok_passing.wrapping_add(1);
            }
            total_bytes = total_bytes.wrapping_add(r.bytes);
            total_parse_ms += r.parse_ms;
        }
        let total = self.results.size();
        let mut v8_accepted: usize = 0;
        let mut real_failures: usize = 0;
        for v in 0..Verdict::Count as usize {
            let verdict = Verdict::from_raw(v as i32);
            if !matches!(verdict, Verdict::BothReject | Verdict::FalseAccept | Verdict::Skipped) {
                v8_accepted = v8_accepted.wrapping_add(*counts.p().cast::<usize>().add(v));
            }
            if is_real_failure(verdict) {
                real_failures = real_failures.wrapping_add(*counts.p().cast::<usize>().add(v));
            }
        }
        let compared = counts[Verdict::Ok as usize].wrapping_add(counts[Verdict::BehaviourMismatch as usize]);
        rt::printf(
            c"\nroundtrip: %zu files, %.1f MB, %.1f s wall, parse %.0f ms total\n".p(),
            rt::va!(total, total_bytes as f64 / 1e6, self.stopwatch.elapsed_seconds(), total_parse_ms),
        );
        for v in 0..Verdict::Count as usize {
            if *counts.p().cast::<usize>().add(v) == 0 && !is_real_failure(Verdict::from_raw(v as i32)) {
                continue;
            }
            rt::printf(
                c"  %-24s %6zu".p(),
                rt::va!(*VERDICT_NAMES.p().cast::<Ptr<i8>>().add(v), *counts.p().cast::<usize>().add(v)),
            );
            if matches!(Verdict::from_raw(v as i32), Verdict::Ok) && self.options.run {
                rt::printf(c"   (%zu with exit 0)".p(), rt::va!(ok_passing));
            }
            rt::printf(c"\n".p(), rt::va!());
        }
        if v8_accepted > 0 {
            rt::printf(
                c"false-reject rate:   %zu / %zu V8-accepted files = %.2f%%\n".p(),
                rt::va!(
                    counts[Verdict::FalseReject as usize],
                    v8_accepted,
                    100.0 * counts[Verdict::FalseReject as usize] as f64 / v8_accepted as f64
                ),
            );
        }
        if compared > 0 {
            rt::printf(
                c"semantic round-trip: %zu / %zu compared files = %.2f%%\n".p(),
                rt::va!(
                    counts[Verdict::Ok as usize],
                    compared,
                    100.0 * counts[Verdict::Ok as usize] as f64 / compared as f64
                ),
            );
        }
        // List failing files per category.
        for v in 0..Verdict::Count as usize {
            let verdict = Verdict::from_raw(v as i32);
            if !is_real_failure(verdict) && !matches!(verdict, Verdict::FalseAccept) {
                continue;
            }
            if *counts.p().cast::<usize>().add(v) == 0 {
                continue;
            }
            rt::printf(
                c"\n%s (%zu):\n".p(),
                rt::va!(*VERDICT_NAMES.p().cast::<Ptr<i8>>().add(v), *counts.p().cast::<usize>().add(v)),
            );
            let mut listed: isize = 0;
            let mut i: usize = 0;
            while i < self.results.size() && listed < self.options.list {
                'next: {
                    if self.results.index_mut(i).verdict != verdict {
                        break 'next;
                    }
                    rt::printf(
                        c"  %s: %s\n".p(),
                        rt::va!(self.files.index_mut(i).c_str(), self.results.index_mut(i).detail.c_str()),
                    );
                    listed += 1;
                }
                i += 1;
            }
            if *counts.p().cast::<usize>().add(v) as isize > listed {
                rt::printf(
                    c"  ... %zu more\n".p(),
                    rt::va!((*counts.p().cast::<usize>().add(v)).wrapping_sub(listed as usize)),
                );
            }
        }
        let pass = real_failures as isize <= self.options.max_failures;
        rt::printf(
            c"\n%s: %zu real failures (max %lld)\n".p(),
            rt::va!(
                (if pass { Ptr::new(rt::literal(b"PASS\0")) } else { Ptr::new(rt::literal(b"FAIL\0")) }).cast::<i8>(),
                real_failures,
                self.options.max_failures as i64
            ),
        );
        if pass { EXIT_OK } else { EXIT_FAILURE }
    }
}

pub unsafe fn parse_options(flags: Ptr<Flags>, options: Ptr<Options>) -> bool {
    {
        rt::object!(vector<string, allocator<string>>, t = flags.get_list(string_view::of(c"dir"), b',' as i8));
        options.dirs.assign_move_move(t);
    }
    options.files.assign_value_vector(flags.positional());
    {
        let a = string_view::of(c"suffix");
        rt::scoped!(string, t = string::with_value(c".js".p(), rt::zeroed!(allocator<i8>)));
        rt::object!(string, t_2 = flags.get_string(a, t.p()));
        options.suffix.assign_move(t_2);
    }
    options.m().max_files = flags.get_int(string_view::of(c"max-files"), 0);
    options.m().sample = flags.get_int(string_view::of(c"sample"), 0);
    options.m().seed = flags.get_int(string_view::of(c"seed"), 1) as usize;
    options.m().v8_check = flags.get_bool(string_view::of(c"v8-check"), true);
    options.m().run = flags.get_bool(string_view::of(c"run"), true);
    if flags.has(string_view::of(c"rename")) {
        options.m().rename = true;
        let a = string_view::of(c"rename");
        rt::scoped!(string, t = string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>)));
        rt::object!(string, t_2 = flags.get_string(a, t.p()));
        options.m().rename_scope = if eq_str(t_2, c"all".p()) { RenameScope::All } else { RenameScope::Variables };
    }
    {
        let a = string_view::of(c"v8-flags");
        rt::scoped!(
            string,
            t = string::with_value(
                c"--allow-natives-syntax --js-staging --js-decorators".p(),
                rt::zeroed!(allocator<i8>)
            )
        );
        rt::object!(string, t_2 = flags.get_string(a, t.p()));
        options.v8_flags.assign_move(t_2);
    }
    {
        let a = string_view::of(c"d8");
        rt::scoped!(string, t = string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>)));
        rt::object!(string, t_2 = flags.get_string(a, t.p()));
        options.d8.assign_move(t_2);
    }
    if options.d8.empty() {
        let env = Ptr::new(getenv(c"REDLINE_D8".as_ptr()));
        if !env.is_null() && *env.add(0) != 0 {
            options.d8.assign_str_2(env);
        } else if file_exists(Ptr::to(
            &mut rt::scoped(string::with_value(c"out/x64.release/d8".p(), rt::zeroed!(allocator<i8>))).0,
        )) {
            options.d8.assign_str_2(c"out/x64.release/d8".p());
        }
    }
    {
        let a = string_view::of(c"d8-args");
        rt::scoped!(string, t = string::with_value(c"--allow-natives-syntax".p(), rt::zeroed!(allocator<i8>)));
        rt::object!(string, t_2 = flags.get_string(a, t.p()));
        rt::object!(vector<string, allocator<string>>, t_3 = split_whitespace(t_2.to_basic_string_view()));
        options.d8_args.assign_move_move(t_3);
    }
    {
        rt::object!(vector<string, allocator<string>>, t = flags.get_list(string_view::of(c"preload"), b',' as i8));
        options.preload.assign_move_move(t);
    }
    {
        let a = string_view::of(c"files-base");
        rt::scoped!(string, t = string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>)));
        rt::object!(string, t_2 = flags.get_string(a, t.p()));
        options.files_base.assign_move(t_2);
    }
    options.m().timeout_ms = flags.get_int(string_view::of(c"timeout-ms"), 10000);
    {
        let a = string_view::of(c"work-dir");
        rt::scoped!(string, t = string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>)));
        rt::object!(string, t_2 = flags.get_string(a, t.p()));
        options.work_dir.assign_move(t_2);
    }
    options.m().jobs = flags.get_int(string_view::of(c"jobs"), 8) as i32;
    {
        let a = string_view::of(c"events");
        rt::scoped!(string, t = string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>)));
        rt::object!(string, t_2 = flags.get_string(a, t.p()));
        options.events_path.assign_move(t_2);
    }
    {
        let a = string_view::of(c"out-dir");
        rt::scoped!(string, t = string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>)));
        rt::object!(string, t_2 = flags.get_string(a, t.p()));
        options.out_dir.assign_move(t_2);
    }
    options.m().list = flags.get_int(string_view::of(c"list"), 20);
    options.m().max_failures = flags.get_int(string_view::of(c"max-failures"), 0);
    // mjsunit conventions.
    let mut under_mjsunit = false;
    for dir in rt::each(options.dirs.begin_mut().__i, options.dirs.end_mut().__i) {
        if dir.find_str(c"mjsunit".p(), 0) != usize::MAX {
            under_mjsunit = true;
        }
    }
    for file in rt::each(options.files.begin_mut().__i, options.files.end_mut().__i) {
        if file.find_str(c"mjsunit".p(), 0) != usize::MAX {
            under_mjsunit = true;
        }
    }
    if under_mjsunit {
        if !flags.has(string_view::of(c"preload"))
            && file_exists(Ptr::to(
                &mut rt::scoped(string::with_value(c"test/mjsunit/mjsunit.js".p(), rt::zeroed!(allocator<i8>))).0,
            ))
        {
            options.preload.assign_initializer_list_initializer_list_2(initializer_list::<string>::of(
                &rt::scoped([string::with_value(c"test/mjsunit/mjsunit.js".p(), rt::zeroed!(allocator<i8>))]).0,
            ));
        }
        if options.files_base.empty() {
            options.files_base.assign_str_2(c"test/mjsunit".p());
        }
    }
    if options.files_base.empty() && !options.dirs.empty() {
        options.files_base.assign_str_str_2(options.dirs.index_mut(0));
    }
    if options.run && (options.d8.empty() || !file_exists(options.d8.p())) {
        log(
            LogLevel::Error,
            *LOG.p(),
            c"No d8 found (--d8=PATH or $REDLINE_D8); use --no-run to skip execution".p(),
            rt::va!(),
        );
        return false;
    }
    true
}

pub unsafe fn run_roundtrip(flags: Ptr<Flags>) -> i32 {
    rt::object!(options = Options::construct());
    if !parse_options(flags, options) {
        return EXIT_USAGE;
    }
    rt::scoped!(vector<string, allocator<string>>, files = vector::new_copy_vector(options.files.p()));
    for dir in rt::each(options.dirs.begin_mut().__i, options.dirs.end_mut().__i) {
        rt::object!(vector<string, allocator<string>>, found = list_files(dir, options.suffix.p()));
        if found.empty() {
            log(LogLevel::Warning, *LOG.p(), c"No %s files under %s".p(), rt::va!(options.suffix.c_str(), dir.c_str()));
        }
        files.insert_copy_with_last_wrap_iter_ptr_2(
            __wrap_iter::from_ptr(files.end_mut()),
            found.begin_mut(),
            found.end_mut(),
        );
    }
    if files.empty() {
        fputs(USAGE.p().raw() as *const i8, (*stderr.p()).raw());
        return EXIT_USAGE;
    }
    if options.sample > 0 && (options.sample as usize) < files.size() {
        rt::local!(rng = Mt19937_64::construct(options.seed));
        shuffle::<_, _, usize>(files.begin_mut(), files.end_mut(), rng);
        files.resize_usize(options.sample as usize);
        sort::<_, Ptr<string>, _, __unwrap_iter_impl<__wrap_iter<Ptr<string>>>>(files.begin_mut(), files.end_mut());
    }
    if options.max_files > 0 && (options.max_files as usize) < files.size() {
        files.resize_usize(options.max_files as usize);
    }
    rt::object!(harness = Harness::construct(options, Ptr::to(&mut rt::scoped(vector::new_move(files.p())).0)));
    if !harness.run() {
        return EXIT_FAILURE;
    }
    harness.report()
}

pub unsafe fn run_roundtrip_plain(p0: *const Flags) -> i32 { run_roundtrip(Ptr::new(p0)) }

pub static ROUNDTRIP_COMMAND: rt::Const<Command> = rt::Const::new(Command {
    name: Ptr::new(c"roundtrip".as_ptr()),
    summary: Ptr::new(c"Check parse/print fidelity of the FAST frontend on a corpus".as_ptr()),
    usage: USAGE.p().cast(),
    run: Some(run_roundtrip_plain),
});
