// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/commands/roundtrip_command.cc

use crate::experimental::redline::base::file_util::{
    BaseName, FileExists, ListFiles, MakeDirectories, ReadFileToString, WriteStringToFile,
};
use crate::experimental::redline::base::flags::Flags;
use crate::experimental::redline::base::json::{JsonObject, JsonlWriter};
use crate::experimental::redline::base::log::{Log, StringPrintf, log_level};
use crate::experimental::redline::base::subprocess::{RunSubprocess, SubprocessResult};
use crate::experimental::redline::base::time_util::Stopwatch;
use crate::experimental::redline::base::v8_runtime::{InitializeV8, SyntaxChecker};
use crate::experimental::redline::commands::command::{Command, kExitFailure, kExitOk, kExitUsage};
use crate::experimental::redline::copies::lib::__algorithm::shuffle::shuffle_82f6;
use crate::experimental::redline::copies::lib::__memory::unique_ptr::make_unique_SyntaxChecker_0;
use crate::experimental::redline::fast::ast::{CountNodes, Node};
use crate::experimental::redline::fast::parser::{ParseError, Parser};
use crate::experimental::redline::fast::printer::{Print, PrintOptions};
use crate::experimental::redline::fast::scope::{RenameAllBindings, RenameScope, ScopeAnalysis, rename_scope};
use crate::experimental::redline::fast::tree::Tree;
use crate::imports::{__errno_location, fputs, getenv, join, mkdtemp, remove, rmdir, stderr, strerror};
use crate::lib::__algorithm::sort::sort___wrap_iter_string_ptr;
use crate::lib::__atomic::atomic::{__Cr___atomic_base_b8bb1, atomic_usize};
use crate::lib::__atomic::memory_order::memory_order_seq_cst;
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::unique_ptr_SyntaxChecker;
use crate::lib::__mutex::mutex::mutex;
use crate::lib::__random::mersenne_twister_engine::mt19937_64;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::{vector_FileResult, vector_string, vector_thread};
use crate::lib::ctype::{isdigit, isspace};
use crate::lib::initializer_list::initializer_list;
use crate::lib::mutex::scoped_lock_mutex;
use crate::lib::string::{
    basic_string, op_add_i8_char_traits_i8_allocator_i8, op_add_i8_char_traits_i8_allocator_i8_3740,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734, op_eq_i8_char_traits_i8_allocator_i8,
    op_eq_i8_char_traits_i8_allocator_i8_string_ref,
};
use crate::lib::string_view::basic_string_view;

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

pub static kLog: rt::Const<*const i8> = rt::Const::new(c"roundtrip".as_ptr());

pub static kUsage: rt::Const<[i8; 1969]> = rt::Const::new(rt::chars(b"usage: redline roundtrip [flags] [--dir=DIR,...] [FILE...]\n\nParses every .js file, prints it back and checks (a) that V8 and the\nFAST parser agree on what is valid, (b) that printing is a fixpoint,\n(c) that V8 accepts the printed program and (d) that original and\nprinted program behave identically on d8.\n\ninput selection:\n  --dir=DIR,...         directories to scan recursively\n  --suffix=.js          file suffix to pick (default .js)\n  --max-files=N         only the first N files (after sorting)\n  --sample=N --seed=S   a random sample of N files instead\n\nchecks:\n  --rename[=all]        alpha-rename all variables (or also functions\n                        and classes) before printing: tests the scope\n                        analysis, since behaviour must not change\n  --no-v8-check         skip the in-process V8 syntax oracle\n  --no-run              skip the behavioural comparison on d8\n  --v8-flags=\"...\"      flags for the in-process V8 (default\n                        --allow-natives-syntax --js-staging --js-decorators)\n\nbehavioural comparison:\n  --d8=PATH             d8 to run (default out/x64.release/d8, $REDLINE_D8)\n  --d8-args=\"...\"       d8 flags (default --allow-natives-syntax); the\n                        '// Flags:' lines of each test are added\n  --preload=FILE,...    scripts loaded before each test (default:\n                        test/mjsunit/mjsunit.js when under test/mjsunit)\n  --files-base=DIR      base directory for '// Files:' lines\n  --timeout-ms=N        per d8 run (default 10000)\n  --work-dir=DIR        scratch directory (default /tmp/redline-roundtrip.PID)\n\noutput:\n  --jobs=N              worker threads (default 8)\n  --events=FILE.jsonl   one JSON record per file\n  --out-dir=DIR         keep original, printed program and outputs of\n                        every failing file\n  --list=N              failing files listed per category (default 20)\n  --max-failures=N      exit non-zero if more real failures (default 0)\n"));

pub type Verdict = i32;
pub mod verdict {
    /// everything agrees
    pub const kOk: i32 = 0;
    /// V8 and we reject (fine)
    pub const kBothReject: i32 = 1;
    /// V8 accepts, we reject (the key metric)
    pub const kFalseReject: i32 = 2;
    /// we accept, V8 rejects
    pub const kFalseAccept: i32 = 3;
    /// our printed program does not reparse
    pub const kReparseError: i32 = 4;
    /// V8 rejects our printed program
    pub const kPrintedRejectedByV8: i32 = 5;
    /// print(reparse(print(t))) != print(t)
    pub const kFixpointMismatch: i32 = 6;
    /// d8 output differs
    pub const kBehaviourMismatch: i32 = 7;
    /// original is not deterministic itself
    pub const kFlaky: i32 = 8;
    /// original times out; nothing to compare
    pub const kTimeout: i32 = 9;
    /// d8 could not run the original (bad flags, ...)
    pub const kEnvError: i32 = 10;
    /// module / unreadable
    pub const kSkipped: i32 = 11;
    pub const kCount: i32 = 12;
}

pub static kVerdictNames: rt::Const<[*const i8; 12]> = rt::Const::new([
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

pub unsafe fn IsRealFailure(v: Verdict) -> bool {
    match v {
        verdict::kFalseReject
        | verdict::kReparseError
        | verdict::kPrintedRejectedByV8
        | verdict::kFixpointMismatch
        | verdict::kBehaviourMismatch => true,
        _ => false,
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Options {
    pub dirs: vector_string,
    pub files: vector_string,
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
    pub d8_args: vector_string,
    pub preload: vector_string,
    pub files_base: basic_string<i8>,
    pub timeout_ms: isize,
    pub work_dir: basic_string<i8>,
    pub jobs: i32,
    pub events_path: basic_string<i8>,
    pub out_dir: basic_string<i8>,
    pub list: isize,
    pub max_failures: isize,
}

impl rt::Destroy for Options {
    #[inline(always)]
    unsafe fn destroy(this: *mut Options) { Options::dtor(this) }
}

impl Options {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).dirs = vector_string::new();
        (*this).files = vector_string::new();
        <basic_string<i8>>::ctor_0(&raw mut (*this).suffix, c".js".as_ptr(), rt::zeroed!(allocator<i8>));
        (*this).max_files = 0;
        (*this).sample = 0;
        (*this).seed = 1;
        (*this).v8_check = true;
        (*this).run = true;
        (*this).rename = false;
        (*this).rename_scope = rename_scope::kVariables;
        <basic_string<i8>>::ctor(&raw mut (*this).v8_flags);
        <basic_string<i8>>::ctor(&raw mut (*this).d8);
        (*this).d8_args = vector_string::new();
        (*this).preload = vector_string::new();
        <basic_string<i8>>::ctor(&raw mut (*this).files_base);
        (*this).timeout_ms = 10000;
        <basic_string<i8>>::ctor(&raw mut (*this).work_dir);
        (*this).jobs = 8;
        <basic_string<i8>>::ctor(&raw mut (*this).events_path);
        <basic_string<i8>>::ctor(&raw mut (*this).out_dir);
        (*this).list = 20;
        (*this).max_failures = 0;
    }

    #[inline]
    pub unsafe fn ctor_Options_ref(this: *mut Self, p1: *const Self) {
        vector_string::__Cr_ctor_vector_string_ref_80f08(&raw mut (*this).dirs, &raw const (*p1).dirs);
        vector_string::__Cr_ctor_vector_string_ref_80f08(&raw mut (*this).files, &raw const (*p1).files);
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).suffix, &raw const (*p1).suffix);
        (*this).max_files = (*p1).max_files;
        (*this).sample = (*p1).sample;
        (*this).seed = (*p1).seed;
        (*this).v8_check = (*p1).v8_check;
        (*this).run = (*p1).run;
        (*this).rename = (*p1).rename;
        (*this).rename_scope = (*p1).rename_scope;
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).v8_flags, &raw const (*p1).v8_flags);
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).d8, &raw const (*p1).d8);
        vector_string::__Cr_ctor_vector_string_ref_80f08(&raw mut (*this).d8_args, &raw const (*p1).d8_args);
        vector_string::__Cr_ctor_vector_string_ref_80f08(&raw mut (*this).preload, &raw const (*p1).preload);
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).files_base, &raw const (*p1).files_base);
        (*this).timeout_ms = (*p1).timeout_ms;
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).work_dir, &raw const (*p1).work_dir);
        (*this).jobs = (*p1).jobs;
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).events_path, &raw const (*p1).events_path);
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).out_dir, &raw const (*p1).out_dir);
        (*this).list = (*p1).list;
        (*this).max_failures = (*p1).max_failures;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).out_dir);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).events_path);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).work_dir);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).files_base);
        vector_string::__Cr_dtor_617c0(&raw mut (*this).preload);
        vector_string::__Cr_dtor_617c0(&raw mut (*this).d8_args);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).d8);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).v8_flags);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).suffix);
        vector_string::__Cr_dtor_617c0(&raw mut (*this).files);
        vector_string::__Cr_dtor_617c0(&raw mut (*this).dirs);
    }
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

impl rt::Destroy for FileResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut FileResult) { FileResult::dtor(this) }
}

impl FileResult {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).verdict = verdict::kSkipped;
        <basic_string<i8>>::ctor(&raw mut (*this).detail);
        (*this).bytes = 0;
        (*this).nodes = 0;
        (*this).parse_ms = 0.0;
        (*this).print_ms = 0.0;
        (*this).run_ms = 0.0;
        (*this).original_exit_zero = false;
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *const Self) -> *mut Self {
        (*this).verdict = (*p1).verdict;
        <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(&raw mut (*this).detail, &raw const (*p1).detail);
        (*this).bytes = (*p1).bytes;
        (*this).nodes = (*p1).nodes;
        (*this).parse_ms = (*p1).parse_ms;
        (*this).print_ms = (*p1).print_ms;
        (*this).run_ms = (*p1).run_ms;
        (*this).original_exit_zero = (*p1).original_exit_zero;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).detail); }
}

// --- test metadata ---------------------------------------------------------

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestMeta {
    /// from "// Flags:" lines
    pub flags: vector_string,
    /// from "// Files:" lines
    pub files: vector_string,
    pub is_module: bool,
    /// test262 "onlyStrict"
    pub only_strict: bool,
    /// test262 "raw"
    pub raw: bool,
}

impl rt::Destroy for TestMeta {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestMeta) { TestMeta::dtor(this) }
}

impl TestMeta {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            flags: vector_string::new(),
            files: vector_string::new(),
            is_module: false,
            only_strict: false,
            raw: false,
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_string::__Cr_dtor_617c0(&raw mut (*this).files);
        vector_string::__Cr_dtor_617c0(&raw mut (*this).flags);
    }
}

pub unsafe fn SplitWhitespace(ret: *mut vector_string, text: basic_string_view<i8, char_traits_i8>) {
    *ret = vector_string::new();
    let _out = rt::guard(ret);
    let mut i: usize = 0;
    while i < text.size() {
        while i < text.size() && isspace(*text.op_index(i) as u8 as i32) != 0 {
            i = i.wrapping_add(1);
        }
        let start = i;
        while i < text.size() && isspace(*text.op_index(i) as u8 as i32) == 0 {
            i = i.wrapping_add(1);
        }
        if i > start {
            vector_string::emplace_back_string_view_ref_1091(
                ret,
                &mut text.__Cr_substr_usize_usize_const_620df(start, i.wrapping_sub(start)),
            );
        }
    }
    core::mem::forget(_out);
}

pub unsafe fn ExtractMeta(ret: *mut TestMeta, source: *const basic_string<i8>, path: *const basic_string<i8>) {
    *ret = TestMeta::new();
    let _meta = rt::guard(ret);
    if <basic_string<i8>>::__Cr_size_const_a6eef(path) > 4 && <basic_string<i8>>::ends_with(path, c".mjs".as_ptr()) {
        (*ret).is_module = true;
    }
    let mut pos: usize = 0;
    while pos < <basic_string<i8>>::__Cr_size_const_a6eef(source) {
        let mut end = <basic_string<i8>>::find(source, b'\n' as i8, pos);
        if end == usize::MAX {
            end = <basic_string<i8>>::__Cr_size_const_a6eef(source);
        }
        let mut line = basic_string_view::<i8, char_traits_i8>::new_T(
            <basic_string<i8>>::__Cr_data_const_40dc9(source).add(pos),
            end.wrapping_sub(pos),
        );
        pos = end.wrapping_add(1);
        let first = line.find_first_not_of(c" \t\r".as_ptr(), 0);
        if first == usize::MAX {
            continue;
        }
        line = line.__Cr_substr_usize_usize_const_620df(first, usize::MAX);
        if line.__Cr_starts_with_i8_ptr_const_e23b3(c"// Flags:".as_ptr()) {
            {
                rt::local!(range_1, vector_string);
                SplitWhitespace(range_1, line.__Cr_substr_usize_usize_const_620df(9, usize::MAX));
                let _range_1 = rt::guard(range_1);
                for flag in rt::each(vector_string::begin(range_1).__i_, vector_string::end(range_1).__i_) {
                    vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*ret).flags, flag);
                }
            }
        } else if line.__Cr_starts_with_i8_ptr_const_e23b3(c"// Files:".as_ptr()) {
            {
                rt::local!(range_2, vector_string);
                SplitWhitespace(range_2, line.__Cr_substr_usize_usize_const_620df(9, usize::MAX));
                let _range_2 = rt::guard(range_2);
                for file in rt::each(vector_string::begin(range_2).__i_, vector_string::end(range_2).__i_) {
                    vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*ret).files, file);
                }
            }
        } else if line.__Cr_starts_with_i8_ptr_const_e23b3(c"// MODULE".as_ptr()) {
            (*ret).is_module = true;
        }
    }
    // test262 front matter.
    let fm_start = <basic_string<i8>>::find_i8_ptr_usize_const(source, c"/*---".as_ptr(), 0);
    if fm_start != usize::MAX {
        let fm_end = <basic_string<i8>>::find_i8_ptr_usize_const(source, c"---*/".as_ptr(), fm_start);
        if fm_end != usize::MAX {
            let fm = basic_string_view::<i8, char_traits_i8>::new_T(
                <basic_string<i8>>::__Cr_data_const_40dc9(source).add(fm_start),
                fm_end.wrapping_sub(fm_start),
            );
            let flags_pos = fm.__Cr_find_i8_ptr_usize_const_47807(c"flags:".as_ptr(), 0);
            if flags_pos != usize::MAX {
                let line_end = fm.find(b'\n' as i8, flags_pos);
                let flags_line = fm.__Cr_substr_usize_usize_const_620df(
                    flags_pos,
                    if line_end == usize::MAX { usize::MAX } else { line_end.wrapping_sub(flags_pos) },
                );
                if flags_line.__Cr_find_i8_ptr_usize_const_47807(c"module".as_ptr(), 0) != usize::MAX {
                    (*ret).is_module = true;
                }
                if flags_line.__Cr_find_i8_ptr_usize_const_47807(c"onlyStrict".as_ptr(), 0) != usize::MAX {
                    (*ret).only_strict = true;
                }
                if flags_line.__Cr_find_i8_ptr_usize_const_47807(c"raw".as_ptr(), 0) != usize::MAX {
                    (*ret).raw = true;
                }
            }
        }
    }
    core::mem::forget(_meta);
}

// --- output normalization ----------------------------------------------------

pub unsafe fn ReplaceAll(text: *mut basic_string<i8>, from: *const basic_string<i8>, to: *const basic_string<i8>) {
    if <basic_string<i8>>::__Cr_empty_const_672c8(from) {
        return;
    }
    let mut pos: usize = 0;
    while {
        pos = <basic_string<i8>>::find_string_ref(text, from, pos);
        pos
    } != usize::MAX
    {
        <basic_string<i8>>::replace_usize_usize_string_ref(
            text,
            pos,
            <basic_string<i8>>::__Cr_size_const_a6eef(from),
            to,
        );
        pos = pos.wrapping_add(<basic_string<i8>>::__Cr_size_const_a6eef(to));
    }
}

/// Replaces "<script>:12:3", "<script>:12" and "<script> 12:3" (the format
/// of mjsunit's stack frames) by "<script>:L" / "<script> L" so that line
/// numbers, which legitimately differ after printing, do not count.
pub unsafe fn NormalizePositions(text: *mut basic_string<i8>) {
    rt::local!(marker, basic_string<i8>);
    <basic_string<i8>>::ctor_0(marker, c"<script>".as_ptr(), rt::zeroed!(allocator<i8>));
    let _marker = rt::guard(marker);
    let mut pos: usize = 0;
    while {
        pos = <basic_string<i8>>::find_string_ref(text, marker, pos);
        pos
    } != usize::MAX
    {
        let mut i = pos.wrapping_add(<basic_string<i8>>::__Cr_size_const_a6eef(marker));
        if i >= <basic_string<i8>>::__Cr_size_const_a6eef(text)
            || (*<basic_string<i8>>::__Cr_op_index_usize_7901d(text, i) as u8 != b':'
                && *<basic_string<i8>>::__Cr_op_index_usize_7901d(text, i) as u8 != b' ')
        {
            pos = i;
            continue;
        }
        i = i.wrapping_add(1);
        let digits_start = i;
        while i < <basic_string<i8>>::__Cr_size_const_a6eef(text)
            && isdigit(*<basic_string<i8>>::__Cr_op_index_usize_7901d(text, i) as u8 as i32) != 0
        {
            i = i.wrapping_add(1);
        }
        if i == digits_start {
            pos = i;
            continue;
        }
        let mut j = i;
        if j < <basic_string<i8>>::__Cr_size_const_a6eef(text)
            && *<basic_string<i8>>::__Cr_op_index_usize_7901d(text, j) as u8 == b':'
        {
            let mut k = j.wrapping_add(1);
            while k < <basic_string<i8>>::__Cr_size_const_a6eef(text)
                && isdigit(*<basic_string<i8>>::__Cr_op_index_usize_7901d(text, k) as u8 as i32) != 0
            {
                k = k.wrapping_add(1);
            }
            if k > j.wrapping_add(1) {
                j = k;
            }
        }
        <basic_string<i8>>::replace(text, digits_start, j.wrapping_sub(digits_start), c"L".as_ptr());
        pos = digits_start.wrapping_add(1);
    }
}

/// d8 reports uncaught exceptions on stdout as
///   <script>:12: TypeError: boom
///   <the source line>
///   <spaces and ^^^ carets>
/// The last two lines legitimately differ after printing; drop them.
pub unsafe fn DropSourceEchoLines(ret: *mut basic_string<i8>, text: *const basic_string<i8>) {
    <basic_string<i8>>::ctor(ret);
    let _out = rt::guard(ret);
    let mut pos: usize = 0;
    let mut skip: i32 = 0;
    while pos < <basic_string<i8>>::__Cr_size_const_a6eef(text) {
        let mut end = <basic_string<i8>>::find(text, b'\n' as i8, pos);
        if end == usize::MAX {
            end = <basic_string<i8>>::__Cr_size_const_a6eef(text);
        }
        let line = basic_string_view::<i8, char_traits_i8>::new_T(
            <basic_string<i8>>::__Cr_data_const_40dc9(text).add(pos),
            end.wrapping_sub(pos),
        );
        pos = end.wrapping_add(1);
        if skip > 0 {
            skip = skip.wrapping_sub(1);
            // Only the caret line is recognizable; be permissive about the echo.
            let caret_line = !line.empty() && line.find_first_not_of(c" ^".as_ptr(), 0) == usize::MAX;
            if skip == 0 && !caret_line {
                // The second line was not a caret line: keep it.
                <basic_string<i8>>::append_string_view_0(ret, line);
                <basic_string<i8>>::push_back(ret, b'\n' as i8);
            }
            continue;
        }
        <basic_string<i8>>::append_string_view_0(ret, line);
        <basic_string<i8>>::push_back(ret, b'\n' as i8);
        if line.__Cr_starts_with_i8_ptr_const_e23b3(c"<script>:L: ".as_ptr())
            && line.__Cr_find_i8_ptr_usize_const_47807(c"Error".as_ptr(), 0) != usize::MAX
        {
            skip = 2;
        }
    }
    core::mem::forget(_out);
}

pub unsafe fn NormalizeStdout(
    ret: *mut basic_string<i8>,
    text: *mut basic_string<i8>,
    path_a: *const basic_string<i8>,
    path_b: *const basic_string<i8>,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        <basic_string<i8>>::ctor_0(t_1.p(), c"<script>".as_ptr(), rt::zeroed!(allocator<i8>));
        ReplaceAll(text, path_a, t_1.live());
    }
    {
        rt::temp!(t_2, basic_string<i8>);
        <basic_string<i8>>::ctor_0(t_2.p(), c"<script>".as_ptr(), rt::zeroed!(allocator<i8>));
        ReplaceAll(text, path_b, t_2.live());
    }
    NormalizePositions(text);
    DropSourceEchoLines(ret, text);
}

/// Keeps only the error lines of stderr: uncaught exception reports contain
/// a source echo and a caret line that differ after printing.
pub unsafe fn NormalizeStderr(
    ret: *mut basic_string<i8>,
    text: *mut basic_string<i8>,
    path_a: *const basic_string<i8>,
    path_b: *const basic_string<i8>,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        <basic_string<i8>>::ctor_0(t_1.p(), c"<script>".as_ptr(), rt::zeroed!(allocator<i8>));
        ReplaceAll(text, path_a, t_1.live());
    }
    {
        rt::temp!(t_2, basic_string<i8>);
        <basic_string<i8>>::ctor_0(t_2.p(), c"<script>".as_ptr(), rt::zeroed!(allocator<i8>));
        ReplaceAll(text, path_b, t_2.live());
    }
    NormalizePositions(text);
    <basic_string<i8>>::ctor(ret);
    let _out = rt::guard(ret);
    let mut pos: usize = 0;
    while pos < <basic_string<i8>>::__Cr_size_const_a6eef(text) {
        let mut end = <basic_string<i8>>::find(text, b'\n' as i8, pos);
        if end == usize::MAX {
            end = <basic_string<i8>>::__Cr_size_const_a6eef(text);
        }
        let line = basic_string_view::<i8, char_traits_i8>::new_T(
            <basic_string<i8>>::__Cr_data_2ff9e(text).add(pos),
            end.wrapping_sub(pos),
        );
        pos = end.wrapping_add(1);
        if line.__Cr_starts_with_i8_ptr_const_e23b3(c"    at ".as_ptr()) {
            continue;
        }
        let error_like = line.__Cr_find_i8_ptr_usize_const_47807(c"Error".as_ptr(), 0) != usize::MAX
            || line.__Cr_find_i8_ptr_usize_const_47807(c"error".as_ptr(), 0) != usize::MAX
            || line.__Cr_find_i8_ptr_usize_const_47807(c"Uncaught".as_ptr(), 0) != usize::MAX
            || line.__Cr_find_i8_ptr_usize_const_47807(c"Warning".as_ptr(), 0) != usize::MAX;
        if !error_like {
            continue;
        }
        <basic_string<i8>>::append_string_view_0(ret, line);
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

impl rt::Destroy for RunSummary {
    #[inline(always)]
    unsafe fn destroy(this: *mut RunSummary) { RunSummary::dtor(this) }
}

impl RunSummary {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).timed_out = false;
        (*this).exit_code = -1;
        (*this).signal = 0;
        <basic_string<i8>>::ctor(&raw mut (*this).stdout_norm);
        <basic_string<i8>>::ctor(&raw mut (*this).stderr_norm);
        <basic_string<i8>>::ctor(&raw mut (*this).raw_stdout);
        <basic_string<i8>>::ctor(&raw mut (*this).raw_stderr);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).raw_stderr);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).raw_stdout);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).stderr_norm);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).stdout_norm);
    }

    #[inline]
    pub unsafe fn op_eq(this: *const Self, other: *const Self) -> bool {
        (*this).timed_out == (*other).timed_out
            && (*this).exit_code == (*other).exit_code
            && (*this).signal == (*other).signal
            && op_eq_i8_char_traits_i8_allocator_i8_string_ref(
                &raw const (*this).stdout_norm,
                &raw const (*other).stdout_norm,
            )
            && op_eq_i8_char_traits_i8_allocator_i8_string_ref(
                &raw const (*this).stderr_norm,
                &raw const (*other).stderr_norm,
            )
    }

    #[inline]
    pub unsafe fn Describe(ret: *mut basic_string<i8>, this: *const Self) {
        if (*this).timed_out {
            <basic_string<i8>>::ctor_0(ret, c"timeout".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        if (*this).signal != 0 {
            StringPrintf(ret, c"signal %d".as_ptr(), rt::va!((*this).signal));
            return;
        }
        StringPrintf(ret, c"exit %d".as_ptr(), rt::va!((*this).exit_code));
    }
}

pub unsafe fn FirstDifference(ret: *mut basic_string<i8>, a: *const basic_string<i8>, b: *const basic_string<i8>) {
    let mut pos: usize = 0;
    let limit = <basic_string<i8>>::__Cr_size_const_a6eef(a).min(<basic_string<i8>>::__Cr_size_const_a6eef(b));
    while pos < limit
        && *<basic_string<i8>>::__Cr_op_index_usize_const_95e27(a, pos)
            == *<basic_string<i8>>::__Cr_op_index_usize_const_95e27(b, pos)
    {
        pos = pos.wrapping_add(1);
    }
    let line_of = FirstDifference_Lambda { _empty: 0 };
    {
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_4, basic_string<i8>);
        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
            t_1.p(),
            {
                op_add_i8_char_traits_i8_allocator_i8_3740(t_2.p(), c"original: ".as_ptr(), {
                    FirstDifference_Lambda::call(t_3.p(), &raw const line_of, a, pos);
                    t_3.live()
                });
                t_2.live()
            },
            c" | printed: ".as_ptr(),
        );
        op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(ret, t_1.live(), {
            FirstDifference_Lambda::call(t_4.p(), &raw const line_of, b, pos);
            t_4.live()
        });
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FirstDifference_Lambda {
    pub _empty: u8,
}

impl FirstDifference_Lambda {
    #[inline]
    pub unsafe fn call(ret: *mut basic_string<i8>, this: *const Self, s: *const basic_string<i8>, p: usize) {
        let mut start = <basic_string<i8>>::rfind(s, b'\n' as i8, if p == 0 { 0 } else { p.wrapping_sub(1) });
        start = if start == usize::MAX { 0 } else { start.wrapping_add(1) };
        let end = <basic_string<i8>>::find(s, b'\n' as i8, p);
        <basic_string<i8>>::__Cr_substr_usize_usize_const_bd081(
            ret,
            s,
            start,
            if end == usize::MAX { usize::MAX } else { end.wrapping_sub(start) },
        );
        let _line = rt::guard(ret);
        if <basic_string<i8>>::__Cr_size_const_a6eef(ret) > 160 {
            {
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_1, basic_string<i8>);
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                    t_1.p(),
                    {
                        <basic_string<i8>>::__Cr_substr_usize_usize_const_bd081(t_2.p(), ret, 0, 160);
                        t_2.live()
                    },
                    c"...".as_ptr(),
                );
                <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(ret, t_1.live());
            }
        }
        core::mem::forget(_line);
    }
}

// --- the harness
// ---------------------------------------------------------------

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Harness {
    pub options_: Options,
    pub files_: vector_string,
    pub results_: vector_FileResult,
    pub next_: atomic_usize,
    pub done_: atomic_usize,
    pub mutex_: mutex,
    pub events_: JsonlWriter,
    pub stopwatch_: Stopwatch,
    pub last_progress_us_: usize,
}

impl rt::Destroy for Harness {
    #[inline(always)]
    unsafe fn destroy(this: *mut Harness) { Harness::dtor(this) }
}

impl Harness {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        JsonlWriter::dtor(&raw mut (*this).events_);
        vector_FileResult::__Cr_dtor_7ad2f(&raw mut (*this).results_);
        vector_string::__Cr_dtor_617c0(&raw mut (*this).files_);
        Options::dtor(&raw mut (*this).options_);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, options: *const Options, files: *mut vector_string) {
        Options::ctor_Options_ref(&raw mut (*this).options_, options);
        (*this).files_ = vector_string::__Cr_new_T_8c437(files);
        vector_FileResult::__Cr_ctor_usize_b91e8(
            &raw mut (*this).results_,
            vector_string::size(&raw const (*this).files_),
        );
        (*this).next_ = atomic_usize::__Cr_new_T_c444d(0);
        (*this).done_ = atomic_usize::__Cr_new_T_c444d(0);
        (*this).mutex_ = mutex::new();
        (*this).events_ = JsonlWriter::new();
        (*this).stopwatch_ = Stopwatch::new();
        (*this).last_progress_us_ = 0;
    }

    pub unsafe fn Run(this: *mut Self) -> bool {
        if !<basic_string<i8>>::__Cr_empty_const_672c8(&raw const (*this).options_.events_path)
            && !JsonlWriter::Open(
                &raw mut (*this).events_,
                &raw const (*this).options_.events_path,
                /* truncate= */ true,
            )
        {
            return false;
        }
        rt::local!(error, basic_string<i8>);
        <basic_string<i8>>::ctor(error);
        let _error = rt::guard(error);
        let mut clean_work_dir = false;
        if (*this).options_.run {
            if <basic_string<i8>>::__Cr_empty_const_672c8(&raw const (*this).options_.work_dir) {
                let mut tmpl: [i8; 30] = const { rt::chars(b"/tmp/redline-roundtrip.XXXXXX") };
                if mkdtemp(&raw mut tmpl as *mut i8).is_null() {
                    Log(
                        log_level::kError,
                        *kLog.p(),
                        c"mkdtemp failed: %s".as_ptr(),
                        rt::va!(strerror(*__errno_location())),
                    );
                    return false;
                }
                {
                    rt::temp!(t_1, basic_string<i8>);
                    <basic_string<i8>>::ctor_0(t_1.p(), &raw mut tmpl as *const i8, rt::zeroed!(allocator<i8>));
                    <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*this).options_.work_dir, t_1.live());
                }
                clean_work_dir = true;
            } else if !MakeDirectories(&raw const (*this).options_.work_dir, error) {
                Log(
                    log_level::kError,
                    *kLog.p(),
                    c"%s".as_ptr(),
                    rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(error)),
                );
                return false;
            }
        }
        if !<basic_string<i8>>::__Cr_empty_const_672c8(&raw const (*this).options_.out_dir)
            && !MakeDirectories(&raw const (*this).options_.out_dir, error)
        {
            Log(
                log_level::kError,
                *kLog.p(),
                c"%s".as_ptr(),
                rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(error)),
            );
            return false;
        }
        if (*this).options_.v8_check && !InitializeV8(&raw const (*this).options_.v8_flags, error) {
            Log(
                log_level::kError,
                *kLog.p(),
                c"%s".as_ptr(),
                rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(error)),
            );
            return false;
        }
        let jobs = (*this).options_.jobs.min(vector_string::size(&raw const (*this).files_) as i32).max(1);
        {
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            Log(
                log_level::kInfo,
                *kLog.p(),
                c"%zu files, %d workers, v8-check=%s, run=%s%s".as_ptr(),
                rt::va!(
                    vector_string::size(&raw const (*this).files_),
                    jobs,
                    if (*this).options_.v8_check { c"yes".as_ptr() } else { c"no".as_ptr() },
                    if (*this).options_.run { c"yes".as_ptr() } else { c"no".as_ptr() },
                    if (*this).options_.run {
                        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                            t_2.p(),
                            {
                                op_add_i8_char_traits_i8_allocator_i8(
                                    t_3.p(),
                                    c" (".as_ptr(),
                                    &raw const (*this).options_.d8,
                                );
                                t_3.live()
                            },
                            c")".as_ptr(),
                        );
                        <basic_string<i8>>::__Cr_c_str_const_e0295(t_2.live())
                    } else {
                        rt::EMPTY.as_ptr()
                    }
                ),
            );
        }
        let mut threads = vector_thread::new();
        let _threads = rt::guard(&raw mut threads);
        vector_thread::__Cr_reserve_usize_0bfd4(&raw mut threads, jobs as usize);
        for i in 0..jobs {
            vector_thread::emplace_back_Lambda(&raw mut threads, &mut Harness_Run_Lambda { this_: this, i });
        }
        for thread in rt::each(vector_thread::begin(&raw mut threads).__i_, vector_thread::end(&raw mut threads).__i_) {
            join(thread);
        }
        if clean_work_dir {
            for i in 0..jobs {
                {
                    rt::temp!(t_4, basic_string<i8>);
                    StringPrintf(
                        t_4.p(),
                        c"%s/%d.a.js".as_ptr(),
                        rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(&raw const (*this).options_.work_dir), i),
                    );
                    remove(<basic_string<i8>>::__Cr_c_str_const_e0295(t_4.live()));
                }
                {
                    rt::temp!(t_5, basic_string<i8>);
                    StringPrintf(
                        t_5.p(),
                        c"%s/%d.b.js".as_ptr(),
                        rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(&raw const (*this).options_.work_dir), i),
                    );
                    remove(<basic_string<i8>>::__Cr_c_str_const_e0295(t_5.live()));
                }
            }
            rmdir(<basic_string<i8>>::__Cr_c_str_const_e0295(&raw const (*this).options_.work_dir));
        }
        JsonlWriter::Flush(&raw mut (*this).events_);
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Harness_Run_Lambda {
    pub this_: *mut Harness,
    pub i: i32,
}

impl Harness_Run_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) { Harness::Worker((*this).this_, (*this).i); }
}

impl Harness {
    pub unsafe fn Worker(this: *mut Self, worker_id: i32) {
        let mut checker = unique_ptr_SyntaxChecker::new_157();
        let _checker = rt::guard(&raw mut checker);
        if (*this).options_.v8_check {
            unique_ptr_SyntaxChecker::op_assign_unique_ptr_SyntaxChecker_ref(
                &raw mut checker,
                &mut rt::scoped(make_unique_SyntaxChecker_0()).0,
            );
        }
        loop {
            let index = __Cr___atomic_base_b8bb1::<usize>::fetch_add_usize(
                &raw mut (*this).next_.base,
                1,
                memory_order_seq_cst,
            );
            if index >= vector_string::size(&raw const (*this).files_) {
                break;
            }
            rt::local!(result, FileResult);
            Self::ProcessFile(result, this, index, checker.get(), worker_id);
            let _result = rt::guard(result);
            FileResult::op_assign(vector_FileResult::op_index(&raw mut (*this).results_, index), result);
            if JsonlWriter::is_open(&raw const (*this).events_) {
                rt::local!(record, JsonObject);
                JsonObject::ctor(record);
                let _record = rt::guard(record);
                JsonObject::Add_bool(
                    JsonObject::Add(
                        JsonObject::Add(
                            JsonObject::Add(
                                JsonObject::Add_usize(
                                    JsonObject::Add_usize(
                                        JsonObject::Add_string_view(
                                            JsonObject::Add_i8_ptr(
                                                JsonObject::Add_string_view(
                                                    record,
                                                    basic_string_view::<i8, char_traits_i8> {
                                                        __data_: c"file".as_ptr(),
                                                        __size_: 4,
                                                        _of: std::marker::PhantomData,
                                                    },
                                                    <basic_string<i8>>::to_string_view(vector_string::op_index(
                                                        &raw mut (*this).files_,
                                                        index,
                                                    )),
                                                ),
                                                basic_string_view::<i8, char_traits_i8> {
                                                    __data_: c"verdict".as_ptr(),
                                                    __size_: 7,
                                                    _of: std::marker::PhantomData,
                                                },
                                                *(kVerdictNames.p() as *const *const i8)
                                                    .offset((*result).verdict as isize),
                                            ),
                                            basic_string_view::<i8, char_traits_i8> {
                                                __data_: c"detail".as_ptr(),
                                                __size_: 6,
                                                _of: std::marker::PhantomData,
                                            },
                                            <basic_string<i8>>::to_string_view(&raw const (*result).detail),
                                        ),
                                        basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"bytes".as_ptr(),
                                            __size_: 5,
                                            _of: std::marker::PhantomData,
                                        },
                                        (*result).bytes,
                                    ),
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"nodes".as_ptr(),
                                        __size_: 5,
                                        _of: std::marker::PhantomData,
                                    },
                                    (*result).nodes,
                                ),
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"parse_ms".as_ptr(),
                                    __size_: 8,
                                    _of: std::marker::PhantomData,
                                },
                                (*result).parse_ms,
                            ),
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"print_ms".as_ptr(),
                                __size_: 8,
                                _of: std::marker::PhantomData,
                            },
                            (*result).print_ms,
                        ),
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"run_ms".as_ptr(),
                            __size_: 6,
                            _of: std::marker::PhantomData,
                        },
                        (*result).run_ms,
                    ),
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"original_exit_zero".as_ptr(),
                        __size_: 18,
                        _of: std::marker::PhantomData,
                    },
                    (*result).original_exit_zero,
                );
                JsonlWriter::Write(&raw mut (*this).events_, record);
            }
            let done = __Cr___atomic_base_b8bb1::<usize>::fetch_add_usize(
                &raw mut (*this).done_.base,
                1,
                memory_order_seq_cst,
            )
            .wrapping_add(1);
            let now = Stopwatch::ElapsedUs(&raw const (*this).stopwatch_);
            rt::local!(lock, scoped_lock_mutex);
            scoped_lock_mutex::ctor(lock, &raw mut (*this).mutex_);
            let _lock = rt::guard(lock);
            if IsRealFailure((*result).verdict) {
                Log(
                    log_level::kInfo,
                    *kLog.p(),
                    c"%s: %s: %s".as_ptr(),
                    rt::va!(
                        *(kVerdictNames.p() as *const *const i8).offset((*result).verdict as isize),
                        <basic_string<i8>>::__Cr_c_str_const_e0295(vector_string::op_index(
                            &raw mut (*this).files_,
                            index
                        )),
                        <basic_string<i8>>::__Cr_c_str_const_e0295(&raw const (*result).detail)
                    ),
                );
            }
            if now.wrapping_sub((*this).last_progress_us_) > 5000000
                || done == vector_string::size(&raw const (*this).files_)
            {
                (*this).last_progress_us_ = now;
                Log(
                    log_level::kInfo,
                    *kLog.p(),
                    c"%zu/%zu files (%.0f s)".as_ptr(),
                    rt::va!(done, vector_string::size(&raw const (*this).files_), now as f64 / 1e6),
                );
            }
        }
    }

    pub unsafe fn RunD8(
        ret: *mut RunSummary,
        this: *mut Self,
        argv: *const vector_string,
        path_a: *const basic_string<i8>,
        path_b: *const basic_string<i8>,
        run_ms: *mut f64,
    ) {
        rt::local!(r, SubprocessResult);
        RunSubprocess(r, argv, (*this).options_.timeout_ms, &rt::scoped(vector_string::new()).0, (1i32 << 20) as usize);
        let _r = rt::guard(r);
        *run_ms += (*r).elapsed_us as f64 / 1000.0;
        RunSummary::ctor(ret);
        let _summary = rt::guard(ret);
        (*ret).timed_out = (*r).timed_out;
        (*ret).exit_code = (*r).exit_code;
        (*ret).signal = (*r).signal;
        <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(&raw mut (*ret).raw_stdout, &raw const (*r).stdout_data);
        <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(&raw mut (*ret).raw_stderr, &raw const (*r).stderr_data);
        {
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_1, basic_string<i8>);
            NormalizeStdout(
                t_1.p(),
                {
                    <basic_string<i8>>::__Cr_ctor_string_ref_366d5(t_2.p(), &raw const (*r).stdout_data);
                    t_2.live()
                },
                path_a,
                path_b,
            );
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*ret).stdout_norm, t_1.live());
        }
        {
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            NormalizeStderr(
                t_3.p(),
                {
                    <basic_string<i8>>::__Cr_ctor_string_ref_366d5(t_4.p(), &raw const (*r).stderr_data);
                    t_4.live()
                },
                path_a,
                path_b,
            );
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*ret).stderr_norm, t_3.live());
        }
        if !(*r).started {
            {
                rt::temp!(t_5, basic_string<i8>);
                op_add_i8_char_traits_i8_allocator_i8(t_5.p(), c"redline: ".as_ptr(), &raw const (*r).error);
                <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*ret).stderr_norm, t_5.live());
            }
        }
        core::mem::forget(_summary);
    }

    pub unsafe fn KeepFailure(
        this: *mut Self,
        path: *const basic_string<i8>,
        source: *const basic_string<i8>,
        printed: *const basic_string<i8>,
        result: *const FileResult,
        a: *const RunSummary,
        b: *const RunSummary,
    ) {
        if <basic_string<i8>>::__Cr_empty_const_672c8(&raw const (*this).options_.out_dir) {
            return;
        }
        let mut base = rt::room!(basic_string<i8>);
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
                t_1.p(),
                &raw const (*this).options_.out_dir,
                c"/".as_ptr(),
            );
            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(&raw mut base, t_1.live(), {
                BaseName(t_2.p(), path);
                t_2.live()
            });
        }
        let _base = rt::guard(&raw mut base);
        rt::local!(error, basic_string<i8>);
        <basic_string<i8>>::ctor(error);
        let _error = rt::guard(error);
        WriteStringToFile(&raw const base, <basic_string<i8>>::to_string_view(source), error);
        if !<basic_string<i8>>::__Cr_empty_const_672c8(printed) {
            {
                rt::temp!(t_3, basic_string<i8>);
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
                    t_3.p(),
                    &raw const base,
                    c".printed.js".as_ptr(),
                );
                WriteStringToFile(t_3.live(), <basic_string<i8>>::to_string_view(printed), error);
            }
        }
        let mut report = rt::room!(basic_string<i8>);
        {
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                t_4.p(),
                {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_5.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_6.p(),
                                *(kVerdictNames.p() as *const *const i8).offset((*result).verdict as isize),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_6.live()
                        },
                        c": ".as_ptr(),
                    );
                    t_5.live()
                },
                &raw const (*result).detail,
            );
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(&raw mut report, t_4.live(), c"\n".as_ptr());
        }
        let _report = rt::guard(&raw mut report);
        if !a.is_null() {
            {
                rt::temp!(t_12, basic_string<i8>);
                rt::temp!(t_11, basic_string<i8>);
                rt::temp!(t_10, basic_string<i8>);
                rt::temp!(t_9, basic_string<i8>);
                rt::temp!(t_8, basic_string<i8>);
                rt::temp!(t_7, basic_string<i8>);
                op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                    t_7.p(),
                    {
                        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                            t_8.p(),
                            {
                                op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                                    t_9.p(),
                                    {
                                        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                            t_10.p(),
                                            {
                                                op_add_i8_char_traits_i8_allocator_i8_3740(
                                                    t_11.p(),
                                                    c"\n=== original: ".as_ptr(),
                                                    {
                                                        RunSummary::Describe(t_12.p(), a);
                                                        t_12.live()
                                                    },
                                                );
                                                t_11.live()
                                            },
                                            c"\n--- stdout\n".as_ptr(),
                                        );
                                        t_10.live()
                                    },
                                    &raw const (*a).raw_stdout,
                                );
                                t_9.live()
                            },
                            c"\n--- stderr\n".as_ptr(),
                        );
                        t_8.live()
                    },
                    &raw const (*a).raw_stderr,
                );
                <basic_string<i8>>::op_add_assign_string_ref(&raw mut report, t_7.live());
            }
        }
        if !b.is_null() {
            {
                rt::temp!(t_18, basic_string<i8>);
                rt::temp!(t_17, basic_string<i8>);
                rt::temp!(t_16, basic_string<i8>);
                rt::temp!(t_15, basic_string<i8>);
                rt::temp!(t_14, basic_string<i8>);
                rt::temp!(t_13, basic_string<i8>);
                op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                    t_13.p(),
                    {
                        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                            t_14.p(),
                            {
                                op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                                    t_15.p(),
                                    {
                                        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                            t_16.p(),
                                            {
                                                op_add_i8_char_traits_i8_allocator_i8_3740(
                                                    t_17.p(),
                                                    c"\n=== printed: ".as_ptr(),
                                                    {
                                                        RunSummary::Describe(t_18.p(), b);
                                                        t_18.live()
                                                    },
                                                );
                                                t_17.live()
                                            },
                                            c"\n--- stdout\n".as_ptr(),
                                        );
                                        t_16.live()
                                    },
                                    &raw const (*b).raw_stdout,
                                );
                                t_15.live()
                            },
                            c"\n--- stderr\n".as_ptr(),
                        );
                        t_14.live()
                    },
                    &raw const (*b).raw_stderr,
                );
                <basic_string<i8>>::op_add_assign_string_ref(&raw mut report, t_13.live());
            }
        }
        {
            rt::temp!(t_19, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
                t_19.p(),
                &raw const base,
                c".report.txt".as_ptr(),
            );
            WriteStringToFile(t_19.live(), <basic_string<i8>>::to_string_view(&raw const report), error);
        }
    }

    pub unsafe fn ProcessFile(
        ret: *mut FileResult,
        this: *mut Self,
        index: usize,
        checker: *mut SyntaxChecker,
        worker_id: i32,
    ) {
        let path = vector_string::op_index(&raw mut (*this).files_, index) as *const basic_string<i8>;
        FileResult::ctor(ret);
        let _result = rt::guard(ret);
        rt::local!(source, basic_string<i8>);
        <basic_string<i8>>::ctor(source);
        let _source = rt::guard(source);
        rt::local!(error, basic_string<i8>);
        <basic_string<i8>>::ctor(error);
        let _error = rt::guard(error);
        if !ReadFileToString(path, source, error) {
            (*ret).verdict = verdict::kSkipped;
            <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(&raw mut (*ret).detail, error);
            core::mem::forget(_result);
            return;
        }
        (*ret).bytes = <basic_string<i8>>::__Cr_size_const_a6eef(source);
        rt::local!(meta, TestMeta);
        ExtractMeta(meta, source, path);
        let _meta = rt::guard(meta);
        if (*meta).is_module {
            (*ret).verdict = verdict::kSkipped;
            <basic_string<i8>>::op_assign_i8_ptr(&raw mut (*ret).detail, c"module".as_ptr());
            core::mem::forget(_result);
            return;
        }
        // test262 onlyStrict tests are run with a "use strict" prologue.
        rt::local!(effective_source, basic_string<i8>);
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(effective_source, source);
        let _effective_source = rt::guard(effective_source);
        if (*meta).only_strict && !(*meta).raw {
            {
                rt::temp!(t_1, basic_string<i8>);
                op_add_i8_char_traits_i8_allocator_i8(t_1.p(), c"\"use strict\";\n".as_ptr(), source);
                <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(effective_source, t_1.live());
            }
        }
        // 1. V8's verdict on the original.
        let mut v8_accepts = true;
        rt::local!(v8_message, basic_string<i8>);
        <basic_string<i8>>::ctor(v8_message);
        let _v8_message = rt::guard(v8_message);
        if !checker.is_null() {
            v8_accepts =
                SyntaxChecker::Accepts(checker, <basic_string<i8>>::to_string_view(effective_source), v8_message);
        }
        // 2. Ours.
        let parse_options = crate::experimental::redline::fast::parser::ParseOptions::new();
        rt::local!(parse_error, ParseError);
        ParseError::ctor(parse_error);
        let _parse_error = rt::guard(parse_error);
        let mut stopwatch = Stopwatch::new();
        let mut tree = Parser::ParseScript(
            <basic_string<i8>>::to_string_view(effective_source),
            &raw const parse_options,
            parse_error,
        );
        let _tree = rt::guard(&raw mut tree);
        (*ret).parse_ms = Stopwatch::ElapsedUs(&raw const stopwatch) as f64 / 1000.0;
        if !tree.to_bool() {
            if !v8_accepts {
                (*ret).verdict = verdict::kBothReject;
                {
                    rt::temp!(t_2, basic_string<i8>);
                    ParseError::ToString(t_2.p(), parse_error);
                    <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*ret).detail, t_2.live());
                }
            } else {
                (*ret).verdict = verdict::kFalseReject;
                {
                    rt::temp!(t_3, basic_string<i8>);
                    ParseError::ToString(t_3.p(), parse_error);
                    <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*ret).detail, t_3.live());
                }
                {
                    rt::temp!(t_4, basic_string<i8>);
                    <basic_string<i8>>::ctor_0(t_4.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                    Self::KeepFailure(
                        this,
                        path,
                        source,
                        t_4.live(),
                        ret,
                        std::ptr::null::<RunSummary>(),
                        std::ptr::null::<RunSummary>(),
                    );
                }
            }
            core::mem::forget(_result);
            return;
        }
        (*ret).nodes = CountNodes(Tree::root(tree.op_arrow()) as *const Node);
        if !v8_accepts {
            (*ret).verdict = verdict::kFalseAccept;
            <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(&raw mut (*ret).detail, v8_message);
            core::mem::forget(_result);
            return;
        }
        // 2b. Optionally rename every binding (scope analysis self-test).
        if (*this).options_.rename {
            let mut analysis = ScopeAnalysis::Analyze(tree.get());
            let _analysis = rt::guard(&raw mut analysis);
            RenameAllBindings(
                tree.get(),
                analysis.get(),
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"v".as_ptr(),
                    __size_: 1,
                    _of: std::marker::PhantomData,
                },
                (*this).options_.rename_scope,
            );
        }
        // 3. Print and check the fixpoint.
        Stopwatch::Restart(&raw mut stopwatch);
        let print_options = PrintOptions::new();
        rt::local!(printed, basic_string<i8>);
        Print(printed, Tree::root(tree.op_arrow()) as *const Node, &raw const print_options);
        let _printed = rt::guard(printed);
        (*ret).print_ms = Stopwatch::ElapsedUs(&raw const stopwatch) as f64 / 1000.0;
        rt::local!(reparse_error, ParseError);
        ParseError::ctor(reparse_error);
        let _reparse_error = rt::guard(reparse_error);
        let mut second =
            Parser::ParseScript(<basic_string<i8>>::to_string_view(printed), &raw const parse_options, reparse_error);
        let _second = rt::guard(&raw mut second);
        if !second.to_bool() {
            (*ret).verdict = verdict::kReparseError;
            {
                rt::temp!(t_5, basic_string<i8>);
                ParseError::ToString(t_5.p(), reparse_error);
                <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*ret).detail, t_5.live());
            }
            Self::KeepFailure(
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
        rt::local!(printed_again, basic_string<i8>);
        Print(printed_again, Tree::root(second.op_arrow()) as *const Node, &raw const print_options);
        let _printed_again = rt::guard(printed_again);
        if !op_eq_i8_char_traits_i8_allocator_i8_string_ref(printed_again, printed) {
            (*ret).verdict = verdict::kFixpointMismatch;
            {
                rt::temp!(t_6, basic_string<i8>);
                FirstDifference(t_6.p(), printed, printed_again);
                <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*ret).detail, t_6.live());
            }
            Self::KeepFailure(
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
            && !SyntaxChecker::Accepts(checker, <basic_string<i8>>::to_string_view(printed), v8_message)
        {
            (*ret).verdict = verdict::kPrintedRejectedByV8;
            <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(&raw mut (*ret).detail, v8_message);
            Self::KeepFailure(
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
        if !(*this).options_.run {
            (*ret).verdict = verdict::kOk;
            core::mem::forget(_result);
            return;
        }
        // 5. Behavioural comparison on d8.
        rt::local!(path_a, basic_string<i8>);
        StringPrintf(
            path_a,
            c"%s/%d.a.js".as_ptr(),
            rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(&raw const (*this).options_.work_dir), worker_id),
        );
        let _path_a = rt::guard(path_a);
        rt::local!(path_b, basic_string<i8>);
        StringPrintf(
            path_b,
            c"%s/%d.b.js".as_ptr(),
            rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(&raw const (*this).options_.work_dir), worker_id),
        );
        let _path_b = rt::guard(path_b);
        if !WriteStringToFile(path_a, <basic_string<i8>>::to_string_view(effective_source), error)
            || !WriteStringToFile(path_b, <basic_string<i8>>::to_string_view(printed), error)
        {
            (*ret).verdict = verdict::kEnvError;
            <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(&raw mut (*ret).detail, error);
            core::mem::forget(_result);
            return;
        }
        let mut argv = vector_string::new();
        let _argv = rt::guard(&raw mut argv);
        vector_string::__Cr_push_back_string_ref_ccded(&raw mut argv, &raw const (*this).options_.d8);
        for arg in rt::each(
            vector_string::begin(&raw mut (*this).options_.d8_args).__i_,
            vector_string::end(&raw mut (*this).options_.d8_args).__i_,
        ) {
            vector_string::__Cr_push_back_string_ref_ccded(&raw mut argv, arg);
        }
        for flag in
            rt::each(vector_string::begin(&raw mut (*meta).flags).__i_, vector_string::end(&raw mut (*meta).flags).__i_)
        {
            vector_string::__Cr_push_back_string_ref_ccded(&raw mut argv, flag);
        }
        for preload in rt::each(
            vector_string::begin(&raw mut (*this).options_.preload).__i_,
            vector_string::end(&raw mut (*this).options_.preload).__i_,
        ) {
            vector_string::__Cr_push_back_string_ref_ccded(&raw mut argv, preload);
        }
        for file in
            rt::each(vector_string::begin(&raw mut (*meta).files).__i_, vector_string::end(&raw mut (*meta).files).__i_)
        {
            if <basic_string<i8>>::__Cr_empty_const_672c8(file)
                || *<basic_string<i8>>::__Cr_op_index_usize_const_95e27(file, 0) as u8 == b'/'
                || FileExists(file)
            {
                vector_string::__Cr_push_back_string_ref_ccded(&raw mut argv, file);
            } else {
                {
                    rt::temp!(t_8, basic_string<i8>);
                    rt::temp!(t_7, basic_string<i8>);
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                        t_7.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
                                t_8.p(),
                                &raw const (*this).options_.files_base,
                                c"/".as_ptr(),
                            );
                            t_8.live()
                        },
                        file,
                    );
                    vector_string::__Cr_push_back_string_ref_206d1(&raw mut argv, t_7.live());
                }
            }
        }
        vector_string::__Cr_push_back_string_ref_ccded(&raw mut argv, path_a);
        rt::local!(a, RunSummary);
        Self::RunD8(a, this, &raw const argv, path_a, path_b, &raw mut (*ret).run_ms);
        let _a = rt::guard(a);
        if (*a).timed_out {
            (*ret).verdict = verdict::kTimeout;
            {
                rt::temp!(t_9, basic_string<i8>);
                StringPrintf(
                    t_9.p(),
                    c"original timed out after %lld ms".as_ptr(),
                    rt::va!((*this).options_.timeout_ms as i64),
                );
                <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*ret).detail, t_9.live());
            }
            core::mem::forget(_result);
            return;
        }
        if <basic_string<i8>>::find_i8_ptr_usize_const(&raw const (*a).raw_stderr, c"unrecognized flag".as_ptr(), 0)
            != usize::MAX
            || <basic_string<i8>>::find_i8_ptr_usize_const(
                &raw const (*a).raw_stderr,
                c"Error: unknown flag".as_ptr(),
                0,
            ) != usize::MAX
            || <basic_string<i8>>::find_i8_ptr_usize_const(
                &raw const (*a).raw_stderr,
                c"Error loading file".as_ptr(),
                0,
            ) != usize::MAX
        {
            (*ret).verdict = verdict::kEnvError;
            let end = <basic_string<i8>>::find(&raw const (*a).raw_stderr, b'\n' as i8, 0);
            {
                rt::temp!(t_10, basic_string<i8>);
                <basic_string<i8>>::__Cr_substr_usize_usize_const_bd081(t_10.p(), &raw const (*a).raw_stderr, 0, end);
                <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*ret).detail, t_10.live());
            }
            core::mem::forget(_result);
            return;
        }
        (*ret).original_exit_zero = (*a).exit_code == 0;
        <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(vector_string::back(&raw mut argv), path_b);
        rt::local!(b, RunSummary);
        Self::RunD8(b, this, &raw const argv, path_a, path_b, &raw mut (*ret).run_ms);
        let _b = rt::guard(b);
        if RunSummary::op_eq(a, b) {
            (*ret).verdict = verdict::kOk;
            core::mem::forget(_result);
            return;
        }
        // Re-run both: is the test deterministic at all?
        <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(vector_string::back(&raw mut argv), path_a);
        rt::local!(a2, RunSummary);
        Self::RunD8(a2, this, &raw const argv, path_a, path_b, &raw mut (*ret).run_ms);
        let _a2 = rt::guard(a2);
        if !RunSummary::op_eq(a, a2) {
            (*ret).verdict = verdict::kFlaky;
            {
                rt::temp!(t_14, basic_string<i8>);
                rt::temp!(t_13, basic_string<i8>);
                rt::temp!(t_12, basic_string<i8>);
                rt::temp!(t_15, basic_string<i8>);
                rt::temp!(t_11, basic_string<i8>);
                op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                    t_11.p(),
                    {
                        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                            t_12.p(),
                            {
                                op_add_i8_char_traits_i8_allocator_i8_3740(
                                    t_13.p(),
                                    c"original differs from itself: ".as_ptr(),
                                    {
                                        RunSummary::Describe(t_14.p(), a);
                                        t_14.live()
                                    },
                                );
                                t_13.live()
                            },
                            c" vs ".as_ptr(),
                        );
                        t_12.live()
                    },
                    {
                        RunSummary::Describe(t_15.p(), a2);
                        t_15.live()
                    },
                );
                <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*ret).detail, t_11.live());
            }
            core::mem::forget(_result);
            return;
        }
        <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(vector_string::back(&raw mut argv), path_b);
        rt::local!(b2, RunSummary);
        Self::RunD8(b2, this, &raw const argv, path_a, path_b, &raw mut (*ret).run_ms);
        let _b2 = rt::guard(b2);
        if !RunSummary::op_eq(b, b2) {
            (*ret).verdict = verdict::kFlaky;
            {
                rt::temp!(t_19, basic_string<i8>);
                rt::temp!(t_18, basic_string<i8>);
                rt::temp!(t_17, basic_string<i8>);
                rt::temp!(t_20, basic_string<i8>);
                rt::temp!(t_16, basic_string<i8>);
                op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                    t_16.p(),
                    {
                        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                            t_17.p(),
                            {
                                op_add_i8_char_traits_i8_allocator_i8_3740(
                                    t_18.p(),
                                    c"printed differs from itself: ".as_ptr(),
                                    {
                                        RunSummary::Describe(t_19.p(), b);
                                        t_19.live()
                                    },
                                );
                                t_18.live()
                            },
                            c" vs ".as_ptr(),
                        );
                        t_17.live()
                    },
                    {
                        RunSummary::Describe(t_20.p(), b2);
                        t_20.live()
                    },
                );
                <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*ret).detail, t_16.live());
            }
            core::mem::forget(_result);
            return;
        }
        (*ret).verdict = verdict::kBehaviourMismatch;
        if (*a).timed_out != (*b).timed_out || (*a).exit_code != (*b).exit_code || (*a).signal != (*b).signal {
            {
                rt::temp!(t_24, basic_string<i8>);
                rt::temp!(t_23, basic_string<i8>);
                rt::temp!(t_22, basic_string<i8>);
                rt::temp!(t_25, basic_string<i8>);
                rt::temp!(t_21, basic_string<i8>);
                op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                    t_21.p(),
                    {
                        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                            t_22.p(),
                            {
                                op_add_i8_char_traits_i8_allocator_i8_3740(t_23.p(), c"status ".as_ptr(), {
                                    RunSummary::Describe(t_24.p(), a);
                                    t_24.live()
                                });
                                t_23.live()
                            },
                            c" vs ".as_ptr(),
                        );
                        t_22.live()
                    },
                    {
                        RunSummary::Describe(t_25.p(), b);
                        t_25.live()
                    },
                );
                <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*ret).detail, t_21.live());
            }
            if !<basic_string<i8>>::__Cr_empty_const_672c8(&raw const (*b).stderr_norm) {
                let end = <basic_string<i8>>::find(&raw const (*b).stderr_norm, b'\n' as i8, 0);
                {
                    rt::temp!(t_28, basic_string<i8>);
                    rt::temp!(t_27, basic_string<i8>);
                    rt::temp!(t_26, basic_string<i8>);
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_26.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_3740(t_27.p(), c" (".as_ptr(), {
                                <basic_string<i8>>::__Cr_substr_usize_usize_const_bd081(
                                    t_28.p(),
                                    &raw const (*b).stderr_norm,
                                    0,
                                    end,
                                );
                                t_28.live()
                            });
                            t_27.live()
                        },
                        c")".as_ptr(),
                    );
                    <basic_string<i8>>::op_add_assign_string_ref(&raw mut (*ret).detail, t_26.live());
                }
            }
        } else if !op_eq_i8_char_traits_i8_allocator_i8_string_ref(
            &raw const (*a).stdout_norm,
            &raw const (*b).stdout_norm,
        ) {
            {
                rt::temp!(t_30, basic_string<i8>);
                rt::temp!(t_29, basic_string<i8>);
                op_add_i8_char_traits_i8_allocator_i8_3740(t_29.p(), c"stdout: ".as_ptr(), {
                    FirstDifference(t_30.p(), &raw const (*a).stdout_norm, &raw const (*b).stdout_norm);
                    t_30.live()
                });
                <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*ret).detail, t_29.live());
            }
        } else {
            {
                rt::temp!(t_32, basic_string<i8>);
                rt::temp!(t_31, basic_string<i8>);
                op_add_i8_char_traits_i8_allocator_i8_3740(t_31.p(), c"stderr: ".as_ptr(), {
                    FirstDifference(t_32.p(), &raw const (*a).stderr_norm, &raw const (*b).stderr_norm);
                    t_32.live()
                });
                <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*ret).detail, t_31.live());
            }
        }
        Self::KeepFailure(this, path, source, printed, ret, a, b);
        core::mem::forget(_result);
    }

    pub unsafe fn Report(this: *mut Self) -> i32 {
        let mut counts: [usize; verdict::kCount as usize] = [0; verdict::kCount as usize];
        let mut ok_passing: usize = 0;
        let mut total_bytes: usize = 0;
        let mut total_parse_ms: f64 = 0.0;
        for r in rt::each(
            vector_FileResult::begin(&raw mut (*this).results_).__i_,
            vector_FileResult::end(&raw mut (*this).results_).__i_,
        ) {
            let p_1 = (&raw mut counts as *mut usize).add((*r).verdict as usize);
            *p_1 = (*p_1).wrapping_add(1);
            if (*r).verdict == verdict::kOk && (*r).original_exit_zero {
                ok_passing = ok_passing.wrapping_add(1);
            }
            total_bytes = total_bytes.wrapping_add((*r).bytes);
            total_parse_ms += (*r).parse_ms;
        }
        let total = vector_FileResult::size(&raw const (*this).results_);
        let mut v8_accepted: usize = 0;
        let mut real_failures: usize = 0;
        for v in 0..verdict::kCount as usize {
            let verdict = v as Verdict;
            if verdict != verdict::kBothReject && verdict != verdict::kFalseAccept && verdict != verdict::kSkipped {
                v8_accepted = v8_accepted.wrapping_add(*(&raw mut counts as *mut usize).add(v));
            }
            if IsRealFailure(verdict) {
                real_failures = real_failures.wrapping_add(*(&raw mut counts as *mut usize).add(v));
            }
        }
        let compared = counts[0].wrapping_add(counts[7]);
        rt::printf(
            c"\nroundtrip: %zu files, %.1f MB, %.1f s wall, parse %.0f ms total\n".as_ptr(),
            rt::va!(
                total,
                total_bytes as f64 / 1e6,
                Stopwatch::ElapsedSeconds(&raw const (*this).stopwatch_),
                total_parse_ms
            ),
        );
        for v in 0..verdict::kCount as usize {
            if *(&raw mut counts as *mut usize).add(v) == 0 && !IsRealFailure(v as Verdict) {
                continue;
            }
            rt::printf(
                c"  %-24s %6zu".as_ptr(),
                rt::va!(*(kVerdictNames.p() as *const *const i8).add(v), *(&raw mut counts as *mut usize).add(v)),
            );
            if v as Verdict == verdict::kOk && (*this).options_.run {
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
        for v in 0..verdict::kCount as usize {
            let verdict = v as Verdict;
            if !IsRealFailure(verdict) && verdict != verdict::kFalseAccept {
                continue;
            }
            if *(&raw mut counts as *mut usize).add(v) == 0 {
                continue;
            }
            rt::printf(
                c"\n%s (%zu):\n".as_ptr(),
                rt::va!(*(kVerdictNames.p() as *const *const i8).add(v), *(&raw mut counts as *mut usize).add(v)),
            );
            let mut listed: isize = 0;
            let mut i: usize = 0;
            while i < vector_FileResult::size(&raw const (*this).results_) && listed < (*this).options_.list {
                'next: {
                    if (*vector_FileResult::op_index(&raw mut (*this).results_, i)).verdict != verdict {
                        break 'next;
                    }
                    rt::printf(
                        c"  %s: %s\n".as_ptr(),
                        rt::va!(
                            <basic_string<i8>>::__Cr_c_str_const_e0295(vector_string::op_index(
                                &raw mut (*this).files_,
                                i
                            )),
                            <basic_string<i8>>::__Cr_c_str_const_e0295(
                                &raw const (*vector_FileResult::op_index(&raw mut (*this).results_, i)).detail
                            )
                        ),
                    );
                    listed = listed.wrapping_add(1);
                }
                i = i.wrapping_add(1);
            }
            if *(&raw mut counts as *mut usize).add(v) as isize > listed {
                rt::printf(
                    c"  ... %zu more\n".as_ptr(),
                    rt::va!((*(&raw mut counts as *mut usize).add(v)).wrapping_sub(listed as usize)),
                );
            }
        }
        let pass = real_failures as isize <= (*this).options_.max_failures;
        rt::printf(
            c"\n%s: %zu real failures (max %lld)\n".as_ptr(),
            rt::va!(
                if pass { c"PASS".as_ptr() as *const [i8; 5] } else { c"FAIL".as_ptr() as *const [i8; 5] } as *const i8,
                real_failures,
                (*this).options_.max_failures as i64
            ),
        );
        if pass { kExitOk } else { kExitFailure }
    }
}

pub unsafe fn ParseOptions(flags: *const Flags, options: *mut Options) -> bool {
    {
        rt::temp!(t_1, vector_string);
        Flags::GetList(
            t_1.p(),
            flags,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"dir".as_ptr(),
                __size_: 3,
                _of: std::marker::PhantomData,
            },
            b',' as i8,
        );
        vector_string::__Cr_op_assign_vector_string_ref_03688(&raw mut (*options).dirs, t_1.live());
    }
    vector_string::__Cr_op_assign_vector_string_ref_aa8bf(&raw mut (*options).files, Flags::positional(flags));
    {
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        Flags::GetString(
            t_2.p(),
            flags,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"suffix".as_ptr(),
                __size_: 6,
                _of: std::marker::PhantomData,
            },
            {
                <basic_string<i8>>::ctor_0(t_3.p(), c".js".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            },
        );
        <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*options).suffix, t_2.live());
    }
    (*options).max_files = Flags::GetInt(
        flags,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"max-files".as_ptr(),
            __size_: 9,
            _of: std::marker::PhantomData,
        },
        0,
    );
    (*options).sample = Flags::GetInt(
        flags,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"sample".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
        0,
    );
    (*options).seed = Flags::GetInt(
        flags,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"seed".as_ptr(),
            __size_: 4,
            _of: std::marker::PhantomData,
        },
        1,
    ) as usize;
    (*options).v8_check = Flags::GetBool(
        flags,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"v8-check".as_ptr(),
            __size_: 8,
            _of: std::marker::PhantomData,
        },
        true,
    );
    (*options).run = Flags::GetBool(
        flags,
        basic_string_view::<i8, char_traits_i8> { __data_: c"run".as_ptr(), __size_: 3, _of: std::marker::PhantomData },
        true,
    );
    if Flags::Has(
        flags,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"rename".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
    ) {
        (*options).rename = true;
        {
            rt::temp!(t_5, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            Flags::GetString(
                t_4.p(),
                flags,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"rename".as_ptr(),
                    __size_: 6,
                    _of: std::marker::PhantomData,
                },
                {
                    <basic_string<i8>>::ctor_0(t_5.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                    t_5.live()
                },
            );
            (*options).rename_scope = if op_eq_i8_char_traits_i8_allocator_i8(t_4.live(), c"all".as_ptr()) {
                rename_scope::kAll
            } else {
                rename_scope::kVariables
            };
        }
    }
    {
        rt::temp!(t_7, basic_string<i8>);
        rt::temp!(t_6, basic_string<i8>);
        Flags::GetString(
            t_6.p(),
            flags,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"v8-flags".as_ptr(),
                __size_: 8,
                _of: std::marker::PhantomData,
            },
            {
                <basic_string<i8>>::ctor_0(
                    t_7.p(),
                    c"--allow-natives-syntax --js-staging --js-decorators".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                t_7.live()
            },
        );
        <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*options).v8_flags, t_6.live());
    }
    {
        rt::temp!(t_9, basic_string<i8>);
        rt::temp!(t_8, basic_string<i8>);
        Flags::GetString(
            t_8.p(),
            flags,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"d8".as_ptr(),
                __size_: 2,
                _of: std::marker::PhantomData,
            },
            {
                <basic_string<i8>>::ctor_0(t_9.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                t_9.live()
            },
        );
        <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*options).d8, t_8.live());
    }
    if <basic_string<i8>>::__Cr_empty_const_672c8(&raw const (*options).d8) {
        let env = getenv(c"REDLINE_D8".as_ptr()) as *const i8;
        if !env.is_null() && *env.add(0) != 0 {
            <basic_string<i8>>::op_assign_i8_ptr(&raw mut (*options).d8, env);
        } else if {
            rt::temp!(t_10, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_10.p(), c"out/x64.release/d8".as_ptr(), rt::zeroed!(allocator<i8>));
            FileExists(t_10.live())
        } {
            <basic_string<i8>>::op_assign_i8_ptr(&raw mut (*options).d8, c"out/x64.release/d8".as_ptr());
        }
    }
    {
        rt::temp!(t_13, basic_string<i8>);
        rt::temp!(t_12, basic_string<i8>);
        rt::temp!(t_11, vector_string);
        SplitWhitespace(
            t_11.p(),
            <basic_string<i8>>::to_string_view({
                Flags::GetString(
                    t_12.p(),
                    flags,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"d8-args".as_ptr(),
                        __size_: 7,
                        _of: std::marker::PhantomData,
                    },
                    {
                        <basic_string<i8>>::ctor_0(
                            t_13.p(),
                            c"--allow-natives-syntax".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_13.live()
                    },
                );
                t_12.live()
            }),
        );
        vector_string::__Cr_op_assign_vector_string_ref_03688(&raw mut (*options).d8_args, t_11.live());
    }
    {
        rt::temp!(t_14, vector_string);
        Flags::GetList(
            t_14.p(),
            flags,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"preload".as_ptr(),
                __size_: 7,
                _of: std::marker::PhantomData,
            },
            b',' as i8,
        );
        vector_string::__Cr_op_assign_vector_string_ref_03688(&raw mut (*options).preload, t_14.live());
    }
    {
        rt::temp!(t_16, basic_string<i8>);
        rt::temp!(t_15, basic_string<i8>);
        Flags::GetString(
            t_15.p(),
            flags,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"files-base".as_ptr(),
                __size_: 10,
                _of: std::marker::PhantomData,
            },
            {
                <basic_string<i8>>::ctor_0(t_16.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                t_16.live()
            },
        );
        <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*options).files_base, t_15.live());
    }
    (*options).timeout_ms = Flags::GetInt(
        flags,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"timeout-ms".as_ptr(),
            __size_: 10,
            _of: std::marker::PhantomData,
        },
        10000,
    );
    {
        rt::temp!(t_18, basic_string<i8>);
        rt::temp!(t_17, basic_string<i8>);
        Flags::GetString(
            t_17.p(),
            flags,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"work-dir".as_ptr(),
                __size_: 8,
                _of: std::marker::PhantomData,
            },
            {
                <basic_string<i8>>::ctor_0(t_18.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                t_18.live()
            },
        );
        <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*options).work_dir, t_17.live());
    }
    (*options).jobs = Flags::GetInt(
        flags,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"jobs".as_ptr(),
            __size_: 4,
            _of: std::marker::PhantomData,
        },
        8,
    ) as i32;
    {
        rt::temp!(t_20, basic_string<i8>);
        rt::temp!(t_19, basic_string<i8>);
        Flags::GetString(
            t_19.p(),
            flags,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"events".as_ptr(),
                __size_: 6,
                _of: std::marker::PhantomData,
            },
            {
                <basic_string<i8>>::ctor_0(t_20.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                t_20.live()
            },
        );
        <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*options).events_path, t_19.live());
    }
    {
        rt::temp!(t_22, basic_string<i8>);
        rt::temp!(t_21, basic_string<i8>);
        Flags::GetString(
            t_21.p(),
            flags,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"out-dir".as_ptr(),
                __size_: 7,
                _of: std::marker::PhantomData,
            },
            {
                <basic_string<i8>>::ctor_0(t_22.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                t_22.live()
            },
        );
        <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*options).out_dir, t_21.live());
    }
    (*options).list = Flags::GetInt(
        flags,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"list".as_ptr(),
            __size_: 4,
            _of: std::marker::PhantomData,
        },
        20,
    );
    (*options).max_failures = Flags::GetInt(
        flags,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"max-failures".as_ptr(),
            __size_: 12,
            _of: std::marker::PhantomData,
        },
        0,
    );
    // mjsunit conventions.
    let mut under_mjsunit = false;
    for dir in
        rt::each(vector_string::begin(&raw mut (*options).dirs).__i_, vector_string::end(&raw mut (*options).dirs).__i_)
    {
        if <basic_string<i8>>::find_i8_ptr_usize_const(dir, c"mjsunit".as_ptr(), 0) != usize::MAX {
            under_mjsunit = true;
        }
    }
    for file in rt::each(
        vector_string::begin(&raw mut (*options).files).__i_,
        vector_string::end(&raw mut (*options).files).__i_,
    ) {
        if <basic_string<i8>>::find_i8_ptr_usize_const(file, c"mjsunit".as_ptr(), 0) != usize::MAX {
            under_mjsunit = true;
        }
    }
    if under_mjsunit {
        if {
            rt::temp!(t_23, basic_string<i8>);
            !Flags::Has(
                flags,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"preload".as_ptr(),
                    __size_: 7,
                    _of: std::marker::PhantomData,
                },
            ) && FileExists({
                <basic_string<i8>>::ctor_0(t_23.p(), c"test/mjsunit/mjsunit.js".as_ptr(), rt::zeroed!(allocator<i8>));
                t_23.live()
            })
        } {
            {
                rt::temp!(t_24, [basic_string<i8>; 1]);
                <basic_string<i8>>::ctor_0(
                    t_24.p() as *mut basic_string<i8>,
                    c"test/mjsunit/mjsunit.js".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                vector_string::op_assign_initializer_list_string(
                    &raw mut (*options).preload,
                    initializer_list::<basic_string<i8>> {
                        __begin_: t_24.live() as *const basic_string<i8>,
                        __size_: 1,
                    },
                );
            }
        }
        if <basic_string<i8>>::__Cr_empty_const_672c8(&raw const (*options).files_base) {
            <basic_string<i8>>::op_assign_i8_ptr(&raw mut (*options).files_base, c"test/mjsunit".as_ptr());
        }
    }
    if <basic_string<i8>>::__Cr_empty_const_672c8(&raw const (*options).files_base)
        && !vector_string::empty(&raw const (*options).dirs)
    {
        <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(
            &raw mut (*options).files_base,
            vector_string::op_index(&raw mut (*options).dirs, 0),
        );
    }
    if (*options).run
        && (<basic_string<i8>>::__Cr_empty_const_672c8(&raw const (*options).d8)
            || !FileExists(&raw const (*options).d8))
    {
        Log(
            log_level::kError,
            *kLog.p(),
            c"No d8 found (--d8=PATH or $REDLINE_D8); use --no-run to skip execution".as_ptr(),
            rt::va!(),
        );
        return false;
    }
    true
}

pub unsafe fn RunRoundtrip(flags: *const Flags) -> i32 {
    rt::local!(options, Options);
    Options::ctor(options);
    let _options = rt::guard(options);
    if !ParseOptions(flags, options) {
        return kExitUsage;
    }
    rt::local!(files, vector_string);
    vector_string::__Cr_ctor_vector_string_ref_80f08(files, &raw const (*options).files);
    let _files = rt::guard(files);
    for dir in
        rt::each(vector_string::begin(&raw mut (*options).dirs).__i_, vector_string::end(&raw mut (*options).dirs).__i_)
    {
        rt::local!(found, vector_string);
        ListFiles(found, dir, &raw const (*options).suffix);
        let _found = rt::guard(found);
        if vector_string::empty(found) {
            Log(
                log_level::kWarning,
                *kLog.p(),
                c"No %s files under %s".as_ptr(),
                rt::va!(
                    <basic_string<i8>>::__Cr_c_str_const_e0295(&raw const (*options).suffix),
                    <basic_string<i8>>::__Cr_c_str_const_e0295(dir)
                ),
            );
        }
        vector_string::insert___wrap_iter_string_ptr_0(
            files,
            __wrap_iter::<*const basic_string<i8>>::new_T_56(vector_string::end(files)),
            vector_string::begin(found),
            vector_string::end(found),
        );
    }
    if vector_string::empty(files) {
        fputs(kUsage.p() as *const i8, *stderr.p());
        return kExitUsage;
    }
    if (*options).sample > 0 && ((*options).sample as usize) < vector_string::size(files) {
        rt::local!(rng, mt19937_64);
        mt19937_64::__Cr_ctor_usize_bebf5(rng, (*options).seed);
        shuffle_82f6(vector_string::begin(files), vector_string::end(files), rng);
        vector_string::__Cr_resize_usize_6cdf6(files, (*options).sample as usize);
        sort___wrap_iter_string_ptr(vector_string::begin(files), vector_string::end(files));
    }
    if (*options).max_files > 0 && ((*options).max_files as usize) < vector_string::size(files) {
        vector_string::__Cr_resize_usize_6cdf6(files, (*options).max_files as usize);
    }
    rt::local!(harness, Harness);
    Harness::ctor(harness, options, &mut rt::scoped(vector_string::__Cr_new_T_8c437(files)).0);
    let _harness = rt::guard(harness);
    if !Harness::Run(harness) {
        return kExitFailure;
    }
    Harness::Report(harness)
}

pub static kRoundtripCommand: rt::Const<Command> = rt::Const::new(Command {
    name: c"roundtrip".as_ptr(),
    summary: c"Check parse/print fidelity of the FAST frontend on a corpus".as_ptr(),
    usage: kUsage.p() as *const i8,
    run: Some(RunRoundtrip),
});
