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

use crate::lib::__memory::allocator::allocator;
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
    pub pathname_: basic_string<i8>,
}

impl rt::Destroy for FilePath {
    #[inline(always)]
    unsafe fn destroy(this: *mut FilePath) { FilePath::dtor(this) }
}

impl FilePath {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).pathname_); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        <basic_string<i8>>::ctor_0(&raw mut (*this).pathname_, rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
    }

    #[inline]
    pub unsafe fn ctor_FilePath_ref(this: *mut Self, rhs: *const Self) {
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).pathname_, &raw const (*rhs).pathname_);
    }

    #[inline]
    pub unsafe fn ctor_string(this: *mut Self, pathname: *mut basic_string<i8>) {
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).pathname_, pathname);
        Self::Normalize(this);
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, rhs: *mut Self) -> *mut Self {
        <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*this).pathname_, &raw mut (*rhs).pathname_);
        this
    }

    #[inline]
    pub unsafe fn Set(this: *mut Self, rhs: *const Self) {
        <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(&raw mut (*this).pathname_, &raw const (*rhs).pathname_);
    }

    #[inline]
    pub unsafe fn string(this: *const Self) -> *const basic_string<i8> { &raw const (*this).pathname_ }

    #[inline]
    pub unsafe fn c_str(this: *const Self) -> *const i8 {
        <basic_string<i8>>::__Cr_c_str_const_e0295(&raw const (*this).pathname_)
    }

    /// Returns true if and only if the path is "".
    #[inline]
    pub unsafe fn IsEmpty(this: *const Self) -> bool {
        <basic_string<i8>>::__Cr_empty_const_672c8(&raw const (*this).pathname_)
    }
}
