// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__functional/invoke.h

use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__type_traits::invoke::{
    __Cr___invoke_Lambda_ref_string_view_Cord_ref_Lambda_ref_string_view_ref_Cord_ref_88_6fb06,
    __Cr___invoke_Lambda_ref_string_view_Cord_ref_Lambda_ref_string_view_ref_Cord_ref_88_bebc2, __invoke_Lambda,
    __invoke_Lambda_ref_44ed,
};
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::abseil_cpp::absl::strings::cord::Cord;
use crate::third_party::abseil_cpp::absl::container::internal::hashtable_control_bytes::ctrl_t;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::AssertHashEqConsistentImpl_Lambda;
use crate::third_party::abseil_cpp::absl::status::internal::status_internal::StatusRep_ToString_Lambda;
use crate::third_party::abseil_cpp::absl::status::status_builder::StatusBuilder_SetCode_Lambda;
use crate::third_party::abseil_cpp::absl::status::statusor::BadStatusOrAccess_InitWhat_Lambda;

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_string_view_Cord_ref_Lambda_ref_string_view_ref_Cord_ref_28_a6725(
    __f: *mut StatusRep_ToString_Lambda,
    __args: basic_string_view<i8, char_traits_i8>,
    __args_3: *const Cord,
) {
    __Cr___invoke_Lambda_ref_string_view_Cord_ref_Lambda_ref_string_view_ref_Cord_ref_88_bebc2(__f, __args, __args_3);
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_ref_string_view_Cord_ref_Lambda_ref_string_view_ref_Cord_ref_28_be3a1(
    __f: *mut StatusBuilder_SetCode_Lambda,
    __args: basic_string_view<i8, char_traits_i8>,
    __args_3: *const Cord,
) {
    __Cr___invoke_Lambda_ref_string_view_Cord_ref_Lambda_ref_string_view_ref_Cord_ref_88_6fb06(__f, __args, __args_3);
}

#[inline]
pub unsafe fn invoke_Lambda(__f: *mut BadStatusOrAccess_InitWhat_Lambda) { __invoke_Lambda(__f); }

#[inline]
pub unsafe fn invoke_Lambda_ref_81d3(
    __f: *const AssertHashEqConsistentImpl_Lambda,
    __args: *const ctrl_t,
    __args_3: *mut rt::c_void,
) {
    __invoke_Lambda_ref_44ed(__f, __args, __args_3);
}
