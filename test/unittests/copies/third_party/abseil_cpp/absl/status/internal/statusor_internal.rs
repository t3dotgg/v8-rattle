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
use crate::lib::__optional::optional::{__Cr_optional_695cf, __optional_move_base_string_0};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__utility::in_place::in_place_t;
use crate::lib::__vector::vector::vector_string;
use crate::lib::list::{list_6dd3, list_CopyableAny, list_c7b7, list_c801, list_tuple_string_CopyableAny};
use crate::lib::string::string;
use crate::lib::string_view::basic_string_view;
use crate::lib::tuple::{
    __Cr_tuple_273e7, __Cr_tuple_39ed7, tuple_1705, tuple_292b, tuple_4b37, tuple_5abf, tuple_5bd2, tuple_7018,
    tuple_8356, tuple_8723, tuple_ASTNode_CopyableAny_CopyableAny, tuple_CopyableAny_7dda, tuple_CopyableAny_aefe,
    tuple_b38f, tuple_c20e, tuple_d73d, tuple_fff1, tuple_i32_i32_vector_u8, tuple_i32_i32_vector_u8_bool,
    tuple_list_i32_list_i32, tuple_string_CopyableAny, tuple_string_string, tuple_vector_i32_i32,
};
use crate::lib::variant::{
    variant_00fe, variant_37e9, variant_CopyableAny_dc04, variant_CopyableAny_f486, variant_d3fa, variant_e1d0,
};
use crate::test_::unittests::copies::lib::list::list_24c3;
use crate::test_::unittests::copies::lib::tuple::__tuple_impl_d752;
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::status::statusor::StatusOr_068a;
use crate::third_party::abseil_cpp::absl::status::internal::statusor_internal::{
    Helper, OperatorBase, PlacementNew, StatusOrData_Dummy, StatusOrData_optional_string, StatusOrData_string_view,
    StatusOrData_tuple_CopyableAny_CopyableAny, StatusOrData_tuple_tuple_CopyableAny,
    internal_statusor_StatusOrData_af54d, internal_statusor_StatusOrData_c3f43,
};
use crate::third_party::abseil_cpp::absl::status::status::Status;
use crate::third_party::abseil_cpp::absl::status::statusor::{
    StatusOr, StatusOr_bool, StatusOr_string, ThrowBadStatusOrAccess,
};
use crate::third_party::fuzztest::src::common::crashing_input_filename::InputFileComponents;
use crate::third_party::fuzztest::src::common::remote_file::RemoteFile;
use crate::third_party::fuzztest::src::common::remote_file_oss::LocalRemoteFile;
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
use crate::third_party::fuzztest::src::fuzztest::internal::configuration::Configuration;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_grammar_impl::ASTNode;

/// Construct an instance of T in `p` through placement new, passing Args... to
/// the constructor.
/// This abstraction is here mostly for the gcc performance fix.
pub unsafe fn PlacementNew_optional_string(p: *mut rt::c_void, __v: *mut string) {
    __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_ctor_string_ref_389_f6363(
        p as *mut __Cr_optional_695cf<string, __optional_move_base_string_0>,
        __v,
    );
}

/// Helper base class to hold the data and all operations.
/// We move all this to a base class to allow mixing with the appropriate
/// TraitsBase specialization.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusOrData_u8 {
    pub status_: Status,
    /// When T is const, we need some non-const object we can cast to void* for
    /// the placement new. dummy_ is that object.
    pub dummy_: StatusOrData_Dummy<u8>,
}

impl StatusOrData_u8 {
    #[inline(always)]
    pub unsafe fn data_(&self) -> *mut u8 { (&raw const *self as *mut u8).add(8) }
}

impl internal_statusor_StatusOrData_c3f43<*mut RemoteFile> {
    #[inline]
    pub unsafe fn ctor_LocalRemoteFile_ptr(
        this: *mut Self,
        other: *mut internal_statusor_StatusOrData_c3f43<*mut LocalRemoteFile>,
    ) {
        if internal_statusor_StatusOrData_c3f43::<*mut LocalRemoteFile>::ok(other) {
            Self::MakeValue_LocalRemoteFile_ptr(
                this,
                *internal_statusor_StatusOrData_c3f43::<*mut LocalRemoteFile>::MaybeMoveData(other),
            );
            Self::MakeStatus(this);
        } else {
            Self::MakeStatus_Status_ref(this, &raw mut (*other).status_);
        }
    }

    /// Construct the value (ie. data_) through placement new with the passed
    /// argument.
    #[inline]
    pub unsafe fn MakeValue_LocalRemoteFile_ptr(this: *mut Self, arg: *mut LocalRemoteFile) {
        PlacementNew::<*mut RemoteFile>((*this).dummy_() as *mut rt::c_void, arg as *mut RemoteFile);
    }
}

impl StatusOrData_optional_string {
    #[inline]
    pub unsafe fn ctor_string(this: *mut Self, other: *mut internal_statusor_StatusOrData_c3f43<string>) {
        if internal_statusor_StatusOrData_c3f43::<string>::ok(other) {
            Self::MakeValue_string(this, internal_statusor_StatusOrData_c3f43::<string>::MaybeMoveData(other));
            Self::MakeStatus(this);
        } else {
            Self::MakeStatus_Status_ref(this, &raw mut (*other).status_);
        }
    }

    #[inline]
    pub unsafe fn ctor_nullopt_t_ref(this: *mut Self, p1: in_place_t, args: nullopt_t) {
        (*this).data_ = __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_new_nullopt_t_77985(args);
        Self::MakeStatus(this);
    }

    #[inline]
    pub unsafe fn internal_statusor_dtor_6812f(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
            __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_dtor_32709(&raw mut (*this).data_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }

    #[inline]
    pub unsafe fn MakeValue_string(this: *mut Self, arg: *mut string) {
        PlacementNew_optional_string((*this).dummy_() as *mut rt::c_void, arg);
    }
}

impl internal_statusor_StatusOrData_c3f43<Configuration> {
    #[inline]
    pub unsafe fn ctor_Configuration(this: *mut Self, p1: in_place_t, args: *mut Configuration) {
        Configuration::internal_ctor_Configuration_ref_77277(&raw mut (*this).data_, args);
        Self::MakeStatus(this);
    }
}

impl internal_statusor_StatusOrData_c3f43<CopyableAny> {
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

    #[inline]
    pub unsafe fn internal_statusor_dtor_21ba6(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
            CopyableAny::dtor(&raw mut (*this).data_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl internal_statusor_StatusOrData_c3f43<InputFileComponents> {
    #[inline]
    pub unsafe fn ctor_InputFileComponents(this: *mut Self, p1: in_place_t, args: *mut InputFileComponents) {
        InputFileComponents::ctor(&raw mut (*this).data_, args);
        Self::MakeStatus(this);
    }

    #[inline]
    pub unsafe fn internal_statusor_dtor_fd0b6(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
            InputFileComponents::dtor(&raw mut (*this).data_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl internal_statusor_StatusOrData_c3f43<ASTNode> {
    #[inline]
    pub unsafe fn ctor_ASTNode(this: *mut Self, p1: in_place_t, args: *mut ASTNode) {
        ASTNode::grammar_ctor_ASTNode_ref_82944(&raw mut (*this).data_, args);
        Self::MakeStatus(this);
    }

    #[inline]
    pub unsafe fn internal_statusor_dtor_5aeaa(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
            ASTNode::dtor(&raw mut (*this).data_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl internal_statusor_StatusOrData_c3f43<list_24c3> {
    #[inline]
    pub unsafe fn ctor_d4af(this: *mut Self, p1: in_place_t, args: *mut list_24c3) {
        list_24c3::__Cr_ctor_list_24c3_ref_6e85b(&raw mut (*this).data_, args);
        Self::MakeStatus(this);
    }

    #[inline]
    pub unsafe fn internal_statusor_dtor_b37f8(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
            list_24c3::dtor(&raw mut (*this).data_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl internal_statusor_StatusOrData_c3f43<string> {
    #[inline]
    pub unsafe fn ctor_string_in_place_t(this: *mut Self, p1: in_place_t, args: *mut string) {
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).data_, args);
        Self::MakeStatus(this);
    }

    #[inline]
    pub unsafe fn internal_statusor_dtor_85914(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
            string::__Cr_dtor_8796b(&raw mut (*this).data_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_string_view {
    #[inline]
    pub unsafe fn ctor_i8_array_ref(this: *mut Self, p1: in_place_t, args: *const [i8; 12]) {
        (*this).data_ = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(args as *const i8);
        Self::MakeStatus(this);
    }

    #[inline]
    pub unsafe fn ValueOrImpl_i8_array_ref(
        this: *const Self,
        default_value: *const [i8; 16],
    ) -> basic_string_view<i8, char_traits_i8> {
        if Self::ok(this) {
            return (*this).data_;
        }
        basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(default_value as *const i8)
    }
}

impl internal_statusor_StatusOrData_c3f43<tuple_CopyableAny_7dda> {
    #[inline]
    pub unsafe fn ctor_dd30(this: *mut Self, p1: in_place_t, args: *mut tuple_CopyableAny_7dda) {
        (*this).data_ = tuple_CopyableAny_7dda::__Cr_new_tuple_CopyableAny_7dda_ref_2e1f2(args);
        Self::MakeStatus(this);
    }

    #[inline]
    pub unsafe fn internal_statusor_dtor_d1ebf(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
            tuple_CopyableAny_7dda::__Cr_dtor_65ed1(&raw mut (*this).data_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl internal_statusor_StatusOrData_c3f43<tuple_CopyableAny_aefe> {
    #[inline]
    pub unsafe fn ctor_ed53(this: *mut Self, p1: in_place_t, args: *mut tuple_CopyableAny_aefe) {
        (*this).data_ = tuple_CopyableAny_aefe::__Cr_new_tuple_CopyableAny_aefe_ref_adc4c(args);
        Self::MakeStatus(this);
    }

    #[inline]
    pub unsafe fn internal_statusor_dtor_1b5ba(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
            tuple_CopyableAny_aefe::__Cr_dtor_2c7e4(&raw mut (*this).data_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_tuple_CopyableAny_CopyableAny {
    #[inline]
    pub unsafe fn ctor_tuple_CopyableAny_CopyableAny(
        this: *mut Self,
        p1: in_place_t,
        args: *mut __Cr_tuple_273e7<CopyableAny, CopyableAny, __tuple_impl_d752>,
    ) {
        (*this).data_ = __Cr_tuple_273e7::<CopyableAny, CopyableAny, __tuple_impl_d752>::__Cr_new_tuple_CopyableAny_CopyableAny_ref_93e4a(args);
        Self::MakeStatus(this);
    }

    #[inline]
    pub unsafe fn internal_statusor_dtor_888c5(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
            __Cr_tuple_273e7::<CopyableAny, CopyableAny, __tuple_impl_d752>::__Cr_dtor_abd5e(&raw mut (*this).data_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl internal_statusor_StatusOrData_c3f43<__Cr_tuple_39ed7<CopyableAny>> {
    #[inline]
    pub unsafe fn ctor_tuple_CopyableAny(this: *mut Self, p1: in_place_t, args: *mut __Cr_tuple_39ed7<CopyableAny>) {
        (*this).data_ = __Cr_tuple_39ed7::<CopyableAny>::__Cr_new_tuple_CopyableAny_ref_a8ca5(args);
        Self::MakeStatus(this);
    }

    #[inline]
    pub unsafe fn internal_statusor_dtor_69fea(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
            __Cr_tuple_39ed7::<CopyableAny>::__Cr_dtor_3c021(&raw mut (*this).data_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl internal_statusor_StatusOrData_c3f43<tuple_b38f> {
    #[inline]
    pub unsafe fn ctor_7000(this: *mut Self, p1: in_place_t, args: *mut tuple_b38f) {
        (*this).data_ = tuple_b38f::__Cr_new_tuple_b38f_ref_cb8f9(args);
        Self::MakeStatus(this);
    }

    #[inline]
    pub unsafe fn internal_statusor_dtor_d947f(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
            tuple_b38f::__Cr_dtor_73e3b(&raw mut (*this).data_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl internal_statusor_StatusOrData_c3f43<tuple_1705> {
    #[inline]
    pub unsafe fn ctor_fef9(this: *mut Self, p1: in_place_t, args: *mut tuple_1705) {
        (*this).data_ = tuple_1705::__Cr_new_tuple_1705_ref_89fd7(args);
        Self::MakeStatus(this);
    }

    #[inline]
    pub unsafe fn internal_statusor_dtor_7e062(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
            tuple_1705::__Cr_dtor_77a86(&raw mut (*this).data_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl internal_statusor_StatusOrData_c3f43<tuple_c20e> {
    #[inline]
    pub unsafe fn ctor_389e(this: *mut Self, p1: in_place_t, args: *mut tuple_c20e) {
        (*this).data_ = tuple_c20e::__Cr_new_tuple_c20e_ref_03fe5(args);
        Self::MakeStatus(this);
    }

    #[inline]
    pub unsafe fn internal_statusor_dtor_733df(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
            tuple_c20e::__Cr_dtor_ef013(&raw mut (*this).data_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl internal_statusor_StatusOrData_c3f43<tuple_5abf> {
    #[inline]
    pub unsafe fn ctor_ac5d(this: *mut Self, p1: in_place_t, args: *mut tuple_5abf) {
        (*this).data_ = tuple_5abf::__Cr_new_tuple_5abf_ref_f77d4(args);
        Self::MakeStatus(this);
    }

    #[inline]
    pub unsafe fn internal_statusor_dtor_5ec54(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
            tuple_5abf::__Cr_dtor_f6581(&raw mut (*this).data_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl internal_statusor_StatusOrData_c3f43<tuple_8723> {
    #[inline]
    pub unsafe fn ctor_0166(this: *mut Self, p1: in_place_t, args: *mut tuple_8723) {
        tuple_8723::__Cr_ctor_tuple_8723_ref_0bd1f(&raw mut (*this).data_, args);
        Self::MakeStatus(this);
    }

    #[inline]
    pub unsafe fn internal_statusor_dtor_d6458(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
            tuple_8723::__Cr_dtor_72d57(&raw mut (*this).data_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl internal_statusor_StatusOrData_c3f43<tuple_292b> {
    #[inline]
    pub unsafe fn ctor_5737(this: *mut Self, p1: in_place_t, args: *mut tuple_292b) {
        (*this).data_ = tuple_292b::__Cr_new_tuple_292b_ref_3a25d(args);
        Self::MakeStatus(this);
    }

    #[inline]
    pub unsafe fn internal_statusor_dtor_718d0(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
            tuple_292b::__Cr_dtor_b6111(&raw mut (*this).data_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl internal_statusor_StatusOrData_c3f43<tuple_ASTNode_CopyableAny_CopyableAny> {
    #[inline]
    pub unsafe fn ctor_e614(this: *mut Self, p1: in_place_t, args: *mut tuple_ASTNode_CopyableAny_CopyableAny) {
        tuple_ASTNode_CopyableAny_CopyableAny::__Cr_ctor_tuple_ASTNode_CopyableAny_CopyableAny_ref_3ee67(
            &raw mut (*this).data_,
            args,
        );
        Self::MakeStatus(this);
    }

    #[inline]
    pub unsafe fn internal_statusor_dtor_30d6b(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
            tuple_ASTNode_CopyableAny_CopyableAny::__Cr_dtor_88a9f(&raw mut (*this).data_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl internal_statusor_StatusOrData_c3f43<tuple_i32_i32_vector_u8_bool> {
    #[inline]
    pub unsafe fn ctor_tuple_i32_i32_vector_u8_bool(
        this: *mut Self,
        p1: in_place_t,
        args: *mut tuple_i32_i32_vector_u8_bool,
    ) {
        (*this).data_ = tuple_i32_i32_vector_u8_bool::new_tuple_i32_i32_vector_u8_bool_ref(args);
        Self::MakeStatus(this);
    }

    #[inline]
    pub unsafe fn internal_statusor_dtor_de2d7(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
            tuple_i32_i32_vector_u8_bool::__Cr_dtor_38b9f(&raw mut (*this).data_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl internal_statusor_StatusOrData_c3f43<tuple_i32_i32_vector_u8> {
    #[inline]
    pub unsafe fn ctor_tuple_i32_i32_vector_u8(this: *mut Self, p1: in_place_t, args: *mut tuple_i32_i32_vector_u8) {
        (*this).data_ = tuple_i32_i32_vector_u8::new_tuple_i32_i32_vector_u8_ref(args);
        Self::MakeStatus(this);
    }

    #[inline]
    pub unsafe fn internal_statusor_dtor_4e278(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
            tuple_i32_i32_vector_u8::__Cr_dtor_2d5ca(&raw mut (*this).data_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl internal_statusor_StatusOrData_c3f43<tuple_list_i32_list_i32> {
    #[inline]
    pub unsafe fn ctor_tuple_list_i32_list_i32(this: *mut Self, p1: in_place_t, args: *mut tuple_list_i32_list_i32) {
        tuple_list_i32_list_i32::__Cr_ctor_tuple_list_i32_list_i32_ref_50bfa(&raw mut (*this).data_, args);
        Self::MakeStatus(this);
    }

    #[inline]
    pub unsafe fn internal_statusor_dtor_c4fc9(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
            tuple_list_i32_list_i32::__Cr_dtor_9cc93(&raw mut (*this).data_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl internal_statusor_StatusOrData_c3f43<tuple_fff1> {
    #[inline]
    pub unsafe fn ctor_160b(this: *mut Self, p1: in_place_t, args: *mut tuple_fff1) {
        tuple_fff1::__Cr_ctor_tuple_fff1_ref_50875(&raw mut (*this).data_, args);
        Self::MakeStatus(this);
    }

    #[inline]
    pub unsafe fn internal_statusor_dtor_30fb2(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
            tuple_fff1::__Cr_dtor_795da(&raw mut (*this).data_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl internal_statusor_StatusOrData_c3f43<tuple_4b37> {
    #[inline]
    pub unsafe fn ctor_8a14(this: *mut Self, p1: in_place_t, args: *mut tuple_4b37) {
        tuple_4b37::__Cr_ctor_tuple_4b37_ref_9744f(&raw mut (*this).data_, args);
        Self::MakeStatus(this);
    }

    #[inline]
    pub unsafe fn internal_statusor_dtor_50d65(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
            tuple_4b37::__Cr_dtor_e0165(&raw mut (*this).data_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl internal_statusor_StatusOrData_c3f43<tuple_7018> {
    #[inline]
    pub unsafe fn ctor_6a61(this: *mut Self, p1: in_place_t, args: *mut tuple_7018) {
        tuple_7018::__Cr_ctor_tuple_7018_ref_8c52f(&raw mut (*this).data_, args);
        Self::MakeStatus(this);
    }

    #[inline]
    pub unsafe fn internal_statusor_dtor_66676(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
            tuple_7018::__Cr_dtor_2229c(&raw mut (*this).data_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl internal_statusor_StatusOrData_c3f43<tuple_5bd2> {
    #[inline]
    pub unsafe fn ctor_f2bb(this: *mut Self, p1: in_place_t, args: *mut tuple_5bd2) {
        tuple_5bd2::__Cr_ctor_tuple_5bd2_ref_16550(&raw mut (*this).data_, args);
        Self::MakeStatus(this);
    }

    #[inline]
    pub unsafe fn internal_statusor_dtor_e4c00(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
            tuple_5bd2::__Cr_dtor_8935c(&raw mut (*this).data_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl internal_statusor_StatusOrData_c3f43<__Cr_tuple_39ed7<list_24c3>> {
    #[inline]
    pub unsafe fn ctor_b764(this: *mut Self, p1: in_place_t, args: *mut __Cr_tuple_39ed7<list_24c3>) {
        __Cr_tuple_39ed7::<list_24c3>::__Cr_ctor_tuple_44cc_ref_da1a7(&raw mut (*this).data_, args);
        Self::MakeStatus(this);
    }

    #[inline]
    pub unsafe fn internal_statusor_dtor_ac6de(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
            __Cr_tuple_39ed7::<list_24c3>::__Cr_dtor_2724b(&raw mut (*this).data_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl internal_statusor_StatusOrData_c3f43<tuple_string_CopyableAny> {
    #[inline]
    pub unsafe fn ctor_tuple_string_CopyableAny(this: *mut Self, p1: in_place_t, args: *mut tuple_string_CopyableAny) {
        tuple_string_CopyableAny::__Cr_ctor_tuple_string_CopyableAny_ref_1373a(&raw mut (*this).data_, args);
        Self::MakeStatus(this);
    }

    #[inline]
    pub unsafe fn internal_statusor_dtor_b2f03(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
            tuple_string_CopyableAny::__Cr_dtor_b3680(&raw mut (*this).data_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl internal_statusor_StatusOrData_c3f43<tuple_string_string> {
    #[inline]
    pub unsafe fn ctor_tuple_string_string(this: *mut Self, p1: in_place_t, args: *mut tuple_string_string) {
        tuple_string_string::__Cr_ctor_tuple_string_string_ref_a0b05(&raw mut (*this).data_, args);
        Self::MakeStatus(this);
    }

    #[inline]
    pub unsafe fn internal_statusor_dtor_16c43(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
            tuple_string_string::__Cr_dtor_2bba3(&raw mut (*this).data_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl internal_statusor_StatusOrData_c3f43<__Cr_tuple_39ed7<string>> {
    #[inline]
    pub unsafe fn ctor_tuple_string(this: *mut Self, p1: in_place_t, args: *mut __Cr_tuple_39ed7<string>) {
        __Cr_tuple_39ed7::<string>::__Cr_ctor_tuple_string_ref_0aaaf(&raw mut (*this).data_, args);
        Self::MakeStatus(this);
    }

    #[inline]
    pub unsafe fn internal_statusor_dtor_fdc34(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
            __Cr_tuple_39ed7::<string>::__Cr_dtor_2d73a(&raw mut (*this).data_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl internal_statusor_StatusOrData_c3f43<tuple_8356> {
    #[inline]
    pub unsafe fn ctor_4430(this: *mut Self, p1: in_place_t, args: *mut tuple_8356) {
        (*this).data_ = tuple_8356::__Cr_new_tuple_8356_ref_70492(args);
        Self::MakeStatus(this);
    }

    #[inline]
    pub unsafe fn internal_statusor_dtor_d6904(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
            tuple_8356::__Cr_dtor_df4f6(&raw mut (*this).data_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_tuple_tuple_CopyableAny {
    #[inline]
    pub unsafe fn ctor_tuple_tuple_CopyableAny(
        this: *mut Self,
        p1: in_place_t,
        args: *mut __Cr_tuple_39ed7<__Cr_tuple_39ed7<CopyableAny>>,
    ) {
        (*this).data_ =
            __Cr_tuple_39ed7::<__Cr_tuple_39ed7<CopyableAny>>::__Cr_new_tuple_tuple_CopyableAny_ref_7e915(args);
        Self::MakeStatus(this);
    }

    #[inline]
    pub unsafe fn internal_statusor_dtor_dbf15(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
            __Cr_tuple_39ed7::<__Cr_tuple_39ed7<CopyableAny>>::__Cr_dtor_1737f(&raw mut (*this).data_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl internal_statusor_StatusOrData_c3f43<__Cr_tuple_39ed7<tuple_fff1>> {
    #[inline]
    pub unsafe fn ctor_b8c6(this: *mut Self, p1: in_place_t, args: *mut __Cr_tuple_39ed7<tuple_fff1>) {
        __Cr_tuple_39ed7::<tuple_fff1>::__Cr_ctor_tuple_59d1_ref_9f9d3(&raw mut (*this).data_, args);
        Self::MakeStatus(this);
    }

    #[inline]
    pub unsafe fn internal_statusor_dtor_c0991(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
            __Cr_tuple_39ed7::<tuple_fff1>::__Cr_dtor_a6ef5(&raw mut (*this).data_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl internal_statusor_StatusOrData_c3f43<tuple_d73d> {
    #[inline]
    pub unsafe fn ctor_405f(this: *mut Self, p1: in_place_t, args: *mut tuple_d73d) {
        tuple_d73d::__Cr_ctor_tuple_d73d_ref_b9fff(&raw mut (*this).data_, args);
        Self::MakeStatus(this);
    }

    #[inline]
    pub unsafe fn internal_statusor_dtor_79b1d(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
            tuple_d73d::__Cr_dtor_7c047(&raw mut (*this).data_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl internal_statusor_StatusOrData_c3f43<tuple_vector_i32_i32> {
    #[inline]
    pub unsafe fn ctor_tuple_vector_i32_i32(this: *mut Self, p1: in_place_t, args: *mut tuple_vector_i32_i32) {
        (*this).data_ = tuple_vector_i32_i32::new_tuple_vector_i32_i32_ref(args);
        Self::MakeStatus(this);
    }

    #[inline]
    pub unsafe fn internal_statusor_dtor_05a5f(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
            tuple_vector_i32_i32::__Cr_dtor_7580d(&raw mut (*this).data_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl internal_statusor_StatusOrData_c3f43<variant_CopyableAny_dc04> {
    #[inline]
    pub unsafe fn ctor_b524(this: *mut Self, p1: in_place_t, args: *mut variant_CopyableAny_dc04) {
        variant_CopyableAny_dc04::__Cr_ctor_variant_CopyableAny_dc04_ref_29f64(&raw mut (*this).data_, args);
        Self::MakeStatus(this);
    }

    #[inline]
    pub unsafe fn internal_statusor_dtor_77184(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
            variant_CopyableAny_dc04::__Cr_dtor_3abf6(&raw mut (*this).data_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl internal_statusor_StatusOrData_c3f43<variant_CopyableAny_f486> {
    #[inline]
    pub unsafe fn ctor_efc1(this: *mut Self, p1: in_place_t, args: *mut variant_CopyableAny_f486) {
        variant_CopyableAny_f486::__Cr_ctor_variant_CopyableAny_f486_ref_4af43(&raw mut (*this).data_, args);
        Self::MakeStatus(this);
    }

    #[inline]
    pub unsafe fn internal_statusor_dtor_38f81(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
            variant_CopyableAny_f486::__Cr_dtor_d8613(&raw mut (*this).data_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl internal_statusor_StatusOrData_c3f43<variant_d3fa> {
    #[inline]
    pub unsafe fn ctor_84d2(this: *mut Self, p1: in_place_t, args: *mut variant_d3fa) {
        variant_d3fa::__Cr_ctor_variant_d3fa_ref_a55b2(&raw mut (*this).data_, args);
        Self::MakeStatus(this);
    }

    #[inline]
    pub unsafe fn internal_statusor_dtor_4a202(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
            variant_d3fa::__Cr_dtor_23405(&raw mut (*this).data_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl internal_statusor_StatusOrData_c3f43<variant_e1d0> {
    #[inline]
    pub unsafe fn ctor_9c65(this: *mut Self, p1: in_place_t, args: *mut variant_e1d0) {
        variant_e1d0::__Cr_ctor_variant_e1d0_ref_67dd9(&raw mut (*this).data_, args);
        Self::MakeStatus(this);
    }

    #[inline]
    pub unsafe fn internal_statusor_dtor_b5bb1(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
            variant_e1d0::__Cr_dtor_9b7cf(&raw mut (*this).data_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl internal_statusor_StatusOrData_c3f43<variant_00fe> {
    #[inline]
    pub unsafe fn ctor_ef7f(this: *mut Self, p1: in_place_t, args: *mut variant_00fe) {
        variant_00fe::__Cr_ctor_variant_00fe_ref_5fe48(&raw mut (*this).data_, args);
        Self::MakeStatus(this);
    }

    #[inline]
    pub unsafe fn internal_statusor_dtor_d6430(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
            variant_00fe::__Cr_dtor_8283d(&raw mut (*this).data_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl internal_statusor_StatusOrData_c3f43<variant_37e9> {
    #[inline]
    pub unsafe fn ctor_b94b(this: *mut Self, p1: in_place_t, args: *mut variant_37e9) {
        variant_37e9::__Cr_ctor_variant_37e9_ref_4c451(&raw mut (*this).data_, args);
        Self::MakeStatus(this);
    }

    #[inline]
    pub unsafe fn internal_statusor_dtor_f043d(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
            variant_37e9::__Cr_dtor_91a2f(&raw mut (*this).data_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl StatusOrData_u8 {
    #[inline]
    pub unsafe fn ctor_u8(this: *mut Self, p1: in_place_t, args: u8) {
        *(*this).data_() = args;
        Self::MakeStatus(this);
    }

    #[inline]
    pub unsafe fn ctor_const_Status_0(this: *mut Self, v: *const Status) {
        (*this).status_ = Status::absl_new_Status_ref_6cf16(v);
        Self::EnsureNotOk(this);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }

    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { Status::ok(&raw const (*this).status_) }

    #[inline]
    pub unsafe fn EnsureOk(this: *const Self) {
        if !Self::ok(this) {
            Helper::Crash(&raw const (*this).status_);
        }
    }

    #[inline]
    pub unsafe fn EnsureNotOk(this: *mut Self) {
        if Self::ok(this) {
            Helper::HandleInvalidStatusCtorArg(&raw mut (*this).status_);
        }
    }

    /// Construct the status (ie. status_) through placement new with the passed
    /// argument.
    #[inline]
    pub unsafe fn MakeStatus(this: *mut Self) {
        PlacementNew::<Status>(&raw mut (*this).status_ as *mut rt::c_void, Status::new());
    }
}

impl internal_statusor_StatusOrData_af54d<bool> {
    #[inline]
    pub unsafe fn ctor_Status_0(this: *mut Self, v: *mut Status) {
        (*this).status_ = Status::absl_new_Status_ref_58f20(v);
        Self::EnsureNotOk(this);
    }
}

impl internal_statusor_StatusOrData_c3f43<list_CopyableAny> {
    #[inline]
    pub unsafe fn internal_statusor_dtor_57b9a(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
            list_CopyableAny::__Cr_dtor_47ce2(&raw mut (*this).data_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl internal_statusor_StatusOrData_c3f43<list_6dd3> {
    #[inline]
    pub unsafe fn internal_statusor_dtor_f129d(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
            list_6dd3::__Cr_dtor_335b2(&raw mut (*this).data_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl internal_statusor_StatusOrData_c3f43<list_tuple_string_CopyableAny> {
    #[inline]
    pub unsafe fn internal_statusor_dtor_1885f(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
            list_tuple_string_CopyableAny::__Cr_dtor_f588a(&raw mut (*this).data_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl internal_statusor_StatusOrData_c3f43<list_c7b7> {
    #[inline]
    pub unsafe fn internal_statusor_dtor_b60b7(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
            list_c7b7::__Cr_dtor_9e5d6(&raw mut (*this).data_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl internal_statusor_StatusOrData_c3f43<__Cr_tuple_39ed7<list_CopyableAny>> {
    #[inline]
    pub unsafe fn internal_statusor_dtor_8e17e(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
            __Cr_tuple_39ed7::<list_CopyableAny>::__Cr_dtor_987c6(&raw mut (*this).data_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl internal_statusor_StatusOrData_c3f43<__Cr_tuple_39ed7<list_tuple_string_CopyableAny>> {
    #[inline]
    pub unsafe fn internal_statusor_dtor_3b428(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
            __Cr_tuple_39ed7::<list_tuple_string_CopyableAny>::__Cr_dtor_3876e(&raw mut (*this).data_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl internal_statusor_StatusOrData_c3f43<__Cr_tuple_39ed7<list_c801>> {
    #[inline]
    pub unsafe fn internal_statusor_dtor_12670(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
            __Cr_tuple_39ed7::<list_c801>::__Cr_dtor_33bbd(&raw mut (*this).data_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl internal_statusor_StatusOrData_c3f43<vector_string> {
    #[inline]
    pub unsafe fn internal_statusor_dtor_c96c0(this: *mut Self) {
        if Self::ok(this) {
            Status::dtor(&raw mut (*this).status_);
            vector_string::__Cr_dtor_617c0(&raw mut (*this).data_);
        } else {
            Status::dtor(&raw mut (*this).status_);
        }
    }
}

impl OperatorBase<string> {
    #[inline]
    pub unsafe fn self__const(this: *const Self) -> *const StatusOr_string { this as *const StatusOr_string }

    #[inline]
    pub unsafe fn op_deref_const(this: *const Self) -> *const string {
        internal_statusor_StatusOrData_c3f43::<string>::EnsureOk(
            Self::self__const(this) as *const internal_statusor_StatusOrData_c3f43<string>
        );
        &raw const (*Self::self__const(this)).base.data_
    }

    #[inline]
    pub unsafe fn op_arrow_const(this: *const Self) -> *const string { Self::op_deref_const(this) }
}

impl OperatorBase<bool> {
    #[inline]
    pub unsafe fn internal_statusor_op_deref_24ce3(this: *mut Self) -> *mut bool {
        internal_statusor_StatusOrData_af54d::<bool>::EnsureOk(
            Self::self_::<StatusOr_bool>(this) as *const internal_statusor_StatusOrData_af54d<bool>
        );
        (*Self::self_::<StatusOr_bool>(this)).base.data_()
    }
}

impl OperatorBase<variant_37e9> {
    #[inline]
    pub unsafe fn internal_statusor_op_deref_b5e66(this: *mut Self) -> *mut variant_37e9 {
        internal_statusor_StatusOrData_c3f43::<variant_37e9>::EnsureOk(
            Self::self_::<StatusOr_068a>(this) as *const internal_statusor_StatusOrData_c3f43<variant_37e9>
        );
        &raw mut (*Self::self_::<StatusOr_068a>(this)).base.data_
    }

    #[inline]
    pub unsafe fn internal_statusor_value_65dbd(this: *mut Self) -> *mut variant_37e9 {
        if !StatusOr_068a::ok(Self::self_::<StatusOr_068a>(this)) {
            ThrowBadStatusOrAccess(
                &mut rt::scoped(Status::absl_new_Status_ref_58f20(
                    &raw mut (*Self::self_::<StatusOr_068a>(this)).base.status_,
                ))
                .0,
            );
        }
        &raw mut (*Self::self_::<StatusOr_068a>(this)).base.data_
    }
}

impl OperatorBase<u8> {
    #[inline]
    pub unsafe fn internal_statusor_op_deref_22855(this: *mut Self) -> *mut u8 {
        StatusOrData_u8::EnsureOk(Self::self_::<StatusOr<u8, StatusOrData_u8>>(this) as *const StatusOrData_u8);
        (*Self::self_::<StatusOr<u8, StatusOrData_u8>>(this)).base.data_()
    }

    #[inline]
    pub unsafe fn internal_statusor_value_6b8cb(this: *mut Self) -> *mut u8 {
        if !StatusOr::<u8, StatusOrData_u8>::absl_ok_const_265d6(Self::self_::<StatusOr<u8, StatusOrData_u8>>(this)) {
            ThrowBadStatusOrAccess(
                &mut rt::scoped(Status::absl_new_Status_ref_58f20(
                    &raw mut (*Self::self_::<StatusOr<u8, StatusOrData_u8>>(this)).base.status_,
                ))
                .0,
            );
        }
        (*Self::self_::<StatusOr<u8, StatusOrData_u8>>(this)).base.data_()
    }
}

impl OperatorBase<InputFileComponents> {
    #[inline]
    pub unsafe fn op_arrow(this: *mut Self) -> *mut InputFileComponents { Self::internal_statusor_op_deref_a93c3(this) }
}
