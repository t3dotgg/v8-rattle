// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/interpreter/bytecode-expectations-parser.cc, test/unittests/interpreter/bytecode-expectations-parser.h

use crate::imports::strcmp;
use crate::lib::__filesystem::directory_entry::directory_entry;
use crate::lib::__filesystem::directory_iterator::{begin, directory_iterator, end, op_ne};
use crate::lib::__filesystem::operations::{exists, is_directory};
use crate::lib::__filesystem::path::{op_div, op_eq, path};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::vector_path;
use crate::lib::ios::ios;
use crate::lib::istream::{getline_i8_char_traits_i8_allocator_i8, istream};
use crate::lib::string::{
    basic_string, op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690, op_eq_i8_char_traits_i8_allocator_i8,
};
use crate::lib::string_view::basic_string_view;
use crate::src::base::logging::V8_Fatal;
use crate::test_::common::copies::src::base::logging::CmpGEImpl_usize_u32;

// <filesystem> is generally banned in Chromium/V8, but we allow it for
// unittests since they are not linked into the shipping binary.

pub unsafe fn ParseBoolean(string: *const i8) -> bool {
    if strcmp(string, c"yes".as_ptr()) == 0 {
        true
    } else if strcmp(string, c"no".as_ptr()) == 0 {
        false
    } else {
        V8_Fatal(c"Unrecognised boolean: %s (must be 'yes' or 'no')".as_ptr(), rt::va!(string))
    }
}

pub unsafe fn GetHeaderParam(line: basic_string_view<i8, char_traits_i8>, key: *const i8) -> *const i8 {
    if !line.__Cr_starts_with_i8_ptr_const_e23b3(key) {
        return std::ptr::null::<i8>();
    }
    let post_key = line.__Cr_substr_usize_usize_const_620df(rt::strlen(key), usize::MAX);
    if !post_key.__Cr_starts_with_i8_ptr_const_e23b3(c": ".as_ptr()) {
        return std::ptr::null::<i8>();
    }
    post_key.__Cr_substr_usize_usize_const_620df(2, usize::MAX).data()
}

pub unsafe fn UnescapeString(ret: *mut basic_string<i8>, escaped_string: *const basic_string<i8>) {
    <basic_string<i8>>::ctor(ret);
    let _unescaped_string = rt::guard(ret);
    let mut previous_was_backslash = false;
    for c in rt::values(
        <basic_string<i8>>::__Cr_begin_const_a7072(escaped_string).__i_,
        <basic_string<i8>>::__Cr_end_const_83253(escaped_string).__i_,
    ) {
        if previous_was_backslash {
            // If it was not an escape sequence, emit the previous backslash.
            if c != 92 && c as u8 != b'"' {
                <basic_string<i8>>::op_add_assign(ret, 92);
            }
            <basic_string<i8>>::op_add_assign(ret, c);
            previous_was_backslash = false;
        } else if c == 92 {
            previous_was_backslash = true;
            // Defer emission to the point where we can check if it was an escape.
        } else {
            <basic_string<i8>>::op_add_assign(ret, c);
        }
    }
    if previous_was_backslash {
        // Emit the previous backslash if it wasn't emitted.
        <basic_string<i8>>::op_add_assign(ret, 92);
    }
    core::mem::forget(_unescaped_string);
}

impl BytecodeExpectationsParser {
    pub unsafe fn GetLine(this: *mut Self, line: *mut basic_string<i8>) -> bool {
        (*this).current_line_ = (*this).current_line_.wrapping_add(1);
        ios::to_bool(rt::virtual_base_const::<istream, ios>(
            getline_i8_char_traits_i8_allocator_i8((*this).is_, line),
            -3,
        ))
    }

    pub unsafe fn ParseHeader(ret: *mut BytecodeExpectationsHeaderOptions, this: *mut Self) {
        BytecodeExpectationsHeaderOptions::ctor(ret);
        let _options = rt::guard(ret);
        rt::local!(line, basic_string<i8>);
        <basic_string<i8>>::ctor(line);
        let _line = rt::guard(line);
        // Skip to the beginning of the options header.
        while Self::GetLine(this, line) {
            if op_eq_i8_char_traits_i8_allocator_i8(line, c"---".as_ptr()) {
                break;
            }
        }
        while Self::GetLine(this, line) {
            let mut v = GetHeaderParam(<basic_string<i8>>::to_string_view(line), c"module".as_ptr());
            if !v.is_null() {
                (*ret).module = ParseBoolean(v);
            } else {
                v = GetHeaderParam(<basic_string<i8>>::to_string_view(line), c"wrap".as_ptr());
                if !v.is_null() {
                    (*ret).wrap = ParseBoolean(v);
                } else {
                    v = GetHeaderParam(<basic_string<i8>>::to_string_view(line), c"test function name".as_ptr());
                    if !v.is_null() {
                        {
                            rt::temp!(t_1, basic_string<i8>);
                            <basic_string<i8>>::ctor_0(t_1.p(), v, rt::zeroed!(allocator<i8>));
                            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(
                                &raw mut (*ret).test_function_name,
                                t_1.live(),
                            );
                        }
                    } else {
                        v = GetHeaderParam(<basic_string<i8>>::to_string_view(line), c"top level".as_ptr());
                        if !v.is_null() {
                            (*ret).top_level = ParseBoolean(v);
                        } else {
                            v = GetHeaderParam(<basic_string<i8>>::to_string_view(line), c"print callee".as_ptr());
                            if !v.is_null() {
                                (*ret).print_callee = ParseBoolean(v);
                            } else {
                                v = GetHeaderParam(<basic_string<i8>>::to_string_view(line), c"extra flags".as_ptr());
                                if !v.is_null() {
                                    {
                                        rt::temp!(t_2, basic_string<i8>);
                                        <basic_string<i8>>::ctor_0(t_2.p(), v, rt::zeroed!(allocator<i8>));
                                        <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(
                                            &raw mut (*ret).extra_flags,
                                            t_2.live(),
                                        );
                                    }
                                } else if <basic_string<i8>>::__Cr_empty_const_672c8(line) {
                                    continue;
                                } else if op_eq_i8_char_traits_i8_allocator_i8(line, c"---".as_ptr()) {
                                    break;
                                } else {
                                    V8_Fatal(
                                        c"Unrecognised option: %s".as_ptr(),
                                        rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(line)),
                                    );
                                }
                            }
                        }
                    }
                }
            }
        }
        core::mem::forget(_options);
    }

    pub unsafe fn ReadNextSnippet(this: *mut Self, string_out: *mut basic_string<i8>, line_out: *mut i32) -> bool {
        rt::local!(line, basic_string<i8>);
        <basic_string<i8>>::ctor(line);
        let _line = rt::guard(line);
        let mut found_begin_snippet = false;
        <basic_string<i8>>::clear(string_out);
        while Self::GetLine(this, line) {
            if op_eq_i8_char_traits_i8_allocator_i8(line, c"snippet: \"".as_ptr()) {
                found_begin_snippet = true;
                *line_out = (*this).current_line_;
                continue;
            }
            if !found_begin_snippet {
                continue;
            }
            if op_eq_i8_char_traits_i8_allocator_i8(line, c"\"".as_ptr()) {
                return true;
            }
            if <basic_string<i8>>::__Cr_size_const_a6eef(line) == 0 {
                <basic_string<i8>>::append(string_out, c"\n".as_ptr()); // consume empty line.
                continue;
            }
            // We should have the indent.
            let _cmp = CmpGEImpl_usize_u32(<basic_string<i8>>::__Cr_size_const_a6eef(line), 2);
            rt::check!(_cmp, V8_Fatal, c"line.size() >= 2u");
            {
                rt::temp!(t_1, basic_string<i8>);
                UnescapeString(t_1.p(), line);
                <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(line, t_1.live());
            }
            <basic_string<i8>>::append___wrap_iter_i8_ptr_0(
                string_out,
                <basic_string<i8>>::__Cr_begin_97e26(line).__Cr_op_add_isize_const_972f5(2),
                <basic_string<i8>>::end(line),
            );
            <basic_string<i8>>::op_add_assign(string_out, b'\n' as i8);
        }
        false
    }

    pub unsafe fn ReadToNextSeparator(ret: *mut basic_string<i8>, this: *mut Self) {
        <basic_string<i8>>::ctor(ret);
        let _out = rt::guard(ret);
        rt::local!(line, basic_string<i8>);
        <basic_string<i8>>::ctor(line);
        let _line = rt::guard(line);
        while Self::GetLine(this, line) {
            if op_eq_i8_char_traits_i8_allocator_i8(line, c"---".as_ptr()) {
                break;
            }
            {
                rt::temp!(t_1, basic_string<i8>);
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(t_1.p(), line, c"\n".as_ptr());
                <basic_string<i8>>::op_add_assign_string_ref(ret, t_1.live());
            }
        }
        core::mem::forget(_out);
    }
}

pub unsafe fn CollectGoldenFiles(ret: *mut vector_path, raw_directory_path: *const i8) {
    rt::local!(directory_path, path);
    path::ctor_const_i8_ptr_void(directory_path, raw_directory_path, path::auto_format);
    let _directory_path = rt::guard(directory_path);
    if !exists(directory_path) {
        if path::is_relative(directory_path) {
            // The directory path is likely to be relative to the V8 source -- if the
            // CWD is an output directory, then the V8 source is likely to be two
            // levels up from that.
            {
                rt::temp!(t_2, path);
                rt::temp!(t_1, path);
                op_div(
                    t_1.p(),
                    {
                        path::ctor_i8_array_ref::<6>(t_2.p(), c"../..".as_ptr() as *const [i8; 6], path::auto_format);
                        t_2.live()
                    },
                    directory_path,
                );
                path::op_assign(directory_path, t_1.live());
            }
        }
    }
    if !exists(directory_path) {
        *ret = vector_path::new();
        return;
    }
    if !is_directory(directory_path) {
        *ret = vector_path::new();
        return;
    }
    *ret = vector_path::new();
    let _ret = rt::guard(ret);
    {
        let mut range_1 = rt::room!(directory_iterator);
        directory_iterator::ctor(&raw mut range_1, directory_path);
        let _range_1 = rt::guard(&raw mut range_1);
        let mut begin_1 = begin(directory_iterator::filesystem_new_directory_iterator_ref_42798(range_1));
        let _begin_1 = rt::guard(&raw mut begin_1);
        let mut end_1 = end(directory_iterator::filesystem_new_directory_iterator_ref_42798(range_1));
        let _end_1 = rt::guard(&raw mut end_1);
        while op_ne(begin_1, end_1) {
            'next: {
                let entry = directory_iterator::op_deref(&raw const begin_1);
                if !directory_entry::is_regular_file(entry) {
                    break 'next;
                }
                if {
                    rt::temp!(t_3, path);
                    rt::temp!(t_4, path);
                    path::extension(t_3.p(), directory_entry::path(entry));
                    op_eq(t_3.live(), {
                        path::ctor_i8_array_ref::<8>(t_4.p(), c".golden".as_ptr() as *const [i8; 8], path::auto_format);
                        t_4.live()
                    })
                } {
                    vector_path::__Cr_push_back_path_ref_ae2ab(ret, directory_entry::path(entry));
                }
            }
            directory_iterator::op_inc(&raw mut begin_1);
        }
    }
    core::mem::forget(_ret);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeExpectationsHeaderOptions {
    pub wrap: bool,
    pub module: bool,
    pub top_level: bool,
    pub print_callee: bool,
    pub test_function_name: basic_string<i8>,
    pub extra_flags: basic_string<i8>,
}

impl rt::Destroy for BytecodeExpectationsHeaderOptions {
    #[inline(always)]
    unsafe fn destroy(this: *mut BytecodeExpectationsHeaderOptions) { BytecodeExpectationsHeaderOptions::dtor(this) }
}

impl BytecodeExpectationsHeaderOptions {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).wrap = true;
        (*this).module = false;
        (*this).top_level = false;
        (*this).print_callee = false;
        <basic_string<i8>>::ctor(&raw mut (*this).test_function_name);
        <basic_string<i8>>::ctor(&raw mut (*this).extra_flags);
    }

    #[inline]
    pub unsafe fn ctor_BytecodeExpectationsHeaderOptions_ref(this: *mut Self, p1: *const Self) {
        (*this).wrap = (*p1).wrap;
        (*this).module = (*p1).module;
        (*this).top_level = (*p1).top_level;
        (*this).print_callee = (*p1).print_callee;
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(
            &raw mut (*this).test_function_name,
            &raw const (*p1).test_function_name,
        );
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).extra_flags, &raw const (*p1).extra_flags);
    }

    #[inline]
    pub unsafe fn interpreter_op_assign_BytecodeExpectationsHeaderOptions_ref_25c52(
        this: *mut Self,
        p1: *const Self,
    ) -> *mut Self {
        (*this).wrap = (*p1).wrap;
        (*this).module = (*p1).module;
        (*this).top_level = (*p1).top_level;
        (*this).print_callee = (*p1).print_callee;
        <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(
            &raw mut (*this).test_function_name,
            &raw const (*p1).test_function_name,
        );
        <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(&raw mut (*this).extra_flags, &raw const (*p1).extra_flags);
        this
    }

    #[inline]
    pub unsafe fn interpreter_op_assign_BytecodeExpectationsHeaderOptions_ref_a922f(
        this: *mut Self,
        p1: *mut Self,
    ) -> *mut Self {
        (*this).wrap = (*p1).wrap;
        (*this).module = (*p1).module;
        (*this).top_level = (*p1).top_level;
        (*this).print_callee = (*p1).print_callee;
        <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(
            &raw mut (*this).test_function_name,
            &raw mut (*p1).test_function_name,
        );
        <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*this).extra_flags, &raw mut (*p1).extra_flags);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).extra_flags);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).test_function_name);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeExpectationsParser {
    pub is_: *mut istream,
    pub current_line_: i32,
}

impl BytecodeExpectationsParser {
    #[inline]
    pub unsafe fn new(is: *mut istream) -> Self { Self { is_: is, current_line_: 0 } }
}
