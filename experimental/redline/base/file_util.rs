// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/base/file_util.cc

use crate::experimental::redline::base::log::string_printf;
use crate::imports::{__errno_location, closedir, fclose, ferror, fopen, fwrite, mkdir, opendir, readdir, strerror};
use crate::lib::algorithm::{__unwrap_iter_impl, sort};
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::allocator;
use crate::lib::string::{eq_str, string};
use crate::lib::string_view::string_view;
use crate::lib::vector::vector;
use crate::lib::x86_64_linux_gnu::bits::stat::stat;
use crate::lib::x86_64_linux_gnu::bits::stdio2::fread;
use crate::lib::x86_64_linux_gnu::bits::unistd::readlink;

/// Reads a whole file. Returns false with a message if it cannot be read.
pub unsafe fn read_file_to_string(path: *const string, contents: *mut string, error: *mut string) -> bool {
    let file = fopen(string::c_str_i8(path), c"rbe".as_ptr());
    if file.is_null() {
        {
            rt::temp!(t, string);
            string_printf(
                t.p(),
                c"Cannot open %s: %s".as_ptr(),
                rt::va!(string::c_str_i8(path), strerror(*__errno_location())),
            );
            string::assign_move(error, t.live());
        }
        return false;
    }
    string::clear(contents);
    rt::local!(buffer, [i8; 65536]);
    loop {
        let n = fread(buffer as *mut rt::c_void, 1, rt::len(buffer), file);
        if n > 0 {
            string::append_with_n(contents, buffer as *const i8, n);
        }
        if n < rt::len(buffer) {
            break;
        }
    }
    let ok = ferror(file) == 0;
    if !ok {
        {
            rt::temp!(t, string);
            string_printf(
                t.p(),
                c"Error reading %s: %s".as_ptr(),
                rt::va!(string::c_str_i8(path), strerror(*__errno_location())),
            );
            string::assign_move(error, t.live());
        }
    }
    fclose(file);
    ok
}

/// Writes `contents` to `path`, replacing any existing file.
pub unsafe fn write_string_to_file(path: *const string, contents: string_view, error: *mut string) -> bool {
    let file = fopen(string::c_str_i8(path), c"wbe".as_ptr());
    if file.is_null() {
        {
            rt::temp!(t, string);
            string_printf(
                t.p(),
                c"Cannot create %s: %s".as_ptr(),
                rt::va!(string::c_str_i8(path), strerror(*__errno_location())),
            );
            string::assign_move(error, t.live());
        }
        return false;
    }
    let mut ok = fwrite(contents.data() as *const rt::c_void, 1, contents.size(), file) == contents.size();
    if fclose(file) != 0 {
        ok = false;
    }
    if !ok {
        {
            rt::temp!(t, string);
            string_printf(
                t.p(),
                c"Error writing %s: %s".as_ptr(),
                rt::va!(string::c_str_i8(path), strerror(*__errno_location())),
            );
            string::assign_move(error, t.live());
        }
    }
    ok
}

/// Creates `path` and all missing parents. Succeeds if it already exists.
pub unsafe fn make_directories(path: *const string, error: *mut string) -> bool {
    if string::empty(path) {
        return true;
    }
    rt::scoped!(string, current = string::new());
    let mut start: usize = 0;
    while start <= string::size(path) {
        let mut end = string::find_2(path, b'/' as i8, start);
        if end == usize::MAX {
            end = string::size(path);
        }
        {
            rt::temp!(t, string);
            string::substr(t.p(), path, 0, end);
            string::assign_move(&raw mut current, t.live());
        }
        start = end.wrapping_add(1);
        if string::empty(&raw const current) {
            continue;
        }
        if mkdir(string::c_str_i8(&raw const current), 0o755) != 0 && *__errno_location() != 17 {
            {
                rt::temp!(t, string);
                string_printf(
                    t.p(),
                    c"Cannot create directory %s: %s".as_ptr(),
                    rt::va!(string::c_str_i8(&raw const current), strerror(*__errno_location())),
                );
                string::assign_move(error, t.live());
            }
            return false;
        }
    }
    if !is_directory(path) {
        {
            rt::temp!(t, string);
            string_printf(t.p(), c"%s exists but is not a directory".as_ptr(), rt::va!(string::c_str_i8(path)));
            string::assign_move(error, t.live());
        }
        return false;
    }
    true
}

pub unsafe fn is_directory(path: *const string) -> bool {
    rt::local!(st, stat);
    crate::lib::x86_64_linux_gnu::sys::stat::stat(string::c_str_i8(path), st) == 0
        && ((*st).st_mode & 0o170000) == 0o040000
}

pub unsafe fn file_exists(path: *const string) -> bool {
    rt::local!(st, stat);
    crate::lib::x86_64_linux_gnu::sys::stat::stat(string::c_str_i8(path), st) == 0
}

pub unsafe fn ends_with(text: *const string, suffix: *const string) -> bool {
    string::ends_with(text, string::to_basic_string_view(suffix))
}

pub unsafe fn list_files_into(
    directory: *const string,
    suffix: *const string,
    out: *mut vector<string, allocator<string>>,
) {
    let dir = opendir(string::c_str_i8(directory));
    if dir.is_null() {
        return;
    }
    loop {
        let entry = readdir(dir);
        if entry.is_null() {
            break;
        }
        rt::scoped!(
            string,
            name = string::with_value(&raw mut (*entry).d_name as *const i8, rt::zeroed!(allocator<i8>))
        );
        if eq_str(&raw const name, c".".as_ptr()) || eq_str(&raw const name, c"..".as_ptr()) {
            continue;
        }
        rt::scoped!(string, path = string::new_copy(directory));
        string::add_assign_i8(&raw mut path, b'/' as i8);
        string::add_assign(&raw mut path, &raw const name);
        rt::local!(st, stat);
        if crate::lib::x86_64_linux_gnu::sys::stat::stat(string::c_str_i8(&raw const path), st) != 0 {
            continue;
        }
        if ((*st).st_mode & 0o170000) == 0o040000 {
            list_files_into(&raw const path, suffix, out);
        } else if ((*st).st_mode & 0o170000) == 0o100000 && ends_with(&raw const name, suffix) {
            vector::<string, allocator<string>>::push_back_copy_string_basic_string_2(out, &raw const path);
        }
    }
    closedir(dir);
}

/// Lists regular files below `directory` (recursively, following symlinks)
/// whose names end with `suffix`, sorted by path. If `directory` is itself a
/// matching file, returns just that file.
pub unsafe fn list_files(ret: *mut vector<string, allocator<string>>, directory: *const string, suffix: *const string) {
    *ret = vector::new();
    let _files = rt::guard(ret);
    rt::scoped!(string, root = string::new_copy(directory));
    while string::size(&raw const root) > 1 && *string::back_mut(&raw mut root) as u8 == b'/' {
        string::pop_back(&raw mut root);
    }
    rt::local!(st, stat);
    if crate::lib::x86_64_linux_gnu::sys::stat::stat(string::c_str_i8(&raw const root), st) != 0 {
        core::mem::forget(_files);
        return;
    }
    if ((*st).st_mode & 0o170000) == 0o100000 {
        if ends_with(&raw const root, suffix) {
            vector::<string, allocator<string>>::push_back_copy_string_basic_string_2(ret, &raw const root);
        }
        core::mem::forget(_files);
        return;
    }
    list_files_into(&raw const root, suffix, ret);
    sort::<_, *mut string, _, __unwrap_iter_impl<__wrap_iter<*mut string>>>(
        vector::begin_mut(ret),
        vector::end_mut(ret),
    );
    core::mem::forget(_files);
}

/// Last path component.
pub unsafe fn base_name(ret: *mut string, path: *const string) {
    let slash = string::find_last_of_i8(path, b'/' as i8, usize::MAX);
    if slash == usize::MAX {
        *ret = string::new_copy(path);
        return;
    }
    string::substr(ret, path, slash.wrapping_add(1), usize::MAX);
}

/// A data directory of redline (`testdata`, `presets`) found from the location
/// of the binary: next to it (a deployed bundle), or in the source tree
/// (out/<dir>/redline -> ../../experimental/redline/<name>). Empty if neither
/// exists.
pub unsafe fn redline_data_dir(ret: *mut string, name: *const string) {
    rt::local!(buffer, [i8; 4096]);
    let n = readlink(c"/proc/self/exe".as_ptr(), buffer as *mut i8, rt::len(buffer) - 1);
    if n <= 0 {
        *ret = string::with_value(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
        return;
    }
    rt::scoped!(string, exe = string::with_value_and_n(buffer as *const i8, n as usize, rt::zeroed!(allocator<i8>)));
    let slash = string::rfind_2(&raw const exe, b'/' as i8, usize::MAX);
    if slash == usize::MAX {
        *ret = string::with_value(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
        return;
    }
    {
        let mut t = rt::room!([*const i8; 2]);
        *(&raw mut t as *mut *const i8) = c"/".as_ptr();
        *(&raw mut t as *mut *const i8).add(1) = c"/../../experimental/redline/".as_ptr();
        let range = initializer_list::<*const i8>::of(&raw mut t);
        for relative in rt::values(range.begin(), range.end()) {
            string::substr(ret, &raw const exe, 0, slash);
            let _candidate = rt::guard(ret);
            string::add_assign_2(ret, relative);
            string::add_assign(ret, name);
            if is_directory(ret) {
                core::mem::forget(_candidate);
                return;
            }
        }
    }
    *ret = string::with_value(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
}
