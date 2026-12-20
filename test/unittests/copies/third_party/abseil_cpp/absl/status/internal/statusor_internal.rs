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
// From third_party/abseil-cpp/absl/status/internal/statusor_internal.h

use crate::lib::__optional::nullopt_t::nullopt_t;
use crate::lib::__optional::optional::optional_string;
use crate::lib::__utility::in_place::in_place_t;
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
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::status::statusor::{
    StatusOr_00e4, StatusOr_02d2, StatusOr_068a, StatusOr_103a, StatusOr_149d, StatusOr_14a7, StatusOr_1a1c,
    StatusOr_2655, StatusOr_3308, StatusOr_3c9e, StatusOr_3fb6, StatusOr_4693, StatusOr_47b1, StatusOr_4c5d,
    StatusOr_4d45, StatusOr_4dbb, StatusOr_4eef, StatusOr_5ea9, StatusOr_5edc, StatusOr_5ffb, StatusOr_66a2,
    StatusOr_6a39, StatusOr_6dbf, StatusOr_6f44, StatusOr_6ff8, StatusOr_7747, StatusOr_7880, StatusOr_81aa,
    StatusOr_84ae, StatusOr_8702, StatusOr_99e3, StatusOr_ASTNode, StatusOr_CopyableAny, StatusOr_Duration,
    StatusOr_ElementOfImplCorpusType, StatusOr_Flag, StatusOr_InputFileComponents, StatusOr_RemoteFile_ptr,
    StatusOr_TimeBudgetType, StatusOr_abb4, StatusOr_array_i32_4, StatusOr_array_u8_16, StatusOr_bae4, StatusOr_bba2,
    StatusOr_bd8f, StatusOr_bec1, StatusOr_bool, StatusOr_c1d8, StatusOr_c69a, StatusOr_cd92, StatusOr_d821,
    StatusOr_dac1, StatusOr_ddc9, StatusOr_e147, StatusOr_e301, StatusOr_e584, StatusOr_f401, StatusOr_f579,
    StatusOr_f64, StatusOr_fbb2, StatusOr_feb7, StatusOr_i32, StatusOr_i8, StatusOr_list_CopyableAny,
    StatusOr_list_ElementOfImplCorpusType, StatusOr_list_i32, StatusOr_list_tuple_i8,
    StatusOr_list_tuple_string_CopyableAny, StatusOr_optional_string, StatusOr_string, StatusOr_tuple_CopyableAny,
    StatusOr_tuple_CopyableAny_CopyableAny, StatusOr_tuple_ElementOfImplCorpusType,
    StatusOr_tuple_ElementOfImplCorpusType_u8, StatusOr_tuple_array_i32_4, StatusOr_tuple_bool, StatusOr_tuple_f64,
    StatusOr_tuple_i32, StatusOr_tuple_i32_i32_tuple_i32, StatusOr_tuple_i32_i32_vector_u8,
    StatusOr_tuple_i32_i32_vector_u8_bool, StatusOr_tuple_i8, StatusOr_tuple_list_CopyableAny,
    StatusOr_tuple_list_i32_list_i32, StatusOr_tuple_string, StatusOr_tuple_string_CopyableAny,
    StatusOr_tuple_string_string, StatusOr_tuple_tuple_CopyableAny, StatusOr_tuple_u32,
    StatusOr_tuple_u8_ElementOfImplCorpusType, StatusOr_tuple_variant_Flag_Flag, StatusOr_tuple_vector_i32_i32,
    StatusOr_u16, StatusOr_u32, StatusOr_u8, StatusOr_usize, StatusOr_variant_Flag_Flag, StatusOr_vector_Edge,
    StatusOr_vector_i32, StatusOr_vector_string, StatusOr_vector_u16, StatusOr_vector_u8,
};
use crate::third_party::abseil_cpp::absl::status::internal::statusor_internal::Helper;
use crate::third_party::abseil_cpp::absl::status::status::Status;
use crate::third_party::abseil_cpp::absl::status::statusor::ThrowBadStatusOrAccess;
use crate::third_party::fuzztest::src::common::crashing_input_filename::InputFileComponents;
use crate::third_party::fuzztest::src::common::remote_file::RemoteFile;
use crate::third_party::fuzztest::src::common::remote_file_oss::LocalRemoteFile;
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
use crate::third_party::fuzztest::src::fuzztest::internal::configuration::{Configuration, TimeBudgetType};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImplCorpusType;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_grammar_impl::ASTNode;

// Construct an instance of T in `p` through placement new, passing Args... to
// the constructor.
// This abstraction is here mostly for the gcc performance fix.
pub unsafe fn PlacementNew_Status_Status(p: *mut rt::c_void, args: *mut Status) {
    rt::new_at(p as *mut Status, Status::absl_new_Status_ref_58f20(args));
}

pub unsafe fn PlacementNew_Status(p: *mut rt::c_void) { rt::new_at(p as *mut Status, Status::new()); }

pub unsafe fn PlacementNew_RemoteFile_ptr_687c(p: *mut rt::c_void, args: *mut LocalRemoteFile) {
    rt::new_at(p as *mut *mut RemoteFile, args as *mut RemoteFile);
}

pub unsafe fn PlacementNew_optional_string_string(p: *mut rt::c_void, args: *mut string) {
    let p_1 = p as *mut optional_string;
    optional_string::__Cr_ctor_string_0_string_ref_389_4b8f5(p_1, args);
    p_1;
}

// Helper base class to hold the data and all operations.
// We move all this to a base class to allow mixing with the appropriate
// TraitsBase specialization.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_Duration {
    pub status_: Status,
    pub data_: Duration,
}

impl StatusOrData_Duration {
    // When T is const, we need some non-const object we can cast to void* for
    // the placement new. dummy_ is that object.
    #[inline(always)]
    pub unsafe fn dummy_(&self) -> *mut StatusOrData_Duration_Dummy {
        (&raw const *self as *mut u8).add(8) as *mut StatusOrData_Duration_Dummy
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_Time {
    pub status_: Status,
    pub data_: Time,
}

impl StatusOrData_Time {
    // When T is const, we need some non-const object we can cast to void* for
    // the placement new. dummy_ is that object.
    #[inline(always)]
    pub unsafe fn dummy_(&self) -> *mut StatusOrData_Time_Dummy {
        (&raw const *self as *mut u8).add(8) as *mut StatusOrData_Time_Dummy
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_bool {
    pub status_: Status,
    // When T is const, we need some non-const object we can cast to void* for
    // the placement new. dummy_ is that object.
    pub dummy_: StatusOrData_bool_Dummy,
}

impl StatusOrData_bool {
    #[inline(always)]
    pub unsafe fn data_(&self) -> *mut bool { (&raw const *self as *mut u8).add(8) as *mut bool }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_i8 {
    pub status_: Status,
    // When T is const, we need some non-const object we can cast to void* for
    // the placement new. dummy_ is that object.
    pub dummy_: StatusOrData_i8_Dummy,
}

impl StatusOrData_i8 {
    #[inline(always)]
    pub unsafe fn data_(&self) -> *mut i8 { (&raw const *self as *mut u8).add(8) as *mut i8 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_f64 {
    pub status_: Status,
    pub data_: f64,
}

impl StatusOrData_f64 {
    // When T is const, we need some non-const object we can cast to void* for
    // the placement new. dummy_ is that object.
    #[inline(always)]
    pub unsafe fn dummy_(&self) -> *mut StatusOrData_f64_Dummy {
        (&raw const *self as *mut u8).add(8) as *mut StatusOrData_f64_Dummy
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_LocalRemoteFile_ptr {
    pub status_: Status,
    pub data_: *mut LocalRemoteFile,
}

impl StatusOrData_LocalRemoteFile_ptr {
    // When T is const, we need some non-const object we can cast to void* for
    // the placement new. dummy_ is that object.
    #[inline(always)]
    pub unsafe fn dummy_(&self) -> *mut StatusOrData_LocalRemoteFile_ptr_Dummy {
        (&raw const *self as *mut u8).add(8) as *mut StatusOrData_LocalRemoteFile_ptr_Dummy
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_Configuration {
    pub status_: Status,
    pub data_: Configuration,
}

impl StatusOrData_Configuration {
    // When T is const, we need some non-const object we can cast to void* for
    // the placement new. dummy_ is that object.
    #[inline(always)]
    pub unsafe fn dummy_(&self) -> *mut StatusOrData_Configuration_Dummy {
        (&raw const *self as *mut u8).add(8) as *mut StatusOrData_Configuration_Dummy
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_CopyableAny {
    pub status_: Status,
    pub data_: CopyableAny,
}

impl StatusOrData_CopyableAny {
    // When T is const, we need some non-const object we can cast to void* for
    // the placement new. dummy_ is that object.
    #[inline(always)]
    pub unsafe fn dummy_(&self) -> *mut StatusOrData_CopyableAny_Dummy {
        (&raw const *self as *mut u8).add(8) as *mut StatusOrData_CopyableAny_Dummy
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_ElementOfImplCorpusType {
    pub status_: Status,
    pub data_: ElementOfImplCorpusType,
}

impl StatusOrData_ElementOfImplCorpusType {
    // When T is const, we need some non-const object we can cast to void* for
    // the placement new. dummy_ is that object.
    #[inline(always)]
    pub unsafe fn dummy_(&self) -> *mut StatusOrData_ElementOfImplCorpusType_Dummy {
        (&raw const *self as *mut u8).add(8) as *mut StatusOrData_ElementOfImplCorpusType_Dummy
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_InputFileComponents {
    pub status_: Status,
    pub data_: InputFileComponents,
}

impl StatusOrData_InputFileComponents {
    // When T is const, we need some non-const object we can cast to void* for
    // the placement new. dummy_ is that object.
    #[inline(always)]
    pub unsafe fn dummy_(&self) -> *mut StatusOrData_InputFileComponents_Dummy {
        (&raw const *self as *mut u8).add(8) as *mut StatusOrData_InputFileComponents_Dummy
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_RemoteFile_ptr {
    pub status_: Status,
    pub data_: *mut RemoteFile,
}

impl StatusOrData_RemoteFile_ptr {
    // When T is const, we need some non-const object we can cast to void* for
    // the placement new. dummy_ is that object.
    #[inline(always)]
    pub unsafe fn dummy_(&self) -> *mut StatusOrData_RemoteFile_ptr_Dummy {
        (&raw const *self as *mut u8).add(8) as *mut StatusOrData_RemoteFile_ptr_Dummy
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_TimeBudgetType {
    pub status_: Status,
    pub data_: TimeBudgetType,
}

impl StatusOrData_TimeBudgetType {
    // When T is const, we need some non-const object we can cast to void* for
    // the placement new. dummy_ is that object.
    #[inline(always)]
    pub unsafe fn dummy_(&self) -> *mut StatusOrData_TimeBudgetType_Dummy {
        (&raw const *self as *mut u8).add(8) as *mut StatusOrData_TimeBudgetType_Dummy
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_ASTNode {
    pub status_: Status,
    pub data_: ASTNode,
}

impl StatusOrData_ASTNode {
    // When T is const, we need some non-const object we can cast to void* for
    // the placement new. dummy_ is that object.
    #[inline(always)]
    pub unsafe fn dummy_(&self) -> *mut StatusOrData_ASTNode_Dummy {
        (&raw const *self as *mut u8).add(8) as *mut StatusOrData_ASTNode_Dummy
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_i32 {
    pub status_: Status,
    pub data_: i32,
}

impl StatusOrData_i32 {
    // When T is const, we need some non-const object we can cast to void* for
    // the placement new. dummy_ is that object.
    #[inline(always)]
    pub unsafe fn dummy_(&self) -> *mut StatusOrData_i32_Dummy {
        (&raw const *self as *mut u8).add(8) as *mut StatusOrData_i32_Dummy
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_isize {
    pub status_: Status,
    pub data_: isize,
}

impl StatusOrData_isize {
    // When T is const, we need some non-const object we can cast to void* for
    // the placement new. dummy_ is that object.
    #[inline(always)]
    pub unsafe fn dummy_(&self) -> *mut StatusOrData_isize_Dummy {
        (&raw const *self as *mut u8).add(8) as *mut StatusOrData_isize_Dummy
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_array_i32_4 {
    pub status_: Status,
    pub data_: array_i32_4,
}

impl StatusOrData_array_i32_4 {
    // When T is const, we need some non-const object we can cast to void* for
    // the placement new. dummy_ is that object.
    #[inline(always)]
    pub unsafe fn dummy_(&self) -> *mut StatusOrData_array_i32_4_Dummy {
        (&raw const *self as *mut u8).add(8) as *mut StatusOrData_array_i32_4_Dummy
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_array_u8_16 {
    pub status_: Status,
    pub data_: array_u8_16,
}

impl StatusOrData_array_u8_16 {
    // When T is const, we need some non-const object we can cast to void* for
    // the placement new. dummy_ is that object.
    #[inline(always)]
    pub unsafe fn dummy_(&self) -> *mut StatusOrData_array_u8_16_Dummy {
        (&raw const *self as *mut u8).add(8) as *mut StatusOrData_array_u8_16_Dummy
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_list_CopyableAny {
    pub status_: Status,
    pub data_: list_CopyableAny,
}

impl StatusOrData_list_CopyableAny {
    // When T is const, we need some non-const object we can cast to void* for
    // the placement new. dummy_ is that object.
    #[inline(always)]
    pub unsafe fn dummy_(&self) -> *mut StatusOrData_list_CopyableAny_Dummy {
        (&raw const *self as *mut u8).add(8) as *mut StatusOrData_list_CopyableAny_Dummy
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_list_ElementOfImplCorpusType {
    pub status_: Status,
    pub data_: list_ElementOfImplCorpusType,
}

impl StatusOrData_list_ElementOfImplCorpusType {
    // When T is const, we need some non-const object we can cast to void* for
    // the placement new. dummy_ is that object.
    #[inline(always)]
    pub unsafe fn dummy_(&self) -> *mut StatusOrData_list_ElementOfImplCorpusType_Dummy {
        (&raw const *self as *mut u8).add(8) as *mut StatusOrData_list_ElementOfImplCorpusType_Dummy
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_list_i32 {
    pub status_: Status,
    pub data_: list_i32,
}

impl StatusOrData_list_i32 {
    // When T is const, we need some non-const object we can cast to void* for
    // the placement new. dummy_ is that object.
    #[inline(always)]
    pub unsafe fn dummy_(&self) -> *mut StatusOrData_list_i32_Dummy {
        (&raw const *self as *mut u8).add(8) as *mut StatusOrData_list_i32_Dummy
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_list_tuple_i8 {
    pub status_: Status,
    pub data_: list_tuple_i8,
}

impl StatusOrData_list_tuple_i8 {
    // When T is const, we need some non-const object we can cast to void* for
    // the placement new. dummy_ is that object.
    #[inline(always)]
    pub unsafe fn dummy_(&self) -> *mut StatusOrData_list_tuple_i8_Dummy {
        (&raw const *self as *mut u8).add(8) as *mut StatusOrData_list_tuple_i8_Dummy
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_e9d9 {
    pub status_: Status,
    pub data_: list_db77,
}

impl StatusOrData_e9d9 {
    // When T is const, we need some non-const object we can cast to void* for
    // the placement new. dummy_ is that object.
    #[inline(always)]
    pub unsafe fn dummy_(&self) -> *mut StatusOrData_e9d9_Dummy {
        (&raw const *self as *mut u8).add(8) as *mut StatusOrData_e9d9_Dummy
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_8bf5 {
    pub status_: Status,
    pub data_: list_tuple_ElementOfImplCorpusType_u8,
}

impl StatusOrData_8bf5 {
    // When T is const, we need some non-const object we can cast to void* for
    // the placement new. dummy_ is that object.
    #[inline(always)]
    pub unsafe fn dummy_(&self) -> *mut StatusOrData_8bf5_Dummy {
        (&raw const *self as *mut u8).add(8) as *mut StatusOrData_8bf5_Dummy
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_a33b {
    pub status_: Status,
    pub data_: list_6dd3,
}

impl StatusOrData_a33b {
    // When T is const, we need some non-const object we can cast to void* for
    // the placement new. dummy_ is that object.
    #[inline(always)]
    pub unsafe fn dummy_(&self) -> *mut StatusOrData_a33b_Dummy {
        (&raw const *self as *mut u8).add(8) as *mut StatusOrData_a33b_Dummy
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_list_tuple_string_CopyableAny {
    pub status_: Status,
    pub data_: list_tuple_string_CopyableAny,
}

impl StatusOrData_list_tuple_string_CopyableAny {
    // When T is const, we need some non-const object we can cast to void* for
    // the placement new. dummy_ is that object.
    #[inline(always)]
    pub unsafe fn dummy_(&self) -> *mut StatusOrData_list_tuple_string_CopyableAny_Dummy {
        (&raw const *self as *mut u8).add(8) as *mut StatusOrData_list_tuple_string_CopyableAny_Dummy
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_1883 {
    pub status_: Status,
    pub data_: list_ff33,
}

impl StatusOrData_1883 {
    // When T is const, we need some non-const object we can cast to void* for
    // the placement new. dummy_ is that object.
    #[inline(always)]
    pub unsafe fn dummy_(&self) -> *mut StatusOrData_1883_Dummy {
        (&raw const *self as *mut u8).add(8) as *mut StatusOrData_1883_Dummy
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_3adf {
    pub status_: Status,
    pub data_: list_98dd,
}

impl StatusOrData_3adf {
    // When T is const, we need some non-const object we can cast to void* for
    // the placement new. dummy_ is that object.
    #[inline(always)]
    pub unsafe fn dummy_(&self) -> *mut StatusOrData_3adf_Dummy {
        (&raw const *self as *mut u8).add(8) as *mut StatusOrData_3adf_Dummy
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_8ff4 {
    pub status_: Status,
    pub data_: list_c7b7,
}

impl StatusOrData_8ff4 {
    // When T is const, we need some non-const object we can cast to void* for
    // the placement new. dummy_ is that object.
    #[inline(always)]
    pub unsafe fn dummy_(&self) -> *mut StatusOrData_8ff4_Dummy {
        (&raw const *self as *mut u8).add(8) as *mut StatusOrData_8ff4_Dummy
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_4fe9 {
    pub status_: Status,
    pub data_: list_c801,
}

impl StatusOrData_4fe9 {
    // When T is const, we need some non-const object we can cast to void* for
    // the placement new. dummy_ is that object.
    #[inline(always)]
    pub unsafe fn dummy_(&self) -> *mut StatusOrData_4fe9_Dummy {
        (&raw const *self as *mut u8).add(8) as *mut StatusOrData_4fe9_Dummy
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_0fc0 {
    pub status_: Status,
    pub data_: list_tuple_u8_ElementOfImplCorpusType,
}

impl StatusOrData_0fc0 {
    // When T is const, we need some non-const object we can cast to void* for
    // the placement new. dummy_ is that object.
    #[inline(always)]
    pub unsafe fn dummy_(&self) -> *mut StatusOrData_0fc0_Dummy {
        (&raw const *self as *mut u8).add(8) as *mut StatusOrData_0fc0_Dummy
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_ef8a {
    pub status_: Status,
    pub data_: list_24c3,
}

impl StatusOrData_ef8a {
    // When T is const, we need some non-const object we can cast to void* for
    // the placement new. dummy_ is that object.
    #[inline(always)]
    pub unsafe fn dummy_(&self) -> *mut StatusOrData_ef8a_Dummy {
        (&raw const *self as *mut u8).add(8) as *mut StatusOrData_ef8a_Dummy
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_optional_string {
    pub status_: Status,
    pub data_: optional_string,
}

impl StatusOrData_optional_string {
    // When T is const, we need some non-const object we can cast to void* for
    // the placement new. dummy_ is that object.
    #[inline(always)]
    pub unsafe fn dummy_(&self) -> *mut StatusOrData_optional_string_Dummy {
        (&raw const *self as *mut u8).add(8) as *mut StatusOrData_optional_string_Dummy
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_string {
    pub status_: Status,
    pub data_: string,
}

impl StatusOrData_string {
    // When T is const, we need some non-const object we can cast to void* for
    // the placement new. dummy_ is that object.
    #[inline(always)]
    pub unsafe fn dummy_(&self) -> *mut StatusOrData_string_Dummy {
        (&raw const *self as *mut u8).add(8) as *mut StatusOrData_string_Dummy
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_string_view {
    pub status_: Status,
    pub data_: string_view,
}

impl StatusOrData_string_view {
    // When T is const, we need some non-const object we can cast to void* for
    // the placement new. dummy_ is that object.
    #[inline(always)]
    pub unsafe fn dummy_(&self) -> *mut StatusOrData_string_view_Dummy {
        (&raw const *self as *mut u8).add(8) as *mut StatusOrData_string_view_Dummy
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_tuple_bool {
    pub status_: Status,
    // When T is const, we need some non-const object we can cast to void* for
    // the placement new. dummy_ is that object.
    pub dummy_: StatusOrData_tuple_bool_Dummy,
}

impl StatusOrData_tuple_bool {
    #[inline(always)]
    pub unsafe fn data_(&self) -> *mut tuple_bool { (&raw const *self as *mut u8).add(8) as *mut tuple_bool }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_tuple_i8 {
    pub status_: Status,
    // When T is const, we need some non-const object we can cast to void* for
    // the placement new. dummy_ is that object.
    pub dummy_: StatusOrData_tuple_i8_Dummy,
}

impl StatusOrData_tuple_i8 {
    #[inline(always)]
    pub unsafe fn data_(&self) -> *mut tuple_i8 { (&raw const *self as *mut u8).add(8) as *mut tuple_i8 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_tuple_f64 {
    pub status_: Status,
    pub data_: tuple_f64,
}

impl StatusOrData_tuple_f64 {
    // When T is const, we need some non-const object we can cast to void* for
    // the placement new. dummy_ is that object.
    #[inline(always)]
    pub unsafe fn dummy_(&self) -> *mut StatusOrData_tuple_f64_Dummy {
        (&raw const *self as *mut u8).add(8) as *mut StatusOrData_tuple_f64_Dummy
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_22d6 {
    pub status_: Status,
    pub data_: tuple_CopyableAny_7dda,
}

impl StatusOrData_22d6 {
    // When T is const, we need some non-const object we can cast to void* for
    // the placement new. dummy_ is that object.
    #[inline(always)]
    pub unsafe fn dummy_(&self) -> *mut StatusOrData_22d6_Dummy {
        (&raw const *self as *mut u8).add(8) as *mut StatusOrData_22d6_Dummy
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_61d8 {
    pub status_: Status,
    pub data_: tuple_CopyableAny_aefe,
}

impl StatusOrData_61d8 {
    // When T is const, we need some non-const object we can cast to void* for
    // the placement new. dummy_ is that object.
    #[inline(always)]
    pub unsafe fn dummy_(&self) -> *mut StatusOrData_61d8_Dummy {
        (&raw const *self as *mut u8).add(8) as *mut StatusOrData_61d8_Dummy
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_tuple_CopyableAny_CopyableAny {
    pub status_: Status,
    pub data_: tuple_CopyableAny_CopyableAny,
}

impl StatusOrData_tuple_CopyableAny_CopyableAny {
    // When T is const, we need some non-const object we can cast to void* for
    // the placement new. dummy_ is that object.
    #[inline(always)]
    pub unsafe fn dummy_(&self) -> *mut StatusOrData_tuple_CopyableAny_CopyableAny_Dummy {
        (&raw const *self as *mut u8).add(8) as *mut StatusOrData_tuple_CopyableAny_CopyableAny_Dummy
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_tuple_CopyableAny {
    pub status_: Status,
    pub data_: tuple_CopyableAny,
}

impl StatusOrData_tuple_CopyableAny {
    // When T is const, we need some non-const object we can cast to void* for
    // the placement new. dummy_ is that object.
    #[inline(always)]
    pub unsafe fn dummy_(&self) -> *mut StatusOrData_tuple_CopyableAny_Dummy {
        (&raw const *self as *mut u8).add(8) as *mut StatusOrData_tuple_CopyableAny_Dummy
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_54e9 {
    pub status_: Status,
    pub data_: tuple_b38f,
}

impl StatusOrData_54e9 {
    // When T is const, we need some non-const object we can cast to void* for
    // the placement new. dummy_ is that object.
    #[inline(always)]
    pub unsafe fn dummy_(&self) -> *mut StatusOrData_54e9_Dummy {
        (&raw const *self as *mut u8).add(8) as *mut StatusOrData_54e9_Dummy
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_d33b {
    pub status_: Status,
    pub data_: tuple_1705,
}

impl StatusOrData_d33b {
    // When T is const, we need some non-const object we can cast to void* for
    // the placement new. dummy_ is that object.
    #[inline(always)]
    pub unsafe fn dummy_(&self) -> *mut StatusOrData_d33b_Dummy {
        (&raw const *self as *mut u8).add(8) as *mut StatusOrData_d33b_Dummy
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_02ea {
    pub status_: Status,
    pub data_: tuple_c20e,
}

impl StatusOrData_02ea {
    // When T is const, we need some non-const object we can cast to void* for
    // the placement new. dummy_ is that object.
    #[inline(always)]
    pub unsafe fn dummy_(&self) -> *mut StatusOrData_02ea_Dummy {
        (&raw const *self as *mut u8).add(8) as *mut StatusOrData_02ea_Dummy
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_2ad4 {
    pub status_: Status,
    pub data_: tuple_5abf,
}

impl StatusOrData_2ad4 {
    // When T is const, we need some non-const object we can cast to void* for
    // the placement new. dummy_ is that object.
    #[inline(always)]
    pub unsafe fn dummy_(&self) -> *mut StatusOrData_2ad4_Dummy {
        (&raw const *self as *mut u8).add(8) as *mut StatusOrData_2ad4_Dummy
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_93ba {
    pub status_: Status,
    pub data_: tuple_8723,
}

impl StatusOrData_93ba {
    // When T is const, we need some non-const object we can cast to void* for
    // the placement new. dummy_ is that object.
    #[inline(always)]
    pub unsafe fn dummy_(&self) -> *mut StatusOrData_93ba_Dummy {
        (&raw const *self as *mut u8).add(8) as *mut StatusOrData_93ba_Dummy
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_0887 {
    pub status_: Status,
    pub data_: tuple_59c5,
}

impl StatusOrData_0887 {
    // When T is const, we need some non-const object we can cast to void* for
    // the placement new. dummy_ is that object.
    #[inline(always)]
    pub unsafe fn dummy_(&self) -> *mut StatusOrData_0887_Dummy {
        (&raw const *self as *mut u8).add(8) as *mut StatusOrData_0887_Dummy
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_1829 {
    pub status_: Status,
    pub data_: tuple_cefd,
}

impl StatusOrData_1829 {
    // When T is const, we need some non-const object we can cast to void* for
    // the placement new. dummy_ is that object.
    #[inline(always)]
    pub unsafe fn dummy_(&self) -> *mut StatusOrData_1829_Dummy {
        (&raw const *self as *mut u8).add(8) as *mut StatusOrData_1829_Dummy
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_a675 {
    pub status_: Status,
    pub data_: tuple_225c,
}

impl StatusOrData_a675 {
    // When T is const, we need some non-const object we can cast to void* for
    // the placement new. dummy_ is that object.
    #[inline(always)]
    pub unsafe fn dummy_(&self) -> *mut StatusOrData_a675_Dummy {
        (&raw const *self as *mut u8).add(8) as *mut StatusOrData_a675_Dummy
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_7b8a {
    pub status_: Status,
    pub data_: tuple_292b,
}

impl StatusOrData_7b8a {
    // When T is const, we need some non-const object we can cast to void* for
    // the placement new. dummy_ is that object.
    #[inline(always)]
    pub unsafe fn dummy_(&self) -> *mut StatusOrData_7b8a_Dummy {
        (&raw const *self as *mut u8).add(8) as *mut StatusOrData_7b8a_Dummy
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_tuple_ElementOfImplCorpusType_u8 {
    pub status_: Status,
    pub data_: tuple_ElementOfImplCorpusType_u8,
}

impl StatusOrData_tuple_ElementOfImplCorpusType_u8 {
    // When T is const, we need some non-const object we can cast to void* for
    // the placement new. dummy_ is that object.
    #[inline(always)]
    pub unsafe fn dummy_(&self) -> *mut StatusOrData_tuple_ElementOfImplCorpusType_u8_Dummy {
        (&raw const *self as *mut u8).add(8) as *mut StatusOrData_tuple_ElementOfImplCorpusType_u8_Dummy
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_tuple_ElementOfImplCorpusType {
    pub status_: Status,
    pub data_: tuple_ElementOfImplCorpusType,
}

impl StatusOrData_tuple_ElementOfImplCorpusType {
    // When T is const, we need some non-const object we can cast to void* for
    // the placement new. dummy_ is that object.
    #[inline(always)]
    pub unsafe fn dummy_(&self) -> *mut StatusOrData_tuple_ElementOfImplCorpusType_Dummy {
        (&raw const *self as *mut u8).add(8) as *mut StatusOrData_tuple_ElementOfImplCorpusType_Dummy
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_d8f2 {
    pub status_: Status,
    pub data_: tuple_ASTNode_CopyableAny_CopyableAny,
}

impl StatusOrData_d8f2 {
    // When T is const, we need some non-const object we can cast to void* for
    // the placement new. dummy_ is that object.
    #[inline(always)]
    pub unsafe fn dummy_(&self) -> *mut StatusOrData_d8f2_Dummy {
        (&raw const *self as *mut u8).add(8) as *mut StatusOrData_d8f2_Dummy
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_tuple_i32_i32_tuple_i32 {
    pub status_: Status,
    pub data_: tuple_i32_i32_tuple_i32,
}

impl StatusOrData_tuple_i32_i32_tuple_i32 {
    // When T is const, we need some non-const object we can cast to void* for
    // the placement new. dummy_ is that object.
    #[inline(always)]
    pub unsafe fn dummy_(&self) -> *mut StatusOrData_tuple_i32_i32_tuple_i32_Dummy {
        (&raw const *self as *mut u8).add(8) as *mut StatusOrData_tuple_i32_i32_tuple_i32_Dummy
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_tuple_i32_i32_vector_u8_bool {
    pub status_: Status,
    pub data_: tuple_i32_i32_vector_u8_bool,
}

impl StatusOrData_tuple_i32_i32_vector_u8_bool {
    // When T is const, we need some non-const object we can cast to void* for
    // the placement new. dummy_ is that object.
    #[inline(always)]
    pub unsafe fn dummy_(&self) -> *mut StatusOrData_tuple_i32_i32_vector_u8_bool_Dummy {
        (&raw const *self as *mut u8).add(8) as *mut StatusOrData_tuple_i32_i32_vector_u8_bool_Dummy
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_tuple_i32_i32_vector_u8 {
    pub status_: Status,
    pub data_: tuple_i32_i32_vector_u8,
}

impl StatusOrData_tuple_i32_i32_vector_u8 {
    // When T is const, we need some non-const object we can cast to void* for
    // the placement new. dummy_ is that object.
    #[inline(always)]
    pub unsafe fn dummy_(&self) -> *mut StatusOrData_tuple_i32_i32_vector_u8_Dummy {
        (&raw const *self as *mut u8).add(8) as *mut StatusOrData_tuple_i32_i32_vector_u8_Dummy
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_tuple_i32 {
    pub status_: Status,
    pub data_: tuple_i32,
}

impl StatusOrData_tuple_i32 {
    // When T is const, we need some non-const object we can cast to void* for
    // the placement new. dummy_ is that object.
    #[inline(always)]
    pub unsafe fn dummy_(&self) -> *mut StatusOrData_tuple_i32_Dummy {
        (&raw const *self as *mut u8).add(8) as *mut StatusOrData_tuple_i32_Dummy
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_tuple_array_i32_4 {
    pub status_: Status,
    pub data_: tuple_array_i32_4,
}

impl StatusOrData_tuple_array_i32_4 {
    // When T is const, we need some non-const object we can cast to void* for
    // the placement new. dummy_ is that object.
    #[inline(always)]
    pub unsafe fn dummy_(&self) -> *mut StatusOrData_tuple_array_i32_4_Dummy {
        (&raw const *self as *mut u8).add(8) as *mut StatusOrData_tuple_array_i32_4_Dummy
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_tuple_list_CopyableAny {
    pub status_: Status,
    pub data_: tuple_list_CopyableAny,
}

impl StatusOrData_tuple_list_CopyableAny {
    // When T is const, we need some non-const object we can cast to void* for
    // the placement new. dummy_ is that object.
    #[inline(always)]
    pub unsafe fn dummy_(&self) -> *mut StatusOrData_tuple_list_CopyableAny_Dummy {
        (&raw const *self as *mut u8).add(8) as *mut StatusOrData_tuple_list_CopyableAny_Dummy
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_tuple_list_i32_list_i32 {
    pub status_: Status,
    pub data_: tuple_list_i32_list_i32,
}

impl StatusOrData_tuple_list_i32_list_i32 {
    // When T is const, we need some non-const object we can cast to void* for
    // the placement new. dummy_ is that object.
    #[inline(always)]
    pub unsafe fn dummy_(&self) -> *mut StatusOrData_tuple_list_i32_list_i32_Dummy {
        (&raw const *self as *mut u8).add(8) as *mut StatusOrData_tuple_list_i32_list_i32_Dummy
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_b75c {
    pub status_: Status,
    pub data_: tuple_fff1,
}

impl StatusOrData_b75c {
    // When T is const, we need some non-const object we can cast to void* for
    // the placement new. dummy_ is that object.
    #[inline(always)]
    pub unsafe fn dummy_(&self) -> *mut StatusOrData_b75c_Dummy {
        (&raw const *self as *mut u8).add(8) as *mut StatusOrData_b75c_Dummy
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_38c8 {
    pub status_: Status,
    pub data_: tuple_list_tuple_string_CopyableAny,
}

impl StatusOrData_38c8 {
    // When T is const, we need some non-const object we can cast to void* for
    // the placement new. dummy_ is that object.
    #[inline(always)]
    pub unsafe fn dummy_(&self) -> *mut StatusOrData_38c8_Dummy {
        (&raw const *self as *mut u8).add(8) as *mut StatusOrData_38c8_Dummy
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_2152 {
    pub status_: Status,
    pub data_: tuple_4b37,
}

impl StatusOrData_2152 {
    // When T is const, we need some non-const object we can cast to void* for
    // the placement new. dummy_ is that object.
    #[inline(always)]
    pub unsafe fn dummy_(&self) -> *mut StatusOrData_2152_Dummy {
        (&raw const *self as *mut u8).add(8) as *mut StatusOrData_2152_Dummy
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_a861 {
    pub status_: Status,
    pub data_: tuple_7018,
}

impl StatusOrData_a861 {
    // When T is const, we need some non-const object we can cast to void* for
    // the placement new. dummy_ is that object.
    #[inline(always)]
    pub unsafe fn dummy_(&self) -> *mut StatusOrData_a861_Dummy {
        (&raw const *self as *mut u8).add(8) as *mut StatusOrData_a861_Dummy
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_da2f {
    pub status_: Status,
    pub data_: tuple_a178,
}

impl StatusOrData_da2f {
    // When T is const, we need some non-const object we can cast to void* for
    // the placement new. dummy_ is that object.
    #[inline(always)]
    pub unsafe fn dummy_(&self) -> *mut StatusOrData_da2f_Dummy {
        (&raw const *self as *mut u8).add(8) as *mut StatusOrData_da2f_Dummy
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_61c5 {
    pub status_: Status,
    pub data_: tuple_5bd2,
}

impl StatusOrData_61c5 {
    // When T is const, we need some non-const object we can cast to void* for
    // the placement new. dummy_ is that object.
    #[inline(always)]
    pub unsafe fn dummy_(&self) -> *mut StatusOrData_61c5_Dummy {
        (&raw const *self as *mut u8).add(8) as *mut StatusOrData_61c5_Dummy
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_8bd2 {
    pub status_: Status,
    pub data_: tuple_44cc,
}

impl StatusOrData_8bd2 {
    // When T is const, we need some non-const object we can cast to void* for
    // the placement new. dummy_ is that object.
    #[inline(always)]
    pub unsafe fn dummy_(&self) -> *mut StatusOrData_8bd2_Dummy {
        (&raw const *self as *mut u8).add(8) as *mut StatusOrData_8bd2_Dummy
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_tuple_string_CopyableAny {
    pub status_: Status,
    pub data_: tuple_string_CopyableAny,
}

impl StatusOrData_tuple_string_CopyableAny {
    // When T is const, we need some non-const object we can cast to void* for
    // the placement new. dummy_ is that object.
    #[inline(always)]
    pub unsafe fn dummy_(&self) -> *mut StatusOrData_tuple_string_CopyableAny_Dummy {
        (&raw const *self as *mut u8).add(8) as *mut StatusOrData_tuple_string_CopyableAny_Dummy
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_tuple_string_string {
    pub status_: Status,
    pub data_: tuple_string_string,
}

impl StatusOrData_tuple_string_string {
    // When T is const, we need some non-const object we can cast to void* for
    // the placement new. dummy_ is that object.
    #[inline(always)]
    pub unsafe fn dummy_(&self) -> *mut StatusOrData_tuple_string_string_Dummy {
        (&raw const *self as *mut u8).add(8) as *mut StatusOrData_tuple_string_string_Dummy
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_tuple_string {
    pub status_: Status,
    pub data_: tuple_string,
}

impl StatusOrData_tuple_string {
    // When T is const, we need some non-const object we can cast to void* for
    // the placement new. dummy_ is that object.
    #[inline(always)]
    pub unsafe fn dummy_(&self) -> *mut StatusOrData_tuple_string_Dummy {
        (&raw const *self as *mut u8).add(8) as *mut StatusOrData_tuple_string_Dummy
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_4917 {
    pub status_: Status,
    pub data_: tuple_8356,
}

impl StatusOrData_4917 {
    // When T is const, we need some non-const object we can cast to void* for
    // the placement new. dummy_ is that object.
    #[inline(always)]
    pub unsafe fn dummy_(&self) -> *mut StatusOrData_4917_Dummy {
        (&raw const *self as *mut u8).add(8) as *mut StatusOrData_4917_Dummy
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_tuple_tuple_CopyableAny {
    pub status_: Status,
    pub data_: tuple_tuple_CopyableAny,
}

impl StatusOrData_tuple_tuple_CopyableAny {
    // When T is const, we need some non-const object we can cast to void* for
    // the placement new. dummy_ is that object.
    #[inline(always)]
    pub unsafe fn dummy_(&self) -> *mut StatusOrData_tuple_tuple_CopyableAny_Dummy {
        (&raw const *self as *mut u8).add(8) as *mut StatusOrData_tuple_tuple_CopyableAny_Dummy
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_4cde {
    pub status_: Status,
    pub data_: tuple_tuple_ElementOfImplCorpusType,
}

impl StatusOrData_4cde {
    // When T is const, we need some non-const object we can cast to void* for
    // the placement new. dummy_ is that object.
    #[inline(always)]
    pub unsafe fn dummy_(&self) -> *mut StatusOrData_4cde_Dummy {
        (&raw const *self as *mut u8).add(8) as *mut StatusOrData_4cde_Dummy
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_531b {
    pub status_: Status,
    pub data_: tuple_59d1,
}

impl StatusOrData_531b {
    // When T is const, we need some non-const object we can cast to void* for
    // the placement new. dummy_ is that object.
    #[inline(always)]
    pub unsafe fn dummy_(&self) -> *mut StatusOrData_531b_Dummy {
        (&raw const *self as *mut u8).add(8) as *mut StatusOrData_531b_Dummy
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_599d {
    pub status_: Status,
    pub data_: tuple_07ea,
}

impl StatusOrData_599d {
    // When T is const, we need some non-const object we can cast to void* for
    // the placement new. dummy_ is that object.
    #[inline(always)]
    pub unsafe fn dummy_(&self) -> *mut StatusOrData_599d_Dummy {
        (&raw const *self as *mut u8).add(8) as *mut StatusOrData_599d_Dummy
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_ca90 {
    pub status_: Status,
    pub data_: tuple_e895,
}

impl StatusOrData_ca90 {
    // When T is const, we need some non-const object we can cast to void* for
    // the placement new. dummy_ is that object.
    #[inline(always)]
    pub unsafe fn dummy_(&self) -> *mut StatusOrData_ca90_Dummy {
        (&raw const *self as *mut u8).add(8) as *mut StatusOrData_ca90_Dummy
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_5e16 {
    pub status_: Status,
    pub data_: tuple_7caf,
}

impl StatusOrData_5e16 {
    // When T is const, we need some non-const object we can cast to void* for
    // the placement new. dummy_ is that object.
    #[inline(always)]
    pub unsafe fn dummy_(&self) -> *mut StatusOrData_5e16_Dummy {
        (&raw const *self as *mut u8).add(8) as *mut StatusOrData_5e16_Dummy
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_7948 {
    pub status_: Status,
    pub data_: tuple_8365,
}

impl StatusOrData_7948 {
    // When T is const, we need some non-const object we can cast to void* for
    // the placement new. dummy_ is that object.
    #[inline(always)]
    pub unsafe fn dummy_(&self) -> *mut StatusOrData_7948_Dummy {
        (&raw const *self as *mut u8).add(8) as *mut StatusOrData_7948_Dummy
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_7c58 {
    pub status_: Status,
    pub data_: tuple_d73d,
}

impl StatusOrData_7c58 {
    // When T is const, we need some non-const object we can cast to void* for
    // the placement new. dummy_ is that object.
    #[inline(always)]
    pub unsafe fn dummy_(&self) -> *mut StatusOrData_7c58_Dummy {
        (&raw const *self as *mut u8).add(8) as *mut StatusOrData_7c58_Dummy
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_6770 {
    pub status_: Status,
    pub data_: tuple_f893,
}

impl StatusOrData_6770 {
    // When T is const, we need some non-const object we can cast to void* for
    // the placement new. dummy_ is that object.
    #[inline(always)]
    pub unsafe fn dummy_(&self) -> *mut StatusOrData_6770_Dummy {
        (&raw const *self as *mut u8).add(8) as *mut StatusOrData_6770_Dummy
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_tuple_variant_Flag_Flag {
    pub status_: Status,
    pub data_: tuple_variant_Flag_Flag,
}

impl StatusOrData_tuple_variant_Flag_Flag {
    // When T is const, we need some non-const object we can cast to void* for
    // the placement new. dummy_ is that object.
    #[inline(always)]
    pub unsafe fn dummy_(&self) -> *mut StatusOrData_tuple_variant_Flag_Flag_Dummy {
        (&raw const *self as *mut u8).add(8) as *mut StatusOrData_tuple_variant_Flag_Flag_Dummy
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_tuple_vector_i32_i32 {
    pub status_: Status,
    pub data_: tuple_vector_i32_i32,
}

impl StatusOrData_tuple_vector_i32_i32 {
    // When T is const, we need some non-const object we can cast to void* for
    // the placement new. dummy_ is that object.
    #[inline(always)]
    pub unsafe fn dummy_(&self) -> *mut StatusOrData_tuple_vector_i32_i32_Dummy {
        (&raw const *self as *mut u8).add(8) as *mut StatusOrData_tuple_vector_i32_i32_Dummy
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_tuple_u8_ElementOfImplCorpusType {
    pub status_: Status,
    pub data_: tuple_u8_ElementOfImplCorpusType,
}

impl StatusOrData_tuple_u8_ElementOfImplCorpusType {
    // When T is const, we need some non-const object we can cast to void* for
    // the placement new. dummy_ is that object.
    #[inline(always)]
    pub unsafe fn dummy_(&self) -> *mut StatusOrData_tuple_u8_ElementOfImplCorpusType_Dummy {
        (&raw const *self as *mut u8).add(8) as *mut StatusOrData_tuple_u8_ElementOfImplCorpusType_Dummy
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_tuple_u32 {
    pub status_: Status,
    pub data_: tuple_u32,
}

impl StatusOrData_tuple_u32 {
    // When T is const, we need some non-const object we can cast to void* for
    // the placement new. dummy_ is that object.
    #[inline(always)]
    pub unsafe fn dummy_(&self) -> *mut StatusOrData_tuple_u32_Dummy {
        (&raw const *self as *mut u8).add(8) as *mut StatusOrData_tuple_u32_Dummy
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_734c {
    pub status_: Status,
    pub data_: variant_i8_ElementOfImplCorpusType,
}

impl StatusOrData_734c {
    // When T is const, we need some non-const object we can cast to void* for
    // the placement new. dummy_ is that object.
    #[inline(always)]
    pub unsafe fn dummy_(&self) -> *mut StatusOrData_734c_Dummy {
        (&raw const *self as *mut u8).add(8) as *mut StatusOrData_734c_Dummy
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_c786 {
    pub status_: Status,
    pub data_: variant_CopyableAny_dc04,
}

impl StatusOrData_c786 {
    // When T is const, we need some non-const object we can cast to void* for
    // the placement new. dummy_ is that object.
    #[inline(always)]
    pub unsafe fn dummy_(&self) -> *mut StatusOrData_c786_Dummy {
        (&raw const *self as *mut u8).add(8) as *mut StatusOrData_c786_Dummy
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_abb2 {
    pub status_: Status,
    pub data_: variant_CopyableAny_f486,
}

impl StatusOrData_abb2 {
    // When T is const, we need some non-const object we can cast to void* for
    // the placement new. dummy_ is that object.
    #[inline(always)]
    pub unsafe fn dummy_(&self) -> *mut StatusOrData_abb2_Dummy {
        (&raw const *self as *mut u8).add(8) as *mut StatusOrData_abb2_Dummy
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_b605 {
    pub status_: Status,
    pub data_: variant_ede0,
}

impl StatusOrData_b605 {
    // When T is const, we need some non-const object we can cast to void* for
    // the placement new. dummy_ is that object.
    #[inline(always)]
    pub unsafe fn dummy_(&self) -> *mut StatusOrData_b605_Dummy {
        (&raw const *self as *mut u8).add(8) as *mut StatusOrData_b605_Dummy
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_4951 {
    pub status_: Status,
    pub data_: variant_ElementOfImplCorpusType_i32,
}

impl StatusOrData_4951 {
    // When T is const, we need some non-const object we can cast to void* for
    // the placement new. dummy_ is that object.
    #[inline(always)]
    pub unsafe fn dummy_(&self) -> *mut StatusOrData_4951_Dummy {
        (&raw const *self as *mut u8).add(8) as *mut StatusOrData_4951_Dummy
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_f295 {
    pub status_: Status,
    pub data_: variant_d3fa,
}

impl StatusOrData_f295 {
    // When T is const, we need some non-const object we can cast to void* for
    // the placement new. dummy_ is that object.
    #[inline(always)]
    pub unsafe fn dummy_(&self) -> *mut StatusOrData_f295_Dummy {
        (&raw const *self as *mut u8).add(8) as *mut StatusOrData_f295_Dummy
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_200a {
    pub status_: Status,
    pub data_: variant_e1d0,
}

impl StatusOrData_200a {
    // When T is const, we need some non-const object we can cast to void* for
    // the placement new. dummy_ is that object.
    #[inline(always)]
    pub unsafe fn dummy_(&self) -> *mut StatusOrData_200a_Dummy {
        (&raw const *self as *mut u8).add(8) as *mut StatusOrData_200a_Dummy
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_84c3 {
    pub status_: Status,
    pub data_: variant_ElementOfImplCorpusType_u32,
}

impl StatusOrData_84c3 {
    // When T is const, we need some non-const object we can cast to void* for
    // the placement new. dummy_ is that object.
    #[inline(always)]
    pub unsafe fn dummy_(&self) -> *mut StatusOrData_84c3_Dummy {
        (&raw const *self as *mut u8).add(8) as *mut StatusOrData_84c3_Dummy
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_649a {
    pub status_: Status,
    pub data_: variant_09ab,
}

impl StatusOrData_649a {
    // When T is const, we need some non-const object we can cast to void* for
    // the placement new. dummy_ is that object.
    #[inline(always)]
    pub unsafe fn dummy_(&self) -> *mut StatusOrData_649a_Dummy {
        (&raw const *self as *mut u8).add(8) as *mut StatusOrData_649a_Dummy
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_d9f8 {
    pub status_: Status,
    pub data_: variant_00fe,
}

impl StatusOrData_d9f8 {
    // When T is const, we need some non-const object we can cast to void* for
    // the placement new. dummy_ is that object.
    #[inline(always)]
    pub unsafe fn dummy_(&self) -> *mut StatusOrData_d9f8_Dummy {
        (&raw const *self as *mut u8).add(8) as *mut StatusOrData_d9f8_Dummy
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_a4c0 {
    pub status_: Status,
    pub data_: variant_37e9,
}

impl StatusOrData_a4c0 {
    // When T is const, we need some non-const object we can cast to void* for
    // the placement new. dummy_ is that object.
    #[inline(always)]
    pub unsafe fn dummy_(&self) -> *mut StatusOrData_a4c0_Dummy {
        (&raw const *self as *mut u8).add(8) as *mut StatusOrData_a4c0_Dummy
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_1348 {
    pub status_: Status,
    pub data_: variant_1f78,
}

impl StatusOrData_1348 {
    // When T is const, we need some non-const object we can cast to void* for
    // the placement new. dummy_ is that object.
    #[inline(always)]
    pub unsafe fn dummy_(&self) -> *mut StatusOrData_1348_Dummy {
        (&raw const *self as *mut u8).add(8) as *mut StatusOrData_1348_Dummy
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_variant_Flag_Flag {
    pub status_: Status,
    pub data_: variant_Flag_Flag,
}

impl StatusOrData_variant_Flag_Flag {
    // When T is const, we need some non-const object we can cast to void* for
    // the placement new. dummy_ is that object.
    #[inline(always)]
    pub unsafe fn dummy_(&self) -> *mut StatusOrData_variant_Flag_Flag_Dummy {
        (&raw const *self as *mut u8).add(8) as *mut StatusOrData_variant_Flag_Flag_Dummy
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_vector_Edge {
    pub status_: Status,
    pub data_: vector_Edge,
}

impl StatusOrData_vector_Edge {
    // When T is const, we need some non-const object we can cast to void* for
    // the placement new. dummy_ is that object.
    #[inline(always)]
    pub unsafe fn dummy_(&self) -> *mut StatusOrData_vector_Edge_Dummy {
        (&raw const *self as *mut u8).add(8) as *mut StatusOrData_vector_Edge_Dummy
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_vector_i32 {
    pub status_: Status,
    pub data_: vector_i32,
}

impl StatusOrData_vector_i32 {
    // When T is const, we need some non-const object we can cast to void* for
    // the placement new. dummy_ is that object.
    #[inline(always)]
    pub unsafe fn dummy_(&self) -> *mut StatusOrData_vector_i32_Dummy {
        (&raw const *self as *mut u8).add(8) as *mut StatusOrData_vector_i32_Dummy
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_vector_string {
    pub status_: Status,
    pub data_: vector_string,
}

impl StatusOrData_vector_string {
    // When T is const, we need some non-const object we can cast to void* for
    // the placement new. dummy_ is that object.
    #[inline(always)]
    pub unsafe fn dummy_(&self) -> *mut StatusOrData_vector_string_Dummy {
        (&raw const *self as *mut u8).add(8) as *mut StatusOrData_vector_string_Dummy
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_vector_u8 {
    pub status_: Status,
    pub data_: vector_u8,
}

impl StatusOrData_vector_u8 {
    // When T is const, we need some non-const object we can cast to void* for
    // the placement new. dummy_ is that object.
    #[inline(always)]
    pub unsafe fn dummy_(&self) -> *mut StatusOrData_vector_u8_Dummy {
        (&raw const *self as *mut u8).add(8) as *mut StatusOrData_vector_u8_Dummy
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_vector_u16 {
    pub status_: Status,
    pub data_: __Cr_vector_u16_afb8d,
}

impl StatusOrData_vector_u16 {
    // When T is const, we need some non-const object we can cast to void* for
    // the placement new. dummy_ is that object.
    #[inline(always)]
    pub unsafe fn dummy_(&self) -> *mut StatusOrData_vector_u16_Dummy {
        (&raw const *self as *mut u8).add(8) as *mut StatusOrData_vector_u16_Dummy
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_u8 {
    pub status_: Status,
    // When T is const, we need some non-const object we can cast to void* for
    // the placement new. dummy_ is that object.
    pub dummy_: StatusOrData_u8_Dummy,
}

impl StatusOrData_u8 {
    #[inline(always)]
    pub unsafe fn data_(&self) -> *mut u8 { (&raw const *self as *mut u8).add(8) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_u32 {
    pub status_: Status,
    pub data_: u32,
}

impl StatusOrData_u32 {
    // When T is const, we need some non-const object we can cast to void* for
    // the placement new. dummy_ is that object.
    #[inline(always)]
    pub unsafe fn dummy_(&self) -> *mut StatusOrData_u32_Dummy {
        (&raw const *self as *mut u8).add(8) as *mut StatusOrData_u32_Dummy
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_usize {
    pub status_: Status,
    pub data_: usize,
}

impl StatusOrData_usize {
    // When T is const, we need some non-const object we can cast to void* for
    // the placement new. dummy_ is that object.
    #[inline(always)]
    pub unsafe fn dummy_(&self) -> *mut StatusOrData_usize_Dummy {
        (&raw const *self as *mut u8).add(8) as *mut StatusOrData_usize_Dummy
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_u16 {
    pub status_: Status,
    pub data_: u16,
}

impl StatusOrData_u16 {
    // When T is const, we need some non-const object we can cast to void* for
    // the placement new. dummy_ is that object.
    #[inline(always)]
    pub unsafe fn dummy_(&self) -> *mut StatusOrData_u16_Dummy {
        (&raw const *self as *mut u8).add(8) as *mut StatusOrData_u16_Dummy
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_Flag {
    pub status_: Status,
    pub data_: Flag,
}

impl StatusOrData_Flag {
    // When T is const, we need some non-const object we can cast to void* for
    // the placement new. dummy_ is that object.
    #[inline(always)]
    pub unsafe fn dummy_(&self) -> *mut StatusOrData_Flag_Dummy {
        (&raw const *self as *mut u8).add(8) as *mut StatusOrData_Flag_Dummy
    }
}

impl StatusOrData_LocalRemoteFile_ptr {
    #[inline]
    pub unsafe fn MaybeMoveData(this: *mut Self) -> *mut *mut LocalRemoteFile { &raw mut (*this).data_ }
}

impl StatusOrData_string {
    #[inline]
    pub unsafe fn MaybeMoveData(this: *mut Self) -> *mut string { &raw mut (*this).data_ }
}

impl StatusOrData_RemoteFile_ptr {
    #[inline]
    pub unsafe fn ctor_LocalRemoteFile_ptr(this: *mut Self, other: *mut StatusOrData_LocalRemoteFile_ptr) {
        if StatusOrData_LocalRemoteFile_ptr::ok(other) {
            Self::MakeValue_LocalRemoteFile_ptr(this, *StatusOrData_LocalRemoteFile_ptr::MaybeMoveData(other));
            Self::MakeStatus(this);
        } else {
            Self::MakeStatus_Status(this, &raw mut (*other).status_);
        }
    }
}

impl StatusOrData_optional_string {
    #[inline]
    pub unsafe fn ctor_string(this: *mut Self, other: *mut StatusOrData_string) {
        if StatusOrData_string::ok(other) {
            Self::MakeValue_string(this, StatusOrData_string::MaybeMoveData(other));
            Self::MakeStatus(this);
        } else {
            Self::MakeStatus_Status(this, &raw mut (*other).status_);
        }
    }
}

impl StatusOrData_Duration {
    #[inline]
    pub unsafe fn ctor_Duration(this: *mut Self, p1: in_place_t, args: Duration) {
        (*this).data_ = args;
        Self::MakeStatus(this);
    }
}

impl StatusOrData_Time {
    #[inline]
    pub unsafe fn ctor_Time(this: *mut Self, p1: in_place_t, args: Time) {
        (*this).data_ = args;
        Self::MakeStatus(this);
    }
}

impl StatusOrData_bool {
    #[inline]
    pub unsafe fn ctor_bool(this: *mut Self, p1: in_place_t, args: bool) {
        *(*this).data_() = args;
        Self::MakeStatus(this);
    }
}

impl StatusOrData_i8 {
    #[inline]
    pub unsafe fn ctor_i8(this: *mut Self, p1: in_place_t, args: i8) {
        *(*this).data_() = args;
        Self::MakeStatus(this);
    }
}

impl StatusOrData_f64 {
    #[inline]
    pub unsafe fn ctor_f64(this: *mut Self, p1: in_place_t, args: f64) {
        (*this).data_ = args;
        Self::MakeStatus(this);
    }
}

impl StatusOrData_LocalRemoteFile_ptr {
    #[inline]
    pub unsafe fn ctor_LocalRemoteFile_ptr(this: *mut Self, p1: in_place_t, args: *mut LocalRemoteFile) {
        (*this).data_ = args;
        Self::MakeStatus(this);
    }
}

impl StatusOrData_Configuration {
    #[inline]
    pub unsafe fn ctor_Configuration(this: *mut Self, p1: in_place_t, args: *mut Configuration) {
        Configuration::internal_ctor_Configuration_ref_77277(&raw mut (*this).data_, args);
        Self::MakeStatus(this);
    }
}

impl StatusOrData_CopyableAny {
    #[inline]
    pub unsafe fn ctor_CopyableAny_ref(this: *mut Self, p1: in_place_t, args: *mut CopyableAny) {
        (*this).data_ = CopyableAny::internal_new_CopyableAny_ref_11b81(args);
        Self::MakeStatus(this);
    }

    #[inline]
    pub unsafe fn ctor_CopyableAny(this: *mut Self, p1: in_place_t, args: *mut CopyableAny) {
        (*this).data_ = CopyableAny::internal_new_CopyableAny_ref_1c830(args);
        Self::MakeStatus(this);
    }
}

impl StatusOrData_ElementOfImplCorpusType {
    #[inline]
    pub unsafe fn ctor_ElementOfImplCorpusType(this: *mut Self, p1: in_place_t, args: ElementOfImplCorpusType) {
        (*this).data_ = args;
        Self::MakeStatus(this);
    }
}

impl StatusOrData_InputFileComponents {
    #[inline]
    pub unsafe fn ctor_InputFileComponents(this: *mut Self, p1: in_place_t, args: *mut InputFileComponents) {
        InputFileComponents::ctor(&raw mut (*this).data_, args);
        Self::MakeStatus(this);
    }
}

impl StatusOrData_TimeBudgetType {
    #[inline]
    pub unsafe fn ctor_TimeBudgetType(this: *mut Self, p1: in_place_t, args: TimeBudgetType) {
        (*this).data_ = args;
        Self::MakeStatus(this);
    }
}

impl StatusOrData_ASTNode {
    #[inline]
    pub unsafe fn ctor_ASTNode(this: *mut Self, p1: in_place_t, args: *mut ASTNode) {
        ASTNode::grammar_ctor_ASTNode_ref_82944(&raw mut (*this).data_, args);
        Self::MakeStatus(this);
    }
}

impl StatusOrData_i32 {
    #[inline]
    pub unsafe fn ctor_i32(this: *mut Self, p1: in_place_t, args: i32) {
        (*this).data_ = args;
        Self::MakeStatus(this);
    }
}

impl StatusOrData_isize {
    #[inline]
    pub unsafe fn ctor_const_isize(this: *mut Self, p1: in_place_t, args: isize) {
        (*this).data_ = args;
        Self::MakeStatus(this);
    }
}

impl StatusOrData_array_i32_4 {
    #[inline]
    pub unsafe fn ctor_array_i32_4(this: *mut Self, p1: in_place_t, args: array_i32_4) {
        (*this).data_ = args;
        Self::MakeStatus(this);
    }
}

impl StatusOrData_array_u8_16 {
    #[inline]
    pub unsafe fn ctor_array_u8_16(this: *mut Self, p1: in_place_t, args: array_u8_16) {
        (*this).data_ = args;
        Self::MakeStatus(this);
    }
}

impl StatusOrData_list_CopyableAny {
    #[inline]
    pub unsafe fn ctor_list_CopyableAny(this: *mut Self, p1: in_place_t, args: *mut list_CopyableAny) {
        list_CopyableAny::__Cr_ctor_list_CopyableAny_ref_fe780(&raw mut (*this).data_, args);
        Self::MakeStatus(this);
    }
}

impl StatusOrData_list_ElementOfImplCorpusType {
    #[inline]
    pub unsafe fn ctor_list_ElementOfImplCorpusType(
        this: *mut Self,
        p1: in_place_t,
        args: *mut list_ElementOfImplCorpusType,
    ) {
        list_ElementOfImplCorpusType::__Cr_ctor_list_ElementOfImplCorpusType_ref_2beb8(&raw mut (*this).data_, args);
        Self::MakeStatus(this);
    }
}

impl StatusOrData_list_i32 {
    #[inline]
    pub unsafe fn ctor_list_i32(this: *mut Self, p1: in_place_t, args: *mut list_i32) {
        list_i32::__Cr_ctor_list_i32_ref_22e27(&raw mut (*this).data_, args);
        Self::MakeStatus(this);
    }
}

impl StatusOrData_list_tuple_i8 {
    #[inline]
    pub unsafe fn ctor_list_tuple_i8(this: *mut Self, p1: in_place_t, args: *mut list_tuple_i8) {
        list_tuple_i8::__Cr_ctor_list_tuple_i8_ref_54be9(&raw mut (*this).data_, args);
        Self::MakeStatus(this);
    }
}

impl StatusOrData_e9d9 {
    #[inline]
    pub unsafe fn ctor_c101(this: *mut Self, p1: in_place_t, args: *mut list_db77) {
        list_db77::__Cr_ctor_list_db77_ref_c4255(&raw mut (*this).data_, args);
        Self::MakeStatus(this);
    }
}

impl StatusOrData_8bf5 {
    #[inline]
    pub unsafe fn ctor_363a(this: *mut Self, p1: in_place_t, args: *mut list_tuple_ElementOfImplCorpusType_u8) {
        list_tuple_ElementOfImplCorpusType_u8::__Cr_ctor_list_tuple_ElementOfImplCorpusType_u8_ref_82c25(
            &raw mut (*this).data_,
            args,
        );
        Self::MakeStatus(this);
    }
}

impl StatusOrData_a33b {
    #[inline]
    pub unsafe fn ctor_4a9d(this: *mut Self, p1: in_place_t, args: *mut list_6dd3) {
        list_6dd3::__Cr_ctor_list_6dd3_ref_861d8(&raw mut (*this).data_, args);
        Self::MakeStatus(this);
    }
}

impl StatusOrData_list_tuple_string_CopyableAny {
    #[inline]
    pub unsafe fn ctor_list_tuple_string_CopyableAny(
        this: *mut Self,
        p1: in_place_t,
        args: *mut list_tuple_string_CopyableAny,
    ) {
        list_tuple_string_CopyableAny::__Cr_ctor_list_tuple_string_CopyableAny_ref_fa7bd(&raw mut (*this).data_, args);
        Self::MakeStatus(this);
    }
}

impl StatusOrData_1883 {
    #[inline]
    pub unsafe fn ctor_ceab(this: *mut Self, p1: in_place_t, args: *mut list_ff33) {
        list_ff33::__Cr_ctor_list_ff33_ref_f9551(&raw mut (*this).data_, args);
        Self::MakeStatus(this);
    }
}

impl StatusOrData_3adf {
    #[inline]
    pub unsafe fn ctor_0a18(this: *mut Self, p1: in_place_t, args: *mut list_98dd) {
        list_98dd::__Cr_ctor_list_98dd_ref_4934a(&raw mut (*this).data_, args);
        Self::MakeStatus(this);
    }
}

impl StatusOrData_8ff4 {
    #[inline]
    pub unsafe fn ctor_5787(this: *mut Self, p1: in_place_t, args: *mut list_c7b7) {
        list_c7b7::__Cr_ctor_list_c7b7_ref_1a2f9(&raw mut (*this).data_, args);
        Self::MakeStatus(this);
    }
}

impl StatusOrData_4fe9 {
    #[inline]
    pub unsafe fn ctor_cdc0(this: *mut Self, p1: in_place_t, args: *mut list_c801) {
        list_c801::__Cr_ctor_list_c801_ref_cb34c(&raw mut (*this).data_, args);
        Self::MakeStatus(this);
    }
}

impl StatusOrData_0fc0 {
    #[inline]
    pub unsafe fn ctor_ee87(this: *mut Self, p1: in_place_t, args: *mut list_tuple_u8_ElementOfImplCorpusType) {
        list_tuple_u8_ElementOfImplCorpusType::__Cr_ctor_list_tuple_u8_ElementOfImplCorpusType_ref_9d864(
            &raw mut (*this).data_,
            args,
        );
        Self::MakeStatus(this);
    }
}

impl StatusOrData_ef8a {
    #[inline]
    pub unsafe fn ctor_d4af(this: *mut Self, p1: in_place_t, args: *mut list_24c3) {
        list_24c3::__Cr_ctor_list_24c3_ref_6e85b(&raw mut (*this).data_, args);
        Self::MakeStatus(this);
    }
}

impl StatusOrData_optional_string {
    #[inline]
    pub unsafe fn ctor_nullopt_t_ref(this: *mut Self, p1: in_place_t, args: nullopt_t) {
        (*this).data_ = optional_string::__Cr_new_nullopt_t_e9fad(args);
        Self::MakeStatus(this);
    }
}

impl StatusOrData_string {
    #[inline]
    pub unsafe fn ctor_string(this: *mut Self, p1: in_place_t, args: *mut string) {
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).data_, args);
        Self::MakeStatus(this);
    }
}

impl StatusOrData_string_view {
    #[inline]
    pub unsafe fn ctor_i8_array_ref(this: *mut Self, p1: in_place_t, args: *const [i8; 12]) {
        (*this).data_ = string_view::__Cr_new_i8_ptr_1bb49(args as *const i8);
        Self::MakeStatus(this);
    }

    #[inline]
    pub unsafe fn ctor_string_view_ref(this: *mut Self, p1: in_place_t, args: string_view) {
        (*this).data_ = args;
        Self::MakeStatus(this);
    }

    #[inline]
    pub unsafe fn ctor_string_view(this: *mut Self, p1: in_place_t, args: string_view) {
        (*this).data_ = args;
        Self::MakeStatus(this);
    }
}

impl StatusOrData_tuple_bool {
    #[inline]
    pub unsafe fn ctor_tuple_bool(this: *mut Self, p1: in_place_t, args: tuple_bool) {
        *(*this).data_() = args;
        Self::MakeStatus(this);
    }
}

impl StatusOrData_tuple_i8 {
    #[inline]
    pub unsafe fn ctor_tuple_i8(this: *mut Self, p1: in_place_t, args: tuple_i8) {
        *(*this).data_() = args;
        Self::MakeStatus(this);
    }
}

impl StatusOrData_tuple_f64 {
    #[inline]
    pub unsafe fn ctor_tuple_f64(this: *mut Self, p1: in_place_t, args: tuple_f64) {
        (*this).data_ = args;
        Self::MakeStatus(this);
    }
}

impl StatusOrData_22d6 {
    #[inline]
    pub unsafe fn ctor_dd30(this: *mut Self, p1: in_place_t, args: *mut tuple_CopyableAny_7dda) {
        (*this).data_ = tuple_CopyableAny_7dda::__Cr_new_tuple_CopyableAny_7dda_ref_2e1f2(args);
        Self::MakeStatus(this);
    }
}

impl StatusOrData_61d8 {
    #[inline]
    pub unsafe fn ctor_ed53(this: *mut Self, p1: in_place_t, args: *mut tuple_CopyableAny_aefe) {
        (*this).data_ = tuple_CopyableAny_aefe::__Cr_new_tuple_CopyableAny_aefe_ref_adc4c(args);
        Self::MakeStatus(this);
    }
}

impl StatusOrData_tuple_CopyableAny_CopyableAny {
    #[inline]
    pub unsafe fn ctor_tuple_CopyableAny_CopyableAny(
        this: *mut Self,
        p1: in_place_t,
        args: *mut tuple_CopyableAny_CopyableAny,
    ) {
        (*this).data_ = tuple_CopyableAny_CopyableAny::__Cr_new_tuple_CopyableAny_CopyableAny_ref_93e4a(args);
        Self::MakeStatus(this);
    }
}

impl StatusOrData_tuple_CopyableAny {
    #[inline]
    pub unsafe fn ctor_tuple_CopyableAny(this: *mut Self, p1: in_place_t, args: *mut tuple_CopyableAny) {
        (*this).data_ = tuple_CopyableAny::__Cr_new_tuple_CopyableAny_ref_a8ca5(args);
        Self::MakeStatus(this);
    }
}

impl StatusOrData_54e9 {
    #[inline]
    pub unsafe fn ctor_7000(this: *mut Self, p1: in_place_t, args: *mut tuple_b38f) {
        (*this).data_ = tuple_b38f::__Cr_new_tuple_b38f_ref_cb8f9(args);
        Self::MakeStatus(this);
    }
}

impl StatusOrData_d33b {
    #[inline]
    pub unsafe fn ctor_fef9(this: *mut Self, p1: in_place_t, args: *mut tuple_1705) {
        (*this).data_ = tuple_1705::__Cr_new_tuple_1705_ref_89fd7(args);
        Self::MakeStatus(this);
    }
}

impl StatusOrData_02ea {
    #[inline]
    pub unsafe fn ctor_389e(this: *mut Self, p1: in_place_t, args: *mut tuple_c20e) {
        (*this).data_ = tuple_c20e::__Cr_new_tuple_c20e_ref_03fe5(args);
        Self::MakeStatus(this);
    }
}

impl StatusOrData_2ad4 {
    #[inline]
    pub unsafe fn ctor_ac5d(this: *mut Self, p1: in_place_t, args: *mut tuple_5abf) {
        (*this).data_ = tuple_5abf::__Cr_new_tuple_5abf_ref_f77d4(args);
        Self::MakeStatus(this);
    }
}

impl StatusOrData_93ba {
    #[inline]
    pub unsafe fn ctor_0166(this: *mut Self, p1: in_place_t, args: *mut tuple_8723) {
        tuple_8723::__Cr_ctor_tuple_8723_ref_0bd1f(&raw mut (*this).data_, args);
        Self::MakeStatus(this);
    }
}

impl StatusOrData_0887 {
    #[inline]
    pub unsafe fn ctor_0bd0(this: *mut Self, p1: in_place_t, args: *mut tuple_59c5) {
        (*this).data_ = *args;
        Self::MakeStatus(this);
    }
}

impl StatusOrData_1829 {
    #[inline]
    pub unsafe fn ctor_6548(this: *mut Self, p1: in_place_t, args: *mut tuple_cefd) {
        (*this).data_ = *args;
        Self::MakeStatus(this);
    }
}

impl StatusOrData_a675 {
    #[inline]
    pub unsafe fn ctor_0c0a(this: *mut Self, p1: in_place_t, args: *mut tuple_225c) {
        (*this).data_ = *args;
        Self::MakeStatus(this);
    }
}

impl StatusOrData_7b8a {
    #[inline]
    pub unsafe fn ctor_5737(this: *mut Self, p1: in_place_t, args: *mut tuple_292b) {
        (*this).data_ = tuple_292b::__Cr_new_tuple_292b_ref_3a25d(args);
        Self::MakeStatus(this);
    }
}

impl StatusOrData_tuple_ElementOfImplCorpusType_u8 {
    #[inline]
    pub unsafe fn ctor_tuple_ElementOfImplCorpusType_u8(
        this: *mut Self,
        p1: in_place_t,
        args: tuple_ElementOfImplCorpusType_u8,
    ) {
        (*this).data_ = args;
        Self::MakeStatus(this);
    }
}

impl StatusOrData_tuple_ElementOfImplCorpusType {
    #[inline]
    pub unsafe fn ctor_tuple_ElementOfImplCorpusType(
        this: *mut Self,
        p1: in_place_t,
        args: tuple_ElementOfImplCorpusType,
    ) {
        (*this).data_ = args;
        Self::MakeStatus(this);
    }
}

impl StatusOrData_d8f2 {
    #[inline]
    pub unsafe fn ctor_e614(this: *mut Self, p1: in_place_t, args: *mut tuple_ASTNode_CopyableAny_CopyableAny) {
        tuple_ASTNode_CopyableAny_CopyableAny::__Cr_ctor_tuple_ASTNode_CopyableAny_CopyableAny_ref_3ee67(
            &raw mut (*this).data_,
            args,
        );
        Self::MakeStatus(this);
    }
}

impl StatusOrData_tuple_i32_i32_tuple_i32 {
    #[inline]
    pub unsafe fn ctor_tuple_i32_i32_tuple_i32(this: *mut Self, p1: in_place_t, args: tuple_i32_i32_tuple_i32) {
        (*this).data_ = args;
        Self::MakeStatus(this);
    }
}

impl StatusOrData_tuple_i32_i32_vector_u8_bool {
    #[inline]
    pub unsafe fn ctor_tuple_i32_i32_vector_u8_bool(
        this: *mut Self,
        p1: in_place_t,
        args: *mut tuple_i32_i32_vector_u8_bool,
    ) {
        (*this).data_ = tuple_i32_i32_vector_u8_bool::new(args);
        Self::MakeStatus(this);
    }
}

impl StatusOrData_tuple_i32_i32_vector_u8 {
    #[inline]
    pub unsafe fn ctor_tuple_i32_i32_vector_u8(this: *mut Self, p1: in_place_t, args: *mut tuple_i32_i32_vector_u8) {
        (*this).data_ = tuple_i32_i32_vector_u8::new(args);
        Self::MakeStatus(this);
    }
}

impl StatusOrData_tuple_i32 {
    #[inline]
    pub unsafe fn ctor_tuple_i32(this: *mut Self, p1: in_place_t, args: tuple_i32) {
        (*this).data_ = args;
        Self::MakeStatus(this);
    }
}

impl StatusOrData_tuple_array_i32_4 {
    #[inline]
    pub unsafe fn ctor_tuple_array_i32_4(this: *mut Self, p1: in_place_t, args: tuple_array_i32_4) {
        (*this).data_ = args;
        Self::MakeStatus(this);
    }
}

impl StatusOrData_tuple_list_CopyableAny {
    #[inline]
    pub unsafe fn ctor_tuple_list_CopyableAny(this: *mut Self, p1: in_place_t, args: *mut tuple_list_CopyableAny) {
        tuple_list_CopyableAny::__Cr_ctor_tuple_list_CopyableAny_ref_748b0(&raw mut (*this).data_, args);
        Self::MakeStatus(this);
    }
}

impl StatusOrData_tuple_list_i32_list_i32 {
    #[inline]
    pub unsafe fn ctor_tuple_list_i32_list_i32(this: *mut Self, p1: in_place_t, args: *mut tuple_list_i32_list_i32) {
        tuple_list_i32_list_i32::__Cr_ctor_tuple_list_i32_list_i32_ref_50bfa(&raw mut (*this).data_, args);
        Self::MakeStatus(this);
    }
}

impl StatusOrData_b75c {
    #[inline]
    pub unsafe fn ctor_160b(this: *mut Self, p1: in_place_t, args: *mut tuple_fff1) {
        tuple_fff1::__Cr_ctor_tuple_fff1_ref_50875(&raw mut (*this).data_, args);
        Self::MakeStatus(this);
    }
}

impl StatusOrData_38c8 {
    #[inline]
    pub unsafe fn ctor_4689(this: *mut Self, p1: in_place_t, args: *mut tuple_list_tuple_string_CopyableAny) {
        tuple_list_tuple_string_CopyableAny::__Cr_ctor_tuple_list_tuple_string_CopyableAny_ref_6e30d(
            &raw mut (*this).data_,
            args,
        );
        Self::MakeStatus(this);
    }
}

impl StatusOrData_2152 {
    #[inline]
    pub unsafe fn ctor_8a14(this: *mut Self, p1: in_place_t, args: *mut tuple_4b37) {
        tuple_4b37::__Cr_ctor_tuple_4b37_ref_9744f(&raw mut (*this).data_, args);
        Self::MakeStatus(this);
    }
}

impl StatusOrData_a861 {
    #[inline]
    pub unsafe fn ctor_6a61(this: *mut Self, p1: in_place_t, args: *mut tuple_7018) {
        tuple_7018::__Cr_ctor_tuple_7018_ref_8c52f(&raw mut (*this).data_, args);
        Self::MakeStatus(this);
    }
}

impl StatusOrData_da2f {
    #[inline]
    pub unsafe fn ctor_56a7(this: *mut Self, p1: in_place_t, args: *mut tuple_a178) {
        tuple_a178::__Cr_ctor_tuple_a178_ref_1edab(&raw mut (*this).data_, args);
        Self::MakeStatus(this);
    }
}

impl StatusOrData_61c5 {
    #[inline]
    pub unsafe fn ctor_f2bb(this: *mut Self, p1: in_place_t, args: *mut tuple_5bd2) {
        tuple_5bd2::__Cr_ctor_tuple_5bd2_ref_16550(&raw mut (*this).data_, args);
        Self::MakeStatus(this);
    }
}

impl StatusOrData_8bd2 {
    #[inline]
    pub unsafe fn ctor_b764(this: *mut Self, p1: in_place_t, args: *mut tuple_44cc) {
        tuple_44cc::__Cr_ctor_tuple_44cc_ref_da1a7(&raw mut (*this).data_, args);
        Self::MakeStatus(this);
    }
}

impl StatusOrData_tuple_string_CopyableAny {
    #[inline]
    pub unsafe fn ctor_tuple_string_CopyableAny(this: *mut Self, p1: in_place_t, args: *mut tuple_string_CopyableAny) {
        tuple_string_CopyableAny::__Cr_ctor_tuple_string_CopyableAny_ref_1373a(&raw mut (*this).data_, args);
        Self::MakeStatus(this);
    }
}

impl StatusOrData_tuple_string_string {
    #[inline]
    pub unsafe fn ctor_tuple_string_string(this: *mut Self, p1: in_place_t, args: *mut tuple_string_string) {
        tuple_string_string::__Cr_ctor_tuple_string_string_ref_a0b05(&raw mut (*this).data_, args);
        Self::MakeStatus(this);
    }
}

impl StatusOrData_tuple_string {
    #[inline]
    pub unsafe fn ctor_tuple_string(this: *mut Self, p1: in_place_t, args: *mut tuple_string) {
        tuple_string::__Cr_ctor_tuple_string_ref_0aaaf(&raw mut (*this).data_, args);
        Self::MakeStatus(this);
    }
}

impl StatusOrData_4917 {
    #[inline]
    pub unsafe fn ctor_4430(this: *mut Self, p1: in_place_t, args: *mut tuple_8356) {
        (*this).data_ = tuple_8356::__Cr_new_tuple_8356_ref_70492(args);
        Self::MakeStatus(this);
    }
}

impl StatusOrData_tuple_tuple_CopyableAny {
    #[inline]
    pub unsafe fn ctor_tuple_tuple_CopyableAny(this: *mut Self, p1: in_place_t, args: *mut tuple_tuple_CopyableAny) {
        (*this).data_ = tuple_tuple_CopyableAny::__Cr_new_tuple_tuple_CopyableAny_ref_7e915(args);
        Self::MakeStatus(this);
    }
}

impl StatusOrData_4cde {
    #[inline]
    pub unsafe fn ctor_0db8(this: *mut Self, p1: in_place_t, args: tuple_tuple_ElementOfImplCorpusType) {
        (*this).data_ = args;
        Self::MakeStatus(this);
    }
}

impl StatusOrData_531b {
    #[inline]
    pub unsafe fn ctor_b8c6(this: *mut Self, p1: in_place_t, args: *mut tuple_59d1) {
        tuple_59d1::__Cr_ctor_tuple_59d1_ref_9f9d3(&raw mut (*this).data_, args);
        Self::MakeStatus(this);
    }
}

impl StatusOrData_599d {
    #[inline]
    pub unsafe fn ctor_1af3(this: *mut Self, p1: in_place_t, args: *mut tuple_07ea) {
        (*this).data_ = *args;
        Self::MakeStatus(this);
    }
}

impl StatusOrData_ca90 {
    #[inline]
    pub unsafe fn ctor_1250(this: *mut Self, p1: in_place_t, args: tuple_e895) {
        (*this).data_ = args;
        Self::MakeStatus(this);
    }
}

impl StatusOrData_5e16 {
    #[inline]
    pub unsafe fn ctor_f2f4(this: *mut Self, p1: in_place_t, args: *mut tuple_7caf) {
        (*this).data_ = *args;
        Self::MakeStatus(this);
    }
}

impl StatusOrData_7948 {
    #[inline]
    pub unsafe fn ctor_6c53(this: *mut Self, p1: in_place_t, args: *mut tuple_8365) {
        (*this).data_ = *args;
        Self::MakeStatus(this);
    }
}

impl StatusOrData_7c58 {
    #[inline]
    pub unsafe fn ctor_405f(this: *mut Self, p1: in_place_t, args: *mut tuple_d73d) {
        tuple_d73d::__Cr_ctor_tuple_d73d_ref_b9fff(&raw mut (*this).data_, args);
        Self::MakeStatus(this);
    }
}

impl StatusOrData_6770 {
    #[inline]
    pub unsafe fn ctor_feb9(this: *mut Self, p1: in_place_t, args: *mut tuple_f893) {
        (*this).data_ = *args;
        Self::MakeStatus(this);
    }
}

impl StatusOrData_tuple_variant_Flag_Flag {
    #[inline]
    pub unsafe fn ctor_tuple_variant_Flag_Flag(this: *mut Self, p1: in_place_t, args: tuple_variant_Flag_Flag) {
        (*this).data_ = args;
        Self::MakeStatus(this);
    }
}

impl StatusOrData_tuple_vector_i32_i32 {
    #[inline]
    pub unsafe fn ctor_tuple_vector_i32_i32(this: *mut Self, p1: in_place_t, args: *mut tuple_vector_i32_i32) {
        (*this).data_ = tuple_vector_i32_i32::new(args);
        Self::MakeStatus(this);
    }
}

impl StatusOrData_tuple_u8_ElementOfImplCorpusType {
    #[inline]
    pub unsafe fn ctor_tuple_u8_ElementOfImplCorpusType(
        this: *mut Self,
        p1: in_place_t,
        args: tuple_u8_ElementOfImplCorpusType,
    ) {
        (*this).data_ = args;
        Self::MakeStatus(this);
    }
}

impl StatusOrData_tuple_u32 {
    #[inline]
    pub unsafe fn ctor_tuple_u32(this: *mut Self, p1: in_place_t, args: tuple_u32) {
        (*this).data_ = args;
        Self::MakeStatus(this);
    }
}

impl StatusOrData_734c {
    #[inline]
    pub unsafe fn ctor_c602(this: *mut Self, p1: in_place_t, args: variant_i8_ElementOfImplCorpusType) {
        (*this).data_ = args;
        Self::MakeStatus(this);
    }
}

impl StatusOrData_c786 {
    #[inline]
    pub unsafe fn ctor_b524(this: *mut Self, p1: in_place_t, args: *mut variant_CopyableAny_dc04) {
        variant_CopyableAny_dc04::__Cr_ctor_variant_CopyableAny_dc04_ref_29f64(&raw mut (*this).data_, args);
        Self::MakeStatus(this);
    }
}

impl StatusOrData_abb2 {
    #[inline]
    pub unsafe fn ctor_efc1(this: *mut Self, p1: in_place_t, args: *mut variant_CopyableAny_f486) {
        variant_CopyableAny_f486::__Cr_ctor_variant_CopyableAny_f486_ref_4af43(&raw mut (*this).data_, args);
        Self::MakeStatus(this);
    }
}

impl StatusOrData_b605 {
    #[inline]
    pub unsafe fn ctor_40f2(this: *mut Self, p1: in_place_t, args: *mut variant_ede0) {
        (*this).data_ = *args;
        Self::MakeStatus(this);
    }
}

impl StatusOrData_4951 {
    #[inline]
    pub unsafe fn ctor_696f(this: *mut Self, p1: in_place_t, args: variant_ElementOfImplCorpusType_i32) {
        (*this).data_ = args;
        Self::MakeStatus(this);
    }
}

impl StatusOrData_f295 {
    #[inline]
    pub unsafe fn ctor_84d2(this: *mut Self, p1: in_place_t, args: *mut variant_d3fa) {
        variant_d3fa::__Cr_ctor_variant_d3fa_ref_a55b2(&raw mut (*this).data_, args);
        Self::MakeStatus(this);
    }
}

impl StatusOrData_200a {
    #[inline]
    pub unsafe fn ctor_9c65(this: *mut Self, p1: in_place_t, args: *mut variant_e1d0) {
        variant_e1d0::__Cr_ctor_variant_e1d0_ref_67dd9(&raw mut (*this).data_, args);
        Self::MakeStatus(this);
    }
}

impl StatusOrData_84c3 {
    #[inline]
    pub unsafe fn ctor_50d6(this: *mut Self, p1: in_place_t, args: variant_ElementOfImplCorpusType_u32) {
        (*this).data_ = args;
        Self::MakeStatus(this);
    }
}

impl StatusOrData_649a {
    #[inline]
    pub unsafe fn ctor_760b(this: *mut Self, p1: in_place_t, args: *mut variant_09ab) {
        (*this).data_ = *args;
        Self::MakeStatus(this);
    }
}

impl StatusOrData_d9f8 {
    #[inline]
    pub unsafe fn ctor_ef7f(this: *mut Self, p1: in_place_t, args: *mut variant_00fe) {
        variant_00fe::__Cr_ctor_variant_00fe_ref_5fe48(&raw mut (*this).data_, args);
        Self::MakeStatus(this);
    }
}

impl StatusOrData_a4c0 {
    #[inline]
    pub unsafe fn ctor_b94b(this: *mut Self, p1: in_place_t, args: *mut variant_37e9) {
        variant_37e9::__Cr_ctor_variant_37e9_ref_4c451(&raw mut (*this).data_, args);
        Self::MakeStatus(this);
    }
}

impl StatusOrData_1348 {
    #[inline]
    pub unsafe fn ctor_99ff(this: *mut Self, p1: in_place_t, args: *mut variant_1f78) {
        (*this).data_ = *args;
        Self::MakeStatus(this);
    }
}

impl StatusOrData_variant_Flag_Flag {
    #[inline]
    pub unsafe fn ctor_variant_Flag_Flag(this: *mut Self, p1: in_place_t, args: variant_Flag_Flag) {
        (*this).data_ = args;
        Self::MakeStatus(this);
    }
}

impl StatusOrData_vector_Edge {
    #[inline]
    pub unsafe fn ctor_vector_Edge(this: *mut Self, p1: in_place_t, args: *mut vector_Edge) {
        (*this).data_ = vector_Edge::new_vector_Edge_ref(args);
        Self::MakeStatus(this);
    }
}

impl StatusOrData_vector_i32 {
    #[inline]
    pub unsafe fn ctor_vector_i32(this: *mut Self, p1: in_place_t, args: *mut vector_i32) {
        (*this).data_ = vector_i32::new_vector_i32_ref(args);
        Self::MakeStatus(this);
    }
}

impl StatusOrData_vector_string {
    #[inline]
    pub unsafe fn ctor_vector_string(this: *mut Self, p1: in_place_t, args: *mut vector_string) {
        (*this).data_ = vector_string::__Cr_new_vector_string_ref_d24a5(args);
        Self::MakeStatus(this);
    }
}

impl StatusOrData_vector_u8 {
    #[inline]
    pub unsafe fn ctor_vector_u8(this: *mut Self, p1: in_place_t, args: *mut vector_u8) {
        (*this).data_ = vector_u8::new_vector_u8_ref(args);
        Self::MakeStatus(this);
    }
}

impl StatusOrData_vector_u16 {
    #[inline]
    pub unsafe fn ctor_vector_u16(this: *mut Self, p1: in_place_t, args: *mut __Cr_vector_u16_afb8d) {
        (*this).data_ = __Cr_vector_u16_afb8d::new_vector_u16_ref(args);
        Self::MakeStatus(this);
    }
}

impl StatusOrData_u8 {
    #[inline]
    pub unsafe fn ctor_u8(this: *mut Self, p1: in_place_t, args: u8) {
        *(*this).data_() = args;
        Self::MakeStatus(this);
    }
}

impl StatusOrData_u32 {
    #[inline]
    pub unsafe fn ctor_u32(this: *mut Self, p1: in_place_t, args: u32) {
        (*this).data_ = args;
        Self::MakeStatus(this);
    }
}

impl StatusOrData_usize {
    #[inline]
    pub unsafe fn ctor_usize(this: *mut Self, p1: in_place_t, args: usize) {
        (*this).data_ = args;
        Self::MakeStatus(this);
    }
}

impl StatusOrData_u16 {
    #[inline]
    pub unsafe fn ctor_u16(this: *mut Self, p1: in_place_t, args: u16) {
        (*this).data_ = args;
        Self::MakeStatus(this);
    }
}

impl StatusOrData_Flag {
    #[inline]
    pub unsafe fn ctor_Flag(this: *mut Self, p1: in_place_t, args: Flag) {
        (*this).data_ = args;
        Self::MakeStatus(this);
    }
}

impl StatusOrData_Duration {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        (*this).status_ = Status::absl_new_Status_ref_58f20(v);
        Self::EnsureNotOk(this);
    }
}

impl StatusOrData_Time {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        (*this).status_ = Status::absl_new_Status_ref_58f20(v);
        Self::EnsureNotOk(this);
    }
}

impl StatusOrData_bool {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        (*this).status_ = Status::absl_new_Status_ref_58f20(v);
        Self::EnsureNotOk(this);
    }

    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        (*this).status_ = Status::absl_new_Status_ref_6cf16(v);
        Self::EnsureNotOk(this);
    }
}

impl StatusOrData_i8 {
    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        (*this).status_ = Status::absl_new_Status_ref_6cf16(v);
        Self::EnsureNotOk(this);
    }
}

impl StatusOrData_f64 {
    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        (*this).status_ = Status::absl_new_Status_ref_6cf16(v);
        Self::EnsureNotOk(this);
    }
}

impl StatusOrData_LocalRemoteFile_ptr {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        (*this).status_ = Status::absl_new_Status_ref_58f20(v);
        Self::EnsureNotOk(this);
    }
}

impl StatusOrData_Configuration {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        (*this).status_ = Status::absl_new_Status_ref_58f20(v);
        Self::EnsureNotOk(this);
    }
}

impl StatusOrData_CopyableAny {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        (*this).status_ = Status::absl_new_Status_ref_58f20(v);
        Self::EnsureNotOk(this);
    }

    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        (*this).status_ = Status::absl_new_Status_ref_6cf16(v);
        Self::EnsureNotOk(this);
    }
}

impl StatusOrData_ElementOfImplCorpusType {
    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        (*this).status_ = Status::absl_new_Status_ref_6cf16(v);
        Self::EnsureNotOk(this);
    }
}

impl StatusOrData_InputFileComponents {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        (*this).status_ = Status::absl_new_Status_ref_58f20(v);
        Self::EnsureNotOk(this);
    }
}

impl StatusOrData_TimeBudgetType {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        (*this).status_ = Status::absl_new_Status_ref_58f20(v);
        Self::EnsureNotOk(this);
    }
}

impl StatusOrData_ASTNode {
    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        (*this).status_ = Status::absl_new_Status_ref_6cf16(v);
        Self::EnsureNotOk(this);
    }
}

impl StatusOrData_i32 {
    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        (*this).status_ = Status::absl_new_Status_ref_6cf16(v);
        Self::EnsureNotOk(this);
    }
}

impl StatusOrData_isize {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        (*this).status_ = Status::absl_new_Status_ref_58f20(v);
        Self::EnsureNotOk(this);
    }
}

impl StatusOrData_array_i32_4 {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        (*this).status_ = Status::absl_new_Status_ref_58f20(v);
        Self::EnsureNotOk(this);
    }

    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        (*this).status_ = Status::absl_new_Status_ref_6cf16(v);
        Self::EnsureNotOk(this);
    }
}

impl StatusOrData_array_u8_16 {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        (*this).status_ = Status::absl_new_Status_ref_58f20(v);
        Self::EnsureNotOk(this);
    }

    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        (*this).status_ = Status::absl_new_Status_ref_6cf16(v);
        Self::EnsureNotOk(this);
    }
}

impl StatusOrData_list_CopyableAny {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        (*this).status_ = Status::absl_new_Status_ref_58f20(v);
        Self::EnsureNotOk(this);
    }

    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        (*this).status_ = Status::absl_new_Status_ref_6cf16(v);
        Self::EnsureNotOk(this);
    }
}

impl StatusOrData_list_ElementOfImplCorpusType {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        (*this).status_ = Status::absl_new_Status_ref_58f20(v);
        Self::EnsureNotOk(this);
    }

    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        (*this).status_ = Status::absl_new_Status_ref_6cf16(v);
        Self::EnsureNotOk(this);
    }
}

impl StatusOrData_list_i32 {
    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        (*this).status_ = Status::absl_new_Status_ref_6cf16(v);
        Self::EnsureNotOk(this);
    }
}

impl StatusOrData_list_tuple_i8 {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        (*this).status_ = Status::absl_new_Status_ref_58f20(v);
        Self::EnsureNotOk(this);
    }

    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        (*this).status_ = Status::absl_new_Status_ref_6cf16(v);
        Self::EnsureNotOk(this);
    }
}

impl StatusOrData_e9d9 {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        (*this).status_ = Status::absl_new_Status_ref_58f20(v);
        Self::EnsureNotOk(this);
    }

    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        (*this).status_ = Status::absl_new_Status_ref_6cf16(v);
        Self::EnsureNotOk(this);
    }
}

impl StatusOrData_8bf5 {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        (*this).status_ = Status::absl_new_Status_ref_58f20(v);
        Self::EnsureNotOk(this);
    }

    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        (*this).status_ = Status::absl_new_Status_ref_6cf16(v);
        Self::EnsureNotOk(this);
    }
}

impl StatusOrData_a33b {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        (*this).status_ = Status::absl_new_Status_ref_58f20(v);
        Self::EnsureNotOk(this);
    }

    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        (*this).status_ = Status::absl_new_Status_ref_6cf16(v);
        Self::EnsureNotOk(this);
    }
}

impl StatusOrData_list_tuple_string_CopyableAny {
    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        (*this).status_ = Status::absl_new_Status_ref_6cf16(v);
        Self::EnsureNotOk(this);
    }
}

impl StatusOrData_1883 {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        (*this).status_ = Status::absl_new_Status_ref_58f20(v);
        Self::EnsureNotOk(this);
    }

    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        (*this).status_ = Status::absl_new_Status_ref_6cf16(v);
        Self::EnsureNotOk(this);
    }
}

impl StatusOrData_3adf {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        (*this).status_ = Status::absl_new_Status_ref_58f20(v);
        Self::EnsureNotOk(this);
    }

    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        (*this).status_ = Status::absl_new_Status_ref_6cf16(v);
        Self::EnsureNotOk(this);
    }
}

impl StatusOrData_8ff4 {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        (*this).status_ = Status::absl_new_Status_ref_58f20(v);
        Self::EnsureNotOk(this);
    }

    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        (*this).status_ = Status::absl_new_Status_ref_6cf16(v);
        Self::EnsureNotOk(this);
    }
}

impl StatusOrData_4fe9 {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        (*this).status_ = Status::absl_new_Status_ref_58f20(v);
        Self::EnsureNotOk(this);
    }

    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        (*this).status_ = Status::absl_new_Status_ref_6cf16(v);
        Self::EnsureNotOk(this);
    }
}

impl StatusOrData_0fc0 {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        (*this).status_ = Status::absl_new_Status_ref_58f20(v);
        Self::EnsureNotOk(this);
    }

    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        (*this).status_ = Status::absl_new_Status_ref_6cf16(v);
        Self::EnsureNotOk(this);
    }
}

impl StatusOrData_ef8a {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        (*this).status_ = Status::absl_new_Status_ref_58f20(v);
        Self::EnsureNotOk(this);
    }

    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        (*this).status_ = Status::absl_new_Status_ref_6cf16(v);
        Self::EnsureNotOk(this);
    }
}

impl StatusOrData_optional_string {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        (*this).status_ = Status::absl_new_Status_ref_58f20(v);
        Self::EnsureNotOk(this);
    }
}

impl StatusOrData_string {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        (*this).status_ = Status::absl_new_Status_ref_58f20(v);
        Self::EnsureNotOk(this);
    }

    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        (*this).status_ = Status::absl_new_Status_ref_6cf16(v);
        Self::EnsureNotOk(this);
    }
}

impl StatusOrData_string_view {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        (*this).status_ = Status::absl_new_Status_ref_58f20(v);
        Self::EnsureNotOk(this);
    }
}

impl StatusOrData_tuple_bool {
    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        (*this).status_ = Status::absl_new_Status_ref_6cf16(v);
        Self::EnsureNotOk(this);
    }
}

impl StatusOrData_tuple_i8 {
    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        (*this).status_ = Status::absl_new_Status_ref_6cf16(v);
        Self::EnsureNotOk(this);
    }
}

impl StatusOrData_tuple_f64 {
    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        (*this).status_ = Status::absl_new_Status_ref_6cf16(v);
        Self::EnsureNotOk(this);
    }
}

impl StatusOrData_22d6 {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        (*this).status_ = Status::absl_new_Status_ref_58f20(v);
        Self::EnsureNotOk(this);
    }

    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        (*this).status_ = Status::absl_new_Status_ref_6cf16(v);
        Self::EnsureNotOk(this);
    }
}

impl StatusOrData_61d8 {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        (*this).status_ = Status::absl_new_Status_ref_58f20(v);
        Self::EnsureNotOk(this);
    }

    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        (*this).status_ = Status::absl_new_Status_ref_6cf16(v);
        Self::EnsureNotOk(this);
    }
}

impl StatusOrData_tuple_CopyableAny_CopyableAny {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        (*this).status_ = Status::absl_new_Status_ref_58f20(v);
        Self::EnsureNotOk(this);
    }

    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        (*this).status_ = Status::absl_new_Status_ref_6cf16(v);
        Self::EnsureNotOk(this);
    }
}

impl StatusOrData_tuple_CopyableAny {
    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        (*this).status_ = Status::absl_new_Status_ref_6cf16(v);
        Self::EnsureNotOk(this);
    }
}

impl StatusOrData_54e9 {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        (*this).status_ = Status::absl_new_Status_ref_58f20(v);
        Self::EnsureNotOk(this);
    }

    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        (*this).status_ = Status::absl_new_Status_ref_6cf16(v);
        Self::EnsureNotOk(this);
    }
}

impl StatusOrData_d33b {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        (*this).status_ = Status::absl_new_Status_ref_58f20(v);
        Self::EnsureNotOk(this);
    }

    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        (*this).status_ = Status::absl_new_Status_ref_6cf16(v);
        Self::EnsureNotOk(this);
    }
}

impl StatusOrData_02ea {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        (*this).status_ = Status::absl_new_Status_ref_58f20(v);
        Self::EnsureNotOk(this);
    }

    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        (*this).status_ = Status::absl_new_Status_ref_6cf16(v);
        Self::EnsureNotOk(this);
    }
}

impl StatusOrData_2ad4 {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        (*this).status_ = Status::absl_new_Status_ref_58f20(v);
        Self::EnsureNotOk(this);
    }

    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        (*this).status_ = Status::absl_new_Status_ref_6cf16(v);
        Self::EnsureNotOk(this);
    }
}

impl StatusOrData_93ba {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        (*this).status_ = Status::absl_new_Status_ref_58f20(v);
        Self::EnsureNotOk(this);
    }

    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        (*this).status_ = Status::absl_new_Status_ref_6cf16(v);
        Self::EnsureNotOk(this);
    }
}

impl StatusOrData_0887 {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        (*this).status_ = Status::absl_new_Status_ref_58f20(v);
        Self::EnsureNotOk(this);
    }

    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        (*this).status_ = Status::absl_new_Status_ref_6cf16(v);
        Self::EnsureNotOk(this);
    }
}

impl StatusOrData_1829 {
    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        (*this).status_ = Status::absl_new_Status_ref_6cf16(v);
        Self::EnsureNotOk(this);
    }
}

impl StatusOrData_a675 {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        (*this).status_ = Status::absl_new_Status_ref_58f20(v);
        Self::EnsureNotOk(this);
    }

    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        (*this).status_ = Status::absl_new_Status_ref_6cf16(v);
        Self::EnsureNotOk(this);
    }
}

impl StatusOrData_7b8a {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        (*this).status_ = Status::absl_new_Status_ref_58f20(v);
        Self::EnsureNotOk(this);
    }

    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        (*this).status_ = Status::absl_new_Status_ref_6cf16(v);
        Self::EnsureNotOk(this);
    }
}

impl StatusOrData_tuple_ElementOfImplCorpusType_u8 {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        (*this).status_ = Status::absl_new_Status_ref_58f20(v);
        Self::EnsureNotOk(this);
    }

    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        (*this).status_ = Status::absl_new_Status_ref_6cf16(v);
        Self::EnsureNotOk(this);
    }
}

impl StatusOrData_tuple_ElementOfImplCorpusType {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        (*this).status_ = Status::absl_new_Status_ref_58f20(v);
        Self::EnsureNotOk(this);
    }

    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        (*this).status_ = Status::absl_new_Status_ref_6cf16(v);
        Self::EnsureNotOk(this);
    }
}

impl StatusOrData_d8f2 {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        (*this).status_ = Status::absl_new_Status_ref_58f20(v);
        Self::EnsureNotOk(this);
    }

    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        (*this).status_ = Status::absl_new_Status_ref_6cf16(v);
        Self::EnsureNotOk(this);
    }
}

impl StatusOrData_tuple_i32_i32_tuple_i32 {
    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        (*this).status_ = Status::absl_new_Status_ref_6cf16(v);
        Self::EnsureNotOk(this);
    }
}

impl StatusOrData_tuple_i32_i32_vector_u8_bool {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        (*this).status_ = Status::absl_new_Status_ref_58f20(v);
        Self::EnsureNotOk(this);
    }

    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        (*this).status_ = Status::absl_new_Status_ref_6cf16(v);
        Self::EnsureNotOk(this);
    }
}

impl StatusOrData_tuple_i32_i32_vector_u8 {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        (*this).status_ = Status::absl_new_Status_ref_58f20(v);
        Self::EnsureNotOk(this);
    }

    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        (*this).status_ = Status::absl_new_Status_ref_6cf16(v);
        Self::EnsureNotOk(this);
    }
}

impl StatusOrData_tuple_i32 {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        (*this).status_ = Status::absl_new_Status_ref_58f20(v);
        Self::EnsureNotOk(this);
    }

    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        (*this).status_ = Status::absl_new_Status_ref_6cf16(v);
        Self::EnsureNotOk(this);
    }
}

impl StatusOrData_tuple_array_i32_4 {
    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        (*this).status_ = Status::absl_new_Status_ref_6cf16(v);
        Self::EnsureNotOk(this);
    }
}

impl StatusOrData_tuple_list_CopyableAny {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        (*this).status_ = Status::absl_new_Status_ref_58f20(v);
        Self::EnsureNotOk(this);
    }

    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        (*this).status_ = Status::absl_new_Status_ref_6cf16(v);
        Self::EnsureNotOk(this);
    }
}

impl StatusOrData_tuple_list_i32_list_i32 {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        (*this).status_ = Status::absl_new_Status_ref_58f20(v);
        Self::EnsureNotOk(this);
    }

    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        (*this).status_ = Status::absl_new_Status_ref_6cf16(v);
        Self::EnsureNotOk(this);
    }
}

impl StatusOrData_b75c {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        (*this).status_ = Status::absl_new_Status_ref_58f20(v);
        Self::EnsureNotOk(this);
    }

    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        (*this).status_ = Status::absl_new_Status_ref_6cf16(v);
        Self::EnsureNotOk(this);
    }
}

impl StatusOrData_38c8 {
    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        (*this).status_ = Status::absl_new_Status_ref_6cf16(v);
        Self::EnsureNotOk(this);
    }
}

impl StatusOrData_2152 {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        (*this).status_ = Status::absl_new_Status_ref_58f20(v);
        Self::EnsureNotOk(this);
    }

    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        (*this).status_ = Status::absl_new_Status_ref_6cf16(v);
        Self::EnsureNotOk(this);
    }
}

impl StatusOrData_a861 {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        (*this).status_ = Status::absl_new_Status_ref_58f20(v);
        Self::EnsureNotOk(this);
    }

    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        (*this).status_ = Status::absl_new_Status_ref_6cf16(v);
        Self::EnsureNotOk(this);
    }
}

impl StatusOrData_da2f {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        (*this).status_ = Status::absl_new_Status_ref_58f20(v);
        Self::EnsureNotOk(this);
    }

    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        (*this).status_ = Status::absl_new_Status_ref_6cf16(v);
        Self::EnsureNotOk(this);
    }
}

impl StatusOrData_61c5 {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        (*this).status_ = Status::absl_new_Status_ref_58f20(v);
        Self::EnsureNotOk(this);
    }

    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        (*this).status_ = Status::absl_new_Status_ref_6cf16(v);
        Self::EnsureNotOk(this);
    }
}

impl StatusOrData_8bd2 {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        (*this).status_ = Status::absl_new_Status_ref_58f20(v);
        Self::EnsureNotOk(this);
    }

    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        (*this).status_ = Status::absl_new_Status_ref_6cf16(v);
        Self::EnsureNotOk(this);
    }
}

impl StatusOrData_tuple_string_CopyableAny {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        (*this).status_ = Status::absl_new_Status_ref_58f20(v);
        Self::EnsureNotOk(this);
    }

    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        (*this).status_ = Status::absl_new_Status_ref_6cf16(v);
        Self::EnsureNotOk(this);
    }
}

impl StatusOrData_tuple_string_string {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        (*this).status_ = Status::absl_new_Status_ref_58f20(v);
        Self::EnsureNotOk(this);
    }

    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        (*this).status_ = Status::absl_new_Status_ref_6cf16(v);
        Self::EnsureNotOk(this);
    }
}

impl StatusOrData_tuple_string {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        (*this).status_ = Status::absl_new_Status_ref_58f20(v);
        Self::EnsureNotOk(this);
    }

    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        (*this).status_ = Status::absl_new_Status_ref_6cf16(v);
        Self::EnsureNotOk(this);
    }
}

impl StatusOrData_4917 {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        (*this).status_ = Status::absl_new_Status_ref_58f20(v);
        Self::EnsureNotOk(this);
    }

    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        (*this).status_ = Status::absl_new_Status_ref_6cf16(v);
        Self::EnsureNotOk(this);
    }
}

impl StatusOrData_tuple_tuple_CopyableAny {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        (*this).status_ = Status::absl_new_Status_ref_58f20(v);
        Self::EnsureNotOk(this);
    }

    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        (*this).status_ = Status::absl_new_Status_ref_6cf16(v);
        Self::EnsureNotOk(this);
    }
}

impl StatusOrData_4cde {
    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        (*this).status_ = Status::absl_new_Status_ref_6cf16(v);
        Self::EnsureNotOk(this);
    }
}

impl StatusOrData_531b {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        (*this).status_ = Status::absl_new_Status_ref_58f20(v);
        Self::EnsureNotOk(this);
    }

    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        (*this).status_ = Status::absl_new_Status_ref_6cf16(v);
        Self::EnsureNotOk(this);
    }
}

impl StatusOrData_599d {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        (*this).status_ = Status::absl_new_Status_ref_58f20(v);
        Self::EnsureNotOk(this);
    }

    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        (*this).status_ = Status::absl_new_Status_ref_6cf16(v);
        Self::EnsureNotOk(this);
    }
}

impl StatusOrData_ca90 {
    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        (*this).status_ = Status::absl_new_Status_ref_6cf16(v);
        Self::EnsureNotOk(this);
    }
}

impl StatusOrData_5e16 {
    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        (*this).status_ = Status::absl_new_Status_ref_6cf16(v);
        Self::EnsureNotOk(this);
    }
}

impl StatusOrData_7948 {
    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        (*this).status_ = Status::absl_new_Status_ref_6cf16(v);
        Self::EnsureNotOk(this);
    }
}

impl StatusOrData_7c58 {
    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        (*this).status_ = Status::absl_new_Status_ref_6cf16(v);
        Self::EnsureNotOk(this);
    }
}

impl StatusOrData_6770 {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        (*this).status_ = Status::absl_new_Status_ref_58f20(v);
        Self::EnsureNotOk(this);
    }

    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        (*this).status_ = Status::absl_new_Status_ref_6cf16(v);
        Self::EnsureNotOk(this);
    }
}

impl StatusOrData_tuple_variant_Flag_Flag {
    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        (*this).status_ = Status::absl_new_Status_ref_6cf16(v);
        Self::EnsureNotOk(this);
    }
}

impl StatusOrData_tuple_vector_i32_i32 {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        (*this).status_ = Status::absl_new_Status_ref_58f20(v);
        Self::EnsureNotOk(this);
    }

    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        (*this).status_ = Status::absl_new_Status_ref_6cf16(v);
        Self::EnsureNotOk(this);
    }
}

impl StatusOrData_tuple_u8_ElementOfImplCorpusType {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        (*this).status_ = Status::absl_new_Status_ref_58f20(v);
        Self::EnsureNotOk(this);
    }

    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        (*this).status_ = Status::absl_new_Status_ref_6cf16(v);
        Self::EnsureNotOk(this);
    }
}

impl StatusOrData_tuple_u32 {
    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        (*this).status_ = Status::absl_new_Status_ref_6cf16(v);
        Self::EnsureNotOk(this);
    }
}

impl StatusOrData_734c {
    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        (*this).status_ = Status::absl_new_Status_ref_6cf16(v);
        Self::EnsureNotOk(this);
    }
}

impl StatusOrData_c786 {
    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        (*this).status_ = Status::absl_new_Status_ref_6cf16(v);
        Self::EnsureNotOk(this);
    }
}

impl StatusOrData_abb2 {
    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        (*this).status_ = Status::absl_new_Status_ref_6cf16(v);
        Self::EnsureNotOk(this);
    }
}

impl StatusOrData_b605 {
    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        (*this).status_ = Status::absl_new_Status_ref_6cf16(v);
        Self::EnsureNotOk(this);
    }
}

impl StatusOrData_4951 {
    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        (*this).status_ = Status::absl_new_Status_ref_6cf16(v);
        Self::EnsureNotOk(this);
    }
}

impl StatusOrData_f295 {
    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        (*this).status_ = Status::absl_new_Status_ref_6cf16(v);
        Self::EnsureNotOk(this);
    }
}

impl StatusOrData_200a {
    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        (*this).status_ = Status::absl_new_Status_ref_6cf16(v);
        Self::EnsureNotOk(this);
    }
}

impl StatusOrData_84c3 {
    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        (*this).status_ = Status::absl_new_Status_ref_6cf16(v);
        Self::EnsureNotOk(this);
    }
}

impl StatusOrData_649a {
    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        (*this).status_ = Status::absl_new_Status_ref_6cf16(v);
        Self::EnsureNotOk(this);
    }
}

impl StatusOrData_d9f8 {
    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        (*this).status_ = Status::absl_new_Status_ref_6cf16(v);
        Self::EnsureNotOk(this);
    }
}

impl StatusOrData_a4c0 {
    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        (*this).status_ = Status::absl_new_Status_ref_6cf16(v);
        Self::EnsureNotOk(this);
    }
}

impl StatusOrData_1348 {
    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        (*this).status_ = Status::absl_new_Status_ref_6cf16(v);
        Self::EnsureNotOk(this);
    }
}

impl StatusOrData_variant_Flag_Flag {
    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        (*this).status_ = Status::absl_new_Status_ref_6cf16(v);
        Self::EnsureNotOk(this);
    }
}

impl StatusOrData_vector_Edge {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        (*this).status_ = Status::absl_new_Status_ref_58f20(v);
        Self::EnsureNotOk(this);
    }

    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        (*this).status_ = Status::absl_new_Status_ref_6cf16(v);
        Self::EnsureNotOk(this);
    }
}

impl StatusOrData_vector_i32 {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        (*this).status_ = Status::absl_new_Status_ref_58f20(v);
        Self::EnsureNotOk(this);
    }

    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        (*this).status_ = Status::absl_new_Status_ref_6cf16(v);
        Self::EnsureNotOk(this);
    }
}

impl StatusOrData_vector_string {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        (*this).status_ = Status::absl_new_Status_ref_58f20(v);
        Self::EnsureNotOk(this);
    }
}

impl StatusOrData_vector_u8 {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        (*this).status_ = Status::absl_new_Status_ref_58f20(v);
        Self::EnsureNotOk(this);
    }

    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        (*this).status_ = Status::absl_new_Status_ref_6cf16(v);
        Self::EnsureNotOk(this);
    }
}

impl StatusOrData_vector_u16 {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        (*this).status_ = Status::absl_new_Status_ref_58f20(v);
        Self::EnsureNotOk(this);
    }

    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        (*this).status_ = Status::absl_new_Status_ref_6cf16(v);
        Self::EnsureNotOk(this);
    }
}

impl StatusOrData_u8 {
    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        (*this).status_ = Status::absl_new_Status_ref_6cf16(v);
        Self::EnsureNotOk(this);
    }
}

impl StatusOrData_u32 {
    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        (*this).status_ = Status::absl_new_Status_ref_6cf16(v);
        Self::EnsureNotOk(this);
    }
}

impl StatusOrData_usize {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        (*this).status_ = Status::absl_new_Status_ref_58f20(v);
        Self::EnsureNotOk(this);
    }
}

impl StatusOrData_u16 {
    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        (*this).status_ = Status::absl_new_Status_ref_6cf16(v);
        Self::EnsureNotOk(this);
    }
}

impl StatusOrData_Flag {
    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        (*this).status_ = Status::absl_new_Status_ref_6cf16(v);
        Self::EnsureNotOk(this);
    }
}

impl StatusOrData_Duration {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_bool {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_i8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_f64 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_LocalRemoteFile_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_CopyableAny {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
            CopyableAny::dtor(&raw mut (*this).data_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_ElementOfImplCorpusType {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_InputFileComponents {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
            InputFileComponents::dtor(&raw mut (*this).data_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_RemoteFile_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_TimeBudgetType {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_ASTNode {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
            ASTNode::dtor(&raw mut (*this).data_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_i32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_array_i32_4 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_array_u8_16 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_list_CopyableAny {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
            list_CopyableAny::dtor(&raw mut (*this).data_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_list_ElementOfImplCorpusType {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
            list_ElementOfImplCorpusType::dtor(&raw mut (*this).data_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_list_i32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
            list_i32::dtor(&raw mut (*this).data_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_list_tuple_i8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
            list_tuple_i8::dtor(&raw mut (*this).data_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_e9d9 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
            list_db77::dtor(&raw mut (*this).data_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_8bf5 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
            list_tuple_ElementOfImplCorpusType_u8::dtor(&raw mut (*this).data_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_a33b {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
            list_6dd3::dtor(&raw mut (*this).data_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_list_tuple_string_CopyableAny {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
            list_tuple_string_CopyableAny::dtor(&raw mut (*this).data_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_1883 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
            list_ff33::dtor(&raw mut (*this).data_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_3adf {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
            list_98dd::dtor(&raw mut (*this).data_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_8ff4 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
            list_c7b7::dtor(&raw mut (*this).data_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_4fe9 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
            list_c801::dtor(&raw mut (*this).data_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_0fc0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
            list_tuple_u8_ElementOfImplCorpusType::dtor(&raw mut (*this).data_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_ef8a {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
            list_24c3::dtor(&raw mut (*this).data_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_optional_string {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
            optional_string::dtor(&raw mut (*this).data_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_string {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
            string::dtor(&raw mut (*this).data_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_string_view {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_tuple_bool {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_tuple_i8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_tuple_f64 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_22d6 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
            tuple_CopyableAny_7dda::dtor(&raw mut (*this).data_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_61d8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
            tuple_CopyableAny_aefe::dtor(&raw mut (*this).data_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_tuple_CopyableAny_CopyableAny {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
            tuple_CopyableAny_CopyableAny::dtor(&raw mut (*this).data_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_tuple_CopyableAny {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
            tuple_CopyableAny::dtor(&raw mut (*this).data_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_54e9 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
            tuple_b38f::dtor(&raw mut (*this).data_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_d33b {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
            tuple_1705::dtor(&raw mut (*this).data_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_02ea {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
            tuple_c20e::dtor(&raw mut (*this).data_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_2ad4 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
            tuple_5abf::dtor(&raw mut (*this).data_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_93ba {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
            tuple_8723::dtor(&raw mut (*this).data_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_0887 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_1829 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_a675 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_7b8a {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
            tuple_292b::dtor(&raw mut (*this).data_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_tuple_ElementOfImplCorpusType_u8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_tuple_ElementOfImplCorpusType {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_d8f2 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
            tuple_ASTNode_CopyableAny_CopyableAny::dtor(&raw mut (*this).data_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_tuple_i32_i32_tuple_i32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_tuple_i32_i32_vector_u8_bool {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
            tuple_i32_i32_vector_u8_bool::dtor(&raw mut (*this).data_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_tuple_i32_i32_vector_u8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
            tuple_i32_i32_vector_u8::dtor(&raw mut (*this).data_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_tuple_i32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_tuple_array_i32_4 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_tuple_list_CopyableAny {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
            tuple_list_CopyableAny::dtor(&raw mut (*this).data_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_tuple_list_i32_list_i32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
            tuple_list_i32_list_i32::dtor(&raw mut (*this).data_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_b75c {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
            tuple_fff1::dtor(&raw mut (*this).data_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_38c8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
            tuple_list_tuple_string_CopyableAny::dtor(&raw mut (*this).data_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_2152 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
            tuple_4b37::dtor(&raw mut (*this).data_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_a861 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
            tuple_7018::dtor(&raw mut (*this).data_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_da2f {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
            tuple_a178::dtor(&raw mut (*this).data_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_61c5 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
            tuple_5bd2::dtor(&raw mut (*this).data_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_8bd2 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
            tuple_44cc::dtor(&raw mut (*this).data_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_tuple_string_CopyableAny {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
            tuple_string_CopyableAny::dtor(&raw mut (*this).data_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_tuple_string_string {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
            tuple_string_string::dtor(&raw mut (*this).data_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_tuple_string {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
            tuple_string::dtor(&raw mut (*this).data_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_4917 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
            tuple_8356::dtor(&raw mut (*this).data_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_tuple_tuple_CopyableAny {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
            tuple_tuple_CopyableAny::dtor(&raw mut (*this).data_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_4cde {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_531b {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
            tuple_59d1::dtor(&raw mut (*this).data_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_599d {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_ca90 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_5e16 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_7948 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_7c58 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
            tuple_d73d::dtor(&raw mut (*this).data_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_6770 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_tuple_variant_Flag_Flag {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_tuple_vector_i32_i32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
            tuple_vector_i32_i32::dtor(&raw mut (*this).data_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_tuple_u8_ElementOfImplCorpusType {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_tuple_u32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_734c {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_c786 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
            variant_CopyableAny_dc04::dtor(&raw mut (*this).data_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_abb2 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
            variant_CopyableAny_f486::dtor(&raw mut (*this).data_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_b605 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_4951 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_f295 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
            variant_d3fa::dtor(&raw mut (*this).data_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_200a {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
            variant_e1d0::dtor(&raw mut (*this).data_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_84c3 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_649a {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_d9f8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
            variant_00fe::dtor(&raw mut (*this).data_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_a4c0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
            variant_37e9::dtor(&raw mut (*this).data_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_1348 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_variant_Flag_Flag {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_vector_Edge {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
            vector_Edge::dtor(&raw mut (*this).data_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_vector_i32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
            vector_i32::dtor(&raw mut (*this).data_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_vector_string {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
            vector_string::__Cr_dtor_617c0(&raw mut (*this).data_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_vector_u8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
            vector_u8::dtor(&raw mut (*this).data_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_vector_u16 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
            __Cr_vector_u16_afb8d::dtor(&raw mut (*this).data_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_u8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_u32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_usize {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_u16 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_Flag {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_Duration {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).status_) }
}

impl StatusOrData_Time {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).status_) }
}

impl StatusOrData_bool {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).status_) }
}

impl StatusOrData_i8 {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).status_) }
}

impl StatusOrData_f64 {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).status_) }
}

impl StatusOrData_LocalRemoteFile_ptr {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).status_) }
}

impl StatusOrData_Configuration {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).status_) }
}

impl StatusOrData_CopyableAny {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).status_) }
}

impl StatusOrData_ElementOfImplCorpusType {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).status_) }
}

impl StatusOrData_InputFileComponents {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).status_) }
}

impl StatusOrData_RemoteFile_ptr {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).status_) }
}

impl StatusOrData_TimeBudgetType {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).status_) }
}

impl StatusOrData_ASTNode {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).status_) }
}

impl StatusOrData_i32 {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).status_) }
}

impl StatusOrData_isize {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).status_) }
}

impl StatusOrData_array_i32_4 {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).status_) }
}

impl StatusOrData_array_u8_16 {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).status_) }
}

impl StatusOrData_list_CopyableAny {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).status_) }
}

impl StatusOrData_list_ElementOfImplCorpusType {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).status_) }
}

impl StatusOrData_list_i32 {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).status_) }
}

impl StatusOrData_list_tuple_i8 {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).status_) }
}

impl StatusOrData_e9d9 {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).status_) }
}

impl StatusOrData_8bf5 {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).status_) }
}

impl StatusOrData_a33b {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).status_) }
}

impl StatusOrData_list_tuple_string_CopyableAny {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).status_) }
}

impl StatusOrData_1883 {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).status_) }
}

impl StatusOrData_3adf {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).status_) }
}

impl StatusOrData_8ff4 {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).status_) }
}

impl StatusOrData_4fe9 {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).status_) }
}

impl StatusOrData_0fc0 {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).status_) }
}

impl StatusOrData_ef8a {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).status_) }
}

impl StatusOrData_optional_string {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).status_) }
}

impl StatusOrData_string {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).status_) }
}

impl StatusOrData_string_view {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).status_) }
}

impl StatusOrData_tuple_bool {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).status_) }
}

impl StatusOrData_tuple_i8 {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).status_) }
}

impl StatusOrData_tuple_f64 {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).status_) }
}

impl StatusOrData_22d6 {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).status_) }
}

impl StatusOrData_61d8 {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).status_) }
}

impl StatusOrData_tuple_CopyableAny_CopyableAny {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).status_) }
}

impl StatusOrData_tuple_CopyableAny {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).status_) }
}

impl StatusOrData_54e9 {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).status_) }
}

impl StatusOrData_d33b {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).status_) }
}

impl StatusOrData_02ea {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).status_) }
}

impl StatusOrData_2ad4 {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).status_) }
}

impl StatusOrData_93ba {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).status_) }
}

impl StatusOrData_0887 {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).status_) }
}

impl StatusOrData_1829 {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).status_) }
}

impl StatusOrData_a675 {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).status_) }
}

impl StatusOrData_7b8a {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).status_) }
}

impl StatusOrData_tuple_ElementOfImplCorpusType_u8 {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).status_) }
}

impl StatusOrData_tuple_ElementOfImplCorpusType {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).status_) }
}

impl StatusOrData_d8f2 {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).status_) }
}

impl StatusOrData_tuple_i32_i32_tuple_i32 {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).status_) }
}

impl StatusOrData_tuple_i32_i32_vector_u8_bool {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).status_) }
}

impl StatusOrData_tuple_i32_i32_vector_u8 {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).status_) }
}

impl StatusOrData_tuple_i32 {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).status_) }
}

impl StatusOrData_tuple_array_i32_4 {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).status_) }
}

impl StatusOrData_tuple_list_CopyableAny {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).status_) }
}

impl StatusOrData_tuple_list_i32_list_i32 {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).status_) }
}

impl StatusOrData_b75c {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).status_) }
}

impl StatusOrData_38c8 {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).status_) }
}

impl StatusOrData_2152 {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).status_) }
}

impl StatusOrData_a861 {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).status_) }
}

impl StatusOrData_da2f {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).status_) }
}

impl StatusOrData_61c5 {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).status_) }
}

impl StatusOrData_8bd2 {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).status_) }
}

impl StatusOrData_tuple_string_CopyableAny {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).status_) }
}

impl StatusOrData_tuple_string_string {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).status_) }
}

impl StatusOrData_tuple_string {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).status_) }
}

impl StatusOrData_4917 {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).status_) }
}

impl StatusOrData_tuple_tuple_CopyableAny {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).status_) }
}

impl StatusOrData_4cde {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).status_) }
}

impl StatusOrData_531b {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).status_) }
}

impl StatusOrData_599d {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).status_) }
}

impl StatusOrData_ca90 {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).status_) }
}

impl StatusOrData_5e16 {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).status_) }
}

impl StatusOrData_7948 {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).status_) }
}

impl StatusOrData_7c58 {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).status_) }
}

impl StatusOrData_6770 {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).status_) }
}

impl StatusOrData_tuple_variant_Flag_Flag {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).status_) }
}

impl StatusOrData_tuple_vector_i32_i32 {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).status_) }
}

impl StatusOrData_tuple_u8_ElementOfImplCorpusType {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).status_) }
}

impl StatusOrData_tuple_u32 {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).status_) }
}

impl StatusOrData_734c {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).status_) }
}

impl StatusOrData_c786 {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).status_) }
}

impl StatusOrData_abb2 {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).status_) }
}

impl StatusOrData_b605 {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).status_) }
}

impl StatusOrData_4951 {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).status_) }
}

impl StatusOrData_f295 {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).status_) }
}

impl StatusOrData_200a {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).status_) }
}

impl StatusOrData_84c3 {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).status_) }
}

impl StatusOrData_649a {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).status_) }
}

impl StatusOrData_d9f8 {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).status_) }
}

impl StatusOrData_a4c0 {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).status_) }
}

impl StatusOrData_1348 {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).status_) }
}

impl StatusOrData_variant_Flag_Flag {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).status_) }
}

impl StatusOrData_vector_Edge {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).status_) }
}

impl StatusOrData_vector_i32 {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).status_) }
}

impl StatusOrData_vector_string {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).status_) }
}

impl StatusOrData_vector_u8 {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).status_) }
}

impl StatusOrData_vector_u16 {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).status_) }
}

impl StatusOrData_u8 {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).status_) }
}

impl StatusOrData_u32 {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).status_) }
}

impl StatusOrData_usize {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).status_) }
}

impl StatusOrData_u16 {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).status_) }
}

impl StatusOrData_Flag {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).status_) }
}

// data_ is active iff status_.ok()==true
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_Duration_Dummy {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_Time_Dummy {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_bool_Dummy {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_i8_Dummy {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_f64_Dummy {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_LocalRemoteFile_ptr_Dummy {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_Configuration_Dummy {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_CopyableAny_Dummy {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_ElementOfImplCorpusType_Dummy {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_InputFileComponents_Dummy {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_RemoteFile_ptr_Dummy {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_TimeBudgetType_Dummy {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_ASTNode_Dummy {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_i32_Dummy {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_isize_Dummy {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_array_i32_4_Dummy {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_array_u8_16_Dummy {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_list_CopyableAny_Dummy {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_list_ElementOfImplCorpusType_Dummy {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_list_i32_Dummy {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_list_tuple_i8_Dummy {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_e9d9_Dummy {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_8bf5_Dummy {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_a33b_Dummy {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_list_tuple_string_CopyableAny_Dummy {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_1883_Dummy {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_3adf_Dummy {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_8ff4_Dummy {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_4fe9_Dummy {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_0fc0_Dummy {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_ef8a_Dummy {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_optional_string_Dummy {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_string_Dummy {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_string_view_Dummy {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_tuple_bool_Dummy {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_tuple_i8_Dummy {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_tuple_f64_Dummy {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_22d6_Dummy {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_61d8_Dummy {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_tuple_CopyableAny_CopyableAny_Dummy {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_tuple_CopyableAny_Dummy {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_54e9_Dummy {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_d33b_Dummy {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_02ea_Dummy {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_2ad4_Dummy {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_93ba_Dummy {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_0887_Dummy {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_1829_Dummy {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_a675_Dummy {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_7b8a_Dummy {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_tuple_ElementOfImplCorpusType_u8_Dummy {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_tuple_ElementOfImplCorpusType_Dummy {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_d8f2_Dummy {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_tuple_i32_i32_tuple_i32_Dummy {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_tuple_i32_i32_vector_u8_bool_Dummy {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_tuple_i32_i32_vector_u8_Dummy {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_tuple_i32_Dummy {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_tuple_array_i32_4_Dummy {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_tuple_list_CopyableAny_Dummy {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_tuple_list_i32_list_i32_Dummy {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_b75c_Dummy {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_38c8_Dummy {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_2152_Dummy {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_a861_Dummy {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_da2f_Dummy {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_61c5_Dummy {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_8bd2_Dummy {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_tuple_string_CopyableAny_Dummy {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_tuple_string_string_Dummy {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_tuple_string_Dummy {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_4917_Dummy {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_tuple_tuple_CopyableAny_Dummy {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_4cde_Dummy {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_531b_Dummy {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_599d_Dummy {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_ca90_Dummy {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_5e16_Dummy {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_7948_Dummy {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_7c58_Dummy {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_6770_Dummy {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_tuple_variant_Flag_Flag_Dummy {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_tuple_vector_i32_i32_Dummy {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_tuple_u8_ElementOfImplCorpusType_Dummy {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_tuple_u32_Dummy {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_734c_Dummy {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_c786_Dummy {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_abb2_Dummy {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_b605_Dummy {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_4951_Dummy {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_f295_Dummy {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_200a_Dummy {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_84c3_Dummy {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_649a_Dummy {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_d9f8_Dummy {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_a4c0_Dummy {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_1348_Dummy {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_variant_Flag_Flag_Dummy {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_vector_Edge_Dummy {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_vector_i32_Dummy {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_vector_string_Dummy {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_vector_u8_Dummy {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_vector_u16_Dummy {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_u8_Dummy {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_u32_Dummy {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_usize_Dummy {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_u16_Dummy {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_Flag_Dummy {
    pub _empty: u8,
}

impl StatusOrData_Duration {
    #[inline]
    pub unsafe fn EnsureOk(this: *const Self) {
        if !Self::ok(this) {
            Helper::Crash(&raw const (*this).status_);
        }
    }
}

impl StatusOrData_bool {
    #[inline]
    pub unsafe fn EnsureOk(this: *const Self) {
        if !Self::ok(this) {
            Helper::Crash(&raw const (*this).status_);
        }
    }
}

impl StatusOrData_i8 {
    #[inline]
    pub unsafe fn EnsureOk(this: *const Self) {
        if !Self::ok(this) {
            Helper::Crash(&raw const (*this).status_);
        }
    }
}

impl StatusOrData_CopyableAny {
    #[inline]
    pub unsafe fn EnsureOk(this: *const Self) {
        if !Self::ok(this) {
            Helper::Crash(&raw const (*this).status_);
        }
    }
}

impl StatusOrData_ElementOfImplCorpusType {
    #[inline]
    pub unsafe fn EnsureOk(this: *const Self) {
        if !Self::ok(this) {
            Helper::Crash(&raw const (*this).status_);
        }
    }
}

impl StatusOrData_InputFileComponents {
    #[inline]
    pub unsafe fn EnsureOk(this: *const Self) {
        if !Self::ok(this) {
            Helper::Crash(&raw const (*this).status_);
        }
    }
}

impl StatusOrData_TimeBudgetType {
    #[inline]
    pub unsafe fn EnsureOk(this: *const Self) {
        if !Self::ok(this) {
            Helper::Crash(&raw const (*this).status_);
        }
    }
}

impl StatusOrData_ASTNode {
    #[inline]
    pub unsafe fn EnsureOk(this: *const Self) {
        if !Self::ok(this) {
            Helper::Crash(&raw const (*this).status_);
        }
    }
}

impl StatusOrData_i32 {
    #[inline]
    pub unsafe fn EnsureOk(this: *const Self) {
        if !Self::ok(this) {
            Helper::Crash(&raw const (*this).status_);
        }
    }
}

impl StatusOrData_array_u8_16 {
    #[inline]
    pub unsafe fn EnsureOk(this: *const Self) {
        if !Self::ok(this) {
            Helper::Crash(&raw const (*this).status_);
        }
    }
}

impl StatusOrData_list_CopyableAny {
    #[inline]
    pub unsafe fn EnsureOk(this: *const Self) {
        if !Self::ok(this) {
            Helper::Crash(&raw const (*this).status_);
        }
    }
}

impl StatusOrData_list_ElementOfImplCorpusType {
    #[inline]
    pub unsafe fn EnsureOk(this: *const Self) {
        if !Self::ok(this) {
            Helper::Crash(&raw const (*this).status_);
        }
    }
}

impl StatusOrData_list_i32 {
    #[inline]
    pub unsafe fn EnsureOk(this: *const Self) {
        if !Self::ok(this) {
            Helper::Crash(&raw const (*this).status_);
        }
    }
}

impl StatusOrData_e9d9 {
    #[inline]
    pub unsafe fn EnsureOk(this: *const Self) {
        if !Self::ok(this) {
            Helper::Crash(&raw const (*this).status_);
        }
    }
}

impl StatusOrData_8bf5 {
    #[inline]
    pub unsafe fn EnsureOk(this: *const Self) {
        if !Self::ok(this) {
            Helper::Crash(&raw const (*this).status_);
        }
    }
}

impl StatusOrData_a33b {
    #[inline]
    pub unsafe fn EnsureOk(this: *const Self) {
        if !Self::ok(this) {
            Helper::Crash(&raw const (*this).status_);
        }
    }
}

impl StatusOrData_3adf {
    #[inline]
    pub unsafe fn EnsureOk(this: *const Self) {
        if !Self::ok(this) {
            Helper::Crash(&raw const (*this).status_);
        }
    }
}

impl StatusOrData_8ff4 {
    #[inline]
    pub unsafe fn EnsureOk(this: *const Self) {
        if !Self::ok(this) {
            Helper::Crash(&raw const (*this).status_);
        }
    }
}

impl StatusOrData_4fe9 {
    #[inline]
    pub unsafe fn EnsureOk(this: *const Self) {
        if !Self::ok(this) {
            Helper::Crash(&raw const (*this).status_);
        }
    }
}

impl StatusOrData_0fc0 {
    #[inline]
    pub unsafe fn EnsureOk(this: *const Self) {
        if !Self::ok(this) {
            Helper::Crash(&raw const (*this).status_);
        }
    }
}

impl StatusOrData_ef8a {
    #[inline]
    pub unsafe fn EnsureOk(this: *const Self) {
        if !Self::ok(this) {
            Helper::Crash(&raw const (*this).status_);
        }
    }
}

impl StatusOrData_optional_string {
    #[inline]
    pub unsafe fn EnsureOk(this: *const Self) {
        if !Self::ok(this) {
            Helper::Crash(&raw const (*this).status_);
        }
    }
}

impl StatusOrData_string {
    #[inline]
    pub unsafe fn EnsureOk(this: *const Self) {
        if !Self::ok(this) {
            Helper::Crash(&raw const (*this).status_);
        }
    }
}

impl StatusOrData_tuple_i8 {
    #[inline]
    pub unsafe fn EnsureOk(this: *const Self) {
        if !Self::ok(this) {
            Helper::Crash(&raw const (*this).status_);
        }
    }
}

impl StatusOrData_22d6 {
    #[inline]
    pub unsafe fn EnsureOk(this: *const Self) {
        if !Self::ok(this) {
            Helper::Crash(&raw const (*this).status_);
        }
    }
}

impl StatusOrData_61d8 {
    #[inline]
    pub unsafe fn EnsureOk(this: *const Self) {
        if !Self::ok(this) {
            Helper::Crash(&raw const (*this).status_);
        }
    }
}

impl StatusOrData_tuple_CopyableAny_CopyableAny {
    #[inline]
    pub unsafe fn EnsureOk(this: *const Self) {
        if !Self::ok(this) {
            Helper::Crash(&raw const (*this).status_);
        }
    }
}

impl StatusOrData_tuple_CopyableAny {
    #[inline]
    pub unsafe fn EnsureOk(this: *const Self) {
        if !Self::ok(this) {
            Helper::Crash(&raw const (*this).status_);
        }
    }
}

impl StatusOrData_0887 {
    #[inline]
    pub unsafe fn EnsureOk(this: *const Self) {
        if !Self::ok(this) {
            Helper::Crash(&raw const (*this).status_);
        }
    }
}

impl StatusOrData_a675 {
    #[inline]
    pub unsafe fn EnsureOk(this: *const Self) {
        if !Self::ok(this) {
            Helper::Crash(&raw const (*this).status_);
        }
    }
}

impl StatusOrData_tuple_ElementOfImplCorpusType_u8 {
    #[inline]
    pub unsafe fn EnsureOk(this: *const Self) {
        if !Self::ok(this) {
            Helper::Crash(&raw const (*this).status_);
        }
    }
}

impl StatusOrData_b75c {
    #[inline]
    pub unsafe fn EnsureOk(this: *const Self) {
        if !Self::ok(this) {
            Helper::Crash(&raw const (*this).status_);
        }
    }
}

impl StatusOrData_61c5 {
    #[inline]
    pub unsafe fn EnsureOk(this: *const Self) {
        if !Self::ok(this) {
            Helper::Crash(&raw const (*this).status_);
        }
    }
}

impl StatusOrData_ca90 {
    #[inline]
    pub unsafe fn EnsureOk(this: *const Self) {
        if !Self::ok(this) {
            Helper::Crash(&raw const (*this).status_);
        }
    }
}

impl StatusOrData_7948 {
    #[inline]
    pub unsafe fn EnsureOk(this: *const Self) {
        if !Self::ok(this) {
            Helper::Crash(&raw const (*this).status_);
        }
    }
}

impl StatusOrData_7c58 {
    #[inline]
    pub unsafe fn EnsureOk(this: *const Self) {
        if !Self::ok(this) {
            Helper::Crash(&raw const (*this).status_);
        }
    }
}

impl StatusOrData_6770 {
    #[inline]
    pub unsafe fn EnsureOk(this: *const Self) {
        if !Self::ok(this) {
            Helper::Crash(&raw const (*this).status_);
        }
    }
}

impl StatusOrData_tuple_u8_ElementOfImplCorpusType {
    #[inline]
    pub unsafe fn EnsureOk(this: *const Self) {
        if !Self::ok(this) {
            Helper::Crash(&raw const (*this).status_);
        }
    }
}

impl StatusOrData_4951 {
    #[inline]
    pub unsafe fn EnsureOk(this: *const Self) {
        if !Self::ok(this) {
            Helper::Crash(&raw const (*this).status_);
        }
    }
}

impl StatusOrData_a4c0 {
    #[inline]
    pub unsafe fn EnsureOk(this: *const Self) {
        if !Self::ok(this) {
            Helper::Crash(&raw const (*this).status_);
        }
    }
}

impl StatusOrData_1348 {
    #[inline]
    pub unsafe fn EnsureOk(this: *const Self) {
        if !Self::ok(this) {
            Helper::Crash(&raw const (*this).status_);
        }
    }
}

impl StatusOrData_vector_Edge {
    #[inline]
    pub unsafe fn EnsureOk(this: *const Self) {
        if !Self::ok(this) {
            Helper::Crash(&raw const (*this).status_);
        }
    }
}

impl StatusOrData_vector_i32 {
    #[inline]
    pub unsafe fn EnsureOk(this: *const Self) {
        if !Self::ok(this) {
            Helper::Crash(&raw const (*this).status_);
        }
    }
}

impl StatusOrData_vector_string {
    #[inline]
    pub unsafe fn EnsureOk(this: *const Self) {
        if !Self::ok(this) {
            Helper::Crash(&raw const (*this).status_);
        }
    }
}

impl StatusOrData_vector_u8 {
    #[inline]
    pub unsafe fn EnsureOk(this: *const Self) {
        if !Self::ok(this) {
            Helper::Crash(&raw const (*this).status_);
        }
    }
}

impl StatusOrData_u8 {
    #[inline]
    pub unsafe fn EnsureOk(this: *const Self) {
        if !Self::ok(this) {
            Helper::Crash(&raw const (*this).status_);
        }
    }
}

impl StatusOrData_usize {
    #[inline]
    pub unsafe fn EnsureOk(this: *const Self) {
        if !Self::ok(this) {
            Helper::Crash(&raw const (*this).status_);
        }
    }
}

impl StatusOrData_u16 {
    #[inline]
    pub unsafe fn EnsureOk(this: *const Self) {
        if !Self::ok(this) {
            Helper::Crash(&raw const (*this).status_);
        }
    }
}

impl StatusOrData_Duration {
    #[inline]
    pub unsafe fn EnsureNotOk(this: *mut Self) {
        if Self::ok(this) {
            Helper::HandleInvalidStatusCtorArg(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_Time {
    #[inline]
    pub unsafe fn EnsureNotOk(this: *mut Self) {
        if Self::ok(this) {
            Helper::HandleInvalidStatusCtorArg(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_bool {
    #[inline]
    pub unsafe fn EnsureNotOk(this: *mut Self) {
        if Self::ok(this) {
            Helper::HandleInvalidStatusCtorArg(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_i8 {
    #[inline]
    pub unsafe fn EnsureNotOk(this: *mut Self) {
        if Self::ok(this) {
            Helper::HandleInvalidStatusCtorArg(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_f64 {
    #[inline]
    pub unsafe fn EnsureNotOk(this: *mut Self) {
        if Self::ok(this) {
            Helper::HandleInvalidStatusCtorArg(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_LocalRemoteFile_ptr {
    #[inline]
    pub unsafe fn EnsureNotOk(this: *mut Self) {
        if Self::ok(this) {
            Helper::HandleInvalidStatusCtorArg(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_Configuration {
    #[inline]
    pub unsafe fn EnsureNotOk(this: *mut Self) {
        if Self::ok(this) {
            Helper::HandleInvalidStatusCtorArg(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_CopyableAny {
    #[inline]
    pub unsafe fn EnsureNotOk(this: *mut Self) {
        if Self::ok(this) {
            Helper::HandleInvalidStatusCtorArg(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_ElementOfImplCorpusType {
    #[inline]
    pub unsafe fn EnsureNotOk(this: *mut Self) {
        if Self::ok(this) {
            Helper::HandleInvalidStatusCtorArg(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_InputFileComponents {
    #[inline]
    pub unsafe fn EnsureNotOk(this: *mut Self) {
        if Self::ok(this) {
            Helper::HandleInvalidStatusCtorArg(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_TimeBudgetType {
    #[inline]
    pub unsafe fn EnsureNotOk(this: *mut Self) {
        if Self::ok(this) {
            Helper::HandleInvalidStatusCtorArg(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_ASTNode {
    #[inline]
    pub unsafe fn EnsureNotOk(this: *mut Self) {
        if Self::ok(this) {
            Helper::HandleInvalidStatusCtorArg(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_i32 {
    #[inline]
    pub unsafe fn EnsureNotOk(this: *mut Self) {
        if Self::ok(this) {
            Helper::HandleInvalidStatusCtorArg(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_isize {
    #[inline]
    pub unsafe fn EnsureNotOk(this: *mut Self) {
        if Self::ok(this) {
            Helper::HandleInvalidStatusCtorArg(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_array_i32_4 {
    #[inline]
    pub unsafe fn EnsureNotOk(this: *mut Self) {
        if Self::ok(this) {
            Helper::HandleInvalidStatusCtorArg(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_array_u8_16 {
    #[inline]
    pub unsafe fn EnsureNotOk(this: *mut Self) {
        if Self::ok(this) {
            Helper::HandleInvalidStatusCtorArg(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_list_CopyableAny {
    #[inline]
    pub unsafe fn EnsureNotOk(this: *mut Self) {
        if Self::ok(this) {
            Helper::HandleInvalidStatusCtorArg(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_list_ElementOfImplCorpusType {
    #[inline]
    pub unsafe fn EnsureNotOk(this: *mut Self) {
        if Self::ok(this) {
            Helper::HandleInvalidStatusCtorArg(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_list_i32 {
    #[inline]
    pub unsafe fn EnsureNotOk(this: *mut Self) {
        if Self::ok(this) {
            Helper::HandleInvalidStatusCtorArg(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_list_tuple_i8 {
    #[inline]
    pub unsafe fn EnsureNotOk(this: *mut Self) {
        if Self::ok(this) {
            Helper::HandleInvalidStatusCtorArg(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_e9d9 {
    #[inline]
    pub unsafe fn EnsureNotOk(this: *mut Self) {
        if Self::ok(this) {
            Helper::HandleInvalidStatusCtorArg(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_8bf5 {
    #[inline]
    pub unsafe fn EnsureNotOk(this: *mut Self) {
        if Self::ok(this) {
            Helper::HandleInvalidStatusCtorArg(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_a33b {
    #[inline]
    pub unsafe fn EnsureNotOk(this: *mut Self) {
        if Self::ok(this) {
            Helper::HandleInvalidStatusCtorArg(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_list_tuple_string_CopyableAny {
    #[inline]
    pub unsafe fn EnsureNotOk(this: *mut Self) {
        if Self::ok(this) {
            Helper::HandleInvalidStatusCtorArg(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_1883 {
    #[inline]
    pub unsafe fn EnsureNotOk(this: *mut Self) {
        if Self::ok(this) {
            Helper::HandleInvalidStatusCtorArg(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_3adf {
    #[inline]
    pub unsafe fn EnsureNotOk(this: *mut Self) {
        if Self::ok(this) {
            Helper::HandleInvalidStatusCtorArg(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_8ff4 {
    #[inline]
    pub unsafe fn EnsureNotOk(this: *mut Self) {
        if Self::ok(this) {
            Helper::HandleInvalidStatusCtorArg(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_4fe9 {
    #[inline]
    pub unsafe fn EnsureNotOk(this: *mut Self) {
        if Self::ok(this) {
            Helper::HandleInvalidStatusCtorArg(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_0fc0 {
    #[inline]
    pub unsafe fn EnsureNotOk(this: *mut Self) {
        if Self::ok(this) {
            Helper::HandleInvalidStatusCtorArg(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_ef8a {
    #[inline]
    pub unsafe fn EnsureNotOk(this: *mut Self) {
        if Self::ok(this) {
            Helper::HandleInvalidStatusCtorArg(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_optional_string {
    #[inline]
    pub unsafe fn EnsureNotOk(this: *mut Self) {
        if Self::ok(this) {
            Helper::HandleInvalidStatusCtorArg(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_string {
    #[inline]
    pub unsafe fn EnsureNotOk(this: *mut Self) {
        if Self::ok(this) {
            Helper::HandleInvalidStatusCtorArg(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_string_view {
    #[inline]
    pub unsafe fn EnsureNotOk(this: *mut Self) {
        if Self::ok(this) {
            Helper::HandleInvalidStatusCtorArg(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_tuple_bool {
    #[inline]
    pub unsafe fn EnsureNotOk(this: *mut Self) {
        if Self::ok(this) {
            Helper::HandleInvalidStatusCtorArg(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_tuple_i8 {
    #[inline]
    pub unsafe fn EnsureNotOk(this: *mut Self) {
        if Self::ok(this) {
            Helper::HandleInvalidStatusCtorArg(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_tuple_f64 {
    #[inline]
    pub unsafe fn EnsureNotOk(this: *mut Self) {
        if Self::ok(this) {
            Helper::HandleInvalidStatusCtorArg(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_22d6 {
    #[inline]
    pub unsafe fn EnsureNotOk(this: *mut Self) {
        if Self::ok(this) {
            Helper::HandleInvalidStatusCtorArg(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_61d8 {
    #[inline]
    pub unsafe fn EnsureNotOk(this: *mut Self) {
        if Self::ok(this) {
            Helper::HandleInvalidStatusCtorArg(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_tuple_CopyableAny_CopyableAny {
    #[inline]
    pub unsafe fn EnsureNotOk(this: *mut Self) {
        if Self::ok(this) {
            Helper::HandleInvalidStatusCtorArg(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_tuple_CopyableAny {
    #[inline]
    pub unsafe fn EnsureNotOk(this: *mut Self) {
        if Self::ok(this) {
            Helper::HandleInvalidStatusCtorArg(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_54e9 {
    #[inline]
    pub unsafe fn EnsureNotOk(this: *mut Self) {
        if Self::ok(this) {
            Helper::HandleInvalidStatusCtorArg(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_d33b {
    #[inline]
    pub unsafe fn EnsureNotOk(this: *mut Self) {
        if Self::ok(this) {
            Helper::HandleInvalidStatusCtorArg(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_02ea {
    #[inline]
    pub unsafe fn EnsureNotOk(this: *mut Self) {
        if Self::ok(this) {
            Helper::HandleInvalidStatusCtorArg(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_2ad4 {
    #[inline]
    pub unsafe fn EnsureNotOk(this: *mut Self) {
        if Self::ok(this) {
            Helper::HandleInvalidStatusCtorArg(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_93ba {
    #[inline]
    pub unsafe fn EnsureNotOk(this: *mut Self) {
        if Self::ok(this) {
            Helper::HandleInvalidStatusCtorArg(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_0887 {
    #[inline]
    pub unsafe fn EnsureNotOk(this: *mut Self) {
        if Self::ok(this) {
            Helper::HandleInvalidStatusCtorArg(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_1829 {
    #[inline]
    pub unsafe fn EnsureNotOk(this: *mut Self) {
        if Self::ok(this) {
            Helper::HandleInvalidStatusCtorArg(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_a675 {
    #[inline]
    pub unsafe fn EnsureNotOk(this: *mut Self) {
        if Self::ok(this) {
            Helper::HandleInvalidStatusCtorArg(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_7b8a {
    #[inline]
    pub unsafe fn EnsureNotOk(this: *mut Self) {
        if Self::ok(this) {
            Helper::HandleInvalidStatusCtorArg(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_tuple_ElementOfImplCorpusType_u8 {
    #[inline]
    pub unsafe fn EnsureNotOk(this: *mut Self) {
        if Self::ok(this) {
            Helper::HandleInvalidStatusCtorArg(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_tuple_ElementOfImplCorpusType {
    #[inline]
    pub unsafe fn EnsureNotOk(this: *mut Self) {
        if Self::ok(this) {
            Helper::HandleInvalidStatusCtorArg(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_d8f2 {
    #[inline]
    pub unsafe fn EnsureNotOk(this: *mut Self) {
        if Self::ok(this) {
            Helper::HandleInvalidStatusCtorArg(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_tuple_i32_i32_tuple_i32 {
    #[inline]
    pub unsafe fn EnsureNotOk(this: *mut Self) {
        if Self::ok(this) {
            Helper::HandleInvalidStatusCtorArg(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_tuple_i32_i32_vector_u8_bool {
    #[inline]
    pub unsafe fn EnsureNotOk(this: *mut Self) {
        if Self::ok(this) {
            Helper::HandleInvalidStatusCtorArg(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_tuple_i32_i32_vector_u8 {
    #[inline]
    pub unsafe fn EnsureNotOk(this: *mut Self) {
        if Self::ok(this) {
            Helper::HandleInvalidStatusCtorArg(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_tuple_i32 {
    #[inline]
    pub unsafe fn EnsureNotOk(this: *mut Self) {
        if Self::ok(this) {
            Helper::HandleInvalidStatusCtorArg(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_tuple_array_i32_4 {
    #[inline]
    pub unsafe fn EnsureNotOk(this: *mut Self) {
        if Self::ok(this) {
            Helper::HandleInvalidStatusCtorArg(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_tuple_list_CopyableAny {
    #[inline]
    pub unsafe fn EnsureNotOk(this: *mut Self) {
        if Self::ok(this) {
            Helper::HandleInvalidStatusCtorArg(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_tuple_list_i32_list_i32 {
    #[inline]
    pub unsafe fn EnsureNotOk(this: *mut Self) {
        if Self::ok(this) {
            Helper::HandleInvalidStatusCtorArg(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_b75c {
    #[inline]
    pub unsafe fn EnsureNotOk(this: *mut Self) {
        if Self::ok(this) {
            Helper::HandleInvalidStatusCtorArg(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_38c8 {
    #[inline]
    pub unsafe fn EnsureNotOk(this: *mut Self) {
        if Self::ok(this) {
            Helper::HandleInvalidStatusCtorArg(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_2152 {
    #[inline]
    pub unsafe fn EnsureNotOk(this: *mut Self) {
        if Self::ok(this) {
            Helper::HandleInvalidStatusCtorArg(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_a861 {
    #[inline]
    pub unsafe fn EnsureNotOk(this: *mut Self) {
        if Self::ok(this) {
            Helper::HandleInvalidStatusCtorArg(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_da2f {
    #[inline]
    pub unsafe fn EnsureNotOk(this: *mut Self) {
        if Self::ok(this) {
            Helper::HandleInvalidStatusCtorArg(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_61c5 {
    #[inline]
    pub unsafe fn EnsureNotOk(this: *mut Self) {
        if Self::ok(this) {
            Helper::HandleInvalidStatusCtorArg(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_8bd2 {
    #[inline]
    pub unsafe fn EnsureNotOk(this: *mut Self) {
        if Self::ok(this) {
            Helper::HandleInvalidStatusCtorArg(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_tuple_string_CopyableAny {
    #[inline]
    pub unsafe fn EnsureNotOk(this: *mut Self) {
        if Self::ok(this) {
            Helper::HandleInvalidStatusCtorArg(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_tuple_string_string {
    #[inline]
    pub unsafe fn EnsureNotOk(this: *mut Self) {
        if Self::ok(this) {
            Helper::HandleInvalidStatusCtorArg(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_tuple_string {
    #[inline]
    pub unsafe fn EnsureNotOk(this: *mut Self) {
        if Self::ok(this) {
            Helper::HandleInvalidStatusCtorArg(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_4917 {
    #[inline]
    pub unsafe fn EnsureNotOk(this: *mut Self) {
        if Self::ok(this) {
            Helper::HandleInvalidStatusCtorArg(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_tuple_tuple_CopyableAny {
    #[inline]
    pub unsafe fn EnsureNotOk(this: *mut Self) {
        if Self::ok(this) {
            Helper::HandleInvalidStatusCtorArg(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_4cde {
    #[inline]
    pub unsafe fn EnsureNotOk(this: *mut Self) {
        if Self::ok(this) {
            Helper::HandleInvalidStatusCtorArg(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_531b {
    #[inline]
    pub unsafe fn EnsureNotOk(this: *mut Self) {
        if Self::ok(this) {
            Helper::HandleInvalidStatusCtorArg(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_599d {
    #[inline]
    pub unsafe fn EnsureNotOk(this: *mut Self) {
        if Self::ok(this) {
            Helper::HandleInvalidStatusCtorArg(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_ca90 {
    #[inline]
    pub unsafe fn EnsureNotOk(this: *mut Self) {
        if Self::ok(this) {
            Helper::HandleInvalidStatusCtorArg(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_5e16 {
    #[inline]
    pub unsafe fn EnsureNotOk(this: *mut Self) {
        if Self::ok(this) {
            Helper::HandleInvalidStatusCtorArg(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_7948 {
    #[inline]
    pub unsafe fn EnsureNotOk(this: *mut Self) {
        if Self::ok(this) {
            Helper::HandleInvalidStatusCtorArg(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_7c58 {
    #[inline]
    pub unsafe fn EnsureNotOk(this: *mut Self) {
        if Self::ok(this) {
            Helper::HandleInvalidStatusCtorArg(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_6770 {
    #[inline]
    pub unsafe fn EnsureNotOk(this: *mut Self) {
        if Self::ok(this) {
            Helper::HandleInvalidStatusCtorArg(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_tuple_variant_Flag_Flag {
    #[inline]
    pub unsafe fn EnsureNotOk(this: *mut Self) {
        if Self::ok(this) {
            Helper::HandleInvalidStatusCtorArg(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_tuple_vector_i32_i32 {
    #[inline]
    pub unsafe fn EnsureNotOk(this: *mut Self) {
        if Self::ok(this) {
            Helper::HandleInvalidStatusCtorArg(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_tuple_u8_ElementOfImplCorpusType {
    #[inline]
    pub unsafe fn EnsureNotOk(this: *mut Self) {
        if Self::ok(this) {
            Helper::HandleInvalidStatusCtorArg(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_tuple_u32 {
    #[inline]
    pub unsafe fn EnsureNotOk(this: *mut Self) {
        if Self::ok(this) {
            Helper::HandleInvalidStatusCtorArg(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_734c {
    #[inline]
    pub unsafe fn EnsureNotOk(this: *mut Self) {
        if Self::ok(this) {
            Helper::HandleInvalidStatusCtorArg(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_c786 {
    #[inline]
    pub unsafe fn EnsureNotOk(this: *mut Self) {
        if Self::ok(this) {
            Helper::HandleInvalidStatusCtorArg(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_abb2 {
    #[inline]
    pub unsafe fn EnsureNotOk(this: *mut Self) {
        if Self::ok(this) {
            Helper::HandleInvalidStatusCtorArg(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_b605 {
    #[inline]
    pub unsafe fn EnsureNotOk(this: *mut Self) {
        if Self::ok(this) {
            Helper::HandleInvalidStatusCtorArg(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_4951 {
    #[inline]
    pub unsafe fn EnsureNotOk(this: *mut Self) {
        if Self::ok(this) {
            Helper::HandleInvalidStatusCtorArg(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_f295 {
    #[inline]
    pub unsafe fn EnsureNotOk(this: *mut Self) {
        if Self::ok(this) {
            Helper::HandleInvalidStatusCtorArg(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_200a {
    #[inline]
    pub unsafe fn EnsureNotOk(this: *mut Self) {
        if Self::ok(this) {
            Helper::HandleInvalidStatusCtorArg(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_84c3 {
    #[inline]
    pub unsafe fn EnsureNotOk(this: *mut Self) {
        if Self::ok(this) {
            Helper::HandleInvalidStatusCtorArg(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_649a {
    #[inline]
    pub unsafe fn EnsureNotOk(this: *mut Self) {
        if Self::ok(this) {
            Helper::HandleInvalidStatusCtorArg(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_d9f8 {
    #[inline]
    pub unsafe fn EnsureNotOk(this: *mut Self) {
        if Self::ok(this) {
            Helper::HandleInvalidStatusCtorArg(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_a4c0 {
    #[inline]
    pub unsafe fn EnsureNotOk(this: *mut Self) {
        if Self::ok(this) {
            Helper::HandleInvalidStatusCtorArg(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_1348 {
    #[inline]
    pub unsafe fn EnsureNotOk(this: *mut Self) {
        if Self::ok(this) {
            Helper::HandleInvalidStatusCtorArg(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_variant_Flag_Flag {
    #[inline]
    pub unsafe fn EnsureNotOk(this: *mut Self) {
        if Self::ok(this) {
            Helper::HandleInvalidStatusCtorArg(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_vector_Edge {
    #[inline]
    pub unsafe fn EnsureNotOk(this: *mut Self) {
        if Self::ok(this) {
            Helper::HandleInvalidStatusCtorArg(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_vector_i32 {
    #[inline]
    pub unsafe fn EnsureNotOk(this: *mut Self) {
        if Self::ok(this) {
            Helper::HandleInvalidStatusCtorArg(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_vector_string {
    #[inline]
    pub unsafe fn EnsureNotOk(this: *mut Self) {
        if Self::ok(this) {
            Helper::HandleInvalidStatusCtorArg(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_vector_u8 {
    #[inline]
    pub unsafe fn EnsureNotOk(this: *mut Self) {
        if Self::ok(this) {
            Helper::HandleInvalidStatusCtorArg(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_vector_u16 {
    #[inline]
    pub unsafe fn EnsureNotOk(this: *mut Self) {
        if Self::ok(this) {
            Helper::HandleInvalidStatusCtorArg(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_u8 {
    #[inline]
    pub unsafe fn EnsureNotOk(this: *mut Self) {
        if Self::ok(this) {
            Helper::HandleInvalidStatusCtorArg(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_u32 {
    #[inline]
    pub unsafe fn EnsureNotOk(this: *mut Self) {
        if Self::ok(this) {
            Helper::HandleInvalidStatusCtorArg(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_usize {
    #[inline]
    pub unsafe fn EnsureNotOk(this: *mut Self) {
        if Self::ok(this) {
            Helper::HandleInvalidStatusCtorArg(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_u16 {
    #[inline]
    pub unsafe fn EnsureNotOk(this: *mut Self) {
        if Self::ok(this) {
            Helper::HandleInvalidStatusCtorArg(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_Flag {
    #[inline]
    pub unsafe fn EnsureNotOk(this: *mut Self) {
        if Self::ok(this) {
            Helper::HandleInvalidStatusCtorArg(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_RemoteFile_ptr {
    // Construct the value (ie. data_) through placement new with the passed
    // argument.
    #[inline]
    pub unsafe fn MakeValue_LocalRemoteFile_ptr(this: *mut Self, arg: *mut LocalRemoteFile) {
        PlacementNew_RemoteFile_ptr_687c((*this).dummy_() as *mut rt::c_void, arg);
    }
}

impl StatusOrData_optional_string {
    #[inline]
    pub unsafe fn MakeValue_string(this: *mut Self, arg: *mut string) {
        PlacementNew_optional_string_string((*this).dummy_() as *mut rt::c_void, arg);
    }
}

impl StatusOrData_Duration {
    // Construct the status (ie. status_) through placement new with the passed
    // argument.
    #[inline]
    pub unsafe fn MakeStatus(this: *mut Self) { PlacementNew_Status(&raw mut (*this).status_ as *mut rt::c_void); }
}

impl StatusOrData_Time {
    #[inline]
    pub unsafe fn MakeStatus(this: *mut Self) { PlacementNew_Status(&raw mut (*this).status_ as *mut rt::c_void); }
}

impl StatusOrData_bool {
    #[inline]
    pub unsafe fn MakeStatus(this: *mut Self) { PlacementNew_Status(&raw mut (*this).status_ as *mut rt::c_void); }
}

impl StatusOrData_i8 {
    #[inline]
    pub unsafe fn MakeStatus(this: *mut Self) { PlacementNew_Status(&raw mut (*this).status_ as *mut rt::c_void); }
}

impl StatusOrData_f64 {
    #[inline]
    pub unsafe fn MakeStatus(this: *mut Self) { PlacementNew_Status(&raw mut (*this).status_ as *mut rt::c_void); }
}

impl StatusOrData_LocalRemoteFile_ptr {
    #[inline]
    pub unsafe fn MakeStatus(this: *mut Self) { PlacementNew_Status(&raw mut (*this).status_ as *mut rt::c_void); }
}

impl StatusOrData_Configuration {
    #[inline]
    pub unsafe fn MakeStatus(this: *mut Self) { PlacementNew_Status(&raw mut (*this).status_ as *mut rt::c_void); }
}

impl StatusOrData_CopyableAny {
    #[inline]
    pub unsafe fn MakeStatus(this: *mut Self) { PlacementNew_Status(&raw mut (*this).status_ as *mut rt::c_void); }
}

impl StatusOrData_ElementOfImplCorpusType {
    #[inline]
    pub unsafe fn MakeStatus(this: *mut Self) { PlacementNew_Status(&raw mut (*this).status_ as *mut rt::c_void); }
}

impl StatusOrData_InputFileComponents {
    #[inline]
    pub unsafe fn MakeStatus(this: *mut Self) { PlacementNew_Status(&raw mut (*this).status_ as *mut rt::c_void); }
}

impl StatusOrData_RemoteFile_ptr {
    #[inline]
    pub unsafe fn MakeStatus(this: *mut Self) { PlacementNew_Status(&raw mut (*this).status_ as *mut rt::c_void); }

    #[inline]
    pub unsafe fn MakeStatus_Status(this: *mut Self, args: *mut Status) {
        PlacementNew_Status_Status(&raw mut (*this).status_ as *mut rt::c_void, args);
    }
}

impl StatusOrData_TimeBudgetType {
    #[inline]
    pub unsafe fn MakeStatus(this: *mut Self) { PlacementNew_Status(&raw mut (*this).status_ as *mut rt::c_void); }
}

impl StatusOrData_ASTNode {
    #[inline]
    pub unsafe fn MakeStatus(this: *mut Self) { PlacementNew_Status(&raw mut (*this).status_ as *mut rt::c_void); }
}

impl StatusOrData_i32 {
    #[inline]
    pub unsafe fn MakeStatus(this: *mut Self) { PlacementNew_Status(&raw mut (*this).status_ as *mut rt::c_void); }
}

impl StatusOrData_isize {
    #[inline]
    pub unsafe fn MakeStatus(this: *mut Self) { PlacementNew_Status(&raw mut (*this).status_ as *mut rt::c_void); }
}

impl StatusOrData_array_i32_4 {
    #[inline]
    pub unsafe fn MakeStatus(this: *mut Self) { PlacementNew_Status(&raw mut (*this).status_ as *mut rt::c_void); }
}

impl StatusOrData_array_u8_16 {
    #[inline]
    pub unsafe fn MakeStatus(this: *mut Self) { PlacementNew_Status(&raw mut (*this).status_ as *mut rt::c_void); }
}

impl StatusOrData_list_CopyableAny {
    #[inline]
    pub unsafe fn MakeStatus(this: *mut Self) { PlacementNew_Status(&raw mut (*this).status_ as *mut rt::c_void); }
}

impl StatusOrData_list_ElementOfImplCorpusType {
    #[inline]
    pub unsafe fn MakeStatus(this: *mut Self) { PlacementNew_Status(&raw mut (*this).status_ as *mut rt::c_void); }
}

impl StatusOrData_list_i32 {
    #[inline]
    pub unsafe fn MakeStatus(this: *mut Self) { PlacementNew_Status(&raw mut (*this).status_ as *mut rt::c_void); }
}

impl StatusOrData_list_tuple_i8 {
    #[inline]
    pub unsafe fn MakeStatus(this: *mut Self) { PlacementNew_Status(&raw mut (*this).status_ as *mut rt::c_void); }
}

impl StatusOrData_e9d9 {
    #[inline]
    pub unsafe fn MakeStatus(this: *mut Self) { PlacementNew_Status(&raw mut (*this).status_ as *mut rt::c_void); }
}

impl StatusOrData_8bf5 {
    #[inline]
    pub unsafe fn MakeStatus(this: *mut Self) { PlacementNew_Status(&raw mut (*this).status_ as *mut rt::c_void); }
}

impl StatusOrData_a33b {
    #[inline]
    pub unsafe fn MakeStatus(this: *mut Self) { PlacementNew_Status(&raw mut (*this).status_ as *mut rt::c_void); }
}

impl StatusOrData_list_tuple_string_CopyableAny {
    #[inline]
    pub unsafe fn MakeStatus(this: *mut Self) { PlacementNew_Status(&raw mut (*this).status_ as *mut rt::c_void); }
}

impl StatusOrData_1883 {
    #[inline]
    pub unsafe fn MakeStatus(this: *mut Self) { PlacementNew_Status(&raw mut (*this).status_ as *mut rt::c_void); }
}

impl StatusOrData_3adf {
    #[inline]
    pub unsafe fn MakeStatus(this: *mut Self) { PlacementNew_Status(&raw mut (*this).status_ as *mut rt::c_void); }
}

impl StatusOrData_8ff4 {
    #[inline]
    pub unsafe fn MakeStatus(this: *mut Self) { PlacementNew_Status(&raw mut (*this).status_ as *mut rt::c_void); }
}

impl StatusOrData_4fe9 {
    #[inline]
    pub unsafe fn MakeStatus(this: *mut Self) { PlacementNew_Status(&raw mut (*this).status_ as *mut rt::c_void); }
}

impl StatusOrData_0fc0 {
    #[inline]
    pub unsafe fn MakeStatus(this: *mut Self) { PlacementNew_Status(&raw mut (*this).status_ as *mut rt::c_void); }
}

impl StatusOrData_ef8a {
    #[inline]
    pub unsafe fn MakeStatus(this: *mut Self) { PlacementNew_Status(&raw mut (*this).status_ as *mut rt::c_void); }
}

impl StatusOrData_optional_string {
    #[inline]
    pub unsafe fn MakeStatus(this: *mut Self) { PlacementNew_Status(&raw mut (*this).status_ as *mut rt::c_void); }

    #[inline]
    pub unsafe fn MakeStatus_Status(this: *mut Self, args: *mut Status) {
        PlacementNew_Status_Status(&raw mut (*this).status_ as *mut rt::c_void, args);
    }
}

impl StatusOrData_string {
    #[inline]
    pub unsafe fn MakeStatus(this: *mut Self) { PlacementNew_Status(&raw mut (*this).status_ as *mut rt::c_void); }
}

impl StatusOrData_string_view {
    #[inline]
    pub unsafe fn MakeStatus(this: *mut Self) { PlacementNew_Status(&raw mut (*this).status_ as *mut rt::c_void); }
}

impl StatusOrData_tuple_bool {
    #[inline]
    pub unsafe fn MakeStatus(this: *mut Self) { PlacementNew_Status(&raw mut (*this).status_ as *mut rt::c_void); }
}

impl StatusOrData_tuple_i8 {
    #[inline]
    pub unsafe fn MakeStatus(this: *mut Self) { PlacementNew_Status(&raw mut (*this).status_ as *mut rt::c_void); }
}

impl StatusOrData_tuple_f64 {
    #[inline]
    pub unsafe fn MakeStatus(this: *mut Self) { PlacementNew_Status(&raw mut (*this).status_ as *mut rt::c_void); }
}

impl StatusOrData_22d6 {
    #[inline]
    pub unsafe fn MakeStatus(this: *mut Self) { PlacementNew_Status(&raw mut (*this).status_ as *mut rt::c_void); }
}

impl StatusOrData_61d8 {
    #[inline]
    pub unsafe fn MakeStatus(this: *mut Self) { PlacementNew_Status(&raw mut (*this).status_ as *mut rt::c_void); }
}

impl StatusOrData_tuple_CopyableAny_CopyableAny {
    #[inline]
    pub unsafe fn MakeStatus(this: *mut Self) { PlacementNew_Status(&raw mut (*this).status_ as *mut rt::c_void); }
}

impl StatusOrData_tuple_CopyableAny {
    #[inline]
    pub unsafe fn MakeStatus(this: *mut Self) { PlacementNew_Status(&raw mut (*this).status_ as *mut rt::c_void); }
}

impl StatusOrData_54e9 {
    #[inline]
    pub unsafe fn MakeStatus(this: *mut Self) { PlacementNew_Status(&raw mut (*this).status_ as *mut rt::c_void); }
}

impl StatusOrData_d33b {
    #[inline]
    pub unsafe fn MakeStatus(this: *mut Self) { PlacementNew_Status(&raw mut (*this).status_ as *mut rt::c_void); }
}

impl StatusOrData_02ea {
    #[inline]
    pub unsafe fn MakeStatus(this: *mut Self) { PlacementNew_Status(&raw mut (*this).status_ as *mut rt::c_void); }
}

impl StatusOrData_2ad4 {
    #[inline]
    pub unsafe fn MakeStatus(this: *mut Self) { PlacementNew_Status(&raw mut (*this).status_ as *mut rt::c_void); }
}

impl StatusOrData_93ba {
    #[inline]
    pub unsafe fn MakeStatus(this: *mut Self) { PlacementNew_Status(&raw mut (*this).status_ as *mut rt::c_void); }
}

impl StatusOrData_0887 {
    #[inline]
    pub unsafe fn MakeStatus(this: *mut Self) { PlacementNew_Status(&raw mut (*this).status_ as *mut rt::c_void); }
}

impl StatusOrData_1829 {
    #[inline]
    pub unsafe fn MakeStatus(this: *mut Self) { PlacementNew_Status(&raw mut (*this).status_ as *mut rt::c_void); }
}

impl StatusOrData_a675 {
    #[inline]
    pub unsafe fn MakeStatus(this: *mut Self) { PlacementNew_Status(&raw mut (*this).status_ as *mut rt::c_void); }
}

impl StatusOrData_7b8a {
    #[inline]
    pub unsafe fn MakeStatus(this: *mut Self) { PlacementNew_Status(&raw mut (*this).status_ as *mut rt::c_void); }
}

impl StatusOrData_tuple_ElementOfImplCorpusType_u8 {
    #[inline]
    pub unsafe fn MakeStatus(this: *mut Self) { PlacementNew_Status(&raw mut (*this).status_ as *mut rt::c_void); }
}

impl StatusOrData_tuple_ElementOfImplCorpusType {
    #[inline]
    pub unsafe fn MakeStatus(this: *mut Self) { PlacementNew_Status(&raw mut (*this).status_ as *mut rt::c_void); }
}

impl StatusOrData_d8f2 {
    #[inline]
    pub unsafe fn MakeStatus(this: *mut Self) { PlacementNew_Status(&raw mut (*this).status_ as *mut rt::c_void); }
}

impl StatusOrData_tuple_i32_i32_tuple_i32 {
    #[inline]
    pub unsafe fn MakeStatus(this: *mut Self) { PlacementNew_Status(&raw mut (*this).status_ as *mut rt::c_void); }
}

impl StatusOrData_tuple_i32_i32_vector_u8_bool {
    #[inline]
    pub unsafe fn MakeStatus(this: *mut Self) { PlacementNew_Status(&raw mut (*this).status_ as *mut rt::c_void); }
}

impl StatusOrData_tuple_i32_i32_vector_u8 {
    #[inline]
    pub unsafe fn MakeStatus(this: *mut Self) { PlacementNew_Status(&raw mut (*this).status_ as *mut rt::c_void); }
}

impl StatusOrData_tuple_i32 {
    #[inline]
    pub unsafe fn MakeStatus(this: *mut Self) { PlacementNew_Status(&raw mut (*this).status_ as *mut rt::c_void); }
}

impl StatusOrData_tuple_array_i32_4 {
    #[inline]
    pub unsafe fn MakeStatus(this: *mut Self) { PlacementNew_Status(&raw mut (*this).status_ as *mut rt::c_void); }
}

impl StatusOrData_tuple_list_CopyableAny {
    #[inline]
    pub unsafe fn MakeStatus(this: *mut Self) { PlacementNew_Status(&raw mut (*this).status_ as *mut rt::c_void); }
}

impl StatusOrData_tuple_list_i32_list_i32 {
    #[inline]
    pub unsafe fn MakeStatus(this: *mut Self) { PlacementNew_Status(&raw mut (*this).status_ as *mut rt::c_void); }
}

impl StatusOrData_b75c {
    #[inline]
    pub unsafe fn MakeStatus(this: *mut Self) { PlacementNew_Status(&raw mut (*this).status_ as *mut rt::c_void); }
}

impl StatusOrData_38c8 {
    #[inline]
    pub unsafe fn MakeStatus(this: *mut Self) { PlacementNew_Status(&raw mut (*this).status_ as *mut rt::c_void); }
}

impl StatusOrData_2152 {
    #[inline]
    pub unsafe fn MakeStatus(this: *mut Self) { PlacementNew_Status(&raw mut (*this).status_ as *mut rt::c_void); }
}

impl StatusOrData_a861 {
    #[inline]
    pub unsafe fn MakeStatus(this: *mut Self) { PlacementNew_Status(&raw mut (*this).status_ as *mut rt::c_void); }
}

impl StatusOrData_da2f {
    #[inline]
    pub unsafe fn MakeStatus(this: *mut Self) { PlacementNew_Status(&raw mut (*this).status_ as *mut rt::c_void); }
}

impl StatusOrData_61c5 {
    #[inline]
    pub unsafe fn MakeStatus(this: *mut Self) { PlacementNew_Status(&raw mut (*this).status_ as *mut rt::c_void); }
}

impl StatusOrData_8bd2 {
    #[inline]
    pub unsafe fn MakeStatus(this: *mut Self) { PlacementNew_Status(&raw mut (*this).status_ as *mut rt::c_void); }
}

impl StatusOrData_tuple_string_CopyableAny {
    #[inline]
    pub unsafe fn MakeStatus(this: *mut Self) { PlacementNew_Status(&raw mut (*this).status_ as *mut rt::c_void); }
}

impl StatusOrData_tuple_string_string {
    #[inline]
    pub unsafe fn MakeStatus(this: *mut Self) { PlacementNew_Status(&raw mut (*this).status_ as *mut rt::c_void); }
}

impl StatusOrData_tuple_string {
    #[inline]
    pub unsafe fn MakeStatus(this: *mut Self) { PlacementNew_Status(&raw mut (*this).status_ as *mut rt::c_void); }
}

impl StatusOrData_4917 {
    #[inline]
    pub unsafe fn MakeStatus(this: *mut Self) { PlacementNew_Status(&raw mut (*this).status_ as *mut rt::c_void); }
}

impl StatusOrData_tuple_tuple_CopyableAny {
    #[inline]
    pub unsafe fn MakeStatus(this: *mut Self) { PlacementNew_Status(&raw mut (*this).status_ as *mut rt::c_void); }
}

impl StatusOrData_4cde {
    #[inline]
    pub unsafe fn MakeStatus(this: *mut Self) { PlacementNew_Status(&raw mut (*this).status_ as *mut rt::c_void); }
}

impl StatusOrData_531b {
    #[inline]
    pub unsafe fn MakeStatus(this: *mut Self) { PlacementNew_Status(&raw mut (*this).status_ as *mut rt::c_void); }
}

impl StatusOrData_599d {
    #[inline]
    pub unsafe fn MakeStatus(this: *mut Self) { PlacementNew_Status(&raw mut (*this).status_ as *mut rt::c_void); }
}

impl StatusOrData_ca90 {
    #[inline]
    pub unsafe fn MakeStatus(this: *mut Self) { PlacementNew_Status(&raw mut (*this).status_ as *mut rt::c_void); }
}

impl StatusOrData_5e16 {
    #[inline]
    pub unsafe fn MakeStatus(this: *mut Self) { PlacementNew_Status(&raw mut (*this).status_ as *mut rt::c_void); }
}

impl StatusOrData_7948 {
    #[inline]
    pub unsafe fn MakeStatus(this: *mut Self) { PlacementNew_Status(&raw mut (*this).status_ as *mut rt::c_void); }
}

impl StatusOrData_7c58 {
    #[inline]
    pub unsafe fn MakeStatus(this: *mut Self) { PlacementNew_Status(&raw mut (*this).status_ as *mut rt::c_void); }
}

impl StatusOrData_6770 {
    #[inline]
    pub unsafe fn MakeStatus(this: *mut Self) { PlacementNew_Status(&raw mut (*this).status_ as *mut rt::c_void); }
}

impl StatusOrData_tuple_variant_Flag_Flag {
    #[inline]
    pub unsafe fn MakeStatus(this: *mut Self) { PlacementNew_Status(&raw mut (*this).status_ as *mut rt::c_void); }
}

impl StatusOrData_tuple_vector_i32_i32 {
    #[inline]
    pub unsafe fn MakeStatus(this: *mut Self) { PlacementNew_Status(&raw mut (*this).status_ as *mut rt::c_void); }
}

impl StatusOrData_tuple_u8_ElementOfImplCorpusType {
    #[inline]
    pub unsafe fn MakeStatus(this: *mut Self) { PlacementNew_Status(&raw mut (*this).status_ as *mut rt::c_void); }
}

impl StatusOrData_tuple_u32 {
    #[inline]
    pub unsafe fn MakeStatus(this: *mut Self) { PlacementNew_Status(&raw mut (*this).status_ as *mut rt::c_void); }
}

impl StatusOrData_734c {
    #[inline]
    pub unsafe fn MakeStatus(this: *mut Self) { PlacementNew_Status(&raw mut (*this).status_ as *mut rt::c_void); }
}

impl StatusOrData_c786 {
    #[inline]
    pub unsafe fn MakeStatus(this: *mut Self) { PlacementNew_Status(&raw mut (*this).status_ as *mut rt::c_void); }
}

impl StatusOrData_abb2 {
    #[inline]
    pub unsafe fn MakeStatus(this: *mut Self) { PlacementNew_Status(&raw mut (*this).status_ as *mut rt::c_void); }
}

impl StatusOrData_b605 {
    #[inline]
    pub unsafe fn MakeStatus(this: *mut Self) { PlacementNew_Status(&raw mut (*this).status_ as *mut rt::c_void); }
}

impl StatusOrData_4951 {
    #[inline]
    pub unsafe fn MakeStatus(this: *mut Self) { PlacementNew_Status(&raw mut (*this).status_ as *mut rt::c_void); }
}

impl StatusOrData_f295 {
    #[inline]
    pub unsafe fn MakeStatus(this: *mut Self) { PlacementNew_Status(&raw mut (*this).status_ as *mut rt::c_void); }
}

impl StatusOrData_200a {
    #[inline]
    pub unsafe fn MakeStatus(this: *mut Self) { PlacementNew_Status(&raw mut (*this).status_ as *mut rt::c_void); }
}

impl StatusOrData_84c3 {
    #[inline]
    pub unsafe fn MakeStatus(this: *mut Self) { PlacementNew_Status(&raw mut (*this).status_ as *mut rt::c_void); }
}

impl StatusOrData_649a {
    #[inline]
    pub unsafe fn MakeStatus(this: *mut Self) { PlacementNew_Status(&raw mut (*this).status_ as *mut rt::c_void); }
}

impl StatusOrData_d9f8 {
    #[inline]
    pub unsafe fn MakeStatus(this: *mut Self) { PlacementNew_Status(&raw mut (*this).status_ as *mut rt::c_void); }
}

impl StatusOrData_a4c0 {
    #[inline]
    pub unsafe fn MakeStatus(this: *mut Self) { PlacementNew_Status(&raw mut (*this).status_ as *mut rt::c_void); }
}

impl StatusOrData_1348 {
    #[inline]
    pub unsafe fn MakeStatus(this: *mut Self) { PlacementNew_Status(&raw mut (*this).status_ as *mut rt::c_void); }
}

impl StatusOrData_variant_Flag_Flag {
    #[inline]
    pub unsafe fn MakeStatus(this: *mut Self) { PlacementNew_Status(&raw mut (*this).status_ as *mut rt::c_void); }
}

impl StatusOrData_vector_Edge {
    #[inline]
    pub unsafe fn MakeStatus(this: *mut Self) { PlacementNew_Status(&raw mut (*this).status_ as *mut rt::c_void); }
}

impl StatusOrData_vector_i32 {
    #[inline]
    pub unsafe fn MakeStatus(this: *mut Self) { PlacementNew_Status(&raw mut (*this).status_ as *mut rt::c_void); }
}

impl StatusOrData_vector_string {
    #[inline]
    pub unsafe fn MakeStatus(this: *mut Self) { PlacementNew_Status(&raw mut (*this).status_ as *mut rt::c_void); }
}

impl StatusOrData_vector_u8 {
    #[inline]
    pub unsafe fn MakeStatus(this: *mut Self) { PlacementNew_Status(&raw mut (*this).status_ as *mut rt::c_void); }
}

impl StatusOrData_vector_u16 {
    #[inline]
    pub unsafe fn MakeStatus(this: *mut Self) { PlacementNew_Status(&raw mut (*this).status_ as *mut rt::c_void); }
}

impl StatusOrData_u8 {
    #[inline]
    pub unsafe fn MakeStatus(this: *mut Self) { PlacementNew_Status(&raw mut (*this).status_ as *mut rt::c_void); }
}

impl StatusOrData_u32 {
    #[inline]
    pub unsafe fn MakeStatus(this: *mut Self) { PlacementNew_Status(&raw mut (*this).status_ as *mut rt::c_void); }
}

impl StatusOrData_usize {
    #[inline]
    pub unsafe fn MakeStatus(this: *mut Self) { PlacementNew_Status(&raw mut (*this).status_ as *mut rt::c_void); }
}

impl StatusOrData_u16 {
    #[inline]
    pub unsafe fn MakeStatus(this: *mut Self) { PlacementNew_Status(&raw mut (*this).status_ as *mut rt::c_void); }
}

impl StatusOrData_Flag {
    #[inline]
    pub unsafe fn MakeStatus(this: *mut Self) { PlacementNew_Status(&raw mut (*this).status_ as *mut rt::c_void); }
}

impl StatusOrData_string_view {
    #[inline]
    pub unsafe fn ValueOrImpl_i8_array_ref(this: *const Self, default_value: *const [i8; 16]) -> string_view {
        if Self::ok(this) {
            return (*this).data_;
        }
        string_view::__Cr_new_i8_ptr_1bb49(default_value as *const i8)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorBase_Duration {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorBase_bool {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorBase_i8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorBase_f64 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorBase_CopyableAny {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorBase_ElementOfImplCorpusType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorBase_InputFileComponents {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorBase_RemoteFile_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorBase_TimeBudgetType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorBase_ASTNode {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorBase_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorBase_array_i32_4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorBase_array_u8_16 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorBase_list_CopyableAny {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorBase_list_ElementOfImplCorpusType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorBase_list_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorBase_list_tuple_i8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorBase_45c4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorBase_d53a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorBase_6d0a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorBase_list_tuple_string_CopyableAny {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorBase_9e0e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorBase_9fca {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorBase_f41c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorBase_9d0c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorBase_cddd {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorBase_0193 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorBase_optional_string {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorBase_string {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorBase_tuple_bool {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorBase_tuple_i8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorBase_tuple_f64 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorBase_011f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorBase_a92a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorBase_tuple_CopyableAny_CopyableAny {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorBase_tuple_CopyableAny {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorBase_4391 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorBase_8408 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorBase_d131 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorBase_2579 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorBase_243f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorBase_dff0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorBase_b225 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorBase_8a88 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorBase_9c3d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorBase_tuple_ElementOfImplCorpusType_u8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorBase_tuple_ElementOfImplCorpusType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorBase_d4df {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorBase_tuple_i32_i32_tuple_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorBase_tuple_i32_i32_vector_u8_bool {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorBase_tuple_i32_i32_vector_u8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorBase_tuple_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorBase_tuple_array_i32_4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorBase_tuple_list_CopyableAny {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorBase_tuple_list_i32_list_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorBase_b526 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorBase_ce31 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorBase_9ab4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorBase_eba3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorBase_0dc7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorBase_90a5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorBase_9059 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorBase_tuple_string_CopyableAny {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorBase_tuple_string_string {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorBase_tuple_string {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorBase_8ba7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorBase_tuple_tuple_CopyableAny {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorBase_f7c8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorBase_0895 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorBase_703e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorBase_f496 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorBase_86a9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorBase_70f3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorBase_9d40 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorBase_a996 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorBase_tuple_variant_Flag_Flag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorBase_tuple_vector_i32_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorBase_tuple_u8_ElementOfImplCorpusType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorBase_tuple_u32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorBase_31ac {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorBase_1cee {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorBase_8639 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorBase_f48d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorBase_4498 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorBase_b5ba {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorBase_605c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorBase_af70 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorBase_bf3b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorBase_c479 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorBase_d81c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorBase_f409 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorBase_variant_Flag_Flag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorBase_vector_Edge {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorBase_vector_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorBase_vector_string {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorBase_vector_u8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorBase_vector_u16 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorBase_u8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorBase_u32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorBase_usize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorBase_u16 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperatorBase_Flag {
    pub _empty: u8,
}

impl OperatorBase_string {
    #[inline]
    pub unsafe fn self__const(this: *const Self) -> *const StatusOr_string { this as *const StatusOr_string }
}

impl OperatorBase_Duration {
    #[inline]
    pub unsafe fn self_(this: *mut Self) -> *mut StatusOr_Duration { this as *mut StatusOr_Duration }
}

impl OperatorBase_bool {
    #[inline]
    pub unsafe fn self_(this: *mut Self) -> *mut StatusOr_bool { this as *mut StatusOr_bool }
}

impl OperatorBase_i8 {
    #[inline]
    pub unsafe fn self_(this: *mut Self) -> *mut StatusOr_i8 { this as *mut StatusOr_i8 }
}

impl OperatorBase_f64 {
    #[inline]
    pub unsafe fn self_(this: *mut Self) -> *mut StatusOr_f64 { this as *mut StatusOr_f64 }
}

impl OperatorBase_CopyableAny {
    #[inline]
    pub unsafe fn self_(this: *mut Self) -> *mut StatusOr_CopyableAny { this as *mut StatusOr_CopyableAny }
}

impl OperatorBase_ElementOfImplCorpusType {
    #[inline]
    pub unsafe fn self_(this: *mut Self) -> *mut StatusOr_ElementOfImplCorpusType {
        this as *mut StatusOr_ElementOfImplCorpusType
    }
}

impl OperatorBase_InputFileComponents {
    #[inline]
    pub unsafe fn self_(this: *mut Self) -> *mut StatusOr_InputFileComponents {
        this as *mut StatusOr_InputFileComponents
    }
}

impl OperatorBase_RemoteFile_ptr {
    #[inline]
    pub unsafe fn self_(this: *mut Self) -> *mut StatusOr_RemoteFile_ptr { this as *mut StatusOr_RemoteFile_ptr }
}

impl OperatorBase_TimeBudgetType {
    #[inline]
    pub unsafe fn self_(this: *mut Self) -> *mut StatusOr_TimeBudgetType { this as *mut StatusOr_TimeBudgetType }
}

impl OperatorBase_ASTNode {
    #[inline]
    pub unsafe fn self_(this: *mut Self) -> *mut StatusOr_ASTNode { this as *mut StatusOr_ASTNode }
}

impl OperatorBase_i32 {
    #[inline]
    pub unsafe fn self_(this: *mut Self) -> *mut StatusOr_i32 { this as *mut StatusOr_i32 }
}

impl OperatorBase_array_i32_4 {
    #[inline]
    pub unsafe fn self_(this: *mut Self) -> *mut StatusOr_array_i32_4 { this as *mut StatusOr_array_i32_4 }
}

impl OperatorBase_array_u8_16 {
    #[inline]
    pub unsafe fn self_(this: *mut Self) -> *mut StatusOr_array_u8_16 { this as *mut StatusOr_array_u8_16 }
}

impl OperatorBase_list_CopyableAny {
    #[inline]
    pub unsafe fn self_(this: *mut Self) -> *mut StatusOr_list_CopyableAny { this as *mut StatusOr_list_CopyableAny }
}

impl OperatorBase_list_ElementOfImplCorpusType {
    #[inline]
    pub unsafe fn self_(this: *mut Self) -> *mut StatusOr_list_ElementOfImplCorpusType {
        this as *mut StatusOr_list_ElementOfImplCorpusType
    }
}

impl OperatorBase_list_i32 {
    #[inline]
    pub unsafe fn self_(this: *mut Self) -> *mut StatusOr_list_i32 { this as *mut StatusOr_list_i32 }
}

impl OperatorBase_list_tuple_i8 {
    #[inline]
    pub unsafe fn self_(this: *mut Self) -> *mut StatusOr_list_tuple_i8 { this as *mut StatusOr_list_tuple_i8 }
}

impl OperatorBase_45c4 {
    #[inline]
    pub unsafe fn self_(this: *mut Self) -> *mut StatusOr_47b1 { this as *mut StatusOr_47b1 }
}

impl OperatorBase_d53a {
    #[inline]
    pub unsafe fn self_(this: *mut Self) -> *mut StatusOr_4c5d { this as *mut StatusOr_4c5d }
}

impl OperatorBase_6d0a {
    #[inline]
    pub unsafe fn self_(this: *mut Self) -> *mut StatusOr_3c9e { this as *mut StatusOr_3c9e }
}

impl OperatorBase_list_tuple_string_CopyableAny {
    #[inline]
    pub unsafe fn self_(this: *mut Self) -> *mut StatusOr_list_tuple_string_CopyableAny {
        this as *mut StatusOr_list_tuple_string_CopyableAny
    }
}

impl OperatorBase_9e0e {
    #[inline]
    pub unsafe fn self_(this: *mut Self) -> *mut StatusOr_abb4 { this as *mut StatusOr_abb4 }
}

impl OperatorBase_9fca {
    #[inline]
    pub unsafe fn self_(this: *mut Self) -> *mut StatusOr_bba2 { this as *mut StatusOr_bba2 }
}

impl OperatorBase_f41c {
    #[inline]
    pub unsafe fn self_(this: *mut Self) -> *mut StatusOr_66a2 { this as *mut StatusOr_66a2 }
}

impl OperatorBase_9d0c {
    #[inline]
    pub unsafe fn self_(this: *mut Self) -> *mut StatusOr_bd8f { this as *mut StatusOr_bd8f }
}

impl OperatorBase_cddd {
    #[inline]
    pub unsafe fn self_(this: *mut Self) -> *mut StatusOr_bec1 { this as *mut StatusOr_bec1 }
}

impl OperatorBase_0193 {
    #[inline]
    pub unsafe fn self_(this: *mut Self) -> *mut StatusOr_81aa { this as *mut StatusOr_81aa }
}

impl OperatorBase_optional_string {
    #[inline]
    pub unsafe fn self_(this: *mut Self) -> *mut StatusOr_optional_string { this as *mut StatusOr_optional_string }
}

impl OperatorBase_string {
    #[inline]
    pub unsafe fn self_(this: *mut Self) -> *mut StatusOr_string { this as *mut StatusOr_string }
}

impl OperatorBase_tuple_bool {
    #[inline]
    pub unsafe fn self_(this: *mut Self) -> *mut StatusOr_tuple_bool { this as *mut StatusOr_tuple_bool }
}

impl OperatorBase_tuple_i8 {
    #[inline]
    pub unsafe fn self_(this: *mut Self) -> *mut StatusOr_tuple_i8 { this as *mut StatusOr_tuple_i8 }
}

impl OperatorBase_tuple_f64 {
    #[inline]
    pub unsafe fn self_(this: *mut Self) -> *mut StatusOr_tuple_f64 { this as *mut StatusOr_tuple_f64 }
}

impl OperatorBase_011f {
    #[inline]
    pub unsafe fn self_(this: *mut Self) -> *mut StatusOr_2655 { this as *mut StatusOr_2655 }
}

impl OperatorBase_a92a {
    #[inline]
    pub unsafe fn self_(this: *mut Self) -> *mut StatusOr_4dbb { this as *mut StatusOr_4dbb }
}

impl OperatorBase_tuple_CopyableAny_CopyableAny {
    #[inline]
    pub unsafe fn self_(this: *mut Self) -> *mut StatusOr_tuple_CopyableAny_CopyableAny {
        this as *mut StatusOr_tuple_CopyableAny_CopyableAny
    }
}

impl OperatorBase_tuple_CopyableAny {
    #[inline]
    pub unsafe fn self_(this: *mut Self) -> *mut StatusOr_tuple_CopyableAny { this as *mut StatusOr_tuple_CopyableAny }
}

impl OperatorBase_4391 {
    #[inline]
    pub unsafe fn self_(this: *mut Self) -> *mut StatusOr_e147 { this as *mut StatusOr_e147 }
}

impl OperatorBase_8408 {
    #[inline]
    pub unsafe fn self_(this: *mut Self) -> *mut StatusOr_103a { this as *mut StatusOr_103a }
}

impl OperatorBase_d131 {
    #[inline]
    pub unsafe fn self_(this: *mut Self) -> *mut StatusOr_3fb6 { this as *mut StatusOr_3fb6 }
}

impl OperatorBase_2579 {
    #[inline]
    pub unsafe fn self_(this: *mut Self) -> *mut StatusOr_6ff8 { this as *mut StatusOr_6ff8 }
}

impl OperatorBase_243f {
    #[inline]
    pub unsafe fn self_(this: *mut Self) -> *mut StatusOr_8702 { this as *mut StatusOr_8702 }
}

impl OperatorBase_dff0 {
    #[inline]
    pub unsafe fn self_(this: *mut Self) -> *mut StatusOr_cd92 { this as *mut StatusOr_cd92 }
}

impl OperatorBase_b225 {
    #[inline]
    pub unsafe fn self_(this: *mut Self) -> *mut StatusOr_f401 { this as *mut StatusOr_f401 }
}

impl OperatorBase_8a88 {
    #[inline]
    pub unsafe fn self_(this: *mut Self) -> *mut StatusOr_6f44 { this as *mut StatusOr_6f44 }
}

impl OperatorBase_9c3d {
    #[inline]
    pub unsafe fn self_(this: *mut Self) -> *mut StatusOr_e584 { this as *mut StatusOr_e584 }
}

impl OperatorBase_tuple_ElementOfImplCorpusType_u8 {
    #[inline]
    pub unsafe fn self_(this: *mut Self) -> *mut StatusOr_tuple_ElementOfImplCorpusType_u8 {
        this as *mut StatusOr_tuple_ElementOfImplCorpusType_u8
    }
}

impl OperatorBase_tuple_ElementOfImplCorpusType {
    #[inline]
    pub unsafe fn self_(this: *mut Self) -> *mut StatusOr_tuple_ElementOfImplCorpusType {
        this as *mut StatusOr_tuple_ElementOfImplCorpusType
    }
}

impl OperatorBase_d4df {
    #[inline]
    pub unsafe fn self_(this: *mut Self) -> *mut StatusOr_84ae { this as *mut StatusOr_84ae }
}

impl OperatorBase_tuple_i32_i32_tuple_i32 {
    #[inline]
    pub unsafe fn self_(this: *mut Self) -> *mut StatusOr_tuple_i32_i32_tuple_i32 {
        this as *mut StatusOr_tuple_i32_i32_tuple_i32
    }
}

impl OperatorBase_tuple_i32_i32_vector_u8_bool {
    #[inline]
    pub unsafe fn self_(this: *mut Self) -> *mut StatusOr_tuple_i32_i32_vector_u8_bool {
        this as *mut StatusOr_tuple_i32_i32_vector_u8_bool
    }
}

impl OperatorBase_tuple_i32_i32_vector_u8 {
    #[inline]
    pub unsafe fn self_(this: *mut Self) -> *mut StatusOr_tuple_i32_i32_vector_u8 {
        this as *mut StatusOr_tuple_i32_i32_vector_u8
    }
}

impl OperatorBase_tuple_i32 {
    #[inline]
    pub unsafe fn self_(this: *mut Self) -> *mut StatusOr_tuple_i32 { this as *mut StatusOr_tuple_i32 }
}

impl OperatorBase_tuple_array_i32_4 {
    #[inline]
    pub unsafe fn self_(this: *mut Self) -> *mut StatusOr_tuple_array_i32_4 { this as *mut StatusOr_tuple_array_i32_4 }
}

impl OperatorBase_tuple_list_CopyableAny {
    #[inline]
    pub unsafe fn self_(this: *mut Self) -> *mut StatusOr_tuple_list_CopyableAny {
        this as *mut StatusOr_tuple_list_CopyableAny
    }
}

impl OperatorBase_tuple_list_i32_list_i32 {
    #[inline]
    pub unsafe fn self_(this: *mut Self) -> *mut StatusOr_tuple_list_i32_list_i32 {
        this as *mut StatusOr_tuple_list_i32_list_i32
    }
}

impl OperatorBase_b526 {
    #[inline]
    pub unsafe fn self_(this: *mut Self) -> *mut StatusOr_7747 { this as *mut StatusOr_7747 }
}

impl OperatorBase_ce31 {
    #[inline]
    pub unsafe fn self_(this: *mut Self) -> *mut StatusOr_1a1c { this as *mut StatusOr_1a1c }
}

impl OperatorBase_9ab4 {
    #[inline]
    pub unsafe fn self_(this: *mut Self) -> *mut StatusOr_f579 { this as *mut StatusOr_f579 }
}

impl OperatorBase_eba3 {
    #[inline]
    pub unsafe fn self_(this: *mut Self) -> *mut StatusOr_ddc9 { this as *mut StatusOr_ddc9 }
}

impl OperatorBase_0dc7 {
    #[inline]
    pub unsafe fn self_(this: *mut Self) -> *mut StatusOr_d821 { this as *mut StatusOr_d821 }
}

impl OperatorBase_90a5 {
    #[inline]
    pub unsafe fn self_(this: *mut Self) -> *mut StatusOr_bae4 { this as *mut StatusOr_bae4 }
}

impl OperatorBase_9059 {
    #[inline]
    pub unsafe fn self_(this: *mut Self) -> *mut StatusOr_6a39 { this as *mut StatusOr_6a39 }
}

impl OperatorBase_tuple_string_CopyableAny {
    #[inline]
    pub unsafe fn self_(this: *mut Self) -> *mut StatusOr_tuple_string_CopyableAny {
        this as *mut StatusOr_tuple_string_CopyableAny
    }
}

impl OperatorBase_tuple_string_string {
    #[inline]
    pub unsafe fn self_(this: *mut Self) -> *mut StatusOr_tuple_string_string {
        this as *mut StatusOr_tuple_string_string
    }
}

impl OperatorBase_tuple_string {
    #[inline]
    pub unsafe fn self_(this: *mut Self) -> *mut StatusOr_tuple_string { this as *mut StatusOr_tuple_string }
}

impl OperatorBase_8ba7 {
    #[inline]
    pub unsafe fn self_(this: *mut Self) -> *mut StatusOr_6dbf { this as *mut StatusOr_6dbf }
}

impl OperatorBase_tuple_tuple_CopyableAny {
    #[inline]
    pub unsafe fn self_(this: *mut Self) -> *mut StatusOr_tuple_tuple_CopyableAny {
        this as *mut StatusOr_tuple_tuple_CopyableAny
    }
}

impl OperatorBase_f7c8 {
    #[inline]
    pub unsafe fn self_(this: *mut Self) -> *mut StatusOr_5edc { this as *mut StatusOr_5edc }
}

impl OperatorBase_0895 {
    #[inline]
    pub unsafe fn self_(this: *mut Self) -> *mut StatusOr_4693 { this as *mut StatusOr_4693 }
}

impl OperatorBase_703e {
    #[inline]
    pub unsafe fn self_(this: *mut Self) -> *mut StatusOr_14a7 { this as *mut StatusOr_14a7 }
}

impl OperatorBase_f496 {
    #[inline]
    pub unsafe fn self_(this: *mut Self) -> *mut StatusOr_feb7 { this as *mut StatusOr_feb7 }
}

impl OperatorBase_86a9 {
    #[inline]
    pub unsafe fn self_(this: *mut Self) -> *mut StatusOr_4d45 { this as *mut StatusOr_4d45 }
}

impl OperatorBase_70f3 {
    #[inline]
    pub unsafe fn self_(this: *mut Self) -> *mut StatusOr_00e4 { this as *mut StatusOr_00e4 }
}

impl OperatorBase_9d40 {
    #[inline]
    pub unsafe fn self_(this: *mut Self) -> *mut StatusOr_e301 { this as *mut StatusOr_e301 }
}

impl OperatorBase_a996 {
    #[inline]
    pub unsafe fn self_(this: *mut Self) -> *mut StatusOr_02d2 { this as *mut StatusOr_02d2 }
}

impl OperatorBase_tuple_variant_Flag_Flag {
    #[inline]
    pub unsafe fn self_(this: *mut Self) -> *mut StatusOr_tuple_variant_Flag_Flag {
        this as *mut StatusOr_tuple_variant_Flag_Flag
    }
}

impl OperatorBase_tuple_vector_i32_i32 {
    #[inline]
    pub unsafe fn self_(this: *mut Self) -> *mut StatusOr_tuple_vector_i32_i32 {
        this as *mut StatusOr_tuple_vector_i32_i32
    }
}

impl OperatorBase_tuple_u8_ElementOfImplCorpusType {
    #[inline]
    pub unsafe fn self_(this: *mut Self) -> *mut StatusOr_tuple_u8_ElementOfImplCorpusType {
        this as *mut StatusOr_tuple_u8_ElementOfImplCorpusType
    }
}

impl OperatorBase_tuple_u32 {
    #[inline]
    pub unsafe fn self_(this: *mut Self) -> *mut StatusOr_tuple_u32 { this as *mut StatusOr_tuple_u32 }
}

impl OperatorBase_31ac {
    #[inline]
    pub unsafe fn self_(this: *mut Self) -> *mut StatusOr_c69a { this as *mut StatusOr_c69a }
}

impl OperatorBase_1cee {
    #[inline]
    pub unsafe fn self_(this: *mut Self) -> *mut StatusOr_dac1 { this as *mut StatusOr_dac1 }
}

impl OperatorBase_8639 {
    #[inline]
    pub unsafe fn self_(this: *mut Self) -> *mut StatusOr_7880 { this as *mut StatusOr_7880 }
}

impl OperatorBase_f48d {
    #[inline]
    pub unsafe fn self_(this: *mut Self) -> *mut StatusOr_c1d8 { this as *mut StatusOr_c1d8 }
}

impl OperatorBase_4498 {
    #[inline]
    pub unsafe fn self_(this: *mut Self) -> *mut StatusOr_4eef { this as *mut StatusOr_4eef }
}

impl OperatorBase_b5ba {
    #[inline]
    pub unsafe fn self_(this: *mut Self) -> *mut StatusOr_fbb2 { this as *mut StatusOr_fbb2 }
}

impl OperatorBase_605c {
    #[inline]
    pub unsafe fn self_(this: *mut Self) -> *mut StatusOr_5ea9 { this as *mut StatusOr_5ea9 }
}

impl OperatorBase_af70 {
    #[inline]
    pub unsafe fn self_(this: *mut Self) -> *mut StatusOr_99e3 { this as *mut StatusOr_99e3 }
}

impl OperatorBase_bf3b {
    #[inline]
    pub unsafe fn self_(this: *mut Self) -> *mut StatusOr_5ffb { this as *mut StatusOr_5ffb }
}

impl OperatorBase_c479 {
    #[inline]
    pub unsafe fn self_(this: *mut Self) -> *mut StatusOr_3308 { this as *mut StatusOr_3308 }
}

impl OperatorBase_d81c {
    #[inline]
    pub unsafe fn self_(this: *mut Self) -> *mut StatusOr_068a { this as *mut StatusOr_068a }
}

impl OperatorBase_f409 {
    #[inline]
    pub unsafe fn self_(this: *mut Self) -> *mut StatusOr_149d { this as *mut StatusOr_149d }
}

impl OperatorBase_variant_Flag_Flag {
    #[inline]
    pub unsafe fn self_(this: *mut Self) -> *mut StatusOr_variant_Flag_Flag { this as *mut StatusOr_variant_Flag_Flag }
}

impl OperatorBase_vector_Edge {
    #[inline]
    pub unsafe fn self_(this: *mut Self) -> *mut StatusOr_vector_Edge { this as *mut StatusOr_vector_Edge }
}

impl OperatorBase_vector_i32 {
    #[inline]
    pub unsafe fn self_(this: *mut Self) -> *mut StatusOr_vector_i32 { this as *mut StatusOr_vector_i32 }
}

impl OperatorBase_vector_string {
    #[inline]
    pub unsafe fn self_(this: *mut Self) -> *mut StatusOr_vector_string { this as *mut StatusOr_vector_string }
}

impl OperatorBase_vector_u8 {
    #[inline]
    pub unsafe fn self_(this: *mut Self) -> *mut StatusOr_vector_u8 { this as *mut StatusOr_vector_u8 }
}

impl OperatorBase_vector_u16 {
    #[inline]
    pub unsafe fn self_(this: *mut Self) -> *mut StatusOr_vector_u16 { this as *mut StatusOr_vector_u16 }
}

impl OperatorBase_u8 {
    #[inline]
    pub unsafe fn self_(this: *mut Self) -> *mut StatusOr_u8 { this as *mut StatusOr_u8 }
}

impl OperatorBase_u32 {
    #[inline]
    pub unsafe fn self_(this: *mut Self) -> *mut StatusOr_u32 { this as *mut StatusOr_u32 }
}

impl OperatorBase_usize {
    #[inline]
    pub unsafe fn self_(this: *mut Self) -> *mut StatusOr_usize { this as *mut StatusOr_usize }
}

impl OperatorBase_u16 {
    #[inline]
    pub unsafe fn self_(this: *mut Self) -> *mut StatusOr_u16 { this as *mut StatusOr_u16 }
}

impl OperatorBase_Flag {
    #[inline]
    pub unsafe fn self_(this: *mut Self) -> *mut StatusOr_Flag { this as *mut StatusOr_Flag }
}

impl OperatorBase_string {
    #[inline]
    pub unsafe fn op_deref_const(this: *const Self) -> *const string {
        StatusOrData_string::EnsureOk(Self::self__const(this) as *const StatusOrData_string);
        &raw const (*Self::self__const(this)).base.data_
    }
}

impl OperatorBase_Duration {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut Duration {
        StatusOrData_Duration::EnsureOk(Self::self_(this) as *const StatusOrData_Duration);
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_bool {
    #[inline]
    pub unsafe fn internal_statusor_op_deref_24ce3(this: *mut Self) -> *mut bool {
        StatusOrData_bool::EnsureOk(Self::self_(this) as *const StatusOrData_bool);
        (*Self::self_(this)).base.data_()
    }
}

impl OperatorBase_InputFileComponents {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut InputFileComponents {
        StatusOrData_InputFileComponents::EnsureOk(Self::self_(this) as *const StatusOrData_InputFileComponents);
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_TimeBudgetType {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut TimeBudgetType {
        StatusOrData_TimeBudgetType::EnsureOk(Self::self_(this) as *const StatusOrData_TimeBudgetType);
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_string {
    #[inline]
    pub unsafe fn internal_statusor_op_deref_5b75a(this: *mut Self) -> *mut string {
        StatusOrData_string::EnsureOk(Self::self_(this) as *const StatusOrData_string);
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_vector_Edge {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut vector_Edge {
        StatusOrData_vector_Edge::EnsureOk(Self::self_(this) as *const StatusOrData_vector_Edge);
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_vector_string {
    #[inline]
    pub unsafe fn internal_statusor_op_deref_bdce4(this: *mut Self) -> *mut vector_string {
        StatusOrData_vector_string::EnsureOk(Self::self_(this) as *const StatusOrData_vector_string);
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_usize {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut usize {
        StatusOrData_usize::EnsureOk(Self::self_(this) as *const StatusOrData_usize);
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_bool {
    #[inline]
    pub unsafe fn internal_statusor_op_deref_7c14b(this: *mut Self) -> *mut bool {
        StatusOrData_bool::EnsureOk(Self::self_(this) as *const StatusOrData_bool);
        (*Self::self_(this)).base.data_()
    }
}

impl OperatorBase_i8 {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut i8 {
        StatusOrData_i8::EnsureOk(Self::self_(this) as *const StatusOrData_i8);
        (*Self::self_(this)).base.data_()
    }
}

impl OperatorBase_CopyableAny {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut CopyableAny {
        StatusOrData_CopyableAny::EnsureOk(Self::self_(this) as *const StatusOrData_CopyableAny);
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_ElementOfImplCorpusType {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut ElementOfImplCorpusType {
        StatusOrData_ElementOfImplCorpusType::EnsureOk(Self::self_(this) as *const StatusOrData_ElementOfImplCorpusType);
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_ASTNode {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut ASTNode {
        StatusOrData_ASTNode::EnsureOk(Self::self_(this) as *const StatusOrData_ASTNode);
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_i32 {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut i32 {
        StatusOrData_i32::EnsureOk(Self::self_(this) as *const StatusOrData_i32);
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_array_u8_16 {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut array_u8_16 {
        StatusOrData_array_u8_16::EnsureOk(Self::self_(this) as *const StatusOrData_array_u8_16);
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_list_CopyableAny {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut list_CopyableAny {
        StatusOrData_list_CopyableAny::EnsureOk(Self::self_(this) as *const StatusOrData_list_CopyableAny);
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_list_ElementOfImplCorpusType {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut list_ElementOfImplCorpusType {
        StatusOrData_list_ElementOfImplCorpusType::EnsureOk(
            Self::self_(this) as *const StatusOrData_list_ElementOfImplCorpusType
        );
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_list_i32 {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut list_i32 {
        StatusOrData_list_i32::EnsureOk(Self::self_(this) as *const StatusOrData_list_i32);
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_45c4 {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut list_db77 {
        StatusOrData_e9d9::EnsureOk(Self::self_(this) as *const StatusOrData_e9d9);
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_d53a {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut list_tuple_ElementOfImplCorpusType_u8 {
        StatusOrData_8bf5::EnsureOk(Self::self_(this) as *const StatusOrData_8bf5);
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_6d0a {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut list_6dd3 {
        StatusOrData_a33b::EnsureOk(Self::self_(this) as *const StatusOrData_a33b);
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_9fca {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut list_98dd {
        StatusOrData_3adf::EnsureOk(Self::self_(this) as *const StatusOrData_3adf);
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_f41c {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut list_c7b7 {
        StatusOrData_8ff4::EnsureOk(Self::self_(this) as *const StatusOrData_8ff4);
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_9d0c {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut list_c801 {
        StatusOrData_4fe9::EnsureOk(Self::self_(this) as *const StatusOrData_4fe9);
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_cddd {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut list_tuple_u8_ElementOfImplCorpusType {
        StatusOrData_0fc0::EnsureOk(Self::self_(this) as *const StatusOrData_0fc0);
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_0193 {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut list_24c3 {
        StatusOrData_ef8a::EnsureOk(Self::self_(this) as *const StatusOrData_ef8a);
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_optional_string {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut optional_string {
        StatusOrData_optional_string::EnsureOk(Self::self_(this) as *const StatusOrData_optional_string);
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_string {
    #[inline]
    pub unsafe fn internal_statusor_op_deref_d4927(this: *mut Self) -> *mut string {
        StatusOrData_string::EnsureOk(Self::self_(this) as *const StatusOrData_string);
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_tuple_i8 {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut tuple_i8 {
        StatusOrData_tuple_i8::EnsureOk(Self::self_(this) as *const StatusOrData_tuple_i8);
        (*Self::self_(this)).base.data_()
    }
}

impl OperatorBase_011f {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut tuple_CopyableAny_7dda {
        StatusOrData_22d6::EnsureOk(Self::self_(this) as *const StatusOrData_22d6);
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_a92a {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut tuple_CopyableAny_aefe {
        StatusOrData_61d8::EnsureOk(Self::self_(this) as *const StatusOrData_61d8);
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_tuple_CopyableAny_CopyableAny {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut tuple_CopyableAny_CopyableAny {
        StatusOrData_tuple_CopyableAny_CopyableAny::EnsureOk(
            Self::self_(this) as *const StatusOrData_tuple_CopyableAny_CopyableAny
        );
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_tuple_CopyableAny {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut tuple_CopyableAny {
        StatusOrData_tuple_CopyableAny::EnsureOk(Self::self_(this) as *const StatusOrData_tuple_CopyableAny);
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_dff0 {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut tuple_59c5 {
        StatusOrData_0887::EnsureOk(Self::self_(this) as *const StatusOrData_0887);
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_8a88 {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut tuple_225c {
        StatusOrData_a675::EnsureOk(Self::self_(this) as *const StatusOrData_a675);
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_tuple_ElementOfImplCorpusType_u8 {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut tuple_ElementOfImplCorpusType_u8 {
        StatusOrData_tuple_ElementOfImplCorpusType_u8::EnsureOk(
            Self::self_(this) as *const StatusOrData_tuple_ElementOfImplCorpusType_u8
        );
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_b526 {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut tuple_fff1 {
        StatusOrData_b75c::EnsureOk(Self::self_(this) as *const StatusOrData_b75c);
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_90a5 {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut tuple_5bd2 {
        StatusOrData_61c5::EnsureOk(Self::self_(this) as *const StatusOrData_61c5);
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_f496 {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut tuple_e895 {
        StatusOrData_ca90::EnsureOk(Self::self_(this) as *const StatusOrData_ca90);
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_70f3 {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut tuple_8365 {
        StatusOrData_7948::EnsureOk(Self::self_(this) as *const StatusOrData_7948);
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_9d40 {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut tuple_d73d {
        StatusOrData_7c58::EnsureOk(Self::self_(this) as *const StatusOrData_7c58);
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_a996 {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut tuple_f893 {
        StatusOrData_6770::EnsureOk(Self::self_(this) as *const StatusOrData_6770);
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_tuple_u8_ElementOfImplCorpusType {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut tuple_u8_ElementOfImplCorpusType {
        StatusOrData_tuple_u8_ElementOfImplCorpusType::EnsureOk(
            Self::self_(this) as *const StatusOrData_tuple_u8_ElementOfImplCorpusType
        );
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_4498 {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut variant_ElementOfImplCorpusType_i32 {
        StatusOrData_4951::EnsureOk(Self::self_(this) as *const StatusOrData_4951);
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_d81c {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut variant_37e9 {
        StatusOrData_a4c0::EnsureOk(Self::self_(this) as *const StatusOrData_a4c0);
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_f409 {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut variant_1f78 {
        StatusOrData_1348::EnsureOk(Self::self_(this) as *const StatusOrData_1348);
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_vector_i32 {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut vector_i32 {
        StatusOrData_vector_i32::EnsureOk(Self::self_(this) as *const StatusOrData_vector_i32);
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_vector_string {
    #[inline]
    pub unsafe fn internal_statusor_op_deref_7c683(this: *mut Self) -> *mut vector_string {
        StatusOrData_vector_string::EnsureOk(Self::self_(this) as *const StatusOrData_vector_string);
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_vector_u8 {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut vector_u8 {
        StatusOrData_vector_u8::EnsureOk(Self::self_(this) as *const StatusOrData_vector_u8);
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_u8 {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut u8 {
        StatusOrData_u8::EnsureOk(Self::self_(this) as *const StatusOrData_u8);
        (*Self::self_(this)).base.data_()
    }
}

impl OperatorBase_u16 {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut u16 {
        StatusOrData_u16::EnsureOk(Self::self_(this) as *const StatusOrData_u16);
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_bool {
    #[inline]
    pub unsafe fn value(this: *mut Self) -> *mut bool {
        if !StatusOr_bool::ok(Self::self_(this)) {
            ThrowBadStatusOrAccess(
                &mut rt::scoped(Status::absl_new_Status_ref_58f20(&raw mut (*Self::self_(this)).base.status_)).0,
            );
        }
        (*Self::self_(this)).base.data_()
    }
}

impl OperatorBase_i8 {
    #[inline]
    pub unsafe fn value(this: *mut Self) -> *mut i8 {
        if !StatusOr_i8::ok(Self::self_(this)) {
            ThrowBadStatusOrAccess(
                &mut rt::scoped(Status::absl_new_Status_ref_58f20(&raw mut (*Self::self_(this)).base.status_)).0,
            );
        }
        (*Self::self_(this)).base.data_()
    }
}

impl OperatorBase_f64 {
    #[inline]
    pub unsafe fn value(this: *mut Self) -> *mut f64 {
        if !StatusOr_f64::ok(Self::self_(this)) {
            ThrowBadStatusOrAccess(
                &mut rt::scoped(Status::absl_new_Status_ref_58f20(&raw mut (*Self::self_(this)).base.status_)).0,
            );
        }
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_CopyableAny {
    #[inline]
    pub unsafe fn value(this: *mut Self) -> *mut CopyableAny {
        if !StatusOr_CopyableAny::ok(Self::self_(this)) {
            ThrowBadStatusOrAccess(
                &mut rt::scoped(Status::absl_new_Status_ref_58f20(&raw mut (*Self::self_(this)).base.status_)).0,
            );
        }
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_ElementOfImplCorpusType {
    #[inline]
    pub unsafe fn value(this: *mut Self) -> *mut ElementOfImplCorpusType {
        if !StatusOr_ElementOfImplCorpusType::ok(Self::self_(this)) {
            ThrowBadStatusOrAccess(
                &mut rt::scoped(Status::absl_new_Status_ref_58f20(&raw mut (*Self::self_(this)).base.status_)).0,
            );
        }
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_RemoteFile_ptr {
    #[inline]
    pub unsafe fn value(this: *mut Self) -> *mut *mut RemoteFile {
        if !StatusOr_RemoteFile_ptr::ok(Self::self_(this)) {
            ThrowBadStatusOrAccess(
                &mut rt::scoped(Status::absl_new_Status_ref_58f20(&raw mut (*Self::self_(this)).base.status_)).0,
            );
        }
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_ASTNode {
    #[inline]
    pub unsafe fn value(this: *mut Self) -> *mut ASTNode {
        if !StatusOr_ASTNode::ok(Self::self_(this)) {
            ThrowBadStatusOrAccess(
                &mut rt::scoped(Status::absl_new_Status_ref_58f20(&raw mut (*Self::self_(this)).base.status_)).0,
            );
        }
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_i32 {
    #[inline]
    pub unsafe fn value(this: *mut Self) -> *mut i32 {
        if !StatusOr_i32::ok(Self::self_(this)) {
            ThrowBadStatusOrAccess(
                &mut rt::scoped(Status::absl_new_Status_ref_58f20(&raw mut (*Self::self_(this)).base.status_)).0,
            );
        }
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_array_i32_4 {
    #[inline]
    pub unsafe fn value(this: *mut Self) -> *mut array_i32_4 {
        if !StatusOr_array_i32_4::ok(Self::self_(this)) {
            ThrowBadStatusOrAccess(
                &mut rt::scoped(Status::absl_new_Status_ref_58f20(&raw mut (*Self::self_(this)).base.status_)).0,
            );
        }
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_array_u8_16 {
    #[inline]
    pub unsafe fn value(this: *mut Self) -> *mut array_u8_16 {
        if !StatusOr_array_u8_16::ok(Self::self_(this)) {
            ThrowBadStatusOrAccess(
                &mut rt::scoped(Status::absl_new_Status_ref_58f20(&raw mut (*Self::self_(this)).base.status_)).0,
            );
        }
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_list_CopyableAny {
    #[inline]
    pub unsafe fn value(this: *mut Self) -> *mut list_CopyableAny {
        if !StatusOr_list_CopyableAny::ok(Self::self_(this)) {
            ThrowBadStatusOrAccess(
                &mut rt::scoped(Status::absl_new_Status_ref_58f20(&raw mut (*Self::self_(this)).base.status_)).0,
            );
        }
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_list_ElementOfImplCorpusType {
    #[inline]
    pub unsafe fn value(this: *mut Self) -> *mut list_ElementOfImplCorpusType {
        if !StatusOr_list_ElementOfImplCorpusType::ok(Self::self_(this)) {
            ThrowBadStatusOrAccess(
                &mut rt::scoped(Status::absl_new_Status_ref_58f20(&raw mut (*Self::self_(this)).base.status_)).0,
            );
        }
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_list_i32 {
    #[inline]
    pub unsafe fn value(this: *mut Self) -> *mut list_i32 {
        if !StatusOr_list_i32::ok(Self::self_(this)) {
            ThrowBadStatusOrAccess(
                &mut rt::scoped(Status::absl_new_Status_ref_58f20(&raw mut (*Self::self_(this)).base.status_)).0,
            );
        }
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_list_tuple_i8 {
    #[inline]
    pub unsafe fn value(this: *mut Self) -> *mut list_tuple_i8 {
        if !StatusOr_list_tuple_i8::ok(Self::self_(this)) {
            ThrowBadStatusOrAccess(
                &mut rt::scoped(Status::absl_new_Status_ref_58f20(&raw mut (*Self::self_(this)).base.status_)).0,
            );
        }
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_45c4 {
    #[inline]
    pub unsafe fn value(this: *mut Self) -> *mut list_db77 {
        if !StatusOr_47b1::ok(Self::self_(this)) {
            ThrowBadStatusOrAccess(
                &mut rt::scoped(Status::absl_new_Status_ref_58f20(&raw mut (*Self::self_(this)).base.status_)).0,
            );
        }
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_d53a {
    #[inline]
    pub unsafe fn value(this: *mut Self) -> *mut list_tuple_ElementOfImplCorpusType_u8 {
        if !StatusOr_4c5d::ok(Self::self_(this)) {
            ThrowBadStatusOrAccess(
                &mut rt::scoped(Status::absl_new_Status_ref_58f20(&raw mut (*Self::self_(this)).base.status_)).0,
            );
        }
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_6d0a {
    #[inline]
    pub unsafe fn value(this: *mut Self) -> *mut list_6dd3 {
        if !StatusOr_3c9e::ok(Self::self_(this)) {
            ThrowBadStatusOrAccess(
                &mut rt::scoped(Status::absl_new_Status_ref_58f20(&raw mut (*Self::self_(this)).base.status_)).0,
            );
        }
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_list_tuple_string_CopyableAny {
    #[inline]
    pub unsafe fn value(this: *mut Self) -> *mut list_tuple_string_CopyableAny {
        if !StatusOr_list_tuple_string_CopyableAny::ok(Self::self_(this)) {
            ThrowBadStatusOrAccess(
                &mut rt::scoped(Status::absl_new_Status_ref_58f20(&raw mut (*Self::self_(this)).base.status_)).0,
            );
        }
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_9e0e {
    #[inline]
    pub unsafe fn value(this: *mut Self) -> *mut list_ff33 {
        if !StatusOr_abb4::ok(Self::self_(this)) {
            ThrowBadStatusOrAccess(
                &mut rt::scoped(Status::absl_new_Status_ref_58f20(&raw mut (*Self::self_(this)).base.status_)).0,
            );
        }
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_9fca {
    #[inline]
    pub unsafe fn value(this: *mut Self) -> *mut list_98dd {
        if !StatusOr_bba2::ok(Self::self_(this)) {
            ThrowBadStatusOrAccess(
                &mut rt::scoped(Status::absl_new_Status_ref_58f20(&raw mut (*Self::self_(this)).base.status_)).0,
            );
        }
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_f41c {
    #[inline]
    pub unsafe fn value(this: *mut Self) -> *mut list_c7b7 {
        if !StatusOr_66a2::ok(Self::self_(this)) {
            ThrowBadStatusOrAccess(
                &mut rt::scoped(Status::absl_new_Status_ref_58f20(&raw mut (*Self::self_(this)).base.status_)).0,
            );
        }
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_9d0c {
    #[inline]
    pub unsafe fn value(this: *mut Self) -> *mut list_c801 {
        if !StatusOr_bd8f::ok(Self::self_(this)) {
            ThrowBadStatusOrAccess(
                &mut rt::scoped(Status::absl_new_Status_ref_58f20(&raw mut (*Self::self_(this)).base.status_)).0,
            );
        }
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_cddd {
    #[inline]
    pub unsafe fn value(this: *mut Self) -> *mut list_tuple_u8_ElementOfImplCorpusType {
        if !StatusOr_bec1::ok(Self::self_(this)) {
            ThrowBadStatusOrAccess(
                &mut rt::scoped(Status::absl_new_Status_ref_58f20(&raw mut (*Self::self_(this)).base.status_)).0,
            );
        }
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_0193 {
    #[inline]
    pub unsafe fn value(this: *mut Self) -> *mut list_24c3 {
        if !StatusOr_81aa::ok(Self::self_(this)) {
            ThrowBadStatusOrAccess(
                &mut rt::scoped(Status::absl_new_Status_ref_58f20(&raw mut (*Self::self_(this)).base.status_)).0,
            );
        }
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_string {
    #[inline]
    pub unsafe fn value(this: *mut Self) -> *mut string {
        if !StatusOr_string::ok(Self::self_(this)) {
            ThrowBadStatusOrAccess(
                &mut rt::scoped(Status::absl_new_Status_ref_58f20(&raw mut (*Self::self_(this)).base.status_)).0,
            );
        }
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_tuple_bool {
    #[inline]
    pub unsafe fn value(this: *mut Self) -> *mut tuple_bool {
        if !StatusOr_tuple_bool::ok(Self::self_(this)) {
            ThrowBadStatusOrAccess(
                &mut rt::scoped(Status::absl_new_Status_ref_58f20(&raw mut (*Self::self_(this)).base.status_)).0,
            );
        }
        (*Self::self_(this)).base.data_()
    }
}

impl OperatorBase_tuple_i8 {
    #[inline]
    pub unsafe fn value(this: *mut Self) -> *mut tuple_i8 {
        if !StatusOr_tuple_i8::ok(Self::self_(this)) {
            ThrowBadStatusOrAccess(
                &mut rt::scoped(Status::absl_new_Status_ref_58f20(&raw mut (*Self::self_(this)).base.status_)).0,
            );
        }
        (*Self::self_(this)).base.data_()
    }
}

impl OperatorBase_tuple_f64 {
    #[inline]
    pub unsafe fn value(this: *mut Self) -> *mut tuple_f64 {
        if !StatusOr_tuple_f64::ok(Self::self_(this)) {
            ThrowBadStatusOrAccess(
                &mut rt::scoped(Status::absl_new_Status_ref_58f20(&raw mut (*Self::self_(this)).base.status_)).0,
            );
        }
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_011f {
    #[inline]
    pub unsafe fn value(this: *mut Self) -> *mut tuple_CopyableAny_7dda {
        if !StatusOr_2655::ok(Self::self_(this)) {
            ThrowBadStatusOrAccess(
                &mut rt::scoped(Status::absl_new_Status_ref_58f20(&raw mut (*Self::self_(this)).base.status_)).0,
            );
        }
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_a92a {
    #[inline]
    pub unsafe fn value(this: *mut Self) -> *mut tuple_CopyableAny_aefe {
        if !StatusOr_4dbb::ok(Self::self_(this)) {
            ThrowBadStatusOrAccess(
                &mut rt::scoped(Status::absl_new_Status_ref_58f20(&raw mut (*Self::self_(this)).base.status_)).0,
            );
        }
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_tuple_CopyableAny_CopyableAny {
    #[inline]
    pub unsafe fn value(this: *mut Self) -> *mut tuple_CopyableAny_CopyableAny {
        if !StatusOr_tuple_CopyableAny_CopyableAny::ok(Self::self_(this)) {
            ThrowBadStatusOrAccess(
                &mut rt::scoped(Status::absl_new_Status_ref_58f20(&raw mut (*Self::self_(this)).base.status_)).0,
            );
        }
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_tuple_CopyableAny {
    #[inline]
    pub unsafe fn value(this: *mut Self) -> *mut tuple_CopyableAny {
        if !StatusOr_tuple_CopyableAny::ok(Self::self_(this)) {
            ThrowBadStatusOrAccess(
                &mut rt::scoped(Status::absl_new_Status_ref_58f20(&raw mut (*Self::self_(this)).base.status_)).0,
            );
        }
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_4391 {
    #[inline]
    pub unsafe fn value(this: *mut Self) -> *mut tuple_b38f {
        if !StatusOr_e147::ok(Self::self_(this)) {
            ThrowBadStatusOrAccess(
                &mut rt::scoped(Status::absl_new_Status_ref_58f20(&raw mut (*Self::self_(this)).base.status_)).0,
            );
        }
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_8408 {
    #[inline]
    pub unsafe fn value(this: *mut Self) -> *mut tuple_1705 {
        if !StatusOr_103a::ok(Self::self_(this)) {
            ThrowBadStatusOrAccess(
                &mut rt::scoped(Status::absl_new_Status_ref_58f20(&raw mut (*Self::self_(this)).base.status_)).0,
            );
        }
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_d131 {
    #[inline]
    pub unsafe fn value(this: *mut Self) -> *mut tuple_c20e {
        if !StatusOr_3fb6::ok(Self::self_(this)) {
            ThrowBadStatusOrAccess(
                &mut rt::scoped(Status::absl_new_Status_ref_58f20(&raw mut (*Self::self_(this)).base.status_)).0,
            );
        }
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_2579 {
    #[inline]
    pub unsafe fn value(this: *mut Self) -> *mut tuple_5abf {
        if !StatusOr_6ff8::ok(Self::self_(this)) {
            ThrowBadStatusOrAccess(
                &mut rt::scoped(Status::absl_new_Status_ref_58f20(&raw mut (*Self::self_(this)).base.status_)).0,
            );
        }
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_243f {
    #[inline]
    pub unsafe fn value(this: *mut Self) -> *mut tuple_8723 {
        if !StatusOr_8702::ok(Self::self_(this)) {
            ThrowBadStatusOrAccess(
                &mut rt::scoped(Status::absl_new_Status_ref_58f20(&raw mut (*Self::self_(this)).base.status_)).0,
            );
        }
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_dff0 {
    #[inline]
    pub unsafe fn value(this: *mut Self) -> *mut tuple_59c5 {
        if !StatusOr_cd92::ok(Self::self_(this)) {
            ThrowBadStatusOrAccess(
                &mut rt::scoped(Status::absl_new_Status_ref_58f20(&raw mut (*Self::self_(this)).base.status_)).0,
            );
        }
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_b225 {
    #[inline]
    pub unsafe fn value(this: *mut Self) -> *mut tuple_cefd {
        if !StatusOr_f401::ok(Self::self_(this)) {
            ThrowBadStatusOrAccess(
                &mut rt::scoped(Status::absl_new_Status_ref_58f20(&raw mut (*Self::self_(this)).base.status_)).0,
            );
        }
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_8a88 {
    #[inline]
    pub unsafe fn value(this: *mut Self) -> *mut tuple_225c {
        if !StatusOr_6f44::ok(Self::self_(this)) {
            ThrowBadStatusOrAccess(
                &mut rt::scoped(Status::absl_new_Status_ref_58f20(&raw mut (*Self::self_(this)).base.status_)).0,
            );
        }
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_9c3d {
    #[inline]
    pub unsafe fn value(this: *mut Self) -> *mut tuple_292b {
        if !StatusOr_e584::ok(Self::self_(this)) {
            ThrowBadStatusOrAccess(
                &mut rt::scoped(Status::absl_new_Status_ref_58f20(&raw mut (*Self::self_(this)).base.status_)).0,
            );
        }
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_tuple_ElementOfImplCorpusType_u8 {
    #[inline]
    pub unsafe fn value(this: *mut Self) -> *mut tuple_ElementOfImplCorpusType_u8 {
        if !StatusOr_tuple_ElementOfImplCorpusType_u8::ok(Self::self_(this)) {
            ThrowBadStatusOrAccess(
                &mut rt::scoped(Status::absl_new_Status_ref_58f20(&raw mut (*Self::self_(this)).base.status_)).0,
            );
        }
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_tuple_ElementOfImplCorpusType {
    #[inline]
    pub unsafe fn value(this: *mut Self) -> *mut tuple_ElementOfImplCorpusType {
        if !StatusOr_tuple_ElementOfImplCorpusType::ok(Self::self_(this)) {
            ThrowBadStatusOrAccess(
                &mut rt::scoped(Status::absl_new_Status_ref_58f20(&raw mut (*Self::self_(this)).base.status_)).0,
            );
        }
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_d4df {
    #[inline]
    pub unsafe fn value(this: *mut Self) -> *mut tuple_ASTNode_CopyableAny_CopyableAny {
        if !StatusOr_84ae::ok(Self::self_(this)) {
            ThrowBadStatusOrAccess(
                &mut rt::scoped(Status::absl_new_Status_ref_58f20(&raw mut (*Self::self_(this)).base.status_)).0,
            );
        }
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_tuple_i32_i32_tuple_i32 {
    #[inline]
    pub unsafe fn value(this: *mut Self) -> *mut tuple_i32_i32_tuple_i32 {
        if !StatusOr_tuple_i32_i32_tuple_i32::ok(Self::self_(this)) {
            ThrowBadStatusOrAccess(
                &mut rt::scoped(Status::absl_new_Status_ref_58f20(&raw mut (*Self::self_(this)).base.status_)).0,
            );
        }
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_tuple_i32_i32_vector_u8_bool {
    #[inline]
    pub unsafe fn value(this: *mut Self) -> *mut tuple_i32_i32_vector_u8_bool {
        if !StatusOr_tuple_i32_i32_vector_u8_bool::ok(Self::self_(this)) {
            ThrowBadStatusOrAccess(
                &mut rt::scoped(Status::absl_new_Status_ref_58f20(&raw mut (*Self::self_(this)).base.status_)).0,
            );
        }
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_tuple_i32_i32_vector_u8 {
    #[inline]
    pub unsafe fn value(this: *mut Self) -> *mut tuple_i32_i32_vector_u8 {
        if !StatusOr_tuple_i32_i32_vector_u8::ok(Self::self_(this)) {
            ThrowBadStatusOrAccess(
                &mut rt::scoped(Status::absl_new_Status_ref_58f20(&raw mut (*Self::self_(this)).base.status_)).0,
            );
        }
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_tuple_i32 {
    #[inline]
    pub unsafe fn value(this: *mut Self) -> *mut tuple_i32 {
        if !StatusOr_tuple_i32::ok(Self::self_(this)) {
            ThrowBadStatusOrAccess(
                &mut rt::scoped(Status::absl_new_Status_ref_58f20(&raw mut (*Self::self_(this)).base.status_)).0,
            );
        }
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_tuple_array_i32_4 {
    #[inline]
    pub unsafe fn value(this: *mut Self) -> *mut tuple_array_i32_4 {
        if !StatusOr_tuple_array_i32_4::ok(Self::self_(this)) {
            ThrowBadStatusOrAccess(
                &mut rt::scoped(Status::absl_new_Status_ref_58f20(&raw mut (*Self::self_(this)).base.status_)).0,
            );
        }
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_tuple_list_CopyableAny {
    #[inline]
    pub unsafe fn value(this: *mut Self) -> *mut tuple_list_CopyableAny {
        if !StatusOr_tuple_list_CopyableAny::ok(Self::self_(this)) {
            ThrowBadStatusOrAccess(
                &mut rt::scoped(Status::absl_new_Status_ref_58f20(&raw mut (*Self::self_(this)).base.status_)).0,
            );
        }
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_tuple_list_i32_list_i32 {
    #[inline]
    pub unsafe fn value(this: *mut Self) -> *mut tuple_list_i32_list_i32 {
        if !StatusOr_tuple_list_i32_list_i32::ok(Self::self_(this)) {
            ThrowBadStatusOrAccess(
                &mut rt::scoped(Status::absl_new_Status_ref_58f20(&raw mut (*Self::self_(this)).base.status_)).0,
            );
        }
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_b526 {
    #[inline]
    pub unsafe fn value(this: *mut Self) -> *mut tuple_fff1 {
        if !StatusOr_7747::ok(Self::self_(this)) {
            ThrowBadStatusOrAccess(
                &mut rt::scoped(Status::absl_new_Status_ref_58f20(&raw mut (*Self::self_(this)).base.status_)).0,
            );
        }
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_ce31 {
    #[inline]
    pub unsafe fn value(this: *mut Self) -> *mut tuple_list_tuple_string_CopyableAny {
        if !StatusOr_1a1c::ok(Self::self_(this)) {
            ThrowBadStatusOrAccess(
                &mut rt::scoped(Status::absl_new_Status_ref_58f20(&raw mut (*Self::self_(this)).base.status_)).0,
            );
        }
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_9ab4 {
    #[inline]
    pub unsafe fn value(this: *mut Self) -> *mut tuple_4b37 {
        if !StatusOr_f579::ok(Self::self_(this)) {
            ThrowBadStatusOrAccess(
                &mut rt::scoped(Status::absl_new_Status_ref_58f20(&raw mut (*Self::self_(this)).base.status_)).0,
            );
        }
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_eba3 {
    #[inline]
    pub unsafe fn value(this: *mut Self) -> *mut tuple_7018 {
        if !StatusOr_ddc9::ok(Self::self_(this)) {
            ThrowBadStatusOrAccess(
                &mut rt::scoped(Status::absl_new_Status_ref_58f20(&raw mut (*Self::self_(this)).base.status_)).0,
            );
        }
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_0dc7 {
    #[inline]
    pub unsafe fn value(this: *mut Self) -> *mut tuple_a178 {
        if !StatusOr_d821::ok(Self::self_(this)) {
            ThrowBadStatusOrAccess(
                &mut rt::scoped(Status::absl_new_Status_ref_58f20(&raw mut (*Self::self_(this)).base.status_)).0,
            );
        }
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_90a5 {
    #[inline]
    pub unsafe fn value(this: *mut Self) -> *mut tuple_5bd2 {
        if !StatusOr_bae4::ok(Self::self_(this)) {
            ThrowBadStatusOrAccess(
                &mut rt::scoped(Status::absl_new_Status_ref_58f20(&raw mut (*Self::self_(this)).base.status_)).0,
            );
        }
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_9059 {
    #[inline]
    pub unsafe fn value(this: *mut Self) -> *mut tuple_44cc {
        if !StatusOr_6a39::ok(Self::self_(this)) {
            ThrowBadStatusOrAccess(
                &mut rt::scoped(Status::absl_new_Status_ref_58f20(&raw mut (*Self::self_(this)).base.status_)).0,
            );
        }
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_tuple_string_CopyableAny {
    #[inline]
    pub unsafe fn value(this: *mut Self) -> *mut tuple_string_CopyableAny {
        if !StatusOr_tuple_string_CopyableAny::ok(Self::self_(this)) {
            ThrowBadStatusOrAccess(
                &mut rt::scoped(Status::absl_new_Status_ref_58f20(&raw mut (*Self::self_(this)).base.status_)).0,
            );
        }
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_tuple_string_string {
    #[inline]
    pub unsafe fn value(this: *mut Self) -> *mut tuple_string_string {
        if !StatusOr_tuple_string_string::ok(Self::self_(this)) {
            ThrowBadStatusOrAccess(
                &mut rt::scoped(Status::absl_new_Status_ref_58f20(&raw mut (*Self::self_(this)).base.status_)).0,
            );
        }
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_tuple_string {
    #[inline]
    pub unsafe fn value(this: *mut Self) -> *mut tuple_string {
        if !StatusOr_tuple_string::ok(Self::self_(this)) {
            ThrowBadStatusOrAccess(
                &mut rt::scoped(Status::absl_new_Status_ref_58f20(&raw mut (*Self::self_(this)).base.status_)).0,
            );
        }
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_8ba7 {
    #[inline]
    pub unsafe fn value(this: *mut Self) -> *mut tuple_8356 {
        if !StatusOr_6dbf::ok(Self::self_(this)) {
            ThrowBadStatusOrAccess(
                &mut rt::scoped(Status::absl_new_Status_ref_58f20(&raw mut (*Self::self_(this)).base.status_)).0,
            );
        }
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_tuple_tuple_CopyableAny {
    #[inline]
    pub unsafe fn value(this: *mut Self) -> *mut tuple_tuple_CopyableAny {
        if !StatusOr_tuple_tuple_CopyableAny::ok(Self::self_(this)) {
            ThrowBadStatusOrAccess(
                &mut rt::scoped(Status::absl_new_Status_ref_58f20(&raw mut (*Self::self_(this)).base.status_)).0,
            );
        }
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_f7c8 {
    #[inline]
    pub unsafe fn value(this: *mut Self) -> *mut tuple_tuple_ElementOfImplCorpusType {
        if !StatusOr_5edc::ok(Self::self_(this)) {
            ThrowBadStatusOrAccess(
                &mut rt::scoped(Status::absl_new_Status_ref_58f20(&raw mut (*Self::self_(this)).base.status_)).0,
            );
        }
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_0895 {
    #[inline]
    pub unsafe fn value(this: *mut Self) -> *mut tuple_59d1 {
        if !StatusOr_4693::ok(Self::self_(this)) {
            ThrowBadStatusOrAccess(
                &mut rt::scoped(Status::absl_new_Status_ref_58f20(&raw mut (*Self::self_(this)).base.status_)).0,
            );
        }
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_703e {
    #[inline]
    pub unsafe fn value(this: *mut Self) -> *mut tuple_07ea {
        if !StatusOr_14a7::ok(Self::self_(this)) {
            ThrowBadStatusOrAccess(
                &mut rt::scoped(Status::absl_new_Status_ref_58f20(&raw mut (*Self::self_(this)).base.status_)).0,
            );
        }
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_f496 {
    #[inline]
    pub unsafe fn value(this: *mut Self) -> *mut tuple_e895 {
        if !StatusOr_feb7::ok(Self::self_(this)) {
            ThrowBadStatusOrAccess(
                &mut rt::scoped(Status::absl_new_Status_ref_58f20(&raw mut (*Self::self_(this)).base.status_)).0,
            );
        }
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_86a9 {
    #[inline]
    pub unsafe fn value(this: *mut Self) -> *mut tuple_7caf {
        if !StatusOr_4d45::ok(Self::self_(this)) {
            ThrowBadStatusOrAccess(
                &mut rt::scoped(Status::absl_new_Status_ref_58f20(&raw mut (*Self::self_(this)).base.status_)).0,
            );
        }
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_70f3 {
    #[inline]
    pub unsafe fn value(this: *mut Self) -> *mut tuple_8365 {
        if !StatusOr_00e4::ok(Self::self_(this)) {
            ThrowBadStatusOrAccess(
                &mut rt::scoped(Status::absl_new_Status_ref_58f20(&raw mut (*Self::self_(this)).base.status_)).0,
            );
        }
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_9d40 {
    #[inline]
    pub unsafe fn value(this: *mut Self) -> *mut tuple_d73d {
        if !StatusOr_e301::ok(Self::self_(this)) {
            ThrowBadStatusOrAccess(
                &mut rt::scoped(Status::absl_new_Status_ref_58f20(&raw mut (*Self::self_(this)).base.status_)).0,
            );
        }
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_a996 {
    #[inline]
    pub unsafe fn value(this: *mut Self) -> *mut tuple_f893 {
        if !StatusOr_02d2::ok(Self::self_(this)) {
            ThrowBadStatusOrAccess(
                &mut rt::scoped(Status::absl_new_Status_ref_58f20(&raw mut (*Self::self_(this)).base.status_)).0,
            );
        }
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_tuple_variant_Flag_Flag {
    #[inline]
    pub unsafe fn value(this: *mut Self) -> *mut tuple_variant_Flag_Flag {
        if !StatusOr_tuple_variant_Flag_Flag::ok(Self::self_(this)) {
            ThrowBadStatusOrAccess(
                &mut rt::scoped(Status::absl_new_Status_ref_58f20(&raw mut (*Self::self_(this)).base.status_)).0,
            );
        }
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_tuple_vector_i32_i32 {
    #[inline]
    pub unsafe fn value(this: *mut Self) -> *mut tuple_vector_i32_i32 {
        if !StatusOr_tuple_vector_i32_i32::ok(Self::self_(this)) {
            ThrowBadStatusOrAccess(
                &mut rt::scoped(Status::absl_new_Status_ref_58f20(&raw mut (*Self::self_(this)).base.status_)).0,
            );
        }
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_tuple_u8_ElementOfImplCorpusType {
    #[inline]
    pub unsafe fn value(this: *mut Self) -> *mut tuple_u8_ElementOfImplCorpusType {
        if !StatusOr_tuple_u8_ElementOfImplCorpusType::ok(Self::self_(this)) {
            ThrowBadStatusOrAccess(
                &mut rt::scoped(Status::absl_new_Status_ref_58f20(&raw mut (*Self::self_(this)).base.status_)).0,
            );
        }
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_tuple_u32 {
    #[inline]
    pub unsafe fn value(this: *mut Self) -> *mut tuple_u32 {
        if !StatusOr_tuple_u32::ok(Self::self_(this)) {
            ThrowBadStatusOrAccess(
                &mut rt::scoped(Status::absl_new_Status_ref_58f20(&raw mut (*Self::self_(this)).base.status_)).0,
            );
        }
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_31ac {
    #[inline]
    pub unsafe fn value(this: *mut Self) -> *mut variant_i8_ElementOfImplCorpusType {
        if !StatusOr_c69a::ok(Self::self_(this)) {
            ThrowBadStatusOrAccess(
                &mut rt::scoped(Status::absl_new_Status_ref_58f20(&raw mut (*Self::self_(this)).base.status_)).0,
            );
        }
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_1cee {
    #[inline]
    pub unsafe fn value(this: *mut Self) -> *mut variant_CopyableAny_dc04 {
        if !StatusOr_dac1::ok(Self::self_(this)) {
            ThrowBadStatusOrAccess(
                &mut rt::scoped(Status::absl_new_Status_ref_58f20(&raw mut (*Self::self_(this)).base.status_)).0,
            );
        }
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_8639 {
    #[inline]
    pub unsafe fn value(this: *mut Self) -> *mut variant_CopyableAny_f486 {
        if !StatusOr_7880::ok(Self::self_(this)) {
            ThrowBadStatusOrAccess(
                &mut rt::scoped(Status::absl_new_Status_ref_58f20(&raw mut (*Self::self_(this)).base.status_)).0,
            );
        }
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_f48d {
    #[inline]
    pub unsafe fn value(this: *mut Self) -> *mut variant_ede0 {
        if !StatusOr_c1d8::ok(Self::self_(this)) {
            ThrowBadStatusOrAccess(
                &mut rt::scoped(Status::absl_new_Status_ref_58f20(&raw mut (*Self::self_(this)).base.status_)).0,
            );
        }
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_4498 {
    #[inline]
    pub unsafe fn value(this: *mut Self) -> *mut variant_ElementOfImplCorpusType_i32 {
        if !StatusOr_4eef::ok(Self::self_(this)) {
            ThrowBadStatusOrAccess(
                &mut rt::scoped(Status::absl_new_Status_ref_58f20(&raw mut (*Self::self_(this)).base.status_)).0,
            );
        }
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_b5ba {
    #[inline]
    pub unsafe fn value(this: *mut Self) -> *mut variant_d3fa {
        if !StatusOr_fbb2::ok(Self::self_(this)) {
            ThrowBadStatusOrAccess(
                &mut rt::scoped(Status::absl_new_Status_ref_58f20(&raw mut (*Self::self_(this)).base.status_)).0,
            );
        }
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_605c {
    #[inline]
    pub unsafe fn value(this: *mut Self) -> *mut variant_e1d0 {
        if !StatusOr_5ea9::ok(Self::self_(this)) {
            ThrowBadStatusOrAccess(
                &mut rt::scoped(Status::absl_new_Status_ref_58f20(&raw mut (*Self::self_(this)).base.status_)).0,
            );
        }
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_af70 {
    #[inline]
    pub unsafe fn value(this: *mut Self) -> *mut variant_ElementOfImplCorpusType_u32 {
        if !StatusOr_99e3::ok(Self::self_(this)) {
            ThrowBadStatusOrAccess(
                &mut rt::scoped(Status::absl_new_Status_ref_58f20(&raw mut (*Self::self_(this)).base.status_)).0,
            );
        }
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_bf3b {
    #[inline]
    pub unsafe fn value(this: *mut Self) -> *mut variant_09ab {
        if !StatusOr_5ffb::ok(Self::self_(this)) {
            ThrowBadStatusOrAccess(
                &mut rt::scoped(Status::absl_new_Status_ref_58f20(&raw mut (*Self::self_(this)).base.status_)).0,
            );
        }
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_c479 {
    #[inline]
    pub unsafe fn value(this: *mut Self) -> *mut variant_00fe {
        if !StatusOr_3308::ok(Self::self_(this)) {
            ThrowBadStatusOrAccess(
                &mut rt::scoped(Status::absl_new_Status_ref_58f20(&raw mut (*Self::self_(this)).base.status_)).0,
            );
        }
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_d81c {
    #[inline]
    pub unsafe fn value(this: *mut Self) -> *mut variant_37e9 {
        if !StatusOr_068a::ok(Self::self_(this)) {
            ThrowBadStatusOrAccess(
                &mut rt::scoped(Status::absl_new_Status_ref_58f20(&raw mut (*Self::self_(this)).base.status_)).0,
            );
        }
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_f409 {
    #[inline]
    pub unsafe fn value(this: *mut Self) -> *mut variant_1f78 {
        if !StatusOr_149d::ok(Self::self_(this)) {
            ThrowBadStatusOrAccess(
                &mut rt::scoped(Status::absl_new_Status_ref_58f20(&raw mut (*Self::self_(this)).base.status_)).0,
            );
        }
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_variant_Flag_Flag {
    #[inline]
    pub unsafe fn value(this: *mut Self) -> *mut variant_Flag_Flag {
        if !StatusOr_variant_Flag_Flag::ok(Self::self_(this)) {
            ThrowBadStatusOrAccess(
                &mut rt::scoped(Status::absl_new_Status_ref_58f20(&raw mut (*Self::self_(this)).base.status_)).0,
            );
        }
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_vector_Edge {
    #[inline]
    pub unsafe fn value(this: *mut Self) -> *mut vector_Edge {
        if !StatusOr_vector_Edge::ok(Self::self_(this)) {
            ThrowBadStatusOrAccess(
                &mut rt::scoped(Status::absl_new_Status_ref_58f20(&raw mut (*Self::self_(this)).base.status_)).0,
            );
        }
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_vector_i32 {
    #[inline]
    pub unsafe fn value(this: *mut Self) -> *mut vector_i32 {
        if !StatusOr_vector_i32::ok(Self::self_(this)) {
            ThrowBadStatusOrAccess(
                &mut rt::scoped(Status::absl_new_Status_ref_58f20(&raw mut (*Self::self_(this)).base.status_)).0,
            );
        }
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_vector_u8 {
    #[inline]
    pub unsafe fn value(this: *mut Self) -> *mut vector_u8 {
        if !StatusOr_vector_u8::ok(Self::self_(this)) {
            ThrowBadStatusOrAccess(
                &mut rt::scoped(Status::absl_new_Status_ref_58f20(&raw mut (*Self::self_(this)).base.status_)).0,
            );
        }
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_vector_u16 {
    #[inline]
    pub unsafe fn value(this: *mut Self) -> *mut __Cr_vector_u16_afb8d {
        if !StatusOr_vector_u16::ok(Self::self_(this)) {
            ThrowBadStatusOrAccess(
                &mut rt::scoped(Status::absl_new_Status_ref_58f20(&raw mut (*Self::self_(this)).base.status_)).0,
            );
        }
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_u8 {
    #[inline]
    pub unsafe fn value(this: *mut Self) -> *mut u8 {
        if !StatusOr_u8::ok(Self::self_(this)) {
            ThrowBadStatusOrAccess(
                &mut rt::scoped(Status::absl_new_Status_ref_58f20(&raw mut (*Self::self_(this)).base.status_)).0,
            );
        }
        (*Self::self_(this)).base.data_()
    }
}

impl OperatorBase_u32 {
    #[inline]
    pub unsafe fn value(this: *mut Self) -> *mut u32 {
        if !StatusOr_u32::ok(Self::self_(this)) {
            ThrowBadStatusOrAccess(
                &mut rt::scoped(Status::absl_new_Status_ref_58f20(&raw mut (*Self::self_(this)).base.status_)).0,
            );
        }
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_u16 {
    #[inline]
    pub unsafe fn value(this: *mut Self) -> *mut u16 {
        if !StatusOr_u16::ok(Self::self_(this)) {
            ThrowBadStatusOrAccess(
                &mut rt::scoped(Status::absl_new_Status_ref_58f20(&raw mut (*Self::self_(this)).base.status_)).0,
            );
        }
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_Flag {
    #[inline]
    pub unsafe fn value(this: *mut Self) -> *mut Flag {
        if !StatusOr_Flag::ok(Self::self_(this)) {
            ThrowBadStatusOrAccess(
                &mut rt::scoped(Status::absl_new_Status_ref_58f20(&raw mut (*Self::self_(this)).base.status_)).0,
            );
        }
        &raw mut (*Self::self_(this)).base.data_
    }
}

impl OperatorBase_string {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *const string { Self::op_deref_const(this) }
}

impl OperatorBase_InputFileComponents {
    #[inline]
    pub unsafe fn op_arrow(this: *mut Self) -> *mut InputFileComponents { Self::op_deref(this) }
}
