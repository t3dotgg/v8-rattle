// Copyright 2020 The Abseil Authors.
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//      https://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// -----------------------------------------------------------------------------
// File: statusor.h
// -----------------------------------------------------------------------------
//
// An `absl::StatusOr<T>` represents a union of an `absl::Status` object
// and an object of type `T`. The `absl::StatusOr<T>` will either contain an
// object of type `T` (indicating a successful operation), or an error (of type
// `absl::Status`) explaining why such a value is not present.
//
// In general, check the success of an operation returning an
// `absl::StatusOr<T>` like you would an `absl::Status` by using the `ok()`
// member function.
//
// Example:
//
//   StatusOr<Foo> result = Calculation();
//   if (result.ok()) {
//     result->DoSomethingCool();
//   } else {
//     LOG(ERROR) << result.status();
//   }
//
// From third_party/abseil-cpp/absl/status/statusor.h

use crate::lib::__optional::nullopt_t::nullopt_t;
use crate::lib::__utility::in_place::{in_place, in_place_t};
use crate::lib::__vector::vector::vector_string;
use crate::lib::array::array_i32_4;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::third_party::abseil_cpp::absl::time::time::{Duration, Time};
use crate::src::copies::lib::__vector::vector::{__Cr_vector_u16_afb8d, vector_i32, vector_u8};
use crate::src::copies::lib::array::array_u8_16;
use crate::src::copies::lib::tuple::{tuple_bool, tuple_i32, tuple_u32};
use crate::src::regexp::regexp_flags::Flag;
use crate::test_::unittests::copies::lib::__vector::vector::vector_Edge;
use crate::test_::unittests::copies::lib::list::{
    list_24c3, list_6dd3, list_98dd, list_CopyableAny, list_ElementOfImplCorpusType, list_c7b7, list_c801, list_db77,
    list_ff33, list_i32, list_tuple_ElementOfImplCorpusType_u8, list_tuple_i8, list_tuple_string_CopyableAny,
    list_tuple_u8_ElementOfImplCorpusType,
};
use crate::test_::unittests::copies::lib::tuple::{
    tuple_07ea, tuple_1705, tuple_225c, tuple_292b, tuple_44cc, tuple_4b37, tuple_59c5, tuple_59d1, tuple_5abf,
    tuple_5bd2, tuple_7018, tuple_7caf, tuple_8356, tuple_8365, tuple_8723, tuple_ASTNode_CopyableAny_CopyableAny,
    tuple_CopyableAny, tuple_CopyableAny_7dda, tuple_CopyableAny_CopyableAny, tuple_CopyableAny_aefe,
    tuple_ElementOfImplCorpusType, tuple_ElementOfImplCorpusType_u8, tuple_a178, tuple_array_i32_4, tuple_b38f,
    tuple_c20e, tuple_cefd, tuple_d73d, tuple_e895, tuple_f64, tuple_f893, tuple_fff1, tuple_i32_i32_tuple_i32,
    tuple_i32_i32_vector_u8, tuple_i32_i32_vector_u8_bool, tuple_i8, tuple_list_CopyableAny, tuple_list_i32_list_i32,
    tuple_list_tuple_string_CopyableAny, tuple_string, tuple_string_CopyableAny, tuple_string_string,
    tuple_tuple_CopyableAny, tuple_tuple_ElementOfImplCorpusType, tuple_u8_ElementOfImplCorpusType,
    tuple_variant_Flag_Flag, tuple_vector_i32_i32,
};
use crate::test_::unittests::copies::lib::variant::{
    variant_00fe, variant_09ab, variant_1f78, variant_37e9, variant_CopyableAny_dc04, variant_CopyableAny_f486,
    variant_ElementOfImplCorpusType_i32, variant_ElementOfImplCorpusType_u32, variant_Flag_Flag, variant_d3fa,
    variant_e1d0, variant_ede0, variant_i8_ElementOfImplCorpusType,
};
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::status::internal::statusor_internal::{
    StatusOrData_02ea, StatusOrData_0887, StatusOrData_0fc0, StatusOrData_1348, StatusOrData_1829, StatusOrData_1883,
    StatusOrData_200a, StatusOrData_2152, StatusOrData_22d6, StatusOrData_2ad4, StatusOrData_38c8, StatusOrData_3adf,
    StatusOrData_4917, StatusOrData_4951, StatusOrData_4cde, StatusOrData_4fe9, StatusOrData_531b, StatusOrData_54e9,
    StatusOrData_599d, StatusOrData_5e16, StatusOrData_61c5, StatusOrData_61d8, StatusOrData_649a, StatusOrData_6770,
    StatusOrData_734c, StatusOrData_7948, StatusOrData_7b8a, StatusOrData_7c58, StatusOrData_84c3, StatusOrData_8bd2,
    StatusOrData_8bf5, StatusOrData_8ff4, StatusOrData_93ba, StatusOrData_ASTNode, StatusOrData_Configuration,
    StatusOrData_CopyableAny, StatusOrData_Duration, StatusOrData_ElementOfImplCorpusType, StatusOrData_Flag,
    StatusOrData_InputFileComponents, StatusOrData_LocalRemoteFile_ptr, StatusOrData_RemoteFile_ptr, StatusOrData_Time,
    StatusOrData_TimeBudgetType, StatusOrData_a33b, StatusOrData_a4c0, StatusOrData_a675, StatusOrData_a861,
    StatusOrData_abb2, StatusOrData_array_i32_4, StatusOrData_array_u8_16, StatusOrData_b605, StatusOrData_b75c,
    StatusOrData_bool, StatusOrData_c786, StatusOrData_ca90, StatusOrData_d33b, StatusOrData_d8f2, StatusOrData_d9f8,
    StatusOrData_da2f, StatusOrData_e9d9, StatusOrData_ef8a, StatusOrData_f295, StatusOrData_f64, StatusOrData_i32,
    StatusOrData_i8, StatusOrData_isize, StatusOrData_list_CopyableAny, StatusOrData_list_ElementOfImplCorpusType,
    StatusOrData_list_i32, StatusOrData_list_tuple_i8, StatusOrData_list_tuple_string_CopyableAny,
    StatusOrData_optional_string, StatusOrData_string, StatusOrData_string_view, StatusOrData_tuple_CopyableAny,
    StatusOrData_tuple_CopyableAny_CopyableAny, StatusOrData_tuple_ElementOfImplCorpusType,
    StatusOrData_tuple_ElementOfImplCorpusType_u8, StatusOrData_tuple_array_i32_4, StatusOrData_tuple_bool,
    StatusOrData_tuple_f64, StatusOrData_tuple_i32, StatusOrData_tuple_i32_i32_tuple_i32,
    StatusOrData_tuple_i32_i32_vector_u8, StatusOrData_tuple_i32_i32_vector_u8_bool, StatusOrData_tuple_i8,
    StatusOrData_tuple_list_CopyableAny, StatusOrData_tuple_list_i32_list_i32, StatusOrData_tuple_string,
    StatusOrData_tuple_string_CopyableAny, StatusOrData_tuple_string_string, StatusOrData_tuple_tuple_CopyableAny,
    StatusOrData_tuple_u32, StatusOrData_tuple_u8_ElementOfImplCorpusType, StatusOrData_tuple_variant_Flag_Flag,
    StatusOrData_tuple_vector_i32_i32, StatusOrData_u16, StatusOrData_u32, StatusOrData_u8, StatusOrData_usize,
    StatusOrData_variant_Flag_Flag, StatusOrData_vector_Edge, StatusOrData_vector_i32, StatusOrData_vector_string,
    StatusOrData_vector_u16, StatusOrData_vector_u8,
};
use crate::third_party::abseil_cpp::absl::status::status::{OkStatus, Status};
use crate::third_party::fuzztest::src::common::crashing_input_filename::InputFileComponents;
use crate::third_party::fuzztest::src::common::remote_file_oss::LocalRemoteFile;
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
use crate::third_party::fuzztest::src::fuzztest::internal::configuration::{Configuration, TimeBudgetType};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImplCorpusType;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_grammar_impl::ASTNode;

// absl::StatusOr<T>
//
// The `absl::StatusOr<T>` class template is a union of an `absl::Status` object
// and an object of type `T`. The `absl::StatusOr<T>` models an object that is
// either a usable object, or an error (of type `absl::Status`) explaining why
// such an object is not present. An `absl::StatusOr<T>` is typically the return
// value of a function which may fail.
//
// An `absl::StatusOr<T>` can never hold an "OK" status (an
// `absl::StatusCode::kOk` value); instead, the presence of an object of type
// `T` indicates success. Instead of checking for a `kOk` value, use the
// `absl::StatusOr<T>::ok()` member function. (It is for this reason, and code
// readability, that using the `ok()` function is preferred for `absl::Status`
// as well.)
//
// Example:
//
//   StatusOr<Foo> result = DoBigCalculationThatCouldFail();
//   if (result.ok()) {
//     result->DoSomethingCool();
//   } else {
//     LOG(ERROR) << result.status();
//   }
//
// Accessing the object held by an `absl::StatusOr<T>` should be performed via
// `operator*` or `operator->`, after a call to `ok()` confirms that the
// `absl::StatusOr<T>` holds an object of type `T`:
//
// Example:
//
//   absl::StatusOr<int> i = GetCount();
//   if (i.ok()) {
//     updated_total += *i;
//   }
//
// NOTE: using `absl::StatusOr<T>::value()` when no valid value is present will
// throw an exception if exceptions are enabled or terminate the process when
// exceptions are not enabled.
//
// Example:
//
//   StatusOr<Foo> result = DoBigCalculationThatCouldFail();
//   const Foo& foo = result.value();    // Crash/exception if no value present
//   foo.DoSomethingCool();
//
// A `absl::StatusOr<T*>` can be constructed from a null pointer like any other
// pointer value, and the result will be that `ok()` returns `true` and
// `value()` returns `nullptr`. Checking the value of pointer in an
// `absl::StatusOr<T*>` generally requires a bit more care, to ensure both that
// a value is present and that value is not null:
//
//  StatusOr<std::unique_ptr<Foo>> result = FooFactory::MakeNewFoo(arg);
//  if (!result.ok()) {
//    LOG(ERROR) << result.status();
//  } else if (*result == nullptr) {
//    LOG(ERROR) << "Unexpected null pointer";
//  } else {
//    (*result)->DoSomethingCool();
//  }
//
// Example factory implementation returning StatusOr<T>:
//
//  StatusOr<Foo> FooFactory::MakeFoo(int arg) {
//    if (arg <= 0) {
//      return absl::Status(absl::StatusCode::kInvalidArgument,
//                          "Arg must be positive");
//    }
//    return Foo(arg);
//  }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOr_Duration {
    pub base: StatusOrData_Duration,
}

impl rt::Destroy for StatusOr_Duration {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr_Duration) { StatusOr_Duration::dtor(this) }
}

impl StatusOr_Duration {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StatusOrData_Duration::dtor(this as *mut StatusOrData_Duration); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOr_Time {
    pub base: StatusOrData_Time,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOr_bool {
    pub base: StatusOrData_bool,
}

impl rt::Destroy for StatusOr_bool {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr_bool) { StatusOr_bool::dtor(this) }
}

impl StatusOr_bool {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StatusOrData_bool::dtor(this as *mut StatusOrData_bool); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOr_i8 {
    pub base: StatusOrData_i8,
}

impl rt::Destroy for StatusOr_i8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr_i8) { StatusOr_i8::dtor(this) }
}

impl StatusOr_i8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StatusOrData_i8::dtor(this as *mut StatusOrData_i8); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOr_f64 {
    pub base: StatusOrData_f64,
}

impl rt::Destroy for StatusOr_f64 {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr_f64) { StatusOr_f64::dtor(this) }
}

impl StatusOr_f64 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StatusOrData_f64::dtor(this as *mut StatusOrData_f64); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOr_LocalRemoteFile_ptr {
    pub base: StatusOrData_LocalRemoteFile_ptr,
}

impl rt::Destroy for StatusOr_LocalRemoteFile_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr_LocalRemoteFile_ptr) { StatusOr_LocalRemoteFile_ptr::dtor(this) }
}

impl StatusOr_LocalRemoteFile_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        StatusOrData_LocalRemoteFile_ptr::dtor(this as *mut StatusOrData_LocalRemoteFile_ptr);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOr_Configuration {
    pub base: StatusOrData_Configuration,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOr_CopyableAny {
    pub base: StatusOrData_CopyableAny,
}

impl rt::Destroy for StatusOr_CopyableAny {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr_CopyableAny) { StatusOr_CopyableAny::dtor(this) }
}

impl StatusOr_CopyableAny {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StatusOrData_CopyableAny::dtor(this as *mut StatusOrData_CopyableAny); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOr_ElementOfImplCorpusType {
    pub base: StatusOrData_ElementOfImplCorpusType,
}

impl rt::Destroy for StatusOr_ElementOfImplCorpusType {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr_ElementOfImplCorpusType) { StatusOr_ElementOfImplCorpusType::dtor(this) }
}

impl StatusOr_ElementOfImplCorpusType {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        StatusOrData_ElementOfImplCorpusType::dtor(this as *mut StatusOrData_ElementOfImplCorpusType);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOr_InputFileComponents {
    pub base: StatusOrData_InputFileComponents,
}

impl rt::Destroy for StatusOr_InputFileComponents {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr_InputFileComponents) { StatusOr_InputFileComponents::dtor(this) }
}

impl StatusOr_InputFileComponents {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        StatusOrData_InputFileComponents::dtor(this as *mut StatusOrData_InputFileComponents);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOr_RemoteFile_ptr {
    pub base: StatusOrData_RemoteFile_ptr,
}

impl rt::Destroy for StatusOr_RemoteFile_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr_RemoteFile_ptr) { StatusOr_RemoteFile_ptr::dtor(this) }
}

impl StatusOr_RemoteFile_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StatusOrData_RemoteFile_ptr::dtor(this as *mut StatusOrData_RemoteFile_ptr); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOr_TimeBudgetType {
    pub base: StatusOrData_TimeBudgetType,
}

impl rt::Destroy for StatusOr_TimeBudgetType {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr_TimeBudgetType) { StatusOr_TimeBudgetType::dtor(this) }
}

impl StatusOr_TimeBudgetType {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StatusOrData_TimeBudgetType::dtor(this as *mut StatusOrData_TimeBudgetType); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOr_ASTNode {
    pub base: StatusOrData_ASTNode,
}

impl rt::Destroy for StatusOr_ASTNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr_ASTNode) { StatusOr_ASTNode::dtor(this) }
}

impl StatusOr_ASTNode {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StatusOrData_ASTNode::dtor(this as *mut StatusOrData_ASTNode); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOr_i32 {
    pub base: StatusOrData_i32,
}

impl rt::Destroy for StatusOr_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr_i32) { StatusOr_i32::dtor(this) }
}

impl StatusOr_i32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StatusOrData_i32::dtor(this as *mut StatusOrData_i32); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOr_isize {
    pub base: StatusOrData_isize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOr_array_i32_4 {
    pub base: StatusOrData_array_i32_4,
}

impl rt::Destroy for StatusOr_array_i32_4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr_array_i32_4) { StatusOr_array_i32_4::dtor(this) }
}

impl StatusOr_array_i32_4 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StatusOrData_array_i32_4::dtor(this as *mut StatusOrData_array_i32_4); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOr_array_u8_16 {
    pub base: StatusOrData_array_u8_16,
}

impl rt::Destroy for StatusOr_array_u8_16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr_array_u8_16) { StatusOr_array_u8_16::dtor(this) }
}

impl StatusOr_array_u8_16 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StatusOrData_array_u8_16::dtor(this as *mut StatusOrData_array_u8_16); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOr_list_CopyableAny {
    pub base: StatusOrData_list_CopyableAny,
}

impl rt::Destroy for StatusOr_list_CopyableAny {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr_list_CopyableAny) { StatusOr_list_CopyableAny::dtor(this) }
}

impl StatusOr_list_CopyableAny {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        StatusOrData_list_CopyableAny::dtor(this as *mut StatusOrData_list_CopyableAny);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOr_list_ElementOfImplCorpusType {
    pub base: StatusOrData_list_ElementOfImplCorpusType,
}

impl rt::Destroy for StatusOr_list_ElementOfImplCorpusType {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr_list_ElementOfImplCorpusType) {
        StatusOr_list_ElementOfImplCorpusType::dtor(this)
    }
}

impl StatusOr_list_ElementOfImplCorpusType {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        StatusOrData_list_ElementOfImplCorpusType::dtor(this as *mut StatusOrData_list_ElementOfImplCorpusType);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOr_list_i32 {
    pub base: StatusOrData_list_i32,
}

impl rt::Destroy for StatusOr_list_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr_list_i32) { StatusOr_list_i32::dtor(this) }
}

impl StatusOr_list_i32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StatusOrData_list_i32::dtor(this as *mut StatusOrData_list_i32); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOr_list_tuple_i8 {
    pub base: StatusOrData_list_tuple_i8,
}

impl rt::Destroy for StatusOr_list_tuple_i8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr_list_tuple_i8) { StatusOr_list_tuple_i8::dtor(this) }
}

impl StatusOr_list_tuple_i8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StatusOrData_list_tuple_i8::dtor(this as *mut StatusOrData_list_tuple_i8); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOr_47b1 {
    pub base: StatusOrData_e9d9,
}

impl rt::Destroy for StatusOr_47b1 {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr_47b1) { StatusOr_47b1::dtor(this) }
}

impl StatusOr_47b1 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StatusOrData_e9d9::dtor(this as *mut StatusOrData_e9d9); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOr_4c5d {
    pub base: StatusOrData_8bf5,
}

impl rt::Destroy for StatusOr_4c5d {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr_4c5d) { StatusOr_4c5d::dtor(this) }
}

impl StatusOr_4c5d {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StatusOrData_8bf5::dtor(this as *mut StatusOrData_8bf5); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOr_3c9e {
    pub base: StatusOrData_a33b,
}

impl rt::Destroy for StatusOr_3c9e {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr_3c9e) { StatusOr_3c9e::dtor(this) }
}

impl StatusOr_3c9e {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StatusOrData_a33b::dtor(this as *mut StatusOrData_a33b); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOr_list_tuple_string_CopyableAny {
    pub base: StatusOrData_list_tuple_string_CopyableAny,
}

impl rt::Destroy for StatusOr_list_tuple_string_CopyableAny {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr_list_tuple_string_CopyableAny) {
        StatusOr_list_tuple_string_CopyableAny::dtor(this)
    }
}

impl StatusOr_list_tuple_string_CopyableAny {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        StatusOrData_list_tuple_string_CopyableAny::dtor(this as *mut StatusOrData_list_tuple_string_CopyableAny);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOr_abb4 {
    pub base: StatusOrData_1883,
}

impl rt::Destroy for StatusOr_abb4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr_abb4) { StatusOr_abb4::dtor(this) }
}

impl StatusOr_abb4 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StatusOrData_1883::dtor(this as *mut StatusOrData_1883); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOr_bba2 {
    pub base: StatusOrData_3adf,
}

impl rt::Destroy for StatusOr_bba2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr_bba2) { StatusOr_bba2::dtor(this) }
}

impl StatusOr_bba2 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StatusOrData_3adf::dtor(this as *mut StatusOrData_3adf); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOr_66a2 {
    pub base: StatusOrData_8ff4,
}

impl rt::Destroy for StatusOr_66a2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr_66a2) { StatusOr_66a2::dtor(this) }
}

impl StatusOr_66a2 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StatusOrData_8ff4::dtor(this as *mut StatusOrData_8ff4); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOr_bd8f {
    pub base: StatusOrData_4fe9,
}

impl rt::Destroy for StatusOr_bd8f {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr_bd8f) { StatusOr_bd8f::dtor(this) }
}

impl StatusOr_bd8f {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StatusOrData_4fe9::dtor(this as *mut StatusOrData_4fe9); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOr_bec1 {
    pub base: StatusOrData_0fc0,
}

impl rt::Destroy for StatusOr_bec1 {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr_bec1) { StatusOr_bec1::dtor(this) }
}

impl StatusOr_bec1 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StatusOrData_0fc0::dtor(this as *mut StatusOrData_0fc0); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOr_81aa {
    pub base: StatusOrData_ef8a,
}

impl rt::Destroy for StatusOr_81aa {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr_81aa) { StatusOr_81aa::dtor(this) }
}

impl StatusOr_81aa {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StatusOrData_ef8a::dtor(this as *mut StatusOrData_ef8a); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOr_optional_string {
    pub base: StatusOrData_optional_string,
}

impl rt::Destroy for StatusOr_optional_string {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr_optional_string) { StatusOr_optional_string::dtor(this) }
}

impl StatusOr_optional_string {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        StatusOrData_optional_string::dtor(this as *mut StatusOrData_optional_string);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOr_string {
    pub base: StatusOrData_string,
}

impl rt::Destroy for StatusOr_string {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr_string) { StatusOr_string::dtor(this) }
}

impl StatusOr_string {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StatusOrData_string::dtor(this as *mut StatusOrData_string); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOr_string_view {
    pub base: StatusOrData_string_view,
}

impl rt::Destroy for StatusOr_string_view {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr_string_view) { StatusOr_string_view::dtor(this) }
}

impl StatusOr_string_view {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StatusOrData_string_view::dtor(this as *mut StatusOrData_string_view); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOr_tuple_bool {
    pub base: StatusOrData_tuple_bool,
}

impl rt::Destroy for StatusOr_tuple_bool {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr_tuple_bool) { StatusOr_tuple_bool::dtor(this) }
}

impl StatusOr_tuple_bool {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StatusOrData_tuple_bool::dtor(this as *mut StatusOrData_tuple_bool); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOr_tuple_i8 {
    pub base: StatusOrData_tuple_i8,
}

impl rt::Destroy for StatusOr_tuple_i8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr_tuple_i8) { StatusOr_tuple_i8::dtor(this) }
}

impl StatusOr_tuple_i8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StatusOrData_tuple_i8::dtor(this as *mut StatusOrData_tuple_i8); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOr_tuple_f64 {
    pub base: StatusOrData_tuple_f64,
}

impl rt::Destroy for StatusOr_tuple_f64 {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr_tuple_f64) { StatusOr_tuple_f64::dtor(this) }
}

impl StatusOr_tuple_f64 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StatusOrData_tuple_f64::dtor(this as *mut StatusOrData_tuple_f64); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOr_2655 {
    pub base: StatusOrData_22d6,
}

impl rt::Destroy for StatusOr_2655 {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr_2655) { StatusOr_2655::dtor(this) }
}

impl StatusOr_2655 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StatusOrData_22d6::dtor(this as *mut StatusOrData_22d6); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOr_4dbb {
    pub base: StatusOrData_61d8,
}

impl rt::Destroy for StatusOr_4dbb {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr_4dbb) { StatusOr_4dbb::dtor(this) }
}

impl StatusOr_4dbb {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StatusOrData_61d8::dtor(this as *mut StatusOrData_61d8); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOr_tuple_CopyableAny_CopyableAny {
    pub base: StatusOrData_tuple_CopyableAny_CopyableAny,
}

impl rt::Destroy for StatusOr_tuple_CopyableAny_CopyableAny {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr_tuple_CopyableAny_CopyableAny) {
        StatusOr_tuple_CopyableAny_CopyableAny::dtor(this)
    }
}

impl StatusOr_tuple_CopyableAny_CopyableAny {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        StatusOrData_tuple_CopyableAny_CopyableAny::dtor(this as *mut StatusOrData_tuple_CopyableAny_CopyableAny);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOr_tuple_CopyableAny {
    pub base: StatusOrData_tuple_CopyableAny,
}

impl rt::Destroy for StatusOr_tuple_CopyableAny {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr_tuple_CopyableAny) { StatusOr_tuple_CopyableAny::dtor(this) }
}

impl StatusOr_tuple_CopyableAny {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        StatusOrData_tuple_CopyableAny::dtor(this as *mut StatusOrData_tuple_CopyableAny);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOr_e147 {
    pub base: StatusOrData_54e9,
}

impl rt::Destroy for StatusOr_e147 {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr_e147) { StatusOr_e147::dtor(this) }
}

impl StatusOr_e147 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StatusOrData_54e9::dtor(this as *mut StatusOrData_54e9); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOr_103a {
    pub base: StatusOrData_d33b,
}

impl rt::Destroy for StatusOr_103a {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr_103a) { StatusOr_103a::dtor(this) }
}

impl StatusOr_103a {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StatusOrData_d33b::dtor(this as *mut StatusOrData_d33b); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOr_3fb6 {
    pub base: StatusOrData_02ea,
}

impl rt::Destroy for StatusOr_3fb6 {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr_3fb6) { StatusOr_3fb6::dtor(this) }
}

impl StatusOr_3fb6 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StatusOrData_02ea::dtor(this as *mut StatusOrData_02ea); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOr_6ff8 {
    pub base: StatusOrData_2ad4,
}

impl rt::Destroy for StatusOr_6ff8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr_6ff8) { StatusOr_6ff8::dtor(this) }
}

impl StatusOr_6ff8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StatusOrData_2ad4::dtor(this as *mut StatusOrData_2ad4); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOr_8702 {
    pub base: StatusOrData_93ba,
}

impl rt::Destroy for StatusOr_8702 {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr_8702) { StatusOr_8702::dtor(this) }
}

impl StatusOr_8702 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StatusOrData_93ba::dtor(this as *mut StatusOrData_93ba); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOr_cd92 {
    pub base: StatusOrData_0887,
}

impl rt::Destroy for StatusOr_cd92 {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr_cd92) { StatusOr_cd92::dtor(this) }
}

impl StatusOr_cd92 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StatusOrData_0887::dtor(this as *mut StatusOrData_0887); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOr_f401 {
    pub base: StatusOrData_1829,
}

impl rt::Destroy for StatusOr_f401 {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr_f401) { StatusOr_f401::dtor(this) }
}

impl StatusOr_f401 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StatusOrData_1829::dtor(this as *mut StatusOrData_1829); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOr_6f44 {
    pub base: StatusOrData_a675,
}

impl rt::Destroy for StatusOr_6f44 {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr_6f44) { StatusOr_6f44::dtor(this) }
}

impl StatusOr_6f44 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StatusOrData_a675::dtor(this as *mut StatusOrData_a675); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOr_e584 {
    pub base: StatusOrData_7b8a,
}

impl rt::Destroy for StatusOr_e584 {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr_e584) { StatusOr_e584::dtor(this) }
}

impl StatusOr_e584 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StatusOrData_7b8a::dtor(this as *mut StatusOrData_7b8a); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOr_tuple_ElementOfImplCorpusType_u8 {
    pub base: StatusOrData_tuple_ElementOfImplCorpusType_u8,
}

impl rt::Destroy for StatusOr_tuple_ElementOfImplCorpusType_u8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr_tuple_ElementOfImplCorpusType_u8) {
        StatusOr_tuple_ElementOfImplCorpusType_u8::dtor(this)
    }
}

impl StatusOr_tuple_ElementOfImplCorpusType_u8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        StatusOrData_tuple_ElementOfImplCorpusType_u8::dtor(this as *mut StatusOrData_tuple_ElementOfImplCorpusType_u8);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOr_tuple_ElementOfImplCorpusType {
    pub base: StatusOrData_tuple_ElementOfImplCorpusType,
}

impl rt::Destroy for StatusOr_tuple_ElementOfImplCorpusType {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr_tuple_ElementOfImplCorpusType) {
        StatusOr_tuple_ElementOfImplCorpusType::dtor(this)
    }
}

impl StatusOr_tuple_ElementOfImplCorpusType {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        StatusOrData_tuple_ElementOfImplCorpusType::dtor(this as *mut StatusOrData_tuple_ElementOfImplCorpusType);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOr_84ae {
    pub base: StatusOrData_d8f2,
}

impl rt::Destroy for StatusOr_84ae {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr_84ae) { StatusOr_84ae::dtor(this) }
}

impl StatusOr_84ae {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StatusOrData_d8f2::dtor(this as *mut StatusOrData_d8f2); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOr_tuple_i32_i32_tuple_i32 {
    pub base: StatusOrData_tuple_i32_i32_tuple_i32,
}

impl rt::Destroy for StatusOr_tuple_i32_i32_tuple_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr_tuple_i32_i32_tuple_i32) { StatusOr_tuple_i32_i32_tuple_i32::dtor(this) }
}

impl StatusOr_tuple_i32_i32_tuple_i32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        StatusOrData_tuple_i32_i32_tuple_i32::dtor(this as *mut StatusOrData_tuple_i32_i32_tuple_i32);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOr_tuple_i32_i32_vector_u8_bool {
    pub base: StatusOrData_tuple_i32_i32_vector_u8_bool,
}

impl rt::Destroy for StatusOr_tuple_i32_i32_vector_u8_bool {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr_tuple_i32_i32_vector_u8_bool) {
        StatusOr_tuple_i32_i32_vector_u8_bool::dtor(this)
    }
}

impl StatusOr_tuple_i32_i32_vector_u8_bool {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        StatusOrData_tuple_i32_i32_vector_u8_bool::dtor(this as *mut StatusOrData_tuple_i32_i32_vector_u8_bool);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOr_tuple_i32_i32_vector_u8 {
    pub base: StatusOrData_tuple_i32_i32_vector_u8,
}

impl rt::Destroy for StatusOr_tuple_i32_i32_vector_u8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr_tuple_i32_i32_vector_u8) { StatusOr_tuple_i32_i32_vector_u8::dtor(this) }
}

impl StatusOr_tuple_i32_i32_vector_u8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        StatusOrData_tuple_i32_i32_vector_u8::dtor(this as *mut StatusOrData_tuple_i32_i32_vector_u8);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOr_tuple_i32 {
    pub base: StatusOrData_tuple_i32,
}

impl rt::Destroy for StatusOr_tuple_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr_tuple_i32) { StatusOr_tuple_i32::dtor(this) }
}

impl StatusOr_tuple_i32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StatusOrData_tuple_i32::dtor(this as *mut StatusOrData_tuple_i32); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOr_tuple_array_i32_4 {
    pub base: StatusOrData_tuple_array_i32_4,
}

impl rt::Destroy for StatusOr_tuple_array_i32_4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr_tuple_array_i32_4) { StatusOr_tuple_array_i32_4::dtor(this) }
}

impl StatusOr_tuple_array_i32_4 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        StatusOrData_tuple_array_i32_4::dtor(this as *mut StatusOrData_tuple_array_i32_4);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOr_tuple_list_CopyableAny {
    pub base: StatusOrData_tuple_list_CopyableAny,
}

impl rt::Destroy for StatusOr_tuple_list_CopyableAny {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr_tuple_list_CopyableAny) { StatusOr_tuple_list_CopyableAny::dtor(this) }
}

impl StatusOr_tuple_list_CopyableAny {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        StatusOrData_tuple_list_CopyableAny::dtor(this as *mut StatusOrData_tuple_list_CopyableAny);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOr_tuple_list_i32_list_i32 {
    pub base: StatusOrData_tuple_list_i32_list_i32,
}

impl rt::Destroy for StatusOr_tuple_list_i32_list_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr_tuple_list_i32_list_i32) { StatusOr_tuple_list_i32_list_i32::dtor(this) }
}

impl StatusOr_tuple_list_i32_list_i32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        StatusOrData_tuple_list_i32_list_i32::dtor(this as *mut StatusOrData_tuple_list_i32_list_i32);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOr_7747 {
    pub base: StatusOrData_b75c,
}

impl rt::Destroy for StatusOr_7747 {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr_7747) { StatusOr_7747::dtor(this) }
}

impl StatusOr_7747 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StatusOrData_b75c::dtor(this as *mut StatusOrData_b75c); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOr_1a1c {
    pub base: StatusOrData_38c8,
}

impl rt::Destroy for StatusOr_1a1c {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr_1a1c) { StatusOr_1a1c::dtor(this) }
}

impl StatusOr_1a1c {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StatusOrData_38c8::dtor(this as *mut StatusOrData_38c8); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOr_f579 {
    pub base: StatusOrData_2152,
}

impl rt::Destroy for StatusOr_f579 {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr_f579) { StatusOr_f579::dtor(this) }
}

impl StatusOr_f579 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StatusOrData_2152::dtor(this as *mut StatusOrData_2152); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOr_ddc9 {
    pub base: StatusOrData_a861,
}

impl rt::Destroy for StatusOr_ddc9 {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr_ddc9) { StatusOr_ddc9::dtor(this) }
}

impl StatusOr_ddc9 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StatusOrData_a861::dtor(this as *mut StatusOrData_a861); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOr_d821 {
    pub base: StatusOrData_da2f,
}

impl rt::Destroy for StatusOr_d821 {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr_d821) { StatusOr_d821::dtor(this) }
}

impl StatusOr_d821 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StatusOrData_da2f::dtor(this as *mut StatusOrData_da2f); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOr_bae4 {
    pub base: StatusOrData_61c5,
}

impl rt::Destroy for StatusOr_bae4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr_bae4) { StatusOr_bae4::dtor(this) }
}

impl StatusOr_bae4 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StatusOrData_61c5::dtor(this as *mut StatusOrData_61c5); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOr_6a39 {
    pub base: StatusOrData_8bd2,
}

impl rt::Destroy for StatusOr_6a39 {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr_6a39) { StatusOr_6a39::dtor(this) }
}

impl StatusOr_6a39 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StatusOrData_8bd2::dtor(this as *mut StatusOrData_8bd2); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOr_tuple_string_CopyableAny {
    pub base: StatusOrData_tuple_string_CopyableAny,
}

impl rt::Destroy for StatusOr_tuple_string_CopyableAny {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr_tuple_string_CopyableAny) { StatusOr_tuple_string_CopyableAny::dtor(this) }
}

impl StatusOr_tuple_string_CopyableAny {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        StatusOrData_tuple_string_CopyableAny::dtor(this as *mut StatusOrData_tuple_string_CopyableAny);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOr_tuple_string_string {
    pub base: StatusOrData_tuple_string_string,
}

impl rt::Destroy for StatusOr_tuple_string_string {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr_tuple_string_string) { StatusOr_tuple_string_string::dtor(this) }
}

impl StatusOr_tuple_string_string {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        StatusOrData_tuple_string_string::dtor(this as *mut StatusOrData_tuple_string_string);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOr_tuple_string {
    pub base: StatusOrData_tuple_string,
}

impl rt::Destroy for StatusOr_tuple_string {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr_tuple_string) { StatusOr_tuple_string::dtor(this) }
}

impl StatusOr_tuple_string {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StatusOrData_tuple_string::dtor(this as *mut StatusOrData_tuple_string); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOr_6dbf {
    pub base: StatusOrData_4917,
}

impl rt::Destroy for StatusOr_6dbf {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr_6dbf) { StatusOr_6dbf::dtor(this) }
}

impl StatusOr_6dbf {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StatusOrData_4917::dtor(this as *mut StatusOrData_4917); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOr_tuple_tuple_CopyableAny {
    pub base: StatusOrData_tuple_tuple_CopyableAny,
}

impl rt::Destroy for StatusOr_tuple_tuple_CopyableAny {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr_tuple_tuple_CopyableAny) { StatusOr_tuple_tuple_CopyableAny::dtor(this) }
}

impl StatusOr_tuple_tuple_CopyableAny {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        StatusOrData_tuple_tuple_CopyableAny::dtor(this as *mut StatusOrData_tuple_tuple_CopyableAny);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOr_5edc {
    pub base: StatusOrData_4cde,
}

impl rt::Destroy for StatusOr_5edc {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr_5edc) { StatusOr_5edc::dtor(this) }
}

impl StatusOr_5edc {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StatusOrData_4cde::dtor(this as *mut StatusOrData_4cde); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOr_4693 {
    pub base: StatusOrData_531b,
}

impl rt::Destroy for StatusOr_4693 {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr_4693) { StatusOr_4693::dtor(this) }
}

impl StatusOr_4693 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StatusOrData_531b::dtor(this as *mut StatusOrData_531b); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOr_14a7 {
    pub base: StatusOrData_599d,
}

impl rt::Destroy for StatusOr_14a7 {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr_14a7) { StatusOr_14a7::dtor(this) }
}

impl StatusOr_14a7 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StatusOrData_599d::dtor(this as *mut StatusOrData_599d); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOr_feb7 {
    pub base: StatusOrData_ca90,
}

impl rt::Destroy for StatusOr_feb7 {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr_feb7) { StatusOr_feb7::dtor(this) }
}

impl StatusOr_feb7 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StatusOrData_ca90::dtor(this as *mut StatusOrData_ca90); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOr_4d45 {
    pub base: StatusOrData_5e16,
}

impl rt::Destroy for StatusOr_4d45 {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr_4d45) { StatusOr_4d45::dtor(this) }
}

impl StatusOr_4d45 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StatusOrData_5e16::dtor(this as *mut StatusOrData_5e16); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOr_00e4 {
    pub base: StatusOrData_7948,
}

impl rt::Destroy for StatusOr_00e4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr_00e4) { StatusOr_00e4::dtor(this) }
}

impl StatusOr_00e4 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StatusOrData_7948::dtor(this as *mut StatusOrData_7948); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOr_e301 {
    pub base: StatusOrData_7c58,
}

impl rt::Destroy for StatusOr_e301 {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr_e301) { StatusOr_e301::dtor(this) }
}

impl StatusOr_e301 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StatusOrData_7c58::dtor(this as *mut StatusOrData_7c58); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOr_02d2 {
    pub base: StatusOrData_6770,
}

impl rt::Destroy for StatusOr_02d2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr_02d2) { StatusOr_02d2::dtor(this) }
}

impl StatusOr_02d2 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StatusOrData_6770::dtor(this as *mut StatusOrData_6770); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOr_tuple_variant_Flag_Flag {
    pub base: StatusOrData_tuple_variant_Flag_Flag,
}

impl rt::Destroy for StatusOr_tuple_variant_Flag_Flag {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr_tuple_variant_Flag_Flag) { StatusOr_tuple_variant_Flag_Flag::dtor(this) }
}

impl StatusOr_tuple_variant_Flag_Flag {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        StatusOrData_tuple_variant_Flag_Flag::dtor(this as *mut StatusOrData_tuple_variant_Flag_Flag);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOr_tuple_vector_i32_i32 {
    pub base: StatusOrData_tuple_vector_i32_i32,
}

impl rt::Destroy for StatusOr_tuple_vector_i32_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr_tuple_vector_i32_i32) { StatusOr_tuple_vector_i32_i32::dtor(this) }
}

impl StatusOr_tuple_vector_i32_i32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        StatusOrData_tuple_vector_i32_i32::dtor(this as *mut StatusOrData_tuple_vector_i32_i32);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOr_tuple_u8_ElementOfImplCorpusType {
    pub base: StatusOrData_tuple_u8_ElementOfImplCorpusType,
}

impl rt::Destroy for StatusOr_tuple_u8_ElementOfImplCorpusType {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr_tuple_u8_ElementOfImplCorpusType) {
        StatusOr_tuple_u8_ElementOfImplCorpusType::dtor(this)
    }
}

impl StatusOr_tuple_u8_ElementOfImplCorpusType {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        StatusOrData_tuple_u8_ElementOfImplCorpusType::dtor(this as *mut StatusOrData_tuple_u8_ElementOfImplCorpusType);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOr_tuple_u32 {
    pub base: StatusOrData_tuple_u32,
}

impl rt::Destroy for StatusOr_tuple_u32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr_tuple_u32) { StatusOr_tuple_u32::dtor(this) }
}

impl StatusOr_tuple_u32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StatusOrData_tuple_u32::dtor(this as *mut StatusOrData_tuple_u32); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOr_c69a {
    pub base: StatusOrData_734c,
}

impl rt::Destroy for StatusOr_c69a {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr_c69a) { StatusOr_c69a::dtor(this) }
}

impl StatusOr_c69a {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StatusOrData_734c::dtor(this as *mut StatusOrData_734c); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOr_dac1 {
    pub base: StatusOrData_c786,
}

impl rt::Destroy for StatusOr_dac1 {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr_dac1) { StatusOr_dac1::dtor(this) }
}

impl StatusOr_dac1 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StatusOrData_c786::dtor(this as *mut StatusOrData_c786); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOr_7880 {
    pub base: StatusOrData_abb2,
}

impl rt::Destroy for StatusOr_7880 {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr_7880) { StatusOr_7880::dtor(this) }
}

impl StatusOr_7880 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StatusOrData_abb2::dtor(this as *mut StatusOrData_abb2); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOr_c1d8 {
    pub base: StatusOrData_b605,
}

impl rt::Destroy for StatusOr_c1d8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr_c1d8) { StatusOr_c1d8::dtor(this) }
}

impl StatusOr_c1d8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StatusOrData_b605::dtor(this as *mut StatusOrData_b605); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOr_4eef {
    pub base: StatusOrData_4951,
}

impl rt::Destroy for StatusOr_4eef {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr_4eef) { StatusOr_4eef::dtor(this) }
}

impl StatusOr_4eef {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StatusOrData_4951::dtor(this as *mut StatusOrData_4951); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOr_fbb2 {
    pub base: StatusOrData_f295,
}

impl rt::Destroy for StatusOr_fbb2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr_fbb2) { StatusOr_fbb2::dtor(this) }
}

impl StatusOr_fbb2 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StatusOrData_f295::dtor(this as *mut StatusOrData_f295); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOr_5ea9 {
    pub base: StatusOrData_200a,
}

impl rt::Destroy for StatusOr_5ea9 {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr_5ea9) { StatusOr_5ea9::dtor(this) }
}

impl StatusOr_5ea9 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StatusOrData_200a::dtor(this as *mut StatusOrData_200a); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOr_99e3 {
    pub base: StatusOrData_84c3,
}

impl rt::Destroy for StatusOr_99e3 {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr_99e3) { StatusOr_99e3::dtor(this) }
}

impl StatusOr_99e3 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StatusOrData_84c3::dtor(this as *mut StatusOrData_84c3); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOr_5ffb {
    pub base: StatusOrData_649a,
}

impl rt::Destroy for StatusOr_5ffb {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr_5ffb) { StatusOr_5ffb::dtor(this) }
}

impl StatusOr_5ffb {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StatusOrData_649a::dtor(this as *mut StatusOrData_649a); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOr_3308 {
    pub base: StatusOrData_d9f8,
}

impl rt::Destroy for StatusOr_3308 {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr_3308) { StatusOr_3308::dtor(this) }
}

impl StatusOr_3308 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StatusOrData_d9f8::dtor(this as *mut StatusOrData_d9f8); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOr_068a {
    pub base: StatusOrData_a4c0,
}

impl rt::Destroy for StatusOr_068a {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr_068a) { StatusOr_068a::dtor(this) }
}

impl StatusOr_068a {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StatusOrData_a4c0::dtor(this as *mut StatusOrData_a4c0); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOr_149d {
    pub base: StatusOrData_1348,
}

impl rt::Destroy for StatusOr_149d {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr_149d) { StatusOr_149d::dtor(this) }
}

impl StatusOr_149d {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StatusOrData_1348::dtor(this as *mut StatusOrData_1348); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOr_variant_Flag_Flag {
    pub base: StatusOrData_variant_Flag_Flag,
}

impl rt::Destroy for StatusOr_variant_Flag_Flag {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr_variant_Flag_Flag) { StatusOr_variant_Flag_Flag::dtor(this) }
}

impl StatusOr_variant_Flag_Flag {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        StatusOrData_variant_Flag_Flag::dtor(this as *mut StatusOrData_variant_Flag_Flag);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOr_vector_Edge {
    pub base: StatusOrData_vector_Edge,
}

impl rt::Destroy for StatusOr_vector_Edge {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr_vector_Edge) { StatusOr_vector_Edge::dtor(this) }
}

impl StatusOr_vector_Edge {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StatusOrData_vector_Edge::dtor(this as *mut StatusOrData_vector_Edge); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOr_vector_i32 {
    pub base: StatusOrData_vector_i32,
}

impl rt::Destroy for StatusOr_vector_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr_vector_i32) { StatusOr_vector_i32::dtor(this) }
}

impl StatusOr_vector_i32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StatusOrData_vector_i32::dtor(this as *mut StatusOrData_vector_i32); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOr_vector_string {
    pub base: StatusOrData_vector_string,
}

impl rt::Destroy for StatusOr_vector_string {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr_vector_string) { StatusOr_vector_string::dtor(this) }
}

impl StatusOr_vector_string {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StatusOrData_vector_string::dtor(this as *mut StatusOrData_vector_string); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOr_vector_u8 {
    pub base: StatusOrData_vector_u8,
}

impl rt::Destroy for StatusOr_vector_u8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr_vector_u8) { StatusOr_vector_u8::dtor(this) }
}

impl StatusOr_vector_u8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StatusOrData_vector_u8::dtor(this as *mut StatusOrData_vector_u8); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOr_vector_u16 {
    pub base: StatusOrData_vector_u16,
}

impl rt::Destroy for StatusOr_vector_u16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr_vector_u16) { StatusOr_vector_u16::dtor(this) }
}

impl StatusOr_vector_u16 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StatusOrData_vector_u16::dtor(this as *mut StatusOrData_vector_u16); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOr_u8 {
    pub base: StatusOrData_u8,
}

impl rt::Destroy for StatusOr_u8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr_u8) { StatusOr_u8::dtor(this) }
}

impl StatusOr_u8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StatusOrData_u8::dtor(this as *mut StatusOrData_u8); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOr_u32 {
    pub base: StatusOrData_u32,
}

impl rt::Destroy for StatusOr_u32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr_u32) { StatusOr_u32::dtor(this) }
}

impl StatusOr_u32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StatusOrData_u32::dtor(this as *mut StatusOrData_u32); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOr_usize {
    pub base: StatusOrData_usize,
}

impl rt::Destroy for StatusOr_usize {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr_usize) { StatusOr_usize::dtor(this) }
}

impl StatusOr_usize {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StatusOrData_usize::dtor(this as *mut StatusOrData_usize); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOr_u16 {
    pub base: StatusOrData_u16,
}

impl rt::Destroy for StatusOr_u16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr_u16) { StatusOr_u16::dtor(this) }
}

impl StatusOr_u16 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StatusOrData_u16::dtor(this as *mut StatusOrData_u16); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOr_Flag {
    pub base: StatusOrData_Flag,
}

impl rt::Destroy for StatusOr_Flag {
    #[inline(always)]
    unsafe fn destroy(this: *mut StatusOr_Flag) { StatusOr_Flag::dtor(this) }
}

impl StatusOr_Flag {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StatusOrData_Flag::dtor(this as *mut StatusOrData_Flag); }
}

impl StatusOr_RemoteFile_ptr {
    #[inline]
    pub unsafe fn ctor_LocalRemoteFile_ptr_0(this: *mut Self, other: *mut StatusOr_LocalRemoteFile_ptr) {
        StatusOrData_RemoteFile_ptr::ctor_LocalRemoteFile_ptr(
            this as *mut StatusOrData_RemoteFile_ptr,
            other as *mut StatusOrData_LocalRemoteFile_ptr,
        );
    }
}

impl StatusOr_optional_string {
    #[inline]
    pub unsafe fn ctor_string_0(this: *mut Self, other: *mut StatusOr_string) {
        StatusOrData_optional_string::ctor_string(
            this as *mut StatusOrData_optional_string,
            other as *mut StatusOrData_string,
        );
    }
}

impl StatusOr_Duration {
    // Constructs a new `absl::StatusOr<T>` with a non-ok status. After calling
    // this constructor, `this->ok()` will be `false` and calls to `value()` will
    // crash, or produce an exception if exceptions are enabled.
    //
    // The constructor also takes any type `U` that is convertible to
    // `absl::Status`. This constructor is explicit if an only if `U` is not of
    // type `absl::Status` and the conversion from `U` to `Status` is explicit.
    //
    // REQUIRES: !Status(std::forward<U>(v)).ok(). This requirement is DCHECKed.
    // In optimized builds, passing absl::OkStatus() here will have the effect
    // of passing absl::StatusCode::kInternal as a fallback.
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        StatusOrData_Duration::ctor_Status_0(this as *mut StatusOrData_Duration, v);
    }
}

impl StatusOr_Time {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        StatusOrData_Time::ctor_Status_0(this as *mut StatusOrData_Time, v);
    }
}

impl StatusOr_bool {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        StatusOrData_bool::ctor_Status_0(this as *mut StatusOrData_bool, v);
    }

    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        StatusOrData_bool::ctor_const_Status_0(this as *mut StatusOrData_bool, v);
    }
}

impl StatusOr_i8 {
    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        StatusOrData_i8::ctor_const_Status_0(this as *mut StatusOrData_i8, v);
    }
}

impl StatusOr_f64 {
    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        StatusOrData_f64::ctor_const_Status_0(this as *mut StatusOrData_f64, v);
    }
}

impl StatusOr_LocalRemoteFile_ptr {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        StatusOrData_LocalRemoteFile_ptr::ctor_Status_0(this as *mut StatusOrData_LocalRemoteFile_ptr, v);
    }
}

impl StatusOr_Configuration {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        StatusOrData_Configuration::ctor_Status_0(this as *mut StatusOrData_Configuration, v);
    }
}

impl StatusOr_CopyableAny {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        StatusOrData_CopyableAny::ctor_Status_0(this as *mut StatusOrData_CopyableAny, v);
    }

    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        StatusOrData_CopyableAny::ctor_const_Status_0(this as *mut StatusOrData_CopyableAny, v);
    }
}

impl StatusOr_ElementOfImplCorpusType {
    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        StatusOrData_ElementOfImplCorpusType::ctor_const_Status_0(this as *mut StatusOrData_ElementOfImplCorpusType, v);
    }
}

impl StatusOr_InputFileComponents {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        StatusOrData_InputFileComponents::ctor_Status_0(this as *mut StatusOrData_InputFileComponents, v);
    }
}

impl StatusOr_TimeBudgetType {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        StatusOrData_TimeBudgetType::ctor_Status_0(this as *mut StatusOrData_TimeBudgetType, v);
    }
}

impl StatusOr_ASTNode {
    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        StatusOrData_ASTNode::ctor_const_Status_0(this as *mut StatusOrData_ASTNode, v);
    }
}

impl StatusOr_i32 {
    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        StatusOrData_i32::ctor_const_Status_0(this as *mut StatusOrData_i32, v);
    }
}

impl StatusOr_isize {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        StatusOrData_isize::ctor_Status_0(this as *mut StatusOrData_isize, v);
    }
}

impl StatusOr_array_i32_4 {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        StatusOrData_array_i32_4::ctor_Status_0(this as *mut StatusOrData_array_i32_4, v);
    }

    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        StatusOrData_array_i32_4::ctor_const_Status_0(this as *mut StatusOrData_array_i32_4, v);
    }
}

impl StatusOr_array_u8_16 {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        StatusOrData_array_u8_16::ctor_Status_0(this as *mut StatusOrData_array_u8_16, v);
    }

    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        StatusOrData_array_u8_16::ctor_const_Status_0(this as *mut StatusOrData_array_u8_16, v);
    }
}

impl StatusOr_list_CopyableAny {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        StatusOrData_list_CopyableAny::ctor_Status_0(this as *mut StatusOrData_list_CopyableAny, v);
    }

    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        StatusOrData_list_CopyableAny::ctor_const_Status_0(this as *mut StatusOrData_list_CopyableAny, v);
    }
}

impl StatusOr_list_ElementOfImplCorpusType {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        StatusOrData_list_ElementOfImplCorpusType::ctor_Status_0(
            this as *mut StatusOrData_list_ElementOfImplCorpusType,
            v,
        );
    }

    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        StatusOrData_list_ElementOfImplCorpusType::ctor_const_Status_0(
            this as *mut StatusOrData_list_ElementOfImplCorpusType,
            v,
        );
    }
}

impl StatusOr_list_i32 {
    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        StatusOrData_list_i32::ctor_const_Status_0(this as *mut StatusOrData_list_i32, v);
    }
}

impl StatusOr_list_tuple_i8 {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        StatusOrData_list_tuple_i8::ctor_Status_0(this as *mut StatusOrData_list_tuple_i8, v);
    }

    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        StatusOrData_list_tuple_i8::ctor_const_Status_0(this as *mut StatusOrData_list_tuple_i8, v);
    }
}

impl StatusOr_47b1 {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        StatusOrData_e9d9::ctor_Status_0(this as *mut StatusOrData_e9d9, v);
    }

    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        StatusOrData_e9d9::ctor_const_Status_0(this as *mut StatusOrData_e9d9, v);
    }
}

impl StatusOr_4c5d {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        StatusOrData_8bf5::ctor_Status_0(this as *mut StatusOrData_8bf5, v);
    }

    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        StatusOrData_8bf5::ctor_const_Status_0(this as *mut StatusOrData_8bf5, v);
    }
}

impl StatusOr_3c9e {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        StatusOrData_a33b::ctor_Status_0(this as *mut StatusOrData_a33b, v);
    }

    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        StatusOrData_a33b::ctor_const_Status_0(this as *mut StatusOrData_a33b, v);
    }
}

impl StatusOr_list_tuple_string_CopyableAny {
    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        StatusOrData_list_tuple_string_CopyableAny::ctor_const_Status_0(
            this as *mut StatusOrData_list_tuple_string_CopyableAny,
            v,
        );
    }
}

impl StatusOr_abb4 {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        StatusOrData_1883::ctor_Status_0(this as *mut StatusOrData_1883, v);
    }

    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        StatusOrData_1883::ctor_const_Status_0(this as *mut StatusOrData_1883, v);
    }
}

impl StatusOr_bba2 {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        StatusOrData_3adf::ctor_Status_0(this as *mut StatusOrData_3adf, v);
    }

    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        StatusOrData_3adf::ctor_const_Status_0(this as *mut StatusOrData_3adf, v);
    }
}

impl StatusOr_66a2 {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        StatusOrData_8ff4::ctor_Status_0(this as *mut StatusOrData_8ff4, v);
    }

    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        StatusOrData_8ff4::ctor_const_Status_0(this as *mut StatusOrData_8ff4, v);
    }
}

impl StatusOr_bd8f {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        StatusOrData_4fe9::ctor_Status_0(this as *mut StatusOrData_4fe9, v);
    }

    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        StatusOrData_4fe9::ctor_const_Status_0(this as *mut StatusOrData_4fe9, v);
    }
}

impl StatusOr_bec1 {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        StatusOrData_0fc0::ctor_Status_0(this as *mut StatusOrData_0fc0, v);
    }

    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        StatusOrData_0fc0::ctor_const_Status_0(this as *mut StatusOrData_0fc0, v);
    }
}

impl StatusOr_81aa {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        StatusOrData_ef8a::ctor_Status_0(this as *mut StatusOrData_ef8a, v);
    }

    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        StatusOrData_ef8a::ctor_const_Status_0(this as *mut StatusOrData_ef8a, v);
    }
}

impl StatusOr_optional_string {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        StatusOrData_optional_string::ctor_Status_0(this as *mut StatusOrData_optional_string, v);
    }
}

impl StatusOr_string {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        StatusOrData_string::ctor_Status_0(this as *mut StatusOrData_string, v);
    }

    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        StatusOrData_string::ctor_const_Status_0(this as *mut StatusOrData_string, v);
    }
}

impl StatusOr_string_view {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        StatusOrData_string_view::ctor_Status_0(this as *mut StatusOrData_string_view, v);
    }
}

impl StatusOr_tuple_bool {
    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        StatusOrData_tuple_bool::ctor_const_Status_0(this as *mut StatusOrData_tuple_bool, v);
    }
}

impl StatusOr_tuple_i8 {
    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        StatusOrData_tuple_i8::ctor_const_Status_0(this as *mut StatusOrData_tuple_i8, v);
    }
}

impl StatusOr_tuple_f64 {
    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        StatusOrData_tuple_f64::ctor_const_Status_0(this as *mut StatusOrData_tuple_f64, v);
    }
}

impl StatusOr_2655 {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        StatusOrData_22d6::ctor_Status_0(this as *mut StatusOrData_22d6, v);
    }

    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        StatusOrData_22d6::ctor_const_Status_0(this as *mut StatusOrData_22d6, v);
    }
}

impl StatusOr_4dbb {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        StatusOrData_61d8::ctor_Status_0(this as *mut StatusOrData_61d8, v);
    }

    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        StatusOrData_61d8::ctor_const_Status_0(this as *mut StatusOrData_61d8, v);
    }
}

impl StatusOr_tuple_CopyableAny_CopyableAny {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        StatusOrData_tuple_CopyableAny_CopyableAny::ctor_Status_0(
            this as *mut StatusOrData_tuple_CopyableAny_CopyableAny,
            v,
        );
    }

    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        StatusOrData_tuple_CopyableAny_CopyableAny::ctor_const_Status_0(
            this as *mut StatusOrData_tuple_CopyableAny_CopyableAny,
            v,
        );
    }
}

impl StatusOr_tuple_CopyableAny {
    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        StatusOrData_tuple_CopyableAny::ctor_const_Status_0(this as *mut StatusOrData_tuple_CopyableAny, v);
    }
}

impl StatusOr_e147 {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        StatusOrData_54e9::ctor_Status_0(this as *mut StatusOrData_54e9, v);
    }

    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        StatusOrData_54e9::ctor_const_Status_0(this as *mut StatusOrData_54e9, v);
    }
}

impl StatusOr_103a {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        StatusOrData_d33b::ctor_Status_0(this as *mut StatusOrData_d33b, v);
    }

    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        StatusOrData_d33b::ctor_const_Status_0(this as *mut StatusOrData_d33b, v);
    }
}

impl StatusOr_3fb6 {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        StatusOrData_02ea::ctor_Status_0(this as *mut StatusOrData_02ea, v);
    }

    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        StatusOrData_02ea::ctor_const_Status_0(this as *mut StatusOrData_02ea, v);
    }
}

impl StatusOr_6ff8 {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        StatusOrData_2ad4::ctor_Status_0(this as *mut StatusOrData_2ad4, v);
    }

    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        StatusOrData_2ad4::ctor_const_Status_0(this as *mut StatusOrData_2ad4, v);
    }
}

impl StatusOr_8702 {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        StatusOrData_93ba::ctor_Status_0(this as *mut StatusOrData_93ba, v);
    }

    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        StatusOrData_93ba::ctor_const_Status_0(this as *mut StatusOrData_93ba, v);
    }
}

impl StatusOr_cd92 {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        StatusOrData_0887::ctor_Status_0(this as *mut StatusOrData_0887, v);
    }

    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        StatusOrData_0887::ctor_const_Status_0(this as *mut StatusOrData_0887, v);
    }
}

impl StatusOr_f401 {
    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        StatusOrData_1829::ctor_const_Status_0(this as *mut StatusOrData_1829, v);
    }
}

impl StatusOr_6f44 {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        StatusOrData_a675::ctor_Status_0(this as *mut StatusOrData_a675, v);
    }

    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        StatusOrData_a675::ctor_const_Status_0(this as *mut StatusOrData_a675, v);
    }
}

impl StatusOr_e584 {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        StatusOrData_7b8a::ctor_Status_0(this as *mut StatusOrData_7b8a, v);
    }

    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        StatusOrData_7b8a::ctor_const_Status_0(this as *mut StatusOrData_7b8a, v);
    }
}

impl StatusOr_tuple_ElementOfImplCorpusType_u8 {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        StatusOrData_tuple_ElementOfImplCorpusType_u8::ctor_Status_0(
            this as *mut StatusOrData_tuple_ElementOfImplCorpusType_u8,
            v,
        );
    }

    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        StatusOrData_tuple_ElementOfImplCorpusType_u8::ctor_const_Status_0(
            this as *mut StatusOrData_tuple_ElementOfImplCorpusType_u8,
            v,
        );
    }
}

impl StatusOr_tuple_ElementOfImplCorpusType {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        StatusOrData_tuple_ElementOfImplCorpusType::ctor_Status_0(
            this as *mut StatusOrData_tuple_ElementOfImplCorpusType,
            v,
        );
    }

    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        StatusOrData_tuple_ElementOfImplCorpusType::ctor_const_Status_0(
            this as *mut StatusOrData_tuple_ElementOfImplCorpusType,
            v,
        );
    }
}

impl StatusOr_84ae {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        StatusOrData_d8f2::ctor_Status_0(this as *mut StatusOrData_d8f2, v);
    }

    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        StatusOrData_d8f2::ctor_const_Status_0(this as *mut StatusOrData_d8f2, v);
    }
}

impl StatusOr_tuple_i32_i32_tuple_i32 {
    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        StatusOrData_tuple_i32_i32_tuple_i32::ctor_const_Status_0(this as *mut StatusOrData_tuple_i32_i32_tuple_i32, v);
    }
}

impl StatusOr_tuple_i32_i32_vector_u8_bool {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        StatusOrData_tuple_i32_i32_vector_u8_bool::ctor_Status_0(
            this as *mut StatusOrData_tuple_i32_i32_vector_u8_bool,
            v,
        );
    }

    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        StatusOrData_tuple_i32_i32_vector_u8_bool::ctor_const_Status_0(
            this as *mut StatusOrData_tuple_i32_i32_vector_u8_bool,
            v,
        );
    }
}

impl StatusOr_tuple_i32_i32_vector_u8 {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        StatusOrData_tuple_i32_i32_vector_u8::ctor_Status_0(this as *mut StatusOrData_tuple_i32_i32_vector_u8, v);
    }

    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        StatusOrData_tuple_i32_i32_vector_u8::ctor_const_Status_0(this as *mut StatusOrData_tuple_i32_i32_vector_u8, v);
    }
}

impl StatusOr_tuple_i32 {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        StatusOrData_tuple_i32::ctor_Status_0(this as *mut StatusOrData_tuple_i32, v);
    }

    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        StatusOrData_tuple_i32::ctor_const_Status_0(this as *mut StatusOrData_tuple_i32, v);
    }
}

impl StatusOr_tuple_array_i32_4 {
    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        StatusOrData_tuple_array_i32_4::ctor_const_Status_0(this as *mut StatusOrData_tuple_array_i32_4, v);
    }
}

impl StatusOr_tuple_list_CopyableAny {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        StatusOrData_tuple_list_CopyableAny::ctor_Status_0(this as *mut StatusOrData_tuple_list_CopyableAny, v);
    }

    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        StatusOrData_tuple_list_CopyableAny::ctor_const_Status_0(this as *mut StatusOrData_tuple_list_CopyableAny, v);
    }
}

impl StatusOr_tuple_list_i32_list_i32 {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        StatusOrData_tuple_list_i32_list_i32::ctor_Status_0(this as *mut StatusOrData_tuple_list_i32_list_i32, v);
    }

    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        StatusOrData_tuple_list_i32_list_i32::ctor_const_Status_0(this as *mut StatusOrData_tuple_list_i32_list_i32, v);
    }
}

impl StatusOr_7747 {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        StatusOrData_b75c::ctor_Status_0(this as *mut StatusOrData_b75c, v);
    }

    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        StatusOrData_b75c::ctor_const_Status_0(this as *mut StatusOrData_b75c, v);
    }
}

impl StatusOr_1a1c {
    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        StatusOrData_38c8::ctor_const_Status_0(this as *mut StatusOrData_38c8, v);
    }
}

impl StatusOr_f579 {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        StatusOrData_2152::ctor_Status_0(this as *mut StatusOrData_2152, v);
    }

    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        StatusOrData_2152::ctor_const_Status_0(this as *mut StatusOrData_2152, v);
    }
}

impl StatusOr_ddc9 {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        StatusOrData_a861::ctor_Status_0(this as *mut StatusOrData_a861, v);
    }

    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        StatusOrData_a861::ctor_const_Status_0(this as *mut StatusOrData_a861, v);
    }
}

impl StatusOr_d821 {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        StatusOrData_da2f::ctor_Status_0(this as *mut StatusOrData_da2f, v);
    }

    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        StatusOrData_da2f::ctor_const_Status_0(this as *mut StatusOrData_da2f, v);
    }
}

impl StatusOr_bae4 {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        StatusOrData_61c5::ctor_Status_0(this as *mut StatusOrData_61c5, v);
    }

    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        StatusOrData_61c5::ctor_const_Status_0(this as *mut StatusOrData_61c5, v);
    }
}

impl StatusOr_6a39 {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        StatusOrData_8bd2::ctor_Status_0(this as *mut StatusOrData_8bd2, v);
    }

    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        StatusOrData_8bd2::ctor_const_Status_0(this as *mut StatusOrData_8bd2, v);
    }
}

impl StatusOr_tuple_string_CopyableAny {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        StatusOrData_tuple_string_CopyableAny::ctor_Status_0(this as *mut StatusOrData_tuple_string_CopyableAny, v);
    }

    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        StatusOrData_tuple_string_CopyableAny::ctor_const_Status_0(
            this as *mut StatusOrData_tuple_string_CopyableAny,
            v,
        );
    }
}

impl StatusOr_tuple_string_string {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        StatusOrData_tuple_string_string::ctor_Status_0(this as *mut StatusOrData_tuple_string_string, v);
    }

    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        StatusOrData_tuple_string_string::ctor_const_Status_0(this as *mut StatusOrData_tuple_string_string, v);
    }
}

impl StatusOr_tuple_string {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        StatusOrData_tuple_string::ctor_Status_0(this as *mut StatusOrData_tuple_string, v);
    }

    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        StatusOrData_tuple_string::ctor_const_Status_0(this as *mut StatusOrData_tuple_string, v);
    }
}

impl StatusOr_6dbf {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        StatusOrData_4917::ctor_Status_0(this as *mut StatusOrData_4917, v);
    }

    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        StatusOrData_4917::ctor_const_Status_0(this as *mut StatusOrData_4917, v);
    }
}

impl StatusOr_tuple_tuple_CopyableAny {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        StatusOrData_tuple_tuple_CopyableAny::ctor_Status_0(this as *mut StatusOrData_tuple_tuple_CopyableAny, v);
    }

    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        StatusOrData_tuple_tuple_CopyableAny::ctor_const_Status_0(this as *mut StatusOrData_tuple_tuple_CopyableAny, v);
    }
}

impl StatusOr_5edc {
    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        StatusOrData_4cde::ctor_const_Status_0(this as *mut StatusOrData_4cde, v);
    }
}

impl StatusOr_4693 {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        StatusOrData_531b::ctor_Status_0(this as *mut StatusOrData_531b, v);
    }

    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        StatusOrData_531b::ctor_const_Status_0(this as *mut StatusOrData_531b, v);
    }
}

impl StatusOr_14a7 {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        StatusOrData_599d::ctor_Status_0(this as *mut StatusOrData_599d, v);
    }

    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        StatusOrData_599d::ctor_const_Status_0(this as *mut StatusOrData_599d, v);
    }
}

impl StatusOr_feb7 {
    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        StatusOrData_ca90::ctor_const_Status_0(this as *mut StatusOrData_ca90, v);
    }
}

impl StatusOr_4d45 {
    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        StatusOrData_5e16::ctor_const_Status_0(this as *mut StatusOrData_5e16, v);
    }
}

impl StatusOr_00e4 {
    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        StatusOrData_7948::ctor_const_Status_0(this as *mut StatusOrData_7948, v);
    }
}

impl StatusOr_e301 {
    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        StatusOrData_7c58::ctor_const_Status_0(this as *mut StatusOrData_7c58, v);
    }
}

impl StatusOr_02d2 {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        StatusOrData_6770::ctor_Status_0(this as *mut StatusOrData_6770, v);
    }

    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        StatusOrData_6770::ctor_const_Status_0(this as *mut StatusOrData_6770, v);
    }
}

impl StatusOr_tuple_variant_Flag_Flag {
    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        StatusOrData_tuple_variant_Flag_Flag::ctor_const_Status_0(this as *mut StatusOrData_tuple_variant_Flag_Flag, v);
    }
}

impl StatusOr_tuple_vector_i32_i32 {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        StatusOrData_tuple_vector_i32_i32::ctor_Status_0(this as *mut StatusOrData_tuple_vector_i32_i32, v);
    }

    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        StatusOrData_tuple_vector_i32_i32::ctor_const_Status_0(this as *mut StatusOrData_tuple_vector_i32_i32, v);
    }
}

impl StatusOr_tuple_u8_ElementOfImplCorpusType {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        StatusOrData_tuple_u8_ElementOfImplCorpusType::ctor_Status_0(
            this as *mut StatusOrData_tuple_u8_ElementOfImplCorpusType,
            v,
        );
    }

    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        StatusOrData_tuple_u8_ElementOfImplCorpusType::ctor_const_Status_0(
            this as *mut StatusOrData_tuple_u8_ElementOfImplCorpusType,
            v,
        );
    }
}

impl StatusOr_tuple_u32 {
    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        StatusOrData_tuple_u32::ctor_const_Status_0(this as *mut StatusOrData_tuple_u32, v);
    }
}

impl StatusOr_c69a {
    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        StatusOrData_734c::ctor_const_Status_0(this as *mut StatusOrData_734c, v);
    }
}

impl StatusOr_dac1 {
    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        StatusOrData_c786::ctor_const_Status_0(this as *mut StatusOrData_c786, v);
    }
}

impl StatusOr_7880 {
    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        StatusOrData_abb2::ctor_const_Status_0(this as *mut StatusOrData_abb2, v);
    }
}

impl StatusOr_c1d8 {
    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        StatusOrData_b605::ctor_const_Status_0(this as *mut StatusOrData_b605, v);
    }
}

impl StatusOr_4eef {
    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        StatusOrData_4951::ctor_const_Status_0(this as *mut StatusOrData_4951, v);
    }
}

impl StatusOr_fbb2 {
    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        StatusOrData_f295::ctor_const_Status_0(this as *mut StatusOrData_f295, v);
    }
}

impl StatusOr_5ea9 {
    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        StatusOrData_200a::ctor_const_Status_0(this as *mut StatusOrData_200a, v);
    }
}

impl StatusOr_99e3 {
    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        StatusOrData_84c3::ctor_const_Status_0(this as *mut StatusOrData_84c3, v);
    }
}

impl StatusOr_5ffb {
    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        StatusOrData_649a::ctor_const_Status_0(this as *mut StatusOrData_649a, v);
    }
}

impl StatusOr_3308 {
    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        StatusOrData_d9f8::ctor_const_Status_0(this as *mut StatusOrData_d9f8, v);
    }
}

impl StatusOr_068a {
    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        StatusOrData_a4c0::ctor_const_Status_0(this as *mut StatusOrData_a4c0, v);
    }
}

impl StatusOr_149d {
    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        StatusOrData_1348::ctor_const_Status_0(this as *mut StatusOrData_1348, v);
    }
}

impl StatusOr_variant_Flag_Flag {
    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        StatusOrData_variant_Flag_Flag::ctor_const_Status_0(this as *mut StatusOrData_variant_Flag_Flag, v);
    }
}

impl StatusOr_vector_Edge {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        StatusOrData_vector_Edge::ctor_Status_0(this as *mut StatusOrData_vector_Edge, v);
    }

    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        StatusOrData_vector_Edge::ctor_const_Status_0(this as *mut StatusOrData_vector_Edge, v);
    }
}

impl StatusOr_vector_i32 {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        StatusOrData_vector_i32::ctor_Status_0(this as *mut StatusOrData_vector_i32, v);
    }

    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        StatusOrData_vector_i32::ctor_const_Status_0(this as *mut StatusOrData_vector_i32, v);
    }
}

impl StatusOr_vector_string {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        StatusOrData_vector_string::ctor_Status_0(this as *mut StatusOrData_vector_string, v);
    }
}

impl StatusOr_vector_u8 {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        StatusOrData_vector_u8::ctor_Status_0(this as *mut StatusOrData_vector_u8, v);
    }

    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        StatusOrData_vector_u8::ctor_const_Status_0(this as *mut StatusOrData_vector_u8, v);
    }
}

impl StatusOr_vector_u16 {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        StatusOrData_vector_u16::ctor_Status_0(this as *mut StatusOrData_vector_u16, v);
    }

    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        StatusOrData_vector_u16::ctor_const_Status_0(this as *mut StatusOrData_vector_u16, v);
    }
}

impl StatusOr_u8 {
    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        StatusOrData_u8::ctor_const_Status_0(this as *mut StatusOrData_u8, v);
    }
}

impl StatusOr_u32 {
    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        StatusOrData_u32::ctor_const_Status_0(this as *mut StatusOrData_u32, v);
    }
}

impl StatusOr_usize {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        StatusOrData_usize::ctor_Status_0(this as *mut StatusOrData_usize, v);
    }
}

impl StatusOr_u16 {
    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        StatusOrData_u16::ctor_const_Status_0(this as *mut StatusOrData_u16, v);
    }
}

impl StatusOr_Flag {
    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        StatusOrData_Flag::ctor_const_Status_0(this as *mut StatusOrData_Flag, v);
    }
}

impl StatusOr_Duration {
    // Constructs the inner value `T` in-place using the provided args, using the
    // `T(U)` (direct-initialization) constructor. This constructor is only valid
    // if `T` can be constructed from a `U`. Can accept move or copy constructors.
    //
    // This constructor is explicit if `U` is not convertible to `T`. To avoid
    // ambiguity, this constructor is disabled if `U` is a `StatusOr<J>`, where
    // `J` is convertible to `T`.
    #[inline]
    pub unsafe fn ctor_Duration_0(this: *mut Self, u: Duration) { Self::ctor_Duration(this, in_place, u); }
}

impl StatusOr_Time {
    #[inline]
    pub unsafe fn ctor_Time_0(this: *mut Self, u: Time) { Self::ctor_Time(this, in_place, u); }
}

impl StatusOr_bool {
    #[inline]
    pub unsafe fn ctor_bool_0(this: *mut Self, u: bool) { Self::ctor_bool(this, in_place, u); }
}

impl StatusOr_i8 {
    #[inline]
    pub unsafe fn ctor_i8_0(this: *mut Self, u: i8) { Self::ctor_i8(this, in_place, u); }
}

impl StatusOr_f64 {
    #[inline]
    pub unsafe fn ctor_f64_0(this: *mut Self, u: f64) { Self::ctor_f64(this, in_place, u); }
}

impl StatusOr_LocalRemoteFile_ptr {
    #[inline]
    pub unsafe fn ctor_LocalRemoteFile_ptr_0(this: *mut Self, u: *mut LocalRemoteFile) {
        Self::ctor_LocalRemoteFile_ptr(this, in_place, u);
    }
}

impl StatusOr_Configuration {
    #[inline]
    pub unsafe fn ctor_Configuration_0(this: *mut Self, u: *mut Configuration) {
        Self::ctor_Configuration(this, in_place, u);
    }
}

impl StatusOr_CopyableAny {
    #[inline]
    pub unsafe fn ctor_CopyableAny_ref_0(this: *mut Self, u: *mut CopyableAny) {
        Self::ctor_CopyableAny_ref(this, in_place, u);
    }

    #[inline]
    pub unsafe fn ctor_CopyableAny_0(this: *mut Self, u: *mut CopyableAny) {
        Self::ctor_CopyableAny(this, in_place, u);
    }
}

impl StatusOr_ElementOfImplCorpusType {
    #[inline]
    pub unsafe fn ctor_ElementOfImplCorpusType_0(this: *mut Self, u: ElementOfImplCorpusType) {
        Self::ctor_ElementOfImplCorpusType(this, in_place, u);
    }
}

impl StatusOr_InputFileComponents {
    #[inline]
    pub unsafe fn ctor_InputFileComponents_0(this: *mut Self, u: *mut InputFileComponents) {
        Self::ctor_InputFileComponents(this, in_place, u);
    }
}

impl StatusOr_TimeBudgetType {
    #[inline]
    pub unsafe fn ctor_TimeBudgetType_0(this: *mut Self, u: TimeBudgetType) {
        Self::ctor_TimeBudgetType(this, in_place, u);
    }
}

impl StatusOr_ASTNode {
    #[inline]
    pub unsafe fn ctor_ASTNode_0(this: *mut Self, u: *mut ASTNode) { Self::ctor_ASTNode(this, in_place, u); }
}

impl StatusOr_i32 {
    #[inline]
    pub unsafe fn ctor_i32_0(this: *mut Self, u: i32) { Self::ctor_i32(this, in_place, u); }
}

impl StatusOr_isize {
    #[inline]
    pub unsafe fn ctor_const_isize_0(this: *mut Self, u: isize) { Self::ctor_const_isize(this, in_place, u); }
}

impl StatusOr_array_i32_4 {
    #[inline]
    pub unsafe fn ctor_array_i32_4_0(this: *mut Self, u: array_i32_4) { Self::ctor_array_i32_4(this, in_place, u); }
}

impl StatusOr_array_u8_16 {
    #[inline]
    pub unsafe fn ctor_array_u8_16_0(this: *mut Self, u: array_u8_16) { Self::ctor_array_u8_16(this, in_place, u); }
}

impl StatusOr_list_CopyableAny {
    #[inline]
    pub unsafe fn ctor_list_CopyableAny_0(this: *mut Self, u: *mut list_CopyableAny) {
        Self::ctor_list_CopyableAny(this, in_place, u);
    }
}

impl StatusOr_list_ElementOfImplCorpusType {
    #[inline]
    pub unsafe fn ctor_list_ElementOfImplCorpusType_0(this: *mut Self, u: *mut list_ElementOfImplCorpusType) {
        Self::ctor_list_ElementOfImplCorpusType(this, in_place, u);
    }
}

impl StatusOr_list_i32 {
    #[inline]
    pub unsafe fn ctor_list_i32_0(this: *mut Self, u: *mut list_i32) { Self::ctor_list_i32(this, in_place, u); }
}

impl StatusOr_list_tuple_i8 {
    #[inline]
    pub unsafe fn ctor_list_tuple_i8_0(this: *mut Self, u: *mut list_tuple_i8) {
        Self::ctor_list_tuple_i8(this, in_place, u);
    }
}

impl StatusOr_47b1 {
    #[inline]
    pub unsafe fn ctor_522c(this: *mut Self, u: *mut list_db77) { Self::ctor_b518(this, in_place, u); }
}

impl StatusOr_4c5d {
    #[inline]
    pub unsafe fn ctor_af32(this: *mut Self, u: *mut list_tuple_ElementOfImplCorpusType_u8) {
        Self::ctor_56f0(this, in_place, u);
    }
}

impl StatusOr_3c9e {
    #[inline]
    pub unsafe fn ctor_751d(this: *mut Self, u: *mut list_6dd3) { Self::ctor_4fe4(this, in_place, u); }
}

impl StatusOr_list_tuple_string_CopyableAny {
    #[inline]
    pub unsafe fn ctor_list_tuple_string_CopyableAny_0(this: *mut Self, u: *mut list_tuple_string_CopyableAny) {
        Self::ctor_list_tuple_string_CopyableAny(this, in_place, u);
    }
}

impl StatusOr_abb4 {
    #[inline]
    pub unsafe fn ctor_8b2f(this: *mut Self, u: *mut list_ff33) { Self::ctor_18f7(this, in_place, u); }
}

impl StatusOr_bba2 {
    #[inline]
    pub unsafe fn ctor_f69f(this: *mut Self, u: *mut list_98dd) { Self::ctor_7e85(this, in_place, u); }
}

impl StatusOr_66a2 {
    #[inline]
    pub unsafe fn ctor_30cd(this: *mut Self, u: *mut list_c7b7) { Self::ctor_15de(this, in_place, u); }
}

impl StatusOr_bd8f {
    #[inline]
    pub unsafe fn ctor_745b(this: *mut Self, u: *mut list_c801) { Self::ctor_74d4(this, in_place, u); }
}

impl StatusOr_bec1 {
    #[inline]
    pub unsafe fn ctor_8ba5(this: *mut Self, u: *mut list_tuple_u8_ElementOfImplCorpusType) {
        Self::ctor_d2de(this, in_place, u);
    }
}

impl StatusOr_81aa {
    #[inline]
    pub unsafe fn ctor_86da(this: *mut Self, u: *mut list_24c3) { Self::ctor_173b(this, in_place, u); }
}

impl StatusOr_optional_string {
    #[inline]
    pub unsafe fn ctor_nullopt_t_ref_0(this: *mut Self, u: nullopt_t) { Self::ctor_nullopt_t_ref(this, in_place, u); }
}

impl StatusOr_string {
    #[inline]
    pub unsafe fn ctor_string_0(this: *mut Self, u: *mut string) { Self::ctor_string(this, in_place, u); }
}

impl StatusOr_string_view {
    #[inline]
    pub unsafe fn ctor_i8_array_ref_0(this: *mut Self, u: *const [i8; 12]) {
        Self::ctor_i8_array_ref(this, in_place, u);
    }

    #[inline]
    pub unsafe fn ctor_string_view_ref_0(this: *mut Self, u: string_view) {
        Self::ctor_string_view_ref(this, in_place, u);
    }

    #[inline]
    pub unsafe fn ctor_string_view_0(this: *mut Self, u: string_view) { Self::ctor_string_view(this, in_place, u); }
}

impl StatusOr_tuple_bool {
    #[inline]
    pub unsafe fn ctor_tuple_bool_0(this: *mut Self, u: tuple_bool) { Self::ctor_tuple_bool(this, in_place, u); }
}

impl StatusOr_tuple_i8 {
    #[inline]
    pub unsafe fn ctor_tuple_i8_0(this: *mut Self, u: tuple_i8) { Self::ctor_tuple_i8(this, in_place, u); }
}

impl StatusOr_tuple_f64 {
    #[inline]
    pub unsafe fn ctor_tuple_f64_0(this: *mut Self, u: tuple_f64) { Self::ctor_tuple_f64(this, in_place, u); }
}

impl StatusOr_2655 {
    #[inline]
    pub unsafe fn ctor_7d09(this: *mut Self, u: *mut tuple_CopyableAny_7dda) { Self::ctor_5225(this, in_place, u); }
}

impl StatusOr_4dbb {
    #[inline]
    pub unsafe fn ctor_16d2(this: *mut Self, u: *mut tuple_CopyableAny_aefe) { Self::ctor_f1c1(this, in_place, u); }
}

impl StatusOr_tuple_CopyableAny_CopyableAny {
    #[inline]
    pub unsafe fn ctor_tuple_CopyableAny_CopyableAny_0(this: *mut Self, u: *mut tuple_CopyableAny_CopyableAny) {
        Self::ctor_tuple_CopyableAny_CopyableAny(this, in_place, u);
    }
}

impl StatusOr_tuple_CopyableAny {
    #[inline]
    pub unsafe fn ctor_tuple_CopyableAny_0(this: *mut Self, u: *mut tuple_CopyableAny) {
        Self::ctor_tuple_CopyableAny(this, in_place, u);
    }
}

impl StatusOr_e147 {
    #[inline]
    pub unsafe fn ctor_1cf8(this: *mut Self, u: *mut tuple_b38f) { Self::ctor_32a2(this, in_place, u); }
}

impl StatusOr_103a {
    #[inline]
    pub unsafe fn ctor_3b4d(this: *mut Self, u: *mut tuple_1705) { Self::ctor_21b5(this, in_place, u); }
}

impl StatusOr_3fb6 {
    #[inline]
    pub unsafe fn ctor_031a(this: *mut Self, u: *mut tuple_c20e) { Self::ctor_7faf(this, in_place, u); }
}

impl StatusOr_6ff8 {
    #[inline]
    pub unsafe fn ctor_174e(this: *mut Self, u: *mut tuple_5abf) { Self::ctor_daea(this, in_place, u); }
}

impl StatusOr_8702 {
    #[inline]
    pub unsafe fn ctor_e0b4(this: *mut Self, u: *mut tuple_8723) { Self::ctor_ebf8(this, in_place, u); }
}

impl StatusOr_cd92 {
    #[inline]
    pub unsafe fn ctor_faf8(this: *mut Self, u: *mut tuple_59c5) { Self::ctor_40c5(this, in_place, u); }
}

impl StatusOr_f401 {
    #[inline]
    pub unsafe fn ctor_f3dc(this: *mut Self, u: *mut tuple_cefd) { Self::ctor_e351(this, in_place, u); }
}

impl StatusOr_6f44 {
    #[inline]
    pub unsafe fn ctor_1ce3(this: *mut Self, u: *mut tuple_225c) { Self::ctor_cf13(this, in_place, u); }
}

impl StatusOr_e584 {
    #[inline]
    pub unsafe fn ctor_2899(this: *mut Self, u: *mut tuple_292b) { Self::ctor_5188(this, in_place, u); }
}

impl StatusOr_tuple_ElementOfImplCorpusType_u8 {
    #[inline]
    pub unsafe fn ctor_0aa3(this: *mut Self, u: tuple_ElementOfImplCorpusType_u8) {
        Self::ctor_tuple_ElementOfImplCorpusType_u8(this, in_place, u);
    }
}

impl StatusOr_tuple_ElementOfImplCorpusType {
    #[inline]
    pub unsafe fn ctor_tuple_ElementOfImplCorpusType_0(this: *mut Self, u: tuple_ElementOfImplCorpusType) {
        Self::ctor_tuple_ElementOfImplCorpusType(this, in_place, u);
    }
}

impl StatusOr_84ae {
    #[inline]
    pub unsafe fn ctor_ee64(this: *mut Self, u: *mut tuple_ASTNode_CopyableAny_CopyableAny) {
        Self::ctor_acb0(this, in_place, u);
    }
}

impl StatusOr_tuple_i32_i32_tuple_i32 {
    #[inline]
    pub unsafe fn ctor_tuple_i32_i32_tuple_i32_0(this: *mut Self, u: tuple_i32_i32_tuple_i32) {
        Self::ctor_tuple_i32_i32_tuple_i32(this, in_place, u);
    }
}

impl StatusOr_tuple_i32_i32_vector_u8_bool {
    #[inline]
    pub unsafe fn ctor_tuple_i32_i32_vector_u8_bool_0(this: *mut Self, u: *mut tuple_i32_i32_vector_u8_bool) {
        Self::ctor_tuple_i32_i32_vector_u8_bool(this, in_place, u);
    }
}

impl StatusOr_tuple_i32_i32_vector_u8 {
    #[inline]
    pub unsafe fn ctor_tuple_i32_i32_vector_u8_0(this: *mut Self, u: *mut tuple_i32_i32_vector_u8) {
        Self::ctor_tuple_i32_i32_vector_u8(this, in_place, u);
    }
}

impl StatusOr_tuple_i32 {
    #[inline]
    pub unsafe fn ctor_tuple_i32_0(this: *mut Self, u: tuple_i32) { Self::ctor_tuple_i32(this, in_place, u); }
}

impl StatusOr_tuple_array_i32_4 {
    #[inline]
    pub unsafe fn ctor_tuple_array_i32_4_0(this: *mut Self, u: tuple_array_i32_4) {
        Self::ctor_tuple_array_i32_4(this, in_place, u);
    }
}

impl StatusOr_tuple_list_CopyableAny {
    #[inline]
    pub unsafe fn ctor_tuple_list_CopyableAny_0(this: *mut Self, u: *mut tuple_list_CopyableAny) {
        Self::ctor_tuple_list_CopyableAny(this, in_place, u);
    }
}

impl StatusOr_tuple_list_i32_list_i32 {
    #[inline]
    pub unsafe fn ctor_tuple_list_i32_list_i32_0(this: *mut Self, u: *mut tuple_list_i32_list_i32) {
        Self::ctor_tuple_list_i32_list_i32(this, in_place, u);
    }
}

impl StatusOr_7747 {
    #[inline]
    pub unsafe fn ctor_83dc(this: *mut Self, u: *mut tuple_fff1) { Self::ctor_4bd9(this, in_place, u); }
}

impl StatusOr_1a1c {
    #[inline]
    pub unsafe fn ctor_e02b(this: *mut Self, u: *mut tuple_list_tuple_string_CopyableAny) {
        Self::ctor_063b(this, in_place, u);
    }
}

impl StatusOr_f579 {
    #[inline]
    pub unsafe fn ctor_1ea0(this: *mut Self, u: *mut tuple_4b37) { Self::ctor_97ab(this, in_place, u); }
}

impl StatusOr_ddc9 {
    #[inline]
    pub unsafe fn ctor_a95a(this: *mut Self, u: *mut tuple_7018) { Self::ctor_0338(this, in_place, u); }
}

impl StatusOr_d821 {
    #[inline]
    pub unsafe fn ctor_cd19(this: *mut Self, u: *mut tuple_a178) { Self::ctor_98c4(this, in_place, u); }
}

impl StatusOr_bae4 {
    #[inline]
    pub unsafe fn ctor_d1d3(this: *mut Self, u: *mut tuple_5bd2) { Self::ctor_0247(this, in_place, u); }
}

impl StatusOr_6a39 {
    #[inline]
    pub unsafe fn ctor_b68f(this: *mut Self, u: *mut tuple_44cc) { Self::ctor_84e6(this, in_place, u); }
}

impl StatusOr_tuple_string_CopyableAny {
    #[inline]
    pub unsafe fn ctor_tuple_string_CopyableAny_0(this: *mut Self, u: *mut tuple_string_CopyableAny) {
        Self::ctor_tuple_string_CopyableAny(this, in_place, u);
    }
}

impl StatusOr_tuple_string_string {
    #[inline]
    pub unsafe fn ctor_tuple_string_string_0(this: *mut Self, u: *mut tuple_string_string) {
        Self::ctor_tuple_string_string(this, in_place, u);
    }
}

impl StatusOr_tuple_string {
    #[inline]
    pub unsafe fn ctor_tuple_string_0(this: *mut Self, u: *mut tuple_string) {
        Self::ctor_tuple_string(this, in_place, u);
    }
}

impl StatusOr_6dbf {
    #[inline]
    pub unsafe fn ctor_c56a(this: *mut Self, u: *mut tuple_8356) { Self::ctor_fc7e(this, in_place, u); }
}

impl StatusOr_tuple_tuple_CopyableAny {
    #[inline]
    pub unsafe fn ctor_tuple_tuple_CopyableAny_0(this: *mut Self, u: *mut tuple_tuple_CopyableAny) {
        Self::ctor_tuple_tuple_CopyableAny(this, in_place, u);
    }
}

impl StatusOr_5edc {
    #[inline]
    pub unsafe fn ctor_c2b2(this: *mut Self, u: tuple_tuple_ElementOfImplCorpusType) {
        Self::ctor_1e2e(this, in_place, u);
    }
}

impl StatusOr_4693 {
    #[inline]
    pub unsafe fn ctor_7111(this: *mut Self, u: *mut tuple_59d1) { Self::ctor_e59c(this, in_place, u); }
}

impl StatusOr_14a7 {
    #[inline]
    pub unsafe fn ctor_e01d(this: *mut Self, u: *mut tuple_07ea) { Self::ctor_9ced(this, in_place, u); }
}

impl StatusOr_feb7 {
    #[inline]
    pub unsafe fn ctor_dad0(this: *mut Self, u: tuple_e895) { Self::ctor_175e(this, in_place, u); }
}

impl StatusOr_4d45 {
    #[inline]
    pub unsafe fn ctor_4c38(this: *mut Self, u: *mut tuple_7caf) { Self::ctor_44f7(this, in_place, u); }
}

impl StatusOr_00e4 {
    #[inline]
    pub unsafe fn ctor_fce4(this: *mut Self, u: *mut tuple_8365) { Self::ctor_96f7(this, in_place, u); }
}

impl StatusOr_e301 {
    #[inline]
    pub unsafe fn ctor_b94b(this: *mut Self, u: *mut tuple_d73d) { Self::ctor_247c(this, in_place, u); }
}

impl StatusOr_02d2 {
    #[inline]
    pub unsafe fn ctor_ae53(this: *mut Self, u: *mut tuple_f893) { Self::ctor_5656(this, in_place, u); }
}

impl StatusOr_tuple_variant_Flag_Flag {
    #[inline]
    pub unsafe fn ctor_tuple_variant_Flag_Flag_0(this: *mut Self, u: tuple_variant_Flag_Flag) {
        Self::ctor_tuple_variant_Flag_Flag(this, in_place, u);
    }
}

impl StatusOr_tuple_vector_i32_i32 {
    #[inline]
    pub unsafe fn ctor_tuple_vector_i32_i32_0(this: *mut Self, u: *mut tuple_vector_i32_i32) {
        Self::ctor_tuple_vector_i32_i32(this, in_place, u);
    }
}

impl StatusOr_tuple_u8_ElementOfImplCorpusType {
    #[inline]
    pub unsafe fn ctor_a60d(this: *mut Self, u: tuple_u8_ElementOfImplCorpusType) {
        Self::ctor_tuple_u8_ElementOfImplCorpusType(this, in_place, u);
    }
}

impl StatusOr_tuple_u32 {
    #[inline]
    pub unsafe fn ctor_tuple_u32_0(this: *mut Self, u: tuple_u32) { Self::ctor_tuple_u32(this, in_place, u); }
}

impl StatusOr_c69a {
    #[inline]
    pub unsafe fn ctor_b541(this: *mut Self, u: variant_i8_ElementOfImplCorpusType) {
        Self::ctor_815f(this, in_place, u);
    }
}

impl StatusOr_dac1 {
    #[inline]
    pub unsafe fn ctor_2235(this: *mut Self, u: *mut variant_CopyableAny_dc04) { Self::ctor_e099(this, in_place, u); }
}

impl StatusOr_7880 {
    #[inline]
    pub unsafe fn ctor_8786(this: *mut Self, u: *mut variant_CopyableAny_f486) { Self::ctor_36cf(this, in_place, u); }
}

impl StatusOr_c1d8 {
    #[inline]
    pub unsafe fn ctor_9923(this: *mut Self, u: *mut variant_ede0) { Self::ctor_86e8(this, in_place, u); }
}

impl StatusOr_4eef {
    #[inline]
    pub unsafe fn ctor_a7f8(this: *mut Self, u: variant_ElementOfImplCorpusType_i32) {
        Self::ctor_fb5e(this, in_place, u);
    }
}

impl StatusOr_fbb2 {
    #[inline]
    pub unsafe fn ctor_7dbb(this: *mut Self, u: *mut variant_d3fa) { Self::ctor_1d21(this, in_place, u); }
}

impl StatusOr_5ea9 {
    #[inline]
    pub unsafe fn ctor_1911(this: *mut Self, u: *mut variant_e1d0) { Self::ctor_6678(this, in_place, u); }
}

impl StatusOr_99e3 {
    #[inline]
    pub unsafe fn ctor_6208(this: *mut Self, u: variant_ElementOfImplCorpusType_u32) {
        Self::ctor_3b99(this, in_place, u);
    }
}

impl StatusOr_5ffb {
    #[inline]
    pub unsafe fn ctor_9c24(this: *mut Self, u: *mut variant_09ab) { Self::ctor_6902(this, in_place, u); }
}

impl StatusOr_3308 {
    #[inline]
    pub unsafe fn ctor_c076(this: *mut Self, u: *mut variant_00fe) { Self::ctor_39c8(this, in_place, u); }
}

impl StatusOr_068a {
    #[inline]
    pub unsafe fn ctor_53d0(this: *mut Self, u: *mut variant_37e9) { Self::ctor_a183(this, in_place, u); }
}

impl StatusOr_149d {
    #[inline]
    pub unsafe fn ctor_8c69(this: *mut Self, u: *mut variant_1f78) { Self::ctor_56cb(this, in_place, u); }
}

impl StatusOr_variant_Flag_Flag {
    #[inline]
    pub unsafe fn ctor_variant_Flag_Flag_0(this: *mut Self, u: variant_Flag_Flag) {
        Self::ctor_variant_Flag_Flag(this, in_place, u);
    }
}

impl StatusOr_vector_Edge {
    #[inline]
    pub unsafe fn ctor_vector_Edge_0(this: *mut Self, u: *mut vector_Edge) {
        Self::ctor_vector_Edge(this, in_place, u);
    }
}

impl StatusOr_vector_i32 {
    #[inline]
    pub unsafe fn ctor_vector_i32_0(this: *mut Self, u: *mut vector_i32) { Self::ctor_vector_i32(this, in_place, u); }
}

impl StatusOr_vector_string {
    #[inline]
    pub unsafe fn ctor_vector_string_0(this: *mut Self, u: *mut vector_string) {
        Self::ctor_vector_string(this, in_place, u);
    }
}

impl StatusOr_vector_u8 {
    #[inline]
    pub unsafe fn ctor_vector_u8_0(this: *mut Self, u: *mut vector_u8) { Self::ctor_vector_u8(this, in_place, u); }
}

impl StatusOr_vector_u16 {
    #[inline]
    pub unsafe fn ctor_vector_u16_0(this: *mut Self, u: *mut __Cr_vector_u16_afb8d) {
        Self::ctor_vector_u16(this, in_place, u);
    }
}

impl StatusOr_u8 {
    #[inline]
    pub unsafe fn ctor_u8_0(this: *mut Self, u: u8) { Self::ctor_u8(this, in_place, u); }
}

impl StatusOr_u32 {
    #[inline]
    pub unsafe fn ctor_u32_0(this: *mut Self, u: u32) { Self::ctor_u32(this, in_place, u); }
}

impl StatusOr_usize {
    #[inline]
    pub unsafe fn ctor_usize_0(this: *mut Self, u: usize) { Self::ctor_usize(this, in_place, u); }
}

impl StatusOr_u16 {
    #[inline]
    pub unsafe fn ctor_u16_0(this: *mut Self, u: u16) { Self::ctor_u16(this, in_place, u); }
}

impl StatusOr_Flag {
    #[inline]
    pub unsafe fn ctor_Flag_0(this: *mut Self, u: Flag) { Self::ctor_Flag(this, in_place, u); }
}

impl StatusOr_Duration {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).base.status_) }
}

impl StatusOr_bool {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).base.status_) }
}

impl StatusOr_i8 {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).base.status_) }
}

impl StatusOr_f64 {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).base.status_) }
}

impl StatusOr_CopyableAny {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).base.status_) }
}

impl StatusOr_ElementOfImplCorpusType {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).base.status_) }
}

impl StatusOr_InputFileComponents {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).base.status_) }
}

impl StatusOr_RemoteFile_ptr {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).base.status_) }
}

impl StatusOr_TimeBudgetType {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).base.status_) }
}

impl StatusOr_ASTNode {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).base.status_) }
}

impl StatusOr_i32 {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).base.status_) }
}

impl StatusOr_array_i32_4 {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).base.status_) }
}

impl StatusOr_array_u8_16 {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).base.status_) }
}

impl StatusOr_list_CopyableAny {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).base.status_) }
}

impl StatusOr_list_ElementOfImplCorpusType {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).base.status_) }
}

impl StatusOr_list_i32 {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).base.status_) }
}

impl StatusOr_list_tuple_i8 {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).base.status_) }
}

impl StatusOr_47b1 {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).base.status_) }
}

impl StatusOr_4c5d {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).base.status_) }
}

impl StatusOr_3c9e {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).base.status_) }
}

impl StatusOr_list_tuple_string_CopyableAny {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).base.status_) }
}

impl StatusOr_abb4 {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).base.status_) }
}

impl StatusOr_bba2 {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).base.status_) }
}

impl StatusOr_66a2 {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).base.status_) }
}

impl StatusOr_bd8f {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).base.status_) }
}

impl StatusOr_bec1 {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).base.status_) }
}

impl StatusOr_81aa {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).base.status_) }
}

impl StatusOr_optional_string {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).base.status_) }
}

impl StatusOr_string {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).base.status_) }
}

impl StatusOr_string_view {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).base.status_) }
}

impl StatusOr_tuple_bool {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).base.status_) }
}

impl StatusOr_tuple_i8 {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).base.status_) }
}

impl StatusOr_tuple_f64 {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).base.status_) }
}

impl StatusOr_2655 {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).base.status_) }
}

impl StatusOr_4dbb {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).base.status_) }
}

impl StatusOr_tuple_CopyableAny_CopyableAny {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).base.status_) }
}

impl StatusOr_tuple_CopyableAny {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).base.status_) }
}

impl StatusOr_e147 {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).base.status_) }
}

impl StatusOr_103a {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).base.status_) }
}

impl StatusOr_3fb6 {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).base.status_) }
}

impl StatusOr_6ff8 {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).base.status_) }
}

impl StatusOr_8702 {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).base.status_) }
}

impl StatusOr_cd92 {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).base.status_) }
}

impl StatusOr_f401 {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).base.status_) }
}

impl StatusOr_6f44 {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).base.status_) }
}

impl StatusOr_e584 {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).base.status_) }
}

impl StatusOr_tuple_ElementOfImplCorpusType_u8 {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).base.status_) }
}

impl StatusOr_tuple_ElementOfImplCorpusType {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).base.status_) }
}

impl StatusOr_84ae {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).base.status_) }
}

impl StatusOr_tuple_i32_i32_tuple_i32 {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).base.status_) }
}

impl StatusOr_tuple_i32_i32_vector_u8_bool {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).base.status_) }
}

impl StatusOr_tuple_i32_i32_vector_u8 {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).base.status_) }
}

impl StatusOr_tuple_i32 {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).base.status_) }
}

impl StatusOr_tuple_array_i32_4 {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).base.status_) }
}

impl StatusOr_tuple_list_CopyableAny {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).base.status_) }
}

impl StatusOr_tuple_list_i32_list_i32 {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).base.status_) }
}

impl StatusOr_7747 {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).base.status_) }
}

impl StatusOr_1a1c {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).base.status_) }
}

impl StatusOr_f579 {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).base.status_) }
}

impl StatusOr_ddc9 {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).base.status_) }
}

impl StatusOr_d821 {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).base.status_) }
}

impl StatusOr_bae4 {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).base.status_) }
}

impl StatusOr_6a39 {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).base.status_) }
}

impl StatusOr_tuple_string_CopyableAny {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).base.status_) }
}

impl StatusOr_tuple_string_string {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).base.status_) }
}

impl StatusOr_tuple_string {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).base.status_) }
}

impl StatusOr_6dbf {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).base.status_) }
}

impl StatusOr_tuple_tuple_CopyableAny {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).base.status_) }
}

impl StatusOr_5edc {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).base.status_) }
}

impl StatusOr_4693 {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).base.status_) }
}

impl StatusOr_14a7 {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).base.status_) }
}

impl StatusOr_feb7 {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).base.status_) }
}

impl StatusOr_4d45 {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).base.status_) }
}

impl StatusOr_00e4 {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).base.status_) }
}

impl StatusOr_e301 {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).base.status_) }
}

impl StatusOr_02d2 {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).base.status_) }
}

impl StatusOr_tuple_variant_Flag_Flag {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).base.status_) }
}

impl StatusOr_tuple_vector_i32_i32 {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).base.status_) }
}

impl StatusOr_tuple_u8_ElementOfImplCorpusType {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).base.status_) }
}

impl StatusOr_tuple_u32 {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).base.status_) }
}

impl StatusOr_c69a {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).base.status_) }
}

impl StatusOr_dac1 {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).base.status_) }
}

impl StatusOr_7880 {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).base.status_) }
}

impl StatusOr_c1d8 {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).base.status_) }
}

impl StatusOr_4eef {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).base.status_) }
}

impl StatusOr_fbb2 {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).base.status_) }
}

impl StatusOr_5ea9 {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).base.status_) }
}

impl StatusOr_99e3 {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).base.status_) }
}

impl StatusOr_5ffb {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).base.status_) }
}

impl StatusOr_3308 {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).base.status_) }
}

impl StatusOr_068a {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).base.status_) }
}

impl StatusOr_149d {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).base.status_) }
}

impl StatusOr_variant_Flag_Flag {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).base.status_) }
}

impl StatusOr_vector_Edge {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).base.status_) }
}

impl StatusOr_vector_i32 {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).base.status_) }
}

impl StatusOr_vector_string {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).base.status_) }
}

impl StatusOr_vector_u8 {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).base.status_) }
}

impl StatusOr_vector_u16 {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).base.status_) }
}

impl StatusOr_u8 {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).base.status_) }
}

impl StatusOr_u32 {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).base.status_) }
}

impl StatusOr_usize {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).base.status_) }
}

impl StatusOr_u16 {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).base.status_) }
}

impl StatusOr_Flag {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).base.status_) }
}

impl StatusOr_string_view {
    // StatusOr<T>::value_or()
    //
    // Returns the current value if `this->ok() == true`. Otherwise constructs a
    // value using the provided `default_value`.
    //
    // Unlike `value`, this function returns by value, copying the current value
    // if necessary. If the value type supports an efficient move, it can be used
    // as follows:
    //
    //   T value = std::move(statusor).value_or(def);
    //
    // Unlike with `value`, calling `std::move()` on the result of `value_or` will
    // still trigger a copy.
    #[inline]
    pub unsafe fn value_or_i8_array_ref_0(this: *const Self, default_value: *const [i8; 16]) -> string_view {
        StatusOrData_string_view::ValueOrImpl_i8_array_ref(this as *const StatusOrData_string_view, default_value)
    }
}

impl StatusOr_Duration {
    pub unsafe fn ctor_Duration(this: *mut Self, p1: in_place_t, args: Duration) {
        StatusOrData_Duration::ctor_Duration(this as *mut StatusOrData_Duration, in_place, args);
    }
}

impl StatusOr_Time {
    pub unsafe fn ctor_Time(this: *mut Self, p1: in_place_t, args: Time) {
        StatusOrData_Time::ctor_Time(this as *mut StatusOrData_Time, in_place, args);
    }
}

impl StatusOr_bool {
    pub unsafe fn ctor_bool(this: *mut Self, p1: in_place_t, args: bool) {
        StatusOrData_bool::ctor_bool(this as *mut StatusOrData_bool, in_place, args);
    }
}

impl StatusOr_i8 {
    pub unsafe fn ctor_i8(this: *mut Self, p1: in_place_t, args: i8) {
        StatusOrData_i8::ctor_i8(this as *mut StatusOrData_i8, in_place, args);
    }
}

impl StatusOr_f64 {
    pub unsafe fn ctor_f64(this: *mut Self, p1: in_place_t, args: f64) {
        StatusOrData_f64::ctor_f64(this as *mut StatusOrData_f64, in_place, args);
    }
}

impl StatusOr_LocalRemoteFile_ptr {
    pub unsafe fn ctor_LocalRemoteFile_ptr(this: *mut Self, p1: in_place_t, args: *mut LocalRemoteFile) {
        StatusOrData_LocalRemoteFile_ptr::ctor_LocalRemoteFile_ptr(
            this as *mut StatusOrData_LocalRemoteFile_ptr,
            in_place,
            args,
        );
    }
}

impl StatusOr_Configuration {
    pub unsafe fn ctor_Configuration(this: *mut Self, p1: in_place_t, args: *mut Configuration) {
        StatusOrData_Configuration::ctor_Configuration(this as *mut StatusOrData_Configuration, in_place, args);
    }
}

impl StatusOr_CopyableAny {
    pub unsafe fn ctor_CopyableAny_ref(this: *mut Self, p1: in_place_t, args: *mut CopyableAny) {
        StatusOrData_CopyableAny::ctor_CopyableAny_ref(this as *mut StatusOrData_CopyableAny, in_place, args);
    }

    pub unsafe fn ctor_CopyableAny(this: *mut Self, p1: in_place_t, args: *mut CopyableAny) {
        StatusOrData_CopyableAny::ctor_CopyableAny(this as *mut StatusOrData_CopyableAny, in_place, args);
    }
}

impl StatusOr_ElementOfImplCorpusType {
    pub unsafe fn ctor_ElementOfImplCorpusType(this: *mut Self, p1: in_place_t, args: ElementOfImplCorpusType) {
        StatusOrData_ElementOfImplCorpusType::ctor_ElementOfImplCorpusType(
            this as *mut StatusOrData_ElementOfImplCorpusType,
            in_place,
            args,
        );
    }
}

impl StatusOr_InputFileComponents {
    pub unsafe fn ctor_InputFileComponents(this: *mut Self, p1: in_place_t, args: *mut InputFileComponents) {
        StatusOrData_InputFileComponents::ctor_InputFileComponents(
            this as *mut StatusOrData_InputFileComponents,
            in_place,
            args,
        );
    }
}

impl StatusOr_TimeBudgetType {
    pub unsafe fn ctor_TimeBudgetType(this: *mut Self, p1: in_place_t, args: TimeBudgetType) {
        StatusOrData_TimeBudgetType::ctor_TimeBudgetType(this as *mut StatusOrData_TimeBudgetType, in_place, args);
    }
}

impl StatusOr_ASTNode {
    pub unsafe fn ctor_ASTNode(this: *mut Self, p1: in_place_t, args: *mut ASTNode) {
        StatusOrData_ASTNode::ctor_ASTNode(this as *mut StatusOrData_ASTNode, in_place, args);
    }
}

impl StatusOr_i32 {
    pub unsafe fn ctor_i32(this: *mut Self, p1: in_place_t, args: i32) {
        StatusOrData_i32::ctor_i32(this as *mut StatusOrData_i32, in_place, args);
    }
}

impl StatusOr_isize {
    pub unsafe fn ctor_const_isize(this: *mut Self, p1: in_place_t, args: isize) {
        StatusOrData_isize::ctor_const_isize(this as *mut StatusOrData_isize, in_place, args);
    }
}

impl StatusOr_array_i32_4 {
    pub unsafe fn ctor_array_i32_4(this: *mut Self, p1: in_place_t, args: array_i32_4) {
        StatusOrData_array_i32_4::ctor_array_i32_4(this as *mut StatusOrData_array_i32_4, in_place, args);
    }
}

impl StatusOr_array_u8_16 {
    pub unsafe fn ctor_array_u8_16(this: *mut Self, p1: in_place_t, args: array_u8_16) {
        StatusOrData_array_u8_16::ctor_array_u8_16(this as *mut StatusOrData_array_u8_16, in_place, args);
    }
}

impl StatusOr_list_CopyableAny {
    pub unsafe fn ctor_list_CopyableAny(this: *mut Self, p1: in_place_t, args: *mut list_CopyableAny) {
        StatusOrData_list_CopyableAny::ctor_list_CopyableAny(
            this as *mut StatusOrData_list_CopyableAny,
            in_place,
            args,
        );
    }
}

impl StatusOr_list_ElementOfImplCorpusType {
    pub unsafe fn ctor_list_ElementOfImplCorpusType(
        this: *mut Self,
        p1: in_place_t,
        args: *mut list_ElementOfImplCorpusType,
    ) {
        StatusOrData_list_ElementOfImplCorpusType::ctor_list_ElementOfImplCorpusType(
            this as *mut StatusOrData_list_ElementOfImplCorpusType,
            in_place,
            args,
        );
    }
}

impl StatusOr_list_i32 {
    pub unsafe fn ctor_list_i32(this: *mut Self, p1: in_place_t, args: *mut list_i32) {
        StatusOrData_list_i32::ctor_list_i32(this as *mut StatusOrData_list_i32, in_place, args);
    }
}

impl StatusOr_list_tuple_i8 {
    pub unsafe fn ctor_list_tuple_i8(this: *mut Self, p1: in_place_t, args: *mut list_tuple_i8) {
        StatusOrData_list_tuple_i8::ctor_list_tuple_i8(this as *mut StatusOrData_list_tuple_i8, in_place, args);
    }
}

impl StatusOr_47b1 {
    pub unsafe fn ctor_b518(this: *mut Self, p1: in_place_t, args: *mut list_db77) {
        StatusOrData_e9d9::ctor_c101(this as *mut StatusOrData_e9d9, in_place, args);
    }
}

impl StatusOr_4c5d {
    pub unsafe fn ctor_56f0(this: *mut Self, p1: in_place_t, args: *mut list_tuple_ElementOfImplCorpusType_u8) {
        StatusOrData_8bf5::ctor_363a(this as *mut StatusOrData_8bf5, in_place, args);
    }
}

impl StatusOr_3c9e {
    pub unsafe fn ctor_4fe4(this: *mut Self, p1: in_place_t, args: *mut list_6dd3) {
        StatusOrData_a33b::ctor_4a9d(this as *mut StatusOrData_a33b, in_place, args);
    }
}

impl StatusOr_list_tuple_string_CopyableAny {
    pub unsafe fn ctor_list_tuple_string_CopyableAny(
        this: *mut Self,
        p1: in_place_t,
        args: *mut list_tuple_string_CopyableAny,
    ) {
        StatusOrData_list_tuple_string_CopyableAny::ctor_list_tuple_string_CopyableAny(
            this as *mut StatusOrData_list_tuple_string_CopyableAny,
            in_place,
            args,
        );
    }
}

impl StatusOr_abb4 {
    pub unsafe fn ctor_18f7(this: *mut Self, p1: in_place_t, args: *mut list_ff33) {
        StatusOrData_1883::ctor_ceab(this as *mut StatusOrData_1883, in_place, args);
    }
}

impl StatusOr_bba2 {
    pub unsafe fn ctor_7e85(this: *mut Self, p1: in_place_t, args: *mut list_98dd) {
        StatusOrData_3adf::ctor_0a18(this as *mut StatusOrData_3adf, in_place, args);
    }
}

impl StatusOr_66a2 {
    pub unsafe fn ctor_15de(this: *mut Self, p1: in_place_t, args: *mut list_c7b7) {
        StatusOrData_8ff4::ctor_5787(this as *mut StatusOrData_8ff4, in_place, args);
    }
}

impl StatusOr_bd8f {
    pub unsafe fn ctor_74d4(this: *mut Self, p1: in_place_t, args: *mut list_c801) {
        StatusOrData_4fe9::ctor_cdc0(this as *mut StatusOrData_4fe9, in_place, args);
    }
}

impl StatusOr_bec1 {
    pub unsafe fn ctor_d2de(this: *mut Self, p1: in_place_t, args: *mut list_tuple_u8_ElementOfImplCorpusType) {
        StatusOrData_0fc0::ctor_ee87(this as *mut StatusOrData_0fc0, in_place, args);
    }
}

impl StatusOr_81aa {
    pub unsafe fn ctor_173b(this: *mut Self, p1: in_place_t, args: *mut list_24c3) {
        StatusOrData_ef8a::ctor_d4af(this as *mut StatusOrData_ef8a, in_place, args);
    }
}

impl StatusOr_optional_string {
    pub unsafe fn ctor_nullopt_t_ref(this: *mut Self, p1: in_place_t, args: nullopt_t) {
        StatusOrData_optional_string::ctor_nullopt_t_ref(this as *mut StatusOrData_optional_string, in_place, args);
    }
}

impl StatusOr_string {
    pub unsafe fn ctor_string(this: *mut Self, p1: in_place_t, args: *mut string) {
        StatusOrData_string::ctor_string(this as *mut StatusOrData_string, in_place, args);
    }
}

impl StatusOr_string_view {
    pub unsafe fn ctor_i8_array_ref(this: *mut Self, p1: in_place_t, args: *const [i8; 12]) {
        StatusOrData_string_view::ctor_i8_array_ref(this as *mut StatusOrData_string_view, in_place, args);
    }

    pub unsafe fn ctor_string_view_ref(this: *mut Self, p1: in_place_t, args: string_view) {
        StatusOrData_string_view::ctor_string_view_ref(this as *mut StatusOrData_string_view, in_place, args);
    }

    pub unsafe fn ctor_string_view(this: *mut Self, p1: in_place_t, args: string_view) {
        StatusOrData_string_view::ctor_string_view(this as *mut StatusOrData_string_view, in_place, args);
    }
}

impl StatusOr_tuple_bool {
    pub unsafe fn ctor_tuple_bool(this: *mut Self, p1: in_place_t, args: tuple_bool) {
        StatusOrData_tuple_bool::ctor_tuple_bool(this as *mut StatusOrData_tuple_bool, in_place, args);
    }
}

impl StatusOr_tuple_i8 {
    pub unsafe fn ctor_tuple_i8(this: *mut Self, p1: in_place_t, args: tuple_i8) {
        StatusOrData_tuple_i8::ctor_tuple_i8(this as *mut StatusOrData_tuple_i8, in_place, args);
    }
}

impl StatusOr_tuple_f64 {
    pub unsafe fn ctor_tuple_f64(this: *mut Self, p1: in_place_t, args: tuple_f64) {
        StatusOrData_tuple_f64::ctor_tuple_f64(this as *mut StatusOrData_tuple_f64, in_place, args);
    }
}

impl StatusOr_2655 {
    pub unsafe fn ctor_5225(this: *mut Self, p1: in_place_t, args: *mut tuple_CopyableAny_7dda) {
        StatusOrData_22d6::ctor_dd30(this as *mut StatusOrData_22d6, in_place, args);
    }
}

impl StatusOr_4dbb {
    pub unsafe fn ctor_f1c1(this: *mut Self, p1: in_place_t, args: *mut tuple_CopyableAny_aefe) {
        StatusOrData_61d8::ctor_ed53(this as *mut StatusOrData_61d8, in_place, args);
    }
}

impl StatusOr_tuple_CopyableAny_CopyableAny {
    pub unsafe fn ctor_tuple_CopyableAny_CopyableAny(
        this: *mut Self,
        p1: in_place_t,
        args: *mut tuple_CopyableAny_CopyableAny,
    ) {
        StatusOrData_tuple_CopyableAny_CopyableAny::ctor_tuple_CopyableAny_CopyableAny(
            this as *mut StatusOrData_tuple_CopyableAny_CopyableAny,
            in_place,
            args,
        );
    }
}

impl StatusOr_tuple_CopyableAny {
    pub unsafe fn ctor_tuple_CopyableAny(this: *mut Self, p1: in_place_t, args: *mut tuple_CopyableAny) {
        StatusOrData_tuple_CopyableAny::ctor_tuple_CopyableAny(
            this as *mut StatusOrData_tuple_CopyableAny,
            in_place,
            args,
        );
    }
}

impl StatusOr_e147 {
    pub unsafe fn ctor_32a2(this: *mut Self, p1: in_place_t, args: *mut tuple_b38f) {
        StatusOrData_54e9::ctor_7000(this as *mut StatusOrData_54e9, in_place, args);
    }
}

impl StatusOr_103a {
    pub unsafe fn ctor_21b5(this: *mut Self, p1: in_place_t, args: *mut tuple_1705) {
        StatusOrData_d33b::ctor_fef9(this as *mut StatusOrData_d33b, in_place, args);
    }
}

impl StatusOr_3fb6 {
    pub unsafe fn ctor_7faf(this: *mut Self, p1: in_place_t, args: *mut tuple_c20e) {
        StatusOrData_02ea::ctor_389e(this as *mut StatusOrData_02ea, in_place, args);
    }
}

impl StatusOr_6ff8 {
    pub unsafe fn ctor_daea(this: *mut Self, p1: in_place_t, args: *mut tuple_5abf) {
        StatusOrData_2ad4::ctor_ac5d(this as *mut StatusOrData_2ad4, in_place, args);
    }
}

impl StatusOr_8702 {
    pub unsafe fn ctor_ebf8(this: *mut Self, p1: in_place_t, args: *mut tuple_8723) {
        StatusOrData_93ba::ctor_0166(this as *mut StatusOrData_93ba, in_place, args);
    }
}

impl StatusOr_cd92 {
    pub unsafe fn ctor_40c5(this: *mut Self, p1: in_place_t, args: *mut tuple_59c5) {
        StatusOrData_0887::ctor_0bd0(this as *mut StatusOrData_0887, in_place, args);
    }
}

impl StatusOr_f401 {
    pub unsafe fn ctor_e351(this: *mut Self, p1: in_place_t, args: *mut tuple_cefd) {
        StatusOrData_1829::ctor_6548(this as *mut StatusOrData_1829, in_place, args);
    }
}

impl StatusOr_6f44 {
    pub unsafe fn ctor_cf13(this: *mut Self, p1: in_place_t, args: *mut tuple_225c) {
        StatusOrData_a675::ctor_0c0a(this as *mut StatusOrData_a675, in_place, args);
    }
}

impl StatusOr_e584 {
    pub unsafe fn ctor_5188(this: *mut Self, p1: in_place_t, args: *mut tuple_292b) {
        StatusOrData_7b8a::ctor_5737(this as *mut StatusOrData_7b8a, in_place, args);
    }
}

impl StatusOr_tuple_ElementOfImplCorpusType_u8 {
    pub unsafe fn ctor_tuple_ElementOfImplCorpusType_u8(
        this: *mut Self,
        p1: in_place_t,
        args: tuple_ElementOfImplCorpusType_u8,
    ) {
        StatusOrData_tuple_ElementOfImplCorpusType_u8::ctor_tuple_ElementOfImplCorpusType_u8(
            this as *mut StatusOrData_tuple_ElementOfImplCorpusType_u8,
            in_place,
            args,
        );
    }
}

impl StatusOr_tuple_ElementOfImplCorpusType {
    pub unsafe fn ctor_tuple_ElementOfImplCorpusType(
        this: *mut Self,
        p1: in_place_t,
        args: tuple_ElementOfImplCorpusType,
    ) {
        StatusOrData_tuple_ElementOfImplCorpusType::ctor_tuple_ElementOfImplCorpusType(
            this as *mut StatusOrData_tuple_ElementOfImplCorpusType,
            in_place,
            args,
        );
    }
}

impl StatusOr_84ae {
    pub unsafe fn ctor_acb0(this: *mut Self, p1: in_place_t, args: *mut tuple_ASTNode_CopyableAny_CopyableAny) {
        StatusOrData_d8f2::ctor_e614(this as *mut StatusOrData_d8f2, in_place, args);
    }
}

impl StatusOr_tuple_i32_i32_tuple_i32 {
    pub unsafe fn ctor_tuple_i32_i32_tuple_i32(this: *mut Self, p1: in_place_t, args: tuple_i32_i32_tuple_i32) {
        StatusOrData_tuple_i32_i32_tuple_i32::ctor_tuple_i32_i32_tuple_i32(
            this as *mut StatusOrData_tuple_i32_i32_tuple_i32,
            in_place,
            args,
        );
    }
}

impl StatusOr_tuple_i32_i32_vector_u8_bool {
    pub unsafe fn ctor_tuple_i32_i32_vector_u8_bool(
        this: *mut Self,
        p1: in_place_t,
        args: *mut tuple_i32_i32_vector_u8_bool,
    ) {
        StatusOrData_tuple_i32_i32_vector_u8_bool::ctor_tuple_i32_i32_vector_u8_bool(
            this as *mut StatusOrData_tuple_i32_i32_vector_u8_bool,
            in_place,
            args,
        );
    }
}

impl StatusOr_tuple_i32_i32_vector_u8 {
    pub unsafe fn ctor_tuple_i32_i32_vector_u8(this: *mut Self, p1: in_place_t, args: *mut tuple_i32_i32_vector_u8) {
        StatusOrData_tuple_i32_i32_vector_u8::ctor_tuple_i32_i32_vector_u8(
            this as *mut StatusOrData_tuple_i32_i32_vector_u8,
            in_place,
            args,
        );
    }
}

impl StatusOr_tuple_i32 {
    pub unsafe fn ctor_tuple_i32(this: *mut Self, p1: in_place_t, args: tuple_i32) {
        StatusOrData_tuple_i32::ctor_tuple_i32(this as *mut StatusOrData_tuple_i32, in_place, args);
    }
}

impl StatusOr_tuple_array_i32_4 {
    pub unsafe fn ctor_tuple_array_i32_4(this: *mut Self, p1: in_place_t, args: tuple_array_i32_4) {
        StatusOrData_tuple_array_i32_4::ctor_tuple_array_i32_4(
            this as *mut StatusOrData_tuple_array_i32_4,
            in_place,
            args,
        );
    }
}

impl StatusOr_tuple_list_CopyableAny {
    pub unsafe fn ctor_tuple_list_CopyableAny(this: *mut Self, p1: in_place_t, args: *mut tuple_list_CopyableAny) {
        StatusOrData_tuple_list_CopyableAny::ctor_tuple_list_CopyableAny(
            this as *mut StatusOrData_tuple_list_CopyableAny,
            in_place,
            args,
        );
    }
}

impl StatusOr_tuple_list_i32_list_i32 {
    pub unsafe fn ctor_tuple_list_i32_list_i32(this: *mut Self, p1: in_place_t, args: *mut tuple_list_i32_list_i32) {
        StatusOrData_tuple_list_i32_list_i32::ctor_tuple_list_i32_list_i32(
            this as *mut StatusOrData_tuple_list_i32_list_i32,
            in_place,
            args,
        );
    }
}

impl StatusOr_7747 {
    pub unsafe fn ctor_4bd9(this: *mut Self, p1: in_place_t, args: *mut tuple_fff1) {
        StatusOrData_b75c::ctor_160b(this as *mut StatusOrData_b75c, in_place, args);
    }
}

impl StatusOr_1a1c {
    pub unsafe fn ctor_063b(this: *mut Self, p1: in_place_t, args: *mut tuple_list_tuple_string_CopyableAny) {
        StatusOrData_38c8::ctor_4689(this as *mut StatusOrData_38c8, in_place, args);
    }
}

impl StatusOr_f579 {
    pub unsafe fn ctor_97ab(this: *mut Self, p1: in_place_t, args: *mut tuple_4b37) {
        StatusOrData_2152::ctor_8a14(this as *mut StatusOrData_2152, in_place, args);
    }
}

impl StatusOr_ddc9 {
    pub unsafe fn ctor_0338(this: *mut Self, p1: in_place_t, args: *mut tuple_7018) {
        StatusOrData_a861::ctor_6a61(this as *mut StatusOrData_a861, in_place, args);
    }
}

impl StatusOr_d821 {
    pub unsafe fn ctor_98c4(this: *mut Self, p1: in_place_t, args: *mut tuple_a178) {
        StatusOrData_da2f::ctor_56a7(this as *mut StatusOrData_da2f, in_place, args);
    }
}

impl StatusOr_bae4 {
    pub unsafe fn ctor_0247(this: *mut Self, p1: in_place_t, args: *mut tuple_5bd2) {
        StatusOrData_61c5::ctor_f2bb(this as *mut StatusOrData_61c5, in_place, args);
    }
}

impl StatusOr_6a39 {
    pub unsafe fn ctor_84e6(this: *mut Self, p1: in_place_t, args: *mut tuple_44cc) {
        StatusOrData_8bd2::ctor_b764(this as *mut StatusOrData_8bd2, in_place, args);
    }
}

impl StatusOr_tuple_string_CopyableAny {
    pub unsafe fn ctor_tuple_string_CopyableAny(this: *mut Self, p1: in_place_t, args: *mut tuple_string_CopyableAny) {
        StatusOrData_tuple_string_CopyableAny::ctor_tuple_string_CopyableAny(
            this as *mut StatusOrData_tuple_string_CopyableAny,
            in_place,
            args,
        );
    }
}

impl StatusOr_tuple_string_string {
    pub unsafe fn ctor_tuple_string_string(this: *mut Self, p1: in_place_t, args: *mut tuple_string_string) {
        StatusOrData_tuple_string_string::ctor_tuple_string_string(
            this as *mut StatusOrData_tuple_string_string,
            in_place,
            args,
        );
    }
}

impl StatusOr_tuple_string {
    pub unsafe fn ctor_tuple_string(this: *mut Self, p1: in_place_t, args: *mut tuple_string) {
        StatusOrData_tuple_string::ctor_tuple_string(this as *mut StatusOrData_tuple_string, in_place, args);
    }
}

impl StatusOr_6dbf {
    pub unsafe fn ctor_fc7e(this: *mut Self, p1: in_place_t, args: *mut tuple_8356) {
        StatusOrData_4917::ctor_4430(this as *mut StatusOrData_4917, in_place, args);
    }
}

impl StatusOr_tuple_tuple_CopyableAny {
    pub unsafe fn ctor_tuple_tuple_CopyableAny(this: *mut Self, p1: in_place_t, args: *mut tuple_tuple_CopyableAny) {
        StatusOrData_tuple_tuple_CopyableAny::ctor_tuple_tuple_CopyableAny(
            this as *mut StatusOrData_tuple_tuple_CopyableAny,
            in_place,
            args,
        );
    }
}

impl StatusOr_5edc {
    pub unsafe fn ctor_1e2e(this: *mut Self, p1: in_place_t, args: tuple_tuple_ElementOfImplCorpusType) {
        StatusOrData_4cde::ctor_0db8(this as *mut StatusOrData_4cde, in_place, args);
    }
}

impl StatusOr_4693 {
    pub unsafe fn ctor_e59c(this: *mut Self, p1: in_place_t, args: *mut tuple_59d1) {
        StatusOrData_531b::ctor_b8c6(this as *mut StatusOrData_531b, in_place, args);
    }
}

impl StatusOr_14a7 {
    pub unsafe fn ctor_9ced(this: *mut Self, p1: in_place_t, args: *mut tuple_07ea) {
        StatusOrData_599d::ctor_1af3(this as *mut StatusOrData_599d, in_place, args);
    }
}

impl StatusOr_feb7 {
    pub unsafe fn ctor_175e(this: *mut Self, p1: in_place_t, args: tuple_e895) {
        StatusOrData_ca90::ctor_1250(this as *mut StatusOrData_ca90, in_place, args);
    }
}

impl StatusOr_4d45 {
    pub unsafe fn ctor_44f7(this: *mut Self, p1: in_place_t, args: *mut tuple_7caf) {
        StatusOrData_5e16::ctor_f2f4(this as *mut StatusOrData_5e16, in_place, args);
    }
}

impl StatusOr_00e4 {
    pub unsafe fn ctor_96f7(this: *mut Self, p1: in_place_t, args: *mut tuple_8365) {
        StatusOrData_7948::ctor_6c53(this as *mut StatusOrData_7948, in_place, args);
    }
}

impl StatusOr_e301 {
    pub unsafe fn ctor_247c(this: *mut Self, p1: in_place_t, args: *mut tuple_d73d) {
        StatusOrData_7c58::ctor_405f(this as *mut StatusOrData_7c58, in_place, args);
    }
}

impl StatusOr_02d2 {
    pub unsafe fn ctor_5656(this: *mut Self, p1: in_place_t, args: *mut tuple_f893) {
        StatusOrData_6770::ctor_feb9(this as *mut StatusOrData_6770, in_place, args);
    }
}

impl StatusOr_tuple_variant_Flag_Flag {
    pub unsafe fn ctor_tuple_variant_Flag_Flag(this: *mut Self, p1: in_place_t, args: tuple_variant_Flag_Flag) {
        StatusOrData_tuple_variant_Flag_Flag::ctor_tuple_variant_Flag_Flag(
            this as *mut StatusOrData_tuple_variant_Flag_Flag,
            in_place,
            args,
        );
    }
}

impl StatusOr_tuple_vector_i32_i32 {
    pub unsafe fn ctor_tuple_vector_i32_i32(this: *mut Self, p1: in_place_t, args: *mut tuple_vector_i32_i32) {
        StatusOrData_tuple_vector_i32_i32::ctor_tuple_vector_i32_i32(
            this as *mut StatusOrData_tuple_vector_i32_i32,
            in_place,
            args,
        );
    }
}

impl StatusOr_tuple_u8_ElementOfImplCorpusType {
    pub unsafe fn ctor_tuple_u8_ElementOfImplCorpusType(
        this: *mut Self,
        p1: in_place_t,
        args: tuple_u8_ElementOfImplCorpusType,
    ) {
        StatusOrData_tuple_u8_ElementOfImplCorpusType::ctor_tuple_u8_ElementOfImplCorpusType(
            this as *mut StatusOrData_tuple_u8_ElementOfImplCorpusType,
            in_place,
            args,
        );
    }
}

impl StatusOr_tuple_u32 {
    pub unsafe fn ctor_tuple_u32(this: *mut Self, p1: in_place_t, args: tuple_u32) {
        StatusOrData_tuple_u32::ctor_tuple_u32(this as *mut StatusOrData_tuple_u32, in_place, args);
    }
}

impl StatusOr_c69a {
    pub unsafe fn ctor_815f(this: *mut Self, p1: in_place_t, args: variant_i8_ElementOfImplCorpusType) {
        StatusOrData_734c::ctor_c602(this as *mut StatusOrData_734c, in_place, args);
    }
}

impl StatusOr_dac1 {
    pub unsafe fn ctor_e099(this: *mut Self, p1: in_place_t, args: *mut variant_CopyableAny_dc04) {
        StatusOrData_c786::ctor_b524(this as *mut StatusOrData_c786, in_place, args);
    }
}

impl StatusOr_7880 {
    pub unsafe fn ctor_36cf(this: *mut Self, p1: in_place_t, args: *mut variant_CopyableAny_f486) {
        StatusOrData_abb2::ctor_efc1(this as *mut StatusOrData_abb2, in_place, args);
    }
}

impl StatusOr_c1d8 {
    pub unsafe fn ctor_86e8(this: *mut Self, p1: in_place_t, args: *mut variant_ede0) {
        StatusOrData_b605::ctor_40f2(this as *mut StatusOrData_b605, in_place, args);
    }
}

impl StatusOr_4eef {
    pub unsafe fn ctor_fb5e(this: *mut Self, p1: in_place_t, args: variant_ElementOfImplCorpusType_i32) {
        StatusOrData_4951::ctor_696f(this as *mut StatusOrData_4951, in_place, args);
    }
}

impl StatusOr_fbb2 {
    pub unsafe fn ctor_1d21(this: *mut Self, p1: in_place_t, args: *mut variant_d3fa) {
        StatusOrData_f295::ctor_84d2(this as *mut StatusOrData_f295, in_place, args);
    }
}

impl StatusOr_5ea9 {
    pub unsafe fn ctor_6678(this: *mut Self, p1: in_place_t, args: *mut variant_e1d0) {
        StatusOrData_200a::ctor_9c65(this as *mut StatusOrData_200a, in_place, args);
    }
}

impl StatusOr_99e3 {
    pub unsafe fn ctor_3b99(this: *mut Self, p1: in_place_t, args: variant_ElementOfImplCorpusType_u32) {
        StatusOrData_84c3::ctor_50d6(this as *mut StatusOrData_84c3, in_place, args);
    }
}

impl StatusOr_5ffb {
    pub unsafe fn ctor_6902(this: *mut Self, p1: in_place_t, args: *mut variant_09ab) {
        StatusOrData_649a::ctor_760b(this as *mut StatusOrData_649a, in_place, args);
    }
}

impl StatusOr_3308 {
    pub unsafe fn ctor_39c8(this: *mut Self, p1: in_place_t, args: *mut variant_00fe) {
        StatusOrData_d9f8::ctor_ef7f(this as *mut StatusOrData_d9f8, in_place, args);
    }
}

impl StatusOr_068a {
    pub unsafe fn ctor_a183(this: *mut Self, p1: in_place_t, args: *mut variant_37e9) {
        StatusOrData_a4c0::ctor_b94b(this as *mut StatusOrData_a4c0, in_place, args);
    }
}

impl StatusOr_149d {
    pub unsafe fn ctor_56cb(this: *mut Self, p1: in_place_t, args: *mut variant_1f78) {
        StatusOrData_1348::ctor_99ff(this as *mut StatusOrData_1348, in_place, args);
    }
}

impl StatusOr_variant_Flag_Flag {
    pub unsafe fn ctor_variant_Flag_Flag(this: *mut Self, p1: in_place_t, args: variant_Flag_Flag) {
        StatusOrData_variant_Flag_Flag::ctor_variant_Flag_Flag(
            this as *mut StatusOrData_variant_Flag_Flag,
            in_place,
            args,
        );
    }
}

impl StatusOr_vector_Edge {
    pub unsafe fn ctor_vector_Edge(this: *mut Self, p1: in_place_t, args: *mut vector_Edge) {
        StatusOrData_vector_Edge::ctor_vector_Edge(this as *mut StatusOrData_vector_Edge, in_place, args);
    }
}

impl StatusOr_vector_i32 {
    pub unsafe fn ctor_vector_i32(this: *mut Self, p1: in_place_t, args: *mut vector_i32) {
        StatusOrData_vector_i32::ctor_vector_i32(this as *mut StatusOrData_vector_i32, in_place, args);
    }
}

impl StatusOr_vector_string {
    pub unsafe fn ctor_vector_string(this: *mut Self, p1: in_place_t, args: *mut vector_string) {
        StatusOrData_vector_string::ctor_vector_string(this as *mut StatusOrData_vector_string, in_place, args);
    }
}

impl StatusOr_vector_u8 {
    pub unsafe fn ctor_vector_u8(this: *mut Self, p1: in_place_t, args: *mut vector_u8) {
        StatusOrData_vector_u8::ctor_vector_u8(this as *mut StatusOrData_vector_u8, in_place, args);
    }
}

impl StatusOr_vector_u16 {
    pub unsafe fn ctor_vector_u16(this: *mut Self, p1: in_place_t, args: *mut __Cr_vector_u16_afb8d) {
        StatusOrData_vector_u16::ctor_vector_u16(this as *mut StatusOrData_vector_u16, in_place, args);
    }
}

impl StatusOr_u8 {
    pub unsafe fn ctor_u8(this: *mut Self, p1: in_place_t, args: u8) {
        StatusOrData_u8::ctor_u8(this as *mut StatusOrData_u8, in_place, args);
    }
}

impl StatusOr_u32 {
    pub unsafe fn ctor_u32(this: *mut Self, p1: in_place_t, args: u32) {
        StatusOrData_u32::ctor_u32(this as *mut StatusOrData_u32, in_place, args);
    }
}

impl StatusOr_usize {
    pub unsafe fn ctor_usize(this: *mut Self, p1: in_place_t, args: usize) {
        StatusOrData_usize::ctor_usize(this as *mut StatusOrData_usize, in_place, args);
    }
}

impl StatusOr_u16 {
    pub unsafe fn ctor_u16(this: *mut Self, p1: in_place_t, args: u16) {
        StatusOrData_u16::ctor_u16(this as *mut StatusOrData_u16, in_place, args);
    }
}

impl StatusOr_Flag {
    pub unsafe fn ctor_Flag(this: *mut Self, p1: in_place_t, args: Flag) {
        StatusOrData_Flag::ctor_Flag(this as *mut StatusOrData_Flag, in_place, args);
    }
}

impl StatusOr_CopyableAny {
    pub unsafe fn status_const(this: *const Self) -> *const Status { &raw const (*this).base.status_ }
}

impl StatusOr_string {
    pub unsafe fn status_const(this: *const Self) -> *const Status { &raw const (*this).base.status_ }
}

impl StatusOr_string_view {
    pub unsafe fn status(this: *const Self) -> *const Status { &raw const (*this).base.status_ }
}

impl StatusOr_vector_string {
    pub unsafe fn status_const(this: *const Self) -> *const Status { &raw const (*this).base.status_ }
}

impl StatusOr_Duration {
    pub unsafe fn status(ret: *mut Status, this: *mut Self) {
        if Self::ok(this) {
            OkStatus(ret);
        } else {
            *ret = Status::absl_new_Status_ref_58f20(&raw mut (*this).base.status_);
        }
    }
}

impl StatusOr_bool {
    pub unsafe fn status(ret: *mut Status, this: *mut Self) {
        if Self::ok(this) {
            OkStatus(ret);
        } else {
            *ret = Status::absl_new_Status_ref_58f20(&raw mut (*this).base.status_);
        }
    }
}

impl StatusOr_i8 {
    pub unsafe fn status(ret: *mut Status, this: *mut Self) {
        if Self::ok(this) {
            OkStatus(ret);
        } else {
            *ret = Status::absl_new_Status_ref_58f20(&raw mut (*this).base.status_);
        }
    }
}

impl StatusOr_f64 {
    pub unsafe fn status(ret: *mut Status, this: *mut Self) {
        if Self::ok(this) {
            OkStatus(ret);
        } else {
            *ret = Status::absl_new_Status_ref_58f20(&raw mut (*this).base.status_);
        }
    }
}

impl StatusOr_CopyableAny {
    pub unsafe fn status(ret: *mut Status, this: *mut Self) {
        if Self::ok(this) {
            OkStatus(ret);
        } else {
            *ret = Status::absl_new_Status_ref_58f20(&raw mut (*this).base.status_);
        }
    }
}

impl StatusOr_ElementOfImplCorpusType {
    pub unsafe fn status(ret: *mut Status, this: *mut Self) {
        if Self::ok(this) {
            OkStatus(ret);
        } else {
            *ret = Status::absl_new_Status_ref_58f20(&raw mut (*this).base.status_);
        }
    }
}

impl StatusOr_InputFileComponents {
    pub unsafe fn status(ret: *mut Status, this: *mut Self) {
        if Self::ok(this) {
            OkStatus(ret);
        } else {
            *ret = Status::absl_new_Status_ref_58f20(&raw mut (*this).base.status_);
        }
    }
}

impl StatusOr_RemoteFile_ptr {
    pub unsafe fn status(ret: *mut Status, this: *mut Self) {
        if Self::ok(this) {
            OkStatus(ret);
        } else {
            *ret = Status::absl_new_Status_ref_58f20(&raw mut (*this).base.status_);
        }
    }
}

impl StatusOr_TimeBudgetType {
    pub unsafe fn status(ret: *mut Status, this: *mut Self) {
        if Self::ok(this) {
            OkStatus(ret);
        } else {
            *ret = Status::absl_new_Status_ref_58f20(&raw mut (*this).base.status_);
        }
    }
}

impl StatusOr_ASTNode {
    pub unsafe fn status(ret: *mut Status, this: *mut Self) {
        if Self::ok(this) {
            OkStatus(ret);
        } else {
            *ret = Status::absl_new_Status_ref_58f20(&raw mut (*this).base.status_);
        }
    }
}

impl StatusOr_i32 {
    pub unsafe fn status(ret: *mut Status, this: *mut Self) {
        if Self::ok(this) {
            OkStatus(ret);
        } else {
            *ret = Status::absl_new_Status_ref_58f20(&raw mut (*this).base.status_);
        }
    }
}

impl StatusOr_array_i32_4 {
    pub unsafe fn status(ret: *mut Status, this: *mut Self) {
        if Self::ok(this) {
            OkStatus(ret);
        } else {
            *ret = Status::absl_new_Status_ref_58f20(&raw mut (*this).base.status_);
        }
    }
}

impl StatusOr_array_u8_16 {
    pub unsafe fn status(ret: *mut Status, this: *mut Self) {
        if Self::ok(this) {
            OkStatus(ret);
        } else {
            *ret = Status::absl_new_Status_ref_58f20(&raw mut (*this).base.status_);
        }
    }
}

impl StatusOr_list_CopyableAny {
    pub unsafe fn status(ret: *mut Status, this: *mut Self) {
        if Self::ok(this) {
            OkStatus(ret);
        } else {
            *ret = Status::absl_new_Status_ref_58f20(&raw mut (*this).base.status_);
        }
    }
}

impl StatusOr_list_ElementOfImplCorpusType {
    pub unsafe fn status(ret: *mut Status, this: *mut Self) {
        if Self::ok(this) {
            OkStatus(ret);
        } else {
            *ret = Status::absl_new_Status_ref_58f20(&raw mut (*this).base.status_);
        }
    }
}

impl StatusOr_list_i32 {
    pub unsafe fn status(ret: *mut Status, this: *mut Self) {
        if Self::ok(this) {
            OkStatus(ret);
        } else {
            *ret = Status::absl_new_Status_ref_58f20(&raw mut (*this).base.status_);
        }
    }
}

impl StatusOr_list_tuple_i8 {
    pub unsafe fn status(ret: *mut Status, this: *mut Self) {
        if Self::ok(this) {
            OkStatus(ret);
        } else {
            *ret = Status::absl_new_Status_ref_58f20(&raw mut (*this).base.status_);
        }
    }
}

impl StatusOr_47b1 {
    pub unsafe fn status(ret: *mut Status, this: *mut Self) {
        if Self::ok(this) {
            OkStatus(ret);
        } else {
            *ret = Status::absl_new_Status_ref_58f20(&raw mut (*this).base.status_);
        }
    }
}

impl StatusOr_4c5d {
    pub unsafe fn status(ret: *mut Status, this: *mut Self) {
        if Self::ok(this) {
            OkStatus(ret);
        } else {
            *ret = Status::absl_new_Status_ref_58f20(&raw mut (*this).base.status_);
        }
    }
}

impl StatusOr_3c9e {
    pub unsafe fn status(ret: *mut Status, this: *mut Self) {
        if Self::ok(this) {
            OkStatus(ret);
        } else {
            *ret = Status::absl_new_Status_ref_58f20(&raw mut (*this).base.status_);
        }
    }
}

impl StatusOr_list_tuple_string_CopyableAny {
    pub unsafe fn status(ret: *mut Status, this: *mut Self) {
        if Self::ok(this) {
            OkStatus(ret);
        } else {
            *ret = Status::absl_new_Status_ref_58f20(&raw mut (*this).base.status_);
        }
    }
}

impl StatusOr_abb4 {
    pub unsafe fn status(ret: *mut Status, this: *mut Self) {
        if Self::ok(this) {
            OkStatus(ret);
        } else {
            *ret = Status::absl_new_Status_ref_58f20(&raw mut (*this).base.status_);
        }
    }
}

impl StatusOr_bba2 {
    pub unsafe fn status(ret: *mut Status, this: *mut Self) {
        if Self::ok(this) {
            OkStatus(ret);
        } else {
            *ret = Status::absl_new_Status_ref_58f20(&raw mut (*this).base.status_);
        }
    }
}

impl StatusOr_66a2 {
    pub unsafe fn status(ret: *mut Status, this: *mut Self) {
        if Self::ok(this) {
            OkStatus(ret);
        } else {
            *ret = Status::absl_new_Status_ref_58f20(&raw mut (*this).base.status_);
        }
    }
}

impl StatusOr_bd8f {
    pub unsafe fn status(ret: *mut Status, this: *mut Self) {
        if Self::ok(this) {
            OkStatus(ret);
        } else {
            *ret = Status::absl_new_Status_ref_58f20(&raw mut (*this).base.status_);
        }
    }
}

impl StatusOr_bec1 {
    pub unsafe fn status(ret: *mut Status, this: *mut Self) {
        if Self::ok(this) {
            OkStatus(ret);
        } else {
            *ret = Status::absl_new_Status_ref_58f20(&raw mut (*this).base.status_);
        }
    }
}

impl StatusOr_81aa {
    pub unsafe fn status(ret: *mut Status, this: *mut Self) {
        if Self::ok(this) {
            OkStatus(ret);
        } else {
            *ret = Status::absl_new_Status_ref_58f20(&raw mut (*this).base.status_);
        }
    }
}

impl StatusOr_optional_string {
    pub unsafe fn status(ret: *mut Status, this: *mut Self) {
        if Self::ok(this) {
            OkStatus(ret);
        } else {
            *ret = Status::absl_new_Status_ref_58f20(&raw mut (*this).base.status_);
        }
    }
}

impl StatusOr_string {
    pub unsafe fn status(ret: *mut Status, this: *mut Self) {
        if Self::ok(this) {
            OkStatus(ret);
        } else {
            *ret = Status::absl_new_Status_ref_58f20(&raw mut (*this).base.status_);
        }
    }
}

impl StatusOr_tuple_bool {
    pub unsafe fn status(ret: *mut Status, this: *mut Self) {
        if Self::ok(this) {
            OkStatus(ret);
        } else {
            *ret = Status::absl_new_Status_ref_58f20(&raw mut (*this).base.status_);
        }
    }
}

impl StatusOr_tuple_i8 {
    pub unsafe fn status(ret: *mut Status, this: *mut Self) {
        if Self::ok(this) {
            OkStatus(ret);
        } else {
            *ret = Status::absl_new_Status_ref_58f20(&raw mut (*this).base.status_);
        }
    }
}

impl StatusOr_tuple_f64 {
    pub unsafe fn status(ret: *mut Status, this: *mut Self) {
        if Self::ok(this) {
            OkStatus(ret);
        } else {
            *ret = Status::absl_new_Status_ref_58f20(&raw mut (*this).base.status_);
        }
    }
}

impl StatusOr_2655 {
    pub unsafe fn status(ret: *mut Status, this: *mut Self) {
        if Self::ok(this) {
            OkStatus(ret);
        } else {
            *ret = Status::absl_new_Status_ref_58f20(&raw mut (*this).base.status_);
        }
    }
}

impl StatusOr_4dbb {
    pub unsafe fn status(ret: *mut Status, this: *mut Self) {
        if Self::ok(this) {
            OkStatus(ret);
        } else {
            *ret = Status::absl_new_Status_ref_58f20(&raw mut (*this).base.status_);
        }
    }
}

impl StatusOr_tuple_CopyableAny_CopyableAny {
    pub unsafe fn status(ret: *mut Status, this: *mut Self) {
        if Self::ok(this) {
            OkStatus(ret);
        } else {
            *ret = Status::absl_new_Status_ref_58f20(&raw mut (*this).base.status_);
        }
    }
}

impl StatusOr_tuple_CopyableAny {
    pub unsafe fn status(ret: *mut Status, this: *mut Self) {
        if Self::ok(this) {
            OkStatus(ret);
        } else {
            *ret = Status::absl_new_Status_ref_58f20(&raw mut (*this).base.status_);
        }
    }
}

impl StatusOr_e147 {
    pub unsafe fn status(ret: *mut Status, this: *mut Self) {
        if Self::ok(this) {
            OkStatus(ret);
        } else {
            *ret = Status::absl_new_Status_ref_58f20(&raw mut (*this).base.status_);
        }
    }
}

impl StatusOr_103a {
    pub unsafe fn status(ret: *mut Status, this: *mut Self) {
        if Self::ok(this) {
            OkStatus(ret);
        } else {
            *ret = Status::absl_new_Status_ref_58f20(&raw mut (*this).base.status_);
        }
    }
}

impl StatusOr_3fb6 {
    pub unsafe fn status(ret: *mut Status, this: *mut Self) {
        if Self::ok(this) {
            OkStatus(ret);
        } else {
            *ret = Status::absl_new_Status_ref_58f20(&raw mut (*this).base.status_);
        }
    }
}

impl StatusOr_6ff8 {
    pub unsafe fn status(ret: *mut Status, this: *mut Self) {
        if Self::ok(this) {
            OkStatus(ret);
        } else {
            *ret = Status::absl_new_Status_ref_58f20(&raw mut (*this).base.status_);
        }
    }
}

impl StatusOr_8702 {
    pub unsafe fn status(ret: *mut Status, this: *mut Self) {
        if Self::ok(this) {
            OkStatus(ret);
        } else {
            *ret = Status::absl_new_Status_ref_58f20(&raw mut (*this).base.status_);
        }
    }
}

impl StatusOr_cd92 {
    pub unsafe fn status(ret: *mut Status, this: *mut Self) {
        if Self::ok(this) {
            OkStatus(ret);
        } else {
            *ret = Status::absl_new_Status_ref_58f20(&raw mut (*this).base.status_);
        }
    }
}

impl StatusOr_f401 {
    pub unsafe fn status(ret: *mut Status, this: *mut Self) {
        if Self::ok(this) {
            OkStatus(ret);
        } else {
            *ret = Status::absl_new_Status_ref_58f20(&raw mut (*this).base.status_);
        }
    }
}

impl StatusOr_6f44 {
    pub unsafe fn status(ret: *mut Status, this: *mut Self) {
        if Self::ok(this) {
            OkStatus(ret);
        } else {
            *ret = Status::absl_new_Status_ref_58f20(&raw mut (*this).base.status_);
        }
    }
}

impl StatusOr_e584 {
    pub unsafe fn status(ret: *mut Status, this: *mut Self) {
        if Self::ok(this) {
            OkStatus(ret);
        } else {
            *ret = Status::absl_new_Status_ref_58f20(&raw mut (*this).base.status_);
        }
    }
}

impl StatusOr_tuple_ElementOfImplCorpusType_u8 {
    pub unsafe fn status(ret: *mut Status, this: *mut Self) {
        if Self::ok(this) {
            OkStatus(ret);
        } else {
            *ret = Status::absl_new_Status_ref_58f20(&raw mut (*this).base.status_);
        }
    }
}

impl StatusOr_tuple_ElementOfImplCorpusType {
    pub unsafe fn status(ret: *mut Status, this: *mut Self) {
        if Self::ok(this) {
            OkStatus(ret);
        } else {
            *ret = Status::absl_new_Status_ref_58f20(&raw mut (*this).base.status_);
        }
    }
}

impl StatusOr_84ae {
    pub unsafe fn status(ret: *mut Status, this: *mut Self) {
        if Self::ok(this) {
            OkStatus(ret);
        } else {
            *ret = Status::absl_new_Status_ref_58f20(&raw mut (*this).base.status_);
        }
    }
}

impl StatusOr_tuple_i32_i32_tuple_i32 {
    pub unsafe fn status(ret: *mut Status, this: *mut Self) {
        if Self::ok(this) {
            OkStatus(ret);
        } else {
            *ret = Status::absl_new_Status_ref_58f20(&raw mut (*this).base.status_);
        }
    }
}

impl StatusOr_tuple_i32_i32_vector_u8_bool {
    pub unsafe fn status(ret: *mut Status, this: *mut Self) {
        if Self::ok(this) {
            OkStatus(ret);
        } else {
            *ret = Status::absl_new_Status_ref_58f20(&raw mut (*this).base.status_);
        }
    }
}

impl StatusOr_tuple_i32_i32_vector_u8 {
    pub unsafe fn status(ret: *mut Status, this: *mut Self) {
        if Self::ok(this) {
            OkStatus(ret);
        } else {
            *ret = Status::absl_new_Status_ref_58f20(&raw mut (*this).base.status_);
        }
    }
}

impl StatusOr_tuple_i32 {
    pub unsafe fn status(ret: *mut Status, this: *mut Self) {
        if Self::ok(this) {
            OkStatus(ret);
        } else {
            *ret = Status::absl_new_Status_ref_58f20(&raw mut (*this).base.status_);
        }
    }
}

impl StatusOr_tuple_array_i32_4 {
    pub unsafe fn status(ret: *mut Status, this: *mut Self) {
        if Self::ok(this) {
            OkStatus(ret);
        } else {
            *ret = Status::absl_new_Status_ref_58f20(&raw mut (*this).base.status_);
        }
    }
}

impl StatusOr_tuple_list_CopyableAny {
    pub unsafe fn status(ret: *mut Status, this: *mut Self) {
        if Self::ok(this) {
            OkStatus(ret);
        } else {
            *ret = Status::absl_new_Status_ref_58f20(&raw mut (*this).base.status_);
        }
    }
}

impl StatusOr_tuple_list_i32_list_i32 {
    pub unsafe fn status(ret: *mut Status, this: *mut Self) {
        if Self::ok(this) {
            OkStatus(ret);
        } else {
            *ret = Status::absl_new_Status_ref_58f20(&raw mut (*this).base.status_);
        }
    }
}

impl StatusOr_7747 {
    pub unsafe fn status(ret: *mut Status, this: *mut Self) {
        if Self::ok(this) {
            OkStatus(ret);
        } else {
            *ret = Status::absl_new_Status_ref_58f20(&raw mut (*this).base.status_);
        }
    }
}

impl StatusOr_1a1c {
    pub unsafe fn status(ret: *mut Status, this: *mut Self) {
        if Self::ok(this) {
            OkStatus(ret);
        } else {
            *ret = Status::absl_new_Status_ref_58f20(&raw mut (*this).base.status_);
        }
    }
}

impl StatusOr_f579 {
    pub unsafe fn status(ret: *mut Status, this: *mut Self) {
        if Self::ok(this) {
            OkStatus(ret);
        } else {
            *ret = Status::absl_new_Status_ref_58f20(&raw mut (*this).base.status_);
        }
    }
}

impl StatusOr_ddc9 {
    pub unsafe fn status(ret: *mut Status, this: *mut Self) {
        if Self::ok(this) {
            OkStatus(ret);
        } else {
            *ret = Status::absl_new_Status_ref_58f20(&raw mut (*this).base.status_);
        }
    }
}

impl StatusOr_d821 {
    pub unsafe fn status(ret: *mut Status, this: *mut Self) {
        if Self::ok(this) {
            OkStatus(ret);
        } else {
            *ret = Status::absl_new_Status_ref_58f20(&raw mut (*this).base.status_);
        }
    }
}

impl StatusOr_bae4 {
    pub unsafe fn status(ret: *mut Status, this: *mut Self) {
        if Self::ok(this) {
            OkStatus(ret);
        } else {
            *ret = Status::absl_new_Status_ref_58f20(&raw mut (*this).base.status_);
        }
    }
}

impl StatusOr_6a39 {
    pub unsafe fn status(ret: *mut Status, this: *mut Self) {
        if Self::ok(this) {
            OkStatus(ret);
        } else {
            *ret = Status::absl_new_Status_ref_58f20(&raw mut (*this).base.status_);
        }
    }
}

impl StatusOr_tuple_string_CopyableAny {
    pub unsafe fn status(ret: *mut Status, this: *mut Self) {
        if Self::ok(this) {
            OkStatus(ret);
        } else {
            *ret = Status::absl_new_Status_ref_58f20(&raw mut (*this).base.status_);
        }
    }
}

impl StatusOr_tuple_string_string {
    pub unsafe fn status(ret: *mut Status, this: *mut Self) {
        if Self::ok(this) {
            OkStatus(ret);
        } else {
            *ret = Status::absl_new_Status_ref_58f20(&raw mut (*this).base.status_);
        }
    }
}

impl StatusOr_tuple_string {
    pub unsafe fn status(ret: *mut Status, this: *mut Self) {
        if Self::ok(this) {
            OkStatus(ret);
        } else {
            *ret = Status::absl_new_Status_ref_58f20(&raw mut (*this).base.status_);
        }
    }
}

impl StatusOr_6dbf {
    pub unsafe fn status(ret: *mut Status, this: *mut Self) {
        if Self::ok(this) {
            OkStatus(ret);
        } else {
            *ret = Status::absl_new_Status_ref_58f20(&raw mut (*this).base.status_);
        }
    }
}

impl StatusOr_tuple_tuple_CopyableAny {
    pub unsafe fn status(ret: *mut Status, this: *mut Self) {
        if Self::ok(this) {
            OkStatus(ret);
        } else {
            *ret = Status::absl_new_Status_ref_58f20(&raw mut (*this).base.status_);
        }
    }
}

impl StatusOr_5edc {
    pub unsafe fn status(ret: *mut Status, this: *mut Self) {
        if Self::ok(this) {
            OkStatus(ret);
        } else {
            *ret = Status::absl_new_Status_ref_58f20(&raw mut (*this).base.status_);
        }
    }
}

impl StatusOr_4693 {
    pub unsafe fn status(ret: *mut Status, this: *mut Self) {
        if Self::ok(this) {
            OkStatus(ret);
        } else {
            *ret = Status::absl_new_Status_ref_58f20(&raw mut (*this).base.status_);
        }
    }
}

impl StatusOr_14a7 {
    pub unsafe fn status(ret: *mut Status, this: *mut Self) {
        if Self::ok(this) {
            OkStatus(ret);
        } else {
            *ret = Status::absl_new_Status_ref_58f20(&raw mut (*this).base.status_);
        }
    }
}

impl StatusOr_feb7 {
    pub unsafe fn status(ret: *mut Status, this: *mut Self) {
        if Self::ok(this) {
            OkStatus(ret);
        } else {
            *ret = Status::absl_new_Status_ref_58f20(&raw mut (*this).base.status_);
        }
    }
}

impl StatusOr_4d45 {
    pub unsafe fn status(ret: *mut Status, this: *mut Self) {
        if Self::ok(this) {
            OkStatus(ret);
        } else {
            *ret = Status::absl_new_Status_ref_58f20(&raw mut (*this).base.status_);
        }
    }
}

impl StatusOr_00e4 {
    pub unsafe fn status(ret: *mut Status, this: *mut Self) {
        if Self::ok(this) {
            OkStatus(ret);
        } else {
            *ret = Status::absl_new_Status_ref_58f20(&raw mut (*this).base.status_);
        }
    }
}

impl StatusOr_e301 {
    pub unsafe fn status(ret: *mut Status, this: *mut Self) {
        if Self::ok(this) {
            OkStatus(ret);
        } else {
            *ret = Status::absl_new_Status_ref_58f20(&raw mut (*this).base.status_);
        }
    }
}

impl StatusOr_02d2 {
    pub unsafe fn status(ret: *mut Status, this: *mut Self) {
        if Self::ok(this) {
            OkStatus(ret);
        } else {
            *ret = Status::absl_new_Status_ref_58f20(&raw mut (*this).base.status_);
        }
    }
}

impl StatusOr_tuple_variant_Flag_Flag {
    pub unsafe fn status(ret: *mut Status, this: *mut Self) {
        if Self::ok(this) {
            OkStatus(ret);
        } else {
            *ret = Status::absl_new_Status_ref_58f20(&raw mut (*this).base.status_);
        }
    }
}

impl StatusOr_tuple_vector_i32_i32 {
    pub unsafe fn status(ret: *mut Status, this: *mut Self) {
        if Self::ok(this) {
            OkStatus(ret);
        } else {
            *ret = Status::absl_new_Status_ref_58f20(&raw mut (*this).base.status_);
        }
    }
}

impl StatusOr_tuple_u8_ElementOfImplCorpusType {
    pub unsafe fn status(ret: *mut Status, this: *mut Self) {
        if Self::ok(this) {
            OkStatus(ret);
        } else {
            *ret = Status::absl_new_Status_ref_58f20(&raw mut (*this).base.status_);
        }
    }
}

impl StatusOr_tuple_u32 {
    pub unsafe fn status(ret: *mut Status, this: *mut Self) {
        if Self::ok(this) {
            OkStatus(ret);
        } else {
            *ret = Status::absl_new_Status_ref_58f20(&raw mut (*this).base.status_);
        }
    }
}

impl StatusOr_c69a {
    pub unsafe fn status(ret: *mut Status, this: *mut Self) {
        if Self::ok(this) {
            OkStatus(ret);
        } else {
            *ret = Status::absl_new_Status_ref_58f20(&raw mut (*this).base.status_);
        }
    }
}

impl StatusOr_dac1 {
    pub unsafe fn status(ret: *mut Status, this: *mut Self) {
        if Self::ok(this) {
            OkStatus(ret);
        } else {
            *ret = Status::absl_new_Status_ref_58f20(&raw mut (*this).base.status_);
        }
    }
}

impl StatusOr_7880 {
    pub unsafe fn status(ret: *mut Status, this: *mut Self) {
        if Self::ok(this) {
            OkStatus(ret);
        } else {
            *ret = Status::absl_new_Status_ref_58f20(&raw mut (*this).base.status_);
        }
    }
}

impl StatusOr_c1d8 {
    pub unsafe fn status(ret: *mut Status, this: *mut Self) {
        if Self::ok(this) {
            OkStatus(ret);
        } else {
            *ret = Status::absl_new_Status_ref_58f20(&raw mut (*this).base.status_);
        }
    }
}

impl StatusOr_4eef {
    pub unsafe fn status(ret: *mut Status, this: *mut Self) {
        if Self::ok(this) {
            OkStatus(ret);
        } else {
            *ret = Status::absl_new_Status_ref_58f20(&raw mut (*this).base.status_);
        }
    }
}

impl StatusOr_fbb2 {
    pub unsafe fn status(ret: *mut Status, this: *mut Self) {
        if Self::ok(this) {
            OkStatus(ret);
        } else {
            *ret = Status::absl_new_Status_ref_58f20(&raw mut (*this).base.status_);
        }
    }
}

impl StatusOr_5ea9 {
    pub unsafe fn status(ret: *mut Status, this: *mut Self) {
        if Self::ok(this) {
            OkStatus(ret);
        } else {
            *ret = Status::absl_new_Status_ref_58f20(&raw mut (*this).base.status_);
        }
    }
}

impl StatusOr_99e3 {
    pub unsafe fn status(ret: *mut Status, this: *mut Self) {
        if Self::ok(this) {
            OkStatus(ret);
        } else {
            *ret = Status::absl_new_Status_ref_58f20(&raw mut (*this).base.status_);
        }
    }
}

impl StatusOr_5ffb {
    pub unsafe fn status(ret: *mut Status, this: *mut Self) {
        if Self::ok(this) {
            OkStatus(ret);
        } else {
            *ret = Status::absl_new_Status_ref_58f20(&raw mut (*this).base.status_);
        }
    }
}

impl StatusOr_3308 {
    pub unsafe fn status(ret: *mut Status, this: *mut Self) {
        if Self::ok(this) {
            OkStatus(ret);
        } else {
            *ret = Status::absl_new_Status_ref_58f20(&raw mut (*this).base.status_);
        }
    }
}

impl StatusOr_068a {
    pub unsafe fn status(ret: *mut Status, this: *mut Self) {
        if Self::ok(this) {
            OkStatus(ret);
        } else {
            *ret = Status::absl_new_Status_ref_58f20(&raw mut (*this).base.status_);
        }
    }
}

impl StatusOr_149d {
    pub unsafe fn status(ret: *mut Status, this: *mut Self) {
        if Self::ok(this) {
            OkStatus(ret);
        } else {
            *ret = Status::absl_new_Status_ref_58f20(&raw mut (*this).base.status_);
        }
    }
}

impl StatusOr_variant_Flag_Flag {
    pub unsafe fn status(ret: *mut Status, this: *mut Self) {
        if Self::ok(this) {
            OkStatus(ret);
        } else {
            *ret = Status::absl_new_Status_ref_58f20(&raw mut (*this).base.status_);
        }
    }
}

impl StatusOr_vector_Edge {
    pub unsafe fn status(ret: *mut Status, this: *mut Self) {
        if Self::ok(this) {
            OkStatus(ret);
        } else {
            *ret = Status::absl_new_Status_ref_58f20(&raw mut (*this).base.status_);
        }
    }
}

impl StatusOr_vector_i32 {
    pub unsafe fn status(ret: *mut Status, this: *mut Self) {
        if Self::ok(this) {
            OkStatus(ret);
        } else {
            *ret = Status::absl_new_Status_ref_58f20(&raw mut (*this).base.status_);
        }
    }
}

impl StatusOr_vector_string {
    pub unsafe fn status(ret: *mut Status, this: *mut Self) {
        if Self::ok(this) {
            OkStatus(ret);
        } else {
            *ret = Status::absl_new_Status_ref_58f20(&raw mut (*this).base.status_);
        }
    }
}

impl StatusOr_vector_u8 {
    pub unsafe fn status(ret: *mut Status, this: *mut Self) {
        if Self::ok(this) {
            OkStatus(ret);
        } else {
            *ret = Status::absl_new_Status_ref_58f20(&raw mut (*this).base.status_);
        }
    }
}

impl StatusOr_vector_u16 {
    pub unsafe fn status(ret: *mut Status, this: *mut Self) {
        if Self::ok(this) {
            OkStatus(ret);
        } else {
            *ret = Status::absl_new_Status_ref_58f20(&raw mut (*this).base.status_);
        }
    }
}

impl StatusOr_u8 {
    pub unsafe fn status(ret: *mut Status, this: *mut Self) {
        if Self::ok(this) {
            OkStatus(ret);
        } else {
            *ret = Status::absl_new_Status_ref_58f20(&raw mut (*this).base.status_);
        }
    }
}

impl StatusOr_u32 {
    pub unsafe fn status(ret: *mut Status, this: *mut Self) {
        if Self::ok(this) {
            OkStatus(ret);
        } else {
            *ret = Status::absl_new_Status_ref_58f20(&raw mut (*this).base.status_);
        }
    }
}

impl StatusOr_usize {
    pub unsafe fn status(ret: *mut Status, this: *mut Self) {
        if Self::ok(this) {
            OkStatus(ret);
        } else {
            *ret = Status::absl_new_Status_ref_58f20(&raw mut (*this).base.status_);
        }
    }
}

impl StatusOr_u16 {
    pub unsafe fn status(ret: *mut Status, this: *mut Self) {
        if Self::ok(this) {
            OkStatus(ret);
        } else {
            *ret = Status::absl_new_Status_ref_58f20(&raw mut (*this).base.status_);
        }
    }
}

impl StatusOr_Flag {
    pub unsafe fn status(ret: *mut Status, this: *mut Self) {
        if Self::ok(this) {
            OkStatus(ret);
        } else {
            *ret = Status::absl_new_Status_ref_58f20(&raw mut (*this).base.status_);
        }
    }
}
