// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/engine/importer.cc, experimental/redline/engine/importer.h

use crate::experimental::redline::base::file_util::{FileExists, ReadFileToString};
use crate::experimental::redline::base::log::{Log, log_level};
use crate::experimental::redline::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_Statement_ptr_ptr, __wrap_iter_const_Statement_ptr_ptr, op_eq___wrap_iter_Statement_ptr_ptr_ref,
};
use crate::experimental::redline::copies::lib::__memory::unique_ptr::{op_eq_Tree_default_delete_Tree, unique_ptr_Tree};
use crate::experimental::redline::copies::lib::__vector::vector::{vector_Expression_ptr, vector_Statement_ptr};
use crate::experimental::redline::fast::ast::{
    CallExpression, Identifier, MemberExpression, Node, Statement, StringLiteral,
};
use crate::experimental::redline::fast::parser::{ParseError, ParseOptions, Parser};
use crate::experimental::redline::fast::tree::Tree;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__vector::vector::vector_string;
use crate::lib::string::{
    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722, string,
};
use crate::lib::string_view::{op_eq_i8_char_traits_i8_1, string_view};

pub static kLog: rt::Const<[i8; 7]> = rt::Const::new(rt::chars(b"import"));

// If `statement` is `load("f")` or `d8.file.execute("f")`, returns "f".
pub unsafe fn LoadedFile(ret: *mut string, statement: *const Statement) {
    let expression_statement = Node::As_ExpressionStatement_const(statement as *const Node);
    if expression_statement.is_null() {
        string::ctor_0(ret, rt::EMPTY.as_ptr(), rt::zeroed!(allocator_i8));
        return;
    }
    let call = Node::As_CallExpression((*expression_statement).expression as *mut Node) as *const CallExpression;
    if call.is_null() || vector_Expression_ptr::size(&raw const (*call).arguments) != 1 {
        string::ctor_0(ret, rt::EMPTY.as_ptr(), rt::zeroed!(allocator_i8));
        return;
    }
    let argument =
        Node::As_StringLiteral(*vector_Expression_ptr::op_index_const(&raw const (*call).arguments, 0) as *mut Node)
            as *const StringLiteral;
    if argument.is_null() {
        string::ctor_0(ret, rt::EMPTY.as_ptr(), rt::zeroed!(allocator_i8));
        return;
    }
    let callee = Node::As_Identifier((*call).callee as *mut Node) as *const Identifier;
    if !callee.is_null() {
        if !op_eq_i8_char_traits_i8_1((*callee).name, string_view { __data_: c"load".as_ptr(), __size_: 4 }) {
            string::ctor_0(ret, rt::EMPTY.as_ptr(), rt::zeroed!(allocator_i8));
            return;
        }
        string::__Cr_ctor_string_ref_366d5(ret, &raw const (*argument).value);
        return;
    }
    // d8.file.execute(...)
    let execute = Node::As_MemberExpression((*call).callee as *mut Node) as *const MemberExpression;
    if execute.is_null() || (*execute).computed {
        string::ctor_0(ret, rt::EMPTY.as_ptr(), rt::zeroed!(allocator_i8));
        return;
    }
    let execute_name = Node::As_Identifier((*execute).property as *mut Node) as *const Identifier;
    if execute_name.is_null()
        || !op_eq_i8_char_traits_i8_1((*execute_name).name, string_view { __data_: c"execute".as_ptr(), __size_: 7 })
    {
        string::ctor_0(ret, rt::EMPTY.as_ptr(), rt::zeroed!(allocator_i8));
        return;
    }
    let file = Node::As_MemberExpression((*execute).object as *mut Node) as *const MemberExpression;
    if file.is_null() || (*file).computed {
        string::ctor_0(ret, rt::EMPTY.as_ptr(), rt::zeroed!(allocator_i8));
        return;
    }
    let file_name = Node::As_Identifier((*file).property as *mut Node) as *const Identifier;
    let d8 = Node::As_Identifier((*file).object as *mut Node) as *const Identifier;
    if file_name.is_null()
        || !op_eq_i8_char_traits_i8_1((*file_name).name, string_view { __data_: c"file".as_ptr(), __size_: 4 })
        || d8.is_null()
        || !op_eq_i8_char_traits_i8_1((*d8).name, string_view { __data_: c"d8".as_ptr(), __size_: 2 })
    {
        string::ctor_0(ret, rt::EMPTY.as_ptr(), rt::zeroed!(allocator_i8));
        return;
    }
    string::__Cr_ctor_string_ref_366d5(ret, &raw const (*argument).value);
}

pub unsafe fn DirName(ret: *mut string, path: *const string) {
    let slash = string::rfind(path, b'/' as i8, usize::MAX);
    if slash == usize::MAX {
        string::ctor_0(ret, c".".as_ptr(), rt::zeroed!(allocator_i8));
        return;
    }
    if slash == 0 {
        string::ctor_0(ret, c"/".as_ptr(), rt::zeroed!(allocator_i8));
        return;
    }
    string::substr(ret, path, 0, slash);
}

pub unsafe fn EndsWith(text: *const string, suffix: *const i8) -> bool {
    let n: usize = rt::strlen(suffix);
    string::size(text) >= n
        && string::compare_usize_usize_i8_ptr_const(text, string::size(text).wrapping_sub(n), n, suffix) == 0
}

// Finds the file a load() refers to: relative to the import root, then to
// the loading file, then to the current directory.
pub unsafe fn Resolve(
    file: *const string,
    loader_path: *const string,
    options: *const ImportOptions,
    resolved: *mut string,
) -> bool {
    let mut candidates = vector_string::__Cr_new_5aa64();
    let _candidates = rt::guard(&raw mut candidates);
    if !string::empty(file) && *string::op_index_const(file, 0) as u8 == b'/' {
        vector_string::__Cr_push_back_string_ref_ccded(&raw mut candidates, file);
    } else {
        if !string::empty(&raw const (*options).root) {
            {
                rt::temp!(t_2, string);
                rt::temp!(t_1, string);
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
            rt::temp!(t_5, string);
            rt::temp!(t_4, string);
            rt::temp!(t_3, string);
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
    for candidate in rt::each(
        vector_string::__Cr_begin_03773(&raw mut candidates).__i_,
        vector_string::__Cr_end_a9b74(&raw mut candidates).__i_,
    ) {
        if FileExists(candidate) {
            string::__Cr_op_assign_string_ref_d0e05(resolved, candidate);
            return true;
        }
    }
    false
}

// Replaces load() statements in `tree` (parsed from `path`) by the loaded
// files' statements, recursively.
pub unsafe fn InlineLoads(
    tree: *mut Tree,
    path: *const string,
    options: *const ImportOptions,
    depth: i32,
    info: *mut ImportInfo,
) {
    let body: *mut vector_Statement_ptr = &raw mut (*Tree::root(tree)).body;
    let mut i: usize = 0;
    while i < vector_Statement_ptr::size(body) {
        let mut file = rt::room!(string);
        LoadedFile(&raw mut file, *vector_Statement_ptr::op_index(body, i));
        let _file = rt::guard(&raw mut file);
        if string::empty(&raw const file) {
            i = i.wrapping_add(1);
            continue;
        }
        vector_Statement_ptr::erase(
            body,
            __wrap_iter_const_Statement_ptr_ptr::new_Statement_ptr_ptr_0(
                vector_Statement_ptr::begin(body).op_add(i as isize),
            ),
        );
        // The mjsunit harness is provided by the execution prelude.
        if EndsWith(&raw const file, c"mjsunit.js".as_ptr()) {
            continue;
        }
        let mut resolved = rt::room!(string);
        string::ctor(&raw mut resolved);
        let _resolved = rt::guard(&raw mut resolved);
        if depth >= (*options).max_depth || !Resolve(&raw const file, path, options, &raw mut resolved) {
            vector_string::__Cr_push_back_string_ref_ccded(&raw mut (*info).dropped, &raw const file);
            continue;
        }
        let mut source = rt::room!(string);
        string::ctor(&raw mut source);
        let _source = rt::guard(&raw mut source);
        let mut error = rt::room!(string);
        string::ctor(&raw mut error);
        let _error = rt::guard(&raw mut error);
        if !ReadFileToString(&raw const resolved, &raw mut source, &raw mut error) {
            vector_string::__Cr_push_back_string_ref_ccded(&raw mut (*info).dropped, &raw const file);
            continue;
        }
        let mut parse_error = rt::room!(ParseError);
        ParseError::ctor(&raw mut parse_error);
        let _parse_error = rt::guard(&raw mut parse_error);
        let mut loaded =
            Parser::ParseScript(string::to_string_view(&raw const source), &ParseOptions::new(), &raw mut parse_error);
        let _loaded = rt::guard(&raw mut loaded);
        if op_eq_Tree_default_delete_Tree(loaded, std::ptr::null_mut::<rt::c_void>()) {
            {
                rt::temp!(t_1, string);
                Log(
                    log_level::kVerbose,
                    kLog.p() as *const i8,
                    c"%s: cannot inline %s: %s".as_ptr(),
                    rt::va!(
                        string::c_str(path),
                        string::c_str(&raw const resolved),
                        string::c_str({
                            ParseError::ToString(t_1.p(), &raw const parse_error);
                            t_1.live()
                        })
                    ),
                );
            }
            vector_string::__Cr_push_back_string_ref_ccded(&raw mut (*info).dropped, &raw const file);
            continue;
        }
        InlineLoads(loaded.get(), &raw const resolved, options, depth.wrapping_add(1), info);
        let mut clones = vector_Statement_ptr::new();
        let _clones = rt::guard(&raw mut clones);
        let range_1: *mut vector_Statement_ptr = &raw mut (*Tree::root(loaded.op_arrow())).body;
        let mut begin_1 = vector_Statement_ptr::begin(range_1);
        let end_1 = vector_Statement_ptr::end(range_1);
        while !op_eq___wrap_iter_Statement_ptr_ptr_ref(begin_1, end_1) {
            let statement = *begin_1.op_deref() as *const Statement;
            vector_Statement_ptr::__Cr_push_back_Statement_ptr_ref_2c45e(
                &raw mut clones,
                &mut Tree::Clone__Statement(tree, statement),
            );
            __wrap_iter_Statement_ptr_ptr::op_inc(&raw mut begin_1);
        }
        vector_Statement_ptr::insert___wrap_iter_Statement_ptr_ptr_0(
            body,
            __wrap_iter_const_Statement_ptr_ptr::new_Statement_ptr_ptr_0(
                vector_Statement_ptr::begin(body).op_add(i as isize),
            ),
            vector_Statement_ptr::begin(&raw mut clones),
            vector_Statement_ptr::end(&raw mut clones),
        );
        vector_string::__Cr_push_back_string_ref_ccded(&raw mut (*info).inlined, &raw const resolved);
        i = i.wrapping_add(vector_Statement_ptr::size(&raw const clones));
    }
}

pub unsafe fn ImportSource(
    source: string_view,
    path: *const string,
    options: *const ImportOptions,
    info: *mut ImportInfo,
    error: *mut string,
) -> unique_ptr_Tree {
    let mut parse_error = rt::room!(ParseError);
    ParseError::ctor(&raw mut parse_error);
    let _parse_error = rt::guard(&raw mut parse_error);
    let mut tree = Parser::ParseScript(source, &ParseOptions::new(), &raw mut parse_error);
    let _tree = rt::guard(&raw mut tree);
    if op_eq_Tree_default_delete_Tree(tree, std::ptr::null_mut::<rt::c_void>()) {
        {
            rt::temp!(t_1, string);
            ParseError::ToString(t_1.p(), &raw const parse_error);
            string::__Cr_op_assign_string_ref_7549b(error, t_1.live())
        };
        return unique_ptr_Tree::new_default_delete_Tree_0_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
    }
    InlineLoads(tree.get(), path, options, 0, info);
    unique_ptr_Tree::new(&raw mut tree)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImportOptions {
    // Directory that load("test/mjsunit/...") paths are relative to
    // (usually the V8 checkout). Empty: the current directory.
    pub root: string,
    // Nesting limit for inlined files that load other files.
    pub max_depth: i32,
}

impl rt::Destroy for ImportOptions {
    #[inline(always)]
    unsafe fn destroy(this: *mut ImportOptions) { ImportOptions::dtor(this) }
}

impl ImportOptions {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        string::ctor(&raw mut (*this).root);
        (*this).max_depth = 4;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { string::dtor(&raw mut (*this).root); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImportInfo {
    pub inlined: vector_string,
    pub dropped: vector_string,
}

impl rt::Destroy for ImportInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut ImportInfo) { ImportInfo::dtor(this) }
}

impl ImportInfo {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { inlined: vector_string::__Cr_new_5aa64(), dropped: vector_string::__Cr_new_5aa64() }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_string::__Cr_dtor_617c0(&raw mut (*this).dropped);
        vector_string::__Cr_dtor_617c0(&raw mut (*this).inlined);
    }
}
