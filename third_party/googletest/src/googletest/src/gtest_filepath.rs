// Copyright 2008, Google Inc.
// All rights reserved.
//
// Redistribution and use in source and binary forms, with or without
// modification, are permitted provided that the following conditions are
// met:
//
//     * Redistributions of source code must retain the above copyright
// notice, this list of conditions and the following disclaimer.
//     * Redistributions in binary form must reproduce the above
// copyright notice, this list of conditions and the following disclaimer
// in the documentation and/or other materials provided with the
// distribution.
//     * Neither the name of Google Inc. nor the names of its
// contributors may be used to endorse or promote products derived from
// this software without specific prior written permission.
//
// THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
// "AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
// LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
// A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT
// OWNER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
// SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT
// LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE,
// DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY
// THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
// (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
// OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
//
// From third_party/googletest/src/googletest/src/gtest-filepath.cc

use crate::imports::{getcwd, mkdir};
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter, eq_wrap_iter_ptr, eq_wrap_iter_wrap_iter, prev, sub_wrap_iter};
use crate::lib::memory::allocator;
use crate::lib::string::{add_move, add_move_move, add_move_str, add_str_string, basic_string, strrchr_str};
use crate::lib::x86_64_linux_gnu::bits::stat::stat;
use crate::lib::x86_64_linux_gnu::bits::types::struct_timespec::timespec;
use crate::src::copies::lib::string::add_string;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::streamable_to_string;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_port;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_filepath::FilePath;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_port::is_dir;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_string::String;

pub const PATH_SEPARATOR: i8 = b'/' as i8;

pub static CURRENT_DIRECTORY_STRING: rt::Const<[i8; 3]> = rt::Const::new(rt::chars(b"./"));

/// Returns whether the given character is a valid path separator.
pub unsafe fn is_path_separator(c: i8) -> bool { c == PATH_SEPARATOR }

impl FilePath {
    /// Returns the current working directory, or "" if unsuccessful.
    pub unsafe fn get_current_dir(ret: *mut Self) {
        let mut cwd: [i8; 4097] = [0; 4097];
        let result = getcwd(&raw mut cwd as *mut i8, size_of::<[i8; 4097]>());
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(
                t.p(),
                if result.is_null() { rt::EMPTY.as_ptr() } else { &raw mut cwd as *const i8 },
                rt::zeroed!(allocator<i8>),
            );
            Self::construct_with_pathname(ret, t.live());
        }
    }

    /// Returns a copy of the FilePath with the case-insensitive extension removed.
    /// Example: FilePath("dir/file.exe").remove_extension("EXE") returns
    /// FilePath("dir/file"). If a case-insensitive extension is not
    /// found, returns a copy of the original FilePath.
    pub unsafe fn remove_extension(ret: *mut Self, this: *const Self, extension: *const i8) {
        let mut dot_extension = rt::room!(basic_string<i8>);
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c".".as_ptr(), rt::zeroed!(allocator<i8>));
            add_move_str(&raw mut dot_extension, t.live(), extension);
        }
        let _dot_extension = rt::guard(&raw mut dot_extension);
        if String::ends_with_case_insensitive(&raw const (*this).pathname, &raw const dot_extension) {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::substr(
                    t.p(),
                    &raw const (*this).pathname,
                    0,
                    <basic_string<i8>>::length(&raw const (*this).pathname)
                        .wrapping_sub(<basic_string<i8>>::length(&raw const dot_extension)),
                );
                Self::construct_with_pathname(ret, t.live());
            }
            return;
        }
        Self::construct_copy(ret, this);
    }

    /// Returns a pointer to the last occurrence of a valid path separator in
    /// the FilePath. On Windows, for example, both '/' and '\' are valid path
    /// separators. Returns NULL if no path separator was found.
    pub unsafe fn find_last_path_separator(this: *const Self) -> *const i8 {
        let last_sep = strrchr_str(Self::c_str(this), PATH_SEPARATOR as i32);
        last_sep
    }

    /// Returns the length of the path root, including the directory separator at
    /// the end of the prefix. Returns zero by definition if the path is relative.
    /// Examples:
    /// - [Windows] "..\Sibling" => 0
    /// - [Windows] "\Windows" => 1
    /// - [Windows] "C:/Windows\Notepad.exe" => 3
    /// - [Windows] "\\Host\Share\C$/Windows" => 13
    /// - [UNIX] "/bin" => 1
    pub unsafe fn calculate_root_length(this: *const Self) -> usize {
        let path = &raw const (*this).pathname;
        let mut s = <basic_string<i8>>::begin_const(path);
        let end = <basic_string<i8>>::end_const(path);
        if !eq_wrap_iter_wrap_iter::<i8>(s, end) && is_path_separator(*s.deref()) {
            __wrap_iter::<*const i8>::inc(&raw mut s);
        }
        sub_wrap_iter::<i8>(s, <basic_string<i8>>::begin_const(path)) as usize
    }

    /// Returns a copy of the FilePath with the directory part removed.
    /// Example: FilePath("path/to/file").remove_directory_name() returns
    /// FilePath("file"). If there is no directory part ("just_a_file"), it returns
    /// the FilePath unmodified. If there is no file part ("just_a_dir/") it
    /// returns an empty FilePath ("").
    /// On Windows platform, '\' is the path separator, otherwise it is '/'.
    pub unsafe fn remove_directory_name(ret: *mut Self, this: *const Self) {
        let last_sep = Self::find_last_path_separator(this);
        {
            rt::temp!(t, basic_string<i8>);
            if !last_sep.is_null() {
                <basic_string<i8>>::construct_with_s(t.p(), last_sep.add(1), rt::zeroed!(allocator<i8>));
                Self::construct_with_pathname(ret, t.live());
            } else {
                Self::construct_copy(ret, this);
            }
        }
    }

    /// remove_file_name returns the directory path with the filename removed.
    /// Example: FilePath("path/to/file").remove_file_name() returns "path/to/".
    /// If the FilePath is "a_file" or "/a_file", remove_file_name returns
    /// FilePath("./") or, on Windows, FilePath(".\\"). If the filepath does
    /// not have a file, like "just/a/dir/", it returns the FilePath unmodified.
    /// On Windows platform, '\' is the path separator, otherwise it is '/'.
    pub unsafe fn remove_file_name(ret: *mut Self, this: *const Self) {
        let last_sep = Self::find_last_path_separator(this);
        rt::object!(basic_string<i8>, dir = <basic_string<i8>>::construct());
        if !last_sep.is_null() {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s_and_n(
                    t.p(),
                    Self::c_str(this),
                    rt::ptr_diff(last_sep.add(1), Self::c_str(this)) as usize,
                    rt::zeroed!(allocator<i8>),
                );
                <basic_string<i8>>::assign_move(dir, t.live());
            }
        } else {
            <basic_string<i8>>::assign_str_2(dir, CURRENT_DIRECTORY_STRING.p() as *const i8);
        }
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_copy(t.p(), dir);
            Self::construct_with_pathname(ret, t.live());
        }
    }

    // Helper functions for naming files in a directory for xml output.

    /// Given directory = "dir", base_name = "test", number = 0,
    /// extension = "xml", returns "dir/test.xml". If number is greater
    /// than zero (e.g., 12), returns "dir/test_12.xml".
    /// On Windows platform, uses \ as the separator rather than /.
    pub unsafe fn make_file_name(
        ret: *mut Self,
        directory: *const Self,
        base_name: *const Self,
        number: i32,
        extension: *const i8,
    ) {
        rt::object!(basic_string<i8>, file = <basic_string<i8>>::construct());
        if number == 0 {
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                add_move_str(
                    t_2.p(),
                    {
                        add_str_string(t.p(), Self::string(base_name), c".".as_ptr());
                        t.live()
                    },
                    extension,
                );
                <basic_string<i8>>::assign_move(file, t_2.live());
            }
        } else {
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_5, basic_string<i8>);
                rt::temp!(t_4, basic_string<i8>);
                rt::temp!(t_3, basic_string<i8>);
                add_move_str(
                    t_3.p(),
                    {
                        add_move_str(
                            t_4.p(),
                            {
                                add_move_move(
                                    t_5.p(),
                                    {
                                        add_str_string(t.p(), Self::string(base_name), c"_".as_ptr());
                                        t.live()
                                    },
                                    {
                                        streamable_to_string::<i32>(t_2.p(), &raw const number);
                                        t_2.live()
                                    },
                                );
                                t_5.live()
                            },
                            c".".as_ptr(),
                        );
                        t_4.live()
                    },
                    extension,
                );
                <basic_string<i8>>::assign_move(file, t_3.live());
            }
        }
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, Self);
            Self::construct_with_pathname(t_2.p(), {
                <basic_string<i8>>::construct_copy(t.p(), file);
                t.live()
            });
            Self::concat_paths(ret, directory, t_2.live());
        }
    }

    /// Given directory = "dir", relative_path = "test.xml",
    /// returns "dir/test.xml".
    /// On Windows, uses \ as the separator rather than /.
    /// Given directory = "dir", relative_path = "test.xml", returns "dir/test.xml".
    /// On Windows, uses \ as the separator rather than /.
    pub unsafe fn concat_paths(ret: *mut Self, directory: *const Self, relative_path: *const Self) {
        if Self::is_empty(directory) {
            Self::construct_copy(ret, relative_path);
            return;
        }
        rt::object!(dir = Self::remove_trailing_path_separator(directory));
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            add_move(
                t_2.p(),
                {
                    add_string(t.p(), Self::string(dir), PATH_SEPARATOR);
                    t.live()
                },
                Self::string(relative_path),
            );
            Self::construct_with_pathname(ret, t_2.live());
        }
    }

    /// Returns true if FilePath describes something in the file-system,
    /// either a file, directory, or whatever, and that something exists.
    /// Returns true if pathname describes something findable in the file-system,
    /// either a file, directory, or whatever.
    pub unsafe fn file_or_directory_exists(this: *const Self) -> bool {
        let mut file_stat = stat {
            st_dev: 0,
            st_ino: 0,
            st_nlink: 0,
            st_mode: 0,
            st_uid: 0,
            st_gid: 0,
            __pad0: 0,
            st_rdev: 0,
            st_size: 0,
            st_blksize: 0,
            st_blocks: 0,
            st_atim: timespec { tv_sec: 0, tv_nsec: 0 },
            st_mtim: timespec { tv_sec: 0, tv_nsec: 0 },
            st_ctim: timespec { tv_sec: 0, tv_nsec: 0 },
            __glibc_reserved: [0; 3],
        };
        gtest_port::stat(<basic_string<i8>>::c_str(&raw const (*this).pathname), &raw mut file_stat) == 0
    }

    /// Returns true if pathname describes a directory in the file-system
    /// that exists.
    pub unsafe fn directory_exists(this: *const Self) -> bool {
        let path = this;
        let mut file_stat = stat {
            st_dev: 0,
            st_ino: 0,
            st_nlink: 0,
            st_mode: 0,
            st_uid: 0,
            st_gid: 0,
            __pad0: 0,
            st_rdev: 0,
            st_size: 0,
            st_blksize: 0,
            st_blocks: 0,
            st_atim: timespec { tv_sec: 0, tv_nsec: 0 },
            st_mtim: timespec { tv_sec: 0, tv_nsec: 0 },
            st_ctim: timespec { tv_sec: 0, tv_nsec: 0 },
            __glibc_reserved: [0; 3],
        };
        let result = gtest_port::stat(Self::c_str(path), &raw mut file_stat) == 0 && is_dir(&raw const file_stat);
        result
    }

    /// Returns true if pathname describes a root directory. (Windows has one
    /// root directory per disk drive.)
    /// Returns true if pathname describes a root directory. (Windows has one
    /// root directory per disk drive. UNC share roots are also included.)
    pub unsafe fn is_root_directory(this: *const Self) -> bool {
        let root_length = Self::calculate_root_length(this);
        root_length > 0
            && root_length == <basic_string<i8>>::size(&raw const (*this).pathname)
            && is_path_separator(*<basic_string<i8>>::index(&raw const (*this).pathname, root_length - 1))
    }

    /// Returns true if pathname describes an absolute path.
    pub unsafe fn is_absolute_path(this: *const Self) -> bool { Self::calculate_root_length(this) > 0 }

    /// Returns a pathname for a file that does not currently exist. The pathname
    /// will be directory/base_name.extension or
    /// directory/base_name_<number>.extension if directory/base_name.extension
    /// already exists. The number will be incremented until a pathname is found
    /// that does not already exist.
    /// Examples: 'dir/foo_test.xml' or 'dir/foo_test_1.xml'.
    /// There could be a race condition if two or more processes are calling this
    /// function at the same time -- they could both pick the same filename.
    pub unsafe fn generate_unique_file_name(
        ret: *mut Self,
        directory: *const Self,
        base_name: *const Self,
        extension: *const i8,
    ) {
        Self::construct(ret);
        let _full_pathname = rt::guard(ret);
        let mut number: i32 = 0;
        loop {
            {
                rt::temp!(t, Self);
                Self::make_file_name(t.p(), directory, base_name, number, extension);
                Self::set(ret, t.live());
            }
            number = number.wrapping_add(1);
            if !Self::file_or_directory_exists(ret) {
                break;
            }
        }
        core::mem::forget(_full_pathname);
    }

    /// Returns true if FilePath ends with a path separator, which indicates that
    /// it is intended to represent a directory. Returns false otherwise.
    /// This does NOT check that a directory (or file) actually exists.
    pub unsafe fn is_directory(this: *const Self) -> bool {
        !<basic_string<i8>>::empty(&raw const (*this).pathname)
            && is_path_separator(*<basic_string<i8>>::index(
                &raw const (*this).pathname,
                <basic_string<i8>>::length(&raw const (*this).pathname).wrapping_sub(1),
            ))
    }

    /// Creates directories so that path exists. Returns true if successful or if
    /// the directories already exist; returns false if unable to create
    /// directories for any reason. Will also return false if the FilePath does
    /// not represent a directory (that is, it doesn't end with a path separator).
    /// Create directories so that path exists. Returns true if successful or if
    /// the directories already exist; returns false if unable to create directories
    /// for any reason.
    pub unsafe fn create_directories_recursively(this: *const Self) -> bool {
        if !Self::is_directory(this) {
            return false;
        }
        if <basic_string<i8>>::empty(&raw const (*this).pathname) || Self::directory_exists(this) {
            return true;
        }
        rt::local!(parent, Self);
        {
            rt::temp!(t, Self);
            Self::remove_trailing_path_separator(t.p(), this);
            Self::remove_file_name(parent, t.live());
        }
        let _parent = rt::guard(parent);
        Self::create_directories_recursively(parent) && Self::create_folder(this)
    }

    /// Create the directory so that path exists. Returns true if successful or
    /// if the directory already exists; returns false if unable to create the
    /// directory for any reason, including if the parent directory does not
    /// exist. Not named "CreateDirectory" because that's a macro on Windows.
    pub unsafe fn create_folder(this: *const Self) -> bool {
        let result = mkdir(<basic_string<i8>>::c_str(&raw const (*this).pathname), 0o777);
        if result == -1 {
            // An error is OK if the directory exists.
            return Self::directory_exists(this);
        }
        // No error.
        true
    }

    /// If input name has a trailing separator character, removes it and returns
    /// the name, otherwise return the name string unmodified.
    /// On Windows platform, uses \ as the separator, other platforms use /.
    /// If input name has a trailing separator character, remove it and return the
    /// name, otherwise return the name string unmodified.
    /// On Windows platform, uses \ as the separator, other platforms use /.
    pub unsafe fn remove_trailing_path_separator(ret: *mut Self, this: *const Self) {
        {
            rt::temp!(t, basic_string<i8>);
            if Self::is_directory(this) {
                <basic_string<i8>>::substr(
                    t.p(),
                    &raw const (*this).pathname,
                    0,
                    <basic_string<i8>>::length(&raw const (*this).pathname).wrapping_sub(1),
                );
                Self::construct_with_pathname(ret, t.live());
            } else {
                Self::construct_copy(ret, this);
            }
        }
    }

    // Replaces multiple consecutive separators with a single separator.
    // For example, "bar///foo" becomes "bar/foo". Does not eliminate other
    // redundancies that might be in a pathname involving "." or "..".
    //
    // A pathname with multiple consecutive separators may occur either through
    // user error or as a result of some scripts or APIs that generate a pathname
    // with a trailing separator. On other platforms the same API or script
    // may NOT generate a pathname with a trailing "/". Then elsewhere that
    // pathname may have another "/" and pathname components added to it,
    // without checking for the separator already being there.
    // The script language and operating system may allow paths like "foo//bar"
    // but some of the functions in FilePath will not handle that correctly. In
    // particular, remove_trailing_path_separator() only removes one separator, and
    // it is called in create_directories_recursively() assuming that it will change
    // a pathname from directory syntax (trailing separator) to filename syntax.
    //
    // On Windows this method also replaces the alternate path separator '/' with
    // the primary path separator '\\', so that for example "bar\\/\\foo" becomes
    // "bar\\foo".

    /// Removes any redundant separators that might be in the pathname.
    /// For example, "bar///foo" becomes "bar/foo". Does not eliminate other
    /// redundancies that might be in a pathname involving "." or "..".
    /// Note that "\\Host\Share" does not contain a redundancy on Windows!
    pub unsafe fn normalize(this: *mut Self) {
        let mut out = <basic_string<i8>>::begin(&raw mut (*this).pathname);
        let mut i = <basic_string<i8>>::cbegin(&raw const (*this).pathname);
        while !eq_wrap_iter_ptr::<i8>(i, <basic_string<i8>>::end(&raw mut (*this).pathname)) {
            let character = *i.deref();
            if !is_path_separator(character) {
                *__wrap_iter::<*mut i8>::post_inc(&raw mut out, 0).deref() = character;
            } else if eq_wrap_iter::<i8>(out, <basic_string<i8>>::begin(&raw mut (*this).pathname))
                || *prev::<__wrap_iter<*mut i8>>(out).deref() != PATH_SEPARATOR
            {
                *__wrap_iter::<*mut i8>::post_inc(&raw mut out, 0).deref() = PATH_SEPARATOR;
            }
            __wrap_iter::<*const i8>::inc(&raw mut i);
        }
        <basic_string<i8>>::erase_with_last(
            &raw mut (*this).pathname,
            __wrap_iter::<*const i8>::from_ptr(out),
            __wrap_iter::<*const i8>::from_ptr(<basic_string<i8>>::end(&raw mut (*this).pathname)),
        );
    }
}
