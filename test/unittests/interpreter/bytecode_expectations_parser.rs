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
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::ios::ios;
use crate::lib::istream::{getline_i8_char_traits_i8_allocator_i8, istream};
use crate::lib::string::{
    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690, op_eq_i8_char_traits_i8_allocator_i8, string,
};
use crate::lib::string_view::string_view;
use crate::src::base::logging::V8_Fatal;
use crate::test_::common::copies::lib::__vector::vector::vector_path;
use crate::test_::common::copies::src::base::logging::CmpGEImpl_usize_u32;

pub unsafe fn ParseBoolean(string: *const i8) -> bool {
    if strcmp(string, c"yes".as_ptr()) == 0 {
        true
    } else if strcmp(string, c"no".as_ptr()) == 0 {
        false
    } else {
        V8_Fatal(c"Unrecognised boolean: %s (must be 'yes' or 'no')".as_ptr(), rt::va!(string))
    }
}

pub unsafe fn GetHeaderParam(line: string_view, key: *const i8) -> *const i8 {
    if !string_view::__Cr_starts_with_i8_ptr_const_e23b3(&raw const line, key) {
        return std::ptr::null::<i8>();
    }
    let post_key: string_view = line.__Cr_substr_usize_usize_const_620df(rt::strlen(key), usize::MAX);
    if !string_view::__Cr_starts_with_i8_ptr_const_e23b3(&raw const post_key, c": ".as_ptr()) {
        return std::ptr::null::<i8>();
    }
    post_key.__Cr_substr_usize_usize_const_620df(2, usize::MAX).__Cr_data_const_6cc5d()
}

pub unsafe fn UnescapeString(ret: *mut string, escaped_string: *const string) {
    string::ctor(ret);
    let _unescaped_string = rt::guard(ret);
    let mut previous_was_backslash: bool = false;
    for c in rt::values(string::begin_const(escaped_string).__i_, string::end_const(escaped_string).__i_) {
        if previous_was_backslash {
            // If it was not an escape sequence, emit the previous backslash.
            if c != 92 && c as u8 != b'"' {
                string::op_add_assign(ret, 92);
            }
            string::op_add_assign(ret, c);
            previous_was_backslash = false;
        } else if c == 92 {
            previous_was_backslash = true;
        } else {
            string::op_add_assign(ret, c);
        }
    }
    if previous_was_backslash {
        // Emit the previous backslash if it wasn't emitted.
        string::op_add_assign(ret, 92);
    }
    _unescaped_string.forget();
}

impl BytecodeExpectationsParser {
    pub unsafe fn GetLine(this: *mut Self, line: *mut string) -> bool {
        (*this).current_line_ = (*this).current_line_.wrapping_add(1);
        ios::to_bool(rt::virtual_base_const::<istream, ios>(
            getline_i8_char_traits_i8_allocator_i8((*this).is_, line),
            -3,
        ))
    }

    pub unsafe fn ParseHeader(ret: *mut BytecodeExpectationsHeaderOptions, this: *mut Self) {
        BytecodeExpectationsHeaderOptions::ctor(ret);
        let _options = rt::guard(ret);
        let mut line = rt::room!(string);
        string::ctor(&raw mut line);
        let _line = rt::guard(&raw mut line);
        // Skip to the beginning of the options header.
        while Self::GetLine(this, &raw mut line) {
            if op_eq_i8_char_traits_i8_allocator_i8(&raw const line, c"---".as_ptr()) {
                break;
            }
        }
        while Self::GetLine(this, &raw mut line) {
            let mut v: *const i8 = GetHeaderParam(string::to_string_view(&raw const line), c"module".as_ptr());
            if !v.is_null() {
                (*ret).module = ParseBoolean(v);
            } else {
                v = GetHeaderParam(string::to_string_view(&raw const line), c"wrap".as_ptr());
                if !v.is_null() {
                    (*ret).wrap = ParseBoolean(v);
                } else {
                    v = GetHeaderParam(string::to_string_view(&raw const line), c"test function name".as_ptr());
                    if !v.is_null() {
                        {
                            rt::temp!(t_1, string);
                            string::ctor_0(t_1.p(), v, rt::zeroed!(allocator_i8));
                            string::__Cr_op_assign_string_ref_7549b(&raw mut (*ret).test_function_name, t_1.live())
                        };
                    } else {
                        v = GetHeaderParam(string::to_string_view(&raw const line), c"top level".as_ptr());
                        if !v.is_null() {
                            (*ret).top_level = ParseBoolean(v);
                        } else {
                            v = GetHeaderParam(string::to_string_view(&raw const line), c"print callee".as_ptr());
                            if !v.is_null() {
                                (*ret).print_callee = ParseBoolean(v);
                            } else {
                                v = GetHeaderParam(string::to_string_view(&raw const line), c"extra flags".as_ptr());
                                if !v.is_null() {
                                    {
                                        rt::temp!(t_2, string);
                                        string::ctor_0(t_2.p(), v, rt::zeroed!(allocator_i8));
                                        string::__Cr_op_assign_string_ref_7549b(&raw mut (*ret).extra_flags, t_2.live())
                                    };
                                } else if string::empty(&raw const line) {
                                    continue;
                                } else if op_eq_i8_char_traits_i8_allocator_i8(&raw const line, c"---".as_ptr()) {
                                    break;
                                } else {
                                    V8_Fatal(
                                        c"Unrecognised option: %s".as_ptr(),
                                        rt::va!(string::c_str(&raw const line)),
                                    );
                                }
                            }
                        }
                    }
                }
            }
        }
        _options.forget();
    }

    pub unsafe fn ReadNextSnippet(this: *mut Self, string_out: *mut string, line_out: *mut i32) -> bool {
        let mut line = rt::room!(string);
        string::ctor(&raw mut line);
        let _line = rt::guard(&raw mut line);
        let mut found_begin_snippet: bool = false;
        string::clear(string_out);
        while Self::GetLine(this, &raw mut line) {
            if op_eq_i8_char_traits_i8_allocator_i8(&raw const line, c"snippet: \"".as_ptr()) {
                found_begin_snippet = true;
                *line_out = (*this).current_line_;
                continue;
            }
            if !found_begin_snippet {
                continue;
            }
            if op_eq_i8_char_traits_i8_allocator_i8(&raw const line, c"\"".as_ptr()) {
                return true;
            }
            if string::size(&raw const line) == 0 {
                string::append(string_out, c"\n".as_ptr());
                continue;
            }
            let _cmp = CmpGEImpl_usize_u32(string::size(&raw const line), 2);
            rt::check!(_cmp, V8_Fatal, c"line.size() >= 2u");
            {
                rt::temp!(t_1, string);
                UnescapeString(t_1.p(), &raw const line);
                string::__Cr_op_assign_string_ref_7549b(&raw mut line, t_1.live())
            };
            string::append___wrap_iter_i8_ptr_0(
                string_out,
                string::begin(&raw mut line).__Cr_op_add_isize_const_25494(2),
                string::end(&raw mut line),
            );
            string::op_add_assign(string_out, b'\n' as i8);
        }
        false
    }

    pub unsafe fn ReadToNextSeparator(ret: *mut string, this: *mut Self) {
        string::ctor(ret);
        let _out = rt::guard(ret);
        let mut line = rt::room!(string);
        string::ctor(&raw mut line);
        let _line = rt::guard(&raw mut line);
        while Self::GetLine(this, &raw mut line) {
            if op_eq_i8_char_traits_i8_allocator_i8(&raw const line, c"---".as_ptr()) {
                break;
            }
            {
                rt::temp!(t_1, string);
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(t_1.p(), &raw const line, c"\n".as_ptr());
                string::op_add_assign_string_ref(ret, t_1.live())
            };
        }
        _out.forget();
    }
}

pub unsafe fn CollectGoldenFiles(ret: *mut vector_path, raw_directory_path: *const i8) {
    let mut directory_path = rt::room!(path);
    path::ctor_const_i8_ptr_void(&raw mut directory_path, &raw const raw_directory_path, path::auto_format);
    let _directory_path = rt::guard(&raw mut directory_path);
    if !exists(&raw const directory_path) {
        if path::is_relative(&raw const directory_path) {
            // The directory path is likely to be relative to the V8 source -- if the
            // CWD is an output directory, then the V8 source is likely to be two
            // levels up from that.
            {
                rt::temp!(t_2, path);
                rt::temp!(t_1, path);
                op_div(
                    t_1.p(),
                    {
                        path::filesystem_ctor_i8_array_void_i8_array_ref_format_406_ea4eb(
                            t_2.p(),
                            c"../..".as_ptr() as *const [i8; 6],
                            path::auto_format,
                        );
                        t_2.live()
                    },
                    &raw const directory_path,
                );
                path::op_assign(&raw mut directory_path, t_1.live())
            };
        }
    }
    if !exists(&raw const directory_path) {
        *ret = vector_path::new();
        return;
    }
    if !is_directory(&raw const directory_path) {
        *ret = vector_path::new();
        return;
    }
    *ret = vector_path::new();
    let _ret = rt::guard(ret);
    {
        let mut range_1 = rt::room!(directory_iterator);
        directory_iterator::ctor(&raw mut range_1, &raw const directory_path);
        let ___range2 = rt::guard(&raw mut range_1);
        let mut begin_1 = begin(directory_iterator::filesystem_new_directory_iterator_ref_42798(range_1));
        let ___begin2 = rt::guard(&raw mut begin_1);
        let mut end_1 = end(directory_iterator::filesystem_new_directory_iterator_ref_42798(range_1));
        let ___end2 = rt::guard(&raw mut end_1);
        while op_ne(begin_1, end_1) {
            'next: {
                let entry: *const directory_entry = directory_iterator::op_deref(&raw const begin_1);
                if !directory_entry::is_regular_file(entry) {
                    break 'next;
                }
                if {
                    rt::temp!(t_3, path);
                    rt::temp!(t_4, path);
                    path::extension(t_3.p(), directory_entry::path(entry));
                    op_eq(t_3.live(), {
                        path::filesystem_ctor_i8_array_void_i8_array_ref_format_406_2740c(
                            t_4.p(),
                            c".golden".as_ptr() as *const [i8; 8],
                            path::auto_format,
                        );
                        t_4.live()
                    })
                } {
                    vector_path::__Cr_push_back_path_ref_ae2ab(ret, directory_entry::path(entry));
                }
            }
            directory_iterator::op_inc(&raw mut begin_1);
        }
    }
    _ret.forget();
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeExpectationsHeaderOptions {
    pub wrap: bool,
    pub module: bool,
    pub top_level: bool,
    pub print_callee: bool,
    pub test_function_name: string,
    pub extra_flags: string,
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
        string::ctor(&raw mut (*this).test_function_name);
        string::ctor(&raw mut (*this).extra_flags);
    }

    #[inline]
    pub unsafe fn ctor_BytecodeExpectationsHeaderOptions_ref(this: *mut Self, p1: *const Self) {
        (*this).wrap = (*p1).wrap;
        (*this).module = (*p1).module;
        (*this).top_level = (*p1).top_level;
        (*this).print_callee = (*p1).print_callee;
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).test_function_name, &raw const (*p1).test_function_name);
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).extra_flags, &raw const (*p1).extra_flags);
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
        string::__Cr_op_assign_string_ref_d0e05(
            &raw mut (*this).test_function_name,
            &raw const (*p1).test_function_name,
        );
        string::__Cr_op_assign_string_ref_d0e05(&raw mut (*this).extra_flags, &raw const (*p1).extra_flags);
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
        string::__Cr_op_assign_string_ref_7549b(&raw mut (*this).test_function_name, &raw mut (*p1).test_function_name);
        string::__Cr_op_assign_string_ref_7549b(&raw mut (*this).extra_flags, &raw mut (*p1).extra_flags);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        string::dtor(&raw mut (*this).extra_flags);
        string::dtor(&raw mut (*this).test_function_name);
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
