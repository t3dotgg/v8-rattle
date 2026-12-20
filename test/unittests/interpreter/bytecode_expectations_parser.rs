// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/interpreter/bytecode-expectations-parser.cc, test/unittests/interpreter/bytecode-expectations-parser.h

use crate::copies::lib::istream::{basic_istream, getline};
use crate::imports::strcmp;
use crate::lib::filesystem;
use crate::lib::filesystem::{directory_entry, directory_iterator, div, eq_path, exists_path, is_directory_path, ne, path};
use crate::lib::ios::basic_ios;
use crate::lib::memory::allocator;
use crate::lib::string::{CharTraitsI8, add_str_string, basic_string, eq_str};
use crate::lib::string_view::basic_string_view;
use crate::lib::vector::VectorPath;
use crate::src::base::logging::{fatal, v8_fatal};
use crate::test_::common::copies::src::base::logging::cmp_ge_impl;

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

impl BytecodeExpectationsHeaderOptions {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).wrap = true;
        (*this).module = false;
        (*this).top_level = false;
        (*this).print_callee = false;
        <basic_string<i8>>::construct(&raw mut (*this).test_function_name);
        <basic_string<i8>>::construct(&raw mut (*this).extra_flags);
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        (*this).wrap = (*p1).wrap;
        (*this).module = (*p1).module;
        (*this).top_level = (*p1).top_level;
        (*this).print_callee = (*p1).print_callee;
        <basic_string<i8>>::construct_copy(&raw mut (*this).test_function_name, &raw const (*p1).test_function_name);
        <basic_string<i8>>::construct_copy(&raw mut (*this).extra_flags, &raw const (*p1).extra_flags);
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *const Self) -> *mut Self {
        (*this).wrap = (*p1).wrap;
        (*this).module = (*p1).module;
        (*this).top_level = (*p1).top_level;
        (*this).print_callee = (*p1).print_callee;
        <basic_string<i8>>::assign_str_str_2(&raw mut (*this).test_function_name, &raw const (*p1).test_function_name);
        <basic_string<i8>>::assign_str_str_2(&raw mut (*this).extra_flags, &raw const (*p1).extra_flags);
        this
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self {
        (*this).wrap = (*p1).wrap;
        (*this).module = (*p1).module;
        (*this).top_level = (*p1).top_level;
        (*this).print_callee = (*p1).print_callee;
        <basic_string<i8>>::assign_move(&raw mut (*this).test_function_name, &raw mut (*p1).test_function_name);
        <basic_string<i8>>::assign_move(&raw mut (*this).extra_flags, &raw mut (*p1).extra_flags);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <basic_string<i8>>::destroy(&raw mut (*this).extra_flags);
        <basic_string<i8>>::destroy(&raw mut (*this).test_function_name);
    }
}

impl rt::Destroy for BytecodeExpectationsHeaderOptions {
    #[inline(always)]
    unsafe fn destroy(this: *mut BytecodeExpectationsHeaderOptions) { BytecodeExpectationsHeaderOptions::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeExpectationsParser {
    pub is: *mut basic_istream,
    pub current_line: i32,
}

impl BytecodeExpectationsParser {
    #[inline]
    pub unsafe fn new(is: *mut basic_istream) -> Self { Self { is, current_line: 0 } }
}

// <filesystem> is generally banned in Chromium/V8, but we allow it for
// unittests since they are not linked into the shipping binary.

pub unsafe fn parse_boolean(string: *const i8) -> bool {
    if strcmp(string, c"yes".as_ptr()) == 0 {
        true
    } else if strcmp(string, c"no".as_ptr()) == 0 {
        false
    } else {
        fatal!(c"Unrecognised boolean: %s (must be 'yes' or 'no')".as_ptr(), string)
    }
}

pub unsafe fn get_header_param(line: basic_string_view<i8, CharTraitsI8>, key: *const i8) -> *const i8 {
    if !line.starts_with_str_2(key) {
        return std::ptr::null::<i8>();
    }
    let post_key = line.substr_i8(rt::strlen(key), usize::MAX);
    if !post_key.starts_with_str_2(c": ".as_ptr()) {
        return std::ptr::null::<i8>();
    }
    post_key.substr_i8(2, usize::MAX).data()
}

pub unsafe fn unescape_string(ret: *mut basic_string<i8>, escaped_string: *const basic_string<i8>) {
    <basic_string<i8>>::construct(ret);
    let _unescaped_string = rt::guard(ret);
    let mut previous_was_backslash = false;
    for c in rt::values(
        <basic_string<i8>>::begin_const(escaped_string).__i,
        <basic_string<i8>>::end_const(escaped_string).__i,
    ) {
        if previous_was_backslash {
            // If it was not an escape sequence, emit the previous backslash.
            if c != 92 && c as u8 != b'"' {
                <basic_string<i8>>::add_assign_i8(ret, 92);
            }
            <basic_string<i8>>::add_assign_i8(ret, c);
            previous_was_backslash = false;
        } else if c == 92 {
            previous_was_backslash = true;
            // Defer emission to the point where we can check if it was an escape.
        } else {
            <basic_string<i8>>::add_assign_i8(ret, c);
        }
    }
    if previous_was_backslash {
        // Emit the previous backslash if it wasn't emitted.
        <basic_string<i8>>::add_assign_i8(ret, 92);
    }
    core::mem::forget(_unescaped_string);
}

impl BytecodeExpectationsParser {
    pub unsafe fn get_line(this: *mut Self, line: *mut basic_string<i8>) -> bool {
        (*this).current_line = (*this).current_line.wrapping_add(1);
        basic_ios::to_bool(rt::virtual_base_const::<basic_istream, basic_ios>(getline((*this).is, line), -3))
    }

    pub unsafe fn parse_header(ret: *mut BytecodeExpectationsHeaderOptions, this: *mut Self) {
        BytecodeExpectationsHeaderOptions::construct(ret);
        let _options = rt::guard(ret);
        rt::object!(basic_string<i8>, line = <basic_string<i8>>::construct());
        // Skip to the beginning of the options header.
        while Self::get_line(this, line) {
            if eq_str(line, c"---".as_ptr()) {
                break;
            }
        }
        while Self::get_line(this, line) {
            let mut v = get_header_param(<basic_string<i8>>::to_string_view(line), c"module".as_ptr());
            if !v.is_null() {
                (*ret).module = parse_boolean(v);
            } else {
                v = get_header_param(<basic_string<i8>>::to_string_view(line), c"wrap".as_ptr());
                if !v.is_null() {
                    (*ret).wrap = parse_boolean(v);
                } else {
                    v = get_header_param(<basic_string<i8>>::to_string_view(line), c"test function name".as_ptr());
                    if !v.is_null() {
                        {
                            rt::temp!(t, basic_string<i8>);
                            <basic_string<i8>>::construct_with_s(t.p(), v, rt::zeroed!(allocator<i8>));
                            <basic_string<i8>>::assign_move(&raw mut (*ret).test_function_name, t.live());
                        }
                    } else {
                        v = get_header_param(<basic_string<i8>>::to_string_view(line), c"top level".as_ptr());
                        if !v.is_null() {
                            (*ret).top_level = parse_boolean(v);
                        } else {
                            v = get_header_param(<basic_string<i8>>::to_string_view(line), c"print callee".as_ptr());
                            if !v.is_null() {
                                (*ret).print_callee = parse_boolean(v);
                            } else {
                                v = get_header_param(<basic_string<i8>>::to_string_view(line), c"extra flags".as_ptr());
                                if !v.is_null() {
                                    {
                                        rt::temp!(t, basic_string<i8>);
                                        <basic_string<i8>>::construct_with_s(t.p(), v, rt::zeroed!(allocator<i8>));
                                        <basic_string<i8>>::assign_move(&raw mut (*ret).extra_flags, t.live());
                                    }
                                } else if <basic_string<i8>>::empty(line) {
                                    continue;
                                } else if eq_str(line, c"---".as_ptr()) {
                                    break;
                                } else {
                                    fatal!(c"Unrecognised option: %s".as_ptr(), <basic_string<i8>>::c_str(line));
                                }
                            }
                        }
                    }
                }
            }
        }
        core::mem::forget(_options);
    }

    pub unsafe fn read_next_snippet(this: *mut Self, string_out: *mut basic_string<i8>, line_out: *mut i32) -> bool {
        rt::object!(basic_string<i8>, line = <basic_string<i8>>::construct());
        let mut found_begin_snippet = false;
        <basic_string<i8>>::clear(string_out);
        while Self::get_line(this, line) {
            if eq_str(line, c"snippet: \"".as_ptr()) {
                found_begin_snippet = true;
                *line_out = (*this).current_line;
                continue;
            }
            if !found_begin_snippet {
                continue;
            }
            if eq_str(line, c"\"".as_ptr()) {
                return true;
            }
            if <basic_string<i8>>::size(line) == 0 {
                <basic_string<i8>>::append_i8(string_out, c"\n".as_ptr()); // consume empty line.
                continue;
            }
            // We should have the indent.
            let _cmp = cmp_ge_impl(<basic_string<i8>>::size(line), 2);
            rt::check!(_cmp, v8_fatal, c"line.size() >= 2u");
            {
                rt::temp!(t, basic_string<i8>);
                unescape_string(t.p(), line);
                <basic_string<i8>>::assign_move(line, t.live());
            }
            <basic_string<i8>>::append_with_last_i8(
                string_out,
                <basic_string<i8>>::begin(line).add(2),
                <basic_string<i8>>::end(line),
            );
            <basic_string<i8>>::add_assign_i8(string_out, b'\n' as i8);
        }
        false
    }

    pub unsafe fn read_to_next_separator(ret: *mut basic_string<i8>, this: *mut Self) {
        <basic_string<i8>>::construct(ret);
        let _out = rt::guard(ret);
        rt::object!(basic_string<i8>, line = <basic_string<i8>>::construct());
        while Self::get_line(this, line) {
            if eq_str(line, c"---".as_ptr()) {
                break;
            }
            {
                rt::temp!(t, basic_string<i8>);
                add_str_string(t.p(), line, c"\n".as_ptr());
                <basic_string<i8>>::add_assign(ret, t.live());
            }
        }
        core::mem::forget(_out);
    }
}

pub unsafe fn collect_golden_files(ret: *mut VectorPath, raw_directory_path: *const i8) {
    rt::object!(path, directory_path = path::construct_from_src::<*const i8, *const i8>(raw_directory_path));
    if !exists_path(directory_path) {
        if path::is_relative(directory_path) {
            // The directory path is likely to be relative to the V8 source -- if the
            // CWD is an output directory, then the V8 source is likely to be two
            // levels up from that.
            {
                rt::temp!(t, path);
                rt::temp!(t_2, path);
                div(
                    t_2.p(),
                    {
                        path::construct_from_src::<*const [i8; 6], [i8; 6]>(t.p(), rt::literal(b"../..\0"));
                        t.live()
                    },
                    directory_path,
                );
                path::assign_move(directory_path, t_2.live());
            }
        }
    }
    if !exists_path(directory_path) {
        *ret = VectorPath::new();
        return;
    }
    if !is_directory_path(directory_path) {
        *ret = VectorPath::new();
        return;
    }
    *ret = VectorPath::new();
    let _ret = rt::guard(ret);
    {
        let mut range = rt::room!(directory_iterator);
        directory_iterator::construct(&raw mut range, directory_path);
        let _range = rt::guard(&raw mut range);
        rt::scoped!(directory_iterator, begin = filesystem::begin(directory_iterator::new_copy(range)));
        rt::scoped!(directory_iterator, end = filesystem::end(directory_iterator::new_copy(range)));
        while ne(begin, end) {
            'next: {
                let entry = directory_iterator::deref(&raw const begin);
                if !directory_entry::is_regular_file(entry) {
                    break 'next;
                }
                if {
                    rt::temp!(t, path);
                    rt::temp!(t_2, path);
                    path::extension(t.p(), directory_entry::path(entry));
                    eq_path(t.live(), {
                        path::construct_from_src::<*const [i8; 8], [i8; 8]>(t_2.p(), rt::literal(b".golden\0"));
                        t_2.live()
                    })
                } {
                    VectorPath::push_back_path(ret, directory_entry::path(entry));
                }
            }
            directory_iterator::inc(&raw mut begin);
        }
    }
    core::mem::forget(_ret);
}
