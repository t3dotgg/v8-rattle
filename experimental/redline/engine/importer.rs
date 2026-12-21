// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/engine/importer.cc, experimental/redline/engine/importer.h

use crate::experimental::redline::base::file_util::{file_exists, read_file_to_string};
use crate::experimental::redline::base::log::{LogLevel, log};
use crate::experimental::redline::fast::ast::{
    CallExpression, ExpressionStatement, Identifier, MemberExpression, Statement, StringLiteral,
};
use crate::experimental::redline::fast::parser::{ParseError, ParseOptions, Parser};
use crate::experimental::redline::fast::tree::Tree;
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter};
use crate::lib::memory::{allocator, default_delete, eq_unique_ptr, unique_ptr};
use crate::lib::string::{add_string, add_string_copy, add_string_string_copy, string};
use crate::lib::string_view::{eq, string_view};
use crate::lib::vector::vector;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImportOptions {
    /// Directory that load("test/mjsunit/...") paths are relative to
    /// (usually the V8 checkout). Empty: the current directory.
    pub root: string,
    /// Nesting limit for inlined files that load other files.
    pub max_depth: i32,
}

impl ImportOptions {
    #[inline]
    pub unsafe fn new() -> Self { Self { root: string::new(), max_depth: 4 } }

    #[inline]
    pub unsafe fn destroy(&self) { self.root.destroy(); }
}

impl rt::Destroy for ImportOptions {
    #[inline(always)]
    unsafe fn destroy(this: *mut ImportOptions) { ImportOptions::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImportInfo {
    /// files whose statements were spliced in
    pub inlined: vector<string, allocator<string>>,
    /// load() calls that could not be resolved
    pub dropped: vector<string, allocator<string>>,
}

impl ImportInfo {
    #[inline]
    pub unsafe fn new() -> Self { Self { inlined: vector::new(), dropped: vector::new() } }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.dropped.destroy_2();
        self.inlined.destroy_2();
    }
}

impl rt::Destroy for ImportInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut ImportInfo) { ImportInfo::destroy(&*this) }
}

pub static LOG: rt::Const<[i8; 7]> = rt::Const::new(rt::chars(b"import"));

/// If `statement` is `load("f")` or `d8.file.execute("f")`, returns "f".
pub unsafe fn loaded_file(ret: Ptr<string>, statement: Ptr<Statement>) {
    let expression_statement = statement.as_::<ExpressionStatement, { ExpressionStatement::KIND as u8 }>();
    if expression_statement.is_null() {
        *ret.m() = string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>));
        return;
    }
    let call = expression_statement.expression.as_mut::<CallExpression, { CallExpression::KIND as u8 }>();
    if call.is_null() || call.arguments.size() != 1 {
        *ret.m() = string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>));
        return;
    }
    let argument = (*call.arguments.index(0)).as_mut::<StringLiteral, { StringLiteral::KIND as u8 }>();
    if argument.is_null() {
        *ret.m() = string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>));
        return;
    }
    let callee = call.callee.as_mut::<Identifier, { Identifier::KIND as u8 }>();
    if !callee.is_null() {
        if !eq(callee.name, string_view::of(c"load")) {
            *ret.m() = string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>));
            return;
        }
        *ret.m() = string::new_copy(argument.value.p());
        return;
    }
    // d8.file.execute(...)
    let execute = call.callee.as_mut::<MemberExpression, { MemberExpression::KIND as u8 }>();
    if execute.is_null() || execute.computed {
        *ret.m() = string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>));
        return;
    }
    let execute_name = execute.property.as_mut::<Identifier, { Identifier::KIND as u8 }>();
    if execute_name.is_null() || !eq(execute_name.name, string_view::of(c"execute")) {
        *ret.m() = string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>));
        return;
    }
    let file = execute.object.as_mut::<MemberExpression, { MemberExpression::KIND as u8 }>();
    if file.is_null() || file.computed {
        *ret.m() = string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>));
        return;
    }
    let file_name = file.property.as_mut::<Identifier, { Identifier::KIND as u8 }>();
    let d8 = file.object.as_mut::<Identifier, { Identifier::KIND as u8 }>();
    if file_name.is_null()
        || !eq(file_name.name, string_view::of(c"file"))
        || d8.is_null()
        || !eq(d8.name, string_view::of(c"d8"))
    {
        *ret.m() = string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>));
        return;
    }
    *ret.m() = string::new_copy(argument.value.p());
}

pub unsafe fn dir_name(ret: Ptr<string>, path: Ptr<string>) {
    let slash = path.rfind_2(b'/' as i8, usize::MAX);
    if slash == usize::MAX {
        *ret.m() = string::with_value(c".".p(), rt::zeroed!(allocator<i8>));
        return;
    }
    if slash == 0 {
        *ret.m() = string::with_value(c"/".p(), rt::zeroed!(allocator<i8>));
        return;
    }
    path.substr(ret, 0, slash);
}

pub unsafe fn ends_with(text: Ptr<string>, suffix: Ptr<i8>) -> bool {
    let n: usize = rt::strlen(suffix);
    text.size() >= n && text.compare_usize_value(text.size().wrapping_sub(n), n, suffix) == 0
}

/// Finds the file a load() refers to: relative to the import root, then to
/// the loading file, then to the current directory.
pub unsafe fn resolve(
    file: Ptr<string>,
    loader_path: Ptr<string>,
    options: Ptr<ImportOptions>,
    resolved: Ptr<string>,
) -> bool {
    rt::scoped!(vector<string, allocator<string>>, candidates = vector::<string, allocator<string>>::new());
    if !file.empty() && *file.index(0) as u8 == b'/' {
        candidates.push_back_copy_3(file);
    } else {
        if !options.root.empty() {
            rt::object!(string, t = add_string_copy(options.root.p(), c"/".p()));
            rt::object!(string, t_2 = add_string_string_copy(t, file));
            candidates.push_back(t_2);
        }
        {
            rt::object!(string, t = dir_name(loader_path));
            rt::object!(string, t_2 = add_string(t, c"/".p()));
            rt::object!(string, t_3 = add_string_string_copy(t_2, file));
            candidates.push_back(t_3);
        }
        candidates.push_back_copy_3(file);
    }
    for candidate in rt::each(candidates.begin_mut().__i, candidates.end_mut().__i) {
        if file_exists(candidate) {
            resolved.assign_str_str_2(candidate);
            return true;
        }
    }
    false
}

/// Replaces load() statements in `tree` (parsed from `path`) by the loaded
/// files' statements, recursively.
pub unsafe fn inline_loads(
    tree: Ptr<Tree>,
    path: Ptr<string>,
    options: Ptr<ImportOptions>,
    depth: i32,
    info: Ptr<ImportInfo>,
) {
    let body = tree.root().body.p();
    let mut i: usize = 0;
    while i < body.size() {
        rt::object!(string, file = loaded_file(*body.index_mut(i)));
        if file.empty() {
            i += 1;
            continue;
        }
        body.erase_ptr(__wrap_iter::from_ptr(body.begin_mut().add(i as isize)));
        // The mjsunit harness is provided by the execution prelude.
        if ends_with(file, c"mjsunit.js".p()) {
            continue;
        }
        rt::scoped!(string, resolved = string::new());
        if depth >= options.max_depth || !resolve(file, path, options, resolved.p()) {
            info.dropped.push_back_copy_3(file);
            continue;
        }
        rt::scoped!(string, source = string::new());
        rt::scoped!(string, error = string::new());
        if !read_file_to_string(resolved.p(), source.p(), error.p()) {
            info.dropped.push_back_copy_3(file);
            continue;
        }
        rt::scoped!(ParseError, parse_error = ParseError::new());
        rt::scoped!(unique_ptr<Tree, default_delete<Tree>>, loaded = Parser::parse_script(source.to_basic_string_view(), Ptr::to(&mut ParseOptions::new()), parse_error.p()));
        if eq_unique_ptr(loaded, Ptr::null()) {
            {
                let a = path.c_str();
                let a_2 = resolved.c_str();
                rt::temp!(t, string);
                parse_error.to_string(t.p());
                log(
                    LogLevel::Verbose,
                    LOG.p().cast(),
                    c"%s: cannot inline %s: %s".p(),
                    rt::va!(a, a_2, t.live().c_str()),
                );
            }
            info.dropped.push_back_copy_3(file);
            continue;
        }
        inline_loads(loaded.get(), resolved.p(), options, depth + 1, info);
        rt::scoped!(
            vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
            clones = vector::<Ptr<Statement>, allocator<Ptr<Statement>>>::new()
        );
        let range = loaded.root().body.p();
        let begin = range.begin_mut();
        let end = range.end_mut();
        while !eq_wrap_iter(begin, end) {
            let statement = *begin.deref();
            clones.push_back_move((*tree).clone_node(statement));
            begin.inc();
        }
        body.insert_copy_with_last(
            __wrap_iter::from_ptr(body.begin_mut().add(i as isize)),
            clones.begin_mut(),
            clones.end_mut(),
        );
        info.inlined.push_back_copy_3(resolved.p());
        i = i.wrapping_add(clones.size());
    }
}

/// Parses a test file into a FAST tree suitable for the corpus: top-level
/// `load("f")` and `d8.file.execute("f")` statements are replaced by the
/// statements of `f` (so that helpers such as wasm-module-builder.js become
/// part of the program and the result is self-contained); loads that cannot
/// be resolved, and loads of mjsunit.js (whose API the execution prelude
/// provides), are removed. Returns nullptr with `error` on a parse error.
pub unsafe fn import_source(
    source: string_view,
    path: Ptr<string>,
    options: Ptr<ImportOptions>,
    info: Ptr<ImportInfo>,
    error: Ptr<string>,
) -> unique_ptr<Tree, default_delete<Tree>> {
    rt::scoped!(ParseError, parse_error = ParseError::new());
    rt::scoped!(unique_ptr<Tree, default_delete<Tree>>, tree = Parser::parse_script(source, Ptr::to(&mut ParseOptions::new()), parse_error.p()));
    if eq_unique_ptr(tree, Ptr::null()) {
        {
            rt::object!(string, t = parse_error.to_string());
            error.assign_move(t);
        }
        return unique_ptr::from_ptrrtcvoid(Ptr::null());
    }
    inline_loads(tree.get(), path, options, 0, info);
    unique_ptr::new_move(tree.p())
}
