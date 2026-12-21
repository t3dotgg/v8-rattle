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
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter, eq_wrap_iter_ptr, prev, sub_wrap_iter};
use crate::lib::memory::allocator;
use crate::lib::string::{add_string, add_string_copy, add_string_string, add_string_string_copy, string, strrchr_str};
use crate::lib::x86_64_linux_gnu::bits::stat::stat;
use crate::lib::x86_64_linux_gnu::bits::types::struct_timespec::timespec;
use crate::src::copies::lib::string::add_copy;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::streamable_to_string;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_port;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_filepath::FilePath;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_port::is_dir;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_string::String;
use rt::{Place as _, Ptr, Text as _};

pub const PATH_SEPARATOR: i8 = b'/' as i8;

pub static CURRENT_DIRECTORY_STRING: rt::Const<[i8; 3]> = rt::Const::new(rt::chars(b"./"));

/// Returns whether the given character is a valid path separator.
pub unsafe fn is_path_separator(c: i8) -> bool { c == PATH_SEPARATOR }

impl FilePath {
    /// Returns the current working directory, or "" if unsuccessful.
    pub unsafe fn get_current_dir(ret: Ptr<Self>) {
        let mut cwd: [i8; 4097] = [0; 4097];
        let result = Ptr::new(getcwd(cwd.p().raw() as *mut i8, rt::len(cwd.p())));
        ret.construct(Ptr::to(
            &mut rt::scoped(string::with_value(
                if result.is_null() { Ptr::new(rt::EMPTY.as_ptr()) } else { cwd.p().cast() },
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
    }

    /// Returns a copy of the FilePath with the case-insensitive extension removed.
    /// Example: FilePath("dir/file.exe").remove_extension("EXE") returns
    /// FilePath("dir/file"). If a case-insensitive extension is not
    /// found, returns a copy of the original FilePath.
    pub unsafe fn remove_extension(&self, ret: Ptr<Self>, extension: Ptr<i8>) {
        rt::object!(string, mut dot_extension = add_string(Ptr::to(&mut rt::scoped(string::with_value(c".".p(), rt::zeroed!(allocator<i8>))).0), extension));
        if String::ends_with_case_insensitive(self.pathname.p(), dot_extension.p()) {
            {
                rt::object!(
                    string,
                    t = self.pathname.substr(0, self.pathname.length().wrapping_sub(dot_extension.length()))
                );
                ret.construct(t);
            }
            return;
        }
        *ret.m() = Self::new_copy(self.p());
    }

    /// Returns a pointer to the last occurrence of a valid path separator in
    /// the FilePath. On Windows, for example, both '/' and '\' are valid path
    /// separators. Returns NULL if no path separator was found.
    pub unsafe fn find_last_path_separator(&self) -> Ptr<i8> {
        let last_sep = strrchr_str(self.c_str(), PATH_SEPARATOR as i32);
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
    pub unsafe fn calculate_root_length(&self) -> usize {
        let path = self.pathname.p();
        let s = path.begin();
        let end = path.end();
        if !eq_wrap_iter(s, end) && is_path_separator(*s.deref()) {
            s.inc();
        }
        sub_wrap_iter(s, path.begin()) as usize
    }

    /// Returns a copy of the FilePath with the directory part removed.
    /// Example: FilePath("path/to/file").remove_directory_name() returns
    /// FilePath("file"). If there is no directory part ("just_a_file"), it returns
    /// the FilePath unmodified. If there is no file part ("just_a_dir/") it
    /// returns an empty FilePath ("").
    /// On Windows platform, '\' is the path separator, otherwise it is '/'.
    pub unsafe fn remove_directory_name(&self, ret: Ptr<Self>) {
        let last_sep = self.find_last_path_separator();
        if !last_sep.is_null() {
            ret.construct(Ptr::to(&mut rt::scoped(string::with_value(last_sep.add(1), rt::zeroed!(allocator<i8>))).0));
        } else {
            *ret.m() = Self::new_copy(self.p());
        }
    }

    /// remove_file_name returns the directory path with the filename removed.
    /// Example: FilePath("path/to/file").remove_file_name() returns "path/to/".
    /// If the FilePath is "a_file" or "/a_file", remove_file_name returns
    /// FilePath("./") or, on Windows, FilePath(".\\"). If the filepath does
    /// not have a file, like "just/a/dir/", it returns the FilePath unmodified.
    /// On Windows platform, '\' is the path separator, otherwise it is '/'.
    pub unsafe fn remove_file_name(&self, ret: Ptr<Self>) {
        let last_sep = self.find_last_path_separator();
        rt::scoped!(string, dir = string::new());
        if !last_sep.is_null() {
            dir.assign_move(Ptr::to(
                &mut rt::scoped(string::with_value_and_n(
                    self.c_str(),
                    rt::ptr_diff(last_sep.add(1), self.c_str()) as usize,
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            ));
        } else {
            dir.assign_str_2(CURRENT_DIRECTORY_STRING.p().cast());
        }
        ret.construct(Ptr::to(&mut rt::scoped(string::new_copy(dir.p())).0));
    }

    // Helper functions for naming files in a directory for xml output.

    /// Given directory = "dir", base_name = "test", number = 0,
    /// extension = "xml", returns "dir/test.xml". If number is greater
    /// than zero (e.g., 12), returns "dir/test_12.xml".
    /// On Windows platform, uses \ as the separator rather than /.
    pub unsafe fn make_file_name(
        ret: Ptr<Self>,
        directory: Ptr<Self>,
        base_name: Ptr<Self>,
        number: i32,
        extension: Ptr<i8>,
    ) {
        rt::scoped!(string, file = string::new());
        if number == 0 {
            rt::object!(string, t = add_string_copy(base_name.string(), c".".p()));
            rt::object!(string, t_2 = add_string(t, extension));
            file.assign_move(t_2);
        } else {
            rt::object!(string, t = add_string_copy(base_name.string(), c"_".p()));
            rt::object!(string, t_2 = streamable_to_string::<i32, i32>(number.p()));
            rt::object!(string, t_5 = add_string_string(t, t_2));
            rt::object!(string, t_4 = add_string(t_5, c".".p()));
            rt::object!(string, t_3 = add_string(t_4, extension));
            file.assign_move(t_3);
        }
        rt::scoped!(string, t = string::new_copy(file.p()));
        rt::object!(t_2 = Self::construct(t.p()));
        Self::concat_paths(ret, directory, t_2);
    }

    /// Given directory = "dir", relative_path = "test.xml",
    /// returns "dir/test.xml".
    /// On Windows, uses \ as the separator rather than /.
    /// Given directory = "dir", relative_path = "test.xml", returns "dir/test.xml".
    /// On Windows, uses \ as the separator rather than /.
    pub unsafe fn concat_paths(ret: Ptr<Self>, directory: Ptr<Self>, relative_path: Ptr<Self>) {
        if directory.is_empty() {
            *ret.m() = Self::new_copy(relative_path);
            return;
        }
        rt::object!(Self, dir = directory.remove_trailing_path_separator());
        rt::object!(string, t = add_copy(dir.string(), PATH_SEPARATOR));
        rt::object!(string, t_2 = add_string_string_copy(t, relative_path.string()));
        ret.construct(t_2);
    }

    /// Returns true if FilePath describes something in the file-system,
    /// either a file, directory, or whatever, and that something exists.
    /// Returns true if pathname describes something findable in the file-system,
    /// either a file, directory, or whatever.
    pub unsafe fn file_or_directory_exists(&self) -> bool {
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
        gtest_port::stat(self.pathname.c_str(), file_stat.p()) == 0
    }

    /// Returns true if pathname describes a directory in the file-system
    /// that exists.
    pub unsafe fn directory_exists(&self) -> bool {
        let path = self.p();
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
        let result = gtest_port::stat(path.c_str(), file_stat.p()) == 0 && is_dir(file_stat.p());
        result
    }

    /// Returns true if pathname describes a root directory. (Windows has one
    /// root directory per disk drive.)
    /// Returns true if pathname describes a root directory. (Windows has one
    /// root directory per disk drive. UNC share roots are also included.)
    pub unsafe fn is_root_directory(&self) -> bool {
        let root_length = self.calculate_root_length();
        root_length > 0
            && root_length == self.pathname.size()
            && is_path_separator(*self.pathname.index(root_length - 1))
    }

    /// Returns true if pathname describes an absolute path.
    pub unsafe fn is_absolute_path(&self) -> bool { self.calculate_root_length() > 0 }

    /// Returns a pathname for a file that does not currently exist. The pathname
    /// will be directory/base_name.extension or
    /// directory/base_name_<number>.extension if directory/base_name.extension
    /// already exists. The number will be incremented until a pathname is found
    /// that does not already exist.
    /// Examples: 'dir/foo_test.xml' or 'dir/foo_test_1.xml'.
    /// There could be a race condition if two or more processes are calling this
    /// function at the same time -- they could both pick the same filename.
    pub unsafe fn generate_unique_file_name(
        ret: Ptr<Self>,
        directory: Ptr<Self>,
        base_name: Ptr<Self>,
        extension: Ptr<i8>,
    ) {
        *ret.m() = Self::new();
        let _full_pathname = rt::guard(ret);
        let mut number: i32 = 0;
        loop {
            {
                rt::object!(t = Self::make_file_name(directory, base_name, number, extension));
                ret.set(t);
            }
            number = number.wrapping_add(1);
            if !ret.file_or_directory_exists() {
                break;
            }
        }
        core::mem::forget(_full_pathname);
    }

    /// Returns true if FilePath ends with a path separator, which indicates that
    /// it is intended to represent a directory. Returns false otherwise.
    /// This does NOT check that a directory (or file) actually exists.
    pub unsafe fn is_directory(&self) -> bool {
        !self.pathname.empty() && is_path_separator(*self.pathname.index(self.pathname.length().wrapping_sub(1)))
    }

    /// Creates directories so that path exists. Returns true if successful or if
    /// the directories already exist; returns false if unable to create
    /// directories for any reason. Will also return false if the FilePath does
    /// not represent a directory (that is, it doesn't end with a path separator).
    /// Create directories so that path exists. Returns true if successful or if
    /// the directories already exist; returns false if unable to create directories
    /// for any reason.
    pub unsafe fn create_directories_recursively(&self) -> bool {
        if !self.is_directory() {
            return false;
        }
        if self.pathname.empty() || self.directory_exists() {
            return true;
        }
        rt::local!(parent, Self);
        {
            rt::object!(Self, t = self.remove_trailing_path_separator());
            t.remove_file_name(parent);
        }
        let _parent = rt::guard(parent);
        parent.create_directories_recursively() && self.create_folder()
    }

    /// Create the directory so that path exists. Returns true if successful or
    /// if the directory already exists; returns false if unable to create the
    /// directory for any reason, including if the parent directory does not
    /// exist. Not named "CreateDirectory" because that's a macro on Windows.
    pub unsafe fn create_folder(&self) -> bool {
        let result = mkdir(self.pathname.c_str().raw(), 0o777);
        if result == -1 {
            // An error is OK if the directory exists.
            return self.directory_exists();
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
    pub unsafe fn remove_trailing_path_separator(&self, ret: Ptr<Self>) {
        if self.is_directory() {
            rt::object!(string, t = self.pathname.substr(0, self.pathname.length().wrapping_sub(1)));
            ret.construct(t);
        } else {
            *ret.m() = Self::new_copy(self.p());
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
    pub unsafe fn normalize(&self) {
        let out = self.pathname.begin_mut();
        let i = self.pathname.cbegin();
        while !eq_wrap_iter_ptr(i, self.pathname.end_mut()) {
            let character = *i.deref();
            if !is_path_separator(character) {
                *out.post_inc(0).deref().m() = character;
            } else if eq_wrap_iter(out, self.pathname.begin_mut()) || *prev(out).deref() != PATH_SEPARATOR {
                *out.post_inc(0).deref().m() = PATH_SEPARATOR;
            }
            i.inc();
        }
        self.pathname.erase_with_last(__wrap_iter::from_ptr(out), __wrap_iter::from_ptr(self.pathname.end_mut()));
    }
}
