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
// From third_party/googletest/src/googletest/include/gtest/internal/gtest-filepath.h

use crate::lib::memory::allocator;
use crate::lib::string::basic_string;

// FilePath - a class for file and directory pathname manipulation which
// handles platform-specific conventions (like the pathname separator).
// Used for helper functions for naming files in a directory for xml output.
// Except for Set methods, all methods are const or static, which provides an
// "immutable value object" -- useful for peace of mind.
// A FilePath with a value ending in a path separator ("like/this/") represents
// a directory, otherwise it is assumed to represent a file. In either case,
// it may or may not represent an actual file or directory in the file system.
// Names are NOT checked for syntax correctness -- no checking for illegal
// characters, malformed paths, etc.

/// class FilePath
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FilePath {
    pub pathname: basic_string<i8>,
}

impl FilePath {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { <basic_string<i8>>::destroy(&raw mut (*this).pathname); }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <basic_string<i8>>::construct_with_s(&raw mut (*this).pathname, rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, rhs: *const Self) {
        <basic_string<i8>>::construct_copy(&raw mut (*this).pathname, &raw const (*rhs).pathname);
    }

    #[inline]
    pub unsafe fn construct_with_pathname(this: *mut Self, pathname: *mut basic_string<i8>) {
        <basic_string<i8>>::construct_move(&raw mut (*this).pathname, pathname);
        Self::normalize(this);
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, rhs: *mut Self) -> *mut Self {
        <basic_string<i8>>::assign_move(&raw mut (*this).pathname, &raw mut (*rhs).pathname);
        this
    }

    #[inline]
    pub unsafe fn set(this: *mut Self, rhs: *const Self) {
        <basic_string<i8>>::assign_str_str_2(&raw mut (*this).pathname, &raw const (*rhs).pathname);
    }

    #[inline]
    pub unsafe fn string(this: *const Self) -> *const basic_string<i8> { &raw const (*this).pathname }

    #[inline]
    pub unsafe fn c_str(this: *const Self) -> *const i8 { <basic_string<i8>>::c_str(&raw const (*this).pathname) }

    /// Returns true if and only if the path is "".
    #[inline]
    pub unsafe fn is_empty(this: *const Self) -> bool { <basic_string<i8>>::empty(&raw const (*this).pathname) }
}

impl rt::Destroy for FilePath {
    #[inline(always)]
    unsafe fn destroy(this: *mut FilePath) { FilePath::destroy(this) }
}
