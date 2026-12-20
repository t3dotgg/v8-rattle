// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/base/file_util.cc

use crate::experimental::redline::base::log::StringPrintf;
use crate::imports::{__errno_location, closedir, fclose, ferror, fopen, fwrite, mkdir, opendir, readdir, strerror};
use crate::lib::__algorithm::sort::sort___wrap_iter_string_ptr;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::vector_string;
use crate::lib::initializer_list::initializer_list;
use crate::lib::string::{basic_string, op_eq_i8_char_traits_i8_allocator_i8};
use crate::lib::string_view::basic_string_view;
use crate::lib::x86_64_linux_gnu::bits::stat::stat;
use crate::lib::x86_64_linux_gnu::bits::stdio2::fread;
use crate::lib::x86_64_linux_gnu::bits::unistd::readlink;

/// Reads a whole file. Returns false with a message if it cannot be read.
pub unsafe fn ReadFileToString(
    path: *const basic_string<i8>,
    contents: *mut basic_string<i8>,
    error: *mut basic_string<i8>,
) -> bool {
    let file = fopen(<basic_string<i8>>::__Cr_c_str_const_e0295(path), c"rbe".as_ptr());
    if file.is_null() {
        {
            rt::temp!(t_1, basic_string<i8>);
            StringPrintf(
                t_1.p(),
                c"Cannot open %s: %s".as_ptr(),
                rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(path), strerror(*__errno_location())),
            );
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(error, t_1.live());
        }
        return false;
    }
    <basic_string<i8>>::clear(contents);
    rt::local!(buffer, [i8; 65536]);
    loop {
        let n = fread(buffer as *mut rt::c_void, 1, size_of::<[i8; 65536]>(), file);
        if n > 0 {
            <basic_string<i8>>::append_i8_ptr_usize(contents, buffer as *const i8, n);
        }
        if n < size_of::<[i8; 65536]>() {
            break;
        }
    }
    let ok = ferror(file) == 0;
    if !ok {
        {
            rt::temp!(t_2, basic_string<i8>);
            StringPrintf(
                t_2.p(),
                c"Error reading %s: %s".as_ptr(),
                rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(path), strerror(*__errno_location())),
            );
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(error, t_2.live());
        }
    }
    fclose(file);
    ok
}

/// Writes `contents` to `path`, replacing any existing file.
pub unsafe fn WriteStringToFile(
    path: *const basic_string<i8>,
    contents: basic_string_view<i8, char_traits_i8>,
    error: *mut basic_string<i8>,
) -> bool {
    let file = fopen(<basic_string<i8>>::__Cr_c_str_const_e0295(path), c"wbe".as_ptr());
    if file.is_null() {
        {
            rt::temp!(t_1, basic_string<i8>);
            StringPrintf(
                t_1.p(),
                c"Cannot create %s: %s".as_ptr(),
                rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(path), strerror(*__errno_location())),
            );
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(error, t_1.live());
        }
        return false;
    }
    let mut ok = fwrite(contents.data() as *const rt::c_void, 1, contents.size(), file) == contents.size();
    if fclose(file) != 0 {
        ok = false;
    }
    if !ok {
        {
            rt::temp!(t_2, basic_string<i8>);
            StringPrintf(
                t_2.p(),
                c"Error writing %s: %s".as_ptr(),
                rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(path), strerror(*__errno_location())),
            );
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(error, t_2.live());
        }
    }
    ok
}

/// Creates `path` and all missing parents. Succeeds if it already exists.
pub unsafe fn MakeDirectories(path: *const basic_string<i8>, error: *mut basic_string<i8>) -> bool {
    if <basic_string<i8>>::__Cr_empty_const_672c8(path) {
        return true;
    }
    rt::local!(current, basic_string<i8>);
    <basic_string<i8>>::ctor(current);
    let _current = rt::guard(current);
    let mut start: usize = 0;
    while start <= <basic_string<i8>>::__Cr_size_const_a6eef(path) {
        let mut end = <basic_string<i8>>::find(path, b'/' as i8, start);
        if end == usize::MAX {
            end = <basic_string<i8>>::__Cr_size_const_a6eef(path);
        }
        {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::__Cr_substr_usize_usize_const_bd081(t_1.p(), path, 0, end);
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(current, t_1.live());
        }
        start = end.wrapping_add(1);
        if <basic_string<i8>>::__Cr_empty_const_672c8(current) {
            continue;
        }
        if mkdir(<basic_string<i8>>::__Cr_c_str_const_e0295(current), 0o755) != 0 && *__errno_location() != 17 {
            {
                rt::temp!(t_2, basic_string<i8>);
                StringPrintf(
                    t_2.p(),
                    c"Cannot create directory %s: %s".as_ptr(),
                    rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(current), strerror(*__errno_location())),
                );
                <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(error, t_2.live());
            }
            return false;
        }
    }
    if !IsDirectory(path) {
        {
            rt::temp!(t_3, basic_string<i8>);
            StringPrintf(
                t_3.p(),
                c"%s exists but is not a directory".as_ptr(),
                rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(path)),
            );
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(error, t_3.live());
        }
        return false;
    }
    true
}

pub unsafe fn IsDirectory(path: *const basic_string<i8>) -> bool {
    rt::local!(st, stat);
    crate::lib::x86_64_linux_gnu::sys::stat::stat(<basic_string<i8>>::__Cr_c_str_const_e0295(path), st) == 0
        && ((*st).st_mode & 0o170000) == 0o040000
}

pub unsafe fn FileExists(path: *const basic_string<i8>) -> bool {
    rt::local!(st, stat);
    crate::lib::x86_64_linux_gnu::sys::stat::stat(<basic_string<i8>>::__Cr_c_str_const_e0295(path), st) == 0
}

pub unsafe fn EndsWith(text: *const basic_string<i8>, suffix: *const basic_string<i8>) -> bool {
    <basic_string<i8>>::ends_with_string_view(text, <basic_string<i8>>::to_string_view(suffix))
}

pub unsafe fn ListFilesInto(
    directory: *const basic_string<i8>,
    suffix: *const basic_string<i8>,
    out: *mut vector_string,
) {
    let dir = opendir(<basic_string<i8>>::__Cr_c_str_const_e0295(directory));
    if dir.is_null() {
        return;
    }
    loop {
        let entry = readdir(dir);
        if entry.is_null() {
            break;
        }
        rt::local!(name, basic_string<i8>);
        <basic_string<i8>>::ctor_0(name, &raw mut (*entry).d_name as *const i8, rt::zeroed!(allocator<i8>));
        let _name = rt::guard(name);
        if op_eq_i8_char_traits_i8_allocator_i8(name, c".".as_ptr())
            || op_eq_i8_char_traits_i8_allocator_i8(name, c"..".as_ptr())
        {
            continue;
        }
        rt::local!(path, basic_string<i8>);
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(path, directory);
        let _path = rt::guard(path);
        <basic_string<i8>>::op_add_assign(path, b'/' as i8);
        <basic_string<i8>>::op_add_assign_string_ref(path, name);
        rt::local!(st, stat);
        if crate::lib::x86_64_linux_gnu::sys::stat::stat(<basic_string<i8>>::__Cr_c_str_const_e0295(path), st) != 0 {
            continue;
        }
        if ((*st).st_mode & 0o170000) == 0o040000 {
            ListFilesInto(path, suffix, out);
        } else if ((*st).st_mode & 0o170000) == 0o100000 && EndsWith(name, suffix) {
            vector_string::__Cr_push_back_string_ref_ccded(out, path);
        }
    }
    closedir(dir);
}

/// Lists regular files below `directory` (recursively, following symlinks)
/// whose names end with `suffix`, sorted by path. If `directory` is itself a
/// matching file, returns just that file.
pub unsafe fn ListFiles(ret: *mut vector_string, directory: *const basic_string<i8>, suffix: *const basic_string<i8>) {
    *ret = vector_string::new();
    let _files = rt::guard(ret);
    rt::local!(root, basic_string<i8>);
    <basic_string<i8>>::__Cr_ctor_string_ref_366d5(root, directory);
    let _root = rt::guard(root);
    while <basic_string<i8>>::__Cr_size_const_a6eef(root) > 1 && *<basic_string<i8>>::back(root) as u8 == b'/' {
        <basic_string<i8>>::pop_back(root);
    }
    rt::local!(st, stat);
    if crate::lib::x86_64_linux_gnu::sys::stat::stat(<basic_string<i8>>::__Cr_c_str_const_e0295(root), st) != 0 {
        core::mem::forget(_files);
        return;
    }
    if ((*st).st_mode & 0o170000) == 0o100000 {
        if EndsWith(root, suffix) {
            vector_string::__Cr_push_back_string_ref_ccded(ret, root);
        }
        core::mem::forget(_files);
        return;
    }
    ListFilesInto(root, suffix, ret);
    sort___wrap_iter_string_ptr(vector_string::begin(ret), vector_string::end(ret));
    core::mem::forget(_files);
}

/// Last path component.
pub unsafe fn BaseName(ret: *mut basic_string<i8>, path: *const basic_string<i8>) {
    let slash = <basic_string<i8>>::find_last_of(path, b'/' as i8, usize::MAX);
    if slash == usize::MAX {
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(ret, path);
        return;
    }
    <basic_string<i8>>::__Cr_substr_usize_usize_const_bd081(ret, path, slash.wrapping_add(1), usize::MAX);
}

/// A data directory of redline (`testdata`, `presets`) found from the location
/// of the binary: next to it (a deployed bundle), or in the source tree
/// (out/<dir>/redline -> ../../experimental/redline/<name>). Empty if neither
/// exists.
pub unsafe fn RedlineDataDir(ret: *mut basic_string<i8>, name: *const basic_string<i8>) {
    rt::local!(buffer, [i8; 4096]);
    let n = readlink(c"/proc/self/exe".as_ptr(), buffer as *mut i8, size_of::<[i8; 4096]>() - 1);
    if n <= 0 {
        <basic_string<i8>>::ctor_0(ret, rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
        return;
    }
    rt::local!(exe, basic_string<i8>);
    <basic_string<i8>>::ctor_i8_ptr(exe, buffer as *const i8, n as usize, rt::zeroed!(allocator<i8>));
    let _exe = rt::guard(exe);
    let slash = <basic_string<i8>>::rfind(exe, b'/' as i8, usize::MAX);
    if slash == usize::MAX {
        <basic_string<i8>>::ctor_0(ret, rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
        return;
    }
    {
        let mut t_1 = rt::room!([*const i8; 2]);
        *(&raw mut t_1 as *mut *const i8) = c"/".as_ptr();
        *(&raw mut t_1 as *mut *const i8).add(1) = c"/../../experimental/redline/".as_ptr();
        let range_1 = initializer_list::<*const i8> { __begin_: &raw mut t_1 as *const *const i8, __size_: 2 };
        for relative in rt::values(range_1.begin(), range_1.end()) {
            <basic_string<i8>>::__Cr_substr_usize_usize_const_bd081(ret, exe, 0, slash);
            let _candidate = rt::guard(ret);
            <basic_string<i8>>::op_add_assign_i8_ptr(ret, relative);
            <basic_string<i8>>::op_add_assign_string_ref(ret, name);
            if IsDirectory(ret) {
                core::mem::forget(_candidate);
                return;
            }
        }
    }
    <basic_string<i8>>::ctor_0(ret, rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
}
