// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/engine/importer.cc, experimental/redline/engine/importer.h

use crate::experimental::redline::base::file_util::{FileExists, ReadFileToString};
use crate::experimental::redline::base::log::{Log, log_level};
use crate::experimental::redline::fast::ast::{
    CallExpression, ExpressionStatement, Identifier, MemberExpression, Node, Statement, StringLiteral,
};
use crate::experimental::redline::fast::parser::{ParseError, ParseOptions, Parser};
use crate::experimental::redline::fast::tree::Tree;
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_bc68b, __wrap_iter};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{__Cr_default_delete_b7b17, op_eq, unique_ptr_Tree};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::{__Cr_vector_Expression_ptr_1a37f, __Cr_vector_Statement_ptr_35b77, vector_string};
use crate::lib::string::{
    basic_string, op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722,
};
use crate::lib::string_view::{basic_string_view, op_eq_i8_char_traits_i8_1};

pub static kLog: rt::Const<[i8; 7]> = rt::Const::new(rt::chars(b"import"));

/// If `statement` is `load("f")` or `d8.file.execute("f")`, returns "f".
pub unsafe fn LoadedFile(ret: *mut basic_string<i8>, statement: *const Statement) {
    let expression_statement =
        Node::As_const::<ExpressionStatement, { ExpressionStatement::kKind }>(statement as *const Node);
    if expression_statement.is_null() {
        <basic_string<i8>>::ctor_0(ret, rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
        return;
    }
    let call = Node::As::<CallExpression, { CallExpression::kKind }>((*expression_statement).expression as *mut Node)
        as *const CallExpression;
    if call.is_null() || __Cr_vector_Expression_ptr_1a37f::size(&raw const (*call).arguments) != 1 {
        <basic_string<i8>>::ctor_0(ret, rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
        return;
    }
    let argument = Node::As::<StringLiteral, { StringLiteral::kKind }>(
        *__Cr_vector_Expression_ptr_1a37f::op_index_const(&raw const (*call).arguments, 0) as *mut Node,
    ) as *const StringLiteral;
    if argument.is_null() {
        <basic_string<i8>>::ctor_0(ret, rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
        return;
    }
    let callee = Node::As::<Identifier, { Identifier::kKind }>((*call).callee as *mut Node) as *const Identifier;
    if !callee.is_null() {
        if !op_eq_i8_char_traits_i8_1(
            (*callee).name,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"load".as_ptr(),
                __size_: 4,
                _of: std::marker::PhantomData,
            },
        ) {
            <basic_string<i8>>::ctor_0(ret, rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(ret, &raw const (*argument).value);
        return;
    }
    // d8.file.execute(...)
    let execute = Node::As::<MemberExpression, { MemberExpression::kKind }>((*call).callee as *mut Node)
        as *const MemberExpression;
    if execute.is_null() || (*execute).computed {
        <basic_string<i8>>::ctor_0(ret, rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
        return;
    }
    let execute_name =
        Node::As::<Identifier, { Identifier::kKind }>((*execute).property as *mut Node) as *const Identifier;
    if execute_name.is_null()
        || !op_eq_i8_char_traits_i8_1(
            (*execute_name).name,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"execute".as_ptr(),
                __size_: 7,
                _of: std::marker::PhantomData,
            },
        )
    {
        <basic_string<i8>>::ctor_0(ret, rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
        return;
    }
    let file = Node::As::<MemberExpression, { MemberExpression::kKind }>((*execute).object as *mut Node)
        as *const MemberExpression;
    if file.is_null() || (*file).computed {
        <basic_string<i8>>::ctor_0(ret, rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
        return;
    }
    let file_name = Node::As::<Identifier, { Identifier::kKind }>((*file).property as *mut Node) as *const Identifier;
    let d8 = Node::As::<Identifier, { Identifier::kKind }>((*file).object as *mut Node) as *const Identifier;
    if file_name.is_null()
        || !op_eq_i8_char_traits_i8_1(
            (*file_name).name,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"file".as_ptr(),
                __size_: 4,
                _of: std::marker::PhantomData,
            },
        )
        || d8.is_null()
        || !op_eq_i8_char_traits_i8_1(
            (*d8).name,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"d8".as_ptr(),
                __size_: 2,
                _of: std::marker::PhantomData,
            },
        )
    {
        <basic_string<i8>>::ctor_0(ret, rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
        return;
    }
    <basic_string<i8>>::__Cr_ctor_string_ref_366d5(ret, &raw const (*argument).value);
}

pub unsafe fn DirName(ret: *mut basic_string<i8>, path: *const basic_string<i8>) {
    let slash = <basic_string<i8>>::rfind(path, b'/' as i8, usize::MAX);
    if slash == usize::MAX {
        <basic_string<i8>>::ctor_0(ret, c".".as_ptr(), rt::zeroed!(allocator<i8>));
        return;
    }
    if slash == 0 {
        <basic_string<i8>>::ctor_0(ret, c"/".as_ptr(), rt::zeroed!(allocator<i8>));
        return;
    }
    <basic_string<i8>>::__Cr_substr_usize_usize_const_bd081(ret, path, 0, slash);
}

pub unsafe fn EndsWith(text: *const basic_string<i8>, suffix: *const i8) -> bool {
    let n: usize = rt::strlen(suffix);
    <basic_string<i8>>::__Cr_size_const_a6eef(text) >= n
        && <basic_string<i8>>::compare_usize_usize_i8_ptr_const(
            text,
            <basic_string<i8>>::__Cr_size_const_a6eef(text).wrapping_sub(n),
            n,
            suffix,
        ) == 0
}

/// Finds the file a load() refers to: relative to the import root, then to
/// the loading file, then to the current directory.
pub unsafe fn Resolve(
    file: *const basic_string<i8>,
    loader_path: *const basic_string<i8>,
    options: *const ImportOptions,
    resolved: *mut basic_string<i8>,
) -> bool {
    let mut candidates = vector_string::new();
    let _candidates = rt::guard(&raw mut candidates);
    if !<basic_string<i8>>::__Cr_empty_const_672c8(file)
        && *<basic_string<i8>>::__Cr_op_index_usize_const_95e27(file, 0) as u8 == b'/'
    {
        vector_string::__Cr_push_back_string_ref_ccded(&raw mut candidates, file);
    } else {
        if !<basic_string<i8>>::__Cr_empty_const_672c8(&raw const (*options).root) {
            {
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_1, basic_string<i8>);
                op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                    t_1.p(),
                    {
                        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
                            t_2.p(),
                            &raw const (*options).root,
                            c"/".as_ptr(),
                        );
                        t_2.live()
                    },
                    file,
                );
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut candidates, t_1.live());
            }
        }
        {
            rt::temp!(t_5, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                t_3.p(),
                {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_4.p(),
                        {
                            DirName(t_5.p(), loader_path);
                            t_5.live()
                        },
                        c"/".as_ptr(),
                    );
                    t_4.live()
                },
                file,
            );
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut candidates, t_3.live());
        }
        vector_string::__Cr_push_back_string_ref_ccded(&raw mut candidates, file);
    }
    for candidate in
        rt::each(vector_string::begin(&raw mut candidates).__i_, vector_string::end(&raw mut candidates).__i_)
    {
        if FileExists(candidate) {
            <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(resolved, candidate);
            return true;
        }
    }
    false
}

/// Replaces load() statements in `tree` (parsed from `path`) by the loaded
/// files' statements, recursively.
pub unsafe fn InlineLoads(
    tree: *mut Tree,
    path: *const basic_string<i8>,
    options: *const ImportOptions,
    depth: i32,
    info: *mut ImportInfo,
) {
    let body = &raw mut (*Tree::root(tree)).body;
    let mut i: usize = 0;
    while i < __Cr_vector_Statement_ptr_35b77::size(body) {
        rt::local!(file, basic_string<i8>);
        LoadedFile(file, *__Cr_vector_Statement_ptr_35b77::op_index(body, i));
        let _file = rt::guard(file);
        if <basic_string<i8>>::__Cr_empty_const_672c8(file) {
            i = i.wrapping_add(1);
            continue;
        }
        __Cr_vector_Statement_ptr_35b77::__Cr_erase_T_95407(
            body,
            __wrap_iter::<*const *mut Statement>::new_T_56(
                __Cr_vector_Statement_ptr_35b77::begin(body).__Cr_op_add_isize_const_972f5(i as isize),
            ),
        );
        // The mjsunit harness is provided by the execution prelude.
        if EndsWith(file, c"mjsunit.js".as_ptr()) {
            continue;
        }
        rt::local!(resolved, basic_string<i8>);
        <basic_string<i8>>::ctor(resolved);
        let _resolved = rt::guard(resolved);
        if depth >= (*options).max_depth || !Resolve(file, path, options, resolved) {
            vector_string::__Cr_push_back_string_ref_ccded(&raw mut (*info).dropped, file);
            continue;
        }
        rt::local!(source, basic_string<i8>);
        <basic_string<i8>>::ctor(source);
        let _source = rt::guard(source);
        rt::local!(error, basic_string<i8>);
        <basic_string<i8>>::ctor(error);
        let _error = rt::guard(error);
        if !ReadFileToString(resolved, source, error) {
            vector_string::__Cr_push_back_string_ref_ccded(&raw mut (*info).dropped, file);
            continue;
        }
        rt::local!(parse_error, ParseError);
        ParseError::ctor(parse_error);
        let _parse_error = rt::guard(parse_error);
        let mut loaded =
            Parser::ParseScript(<basic_string<i8>>::to_string_view(source), &ParseOptions::new(), parse_error);
        let _loaded = rt::guard(&raw mut loaded);
        if op_eq::<Tree, __Cr_default_delete_b7b17<Tree>>(loaded, std::ptr::null_mut::<rt::c_void>()) {
            {
                rt::temp!(t_1, basic_string<i8>);
                Log(
                    log_level::kVerbose,
                    kLog.p() as *const i8,
                    c"%s: cannot inline %s: %s".as_ptr(),
                    rt::va!(
                        <basic_string<i8>>::__Cr_c_str_const_e0295(path),
                        <basic_string<i8>>::__Cr_c_str_const_e0295(resolved),
                        <basic_string<i8>>::__Cr_c_str_const_e0295({
                            ParseError::ToString(t_1.p(), parse_error);
                            t_1.live()
                        })
                    ),
                );
            }
            vector_string::__Cr_push_back_string_ref_ccded(&raw mut (*info).dropped, file);
            continue;
        }
        InlineLoads(loaded.get(), resolved, options, depth.wrapping_add(1), info);
        let mut clones = __Cr_vector_Statement_ptr_35b77::new();
        let _clones = rt::guard(&raw mut clones);
        let range_1 = &raw mut (*Tree::root(loaded.op_arrow())).body;
        let mut begin_1 = __Cr_vector_Statement_ptr_35b77::begin(range_1);
        let end_1 = __Cr_vector_Statement_ptr_35b77::end(range_1);
        while !__Cr_op_eq_T_T_bc68b::<*mut Statement>(begin_1, end_1) {
            let statement = *begin_1.op_deref() as *const Statement;
            __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
                &raw mut clones,
                Tree::Clone__T::<Statement>(tree, statement),
            );
            __wrap_iter::<*mut *mut Statement>::__Cr_op_inc_0be8d(&raw mut begin_1);
        }
        __Cr_vector_Statement_ptr_35b77::__Cr_insert_T_T_T_542_c4e87(
            body,
            __wrap_iter::<*const *mut Statement>::new_T_56(
                __Cr_vector_Statement_ptr_35b77::begin(body).__Cr_op_add_isize_const_972f5(i as isize),
            ),
            __Cr_vector_Statement_ptr_35b77::begin(&raw mut clones),
            __Cr_vector_Statement_ptr_35b77::end(&raw mut clones),
        );
        vector_string::__Cr_push_back_string_ref_ccded(&raw mut (*info).inlined, resolved);
        i = i.wrapping_add(__Cr_vector_Statement_ptr_35b77::size(&raw const clones));
    }
}

/// Parses a test file into a FAST tree suitable for the corpus: top-level
/// `load("f")` and `d8.file.execute("f")` statements are replaced by the
/// statements of `f` (so that helpers such as wasm-module-builder.js become
/// part of the program and the result is self-contained); loads that cannot
/// be resolved, and loads of mjsunit.js (whose API the execution prelude
/// provides), are removed. Returns nullptr with `error` on a parse error.
pub unsafe fn ImportSource(
    source: basic_string_view<i8, char_traits_i8>,
    path: *const basic_string<i8>,
    options: *const ImportOptions,
    info: *mut ImportInfo,
    error: *mut basic_string<i8>,
) -> unique_ptr_Tree {
    rt::local!(parse_error, ParseError);
    ParseError::ctor(parse_error);
    let _parse_error = rt::guard(parse_error);
    let mut tree = Parser::ParseScript(source, &ParseOptions::new(), parse_error);
    let _tree = rt::guard(&raw mut tree);
    if op_eq::<Tree, __Cr_default_delete_b7b17<Tree>>(tree, std::ptr::null_mut::<rt::c_void>()) {
        {
            rt::temp!(t_1, basic_string<i8>);
            ParseError::ToString(t_1.p(), parse_error);
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(error, t_1.live());
        }
        return unique_ptr_Tree::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
    }
    InlineLoads(tree.get(), path, options, 0, info);
    unique_ptr_Tree::new(&raw mut tree)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImportOptions {
    /// Directory that load("test/mjsunit/...") paths are relative to
    /// (usually the V8 checkout). Empty: the current directory.
    pub root: basic_string<i8>,
    /// Nesting limit for inlined files that load other files.
    pub max_depth: i32,
}

impl rt::Destroy for ImportOptions {
    #[inline(always)]
    unsafe fn destroy(this: *mut ImportOptions) { ImportOptions::dtor(this) }
}

impl ImportOptions {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        <basic_string<i8>>::ctor(&raw mut (*this).root);
        (*this).max_depth = 4;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).root); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImportInfo {
    /// files whose statements were spliced in
    pub inlined: vector_string,
    /// load() calls that could not be resolved
    pub dropped: vector_string,
}

impl rt::Destroy for ImportInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut ImportInfo) { ImportInfo::dtor(this) }
}

impl ImportInfo {
    #[inline]
    pub unsafe fn new() -> Self { Self { inlined: vector_string::new(), dropped: vector_string::new() } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_string::__Cr_dtor_617c0(&raw mut (*this).dropped);
        vector_string::__Cr_dtor_617c0(&raw mut (*this).inlined);
    }
}
