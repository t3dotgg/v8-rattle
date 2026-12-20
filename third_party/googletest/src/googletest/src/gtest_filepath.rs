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
use crate::lib::__iterator::wrap_iter::{
    __Cr_op_eq_T_T_1f82b, __Cr_op_eq_T_T_bc68b, __Cr_op_sub_T_T_218_d2053, __wrap_iter, op_eq_194,
};
use crate::lib::__memory::allocator::allocator;
use crate::lib::string::{
    basic_string, op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734, strrchr_i8_ptr_i32_beb3e,
};
use crate::lib::x86_64_linux_gnu::bits::stat::stat;
use crate::lib::x86_64_linux_gnu::bits::types::struct_timespec::timespec;
use crate::src::copies::lib::string::op_add_i8_char_traits_i8_allocator_i8;
use crate::test_::common::copies::lib::__iterator::prev::prev___wrap_iter_i8_ptr_0;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::StreamableToString_i32;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_filepath::FilePath;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_port::{IsDir, Stat};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_string::String_;

pub const kPathSeparator: i8 = b'/' as i8;

pub static kCurrentDirectoryString: rt::Const<[i8; 3]> = rt::Const::new(rt::chars(b"./"));

/// Returns whether the given character is a valid path separator.
pub unsafe fn IsPathSeparator(c: i8) -> bool { c == kPathSeparator }

impl FilePath {
    /// Returns the current working directory, or "" if unsuccessful.
    pub unsafe fn GetCurrentDir(ret: *mut Self) {
        let mut cwd: [i8; 4097] = {
            let mut v_1: [i8; 4097] = [0; 4097];
            v_1[0] = 0;
            v_1
        };
        let result = getcwd(&raw mut cwd as *mut i8, size_of::<[i8; 4097]>());
        {
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::ctor_0(
                t_2.p(),
                if result.is_null() { rt::EMPTY.as_ptr() } else { &raw mut cwd as *const i8 },
                rt::zeroed!(allocator<i8>),
            );
            Self::ctor_string(ret, t_2.live());
        }
    }

    /// Returns a copy of the FilePath with the case-insensitive extension removed.
    /// Example: FilePath("dir/file.exe").RemoveExtension("EXE") returns
    /// FilePath("dir/file"). If a case-insensitive extension is not
    /// found, returns a copy of the original FilePath.
    pub unsafe fn RemoveExtension(ret: *mut Self, this: *const Self, extension: *const i8) {
        let mut dot_extension = rt::room!(basic_string<i8>);
        {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), c".".as_ptr(), rt::zeroed!(allocator<i8>));
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(&raw mut dot_extension, t_1.live(), extension);
        }
        let _dot_extension = rt::guard(&raw mut dot_extension);
        if String_::EndsWithCaseInsensitive(&raw const (*this).pathname_, &raw const dot_extension) {
            {
                rt::temp!(t_2, basic_string<i8>);
                <basic_string<i8>>::__Cr_substr_usize_usize_const_bd081(
                    t_2.p(),
                    &raw const (*this).pathname_,
                    0,
                    <basic_string<i8>>::__Cr_length_const_f9999(&raw const (*this).pathname_)
                        .wrapping_sub(<basic_string<i8>>::__Cr_length_const_f9999(&raw const dot_extension)),
                );
                Self::ctor_string(ret, t_2.live());
            }
            return;
        }
        Self::ctor_FilePath_ref(ret, this);
    }

    /// Returns a pointer to the last occurrence of a valid path separator in
    /// the FilePath. On Windows, for example, both '/' and '\' are valid path
    /// separators. Returns NULL if no path separator was found.
    pub unsafe fn FindLastPathSeparator(this: *const Self) -> *const i8 {
        let last_sep = strrchr_i8_ptr_i32_beb3e(Self::c_str(this), kPathSeparator as i32);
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
    pub unsafe fn CalculateRootLength(this: *const Self) -> usize {
        let path = &raw const (*this).pathname_;
        let mut s = <basic_string<i8>>::__Cr_begin_const_a7072(path);
        let end = <basic_string<i8>>::__Cr_end_const_83253(path);
        if !__Cr_op_eq_T_T_1f82b::<i8>(s, end) && IsPathSeparator(*s.op_deref()) {
            __wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut s);
        }
        __Cr_op_sub_T_T_218_d2053::<i8>(s, <basic_string<i8>>::__Cr_begin_const_a7072(path)) as usize
    }

    /// Returns a copy of the FilePath with the directory part removed.
    /// Example: FilePath("path/to/file").RemoveDirectoryName() returns
    /// FilePath("file"). If there is no directory part ("just_a_file"), it returns
    /// the FilePath unmodified. If there is no file part ("just_a_dir/") it
    /// returns an empty FilePath ("").
    /// On Windows platform, '\' is the path separator, otherwise it is '/'.
    pub unsafe fn RemoveDirectoryName(ret: *mut Self, this: *const Self) {
        let last_sep = Self::FindLastPathSeparator(this);
        {
            rt::temp!(t_1, basic_string<i8>);
            if !last_sep.is_null() {
                <basic_string<i8>>::ctor_0(t_1.p(), last_sep.add(1), rt::zeroed!(allocator<i8>));
                Self::ctor_string(ret, t_1.live());
            } else {
                Self::ctor_FilePath_ref(ret, this);
            }
        }
    }

    /// RemoveFileName returns the directory path with the filename removed.
    /// Example: FilePath("path/to/file").RemoveFileName() returns "path/to/".
    /// If the FilePath is "a_file" or "/a_file", RemoveFileName returns
    /// FilePath("./") or, on Windows, FilePath(".\\"). If the filepath does
    /// not have a file, like "just/a/dir/", it returns the FilePath unmodified.
    /// On Windows platform, '\' is the path separator, otherwise it is '/'.
    pub unsafe fn RemoveFileName(ret: *mut Self, this: *const Self) {
        let last_sep = Self::FindLastPathSeparator(this);
        rt::local!(dir, basic_string<i8>);
        <basic_string<i8>>::ctor(dir);
        let _dir = rt::guard(dir);
        if !last_sep.is_null() {
            {
                rt::temp!(t_1, basic_string<i8>);
                <basic_string<i8>>::ctor_i8_ptr(
                    t_1.p(),
                    Self::c_str(this),
                    rt::ptr_diff(last_sep.add(1), Self::c_str(this)) as usize,
                    rt::zeroed!(allocator<i8>),
                );
                <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(dir, t_1.live());
            }
        } else {
            <basic_string<i8>>::op_assign_i8_ptr(dir, kCurrentDirectoryString.p() as *const i8);
        }
        {
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::__Cr_ctor_string_ref_366d5(t_2.p(), dir);
            Self::ctor_string(ret, t_2.live());
        }
    }

    // Helper functions for naming files in a directory for xml output.

    /// Given directory = "dir", base_name = "test", number = 0,
    /// extension = "xml", returns "dir/test.xml". If number is greater
    /// than zero (e.g., 12), returns "dir/test_12.xml".
    /// On Windows platform, uses \ as the separator rather than /.
    pub unsafe fn MakeFileName(
        ret: *mut Self,
        directory: *const Self,
        base_name: *const Self,
        number: i32,
        extension: *const i8,
    ) {
        rt::local!(file, basic_string<i8>);
        <basic_string<i8>>::ctor(file);
        let _file = rt::guard(file);
        if number == 0 {
            {
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_1, basic_string<i8>);
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                    t_1.p(),
                    {
                        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
                            t_2.p(),
                            Self::string(base_name),
                            c".".as_ptr(),
                        );
                        t_2.live()
                    },
                    extension,
                );
                <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(file, t_1.live());
            }
        } else {
            {
                rt::temp!(t_6, basic_string<i8>);
                rt::temp!(t_7, basic_string<i8>);
                rt::temp!(t_5, basic_string<i8>);
                rt::temp!(t_4, basic_string<i8>);
                rt::temp!(t_3, basic_string<i8>);
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                    t_3.p(),
                    {
                        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                            t_4.p(),
                            {
                                op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                                    t_5.p(),
                                    {
                                        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
                                            t_6.p(),
                                            Self::string(base_name),
                                            c"_".as_ptr(),
                                        );
                                        t_6.live()
                                    },
                                    {
                                        StreamableToString_i32(t_7.p(), &raw const number);
                                        t_7.live()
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
                <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(file, t_3.live());
            }
        }
        {
            rt::temp!(t_9, basic_string<i8>);
            rt::temp!(t_8, Self);
            Self::ctor_string(t_8.p(), {
                <basic_string<i8>>::__Cr_ctor_string_ref_366d5(t_9.p(), file);
                t_9.live()
            });
            Self::ConcatPaths(ret, directory, t_8.live());
        }
    }

    /// Given directory = "dir", relative_path = "test.xml",
    /// returns "dir/test.xml".
    /// On Windows, uses \ as the separator rather than /.
    /// Given directory = "dir", relative_path = "test.xml", returns "dir/test.xml".
    /// On Windows, uses \ as the separator rather than /.
    pub unsafe fn ConcatPaths(ret: *mut Self, directory: *const Self, relative_path: *const Self) {
        if Self::IsEmpty(directory) {
            Self::ctor_FilePath_ref(ret, relative_path);
            return;
        }
        rt::local!(dir, Self);
        Self::RemoveTrailingPathSeparator(dir, directory);
        let _dir = rt::guard(dir);
        {
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_1, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                t_1.p(),
                {
                    op_add_i8_char_traits_i8_allocator_i8(t_2.p(), Self::string(dir), kPathSeparator);
                    t_2.live()
                },
                Self::string(relative_path),
            );
            Self::ctor_string(ret, t_1.live());
        }
    }

    /// Returns true if FilePath describes something in the file-system,
    /// either a file, directory, or whatever, and that something exists.
    /// Returns true if pathname describes something findable in the file-system,
    /// either a file, directory, or whatever.
    pub unsafe fn FileOrDirectoryExists(this: *const Self) -> bool {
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
        Stat(<basic_string<i8>>::__Cr_c_str_const_e0295(&raw const (*this).pathname_), &raw mut file_stat) == 0
    }

    /// Returns true if pathname describes a directory in the file-system
    /// that exists.
    pub unsafe fn DirectoryExists(this: *const Self) -> bool {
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
        let result = Stat(Self::c_str(path), &raw mut file_stat) == 0 && IsDir(&raw const file_stat);
        result
    }

    /// Returns true if pathname describes a root directory. (Windows has one
    /// root directory per disk drive.)
    /// Returns true if pathname describes a root directory. (Windows has one
    /// root directory per disk drive. UNC share roots are also included.)
    pub unsafe fn IsRootDirectory(this: *const Self) -> bool {
        let root_length = Self::CalculateRootLength(this);
        root_length > 0
            && root_length == <basic_string<i8>>::__Cr_size_const_a6eef(&raw const (*this).pathname_)
            && IsPathSeparator(*<basic_string<i8>>::__Cr_op_index_usize_const_95e27(
                &raw const (*this).pathname_,
                root_length.wrapping_sub(1),
            ))
    }

    /// Returns true if pathname describes an absolute path.
    pub unsafe fn IsAbsolutePath(this: *const Self) -> bool { Self::CalculateRootLength(this) > 0 }

    /// Returns a pathname for a file that does not currently exist. The pathname
    /// will be directory/base_name.extension or
    /// directory/base_name_<number>.extension if directory/base_name.extension
    /// already exists. The number will be incremented until a pathname is found
    /// that does not already exist.
    /// Examples: 'dir/foo_test.xml' or 'dir/foo_test_1.xml'.
    /// There could be a race condition if two or more processes are calling this
    /// function at the same time -- they could both pick the same filename.
    pub unsafe fn GenerateUniqueFileName(
        ret: *mut Self,
        directory: *const Self,
        base_name: *const Self,
        extension: *const i8,
    ) {
        Self::ctor(ret);
        let _full_pathname = rt::guard(ret);
        let mut number: i32 = 0;
        loop {
            {
                rt::temp!(t_1, Self);
                Self::MakeFileName(t_1.p(), directory, base_name, number, extension);
                Self::Set(ret, t_1.live());
            }
            number = number.wrapping_add(1);
            if !Self::FileOrDirectoryExists(ret) {
                break;
            }
        }
        core::mem::forget(_full_pathname);
    }

    /// Returns true if FilePath ends with a path separator, which indicates that
    /// it is intended to represent a directory. Returns false otherwise.
    /// This does NOT check that a directory (or file) actually exists.
    pub unsafe fn IsDirectory(this: *const Self) -> bool {
        !<basic_string<i8>>::__Cr_empty_const_672c8(&raw const (*this).pathname_)
            && IsPathSeparator(*<basic_string<i8>>::__Cr_op_index_usize_const_95e27(
                &raw const (*this).pathname_,
                <basic_string<i8>>::__Cr_length_const_f9999(&raw const (*this).pathname_).wrapping_sub(1),
            ))
    }

    /// Creates directories so that path exists. Returns true if successful or if
    /// the directories already exist; returns false if unable to create
    /// directories for any reason. Will also return false if the FilePath does
    /// not represent a directory (that is, it doesn't end with a path separator).
    /// Create directories so that path exists. Returns true if successful or if
    /// the directories already exist; returns false if unable to create directories
    /// for any reason.
    pub unsafe fn CreateDirectoriesRecursively(this: *const Self) -> bool {
        if !Self::IsDirectory(this) {
            return false;
        }
        if <basic_string<i8>>::__Cr_empty_const_672c8(&raw const (*this).pathname_) || Self::DirectoryExists(this) {
            return true;
        }
        rt::local!(parent, Self);
        {
            rt::temp!(t_1, Self);
            Self::RemoveTrailingPathSeparator(t_1.p(), this);
            Self::RemoveFileName(parent, t_1.live());
        }
        let _parent = rt::guard(parent);
        Self::CreateDirectoriesRecursively(parent) && Self::CreateFolder(this)
    }

    /// Create the directory so that path exists. Returns true if successful or
    /// if the directory already exists; returns false if unable to create the
    /// directory for any reason, including if the parent directory does not
    /// exist. Not named "CreateDirectory" because that's a macro on Windows.
    pub unsafe fn CreateFolder(this: *const Self) -> bool {
        let result = mkdir(<basic_string<i8>>::__Cr_c_str_const_e0295(&raw const (*this).pathname_), 0o777);
        if result == -1 {
            // An error is OK if the directory exists.
            return Self::DirectoryExists(this);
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
    pub unsafe fn RemoveTrailingPathSeparator(ret: *mut Self, this: *const Self) {
        {
            rt::temp!(t_1, basic_string<i8>);
            if Self::IsDirectory(this) {
                <basic_string<i8>>::__Cr_substr_usize_usize_const_bd081(
                    t_1.p(),
                    &raw const (*this).pathname_,
                    0,
                    <basic_string<i8>>::__Cr_length_const_f9999(&raw const (*this).pathname_).wrapping_sub(1),
                );
                Self::ctor_string(ret, t_1.live());
            } else {
                Self::ctor_FilePath_ref(ret, this);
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
    // particular, RemoveTrailingPathSeparator() only removes one separator, and
    // it is called in CreateDirectoriesRecursively() assuming that it will change
    // a pathname from directory syntax (trailing separator) to filename syntax.
    //
    // On Windows this method also replaces the alternate path separator '/' with
    // the primary path separator '\\', so that for example "bar\\/\\foo" becomes
    // "bar\\foo".

    /// Removes any redundant separators that might be in the pathname.
    /// For example, "bar///foo" becomes "bar/foo". Does not eliminate other
    /// redundancies that might be in a pathname involving "." or "..".
    /// Note that "\\Host\Share" does not contain a redundancy on Windows!
    pub unsafe fn Normalize(this: *mut Self) {
        let mut out = <basic_string<i8>>::__Cr_begin_97e26(&raw mut (*this).pathname_);
        let mut i = <basic_string<i8>>::cbegin(&raw const (*this).pathname_);
        while !op_eq_194::<i8>(i, <basic_string<i8>>::end(&raw mut (*this).pathname_)) {
            let character = *i.op_deref();
            if !IsPathSeparator(character) {
                *__wrap_iter::<*mut i8>::__Cr_op_post_inc_i32_623ed(&raw mut out, 0).op_deref() = character;
            } else if __Cr_op_eq_T_T_bc68b::<i8>(out, <basic_string<i8>>::__Cr_begin_97e26(&raw mut (*this).pathname_))
                || *prev___wrap_iter_i8_ptr_0(out).op_deref() != kPathSeparator
            {
                *__wrap_iter::<*mut i8>::__Cr_op_post_inc_i32_623ed(&raw mut out, 0).op_deref() = kPathSeparator;
            }
            __wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut i);
        }
        <basic_string<i8>>::erase___wrap_iter_const_i8_ptr(
            &raw mut (*this).pathname_,
            __wrap_iter::<*const i8>::new_T_56(out),
            __wrap_iter::<*const i8>::new_T_56(<basic_string<i8>>::end(&raw mut (*this).pathname_)),
        );
    }
}
