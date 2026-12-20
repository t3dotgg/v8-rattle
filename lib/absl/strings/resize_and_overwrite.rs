// Copyright 2025 The Abseil Authors
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//     https://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// -----------------------------------------------------------------------------
// File: resize_and_overwrite.h
// -----------------------------------------------------------------------------
//
// This file contains a polyfill for C++23's
// std::basic_string<CharT,Traits,Allocator>::resize_and_overwrite
//
// The polyfill takes the form of a free function:
//
// From third_party/abseil-cpp/absl/strings/resize_and_overwrite.h

use crate::imports::throw_std_length_error;
use crate::lib::absl::base::internal::hardening::{hardening_assert, hardening_assert_le_usize};
use crate::lib::string::string;
use crate::test_::unittests::copies::lib::absl::base::internal::hardening::hardening_assert_ge;

/// A less-efficient fallback implementation that uses resize().
pub unsafe fn string_resize_and_overwrite_fallback(
    str_: *mut string,
    n: usize,
    op: impl Fn(*mut i8, usize) -> usize + Copy,
) {
    if n > string::max_size(str_) {
        throw_std_length_error(c"absl::StringResizeAndOverwrite".as_ptr());
    }
    string::resize(str_, n);
    let new_size: usize = op(string::data_mut_i8(str_), n);
    hardening_assert_ge(new_size, 0);
    hardening_assert_le_usize(new_size, n);
    hardening_assert(*string::data_mut_i8(str_).add(n) == 0);
    string::erase_usize(str_, new_size, usize::MAX);
}

pub unsafe fn string_resize_and_overwrite_impl(
    str_: *mut string,
    n: usize,
    op: impl Fn(*mut i8, usize) -> usize + Copy,
) {
    string_resize_and_overwrite_fallback(str_, n, op);
}

/// Resizes `str` to contain at most `n` characters, using the user-provided
/// operation `op` to modify the possibly indeterminate contents. `op` must
/// return the finalized length of `str`.
///
/// Invalidates all iterators, pointers, and references into `str`, regardless
/// of whether reallocation occurs.
///
/// `op(value_type* buf, size_t buf_size)` is allowed to write `value_type{}` to
/// `buf[buf_size]`, which facilitiates interoperation with functions that write
/// a trailing NUL. Please note that this requirement is more strict than
/// `basic_string::resize_and_overwrite()`, which allows writing an abitrary
/// value to `buf[buf_size]`.
pub unsafe fn string_resize_and_overwrite(str_: *mut string, n: usize, op: impl Fn(*mut i8, usize) -> usize + Copy) {
    string_resize_and_overwrite_impl(str_, n, op);
}
