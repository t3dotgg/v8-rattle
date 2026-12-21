// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/interpreter/bytecode-expectations-parser.cc, test/unittests/interpreter/bytecode-expectations-parser.h

use crate::copies::lib::istream::{getline, istream};
use crate::imports::strcmp;
use crate::lib::filesystem;
use crate::lib::filesystem::{directory_iterator, div, eq_path, exists_path, is_directory_path, ne, path};
use crate::lib::ios::ios;
use crate::lib::memory::allocator;
use crate::lib::string::{add_string_copy, eq_str, string};
use crate::lib::string_view::string_view;
use crate::lib::vector::vector;
use crate::src::base::logging::{fatal, v8_fatal};
use rt::{Place as _, Ptr, Text as _};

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

impl BytecodeExpectationsHeaderOptions {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            wrap: true,
            module: false,
            top_level: false,
            print_callee: false,
            test_function_name: string::new(),
            extra_flags: string::new(),
        }
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self {
            wrap: other.wrap,
            module: other.module,
            top_level: other.top_level,
            print_callee: other.print_callee,
            test_function_name: string::new_copy(other.test_function_name.p()),
            extra_flags: string::new_copy(other.extra_flags.p()),
        }
    }

    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.m().wrap = other.wrap;
        self.m().module = other.module;
        self.m().top_level = other.top_level;
        self.m().print_callee = other.print_callee;
        self.test_function_name.assign_move(other.test_function_name.p());
        self.extra_flags.assign_move(other.extra_flags.p());
        self.p()
    }

    #[inline]
    pub unsafe fn assign(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.m().wrap = other.wrap;
        self.m().module = other.module;
        self.m().top_level = other.top_level;
        self.m().print_callee = other.print_callee;
        self.test_function_name.assign_str_str_2(other.test_function_name.p());
        self.extra_flags.assign_str_str_2(other.extra_flags.p());
        self.p()
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.extra_flags.destroy();
        self.test_function_name.destroy();
    }
}

impl rt::Destroy for BytecodeExpectationsHeaderOptions {
    #[inline(always)]
    unsafe fn destroy(this: *mut BytecodeExpectationsHeaderOptions) {
        BytecodeExpectationsHeaderOptions::destroy(&*this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeExpectationsParser {
    pub is: Ptr<istream>,
    pub current_line: i32,
}

impl BytecodeExpectationsParser {
    #[inline]
    pub unsafe fn new(is: Ptr<istream>) -> Self { Self { is, current_line: 0 } }
}

// <filesystem> is generally banned in Chromium/V8, but we allow it for
// unittests since they are not linked into the shipping binary.

pub unsafe fn parse_boolean(string: Ptr<i8>) -> bool {
    if strcmp(string.raw(), c"yes".as_ptr()) == 0 {
        true
    } else if strcmp(string.raw(), c"no".as_ptr()) == 0 {
        false
    } else {
        fatal!(c"Unrecognised boolean: %s (must be 'yes' or 'no')".p(), string)
    }
}

pub unsafe fn get_header_param(line: string_view, key: Ptr<i8>) -> Ptr<i8> {
    if !line.starts_with_str_2(key) {
        return Ptr::null();
    }
    let post_key = line.substr_i8(rt::strlen(key), usize::MAX);
    if !post_key.starts_with_str_2(c": ".p()) {
        return Ptr::null();
    }
    post_key.substr_i8(2, usize::MAX).data()
}

pub unsafe fn unescape_string(ret: Ptr<string>, escaped_string: Ptr<string>) {
    *ret.m() = string::new();
    let _unescaped_string = rt::guard(ret);
    let mut previous_was_backslash = false;
    for c in rt::values(escaped_string.begin().__i, escaped_string.end().__i) {
        if previous_was_backslash {
            // If it was not an escape sequence, emit the previous backslash.
            if c != 92 && c as u8 != b'"' {
                ret.add_assign_i8(92);
            }
            ret.add_assign_i8(c);
            previous_was_backslash = false;
        } else if c == 92 {
            previous_was_backslash = true;
            // Defer emission to the point where we can check if it was an escape.
        } else {
            ret.add_assign_i8(c);
        }
    }
    if previous_was_backslash {
        // Emit the previous backslash if it wasn't emitted.
        ret.add_assign_i8(92);
    }
    core::mem::forget(_unescaped_string);
}

impl BytecodeExpectationsParser {
    pub unsafe fn get_line(&self, line: Ptr<string>) -> bool {
        self.m().current_line = self.current_line.wrapping_add(1);
        rt::virtual_base::<istream, ios>(getline(self.is, line), -3).to_bool()
    }

    pub unsafe fn parse_header(&self, ret: Ptr<BytecodeExpectationsHeaderOptions>) {
        *ret.m() = BytecodeExpectationsHeaderOptions::new();
        let _options = rt::guard(ret);
        rt::scoped!(string, line = string::new());
        // Skip to the beginning of the options header.
        while self.get_line(line.p()) {
            if eq_str(line.p(), c"---".p()) {
                break;
            }
        }
        while self.get_line(line.p()) {
            let mut v = get_header_param(line.to_basic_string_view(), c"module".p());
            if !v.is_null() {
                ret.m().module = parse_boolean(v);
            } else {
                v = get_header_param(line.to_basic_string_view(), c"wrap".p());
                if !v.is_null() {
                    ret.m().wrap = parse_boolean(v);
                } else {
                    v = get_header_param(line.to_basic_string_view(), c"test function name".p());
                    if !v.is_null() {
                        ret.test_function_name
                            .assign_move(Ptr::to(&mut rt::scoped(string::with_value(v, rt::zeroed!(allocator<i8>))).0));
                    } else {
                        v = get_header_param(line.to_basic_string_view(), c"top level".p());
                        if !v.is_null() {
                            ret.m().top_level = parse_boolean(v);
                        } else {
                            v = get_header_param(line.to_basic_string_view(), c"print callee".p());
                            if !v.is_null() {
                                ret.m().print_callee = parse_boolean(v);
                            } else {
                                v = get_header_param(line.to_basic_string_view(), c"extra flags".p());
                                if !v.is_null() {
                                    ret.extra_flags.assign_move(Ptr::to(
                                        &mut rt::scoped(string::with_value(v, rt::zeroed!(allocator<i8>))).0,
                                    ));
                                } else if line.empty() {
                                    continue;
                                } else if eq_str(line.p(), c"---".p()) {
                                    break;
                                } else {
                                    fatal!(c"Unrecognised option: %s".p(), line.c_str());
                                }
                            }
                        }
                    }
                }
            }
        }
        core::mem::forget(_options);
    }

    pub unsafe fn read_next_snippet(&self, string_out: Ptr<string>, line_out: Ptr<i32>) -> bool {
        rt::scoped!(string, line = string::new());
        let mut found_begin_snippet = false;
        string_out.clear();
        while self.get_line(line.p()) {
            if eq_str(line.p(), c"snippet: \"".p()) {
                found_begin_snippet = true;
                *line_out.m() = self.current_line;
                continue;
            }
            if !found_begin_snippet {
                continue;
            }
            if eq_str(line.p(), c"\"".p()) {
                return true;
            }
            if line.size() == 0 {
                string_out.append_i8(c"\n".p()); // consume empty line.
                continue;
            }
            // We should have the indent.
            let _cmp = line.size() >= 2;
            rt::check!(_cmp, v8_fatal, c"line.size() >= 2u");
            {
                rt::object!(string, t = unescape_string(line.p()));
                line.assign_move(t);
            }
            string_out.append_with_last_i8(line.begin_mut().add(2), line.end_mut());
            string_out.add_assign_i8(b'\n' as i8);
        }
        false
    }

    pub unsafe fn read_to_next_separator(&self, ret: Ptr<string>) {
        *ret.m() = string::new();
        let _out = rt::guard(ret);
        rt::scoped!(string, line = string::new());
        while self.get_line(line.p()) {
            if eq_str(line.p(), c"---".p()) {
                break;
            }
            rt::object!(string, t = add_string_copy(line.p(), c"\n".p()));
            ret.add_assign(t);
        }
        core::mem::forget(_out);
    }
}

pub unsafe fn collect_golden_files(ret: Ptr<vector<path, allocator<path>>>, raw_directory_path: Ptr<i8>) {
    rt::object!(path, directory_path = path::construct::<Ptr<i8>, Ptr<i8>>(raw_directory_path));
    if !exists_path(directory_path) {
        if directory_path.is_relative() {
            // The directory path is likely to be relative to the V8 source -- if the
            // CWD is an output directory, then the V8 source is likely to be two
            // levels up from that.
            rt::object!(path, t = path::construct::<[i8; 6], Ptr<[i8; 6]>>(Ptr::new(rt::literal(b"../..\0"))));
            rt::object!(path, t_2 = div(t, directory_path));
            directory_path.assign_move(t_2);
        }
    }
    if !exists_path(directory_path) {
        *ret.m() = vector::new();
        return;
    }
    if !is_directory_path(directory_path) {
        *ret.m() = vector::new();
        return;
    }
    *ret.m() = vector::new();
    let _ret = rt::guard(ret);
    {
        let mut range = rt::room!(directory_iterator);
        range.construct(directory_path);
        let _range = rt::guard(range.p());
        rt::scoped!(directory_iterator, begin = filesystem::begin(directory_iterator::new_copy(range)));
        rt::scoped!(directory_iterator, end = filesystem::end(directory_iterator::new_copy(range)));
        while ne(begin, end) {
            'next: {
                let entry = begin.deref();
                if !entry.is_regular_file() {
                    break 'next;
                }
                if {
                    rt::object!(path, t = entry.path().extension());
                    rt::object!(
                        path,
                        t_2 = path::construct::<[i8; 8], Ptr<[i8; 8]>>(Ptr::new(rt::literal(b".golden\0")))
                    );
                    eq_path(t, t_2)
                } {
                    ret.push_back_copy_2(entry.path());
                }
            }
            begin.inc();
        }
    }
    core::mem::forget(_ret);
}
