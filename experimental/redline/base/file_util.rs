// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/base/file_util.cc

use crate::experimental::redline::base::log::StringPrintf;
use crate::imports::{__errno_location, closedir, fclose, ferror, fopen, fwrite, mkdir, opendir, readdir, strerror};
use crate::lib::__algorithm::sort::sort___wrap_iter_string_ptr;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__vector::vector::vector_string;
use crate::lib::initializer_list::initializer_list_const_i8_ptr;
use crate::lib::string::{op_eq_i8_char_traits_i8_allocator_i8, string};
use crate::lib::string_view::string_view;
use crate::lib::x86_64_linux_gnu::bits::stat::stat;
use crate::lib::x86_64_linux_gnu::bits::stdio2::fread;
use crate::lib::x86_64_linux_gnu::bits::unistd::readlink;

pub unsafe fn ReadFileToString(path: *const string, contents: *mut string, error: *mut string) -> bool {
    let file = fopen(string::c_str(path), c"rbe".as_ptr());
    if file.is_null() {
        {
            rt::temp!(t_1, string);
            StringPrintf(
                t_1.p(),
                c"Cannot open %s: %s".as_ptr(),
                rt::va!(string::c_str(path), strerror(*__errno_location())),
            );
            string::__Cr_op_assign_string_ref_7549b(error, t_1.live())
        };
        return false;
    }
    string::clear(contents);
    rt::large!(buffer, [i8; 65536]);
    loop {
        let n = fread(buffer as *mut rt::c_void, 1, size_of::<[i8; 65536]>(), file);
        if n > 0 {
            string::append_i8_ptr_usize(contents, buffer as *const i8, n);
        }
        if n < size_of::<[i8; 65536]>() {
            break;
        }
    }
    let ok: bool = ferror(file) == 0;
    if !ok {
        {
            rt::temp!(t_2, string);
            StringPrintf(
                t_2.p(),
                c"Error reading %s: %s".as_ptr(),
                rt::va!(string::c_str(path), strerror(*__errno_location())),
            );
            string::__Cr_op_assign_string_ref_7549b(error, t_2.live())
        };
    }
    fclose(file);
    ok
}

pub unsafe fn WriteStringToFile(path: *const string, contents: string_view, error: *mut string) -> bool {
    let file = fopen(string::c_str(path), c"wbe".as_ptr());
    if file.is_null() {
        {
            rt::temp!(t_1, string);
            StringPrintf(
                t_1.p(),
                c"Cannot create %s: %s".as_ptr(),
                rt::va!(string::c_str(path), strerror(*__errno_location())),
            );
            string::__Cr_op_assign_string_ref_7549b(error, t_1.live())
        };
        return false;
    }
    let mut ok: bool =
        fwrite(contents.__Cr_data_const_6cc5d() as *const rt::c_void, 1, contents.__Cr_size_const_ed89c(), file)
            == contents.__Cr_size_const_ed89c();
    if fclose(file) != 0 {
        ok = false;
    }
    if !ok {
        {
            rt::temp!(t_2, string);
            StringPrintf(
                t_2.p(),
                c"Error writing %s: %s".as_ptr(),
                rt::va!(string::c_str(path), strerror(*__errno_location())),
            );
            string::__Cr_op_assign_string_ref_7549b(error, t_2.live())
        };
    }
    ok
}

pub unsafe fn MakeDirectories(path: *const string, error: *mut string) -> bool {
    if string::empty(path) {
        return true;
    }
    let mut current = rt::room!(string);
    string::ctor(&raw mut current);
    let _current = rt::guard(&raw mut current);
    let mut start: usize = 0;
    while start <= string::size(path) {
        let mut end = string::find(path, b'/' as i8, start);
        if end == usize::MAX {
            end = string::size(path);
        }
        {
            rt::temp!(t_1, string);
            string::substr(t_1.p(), path, 0, end);
            string::__Cr_op_assign_string_ref_7549b(&raw mut current, t_1.live())
        };
        start = end.wrapping_add(1);
        if string::empty(&raw const current) {
            continue;
        }
        if mkdir(string::c_str(&raw const current), 0o755) != 0 && *__errno_location() != 17 {
            {
                rt::temp!(t_2, string);
                StringPrintf(
                    t_2.p(),
                    c"Cannot create directory %s: %s".as_ptr(),
                    rt::va!(string::c_str(&raw const current), strerror(*__errno_location())),
                );
                string::__Cr_op_assign_string_ref_7549b(error, t_2.live())
            };
            return false;
        }
    }
    if !IsDirectory(path) {
        {
            rt::temp!(t_3, string);
            StringPrintf(t_3.p(), c"%s exists but is not a directory".as_ptr(), rt::va!(string::c_str(path)));
            string::__Cr_op_assign_string_ref_7549b(error, t_3.live())
        };
        return false;
    }
    true
}

pub unsafe fn IsDirectory(path: *const string) -> bool {
    rt::large!(st, stat);
    crate::lib::x86_64_linux_gnu::sys::stat::stat(string::c_str(path), st) == 0
        && ((*st).st_mode & 0o170000) == 0o040000
}

pub unsafe fn FileExists(path: *const string) -> bool {
    rt::large!(st, stat);
    crate::lib::x86_64_linux_gnu::sys::stat::stat(string::c_str(path), st) == 0
}

pub unsafe fn EndsWith(text: *const string, suffix: *const string) -> bool {
    string::ends_with_string_view(text, string::to_string_view(suffix))
}

pub unsafe fn ListFilesInto(directory: *const string, suffix: *const string, out: *mut vector_string) {
    let dir = opendir(string::c_str(directory));
    if dir.is_null() {
        return;
    }
    loop {
        let entry = readdir(dir);
        if entry.is_null() {
            break;
        }
        let mut name = rt::room!(string);
        string::ctor_0(&raw mut name, &raw mut (*entry).d_name as *const i8, rt::zeroed!(allocator_i8));
        let _name = rt::guard(&raw mut name);
        if op_eq_i8_char_traits_i8_allocator_i8(&raw const name, c".".as_ptr())
            || op_eq_i8_char_traits_i8_allocator_i8(&raw const name, c"..".as_ptr())
        {
            continue;
        }
        let mut path = rt::room!(string);
        string::__Cr_ctor_string_ref_366d5(&raw mut path, directory);
        let _path = rt::guard(&raw mut path);
        string::op_add_assign(&raw mut path, b'/' as i8);
        string::op_add_assign_string_ref(&raw mut path, &raw const name);
        rt::large!(st, stat);
        if crate::lib::x86_64_linux_gnu::sys::stat::stat(string::c_str(&raw const path), st) != 0 {
            continue;
        }
        if ((*st).st_mode & 0o170000) == 0o040000 {
            ListFilesInto(&raw const path, suffix, out);
        } else if ((*st).st_mode & 0o170000) == 0o100000 && EndsWith(&raw const name, suffix) {
            vector_string::__Cr_push_back_string_ref_ccded(out, &raw const path);
        }
    }
    closedir(dir);
}

pub unsafe fn ListFiles(ret: *mut vector_string, directory: *const string, suffix: *const string) {
    *ret = vector_string::__Cr_new_5aa64();
    let _files = rt::guard(ret);
    let mut root = rt::room!(string);
    string::__Cr_ctor_string_ref_366d5(&raw mut root, directory);
    let _root = rt::guard(&raw mut root);
    while string::size(&raw const root) > 1 && *string::back(&raw mut root) as u8 == b'/' {
        string::pop_back(&raw mut root);
    }
    rt::large!(st, stat);
    if crate::lib::x86_64_linux_gnu::sys::stat::stat(string::c_str(&raw const root), st) != 0 {
        _files.forget();
        return;
    }
    if ((*st).st_mode & 0o170000) == 0o100000 {
        if EndsWith(&raw const root, suffix) {
            vector_string::__Cr_push_back_string_ref_ccded(ret, &raw const root);
        }
        _files.forget();
        return;
    }
    ListFilesInto(&raw const root, suffix, ret);
    sort___wrap_iter_string_ptr(vector_string::__Cr_begin_03773(ret), vector_string::__Cr_end_a9b74(ret));
    _files.forget();
}

pub unsafe fn BaseName(ret: *mut string, path: *const string) {
    let slash = string::find_last_of(path, b'/' as i8, usize::MAX);
    if slash == usize::MAX {
        string::__Cr_ctor_string_ref_366d5(ret, path);
        return;
    }
    string::substr(ret, path, slash.wrapping_add(1), usize::MAX);
}

pub unsafe fn RedlineDataDir(ret: *mut string, name: *const string) {
    rt::large!(buffer, [i8; 4096]);
    let n = readlink(c"/proc/self/exe".as_ptr(), buffer as *mut i8, size_of::<[i8; 4096]>() - 1);
    if n <= 0 {
        string::ctor_0(ret, rt::EMPTY.as_ptr(), rt::zeroed!(allocator_i8));
        return;
    }
    let mut exe = rt::room!(string);
    string::ctor_i8_ptr(&raw mut exe, buffer as *const i8, n as usize, rt::zeroed!(allocator_i8));
    let _exe = rt::guard(&raw mut exe);
    let slash = string::rfind(&raw const exe, b'/' as i8, usize::MAX);
    if slash == usize::MAX {
        string::ctor_0(ret, rt::EMPTY.as_ptr(), rt::zeroed!(allocator_i8));
        return;
    }
    {
        let mut t_1 = rt::room!([*const i8; 2]);
        *(&raw mut t_1 as *mut *const i8) = c"/".as_ptr();
        *(&raw mut t_1 as *mut *const i8).add(1) = c"/../../experimental/redline/".as_ptr();
        let range_1 = initializer_list_const_i8_ptr { __begin_: &raw mut t_1 as *const *const i8, __size_: 2 };
        for relative in rt::values(range_1.begin(), range_1.end()) {
            string::substr(ret, &raw const exe, 0, slash);
            let _candidate = rt::guard(ret);
            string::op_add_assign_i8_ptr(ret, relative);
            string::op_add_assign_string_ref(ret, name);
            if IsDirectory(ret) {
                _candidate.forget();
                return;
            }
        }
    }
    string::ctor_0(ret, rt::EMPTY.as_ptr(), rt::zeroed!(allocator_i8));
}
