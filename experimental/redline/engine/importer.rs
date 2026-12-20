// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/engine/importer.cc, experimental/redline/engine/importer.h

use crate::experimental::redline::base::file_util::{file_exists, read_file_to_string};
use crate::experimental::redline::base::log::{LogLevel, log};
use crate::experimental::redline::fast::ast::{
    CallExpression, ExpressionStatement, Identifier, MemberExpression, Node, Statement, StringLiteral,
};
use crate::experimental::redline::fast::parser::{ParseError, ParseOptions, Parser};
use crate::experimental::redline::fast::tree::Tree;
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter};
use crate::lib::memory::{UniquePtrTree, allocator, default_delete, eq_unique_ptr};
use crate::lib::string::{CharTraitsI8, add_move, add_move_str, add_str_string, basic_string};
use crate::lib::string_view::{basic_string_view, eq};
use crate::lib::vector::{VectorExpressionPtrAllocator, VectorStatementPtrAllocator, VectorStringAllocator};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImportOptions {
    /// Directory that load("test/mjsunit/...") paths are relative to
    /// (usually the V8 checkout). Empty: the current directory.
    pub root: basic_string<i8>,
    /// Nesting limit for inlined files that load other files.
    pub max_depth: i32,
}

impl ImportOptions {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <basic_string<i8>>::construct(&raw mut (*this).root);
        (*this).max_depth = 4;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { <basic_string<i8>>::destroy(&raw mut (*this).root); }
}

impl rt::Destroy for ImportOptions {
    #[inline(always)]
    unsafe fn destroy(this: *mut ImportOptions) { ImportOptions::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImportInfo {
    /// files whose statements were spliced in
    pub inlined: VectorStringAllocator,
    /// load() calls that could not be resolved
    pub dropped: VectorStringAllocator,
}

impl ImportInfo {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { inlined: VectorStringAllocator::new(), dropped: VectorStringAllocator::new() }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        VectorStringAllocator::destroy_2(&raw mut (*this).dropped);
        VectorStringAllocator::destroy_2(&raw mut (*this).inlined);
    }
}

impl rt::Destroy for ImportInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut ImportInfo) { ImportInfo::destroy(this) }
}

pub static LOG: rt::Const<[i8; 7]> = rt::Const::new(rt::chars(b"import"));

/// If `statement` is `load("f")` or `d8.file.execute("f")`, returns "f".
pub unsafe fn loaded_file(ret: *mut basic_string<i8>, statement: *const Statement) {
    let expression_statement =
        Node::as_const::<ExpressionStatement, { ExpressionStatement::KIND as u8 }>(statement as *const Node);
    if expression_statement.is_null() {
        <basic_string<i8>>::construct_with_s(ret, rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
        return;
    }
    let call =
        Node::as_::<CallExpression, { CallExpression::KIND as u8 }>((*expression_statement).expression as *mut Node)
            as *const CallExpression;
    if call.is_null() || VectorExpressionPtrAllocator::size(&raw const (*call).arguments) != 1 {
        <basic_string<i8>>::construct_with_s(ret, rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
        return;
    }
    let argument = Node::as_::<StringLiteral, { StringLiteral::KIND as u8 }>(
        *VectorExpressionPtrAllocator::index_const(&raw const (*call).arguments, 0) as *mut Node,
    ) as *const StringLiteral;
    if argument.is_null() {
        <basic_string<i8>>::construct_with_s(ret, rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
        return;
    }
    let callee = Node::as_::<Identifier, { Identifier::KIND as u8 }>((*call).callee as *mut Node) as *const Identifier;
    if !callee.is_null() {
        if !eq(
            (*callee).name,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"load".as_ptr(),
                __size: 4,
                _of: std::marker::PhantomData,
            },
        ) {
            <basic_string<i8>>::construct_with_s(ret, rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        <basic_string<i8>>::construct_copy(ret, &raw const (*argument).value);
        return;
    }
    // d8.file.execute(...)
    let execute = Node::as_::<MemberExpression, { MemberExpression::KIND as u8 }>((*call).callee as *mut Node)
        as *const MemberExpression;
    if execute.is_null() || (*execute).computed {
        <basic_string<i8>>::construct_with_s(ret, rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
        return;
    }
    let execute_name =
        Node::as_::<Identifier, { Identifier::KIND as u8 }>((*execute).property as *mut Node) as *const Identifier;
    if execute_name.is_null()
        || !eq(
            (*execute_name).name,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"execute".as_ptr(),
                __size: 7,
                _of: std::marker::PhantomData,
            },
        )
    {
        <basic_string<i8>>::construct_with_s(ret, rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
        return;
    }
    let file = Node::as_::<MemberExpression, { MemberExpression::KIND as u8 }>((*execute).object as *mut Node)
        as *const MemberExpression;
    if file.is_null() || (*file).computed {
        <basic_string<i8>>::construct_with_s(ret, rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
        return;
    }
    let file_name =
        Node::as_::<Identifier, { Identifier::KIND as u8 }>((*file).property as *mut Node) as *const Identifier;
    let d8 = Node::as_::<Identifier, { Identifier::KIND as u8 }>((*file).object as *mut Node) as *const Identifier;
    if file_name.is_null()
        || !eq(
            (*file_name).name,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"file".as_ptr(),
                __size: 4,
                _of: std::marker::PhantomData,
            },
        )
        || d8.is_null()
        || !eq(
            (*d8).name,
            basic_string_view::<i8, CharTraitsI8> { __data: c"d8".as_ptr(), __size: 2, _of: std::marker::PhantomData },
        )
    {
        <basic_string<i8>>::construct_with_s(ret, rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
        return;
    }
    <basic_string<i8>>::construct_copy(ret, &raw const (*argument).value);
}

pub unsafe fn dir_name(ret: *mut basic_string<i8>, path: *const basic_string<i8>) {
    let slash = <basic_string<i8>>::rfind_2(path, b'/' as i8, usize::MAX);
    if slash == usize::MAX {
        <basic_string<i8>>::construct_with_s(ret, c".".as_ptr(), rt::zeroed!(allocator<i8>));
        return;
    }
    if slash == 0 {
        <basic_string<i8>>::construct_with_s(ret, c"/".as_ptr(), rt::zeroed!(allocator<i8>));
        return;
    }
    <basic_string<i8>>::substr(ret, path, 0, slash);
}

pub unsafe fn ends_with(text: *const basic_string<i8>, suffix: *const i8) -> bool {
    let n: usize = rt::strlen(suffix);
    <basic_string<i8>>::size(text) >= n
        && <basic_string<i8>>::compare_usize_s(text, <basic_string<i8>>::size(text).wrapping_sub(n), n, suffix) == 0
}

/// Finds the file a load() refers to: relative to the import root, then to
/// the loading file, then to the current directory.
pub unsafe fn resolve(
    file: *const basic_string<i8>,
    loader_path: *const basic_string<i8>,
    options: *const ImportOptions,
    resolved: *mut basic_string<i8>,
) -> bool {
    rt::scoped!(VectorStringAllocator, candidates = VectorStringAllocator::new());
    if !<basic_string<i8>>::empty(file) && *<basic_string<i8>>::index(file, 0) as u8 == b'/' {
        VectorStringAllocator::push_back_string_basic_string_2(&raw mut candidates, file);
    } else {
        if !<basic_string<i8>>::empty(&raw const (*options).root) {
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                add_move(
                    t_2.p(),
                    {
                        add_str_string(t.p(), &raw const (*options).root, c"/".as_ptr());
                        t.live()
                    },
                    file,
                );
                VectorStringAllocator::push_back_move_string_basic_string(&raw mut candidates, t_2.live());
            }
        }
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
                            dir_name(t.p(), loader_path);
                            t.live()
                        },
                        c"/".as_ptr(),
                    );
                    t_2.live()
                },
                file,
            );
            VectorStringAllocator::push_back_move_string_basic_string(&raw mut candidates, t_3.live());
        }
        VectorStringAllocator::push_back_string_basic_string_2(&raw mut candidates, file);
    }
    for candidate in rt::each(
        VectorStringAllocator::begin(&raw mut candidates).__i,
        VectorStringAllocator::end(&raw mut candidates).__i,
    ) {
        if file_exists(candidate) {
            <basic_string<i8>>::assign_str_str_2(resolved, candidate);
            return true;
        }
    }
    false
}

/// Replaces load() statements in `tree` (parsed from `path`) by the loaded
/// files' statements, recursively.
pub unsafe fn inline_loads(
    tree: *mut Tree,
    path: *const basic_string<i8>,
    options: *const ImportOptions,
    depth: i32,
    info: *mut ImportInfo,
) {
    let body = &raw mut (*Tree::root(tree)).body;
    let mut i: usize = 0;
    while i < VectorStatementPtrAllocator::size(body) {
        rt::object!(basic_string<i8>, file = loaded_file(*VectorStatementPtrAllocator::index(body, i)));
        if <basic_string<i8>>::empty(file) {
            i += 1;
            continue;
        }
        VectorStatementPtrAllocator::erase_ptr___wrap_iter(
            body,
            __wrap_iter::<*const *mut Statement>::from_ptr(VectorStatementPtrAllocator::begin(body).add(i as isize)),
        );
        // The mjsunit harness is provided by the execution prelude.
        if ends_with(file, c"mjsunit.js".as_ptr()) {
            continue;
        }
        rt::object!(basic_string<i8>, resolved = <basic_string<i8>>::construct());
        if depth >= (*options).max_depth || !resolve(file, path, options, resolved) {
            VectorStringAllocator::push_back_string_basic_string_2(&raw mut (*info).dropped, file);
            continue;
        }
        rt::object!(basic_string<i8>, source = <basic_string<i8>>::construct());
        rt::object!(basic_string<i8>, error = <basic_string<i8>>::construct());
        if !read_file_to_string(resolved, source, error) {
            VectorStringAllocator::push_back_string_basic_string_2(&raw mut (*info).dropped, file);
            continue;
        }
        rt::object!(parse_error = ParseError::construct());
        rt::scoped!(
            UniquePtrTree,
            loaded =
                Parser::parse_script(<basic_string<i8>>::to_string_view(source), &ParseOptions::new(), parse_error)
        );
        if eq_unique_ptr::<Tree, default_delete<Tree>>(loaded, std::ptr::null_mut::<rt::c_void>()) {
            {
                rt::temp!(t, basic_string<i8>);
                log(
                    LogLevel::Verbose,
                    LOG.p() as *const i8,
                    c"%s: cannot inline %s: %s".as_ptr(),
                    rt::va!(
                        <basic_string<i8>>::c_str(path),
                        <basic_string<i8>>::c_str(resolved),
                        <basic_string<i8>>::c_str({
                            ParseError::to_string(t.p(), parse_error);
                            t.live()
                        })
                    ),
                );
            }
            VectorStringAllocator::push_back_string_basic_string_2(&raw mut (*info).dropped, file);
            continue;
        }
        inline_loads(loaded.get(), resolved, options, depth + 1, info);
        rt::scoped!(VectorStatementPtrAllocator, clones = VectorStatementPtrAllocator::new());
        let range = &raw mut (*Tree::root(loaded.arrow())).body;
        let mut begin = VectorStatementPtrAllocator::begin(range);
        let end = VectorStatementPtrAllocator::end(range);
        while !eq_wrap_iter::<*mut Statement>(begin, end) {
            let statement = *begin.deref() as *const Statement;
            VectorStatementPtrAllocator::push_back_move_move(
                &raw mut clones,
                Tree::clone_node::<Statement>(tree, statement),
            );
            __wrap_iter::<*mut *mut Statement>::inc_2(&raw mut begin);
        }
        VectorStatementPtrAllocator::insert_with_last(
            body,
            __wrap_iter::<*const *mut Statement>::from_ptr(VectorStatementPtrAllocator::begin(body).add(i as isize)),
            VectorStatementPtrAllocator::begin(&raw mut clones),
            VectorStatementPtrAllocator::end(&raw mut clones),
        );
        VectorStringAllocator::push_back_string_basic_string_2(&raw mut (*info).inlined, resolved);
        i = i.wrapping_add(VectorStatementPtrAllocator::size(&raw const clones));
    }
}

/// Parses a test file into a FAST tree suitable for the corpus: top-level
/// `load("f")` and `d8.file.execute("f")` statements are replaced by the
/// statements of `f` (so that helpers such as wasm-module-builder.js become
/// part of the program and the result is self-contained); loads that cannot
/// be resolved, and loads of mjsunit.js (whose API the execution prelude
/// provides), are removed. Returns nullptr with `error` on a parse error.
pub unsafe fn import_source(
    source: basic_string_view<i8, CharTraitsI8>,
    path: *const basic_string<i8>,
    options: *const ImportOptions,
    info: *mut ImportInfo,
    error: *mut basic_string<i8>,
) -> UniquePtrTree {
    rt::object!(parse_error = ParseError::construct());
    rt::scoped!(UniquePtrTree, tree = Parser::parse_script(source, &ParseOptions::new(), parse_error));
    if eq_unique_ptr::<Tree, default_delete<Tree>>(tree, std::ptr::null_mut::<rt::c_void>()) {
        {
            rt::temp!(t, basic_string<i8>);
            ParseError::to_string(t.p(), parse_error);
            <basic_string<i8>>::assign_move(error, t.live());
        }
        return UniquePtrTree::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
    }
    inline_loads(tree.get(), path, options, 0, info);
    UniquePtrTree::new_move(&raw mut tree)
}
