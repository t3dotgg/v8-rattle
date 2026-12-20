// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/base/file_util.cc

use crate::experimental::redline::base::log::string_printf;
use crate::imports::{__errno_location, closedir, fclose, ferror, fopen, fwrite, mkdir, opendir, readdir, strerror};
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::allocator;
use crate::lib::string::{CharTraitsI8, basic_string, eq_str};
use crate::lib::string_view::basic_string_view;
use crate::lib::vector::VectorStringAllocator;
use crate::lib::x86_64_linux_gnu::bits::stat::stat;
use crate::lib::x86_64_linux_gnu::bits::stdio2::fread;
use crate::lib::x86_64_linux_gnu::bits::unistd::readlink;
use crate::src::copies::lib::algorithm::sort_string;

/// Reads a whole file. Returns false with a message if it cannot be read.
pub unsafe fn read_file_to_string(
    path: *const basic_string<i8>,
    contents: *mut basic_string<i8>,
    error: *mut basic_string<i8>,
) -> bool {
    let file = fopen(<basic_string<i8>>::c_str(path), c"rbe".as_ptr());
    if file.is_null() {
        {
            rt::temp!(t, basic_string<i8>);
            string_printf(
                t.p(),
                c"Cannot open %s: %s".as_ptr(),
                rt::va!(<basic_string<i8>>::c_str(path), strerror(*__errno_location())),
            );
            <basic_string<i8>>::assign_move(error, t.live());
        }
        return false;
    }
    <basic_string<i8>>::clear(contents);
    rt::local!(buffer, [i8; 65536]);
    loop {
        let n = fread(buffer as *mut rt::c_void, 1, size_of::<[i8; 65536]>(), file);
        if n > 0 {
            <basic_string<i8>>::append_with_n(contents, buffer as *const i8, n);
        }
        if n < size_of::<[i8; 65536]>() {
            break;
        }
    }
    let ok = ferror(file) == 0;
    if !ok {
        {
            rt::temp!(t, basic_string<i8>);
            string_printf(
                t.p(),
                c"Error reading %s: %s".as_ptr(),
                rt::va!(<basic_string<i8>>::c_str(path), strerror(*__errno_location())),
            );
            <basic_string<i8>>::assign_move(error, t.live());
        }
    }
    fclose(file);
    ok
}

/// Writes `contents` to `path`, replacing any existing file.
pub unsafe fn write_string_to_file(
    path: *const basic_string<i8>,
    contents: basic_string_view<i8, CharTraitsI8>,
    error: *mut basic_string<i8>,
) -> bool {
    let file = fopen(<basic_string<i8>>::c_str(path), c"wbe".as_ptr());
    if file.is_null() {
        {
            rt::temp!(t, basic_string<i8>);
            string_printf(
                t.p(),
                c"Cannot create %s: %s".as_ptr(),
                rt::va!(<basic_string<i8>>::c_str(path), strerror(*__errno_location())),
            );
            <basic_string<i8>>::assign_move(error, t.live());
        }
        return false;
    }
    let mut ok = fwrite(contents.data() as *const rt::c_void, 1, contents.size(), file) == contents.size();
    if fclose(file) != 0 {
        ok = false;
    }
    if !ok {
        {
            rt::temp!(t, basic_string<i8>);
            string_printf(
                t.p(),
                c"Error writing %s: %s".as_ptr(),
                rt::va!(<basic_string<i8>>::c_str(path), strerror(*__errno_location())),
            );
            <basic_string<i8>>::assign_move(error, t.live());
        }
    }
    ok
}

/// Creates `path` and all missing parents. Succeeds if it already exists.
pub unsafe fn make_directories(path: *const basic_string<i8>, error: *mut basic_string<i8>) -> bool {
    if <basic_string<i8>>::empty(path) {
        return true;
    }
    rt::object!(basic_string<i8>, current = <basic_string<i8>>::construct());
    let mut start: usize = 0;
    while start <= <basic_string<i8>>::size(path) {
        let mut end = <basic_string<i8>>::find_2(path, b'/' as i8, start);
        if end == usize::MAX {
            end = <basic_string<i8>>::size(path);
        }
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::substr(t.p(), path, 0, end);
            <basic_string<i8>>::assign_move(current, t.live());
        }
        start = end.wrapping_add(1);
        if <basic_string<i8>>::empty(current) {
            continue;
        }
        if mkdir(<basic_string<i8>>::c_str(current), 0o755) != 0 && *__errno_location() != 17 {
            {
                rt::temp!(t, basic_string<i8>);
                string_printf(
                    t.p(),
                    c"Cannot create directory %s: %s".as_ptr(),
                    rt::va!(<basic_string<i8>>::c_str(current), strerror(*__errno_location())),
                );
                <basic_string<i8>>::assign_move(error, t.live());
            }
            return false;
        }
    }
    if !is_directory(path) {
        {
            rt::temp!(t, basic_string<i8>);
            string_printf(
                t.p(),
                c"%s exists but is not a directory".as_ptr(),
                rt::va!(<basic_string<i8>>::c_str(path)),
            );
            <basic_string<i8>>::assign_move(error, t.live());
        }
        return false;
    }
    true
}

pub unsafe fn is_directory(path: *const basic_string<i8>) -> bool {
    rt::local!(st, stat);
    crate::lib::x86_64_linux_gnu::sys::stat::stat(<basic_string<i8>>::c_str(path), st) == 0
        && ((*st).st_mode & 0o170000) == 0o040000
}

pub unsafe fn file_exists(path: *const basic_string<i8>) -> bool {
    rt::local!(st, stat);
    crate::lib::x86_64_linux_gnu::sys::stat::stat(<basic_string<i8>>::c_str(path), st) == 0
}

pub unsafe fn ends_with(text: *const basic_string<i8>, suffix: *const basic_string<i8>) -> bool {
    <basic_string<i8>>::ends_with(text, <basic_string<i8>>::to_string_view(suffix))
}

pub unsafe fn list_files_into(
    directory: *const basic_string<i8>,
    suffix: *const basic_string<i8>,
    out: *mut VectorStringAllocator,
) {
    let dir = opendir(<basic_string<i8>>::c_str(directory));
    if dir.is_null() {
        return;
    }
    loop {
        let entry = readdir(dir);
        if entry.is_null() {
            break;
        }
        rt::object!(
            basic_string<i8>,
            name =
                <basic_string<i8>>::construct_with_s(&raw mut (*entry).d_name as *const i8, rt::zeroed!(allocator<i8>))
        );
        if eq_str(name, c".".as_ptr()) || eq_str(name, c"..".as_ptr()) {
            continue;
        }
        rt::object!(basic_string<i8>, path = <basic_string<i8>>::construct_copy(directory));
        <basic_string<i8>>::add_assign_i8(path, b'/' as i8);
        <basic_string<i8>>::add_assign(path, name);
        rt::local!(st, stat);
        if crate::lib::x86_64_linux_gnu::sys::stat::stat(<basic_string<i8>>::c_str(path), st) != 0 {
            continue;
        }
        if ((*st).st_mode & 0o170000) == 0o040000 {
            list_files_into(path, suffix, out);
        } else if ((*st).st_mode & 0o170000) == 0o100000 && ends_with(name, suffix) {
            VectorStringAllocator::push_back_string_basic_string_2(out, path);
        }
    }
    closedir(dir);
}

/// Lists regular files below `directory` (recursively, following symlinks)
/// whose names end with `suffix`, sorted by path. If `directory` is itself a
/// matching file, returns just that file.
pub unsafe fn list_files(
    ret: *mut VectorStringAllocator,
    directory: *const basic_string<i8>,
    suffix: *const basic_string<i8>,
) {
    *ret = VectorStringAllocator::new();
    let _files = rt::guard(ret);
    rt::object!(basic_string<i8>, root = <basic_string<i8>>::construct_copy(directory));
    while <basic_string<i8>>::size(root) > 1 && *<basic_string<i8>>::back(root) as u8 == b'/' {
        <basic_string<i8>>::pop_back(root);
    }
    rt::local!(st, stat);
    if crate::lib::x86_64_linux_gnu::sys::stat::stat(<basic_string<i8>>::c_str(root), st) != 0 {
        core::mem::forget(_files);
        return;
    }
    if ((*st).st_mode & 0o170000) == 0o100000 {
        if ends_with(root, suffix) {
            VectorStringAllocator::push_back_string_basic_string_2(ret, root);
        }
        core::mem::forget(_files);
        return;
    }
    list_files_into(root, suffix, ret);
    sort_string(VectorStringAllocator::begin(ret), VectorStringAllocator::end(ret));
    core::mem::forget(_files);
}

/// Last path component.
pub unsafe fn base_name(ret: *mut basic_string<i8>, path: *const basic_string<i8>) {
    let slash = <basic_string<i8>>::find_last_of_i8(path, b'/' as i8, usize::MAX);
    if slash == usize::MAX {
        <basic_string<i8>>::construct_copy(ret, path);
        return;
    }
    <basic_string<i8>>::substr(ret, path, slash + 1, usize::MAX);
}

/// A data directory of redline (`testdata`, `presets`) found from the location
/// of the binary: next to it (a deployed bundle), or in the source tree
/// (out/<dir>/redline -> ../../experimental/redline/<name>). Empty if neither
/// exists.
pub unsafe fn redline_data_dir(ret: *mut basic_string<i8>, name: *const basic_string<i8>) {
    rt::local!(buffer, [i8; 4096]);
    let n = readlink(c"/proc/self/exe".as_ptr(), buffer as *mut i8, size_of::<[i8; 4096]>() - 1);
    if n <= 0 {
        <basic_string<i8>>::construct_with_s(ret, rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
        return;
    }
    rt::object!(
        basic_string<i8>,
        exe = <basic_string<i8>>::construct_with_s_and_n(buffer as *const i8, n as usize, rt::zeroed!(allocator<i8>))
    );
    let slash = <basic_string<i8>>::rfind_2(exe, b'/' as i8, usize::MAX);
    if slash == usize::MAX {
        <basic_string<i8>>::construct_with_s(ret, rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
        return;
    }
    {
        let mut t = rt::room!([*const i8; 2]);
        *(&raw mut t as *mut *const i8) = c"/".as_ptr();
        *(&raw mut t as *mut *const i8).add(1) = c"/../../experimental/redline/".as_ptr();
        let range = initializer_list::<*const i8> { __begin: &raw mut t as *const *const i8, __size: 2 };
        for relative in rt::values(range.begin(), range.end()) {
            <basic_string<i8>>::substr(ret, exe, 0, slash);
            let _candidate = rt::guard(ret);
            <basic_string<i8>>::add_assign_2(ret, relative);
            <basic_string<i8>>::add_assign(ret, name);
            if is_directory(ret) {
                core::mem::forget(_candidate);
                return;
            }
        }
    }
    <basic_string<i8>>::construct_with_s(ret, rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
}
