// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/engine/importer.cc, experimental/redline/engine/importer.h

use crate::experimental::redline::base::file_util::{file_exists, read_file_to_string};
use crate::experimental::redline::base::log::{LogLevel, log};
use crate::experimental::redline::fast::ast::{
    CallExpression, Expression, ExpressionStatement, Identifier, MemberExpression, Node, Statement, StringLiteral,
};
use crate::experimental::redline::fast::parser::{ParseError, ParseOptions, Parser};
use crate::experimental::redline::fast::tree::Tree;
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter};
use crate::lib::memory::{allocator, default_delete, eq_unique_ptr, unique_ptr};
use crate::lib::string::{add_copy, add_copy_copy_str, add_str_string, string};
use crate::lib::string_view::{eq, string_view};
use crate::lib::vector::vector;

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
    pub unsafe fn destroy(this: *mut Self) { string::destroy(&raw mut (*this).root); }
}

impl rt::Destroy for ImportOptions {
    #[inline(always)]
    unsafe fn destroy(this: *mut ImportOptions) { ImportOptions::destroy(this) }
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
    pub unsafe fn new() -> Self {
        Self {
            inlined: vector::<string, allocator<string>>::new(),
            dropped: vector::<string, allocator<string>>::new(),
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        vector::<string, allocator<string>>::destroy_2(&raw mut (*this).dropped);
        vector::<string, allocator<string>>::destroy_2(&raw mut (*this).inlined);
    }
}

impl rt::Destroy for ImportInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut ImportInfo) { ImportInfo::destroy(this) }
}

pub static LOG: rt::Const<[i8; 7]> = rt::Const::new(rt::chars(b"import"));

/// If `statement` is `load("f")` or `d8.file.execute("f")`, returns "f".
pub unsafe fn loaded_file(ret: *mut string, statement: *const Statement) {
    let expression_statement =
        Node::as_::<ExpressionStatement, { ExpressionStatement::KIND as u8 }>(statement as *const Node);
    if expression_statement.is_null() {
        *ret = string::with_s(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
        return;
    }
    let call =
        Node::as_mut::<CallExpression, { CallExpression::KIND as u8 }>((*expression_statement).expression as *mut Node)
            as *const CallExpression;
    if call.is_null() || vector::<*mut Expression, allocator<*mut Expression>>::size(&raw const (*call).arguments) != 1
    {
        *ret = string::with_s(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
        return;
    }
    let argument = Node::as_mut::<StringLiteral, { StringLiteral::KIND as u8 }>(*vector::<
        *mut Expression,
        allocator<*mut Expression>,
    >::index(
        &raw const (*call).arguments, 0
    ) as *mut Node) as *const StringLiteral;
    if argument.is_null() {
        *ret = string::with_s(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
        return;
    }
    let callee =
        Node::as_mut::<Identifier, { Identifier::KIND as u8 }>((*call).callee as *mut Node) as *const Identifier;
    if !callee.is_null() {
        if !eq((*callee).name, string_view::of(c"load")) {
            *ret = string::with_s(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        *ret = string::new_copy(&raw const (*argument).value);
        return;
    }
    // d8.file.execute(...)
    let execute = Node::as_mut::<MemberExpression, { MemberExpression::KIND as u8 }>((*call).callee as *mut Node)
        as *const MemberExpression;
    if execute.is_null() || (*execute).computed {
        *ret = string::with_s(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
        return;
    }
    let execute_name =
        Node::as_mut::<Identifier, { Identifier::KIND as u8 }>((*execute).property as *mut Node) as *const Identifier;
    if execute_name.is_null() || !eq((*execute_name).name, string_view::of(c"execute")) {
        *ret = string::with_s(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
        return;
    }
    let file = Node::as_mut::<MemberExpression, { MemberExpression::KIND as u8 }>((*execute).object as *mut Node)
        as *const MemberExpression;
    if file.is_null() || (*file).computed {
        *ret = string::with_s(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
        return;
    }
    let file_name =
        Node::as_mut::<Identifier, { Identifier::KIND as u8 }>((*file).property as *mut Node) as *const Identifier;
    let d8 = Node::as_mut::<Identifier, { Identifier::KIND as u8 }>((*file).object as *mut Node) as *const Identifier;
    if file_name.is_null()
        || !eq((*file_name).name, string_view::of(c"file"))
        || d8.is_null()
        || !eq((*d8).name, string_view::of(c"d8"))
    {
        *ret = string::with_s(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
        return;
    }
    *ret = string::new_copy(&raw const (*argument).value);
}

pub unsafe fn dir_name(ret: *mut string, path: *const string) {
    let slash = string::rfind_2(path, b'/' as i8, usize::MAX);
    if slash == usize::MAX {
        *ret = string::with_s(c".".as_ptr(), rt::zeroed!(allocator<i8>));
        return;
    }
    if slash == 0 {
        *ret = string::with_s(c"/".as_ptr(), rt::zeroed!(allocator<i8>));
        return;
    }
    string::substr(ret, path, 0, slash);
}

pub unsafe fn ends_with(text: *const string, suffix: *const i8) -> bool {
    let n: usize = rt::strlen(suffix);
    string::size(text) >= n && string::compare_usize_s(text, string::size(text).wrapping_sub(n), n, suffix) == 0
}

/// Finds the file a load() refers to: relative to the import root, then to
/// the loading file, then to the current directory.
pub unsafe fn resolve(
    file: *const string,
    loader_path: *const string,
    options: *const ImportOptions,
    resolved: *mut string,
) -> bool {
    rt::scoped!(vector<string, allocator<string>>, candidates = vector::<string, allocator<string>>::new());
    if !string::empty(file) && *string::index(file, 0) as u8 == b'/' {
        vector::<string, allocator<string>>::push_back_copy_string_basic_string_2(&raw mut candidates, file);
    } else {
        if !string::empty(&raw const (*options).root) {
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                add_copy(
                    t_2.p(),
                    {
                        add_copy_copy_str(t.p(), &raw const (*options).root, c"/".as_ptr());
                        t.live()
                    },
                    file,
                );
                vector::<string, allocator<string>>::push_back(&raw mut candidates, t_2.live());
            }
        }
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            rt::temp!(t_3, string);
            add_copy(
                t_3.p(),
                {
                    add_str_string(
                        t_2.p(),
                        {
                            dir_name(t.p(), loader_path);
                            t.live()
                        },
                        c"/".as_ptr(),
                    );
                    t_2.live()
                },
                file,
            );
            vector::<string, allocator<string>>::push_back(&raw mut candidates, t_3.live());
        }
        vector::<string, allocator<string>>::push_back_copy_string_basic_string_2(&raw mut candidates, file);
    }
    for candidate in rt::each(
        vector::<string, allocator<string>>::begin_mut(&raw mut candidates).__i,
        vector::<string, allocator<string>>::end_mut(&raw mut candidates).__i,
    ) {
        if file_exists(candidate) {
            string::assign_str_str_2(resolved, candidate);
            return true;
        }
    }
    false
}

/// Replaces load() statements in `tree` (parsed from `path`) by the loaded
/// files' statements, recursively.
pub unsafe fn inline_loads(
    tree: *mut Tree,
    path: *const string,
    options: *const ImportOptions,
    depth: i32,
    info: *mut ImportInfo,
) {
    let body = &raw mut (*Tree::root(tree)).body;
    let mut i: usize = 0;
    while i < vector::<*mut Statement, allocator<*mut Statement>>::size(body) {
        rt::object!(
            string,
            file = loaded_file(*vector::<*mut Statement, allocator<*mut Statement>>::index_mut(body, i))
        );
        if string::empty(file) {
            i += 1;
            continue;
        }
        vector::<*mut Statement, allocator<*mut Statement>>::erase_ptr(
            body,
            __wrap_iter::<*const *mut Statement>::from_ptr(
                vector::<*mut Statement, allocator<*mut Statement>>::begin_mut(body).add(i as isize),
            ),
        );
        // The mjsunit harness is provided by the execution prelude.
        if ends_with(file, c"mjsunit.js".as_ptr()) {
            continue;
        }
        rt::scoped!(string, resolved = string::new());
        if depth >= (*options).max_depth || !resolve(file, path, options, &raw mut resolved) {
            vector::<string, allocator<string>>::push_back_copy_string_basic_string_2(&raw mut (*info).dropped, file);
            continue;
        }
        rt::scoped!(string, source = string::new());
        rt::scoped!(string, error = string::new());
        if !read_file_to_string(&raw const resolved, &raw mut source, &raw mut error) {
            vector::<string, allocator<string>>::push_back_copy_string_basic_string_2(&raw mut (*info).dropped, file);
            continue;
        }
        rt::scoped!(ParseError, parse_error = ParseError::new());
        rt::scoped!(unique_ptr<Tree, default_delete<Tree>>, loaded = Parser::parse_script(string::to_string_view(&raw const source), &ParseOptions::new(), &raw mut parse_error));
        if eq_unique_ptr::<Tree, default_delete<Tree>>(loaded, std::ptr::null_mut::<rt::c_void>()) {
            {
                rt::temp!(t, string);
                log(
                    LogLevel::Verbose,
                    LOG.p() as *const i8,
                    c"%s: cannot inline %s: %s".as_ptr(),
                    rt::va!(
                        string::c_str(path),
                        string::c_str(&raw const resolved),
                        string::c_str({
                            ParseError::to_string(t.p(), &raw const parse_error);
                            t.live()
                        })
                    ),
                );
            }
            vector::<string, allocator<string>>::push_back_copy_string_basic_string_2(&raw mut (*info).dropped, file);
            continue;
        }
        inline_loads(loaded.get(), &raw const resolved, options, depth + 1, info);
        rt::scoped!(
            vector<*mut Statement, allocator<*mut Statement>>,
            clones = vector::<*mut Statement, allocator<*mut Statement>>::new()
        );
        let range = &raw mut (*Tree::root(loaded.arrow())).body;
        let mut begin = vector::<*mut Statement, allocator<*mut Statement>>::begin_mut(range);
        let end = vector::<*mut Statement, allocator<*mut Statement>>::end_mut(range);
        while !eq_wrap_iter::<*mut Statement>(begin, end) {
            let statement = *begin.deref() as *const Statement;
            vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
                &raw mut clones,
                Tree::clone_node::<Statement>(tree, statement),
            );
            __wrap_iter::<*mut *mut Statement>::inc(&raw mut begin);
        }
        vector::<*mut Statement, allocator<*mut Statement>>::insert_copy_with_last(
            body,
            __wrap_iter::<*const *mut Statement>::from_ptr(
                vector::<*mut Statement, allocator<*mut Statement>>::begin_mut(body).add(i as isize),
            ),
            vector::<*mut Statement, allocator<*mut Statement>>::begin_mut(&raw mut clones),
            vector::<*mut Statement, allocator<*mut Statement>>::end_mut(&raw mut clones),
        );
        vector::<string, allocator<string>>::push_back_copy_string_basic_string_2(
            &raw mut (*info).inlined,
            &raw const resolved,
        );
        i = i.wrapping_add(vector::<*mut Statement, allocator<*mut Statement>>::size(&raw const clones));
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
    path: *const string,
    options: *const ImportOptions,
    info: *mut ImportInfo,
    error: *mut string,
) -> unique_ptr<Tree, default_delete<Tree>> {
    rt::scoped!(ParseError, parse_error = ParseError::new());
    rt::scoped!(unique_ptr<Tree, default_delete<Tree>>, tree = Parser::parse_script(source, &ParseOptions::new(), &raw mut parse_error));
    if eq_unique_ptr::<Tree, default_delete<Tree>>(tree, std::ptr::null_mut::<rt::c_void>()) {
        {
            rt::temp!(t, string);
            ParseError::to_string(t.p(), &raw const parse_error);
            string::assign_move(error, t.live());
        }
        return unique_ptr::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
    }
    inline_loads(tree.get(), path, options, 0, info);
    unique_ptr::new_move(&raw mut tree)
}
