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

use crate::imports::ThrowStdLengthError;
use crate::lib::string::basic_string;
use crate::lib::third_party::abseil_cpp::absl::base::internal::hardening::{HardeningAssert, HardeningAssertLE_usize_usize};
use crate::lib::third_party::abseil_cpp::absl::strings::internal::str_join_internal::JoinAlgorithm_Lambda;
use crate::test_::unittests::copies::lib::third_party::abseil_cpp::absl::base::internal::hardening::HardeningAssertGE_usize_usize;

/// A less-efficient fallback implementation that uses resize().
pub unsafe fn strings_internal_StringResizeAndOverwriteFallback_string_Lambda_string_ref_usize_Lambda_126_eff54(
    str_: *mut basic_string<i8>,
    n: usize,
    op: JoinAlgorithm_Lambda<*mut basic_string<i8>>,
) {
    if n > <basic_string<i8>>::__Cr_max_size_const_cb217(str_) {
        ThrowStdLengthError(c"absl::StringResizeAndOverwrite".as_ptr());
    }
    <basic_string<i8>>::__Cr_resize_usize_e5ae4(str_, n);
    let new_size = JoinAlgorithm_Lambda::<*mut basic_string<i8>>::strings_internal_call_i8_ptr_usize_const_25090(
        &raw const op,
        <basic_string<i8>>::__Cr_data_2ff9e(str_),
        n,
    );
    HardeningAssertGE_usize_usize(new_size, 0);
    HardeningAssertLE_usize_usize(new_size, n);
    HardeningAssert(*<basic_string<i8>>::__Cr_data_2ff9e(str_).add(n) == 0);
    <basic_string<i8>>::erase_usize(str_, new_size, usize::MAX);
}

pub unsafe fn strings_internal_StringResizeAndOverwriteFallback_string_Lambda_string_ref_usize_Lambda_126_65fba(
    str_: *mut basic_string<i8>,
    n: usize,
    op: JoinAlgorithm_Lambda<*const basic_string<i8>>,
) {
    if n > <basic_string<i8>>::__Cr_max_size_const_cb217(str_) {
        ThrowStdLengthError(c"absl::StringResizeAndOverwrite".as_ptr());
    }
    <basic_string<i8>>::__Cr_resize_usize_e5ae4(str_, n);
    let new_size = JoinAlgorithm_Lambda::<*const basic_string<i8>>::strings_internal_call_i8_ptr_usize_const_42b77(
        &raw const op,
        <basic_string<i8>>::__Cr_data_2ff9e(str_),
        n,
    );
    HardeningAssertGE_usize_usize(new_size, 0);
    HardeningAssertLE_usize_usize(new_size, n);
    HardeningAssert(*<basic_string<i8>>::__Cr_data_2ff9e(str_).add(n) == 0);
    <basic_string<i8>>::erase_usize(str_, new_size, usize::MAX);
}

pub unsafe fn strings_internal_StringResizeAndOverwriteImpl_string_Lambda_string_ref_usize_Lambda_149_770d9(
    str_: *mut basic_string<i8>,
    n: usize,
    op: JoinAlgorithm_Lambda<*mut basic_string<i8>>,
) {
    strings_internal_StringResizeAndOverwriteFallback_string_Lambda_string_ref_usize_Lambda_126_eff54(str_, n, op);
}

pub unsafe fn strings_internal_StringResizeAndOverwriteImpl_string_Lambda_string_ref_usize_Lambda_149_d8b86(
    str_: *mut basic_string<i8>,
    n: usize,
    op: JoinAlgorithm_Lambda<*const basic_string<i8>>,
) {
    strings_internal_StringResizeAndOverwriteFallback_string_Lambda_string_ref_usize_Lambda_126_65fba(str_, n, op);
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
pub unsafe fn absl_StringResizeAndOverwrite_string_Lambda_string_ref_usize_Lambda_186_ea53e(
    str_: *mut basic_string<i8>,
    n: usize,
    op: JoinAlgorithm_Lambda<*mut basic_string<i8>>,
) {
    strings_internal_StringResizeAndOverwriteImpl_string_Lambda_string_ref_usize_Lambda_149_770d9(str_, n, op);
}

pub unsafe fn absl_StringResizeAndOverwrite_string_Lambda_string_ref_usize_Lambda_186_4d773(
    str_: *mut basic_string<i8>,
    n: usize,
    op: JoinAlgorithm_Lambda<*const basic_string<i8>>,
) {
    strings_internal_StringResizeAndOverwriteImpl_string_Lambda_string_ref_usize_Lambda_149_d8b86(str_, n, op);
}
