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
use rt::{Place as _, Ptr, Text as _};

/// Reads a whole file. Returns false with a message if it cannot be read.
pub unsafe fn read_file_to_string(path: Ptr<string>, contents: Ptr<string>, error: Ptr<string>) -> bool {
    let file = Ptr::new(fopen(path.c_str().raw(), c"rbe".as_ptr()));
    if file.is_null() {
        {
            rt::object!(
                string,
                t = string_printf(
                    c"Cannot open %s: %s".p(),
                    rt::va!(path.c_str(), Ptr::new(strerror(*__errno_location())))
                )
            );
            error.assign_move(t);
        }
        return false;
    }
    contents.clear();
    rt::local!(buffer, [i8; 65536]);
    loop {
        let n = fread(buffer.raw() as *mut rt::c_void, 1, rt::len(buffer), file.raw());
        if n > 0 {
            contents.append_with_n(buffer.cast(), n);
        }
        if n < rt::len(buffer) {
            break;
        }
    }
    let ok = ferror(file.raw()) == 0;
    if !ok {
        rt::object!(
            string,
            t = string_printf(
                c"Error reading %s: %s".p(),
                rt::va!(path.c_str(), Ptr::new(strerror(*__errno_location())))
            )
        );
        error.assign_move(t);
    }
    fclose(file.raw());
    ok
}

/// Writes `contents` to `path`, replacing any existing file.
pub unsafe fn write_string_to_file(path: Ptr<string>, contents: string_view, error: Ptr<string>) -> bool {
    let file = Ptr::new(fopen(path.c_str().raw(), c"wbe".as_ptr()));
    if file.is_null() {
        {
            rt::object!(
                string,
                t = string_printf(
                    c"Cannot create %s: %s".p(),
                    rt::va!(path.c_str(), Ptr::new(strerror(*__errno_location())))
                )
            );
            error.assign_move(t);
        }
        return false;
    }
    let mut ok = fwrite(contents.data().raw() as *const rt::c_void, 1, contents.size(), file.raw()) == contents.size();
    if fclose(file.raw()) != 0 {
        ok = false;
    }
    if !ok {
        rt::object!(
            string,
            t = string_printf(
                c"Error writing %s: %s".p(),
                rt::va!(path.c_str(), Ptr::new(strerror(*__errno_location())))
            )
        );
        error.assign_move(t);
    }
    ok
}

/// Creates `path` and all missing parents. Succeeds if it already exists.
pub unsafe fn make_directories(path: Ptr<string>, error: Ptr<string>) -> bool {
    if path.empty() {
        return true;
    }
    rt::scoped!(string, current = string::new());
    let mut start: usize = 0;
    while start <= path.size() {
        let mut end = path.find_2(b'/' as i8, start);
        if end == usize::MAX {
            end = path.size();
        }
        {
            rt::object!(string, t = path.substr(0, end));
            current.assign_move(t);
        }
        start = end.wrapping_add(1);
        if current.empty() {
            continue;
        }
        if mkdir(current.c_str().raw(), 0o755) != 0 && *__errno_location() != 17 {
            {
                rt::object!(
                    string,
                    t = string_printf(
                        c"Cannot create directory %s: %s".p(),
                        rt::va!(current.c_str(), Ptr::new(strerror(*__errno_location())))
                    )
                );
                error.assign_move(t);
            }
            return false;
        }
    }
    if !is_directory(path) {
        {
            rt::object!(string, t = string_printf(c"%s exists but is not a directory".p(), rt::va!(path.c_str())));
            error.assign_move(t);
        }
        return false;
    }
    true
}

pub unsafe fn is_directory(path: Ptr<string>) -> bool {
    rt::local!(st, stat);
    crate::lib::x86_64_linux_gnu::sys::stat::stat(path.c_str().raw(), st.raw()) == 0
        && (st.st_mode & 0o170000) == 0o040000
}

pub unsafe fn file_exists(path: Ptr<string>) -> bool {
    rt::local!(st, stat);
    crate::lib::x86_64_linux_gnu::sys::stat::stat(path.c_str().raw(), st.raw()) == 0
}

pub unsafe fn ends_with(text: Ptr<string>, suffix: Ptr<string>) -> bool {
    text.ends_with(suffix.to_basic_string_view())
}

pub unsafe fn list_files_into(
    directory: Ptr<string>,
    suffix: Ptr<string>,
    out: Ptr<vector<string, allocator<string>>>,
) {
    let dir = Ptr::new(opendir(directory.c_str().raw()));
    if dir.is_null() {
        return;
    }
    loop {
        let entry = Ptr::new(readdir(dir.raw()));
        if entry.is_null() {
            break;
        }
        rt::scoped!(string, name = string::with_value(entry.d_name.p().cast(), rt::zeroed!(allocator<i8>)));
        if eq_str(name.p(), c".".p()) || eq_str(name.p(), c"..".p()) {
            continue;
        }
        rt::scoped!(string, path = string::new_copy(directory));
        path.add_assign_i8(b'/' as i8);
        path.add_assign(name.p());
        rt::local!(st, stat);
        if crate::lib::x86_64_linux_gnu::sys::stat::stat(path.c_str().raw(), st.raw()) != 0 {
            continue;
        }
        if (st.st_mode & 0o170000) == 0o040000 {
            list_files_into(path.p(), suffix, out);
        } else if (st.st_mode & 0o170000) == 0o100000 && ends_with(name.p(), suffix) {
            out.push_back_copy_3(path.p());
        }
    }
    closedir(dir.raw());
}

/// Lists regular files below `directory` (recursively, following symlinks)
/// whose names end with `suffix`, sorted by path. If `directory` is itself a
/// matching file, returns just that file.
pub unsafe fn list_files(ret: Ptr<vector<string, allocator<string>>>, directory: Ptr<string>, suffix: Ptr<string>) {
    *ret.m() = vector::new();
    let _files = rt::guard(ret);
    rt::scoped!(string, root = string::new_copy(directory));
    while root.size() > 1 && *root.back_mut() as u8 == b'/' {
        root.pop_back();
    }
    rt::local!(st, stat);
    if crate::lib::x86_64_linux_gnu::sys::stat::stat(root.c_str().raw(), st.raw()) != 0 {
        core::mem::forget(_files);
        return;
    }
    if (st.st_mode & 0o170000) == 0o100000 {
        if ends_with(root.p(), suffix) {
            ret.push_back_copy_3(root.p());
        }
        core::mem::forget(_files);
        return;
    }
    list_files_into(root.p(), suffix, ret);
    sort::<_, Ptr<string>, _, __unwrap_iter_impl<__wrap_iter<Ptr<string>>>>(ret.begin_mut(), ret.end_mut());
    core::mem::forget(_files);
}

/// Last path component.
pub unsafe fn base_name(ret: Ptr<string>, path: Ptr<string>) {
    let slash = path.find_last_of_i8(b'/' as i8, usize::MAX);
    if slash == usize::MAX {
        *ret.m() = string::new_copy(path);
        return;
    }
    path.substr(ret, slash.wrapping_add(1), usize::MAX);
}

/// A data directory of redline (`testdata`, `presets`) found from the location
/// of the binary: next to it (a deployed bundle), or in the source tree
/// (out/<dir>/redline -> ../../experimental/redline/<name>). Empty if neither
/// exists.
pub unsafe fn redline_data_dir(ret: Ptr<string>, name: Ptr<string>) {
    rt::local!(buffer, [i8; 4096]);
    let n = readlink(c"/proc/self/exe".as_ptr(), buffer.raw() as *mut i8, rt::len(buffer) - 1);
    if n <= 0 {
        *ret.m() = string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>));
        return;
    }
    rt::scoped!(string, exe = string::with_value_and_n(buffer.cast(), n as usize, rt::zeroed!(allocator<i8>)));
    let slash = exe.rfind_2(b'/' as i8, usize::MAX);
    if slash == usize::MAX {
        *ret.m() = string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>));
        return;
    }
    {
        let mut t = rt::room!([Ptr<i8>; 2]);
        *t.p().cast::<Ptr<i8>>().m() = c"/".p();
        *t.p().cast::<Ptr<i8>>().add(1).m() = c"/../../experimental/redline/".p();
        let range = initializer_list::<Ptr<i8>>::of(t.p().raw());
        for relative in rt::values(range.begin(), range.end()) {
            exe.substr(ret, 0, slash);
            let _candidate = rt::guard(ret);
            ret.add_assign_2(relative);
            ret.add_assign(name);
            if is_directory(ret) {
                core::mem::forget(_candidate);
                return;
            }
        }
    }
    *ret.m() = string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>));
}
