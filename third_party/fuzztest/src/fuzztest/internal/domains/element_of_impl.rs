// Copyright 2022 Google LLC
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//      http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// From third_party/fuzztest/src/fuzztest/internal/domains/element_of_impl.h

use crate::experimental::fuzztests::modules_fuzztest::{
    DefaultExportKind, DriverActionKind, EdgeKind, OpKind, SyntheticModuleKind, ThenSettleKind, WrapperKind,
};
use crate::imports::{Json_ctor_Value_ref_e9d08, ctor_i8_ptr_i32_i8_ptr};
use crate::lib::__iterator::wrap_iter::op_eq___wrap_iter_const_i8_ptr_ref;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__vector::vector_bool::vector_bool;
use crate::lib::json::value::Value;
use crate::lib::string_view::string_view;
use crate::lib::third_party::abseil_cpp::absl::log::internal::log_message::{LogMessage, LogMessageFatal};
use crate::lib::third_party::abseil_cpp::absl::log::internal::voidify::Voidify;
use crate::lib::third_party::abseil_cpp::absl::random::bit_gen_ref::BitGenRef;
use crate::lib::third_party::abseil_cpp::absl::random::distributions::Uniform_usize_BitGenRef_ref;
use crate::lib::third_party::abseil_cpp::absl::types::source_location::{SourceLocation, SourceLocation_PrivateTag};
use crate::src::base::strong_alias::SharedFlag;
use crate::src::copies::lib::__algorithm::find::find___wrap_iter_const_i8_ptr_i8;
use crate::src::copies::lib::__iterator::wrap_iter::{
    op_eq___wrap_iter_const_i32_ptr_ref, op_eq___wrap_iter_const_u32_ptr_ref, op_sub_const_i32_ptr,
    op_sub_const_i8_ptr, op_sub_const_u32_ptr,
};
use crate::src::copies::lib::__vector::vector::{
    __Cr_vector_u16_afb8d, vector_ValueType, vector_i32, vector_i8, vector_u32, vector_u8, vector_vector_u16,
    vector_vector_u8,
};
use crate::src::wasm::value_type::{GenericKind, Nullability, ValueType};
use crate::src::wasm::wasm_opcodes::WasmOpcode;
use crate::test_::unittests::copies::lib::__algorithm::find::{
    find_0efd, find_209e, find_2a3f, find_36eb, find_4f18, find_8371, find_99cb, find___wrap_iter_const_i32_ptr_i32,
    find___wrap_iter_const_u32_ptr_u32, find_aa48, find_ac6d, find_de62, find_f57d,
};
use crate::test_::unittests::copies::lib::__bit_reference::{op_eq, op_sub};
use crate::test_::unittests::copies::lib::__iterator::wrap_iter::{
    op_eq___wrap_iter_const_DefaultExportKind_ptr_ref, op_eq___wrap_iter_const_DriverActionKind_ptr_ref,
    op_eq___wrap_iter_const_EdgeKind_ptr_ref, op_eq___wrap_iter_const_GenericKind_ptr_ref,
    op_eq___wrap_iter_const_Nullability_ptr_ref, op_eq___wrap_iter_const_OpKind_ptr_ref,
    op_eq___wrap_iter_const_SyntheticModuleKind_ptr_ref, op_eq___wrap_iter_const_ThenSettleKind_ptr_ref,
    op_eq___wrap_iter_const_WasmOpcode_ptr_ref, op_eq___wrap_iter_const_WrapperKind_ptr_ref,
    op_sub_const_DefaultExportKind_ptr, op_sub_const_DriverActionKind_ptr, op_sub_const_EdgeKind_ptr,
    op_sub_const_GenericKind_ptr, op_sub_const_Nullability_ptr, op_sub_const_OpKind_ptr,
    op_sub_const_SyntheticModuleKind_ptr, op_sub_const_ThenSettleKind_ptr, op_sub_const_WasmOpcode_ptr,
    op_sub_const_WrapperKind_ptr,
};
use crate::test_::unittests::copies::lib::__optional::optional::optional_ElementOfImplCorpusType;
use crate::test_::unittests::copies::lib::__vector::vector::{
    __Cr_vector_Value_e452e, vector_DefaultExportKind, vector_DriverActionKind, vector_EdgeKind,
    vector_FuzzExtMulPairwiseTree, vector_GenericKind, vector_Nullability, vector_OpKind, vector_SharedFlag,
    vector_SyntheticModuleKind, vector_ThenSettleKind, vector_WasmOpcode, vector_WrapperKind,
};
use crate::test_::unittests::wasm::simd_cross_compiler_determinism_fuzztest::FuzzExtMulPairwiseTree;
use crate::third_party::abseil_cpp::absl::status::status::{InvalidArgumentError, OkStatus, Status};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_base::{
    DomainBase_0517, DomainBase_13ac, DomainBase_25d2, DomainBase_317a, DomainBase_345e, DomainBase_34b5,
    DomainBase_51e0, DomainBase_529d, DomainBase_603d, DomainBase_6bb3, DomainBase_86e0, DomainBase_89a5,
    DomainBase_8c46, DomainBase_9756, DomainBase_ElementOfImpl_i8_7875, DomainBase_a74b, DomainBase_d061,
    DomainBase_ed6c, DomainBase_f526, DomainBase_f5fa,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::mutation_metadata::MutationMetadata;
use crate::third_party::fuzztest::src::fuzztest::internal::serialization::IRObject;
use crate::third_party::fuzztest::src::fuzztest::internal::type_support::{
    AutodetectAggregatePrinter, AutodetectTypePrinter_DefaultExportKind, AutodetectTypePrinter_DriverActionKind,
    AutodetectTypePrinter_EdgeKind, AutodetectTypePrinter_FuzzExtMulPairwiseTree, AutodetectTypePrinter_GenericKind,
    AutodetectTypePrinter_Nullability, AutodetectTypePrinter_OpKind, AutodetectTypePrinter_SharedFlag,
    AutodetectTypePrinter_SyntheticModuleKind, AutodetectTypePrinter_ThenSettleKind, AutodetectTypePrinter_Value,
    AutodetectTypePrinter_ValueType, AutodetectTypePrinter_WasmOpcode, AutodetectTypePrinter_WrapperKind,
    AutodetectTypePrinter_bool, AutodetectTypePrinter_i32, AutodetectTypePrinter_i8, AutodetectTypePrinter_u32,
    AutodetectTypePrinter_vector_u16, AutodetectTypePrinter_vector_u8, IntegralPrinter, StringPrinter, UnknownPrinter,
};

pub type ElementOfImplCorpusType = usize;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementOfImpl_Value {
    pub base: DomainBase_d061,
    pub values_: __Cr_vector_Value_e452e,
}

impl rt::Destroy for ElementOfImpl_Value {
    #[inline(always)]
    unsafe fn destroy(this: *mut ElementOfImpl_Value) { ElementOfImpl_Value::dtor(this) }
}

impl ElementOfImpl_Value {
    #[inline]
    pub unsafe fn new(p1: *mut Self) -> Self {
        Self {
            base: DomainBase_d061::new_DomainBase_d061_ref(p1 as *mut DomainBase_d061),
            values_: __Cr_vector_Value_e452e::new_vector_Value_ref(&raw mut (*p1).values_),
        }
    }

    #[inline]
    pub unsafe fn ctor_ElementOfImpl_Value_ref(this: *mut Self, p1: *const Self) {
        DomainBase_d061::ctor(this as *mut DomainBase_d061, p1 as *const DomainBase_d061);
        __Cr_vector_Value_e452e::ctor(&raw mut (*this).values_, &raw const (*p1).values_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_vector_Value_e452e::dtor(&raw mut (*this).values_);
        DomainBase_d061::dtor(this as *mut DomainBase_d061);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementOfImpl_bool {
    pub base: DomainBase_a74b,
    pub values_: vector_bool,
}

impl rt::Destroy for ElementOfImpl_bool {
    #[inline(always)]
    unsafe fn destroy(this: *mut ElementOfImpl_bool) { ElementOfImpl_bool::dtor(this) }
}

impl ElementOfImpl_bool {
    #[inline]
    pub unsafe fn new(p1: *mut Self) -> Self {
        Self {
            base: DomainBase_a74b::new_DomainBase_a74b_ref(p1 as *mut DomainBase_a74b),
            values_: vector_bool::new_vector_bool_ref(&raw mut (*p1).values_),
        }
    }

    #[inline]
    pub unsafe fn ctor_ElementOfImpl_bool_ref(this: *mut Self, p1: *const Self) {
        DomainBase_a74b::ctor(this as *mut DomainBase_a74b, p1 as *const DomainBase_a74b);
        vector_bool::ctor_vector_bool_ref(&raw mut (*this).values_, &raw const (*p1).values_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_bool::dtor(&raw mut (*this).values_);
        DomainBase_a74b::dtor(this as *mut DomainBase_a74b);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementOfImpl_i8 {
    pub base: DomainBase_ElementOfImpl_i8_7875,
    pub values_: vector_i8,
}

impl rt::Destroy for ElementOfImpl_i8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut ElementOfImpl_i8) { ElementOfImpl_i8::dtor(this) }
}

impl ElementOfImpl_i8 {
    #[inline]
    pub unsafe fn new(p1: *mut Self) -> Self {
        Self {
            base: DomainBase_ElementOfImpl_i8_7875::new_DomainBase_ElementOfImpl_i8_7875_ref(
                p1 as *mut DomainBase_ElementOfImpl_i8_7875,
            ),
            values_: vector_i8::new_vector_i8_ref(&raw mut (*p1).values_),
        }
    }

    #[inline]
    pub unsafe fn ctor_ElementOfImpl_i8_ref(this: *mut Self, p1: *const Self) {
        DomainBase_ElementOfImpl_i8_7875::ctor(
            this as *mut DomainBase_ElementOfImpl_i8_7875,
            p1 as *const DomainBase_ElementOfImpl_i8_7875,
        );
        vector_i8::ctor_vector_i8_ref(&raw mut (*this).values_, &raw const (*p1).values_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_i8::dtor(&raw mut (*this).values_);
        DomainBase_ElementOfImpl_i8_7875::dtor(this as *mut DomainBase_ElementOfImpl_i8_7875);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementOfImpl_i32 {
    pub base: DomainBase_529d,
    pub values_: vector_i32,
}

impl rt::Destroy for ElementOfImpl_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut ElementOfImpl_i32) { ElementOfImpl_i32::dtor(this) }
}

impl ElementOfImpl_i32 {
    #[inline]
    pub unsafe fn new(p1: *mut Self) -> Self {
        Self {
            base: DomainBase_529d::new_DomainBase_529d_ref(p1 as *mut DomainBase_529d),
            values_: vector_i32::new_vector_i32_ref(&raw mut (*p1).values_),
        }
    }

    #[inline]
    pub unsafe fn ctor_ElementOfImpl_i32_ref(this: *mut Self, p1: *const Self) {
        DomainBase_529d::ctor(this as *mut DomainBase_529d, p1 as *const DomainBase_529d);
        vector_i32::ctor_vector_i32_ref(&raw mut (*this).values_, &raw const (*p1).values_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_i32::dtor(&raw mut (*this).values_);
        DomainBase_529d::dtor(this as *mut DomainBase_529d);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementOfImpl_vector_u8 {
    pub base: DomainBase_f526,
    pub values_: vector_vector_u8,
}

impl rt::Destroy for ElementOfImpl_vector_u8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut ElementOfImpl_vector_u8) { ElementOfImpl_vector_u8::dtor(this) }
}

impl ElementOfImpl_vector_u8 {
    #[inline]
    pub unsafe fn new(p1: *mut Self) -> Self {
        Self {
            base: DomainBase_f526::new_DomainBase_f526_ref(p1 as *mut DomainBase_f526),
            values_: vector_vector_u8::new_vector_vector_u8_ref(&raw mut (*p1).values_),
        }
    }

    #[inline]
    pub unsafe fn ctor_ElementOfImpl_vector_u8_ref(this: *mut Self, p1: *const Self) {
        DomainBase_f526::ctor(this as *mut DomainBase_f526, p1 as *const DomainBase_f526);
        vector_vector_u8::ctor(&raw mut (*this).values_, &raw const (*p1).values_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_vector_u8::dtor(&raw mut (*this).values_);
        DomainBase_f526::dtor(this as *mut DomainBase_f526);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementOfImpl_vector_u16 {
    pub base: DomainBase_0517,
    pub values_: vector_vector_u16,
}

impl rt::Destroy for ElementOfImpl_vector_u16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut ElementOfImpl_vector_u16) { ElementOfImpl_vector_u16::dtor(this) }
}

impl ElementOfImpl_vector_u16 {
    #[inline]
    pub unsafe fn new(p1: *mut Self) -> Self {
        Self {
            base: DomainBase_0517::new_DomainBase_0517_ref(p1 as *mut DomainBase_0517),
            values_: vector_vector_u16::new_vector_vector_u16_ref(&raw mut (*p1).values_),
        }
    }

    #[inline]
    pub unsafe fn ctor_ElementOfImpl_vector_u16_ref(this: *mut Self, p1: *const Self) {
        DomainBase_0517::ctor(this as *mut DomainBase_0517, p1 as *const DomainBase_0517);
        vector_vector_u16::ctor(&raw mut (*this).values_, &raw const (*p1).values_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_vector_u16::dtor(&raw mut (*this).values_);
        DomainBase_0517::dtor(this as *mut DomainBase_0517);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementOfImpl_u32 {
    pub base: DomainBase_603d,
    pub values_: vector_u32,
}

impl rt::Destroy for ElementOfImpl_u32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut ElementOfImpl_u32) { ElementOfImpl_u32::dtor(this) }
}

impl ElementOfImpl_u32 {
    #[inline]
    pub unsafe fn new(p1: *mut Self) -> Self {
        Self {
            base: DomainBase_603d::new_DomainBase_603d_ref(p1 as *mut DomainBase_603d),
            values_: vector_u32::new_vector_u32_ref(&raw mut (*p1).values_),
        }
    }

    #[inline]
    pub unsafe fn ctor_ElementOfImpl_u32_ref(this: *mut Self, p1: *const Self) {
        DomainBase_603d::ctor(this as *mut DomainBase_603d, p1 as *const DomainBase_603d);
        vector_u32::ctor_vector_u32_ref(&raw mut (*this).values_, &raw const (*p1).values_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_u32::dtor(&raw mut (*this).values_);
        DomainBase_603d::dtor(this as *mut DomainBase_603d);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementOfImpl_DefaultExportKind {
    pub base: DomainBase_51e0,
    pub values_: vector_DefaultExportKind,
}

impl rt::Destroy for ElementOfImpl_DefaultExportKind {
    #[inline(always)]
    unsafe fn destroy(this: *mut ElementOfImpl_DefaultExportKind) { ElementOfImpl_DefaultExportKind::dtor(this) }
}

impl ElementOfImpl_DefaultExportKind {
    #[inline]
    pub unsafe fn new(p1: *mut Self) -> Self {
        Self {
            base: DomainBase_51e0::new_DomainBase_51e0_ref(p1 as *mut DomainBase_51e0),
            values_: vector_DefaultExportKind::new(&raw mut (*p1).values_),
        }
    }

    #[inline]
    pub unsafe fn ctor_ElementOfImpl_DefaultExportKind_ref(this: *mut Self, p1: *const Self) {
        DomainBase_51e0::ctor(this as *mut DomainBase_51e0, p1 as *const DomainBase_51e0);
        vector_DefaultExportKind::ctor(&raw mut (*this).values_, &raw const (*p1).values_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_DefaultExportKind::dtor(&raw mut (*this).values_);
        DomainBase_51e0::dtor(this as *mut DomainBase_51e0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementOfImpl_DriverActionKind {
    pub base: DomainBase_317a,
    pub values_: vector_DriverActionKind,
}

impl rt::Destroy for ElementOfImpl_DriverActionKind {
    #[inline(always)]
    unsafe fn destroy(this: *mut ElementOfImpl_DriverActionKind) { ElementOfImpl_DriverActionKind::dtor(this) }
}

impl ElementOfImpl_DriverActionKind {
    #[inline]
    pub unsafe fn new(p1: *mut Self) -> Self {
        Self {
            base: DomainBase_317a::new_DomainBase_317a_ref(p1 as *mut DomainBase_317a),
            values_: vector_DriverActionKind::new(&raw mut (*p1).values_),
        }
    }

    #[inline]
    pub unsafe fn ctor_ElementOfImpl_DriverActionKind_ref(this: *mut Self, p1: *const Self) {
        DomainBase_317a::ctor(this as *mut DomainBase_317a, p1 as *const DomainBase_317a);
        vector_DriverActionKind::ctor(&raw mut (*this).values_, &raw const (*p1).values_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_DriverActionKind::dtor(&raw mut (*this).values_);
        DomainBase_317a::dtor(this as *mut DomainBase_317a);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementOfImpl_EdgeKind {
    pub base: DomainBase_25d2,
    pub values_: vector_EdgeKind,
}

impl rt::Destroy for ElementOfImpl_EdgeKind {
    #[inline(always)]
    unsafe fn destroy(this: *mut ElementOfImpl_EdgeKind) { ElementOfImpl_EdgeKind::dtor(this) }
}

impl ElementOfImpl_EdgeKind {
    #[inline]
    pub unsafe fn new(p1: *mut Self) -> Self {
        Self {
            base: DomainBase_25d2::new_DomainBase_25d2_ref(p1 as *mut DomainBase_25d2),
            values_: vector_EdgeKind::new(&raw mut (*p1).values_),
        }
    }

    #[inline]
    pub unsafe fn ctor_ElementOfImpl_EdgeKind_ref(this: *mut Self, p1: *const Self) {
        DomainBase_25d2::ctor(this as *mut DomainBase_25d2, p1 as *const DomainBase_25d2);
        vector_EdgeKind::ctor(&raw mut (*this).values_, &raw const (*p1).values_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_EdgeKind::dtor(&raw mut (*this).values_);
        DomainBase_25d2::dtor(this as *mut DomainBase_25d2);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementOfImpl_OpKind {
    pub base: DomainBase_345e,
    pub values_: vector_OpKind,
}

impl rt::Destroy for ElementOfImpl_OpKind {
    #[inline(always)]
    unsafe fn destroy(this: *mut ElementOfImpl_OpKind) { ElementOfImpl_OpKind::dtor(this) }
}

impl ElementOfImpl_OpKind {
    #[inline]
    pub unsafe fn new(p1: *mut Self) -> Self {
        Self {
            base: DomainBase_345e::new_DomainBase_345e_ref(p1 as *mut DomainBase_345e),
            values_: vector_OpKind::new(&raw mut (*p1).values_),
        }
    }

    #[inline]
    pub unsafe fn ctor_ElementOfImpl_OpKind_ref(this: *mut Self, p1: *const Self) {
        DomainBase_345e::ctor(this as *mut DomainBase_345e, p1 as *const DomainBase_345e);
        vector_OpKind::ctor(&raw mut (*this).values_, &raw const (*p1).values_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_OpKind::dtor(&raw mut (*this).values_);
        DomainBase_345e::dtor(this as *mut DomainBase_345e);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementOfImpl_SyntheticModuleKind {
    pub base: DomainBase_9756,
    pub values_: vector_SyntheticModuleKind,
}

impl rt::Destroy for ElementOfImpl_SyntheticModuleKind {
    #[inline(always)]
    unsafe fn destroy(this: *mut ElementOfImpl_SyntheticModuleKind) { ElementOfImpl_SyntheticModuleKind::dtor(this) }
}

impl ElementOfImpl_SyntheticModuleKind {
    #[inline]
    pub unsafe fn new(p1: *mut Self) -> Self {
        Self {
            base: DomainBase_9756::new_DomainBase_9756_ref(p1 as *mut DomainBase_9756),
            values_: vector_SyntheticModuleKind::new_vector_SyntheticModuleKind_ref(&raw mut (*p1).values_),
        }
    }

    #[inline]
    pub unsafe fn ctor_ElementOfImpl_SyntheticModuleKind_ref(this: *mut Self, p1: *const Self) {
        DomainBase_9756::ctor(this as *mut DomainBase_9756, p1 as *const DomainBase_9756);
        vector_SyntheticModuleKind::ctor(&raw mut (*this).values_, &raw const (*p1).values_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_SyntheticModuleKind::dtor(&raw mut (*this).values_);
        DomainBase_9756::dtor(this as *mut DomainBase_9756);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementOfImpl_ThenSettleKind {
    pub base: DomainBase_6bb3,
    pub values_: vector_ThenSettleKind,
}

impl rt::Destroy for ElementOfImpl_ThenSettleKind {
    #[inline(always)]
    unsafe fn destroy(this: *mut ElementOfImpl_ThenSettleKind) { ElementOfImpl_ThenSettleKind::dtor(this) }
}

impl ElementOfImpl_ThenSettleKind {
    #[inline]
    pub unsafe fn new(p1: *mut Self) -> Self {
        Self {
            base: DomainBase_6bb3::new_DomainBase_6bb3_ref(p1 as *mut DomainBase_6bb3),
            values_: vector_ThenSettleKind::new(&raw mut (*p1).values_),
        }
    }

    #[inline]
    pub unsafe fn ctor_ElementOfImpl_ThenSettleKind_ref(this: *mut Self, p1: *const Self) {
        DomainBase_6bb3::ctor(this as *mut DomainBase_6bb3, p1 as *const DomainBase_6bb3);
        vector_ThenSettleKind::ctor(&raw mut (*this).values_, &raw const (*p1).values_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_ThenSettleKind::dtor(&raw mut (*this).values_);
        DomainBase_6bb3::dtor(this as *mut DomainBase_6bb3);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementOfImpl_WrapperKind {
    pub base: DomainBase_f5fa,
    pub values_: vector_WrapperKind,
}

impl rt::Destroy for ElementOfImpl_WrapperKind {
    #[inline(always)]
    unsafe fn destroy(this: *mut ElementOfImpl_WrapperKind) { ElementOfImpl_WrapperKind::dtor(this) }
}

impl ElementOfImpl_WrapperKind {
    #[inline]
    pub unsafe fn new(p1: *mut Self) -> Self {
        Self {
            base: DomainBase_f5fa::new_DomainBase_f5fa_ref(p1 as *mut DomainBase_f5fa),
            values_: vector_WrapperKind::new(&raw mut (*p1).values_),
        }
    }

    #[inline]
    pub unsafe fn ctor_ElementOfImpl_WrapperKind_ref(this: *mut Self, p1: *const Self) {
        DomainBase_f5fa::ctor(this as *mut DomainBase_f5fa, p1 as *const DomainBase_f5fa);
        vector_WrapperKind::ctor(&raw mut (*this).values_, &raw const (*p1).values_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_WrapperKind::dtor(&raw mut (*this).values_);
        DomainBase_f5fa::dtor(this as *mut DomainBase_f5fa);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementOfImpl_SharedFlag {
    pub base: DomainBase_ed6c,
    pub values_: vector_SharedFlag,
}

impl rt::Destroy for ElementOfImpl_SharedFlag {
    #[inline(always)]
    unsafe fn destroy(this: *mut ElementOfImpl_SharedFlag) { ElementOfImpl_SharedFlag::dtor(this) }
}

impl ElementOfImpl_SharedFlag {
    #[inline]
    pub unsafe fn new(p1: *mut Self) -> Self {
        Self {
            base: DomainBase_ed6c::new_DomainBase_ed6c_ref(p1 as *mut DomainBase_ed6c),
            values_: vector_SharedFlag::new(&raw mut (*p1).values_),
        }
    }

    #[inline]
    pub unsafe fn ctor_ElementOfImpl_SharedFlag_ref(this: *mut Self, p1: *const Self) {
        DomainBase_ed6c::ctor(this as *mut DomainBase_ed6c, p1 as *const DomainBase_ed6c);
        vector_SharedFlag::ctor(&raw mut (*this).values_, &raw const (*p1).values_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_SharedFlag::dtor(&raw mut (*this).values_);
        DomainBase_ed6c::dtor(this as *mut DomainBase_ed6c);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementOfImpl_FuzzExtMulPairwiseTree {
    pub base: DomainBase_89a5,
    pub values_: vector_FuzzExtMulPairwiseTree,
}

impl rt::Destroy for ElementOfImpl_FuzzExtMulPairwiseTree {
    #[inline(always)]
    unsafe fn destroy(this: *mut ElementOfImpl_FuzzExtMulPairwiseTree) {
        ElementOfImpl_FuzzExtMulPairwiseTree::dtor(this)
    }
}

impl ElementOfImpl_FuzzExtMulPairwiseTree {
    #[inline]
    pub unsafe fn new(p1: *mut Self) -> Self {
        Self {
            base: DomainBase_89a5::new_DomainBase_89a5_ref(p1 as *mut DomainBase_89a5),
            values_: vector_FuzzExtMulPairwiseTree::new(&raw mut (*p1).values_),
        }
    }

    #[inline]
    pub unsafe fn ctor_ElementOfImpl_FuzzExtMulPairwiseTree_ref(this: *mut Self, p1: *const Self) {
        DomainBase_89a5::ctor(this as *mut DomainBase_89a5, p1 as *const DomainBase_89a5);
        vector_FuzzExtMulPairwiseTree::ctor(&raw mut (*this).values_, &raw const (*p1).values_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_FuzzExtMulPairwiseTree::dtor(&raw mut (*this).values_);
        DomainBase_89a5::dtor(this as *mut DomainBase_89a5);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementOfImpl_GenericKind {
    pub base: DomainBase_8c46,
    pub values_: vector_GenericKind,
}

impl rt::Destroy for ElementOfImpl_GenericKind {
    #[inline(always)]
    unsafe fn destroy(this: *mut ElementOfImpl_GenericKind) { ElementOfImpl_GenericKind::dtor(this) }
}

impl ElementOfImpl_GenericKind {
    #[inline]
    pub unsafe fn new(p1: *mut Self) -> Self {
        Self {
            base: DomainBase_8c46::new_DomainBase_8c46_ref(p1 as *mut DomainBase_8c46),
            values_: vector_GenericKind::new(&raw mut (*p1).values_),
        }
    }

    #[inline]
    pub unsafe fn ctor_ElementOfImpl_GenericKind_ref(this: *mut Self, p1: *const Self) {
        DomainBase_8c46::ctor(this as *mut DomainBase_8c46, p1 as *const DomainBase_8c46);
        vector_GenericKind::ctor(&raw mut (*this).values_, &raw const (*p1).values_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_GenericKind::dtor(&raw mut (*this).values_);
        DomainBase_8c46::dtor(this as *mut DomainBase_8c46);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementOfImpl_Nullability {
    pub base: DomainBase_86e0,
    pub values_: vector_Nullability,
}

impl rt::Destroy for ElementOfImpl_Nullability {
    #[inline(always)]
    unsafe fn destroy(this: *mut ElementOfImpl_Nullability) { ElementOfImpl_Nullability::dtor(this) }
}

impl ElementOfImpl_Nullability {
    #[inline]
    pub unsafe fn new(p1: *mut Self) -> Self {
        Self {
            base: DomainBase_86e0::new_DomainBase_86e0_ref(p1 as *mut DomainBase_86e0),
            values_: vector_Nullability::new(&raw mut (*p1).values_),
        }
    }

    #[inline]
    pub unsafe fn ctor_ElementOfImpl_Nullability_ref(this: *mut Self, p1: *const Self) {
        DomainBase_86e0::ctor(this as *mut DomainBase_86e0, p1 as *const DomainBase_86e0);
        vector_Nullability::ctor(&raw mut (*this).values_, &raw const (*p1).values_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_Nullability::dtor(&raw mut (*this).values_);
        DomainBase_86e0::dtor(this as *mut DomainBase_86e0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementOfImpl_ValueType {
    pub base: DomainBase_34b5,
    pub values_: vector_ValueType,
}

impl rt::Destroy for ElementOfImpl_ValueType {
    #[inline(always)]
    unsafe fn destroy(this: *mut ElementOfImpl_ValueType) { ElementOfImpl_ValueType::dtor(this) }
}

impl ElementOfImpl_ValueType {
    #[inline]
    pub unsafe fn new(p1: *mut Self) -> Self {
        Self {
            base: DomainBase_34b5::new_DomainBase_34b5_ref(p1 as *mut DomainBase_34b5),
            values_: vector_ValueType::new_vector_ValueType_ref(&raw mut (*p1).values_),
        }
    }

    #[inline]
    pub unsafe fn ctor_ElementOfImpl_ValueType_ref(this: *mut Self, p1: *const Self) {
        DomainBase_34b5::ctor(this as *mut DomainBase_34b5, p1 as *const DomainBase_34b5);
        vector_ValueType::ctor(&raw mut (*this).values_, &raw const (*p1).values_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_ValueType::dtor(&raw mut (*this).values_);
        DomainBase_34b5::dtor(this as *mut DomainBase_34b5);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementOfImpl_WasmOpcode {
    pub base: DomainBase_13ac,
    pub values_: vector_WasmOpcode,
}

impl rt::Destroy for ElementOfImpl_WasmOpcode {
    #[inline(always)]
    unsafe fn destroy(this: *mut ElementOfImpl_WasmOpcode) { ElementOfImpl_WasmOpcode::dtor(this) }
}

impl ElementOfImpl_WasmOpcode {
    #[inline]
    pub unsafe fn new(p1: *mut Self) -> Self {
        Self {
            base: DomainBase_13ac::new_DomainBase_13ac_ref(p1 as *mut DomainBase_13ac),
            values_: vector_WasmOpcode::new(&raw mut (*p1).values_),
        }
    }

    #[inline]
    pub unsafe fn ctor_ElementOfImpl_WasmOpcode_ref(this: *mut Self, p1: *const Self) {
        DomainBase_13ac::ctor(this as *mut DomainBase_13ac, p1 as *const DomainBase_13ac);
        vector_WasmOpcode::ctor(&raw mut (*this).values_, &raw const (*p1).values_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_WasmOpcode::dtor(&raw mut (*this).values_);
        DomainBase_13ac::dtor(this as *mut DomainBase_13ac);
    }
}

impl ElementOfImpl_Value {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, values: *mut __Cr_vector_Value_e452e) {
        *(this as *mut DomainBase_d061) = DomainBase_d061::new();
        (*this).values_ = __Cr_vector_Value_e452e::new_vector_Value_ref(values);
        {
            rt::temp!(t_1, LogMessageFatal);
            if __Cr_vector_Value_e452e::empty(&raw const (*this).values_) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/element_of_impl.h".as_ptr(),
                    47,
                    c"!values_.empty()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_37(
                    LogMessage::op_shl_40(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"ElementOf requires a non empty list.".as_ptr() as *const [i8; 37],
                ));
            }
        }
    }
}

impl ElementOfImpl_bool {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, values: *mut vector_bool) {
        *(this as *mut DomainBase_a74b) = DomainBase_a74b::new();
        (*this).values_ = vector_bool::new_vector_bool_ref(values);
        {
            rt::temp!(t_1, LogMessageFatal);
            if vector_bool::empty(&raw const (*this).values_) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/element_of_impl.h".as_ptr(),
                    47,
                    c"!values_.empty()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_37(
                    LogMessage::op_shl_40(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"ElementOf requires a non empty list.".as_ptr() as *const [i8; 37],
                ));
            }
        }
    }
}

impl ElementOfImpl_i8 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, values: *mut vector_i8) {
        *(this as *mut DomainBase_ElementOfImpl_i8_7875) = DomainBase_ElementOfImpl_i8_7875::new();
        (*this).values_ = vector_i8::new_vector_i8_ref(values);
        {
            rt::temp!(t_1, LogMessageFatal);
            if vector_i8::empty(&raw const (*this).values_) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/element_of_impl.h".as_ptr(),
                    47,
                    c"!values_.empty()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_37(
                    LogMessage::op_shl_40(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"ElementOf requires a non empty list.".as_ptr() as *const [i8; 37],
                ));
            }
        }
    }
}

impl ElementOfImpl_i32 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, values: *mut vector_i32) {
        *(this as *mut DomainBase_529d) = DomainBase_529d::new();
        (*this).values_ = vector_i32::new_vector_i32_ref(values);
        {
            rt::temp!(t_1, LogMessageFatal);
            if vector_i32::empty(&raw const (*this).values_) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/element_of_impl.h".as_ptr(),
                    47,
                    c"!values_.empty()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_37(
                    LogMessage::op_shl_40(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"ElementOf requires a non empty list.".as_ptr() as *const [i8; 37],
                ));
            }
        }
    }
}

impl ElementOfImpl_vector_u8 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, values: *mut vector_vector_u8) {
        *(this as *mut DomainBase_f526) = DomainBase_f526::new();
        (*this).values_ = vector_vector_u8::new_vector_vector_u8_ref(values);
        {
            rt::temp!(t_1, LogMessageFatal);
            if vector_vector_u8::empty(&raw const (*this).values_) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/element_of_impl.h".as_ptr(),
                    47,
                    c"!values_.empty()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_37(
                    LogMessage::op_shl_40(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"ElementOf requires a non empty list.".as_ptr() as *const [i8; 37],
                ));
            }
        }
    }
}

impl ElementOfImpl_vector_u16 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, values: *mut vector_vector_u16) {
        *(this as *mut DomainBase_0517) = DomainBase_0517::new();
        (*this).values_ = vector_vector_u16::new_vector_vector_u16_ref(values);
        {
            rt::temp!(t_1, LogMessageFatal);
            if vector_vector_u16::empty(&raw const (*this).values_) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/element_of_impl.h".as_ptr(),
                    47,
                    c"!values_.empty()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_37(
                    LogMessage::op_shl_40(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"ElementOf requires a non empty list.".as_ptr() as *const [i8; 37],
                ));
            }
        }
    }
}

impl ElementOfImpl_u32 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, values: *mut vector_u32) {
        *(this as *mut DomainBase_603d) = DomainBase_603d::new();
        (*this).values_ = vector_u32::new_vector_u32_ref(values);
        {
            rt::temp!(t_1, LogMessageFatal);
            if vector_u32::empty(&raw const (*this).values_) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/element_of_impl.h".as_ptr(),
                    47,
                    c"!values_.empty()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_37(
                    LogMessage::op_shl_40(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"ElementOf requires a non empty list.".as_ptr() as *const [i8; 37],
                ));
            }
        }
    }
}

impl ElementOfImpl_DefaultExportKind {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, values: *mut vector_DefaultExportKind) {
        *(this as *mut DomainBase_51e0) = DomainBase_51e0::new();
        (*this).values_ = vector_DefaultExportKind::new(values);
        {
            rt::temp!(t_1, LogMessageFatal);
            if vector_DefaultExportKind::empty(&raw const (*this).values_) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/element_of_impl.h".as_ptr(),
                    47,
                    c"!values_.empty()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_37(
                    LogMessage::op_shl_40(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"ElementOf requires a non empty list.".as_ptr() as *const [i8; 37],
                ));
            }
        }
    }
}

impl ElementOfImpl_DriverActionKind {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, values: *mut vector_DriverActionKind) {
        *(this as *mut DomainBase_317a) = DomainBase_317a::new();
        (*this).values_ = vector_DriverActionKind::new(values);
        {
            rt::temp!(t_1, LogMessageFatal);
            if vector_DriverActionKind::empty(&raw const (*this).values_) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/element_of_impl.h".as_ptr(),
                    47,
                    c"!values_.empty()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_37(
                    LogMessage::op_shl_40(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"ElementOf requires a non empty list.".as_ptr() as *const [i8; 37],
                ));
            }
        }
    }
}

impl ElementOfImpl_EdgeKind {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, values: *mut vector_EdgeKind) {
        *(this as *mut DomainBase_25d2) = DomainBase_25d2::new();
        (*this).values_ = vector_EdgeKind::new(values);
        {
            rt::temp!(t_1, LogMessageFatal);
            if vector_EdgeKind::empty(&raw const (*this).values_) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/element_of_impl.h".as_ptr(),
                    47,
                    c"!values_.empty()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_37(
                    LogMessage::op_shl_40(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"ElementOf requires a non empty list.".as_ptr() as *const [i8; 37],
                ));
            }
        }
    }
}

impl ElementOfImpl_OpKind {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, values: *mut vector_OpKind) {
        *(this as *mut DomainBase_345e) = DomainBase_345e::new();
        (*this).values_ = vector_OpKind::new(values);
        {
            rt::temp!(t_1, LogMessageFatal);
            if vector_OpKind::empty(&raw const (*this).values_) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/element_of_impl.h".as_ptr(),
                    47,
                    c"!values_.empty()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_37(
                    LogMessage::op_shl_40(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"ElementOf requires a non empty list.".as_ptr() as *const [i8; 37],
                ));
            }
        }
    }
}

impl ElementOfImpl_SyntheticModuleKind {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, values: *mut vector_SyntheticModuleKind) {
        *(this as *mut DomainBase_9756) = DomainBase_9756::new();
        (*this).values_ = vector_SyntheticModuleKind::new_vector_SyntheticModuleKind_ref(values);
        {
            rt::temp!(t_1, LogMessageFatal);
            if vector_SyntheticModuleKind::empty(&raw const (*this).values_) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/element_of_impl.h".as_ptr(),
                    47,
                    c"!values_.empty()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_37(
                    LogMessage::op_shl_40(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"ElementOf requires a non empty list.".as_ptr() as *const [i8; 37],
                ));
            }
        }
    }
}

impl ElementOfImpl_ThenSettleKind {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, values: *mut vector_ThenSettleKind) {
        *(this as *mut DomainBase_6bb3) = DomainBase_6bb3::new();
        (*this).values_ = vector_ThenSettleKind::new(values);
        {
            rt::temp!(t_1, LogMessageFatal);
            if vector_ThenSettleKind::empty(&raw const (*this).values_) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/element_of_impl.h".as_ptr(),
                    47,
                    c"!values_.empty()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_37(
                    LogMessage::op_shl_40(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"ElementOf requires a non empty list.".as_ptr() as *const [i8; 37],
                ));
            }
        }
    }
}

impl ElementOfImpl_WrapperKind {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, values: *mut vector_WrapperKind) {
        *(this as *mut DomainBase_f5fa) = DomainBase_f5fa::new();
        (*this).values_ = vector_WrapperKind::new(values);
        {
            rt::temp!(t_1, LogMessageFatal);
            if vector_WrapperKind::empty(&raw const (*this).values_) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/element_of_impl.h".as_ptr(),
                    47,
                    c"!values_.empty()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_37(
                    LogMessage::op_shl_40(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"ElementOf requires a non empty list.".as_ptr() as *const [i8; 37],
                ));
            }
        }
    }
}

impl ElementOfImpl_SharedFlag {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, values: *mut vector_SharedFlag) {
        *(this as *mut DomainBase_ed6c) = DomainBase_ed6c::new();
        (*this).values_ = vector_SharedFlag::new(values);
        {
            rt::temp!(t_1, LogMessageFatal);
            if vector_SharedFlag::empty(&raw const (*this).values_) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/element_of_impl.h".as_ptr(),
                    47,
                    c"!values_.empty()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_37(
                    LogMessage::op_shl_40(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"ElementOf requires a non empty list.".as_ptr() as *const [i8; 37],
                ));
            }
        }
    }
}

impl ElementOfImpl_FuzzExtMulPairwiseTree {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, values: *mut vector_FuzzExtMulPairwiseTree) {
        *(this as *mut DomainBase_89a5) = DomainBase_89a5::new();
        (*this).values_ = vector_FuzzExtMulPairwiseTree::new(values);
        {
            rt::temp!(t_1, LogMessageFatal);
            if vector_FuzzExtMulPairwiseTree::empty(&raw const (*this).values_) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/element_of_impl.h".as_ptr(),
                    47,
                    c"!values_.empty()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_37(
                    LogMessage::op_shl_40(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"ElementOf requires a non empty list.".as_ptr() as *const [i8; 37],
                ));
            }
        }
    }
}

impl ElementOfImpl_GenericKind {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, values: *mut vector_GenericKind) {
        *(this as *mut DomainBase_8c46) = DomainBase_8c46::new();
        (*this).values_ = vector_GenericKind::new(values);
        {
            rt::temp!(t_1, LogMessageFatal);
            if vector_GenericKind::empty(&raw const (*this).values_) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/element_of_impl.h".as_ptr(),
                    47,
                    c"!values_.empty()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_37(
                    LogMessage::op_shl_40(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"ElementOf requires a non empty list.".as_ptr() as *const [i8; 37],
                ));
            }
        }
    }
}

impl ElementOfImpl_Nullability {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, values: *mut vector_Nullability) {
        *(this as *mut DomainBase_86e0) = DomainBase_86e0::new();
        (*this).values_ = vector_Nullability::new(values);
        {
            rt::temp!(t_1, LogMessageFatal);
            if vector_Nullability::empty(&raw const (*this).values_) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/element_of_impl.h".as_ptr(),
                    47,
                    c"!values_.empty()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_37(
                    LogMessage::op_shl_40(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"ElementOf requires a non empty list.".as_ptr() as *const [i8; 37],
                ));
            }
        }
    }
}

impl ElementOfImpl_ValueType {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, values: *mut vector_ValueType) {
        *(this as *mut DomainBase_34b5) = DomainBase_34b5::new();
        (*this).values_ = vector_ValueType::new_vector_ValueType_ref(values);
        {
            rt::temp!(t_1, LogMessageFatal);
            if vector_ValueType::empty(&raw const (*this).values_) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/element_of_impl.h".as_ptr(),
                    47,
                    c"!values_.empty()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_37(
                    LogMessage::op_shl_40(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"ElementOf requires a non empty list.".as_ptr() as *const [i8; 37],
                ));
            }
        }
    }
}

impl ElementOfImpl_WasmOpcode {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, values: *mut vector_WasmOpcode) {
        *(this as *mut DomainBase_13ac) = DomainBase_13ac::new();
        (*this).values_ = vector_WasmOpcode::new(values);
        {
            rt::temp!(t_1, LogMessageFatal);
            if vector_WasmOpcode::empty(&raw const (*this).values_) {
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/element_of_impl.h".as_ptr(),
                    47,
                    c"!values_.empty()".as_ptr(),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_37(
                    LogMessage::op_shl_40(
                        LogMessage::InternalStream(t_1.live() as *mut LogMessage),
                        c"[Failed precondition] Incorrect usage: ".as_ptr() as *const [i8; 40],
                    ),
                    c"ElementOf requires a non empty list.".as_ptr() as *const [i8; 37],
                ));
            }
        }
    }
}

impl ElementOfImpl_Value {
    #[inline]
    pub unsafe fn Init(this: *mut Self, mut prng: BitGenRef) -> ElementOfImplCorpusType {
        let mut seed = DomainBase_d061::MaybeGetRandomSeed(this as *mut DomainBase_d061, prng);
        if seed.to_bool() {
            return *optional_ElementOfImplCorpusType::__Cr_op_deref_50738(&raw mut seed);
        }
        Uniform_usize_BitGenRef_ref(&raw mut prng, 0, __Cr_vector_Value_e452e::size(&raw const (*this).values_))
    }
}

impl ElementOfImpl_bool {
    #[inline]
    pub unsafe fn Init(this: *mut Self, mut prng: BitGenRef) -> ElementOfImplCorpusType {
        let mut seed = DomainBase_a74b::MaybeGetRandomSeed(this as *mut DomainBase_a74b, prng);
        if seed.to_bool() {
            return *optional_ElementOfImplCorpusType::__Cr_op_deref_50738(&raw mut seed);
        }
        Uniform_usize_BitGenRef_ref(&raw mut prng, 0, vector_bool::size(&raw const (*this).values_))
    }
}

impl ElementOfImpl_i8 {
    #[inline]
    pub unsafe fn Init(this: *mut Self, mut prng: BitGenRef) -> ElementOfImplCorpusType {
        let mut seed =
            DomainBase_ElementOfImpl_i8_7875::MaybeGetRandomSeed(this as *mut DomainBase_ElementOfImpl_i8_7875, prng);
        if seed.to_bool() {
            return *optional_ElementOfImplCorpusType::__Cr_op_deref_50738(&raw mut seed);
        }
        Uniform_usize_BitGenRef_ref(&raw mut prng, 0, vector_i8::size(&raw const (*this).values_))
    }
}

impl ElementOfImpl_i32 {
    #[inline]
    pub unsafe fn Init(this: *mut Self, mut prng: BitGenRef) -> ElementOfImplCorpusType {
        let mut seed = DomainBase_529d::MaybeGetRandomSeed(this as *mut DomainBase_529d, prng);
        if seed.to_bool() {
            return *optional_ElementOfImplCorpusType::__Cr_op_deref_50738(&raw mut seed);
        }
        Uniform_usize_BitGenRef_ref(&raw mut prng, 0, vector_i32::size(&raw const (*this).values_))
    }
}

impl ElementOfImpl_vector_u8 {
    #[inline]
    pub unsafe fn Init(this: *mut Self, mut prng: BitGenRef) -> ElementOfImplCorpusType {
        let mut seed = DomainBase_f526::MaybeGetRandomSeed(this as *mut DomainBase_f526, prng);
        if seed.to_bool() {
            return *optional_ElementOfImplCorpusType::__Cr_op_deref_50738(&raw mut seed);
        }
        Uniform_usize_BitGenRef_ref(&raw mut prng, 0, vector_vector_u8::size(&raw const (*this).values_))
    }
}

impl ElementOfImpl_vector_u16 {
    #[inline]
    pub unsafe fn Init(this: *mut Self, mut prng: BitGenRef) -> ElementOfImplCorpusType {
        let mut seed = DomainBase_0517::MaybeGetRandomSeed(this as *mut DomainBase_0517, prng);
        if seed.to_bool() {
            return *optional_ElementOfImplCorpusType::__Cr_op_deref_50738(&raw mut seed);
        }
        Uniform_usize_BitGenRef_ref(&raw mut prng, 0, vector_vector_u16::size(&raw const (*this).values_))
    }
}

impl ElementOfImpl_u32 {
    #[inline]
    pub unsafe fn Init(this: *mut Self, mut prng: BitGenRef) -> ElementOfImplCorpusType {
        let mut seed = DomainBase_603d::MaybeGetRandomSeed(this as *mut DomainBase_603d, prng);
        if seed.to_bool() {
            return *optional_ElementOfImplCorpusType::__Cr_op_deref_50738(&raw mut seed);
        }
        Uniform_usize_BitGenRef_ref(&raw mut prng, 0, vector_u32::size(&raw const (*this).values_))
    }
}

impl ElementOfImpl_DefaultExportKind {
    #[inline]
    pub unsafe fn Init(this: *mut Self, mut prng: BitGenRef) -> ElementOfImplCorpusType {
        let mut seed = DomainBase_51e0::MaybeGetRandomSeed(this as *mut DomainBase_51e0, prng);
        if seed.to_bool() {
            return *optional_ElementOfImplCorpusType::__Cr_op_deref_50738(&raw mut seed);
        }
        Uniform_usize_BitGenRef_ref(&raw mut prng, 0, vector_DefaultExportKind::size(&raw const (*this).values_))
    }
}

impl ElementOfImpl_DriverActionKind {
    #[inline]
    pub unsafe fn Init(this: *mut Self, mut prng: BitGenRef) -> ElementOfImplCorpusType {
        let mut seed = DomainBase_317a::MaybeGetRandomSeed(this as *mut DomainBase_317a, prng);
        if seed.to_bool() {
            return *optional_ElementOfImplCorpusType::__Cr_op_deref_50738(&raw mut seed);
        }
        Uniform_usize_BitGenRef_ref(&raw mut prng, 0, vector_DriverActionKind::size(&raw const (*this).values_))
    }
}

impl ElementOfImpl_EdgeKind {
    #[inline]
    pub unsafe fn Init(this: *mut Self, mut prng: BitGenRef) -> ElementOfImplCorpusType {
        let mut seed = DomainBase_25d2::MaybeGetRandomSeed(this as *mut DomainBase_25d2, prng);
        if seed.to_bool() {
            return *optional_ElementOfImplCorpusType::__Cr_op_deref_50738(&raw mut seed);
        }
        Uniform_usize_BitGenRef_ref(&raw mut prng, 0, vector_EdgeKind::size(&raw const (*this).values_))
    }
}

impl ElementOfImpl_OpKind {
    #[inline]
    pub unsafe fn Init(this: *mut Self, mut prng: BitGenRef) -> ElementOfImplCorpusType {
        let mut seed = DomainBase_345e::MaybeGetRandomSeed(this as *mut DomainBase_345e, prng);
        if seed.to_bool() {
            return *optional_ElementOfImplCorpusType::__Cr_op_deref_50738(&raw mut seed);
        }
        Uniform_usize_BitGenRef_ref(&raw mut prng, 0, vector_OpKind::size(&raw const (*this).values_))
    }
}

impl ElementOfImpl_SyntheticModuleKind {
    #[inline]
    pub unsafe fn Init(this: *mut Self, mut prng: BitGenRef) -> ElementOfImplCorpusType {
        let mut seed = DomainBase_9756::MaybeGetRandomSeed(this as *mut DomainBase_9756, prng);
        if seed.to_bool() {
            return *optional_ElementOfImplCorpusType::__Cr_op_deref_50738(&raw mut seed);
        }
        Uniform_usize_BitGenRef_ref(&raw mut prng, 0, vector_SyntheticModuleKind::size(&raw const (*this).values_))
    }
}

impl ElementOfImpl_ThenSettleKind {
    #[inline]
    pub unsafe fn Init(this: *mut Self, mut prng: BitGenRef) -> ElementOfImplCorpusType {
        let mut seed = DomainBase_6bb3::MaybeGetRandomSeed(this as *mut DomainBase_6bb3, prng);
        if seed.to_bool() {
            return *optional_ElementOfImplCorpusType::__Cr_op_deref_50738(&raw mut seed);
        }
        Uniform_usize_BitGenRef_ref(&raw mut prng, 0, vector_ThenSettleKind::size(&raw const (*this).values_))
    }
}

impl ElementOfImpl_WrapperKind {
    #[inline]
    pub unsafe fn Init(this: *mut Self, mut prng: BitGenRef) -> ElementOfImplCorpusType {
        let mut seed = DomainBase_f5fa::MaybeGetRandomSeed(this as *mut DomainBase_f5fa, prng);
        if seed.to_bool() {
            return *optional_ElementOfImplCorpusType::__Cr_op_deref_50738(&raw mut seed);
        }
        Uniform_usize_BitGenRef_ref(&raw mut prng, 0, vector_WrapperKind::size(&raw const (*this).values_))
    }
}

impl ElementOfImpl_SharedFlag {
    #[inline]
    pub unsafe fn Init(this: *mut Self, mut prng: BitGenRef) -> ElementOfImplCorpusType {
        let mut seed = DomainBase_ed6c::MaybeGetRandomSeed(this as *mut DomainBase_ed6c, prng);
        if seed.to_bool() {
            return *optional_ElementOfImplCorpusType::__Cr_op_deref_50738(&raw mut seed);
        }
        Uniform_usize_BitGenRef_ref(&raw mut prng, 0, vector_SharedFlag::size(&raw const (*this).values_))
    }
}

impl ElementOfImpl_FuzzExtMulPairwiseTree {
    #[inline]
    pub unsafe fn Init(this: *mut Self, mut prng: BitGenRef) -> ElementOfImplCorpusType {
        let mut seed = DomainBase_89a5::MaybeGetRandomSeed(this as *mut DomainBase_89a5, prng);
        if seed.to_bool() {
            return *optional_ElementOfImplCorpusType::__Cr_op_deref_50738(&raw mut seed);
        }
        Uniform_usize_BitGenRef_ref(&raw mut prng, 0, vector_FuzzExtMulPairwiseTree::size(&raw const (*this).values_))
    }
}

impl ElementOfImpl_GenericKind {
    #[inline]
    pub unsafe fn Init(this: *mut Self, mut prng: BitGenRef) -> ElementOfImplCorpusType {
        let mut seed = DomainBase_8c46::MaybeGetRandomSeed(this as *mut DomainBase_8c46, prng);
        if seed.to_bool() {
            return *optional_ElementOfImplCorpusType::__Cr_op_deref_50738(&raw mut seed);
        }
        Uniform_usize_BitGenRef_ref(&raw mut prng, 0, vector_GenericKind::size(&raw const (*this).values_))
    }
}

impl ElementOfImpl_Nullability {
    #[inline]
    pub unsafe fn Init(this: *mut Self, mut prng: BitGenRef) -> ElementOfImplCorpusType {
        let mut seed = DomainBase_86e0::MaybeGetRandomSeed(this as *mut DomainBase_86e0, prng);
        if seed.to_bool() {
            return *optional_ElementOfImplCorpusType::__Cr_op_deref_50738(&raw mut seed);
        }
        Uniform_usize_BitGenRef_ref(&raw mut prng, 0, vector_Nullability::size(&raw const (*this).values_))
    }
}

impl ElementOfImpl_ValueType {
    #[inline]
    pub unsafe fn Init(this: *mut Self, mut prng: BitGenRef) -> ElementOfImplCorpusType {
        let mut seed = DomainBase_34b5::MaybeGetRandomSeed(this as *mut DomainBase_34b5, prng);
        if seed.to_bool() {
            return *optional_ElementOfImplCorpusType::__Cr_op_deref_50738(&raw mut seed);
        }
        Uniform_usize_BitGenRef_ref(&raw mut prng, 0, vector_ValueType::size(&raw const (*this).values_))
    }
}

impl ElementOfImpl_WasmOpcode {
    #[inline]
    pub unsafe fn Init(this: *mut Self, mut prng: BitGenRef) -> ElementOfImplCorpusType {
        let mut seed = DomainBase_13ac::MaybeGetRandomSeed(this as *mut DomainBase_13ac, prng);
        if seed.to_bool() {
            return *optional_ElementOfImplCorpusType::__Cr_op_deref_50738(&raw mut seed);
        }
        Uniform_usize_BitGenRef_ref(&raw mut prng, 0, vector_WasmOpcode::size(&raw const (*this).values_))
    }
}

impl ElementOfImpl_Value {
    #[inline]
    pub unsafe fn Mutate(
        this: *mut Self,
        val: *mut ElementOfImplCorpusType,
        mut prng: BitGenRef,
        p3: *const MutationMetadata,
        only_shrink: bool,
    ) {
        if __Cr_vector_Value_e452e::size(&raw const (*this).values_) <= 1 {
            return;
        }
        if only_shrink {
            let mut index = *val;
            if index == 0 {
                return;
            }
            index = Uniform_usize_BitGenRef_ref(&raw mut prng, 0, index);
            *val = index;
            return;
        }
        // Choose a different index.
        let offset =
            Uniform_usize_BitGenRef_ref(&raw mut prng, 1, __Cr_vector_Value_e452e::size(&raw const (*this).values_));
        let mut index = *val;
        index = index.wrapping_add(offset);
        if index >= __Cr_vector_Value_e452e::size(&raw const (*this).values_) {
            index = index.wrapping_sub(__Cr_vector_Value_e452e::size(&raw const (*this).values_));
        }
        *val = index;
    }
}

impl ElementOfImpl_bool {
    #[inline]
    pub unsafe fn Mutate(
        this: *mut Self,
        val: *mut ElementOfImplCorpusType,
        mut prng: BitGenRef,
        p3: *const MutationMetadata,
        only_shrink: bool,
    ) {
        if vector_bool::size(&raw const (*this).values_) <= 1 {
            return;
        }
        if only_shrink {
            let mut index = *val;
            if index == 0 {
                return;
            }
            index = Uniform_usize_BitGenRef_ref(&raw mut prng, 0, index);
            *val = index;
            return;
        }
        // Choose a different index.
        let offset = Uniform_usize_BitGenRef_ref(&raw mut prng, 1, vector_bool::size(&raw const (*this).values_));
        let mut index = *val;
        index = index.wrapping_add(offset);
        if index >= vector_bool::size(&raw const (*this).values_) {
            index = index.wrapping_sub(vector_bool::size(&raw const (*this).values_));
        }
        *val = index;
    }
}

impl ElementOfImpl_i8 {
    #[inline]
    pub unsafe fn Mutate(
        this: *mut Self,
        val: *mut ElementOfImplCorpusType,
        mut prng: BitGenRef,
        p3: *const MutationMetadata,
        only_shrink: bool,
    ) {
        if vector_i8::size(&raw const (*this).values_) <= 1 {
            return;
        }
        if only_shrink {
            let mut index = *val;
            if index == 0 {
                return;
            }
            index = Uniform_usize_BitGenRef_ref(&raw mut prng, 0, index);
            *val = index;
            return;
        }
        // Choose a different index.
        let offset = Uniform_usize_BitGenRef_ref(&raw mut prng, 1, vector_i8::size(&raw const (*this).values_));
        let mut index = *val;
        index = index.wrapping_add(offset);
        if index >= vector_i8::size(&raw const (*this).values_) {
            index = index.wrapping_sub(vector_i8::size(&raw const (*this).values_));
        }
        *val = index;
    }
}

impl ElementOfImpl_i32 {
    #[inline]
    pub unsafe fn Mutate(
        this: *mut Self,
        val: *mut ElementOfImplCorpusType,
        mut prng: BitGenRef,
        p3: *const MutationMetadata,
        only_shrink: bool,
    ) {
        if vector_i32::size(&raw const (*this).values_) <= 1 {
            return;
        }
        if only_shrink {
            let mut index = *val;
            if index == 0 {
                return;
            }
            index = Uniform_usize_BitGenRef_ref(&raw mut prng, 0, index);
            *val = index;
            return;
        }
        // Choose a different index.
        let offset = Uniform_usize_BitGenRef_ref(&raw mut prng, 1, vector_i32::size(&raw const (*this).values_));
        let mut index = *val;
        index = index.wrapping_add(offset);
        if index >= vector_i32::size(&raw const (*this).values_) {
            index = index.wrapping_sub(vector_i32::size(&raw const (*this).values_));
        }
        *val = index;
    }
}

impl ElementOfImpl_vector_u8 {
    #[inline]
    pub unsafe fn Mutate(
        this: *mut Self,
        val: *mut ElementOfImplCorpusType,
        mut prng: BitGenRef,
        p3: *const MutationMetadata,
        only_shrink: bool,
    ) {
        if vector_vector_u8::size(&raw const (*this).values_) <= 1 {
            return;
        }
        if only_shrink {
            let mut index = *val;
            if index == 0 {
                return;
            }
            index = Uniform_usize_BitGenRef_ref(&raw mut prng, 0, index);
            *val = index;
            return;
        }
        // Choose a different index.
        let offset = Uniform_usize_BitGenRef_ref(&raw mut prng, 1, vector_vector_u8::size(&raw const (*this).values_));
        let mut index = *val;
        index = index.wrapping_add(offset);
        if index >= vector_vector_u8::size(&raw const (*this).values_) {
            index = index.wrapping_sub(vector_vector_u8::size(&raw const (*this).values_));
        }
        *val = index;
    }
}

impl ElementOfImpl_vector_u16 {
    #[inline]
    pub unsafe fn Mutate(
        this: *mut Self,
        val: *mut ElementOfImplCorpusType,
        mut prng: BitGenRef,
        p3: *const MutationMetadata,
        only_shrink: bool,
    ) {
        if vector_vector_u16::size(&raw const (*this).values_) <= 1 {
            return;
        }
        if only_shrink {
            let mut index = *val;
            if index == 0 {
                return;
            }
            index = Uniform_usize_BitGenRef_ref(&raw mut prng, 0, index);
            *val = index;
            return;
        }
        // Choose a different index.
        let offset = Uniform_usize_BitGenRef_ref(&raw mut prng, 1, vector_vector_u16::size(&raw const (*this).values_));
        let mut index = *val;
        index = index.wrapping_add(offset);
        if index >= vector_vector_u16::size(&raw const (*this).values_) {
            index = index.wrapping_sub(vector_vector_u16::size(&raw const (*this).values_));
        }
        *val = index;
    }
}

impl ElementOfImpl_u32 {
    #[inline]
    pub unsafe fn Mutate(
        this: *mut Self,
        val: *mut ElementOfImplCorpusType,
        mut prng: BitGenRef,
        p3: *const MutationMetadata,
        only_shrink: bool,
    ) {
        if vector_u32::size(&raw const (*this).values_) <= 1 {
            return;
        }
        if only_shrink {
            let mut index = *val;
            if index == 0 {
                return;
            }
            index = Uniform_usize_BitGenRef_ref(&raw mut prng, 0, index);
            *val = index;
            return;
        }
        // Choose a different index.
        let offset = Uniform_usize_BitGenRef_ref(&raw mut prng, 1, vector_u32::size(&raw const (*this).values_));
        let mut index = *val;
        index = index.wrapping_add(offset);
        if index >= vector_u32::size(&raw const (*this).values_) {
            index = index.wrapping_sub(vector_u32::size(&raw const (*this).values_));
        }
        *val = index;
    }
}

impl ElementOfImpl_DefaultExportKind {
    #[inline]
    pub unsafe fn Mutate(
        this: *mut Self,
        val: *mut ElementOfImplCorpusType,
        mut prng: BitGenRef,
        p3: *const MutationMetadata,
        only_shrink: bool,
    ) {
        if vector_DefaultExportKind::size(&raw const (*this).values_) <= 1 {
            return;
        }
        if only_shrink {
            let mut index = *val;
            if index == 0 {
                return;
            }
            index = Uniform_usize_BitGenRef_ref(&raw mut prng, 0, index);
            *val = index;
            return;
        }
        // Choose a different index.
        let offset =
            Uniform_usize_BitGenRef_ref(&raw mut prng, 1, vector_DefaultExportKind::size(&raw const (*this).values_));
        let mut index = *val;
        index = index.wrapping_add(offset);
        if index >= vector_DefaultExportKind::size(&raw const (*this).values_) {
            index = index.wrapping_sub(vector_DefaultExportKind::size(&raw const (*this).values_));
        }
        *val = index;
    }
}

impl ElementOfImpl_DriverActionKind {
    #[inline]
    pub unsafe fn Mutate(
        this: *mut Self,
        val: *mut ElementOfImplCorpusType,
        mut prng: BitGenRef,
        p3: *const MutationMetadata,
        only_shrink: bool,
    ) {
        if vector_DriverActionKind::size(&raw const (*this).values_) <= 1 {
            return;
        }
        if only_shrink {
            let mut index = *val;
            if index == 0 {
                return;
            }
            index = Uniform_usize_BitGenRef_ref(&raw mut prng, 0, index);
            *val = index;
            return;
        }
        // Choose a different index.
        let offset =
            Uniform_usize_BitGenRef_ref(&raw mut prng, 1, vector_DriverActionKind::size(&raw const (*this).values_));
        let mut index = *val;
        index = index.wrapping_add(offset);
        if index >= vector_DriverActionKind::size(&raw const (*this).values_) {
            index = index.wrapping_sub(vector_DriverActionKind::size(&raw const (*this).values_));
        }
        *val = index;
    }
}

impl ElementOfImpl_EdgeKind {
    #[inline]
    pub unsafe fn Mutate(
        this: *mut Self,
        val: *mut ElementOfImplCorpusType,
        mut prng: BitGenRef,
        p3: *const MutationMetadata,
        only_shrink: bool,
    ) {
        if vector_EdgeKind::size(&raw const (*this).values_) <= 1 {
            return;
        }
        if only_shrink {
            let mut index = *val;
            if index == 0 {
                return;
            }
            index = Uniform_usize_BitGenRef_ref(&raw mut prng, 0, index);
            *val = index;
            return;
        }
        // Choose a different index.
        let offset = Uniform_usize_BitGenRef_ref(&raw mut prng, 1, vector_EdgeKind::size(&raw const (*this).values_));
        let mut index = *val;
        index = index.wrapping_add(offset);
        if index >= vector_EdgeKind::size(&raw const (*this).values_) {
            index = index.wrapping_sub(vector_EdgeKind::size(&raw const (*this).values_));
        }
        *val = index;
    }
}

impl ElementOfImpl_OpKind {
    #[inline]
    pub unsafe fn Mutate(
        this: *mut Self,
        val: *mut ElementOfImplCorpusType,
        mut prng: BitGenRef,
        p3: *const MutationMetadata,
        only_shrink: bool,
    ) {
        if vector_OpKind::size(&raw const (*this).values_) <= 1 {
            return;
        }
        if only_shrink {
            let mut index = *val;
            if index == 0 {
                return;
            }
            index = Uniform_usize_BitGenRef_ref(&raw mut prng, 0, index);
            *val = index;
            return;
        }
        // Choose a different index.
        let offset = Uniform_usize_BitGenRef_ref(&raw mut prng, 1, vector_OpKind::size(&raw const (*this).values_));
        let mut index = *val;
        index = index.wrapping_add(offset);
        if index >= vector_OpKind::size(&raw const (*this).values_) {
            index = index.wrapping_sub(vector_OpKind::size(&raw const (*this).values_));
        }
        *val = index;
    }
}

impl ElementOfImpl_SyntheticModuleKind {
    #[inline]
    pub unsafe fn Mutate(
        this: *mut Self,
        val: *mut ElementOfImplCorpusType,
        mut prng: BitGenRef,
        p3: *const MutationMetadata,
        only_shrink: bool,
    ) {
        if vector_SyntheticModuleKind::size(&raw const (*this).values_) <= 1 {
            return;
        }
        if only_shrink {
            let mut index = *val;
            if index == 0 {
                return;
            }
            index = Uniform_usize_BitGenRef_ref(&raw mut prng, 0, index);
            *val = index;
            return;
        }
        // Choose a different index.
        let offset =
            Uniform_usize_BitGenRef_ref(&raw mut prng, 1, vector_SyntheticModuleKind::size(&raw const (*this).values_));
        let mut index = *val;
        index = index.wrapping_add(offset);
        if index >= vector_SyntheticModuleKind::size(&raw const (*this).values_) {
            index = index.wrapping_sub(vector_SyntheticModuleKind::size(&raw const (*this).values_));
        }
        *val = index;
    }
}

impl ElementOfImpl_ThenSettleKind {
    #[inline]
    pub unsafe fn Mutate(
        this: *mut Self,
        val: *mut ElementOfImplCorpusType,
        mut prng: BitGenRef,
        p3: *const MutationMetadata,
        only_shrink: bool,
    ) {
        if vector_ThenSettleKind::size(&raw const (*this).values_) <= 1 {
            return;
        }
        if only_shrink {
            let mut index = *val;
            if index == 0 {
                return;
            }
            index = Uniform_usize_BitGenRef_ref(&raw mut prng, 0, index);
            *val = index;
            return;
        }
        // Choose a different index.
        let offset =
            Uniform_usize_BitGenRef_ref(&raw mut prng, 1, vector_ThenSettleKind::size(&raw const (*this).values_));
        let mut index = *val;
        index = index.wrapping_add(offset);
        if index >= vector_ThenSettleKind::size(&raw const (*this).values_) {
            index = index.wrapping_sub(vector_ThenSettleKind::size(&raw const (*this).values_));
        }
        *val = index;
    }
}

impl ElementOfImpl_WrapperKind {
    #[inline]
    pub unsafe fn Mutate(
        this: *mut Self,
        val: *mut ElementOfImplCorpusType,
        mut prng: BitGenRef,
        p3: *const MutationMetadata,
        only_shrink: bool,
    ) {
        if vector_WrapperKind::size(&raw const (*this).values_) <= 1 {
            return;
        }
        if only_shrink {
            let mut index = *val;
            if index == 0 {
                return;
            }
            index = Uniform_usize_BitGenRef_ref(&raw mut prng, 0, index);
            *val = index;
            return;
        }
        // Choose a different index.
        let offset =
            Uniform_usize_BitGenRef_ref(&raw mut prng, 1, vector_WrapperKind::size(&raw const (*this).values_));
        let mut index = *val;
        index = index.wrapping_add(offset);
        if index >= vector_WrapperKind::size(&raw const (*this).values_) {
            index = index.wrapping_sub(vector_WrapperKind::size(&raw const (*this).values_));
        }
        *val = index;
    }
}

impl ElementOfImpl_SharedFlag {
    #[inline]
    pub unsafe fn Mutate(
        this: *mut Self,
        val: *mut ElementOfImplCorpusType,
        mut prng: BitGenRef,
        p3: *const MutationMetadata,
        only_shrink: bool,
    ) {
        if vector_SharedFlag::size(&raw const (*this).values_) <= 1 {
            return;
        }
        if only_shrink {
            let mut index = *val;
            if index == 0 {
                return;
            }
            index = Uniform_usize_BitGenRef_ref(&raw mut prng, 0, index);
            *val = index;
            return;
        }
        // Choose a different index.
        let offset = Uniform_usize_BitGenRef_ref(&raw mut prng, 1, vector_SharedFlag::size(&raw const (*this).values_));
        let mut index = *val;
        index = index.wrapping_add(offset);
        if index >= vector_SharedFlag::size(&raw const (*this).values_) {
            index = index.wrapping_sub(vector_SharedFlag::size(&raw const (*this).values_));
        }
        *val = index;
    }
}

impl ElementOfImpl_FuzzExtMulPairwiseTree {
    #[inline]
    pub unsafe fn Mutate(
        this: *mut Self,
        val: *mut ElementOfImplCorpusType,
        mut prng: BitGenRef,
        p3: *const MutationMetadata,
        only_shrink: bool,
    ) {
        if vector_FuzzExtMulPairwiseTree::size(&raw const (*this).values_) <= 1 {
            return;
        }
        if only_shrink {
            let mut index = *val;
            if index == 0 {
                return;
            }
            index = Uniform_usize_BitGenRef_ref(&raw mut prng, 0, index);
            *val = index;
            return;
        }
        // Choose a different index.
        let offset = Uniform_usize_BitGenRef_ref(
            &raw mut prng,
            1,
            vector_FuzzExtMulPairwiseTree::size(&raw const (*this).values_),
        );
        let mut index = *val;
        index = index.wrapping_add(offset);
        if index >= vector_FuzzExtMulPairwiseTree::size(&raw const (*this).values_) {
            index = index.wrapping_sub(vector_FuzzExtMulPairwiseTree::size(&raw const (*this).values_));
        }
        *val = index;
    }
}

impl ElementOfImpl_GenericKind {
    #[inline]
    pub unsafe fn Mutate(
        this: *mut Self,
        val: *mut ElementOfImplCorpusType,
        mut prng: BitGenRef,
        p3: *const MutationMetadata,
        only_shrink: bool,
    ) {
        if vector_GenericKind::size(&raw const (*this).values_) <= 1 {
            return;
        }
        if only_shrink {
            let mut index = *val;
            if index == 0 {
                return;
            }
            index = Uniform_usize_BitGenRef_ref(&raw mut prng, 0, index);
            *val = index;
            return;
        }
        // Choose a different index.
        let offset =
            Uniform_usize_BitGenRef_ref(&raw mut prng, 1, vector_GenericKind::size(&raw const (*this).values_));
        let mut index = *val;
        index = index.wrapping_add(offset);
        if index >= vector_GenericKind::size(&raw const (*this).values_) {
            index = index.wrapping_sub(vector_GenericKind::size(&raw const (*this).values_));
        }
        *val = index;
    }
}

impl ElementOfImpl_Nullability {
    #[inline]
    pub unsafe fn Mutate(
        this: *mut Self,
        val: *mut ElementOfImplCorpusType,
        mut prng: BitGenRef,
        p3: *const MutationMetadata,
        only_shrink: bool,
    ) {
        if vector_Nullability::size(&raw const (*this).values_) <= 1 {
            return;
        }
        if only_shrink {
            let mut index = *val;
            if index == 0 {
                return;
            }
            index = Uniform_usize_BitGenRef_ref(&raw mut prng, 0, index);
            *val = index;
            return;
        }
        // Choose a different index.
        let offset =
            Uniform_usize_BitGenRef_ref(&raw mut prng, 1, vector_Nullability::size(&raw const (*this).values_));
        let mut index = *val;
        index = index.wrapping_add(offset);
        if index >= vector_Nullability::size(&raw const (*this).values_) {
            index = index.wrapping_sub(vector_Nullability::size(&raw const (*this).values_));
        }
        *val = index;
    }
}

impl ElementOfImpl_ValueType {
    #[inline]
    pub unsafe fn Mutate(
        this: *mut Self,
        val: *mut ElementOfImplCorpusType,
        mut prng: BitGenRef,
        p3: *const MutationMetadata,
        only_shrink: bool,
    ) {
        if vector_ValueType::size(&raw const (*this).values_) <= 1 {
            return;
        }
        if only_shrink {
            let mut index = *val;
            if index == 0 {
                return;
            }
            index = Uniform_usize_BitGenRef_ref(&raw mut prng, 0, index);
            *val = index;
            return;
        }
        // Choose a different index.
        let offset = Uniform_usize_BitGenRef_ref(&raw mut prng, 1, vector_ValueType::size(&raw const (*this).values_));
        let mut index = *val;
        index = index.wrapping_add(offset);
        if index >= vector_ValueType::size(&raw const (*this).values_) {
            index = index.wrapping_sub(vector_ValueType::size(&raw const (*this).values_));
        }
        *val = index;
    }
}

impl ElementOfImpl_WasmOpcode {
    #[inline]
    pub unsafe fn Mutate(
        this: *mut Self,
        val: *mut ElementOfImplCorpusType,
        mut prng: BitGenRef,
        p3: *const MutationMetadata,
        only_shrink: bool,
    ) {
        if vector_WasmOpcode::size(&raw const (*this).values_) <= 1 {
            return;
        }
        if only_shrink {
            let mut index = *val;
            if index == 0 {
                return;
            }
            index = Uniform_usize_BitGenRef_ref(&raw mut prng, 0, index);
            *val = index;
            return;
        }
        // Choose a different index.
        let offset = Uniform_usize_BitGenRef_ref(&raw mut prng, 1, vector_WasmOpcode::size(&raw const (*this).values_));
        let mut index = *val;
        index = index.wrapping_add(offset);
        if index >= vector_WasmOpcode::size(&raw const (*this).values_) {
            index = index.wrapping_sub(vector_WasmOpcode::size(&raw const (*this).values_));
        }
        *val = index;
    }
}

impl ElementOfImpl_Value {
    #[inline]
    pub unsafe fn GetValue(ret: *mut Value, this: *const Self, value: ElementOfImplCorpusType) {
        Json_ctor_Value_ref_e9d08(ret, __Cr_vector_Value_e452e::op_index(&raw const (*this).values_, value));
    }
}

impl ElementOfImpl_bool {
    #[inline]
    pub unsafe fn GetValue(this: *const Self, value: ElementOfImplCorpusType) -> bool {
        vector_bool::op_index_const(&raw const (*this).values_, value)
    }
}

impl ElementOfImpl_i8 {
    #[inline]
    pub unsafe fn GetValue(this: *const Self, value: ElementOfImplCorpusType) -> i8 {
        *vector_i8::op_index_const(&raw const (*this).values_, value)
    }
}

impl ElementOfImpl_i32 {
    #[inline]
    pub unsafe fn GetValue(this: *const Self, value: ElementOfImplCorpusType) -> i32 {
        *vector_i32::op_index_const(&raw const (*this).values_, value)
    }
}

impl ElementOfImpl_vector_u8 {
    #[inline]
    pub unsafe fn GetValue(ret: *mut vector_u8, this: *const Self, value: ElementOfImplCorpusType) {
        vector_u8::ctor_vector_u8_ref(ret, vector_vector_u8::op_index_const(&raw const (*this).values_, value));
    }
}

impl ElementOfImpl_vector_u16 {
    #[inline]
    pub unsafe fn GetValue(ret: *mut __Cr_vector_u16_afb8d, this: *const Self, value: ElementOfImplCorpusType) {
        __Cr_vector_u16_afb8d::ctor_vector_u16_ref(
            ret,
            vector_vector_u16::op_index_const(&raw const (*this).values_, value),
        );
    }
}

impl ElementOfImpl_u32 {
    #[inline]
    pub unsafe fn GetValue(this: *const Self, value: ElementOfImplCorpusType) -> u32 {
        *vector_u32::op_index_const(&raw const (*this).values_, value)
    }
}

impl ElementOfImpl_DefaultExportKind {
    #[inline]
    pub unsafe fn GetValue(this: *const Self, value: ElementOfImplCorpusType) -> DefaultExportKind {
        *vector_DefaultExportKind::op_index(&raw const (*this).values_, value)
    }
}

impl ElementOfImpl_DriverActionKind {
    #[inline]
    pub unsafe fn GetValue(this: *const Self, value: ElementOfImplCorpusType) -> DriverActionKind {
        *vector_DriverActionKind::op_index(&raw const (*this).values_, value)
    }
}

impl ElementOfImpl_EdgeKind {
    #[inline]
    pub unsafe fn GetValue(this: *const Self, value: ElementOfImplCorpusType) -> EdgeKind {
        *vector_EdgeKind::op_index(&raw const (*this).values_, value)
    }
}

impl ElementOfImpl_OpKind {
    #[inline]
    pub unsafe fn GetValue(this: *const Self, value: ElementOfImplCorpusType) -> OpKind {
        *vector_OpKind::op_index(&raw const (*this).values_, value)
    }
}

impl ElementOfImpl_SyntheticModuleKind {
    #[inline]
    pub unsafe fn GetValue(this: *const Self, value: ElementOfImplCorpusType) -> SyntheticModuleKind {
        *vector_SyntheticModuleKind::op_index(&raw const (*this).values_, value)
    }
}

impl ElementOfImpl_ThenSettleKind {
    #[inline]
    pub unsafe fn GetValue(this: *const Self, value: ElementOfImplCorpusType) -> ThenSettleKind {
        *vector_ThenSettleKind::op_index(&raw const (*this).values_, value)
    }
}

impl ElementOfImpl_WrapperKind {
    #[inline]
    pub unsafe fn GetValue(this: *const Self, value: ElementOfImplCorpusType) -> WrapperKind {
        *vector_WrapperKind::op_index(&raw const (*this).values_, value)
    }
}

impl ElementOfImpl_SharedFlag {
    #[inline]
    pub unsafe fn GetValue(this: *const Self, value: ElementOfImplCorpusType) -> SharedFlag {
        *vector_SharedFlag::op_index(&raw const (*this).values_, value)
    }
}

impl ElementOfImpl_FuzzExtMulPairwiseTree {
    #[inline]
    pub unsafe fn GetValue(this: *const Self, value: ElementOfImplCorpusType) -> FuzzExtMulPairwiseTree {
        *vector_FuzzExtMulPairwiseTree::op_index(&raw const (*this).values_, value)
    }
}

impl ElementOfImpl_GenericKind {
    #[inline]
    pub unsafe fn GetValue(this: *const Self, value: ElementOfImplCorpusType) -> GenericKind {
        *vector_GenericKind::op_index(&raw const (*this).values_, value)
    }
}

impl ElementOfImpl_Nullability {
    #[inline]
    pub unsafe fn GetValue(this: *const Self, value: ElementOfImplCorpusType) -> Nullability {
        *vector_Nullability::op_index(&raw const (*this).values_, value)
    }
}

impl ElementOfImpl_ValueType {
    #[inline]
    pub unsafe fn GetValue(this: *const Self, value: ElementOfImplCorpusType) -> ValueType {
        *vector_ValueType::op_index_const(&raw const (*this).values_, value)
    }
}

impl ElementOfImpl_WasmOpcode {
    #[inline]
    pub unsafe fn GetValue(this: *const Self, value: ElementOfImplCorpusType) -> WasmOpcode {
        *vector_WasmOpcode::op_index(&raw const (*this).values_, value)
    }
}

impl ElementOfImpl_Value {
    #[inline]
    pub unsafe fn FromValue(this: *const Self, v: *const Value) -> optional_ElementOfImplCorpusType {
        // For simple scalar types we try to find them in the list.
        // Otherwise, we fail unconditionally because we might not be able to
        // effectively compare the values.
        // Checking for `operator==` is not enough. You will have false positives
        // where `operator==` exists but it either doens't compile or it gives the
        // wrong answer.
        // TODO(b/298068402): Improve this.
        optional_ElementOfImplCorpusType::new_nullopt_t(nullopt)
    }
}

impl ElementOfImpl_bool {
    #[inline]
    pub unsafe fn FromValue(this: *const Self, v: bool) -> optional_ElementOfImplCorpusType {
        // For simple scalar types we try to find them in the list.
        // Otherwise, we fail unconditionally because we might not be able to
        // effectively compare the values.
        // Checking for `operator==` is not enough. You will have false positives
        // where `operator==` exists but it either doens't compile or it gives the
        // wrong answer.
        // TODO(b/298068402): Improve this.
        let it = find_36eb(
            vector_bool::begin_const(&raw const (*this).values_),
            vector_bool::end_const(&raw const (*this).values_),
            v,
        );
        if op_eq(it, vector_bool::end_const(&raw const (*this).values_)) {
            optional_ElementOfImplCorpusType::new_nullopt_t(nullopt)
        } else {
            optional_ElementOfImplCorpusType::new_ElementOfImplCorpusType_0(op_sub(
                it,
                vector_bool::begin_const(&raw const (*this).values_),
            ) as ElementOfImplCorpusType)
        }
    }
}

impl ElementOfImpl_i8 {
    #[inline]
    pub unsafe fn FromValue(this: *const Self, v: *const i8) -> optional_ElementOfImplCorpusType {
        // For simple scalar types we try to find them in the list.
        // Otherwise, we fail unconditionally because we might not be able to
        // effectively compare the values.
        // Checking for `operator==` is not enough. You will have false positives
        // where `operator==` exists but it either doens't compile or it gives the
        // wrong answer.
        // TODO(b/298068402): Improve this.
        let it = find___wrap_iter_const_i8_ptr_i8(
            vector_i8::begin_const(&raw const (*this).values_),
            vector_i8::end_const(&raw const (*this).values_),
            *v,
        );
        let a_2 = vector_i8::end_const(&raw const (*this).values_);
        if op_eq___wrap_iter_const_i8_ptr_ref(it, a_2) {
            optional_ElementOfImplCorpusType::new_nullopt_t(nullopt)
        } else {
            let a_4 = vector_i8::begin_const(&raw const (*this).values_);
            optional_ElementOfImplCorpusType::new_ElementOfImplCorpusType_0(
                op_sub_const_i8_ptr(it, a_4) as ElementOfImplCorpusType
            )
        }
    }
}

impl ElementOfImpl_i32 {
    #[inline]
    pub unsafe fn FromValue(this: *const Self, v: *const i32) -> optional_ElementOfImplCorpusType {
        // For simple scalar types we try to find them in the list.
        // Otherwise, we fail unconditionally because we might not be able to
        // effectively compare the values.
        // Checking for `operator==` is not enough. You will have false positives
        // where `operator==` exists but it either doens't compile or it gives the
        // wrong answer.
        // TODO(b/298068402): Improve this.
        let it = find___wrap_iter_const_i32_ptr_i32(
            vector_i32::begin_const(&raw const (*this).values_),
            vector_i32::end_const(&raw const (*this).values_),
            *v,
        );
        let a_2 = vector_i32::end_const(&raw const (*this).values_);
        if op_eq___wrap_iter_const_i32_ptr_ref(it, a_2) {
            optional_ElementOfImplCorpusType::new_nullopt_t(nullopt)
        } else {
            let a_4 = vector_i32::begin_const(&raw const (*this).values_);
            optional_ElementOfImplCorpusType::new_ElementOfImplCorpusType_0(
                op_sub_const_i32_ptr(it, a_4) as ElementOfImplCorpusType
            )
        }
    }
}

impl ElementOfImpl_vector_u8 {
    #[inline]
    pub unsafe fn FromValue(this: *const Self, v: *const vector_u8) -> optional_ElementOfImplCorpusType {
        // For simple scalar types we try to find them in the list.
        // Otherwise, we fail unconditionally because we might not be able to
        // effectively compare the values.
        // Checking for `operator==` is not enough. You will have false positives
        // where `operator==` exists but it either doens't compile or it gives the
        // wrong answer.
        // TODO(b/298068402): Improve this.
        optional_ElementOfImplCorpusType::new_nullopt_t(nullopt)
    }
}

impl ElementOfImpl_vector_u16 {
    #[inline]
    pub unsafe fn FromValue(this: *const Self, v: *const __Cr_vector_u16_afb8d) -> optional_ElementOfImplCorpusType {
        // For simple scalar types we try to find them in the list.
        // Otherwise, we fail unconditionally because we might not be able to
        // effectively compare the values.
        // Checking for `operator==` is not enough. You will have false positives
        // where `operator==` exists but it either doens't compile or it gives the
        // wrong answer.
        // TODO(b/298068402): Improve this.
        optional_ElementOfImplCorpusType::new_nullopt_t(nullopt)
    }
}

impl ElementOfImpl_u32 {
    #[inline]
    pub unsafe fn FromValue(this: *const Self, v: *const u32) -> optional_ElementOfImplCorpusType {
        // For simple scalar types we try to find them in the list.
        // Otherwise, we fail unconditionally because we might not be able to
        // effectively compare the values.
        // Checking for `operator==` is not enough. You will have false positives
        // where `operator==` exists but it either doens't compile or it gives the
        // wrong answer.
        // TODO(b/298068402): Improve this.
        let it = find___wrap_iter_const_u32_ptr_u32(
            vector_u32::begin_const(&raw const (*this).values_),
            vector_u32::end_const(&raw const (*this).values_),
            *v,
        );
        let a_2 = vector_u32::end_const(&raw const (*this).values_);
        if op_eq___wrap_iter_const_u32_ptr_ref(it, a_2) {
            optional_ElementOfImplCorpusType::new_nullopt_t(nullopt)
        } else {
            let a_4 = vector_u32::begin_const(&raw const (*this).values_);
            optional_ElementOfImplCorpusType::new_ElementOfImplCorpusType_0(
                op_sub_const_u32_ptr(it, a_4) as ElementOfImplCorpusType
            )
        }
    }
}

impl ElementOfImpl_DefaultExportKind {
    #[inline]
    pub unsafe fn FromValue(this: *const Self, v: *const DefaultExportKind) -> optional_ElementOfImplCorpusType {
        // For simple scalar types we try to find them in the list.
        // Otherwise, we fail unconditionally because we might not be able to
        // effectively compare the values.
        // Checking for `operator==` is not enough. You will have false positives
        // where `operator==` exists but it either doens't compile or it gives the
        // wrong answer.
        // TODO(b/298068402): Improve this.
        let it = find_4f18(
            vector_DefaultExportKind::begin(&raw const (*this).values_),
            vector_DefaultExportKind::end(&raw const (*this).values_),
            *v,
        );
        let a_2 = vector_DefaultExportKind::end(&raw const (*this).values_);
        if op_eq___wrap_iter_const_DefaultExportKind_ptr_ref(it, a_2) {
            optional_ElementOfImplCorpusType::new_nullopt_t(nullopt)
        } else {
            let a_4 = vector_DefaultExportKind::begin(&raw const (*this).values_);
            optional_ElementOfImplCorpusType::new_ElementOfImplCorpusType_0(
                op_sub_const_DefaultExportKind_ptr(it, a_4) as ElementOfImplCorpusType
            )
        }
    }
}

impl ElementOfImpl_DriverActionKind {
    #[inline]
    pub unsafe fn FromValue(this: *const Self, v: *const DriverActionKind) -> optional_ElementOfImplCorpusType {
        // For simple scalar types we try to find them in the list.
        // Otherwise, we fail unconditionally because we might not be able to
        // effectively compare the values.
        // Checking for `operator==` is not enough. You will have false positives
        // where `operator==` exists but it either doens't compile or it gives the
        // wrong answer.
        // TODO(b/298068402): Improve this.
        let it = find_99cb(
            vector_DriverActionKind::begin(&raw const (*this).values_),
            vector_DriverActionKind::end(&raw const (*this).values_),
            *v,
        );
        let a_2 = vector_DriverActionKind::end(&raw const (*this).values_);
        if op_eq___wrap_iter_const_DriverActionKind_ptr_ref(it, a_2) {
            optional_ElementOfImplCorpusType::new_nullopt_t(nullopt)
        } else {
            let a_4 = vector_DriverActionKind::begin(&raw const (*this).values_);
            optional_ElementOfImplCorpusType::new_ElementOfImplCorpusType_0(
                op_sub_const_DriverActionKind_ptr(it, a_4) as ElementOfImplCorpusType
            )
        }
    }
}

impl ElementOfImpl_EdgeKind {
    #[inline]
    pub unsafe fn FromValue(this: *const Self, v: *const EdgeKind) -> optional_ElementOfImplCorpusType {
        // For simple scalar types we try to find them in the list.
        // Otherwise, we fail unconditionally because we might not be able to
        // effectively compare the values.
        // Checking for `operator==` is not enough. You will have false positives
        // where `operator==` exists but it either doens't compile or it gives the
        // wrong answer.
        // TODO(b/298068402): Improve this.
        let it = find_8371(
            vector_EdgeKind::begin(&raw const (*this).values_),
            vector_EdgeKind::end(&raw const (*this).values_),
            *v,
        );
        let a_2 = vector_EdgeKind::end(&raw const (*this).values_);
        if op_eq___wrap_iter_const_EdgeKind_ptr_ref(it, a_2) {
            optional_ElementOfImplCorpusType::new_nullopt_t(nullopt)
        } else {
            let a_4 = vector_EdgeKind::begin(&raw const (*this).values_);
            optional_ElementOfImplCorpusType::new_ElementOfImplCorpusType_0(
                op_sub_const_EdgeKind_ptr(it, a_4) as ElementOfImplCorpusType
            )
        }
    }
}

impl ElementOfImpl_OpKind {
    #[inline]
    pub unsafe fn FromValue(this: *const Self, v: *const OpKind) -> optional_ElementOfImplCorpusType {
        // For simple scalar types we try to find them in the list.
        // Otherwise, we fail unconditionally because we might not be able to
        // effectively compare the values.
        // Checking for `operator==` is not enough. You will have false positives
        // where `operator==` exists but it either doens't compile or it gives the
        // wrong answer.
        // TODO(b/298068402): Improve this.
        let it = find_aa48(
            vector_OpKind::begin(&raw const (*this).values_),
            vector_OpKind::end(&raw const (*this).values_),
            *v,
        );
        let a_2 = vector_OpKind::end(&raw const (*this).values_);
        if op_eq___wrap_iter_const_OpKind_ptr_ref(it, a_2) {
            optional_ElementOfImplCorpusType::new_nullopt_t(nullopt)
        } else {
            let a_4 = vector_OpKind::begin(&raw const (*this).values_);
            optional_ElementOfImplCorpusType::new_ElementOfImplCorpusType_0(
                op_sub_const_OpKind_ptr(it, a_4) as ElementOfImplCorpusType
            )
        }
    }
}

impl ElementOfImpl_SyntheticModuleKind {
    #[inline]
    pub unsafe fn FromValue(this: *const Self, v: *const SyntheticModuleKind) -> optional_ElementOfImplCorpusType {
        // For simple scalar types we try to find them in the list.
        // Otherwise, we fail unconditionally because we might not be able to
        // effectively compare the values.
        // Checking for `operator==` is not enough. You will have false positives
        // where `operator==` exists but it either doens't compile or it gives the
        // wrong answer.
        // TODO(b/298068402): Improve this.
        let it = find_f57d(
            vector_SyntheticModuleKind::begin_const(&raw const (*this).values_),
            vector_SyntheticModuleKind::end_const(&raw const (*this).values_),
            *v,
        );
        let a_2 = vector_SyntheticModuleKind::end_const(&raw const (*this).values_);
        if op_eq___wrap_iter_const_SyntheticModuleKind_ptr_ref(it, a_2) {
            optional_ElementOfImplCorpusType::new_nullopt_t(nullopt)
        } else {
            let a_4 = vector_SyntheticModuleKind::begin_const(&raw const (*this).values_);
            optional_ElementOfImplCorpusType::new_ElementOfImplCorpusType_0(op_sub_const_SyntheticModuleKind_ptr(
                it, a_4,
            ) as ElementOfImplCorpusType)
        }
    }
}

impl ElementOfImpl_ThenSettleKind {
    #[inline]
    pub unsafe fn FromValue(this: *const Self, v: *const ThenSettleKind) -> optional_ElementOfImplCorpusType {
        // For simple scalar types we try to find them in the list.
        // Otherwise, we fail unconditionally because we might not be able to
        // effectively compare the values.
        // Checking for `operator==` is not enough. You will have false positives
        // where `operator==` exists but it either doens't compile or it gives the
        // wrong answer.
        // TODO(b/298068402): Improve this.
        let it = find_209e(
            vector_ThenSettleKind::begin(&raw const (*this).values_),
            vector_ThenSettleKind::end(&raw const (*this).values_),
            *v,
        );
        let a_2 = vector_ThenSettleKind::end(&raw const (*this).values_);
        if op_eq___wrap_iter_const_ThenSettleKind_ptr_ref(it, a_2) {
            optional_ElementOfImplCorpusType::new_nullopt_t(nullopt)
        } else {
            let a_4 = vector_ThenSettleKind::begin(&raw const (*this).values_);
            optional_ElementOfImplCorpusType::new_ElementOfImplCorpusType_0(
                op_sub_const_ThenSettleKind_ptr(it, a_4) as ElementOfImplCorpusType
            )
        }
    }
}

impl ElementOfImpl_WrapperKind {
    #[inline]
    pub unsafe fn FromValue(this: *const Self, v: *const WrapperKind) -> optional_ElementOfImplCorpusType {
        // For simple scalar types we try to find them in the list.
        // Otherwise, we fail unconditionally because we might not be able to
        // effectively compare the values.
        // Checking for `operator==` is not enough. You will have false positives
        // where `operator==` exists but it either doens't compile or it gives the
        // wrong answer.
        // TODO(b/298068402): Improve this.
        let it = find_0efd(
            vector_WrapperKind::begin(&raw const (*this).values_),
            vector_WrapperKind::end(&raw const (*this).values_),
            *v,
        );
        let a_2 = vector_WrapperKind::end(&raw const (*this).values_);
        if op_eq___wrap_iter_const_WrapperKind_ptr_ref(it, a_2) {
            optional_ElementOfImplCorpusType::new_nullopt_t(nullopt)
        } else {
            let a_4 = vector_WrapperKind::begin(&raw const (*this).values_);
            optional_ElementOfImplCorpusType::new_ElementOfImplCorpusType_0(
                op_sub_const_WrapperKind_ptr(it, a_4) as ElementOfImplCorpusType
            )
        }
    }
}

impl ElementOfImpl_SharedFlag {
    #[inline]
    pub unsafe fn FromValue(this: *const Self, v: *const SharedFlag) -> optional_ElementOfImplCorpusType {
        // For simple scalar types we try to find them in the list.
        // Otherwise, we fail unconditionally because we might not be able to
        // effectively compare the values.
        // Checking for `operator==` is not enough. You will have false positives
        // where `operator==` exists but it either doens't compile or it gives the
        // wrong answer.
        // TODO(b/298068402): Improve this.
        optional_ElementOfImplCorpusType::new_nullopt_t(nullopt)
    }
}

impl ElementOfImpl_FuzzExtMulPairwiseTree {
    #[inline]
    pub unsafe fn FromValue(this: *const Self, v: *const FuzzExtMulPairwiseTree) -> optional_ElementOfImplCorpusType {
        // For simple scalar types we try to find them in the list.
        // Otherwise, we fail unconditionally because we might not be able to
        // effectively compare the values.
        // Checking for `operator==` is not enough. You will have false positives
        // where `operator==` exists but it either doens't compile or it gives the
        // wrong answer.
        // TODO(b/298068402): Improve this.
        optional_ElementOfImplCorpusType::new_nullopt_t(nullopt)
    }
}

impl ElementOfImpl_GenericKind {
    #[inline]
    pub unsafe fn FromValue(this: *const Self, v: *const GenericKind) -> optional_ElementOfImplCorpusType {
        // For simple scalar types we try to find them in the list.
        // Otherwise, we fail unconditionally because we might not be able to
        // effectively compare the values.
        // Checking for `operator==` is not enough. You will have false positives
        // where `operator==` exists but it either doens't compile or it gives the
        // wrong answer.
        // TODO(b/298068402): Improve this.
        let it = find_ac6d(
            vector_GenericKind::begin(&raw const (*this).values_),
            vector_GenericKind::end(&raw const (*this).values_),
            *v,
        );
        let a_2 = vector_GenericKind::end(&raw const (*this).values_);
        if op_eq___wrap_iter_const_GenericKind_ptr_ref(it, a_2) {
            optional_ElementOfImplCorpusType::new_nullopt_t(nullopt)
        } else {
            let a_4 = vector_GenericKind::begin(&raw const (*this).values_);
            optional_ElementOfImplCorpusType::new_ElementOfImplCorpusType_0(
                op_sub_const_GenericKind_ptr(it, a_4) as ElementOfImplCorpusType
            )
        }
    }
}

impl ElementOfImpl_Nullability {
    #[inline]
    pub unsafe fn FromValue(this: *const Self, v: *const Nullability) -> optional_ElementOfImplCorpusType {
        // For simple scalar types we try to find them in the list.
        // Otherwise, we fail unconditionally because we might not be able to
        // effectively compare the values.
        // Checking for `operator==` is not enough. You will have false positives
        // where `operator==` exists but it either doens't compile or it gives the
        // wrong answer.
        // TODO(b/298068402): Improve this.
        let it = find_de62(
            vector_Nullability::begin(&raw const (*this).values_),
            vector_Nullability::end(&raw const (*this).values_),
            *v,
        );
        let a_2 = vector_Nullability::end(&raw const (*this).values_);
        if op_eq___wrap_iter_const_Nullability_ptr_ref(it, a_2) {
            optional_ElementOfImplCorpusType::new_nullopt_t(nullopt)
        } else {
            let a_4 = vector_Nullability::begin(&raw const (*this).values_);
            optional_ElementOfImplCorpusType::new_ElementOfImplCorpusType_0(
                op_sub_const_Nullability_ptr(it, a_4) as ElementOfImplCorpusType
            )
        }
    }
}

impl ElementOfImpl_ValueType {
    #[inline]
    pub unsafe fn FromValue(this: *const Self, v: *const ValueType) -> optional_ElementOfImplCorpusType {
        // For simple scalar types we try to find them in the list.
        // Otherwise, we fail unconditionally because we might not be able to
        // effectively compare the values.
        // Checking for `operator==` is not enough. You will have false positives
        // where `operator==` exists but it either doens't compile or it gives the
        // wrong answer.
        // TODO(b/298068402): Improve this.
        optional_ElementOfImplCorpusType::new_nullopt_t(nullopt)
    }
}

impl ElementOfImpl_WasmOpcode {
    #[inline]
    pub unsafe fn FromValue(this: *const Self, v: *const WasmOpcode) -> optional_ElementOfImplCorpusType {
        // For simple scalar types we try to find them in the list.
        // Otherwise, we fail unconditionally because we might not be able to
        // effectively compare the values.
        // Checking for `operator==` is not enough. You will have false positives
        // where `operator==` exists but it either doens't compile or it gives the
        // wrong answer.
        // TODO(b/298068402): Improve this.
        let it = find_2a3f(
            vector_WasmOpcode::begin(&raw const (*this).values_),
            vector_WasmOpcode::end(&raw const (*this).values_),
            *v,
        );
        let a_2 = vector_WasmOpcode::end(&raw const (*this).values_);
        if op_eq___wrap_iter_const_WasmOpcode_ptr_ref(it, a_2) {
            optional_ElementOfImplCorpusType::new_nullopt_t(nullopt)
        } else {
            let a_4 = vector_WasmOpcode::begin(&raw const (*this).values_);
            optional_ElementOfImplCorpusType::new_ElementOfImplCorpusType_0(
                op_sub_const_WasmOpcode_ptr(it, a_4) as ElementOfImplCorpusType
            )
        }
    }
}

impl ElementOfImpl_Value {
    #[inline]
    pub unsafe fn GetPrinter(this: *const Self) -> UnknownPrinter { AutodetectTypePrinter_Value() }
}

impl ElementOfImpl_bool {
    #[inline]
    pub unsafe fn GetPrinter(this: *const Self) -> IntegralPrinter { AutodetectTypePrinter_bool() }
}

impl ElementOfImpl_i8 {
    #[inline]
    pub unsafe fn GetPrinter(this: *const Self) -> IntegralPrinter { AutodetectTypePrinter_i8() }
}

impl ElementOfImpl_i32 {
    #[inline]
    pub unsafe fn GetPrinter(this: *const Self) -> IntegralPrinter { AutodetectTypePrinter_i32() }
}

impl ElementOfImpl_vector_u8 {
    #[inline]
    pub unsafe fn GetPrinter(this: *const Self) -> StringPrinter { AutodetectTypePrinter_vector_u8() }
}

impl ElementOfImpl_vector_u16 {
    #[inline]
    pub unsafe fn GetPrinter(this: *const Self) -> UnknownPrinter { AutodetectTypePrinter_vector_u16() }
}

impl ElementOfImpl_u32 {
    #[inline]
    pub unsafe fn GetPrinter(this: *const Self) -> IntegralPrinter { AutodetectTypePrinter_u32() }
}

impl ElementOfImpl_DefaultExportKind {
    #[inline]
    pub unsafe fn GetPrinter(this: *const Self) -> IntegralPrinter { AutodetectTypePrinter_DefaultExportKind() }
}

impl ElementOfImpl_DriverActionKind {
    #[inline]
    pub unsafe fn GetPrinter(this: *const Self) -> IntegralPrinter { AutodetectTypePrinter_DriverActionKind() }
}

impl ElementOfImpl_EdgeKind {
    #[inline]
    pub unsafe fn GetPrinter(this: *const Self) -> IntegralPrinter { AutodetectTypePrinter_EdgeKind() }
}

impl ElementOfImpl_OpKind {
    #[inline]
    pub unsafe fn GetPrinter(this: *const Self) -> IntegralPrinter { AutodetectTypePrinter_OpKind() }
}

impl ElementOfImpl_SyntheticModuleKind {
    #[inline]
    pub unsafe fn GetPrinter(this: *const Self) -> IntegralPrinter { AutodetectTypePrinter_SyntheticModuleKind() }
}

impl ElementOfImpl_ThenSettleKind {
    #[inline]
    pub unsafe fn GetPrinter(this: *const Self) -> IntegralPrinter { AutodetectTypePrinter_ThenSettleKind() }
}

impl ElementOfImpl_WrapperKind {
    #[inline]
    pub unsafe fn GetPrinter(this: *const Self) -> IntegralPrinter { AutodetectTypePrinter_WrapperKind() }
}

impl ElementOfImpl_SharedFlag {
    #[inline]
    pub unsafe fn GetPrinter(this: *const Self) -> UnknownPrinter { AutodetectTypePrinter_SharedFlag() }
}

impl ElementOfImpl_FuzzExtMulPairwiseTree {
    #[inline]
    pub unsafe fn GetPrinter(this: *const Self) -> AutodetectAggregatePrinter {
        AutodetectTypePrinter_FuzzExtMulPairwiseTree()
    }
}

impl ElementOfImpl_GenericKind {
    #[inline]
    pub unsafe fn GetPrinter(this: *const Self) -> IntegralPrinter { AutodetectTypePrinter_GenericKind() }
}

impl ElementOfImpl_Nullability {
    #[inline]
    pub unsafe fn GetPrinter(this: *const Self) -> IntegralPrinter { AutodetectTypePrinter_Nullability() }
}

impl ElementOfImpl_ValueType {
    #[inline]
    pub unsafe fn GetPrinter(this: *const Self) -> AutodetectAggregatePrinter { AutodetectTypePrinter_ValueType() }
}

impl ElementOfImpl_WasmOpcode {
    #[inline]
    pub unsafe fn GetPrinter(this: *const Self) -> IntegralPrinter { AutodetectTypePrinter_WasmOpcode() }
}

impl ElementOfImpl_Value {
    #[inline]
    pub unsafe fn ParseCorpus(this: *const Self, obj: *const IRObject) -> optional_ElementOfImplCorpusType {
        IRObject::ToCorpus_ElementOfImplCorpusType(obj)
    }
}

impl ElementOfImpl_bool {
    #[inline]
    pub unsafe fn ParseCorpus(this: *const Self, obj: *const IRObject) -> optional_ElementOfImplCorpusType {
        IRObject::ToCorpus_ElementOfImplCorpusType(obj)
    }
}

impl ElementOfImpl_i8 {
    #[inline]
    pub unsafe fn ParseCorpus(this: *const Self, obj: *const IRObject) -> optional_ElementOfImplCorpusType {
        IRObject::ToCorpus_ElementOfImplCorpusType(obj)
    }
}

impl ElementOfImpl_i32 {
    #[inline]
    pub unsafe fn ParseCorpus(this: *const Self, obj: *const IRObject) -> optional_ElementOfImplCorpusType {
        IRObject::ToCorpus_ElementOfImplCorpusType(obj)
    }
}

impl ElementOfImpl_vector_u8 {
    #[inline]
    pub unsafe fn ParseCorpus(this: *const Self, obj: *const IRObject) -> optional_ElementOfImplCorpusType {
        IRObject::ToCorpus_ElementOfImplCorpusType(obj)
    }
}

impl ElementOfImpl_vector_u16 {
    #[inline]
    pub unsafe fn ParseCorpus(this: *const Self, obj: *const IRObject) -> optional_ElementOfImplCorpusType {
        IRObject::ToCorpus_ElementOfImplCorpusType(obj)
    }
}

impl ElementOfImpl_u32 {
    #[inline]
    pub unsafe fn ParseCorpus(this: *const Self, obj: *const IRObject) -> optional_ElementOfImplCorpusType {
        IRObject::ToCorpus_ElementOfImplCorpusType(obj)
    }
}

impl ElementOfImpl_DefaultExportKind {
    #[inline]
    pub unsafe fn ParseCorpus(this: *const Self, obj: *const IRObject) -> optional_ElementOfImplCorpusType {
        IRObject::ToCorpus_ElementOfImplCorpusType(obj)
    }
}

impl ElementOfImpl_DriverActionKind {
    #[inline]
    pub unsafe fn ParseCorpus(this: *const Self, obj: *const IRObject) -> optional_ElementOfImplCorpusType {
        IRObject::ToCorpus_ElementOfImplCorpusType(obj)
    }
}

impl ElementOfImpl_EdgeKind {
    #[inline]
    pub unsafe fn ParseCorpus(this: *const Self, obj: *const IRObject) -> optional_ElementOfImplCorpusType {
        IRObject::ToCorpus_ElementOfImplCorpusType(obj)
    }
}

impl ElementOfImpl_OpKind {
    #[inline]
    pub unsafe fn ParseCorpus(this: *const Self, obj: *const IRObject) -> optional_ElementOfImplCorpusType {
        IRObject::ToCorpus_ElementOfImplCorpusType(obj)
    }
}

impl ElementOfImpl_SyntheticModuleKind {
    #[inline]
    pub unsafe fn ParseCorpus(this: *const Self, obj: *const IRObject) -> optional_ElementOfImplCorpusType {
        IRObject::ToCorpus_ElementOfImplCorpusType(obj)
    }
}

impl ElementOfImpl_ThenSettleKind {
    #[inline]
    pub unsafe fn ParseCorpus(this: *const Self, obj: *const IRObject) -> optional_ElementOfImplCorpusType {
        IRObject::ToCorpus_ElementOfImplCorpusType(obj)
    }
}

impl ElementOfImpl_WrapperKind {
    #[inline]
    pub unsafe fn ParseCorpus(this: *const Self, obj: *const IRObject) -> optional_ElementOfImplCorpusType {
        IRObject::ToCorpus_ElementOfImplCorpusType(obj)
    }
}

impl ElementOfImpl_SharedFlag {
    #[inline]
    pub unsafe fn ParseCorpus(this: *const Self, obj: *const IRObject) -> optional_ElementOfImplCorpusType {
        IRObject::ToCorpus_ElementOfImplCorpusType(obj)
    }
}

impl ElementOfImpl_FuzzExtMulPairwiseTree {
    #[inline]
    pub unsafe fn ParseCorpus(this: *const Self, obj: *const IRObject) -> optional_ElementOfImplCorpusType {
        IRObject::ToCorpus_ElementOfImplCorpusType(obj)
    }
}

impl ElementOfImpl_GenericKind {
    #[inline]
    pub unsafe fn ParseCorpus(this: *const Self, obj: *const IRObject) -> optional_ElementOfImplCorpusType {
        IRObject::ToCorpus_ElementOfImplCorpusType(obj)
    }
}

impl ElementOfImpl_Nullability {
    #[inline]
    pub unsafe fn ParseCorpus(this: *const Self, obj: *const IRObject) -> optional_ElementOfImplCorpusType {
        IRObject::ToCorpus_ElementOfImplCorpusType(obj)
    }
}

impl ElementOfImpl_ValueType {
    #[inline]
    pub unsafe fn ParseCorpus(this: *const Self, obj: *const IRObject) -> optional_ElementOfImplCorpusType {
        IRObject::ToCorpus_ElementOfImplCorpusType(obj)
    }
}

impl ElementOfImpl_WasmOpcode {
    #[inline]
    pub unsafe fn ParseCorpus(this: *const Self, obj: *const IRObject) -> optional_ElementOfImplCorpusType {
        IRObject::ToCorpus_ElementOfImplCorpusType(obj)
    }
}

impl ElementOfImpl_Value {
    #[inline]
    pub unsafe fn SerializeCorpus(ret: *mut IRObject, this: *const Self, v: ElementOfImplCorpusType) {
        IRObject::FromCorpus_ElementOfImplCorpusType(ret, v);
    }
}

impl ElementOfImpl_bool {
    #[inline]
    pub unsafe fn SerializeCorpus(ret: *mut IRObject, this: *const Self, v: ElementOfImplCorpusType) {
        IRObject::FromCorpus_ElementOfImplCorpusType(ret, v);
    }
}

impl ElementOfImpl_i8 {
    #[inline]
    pub unsafe fn SerializeCorpus(ret: *mut IRObject, this: *const Self, v: ElementOfImplCorpusType) {
        IRObject::FromCorpus_ElementOfImplCorpusType(ret, v);
    }
}

impl ElementOfImpl_i32 {
    #[inline]
    pub unsafe fn SerializeCorpus(ret: *mut IRObject, this: *const Self, v: ElementOfImplCorpusType) {
        IRObject::FromCorpus_ElementOfImplCorpusType(ret, v);
    }
}

impl ElementOfImpl_vector_u8 {
    #[inline]
    pub unsafe fn SerializeCorpus(ret: *mut IRObject, this: *const Self, v: ElementOfImplCorpusType) {
        IRObject::FromCorpus_ElementOfImplCorpusType(ret, v);
    }
}

impl ElementOfImpl_vector_u16 {
    #[inline]
    pub unsafe fn SerializeCorpus(ret: *mut IRObject, this: *const Self, v: ElementOfImplCorpusType) {
        IRObject::FromCorpus_ElementOfImplCorpusType(ret, v);
    }
}

impl ElementOfImpl_u32 {
    #[inline]
    pub unsafe fn SerializeCorpus(ret: *mut IRObject, this: *const Self, v: ElementOfImplCorpusType) {
        IRObject::FromCorpus_ElementOfImplCorpusType(ret, v);
    }
}

impl ElementOfImpl_DefaultExportKind {
    #[inline]
    pub unsafe fn SerializeCorpus(ret: *mut IRObject, this: *const Self, v: ElementOfImplCorpusType) {
        IRObject::FromCorpus_ElementOfImplCorpusType(ret, v);
    }
}

impl ElementOfImpl_DriverActionKind {
    #[inline]
    pub unsafe fn SerializeCorpus(ret: *mut IRObject, this: *const Self, v: ElementOfImplCorpusType) {
        IRObject::FromCorpus_ElementOfImplCorpusType(ret, v);
    }
}

impl ElementOfImpl_EdgeKind {
    #[inline]
    pub unsafe fn SerializeCorpus(ret: *mut IRObject, this: *const Self, v: ElementOfImplCorpusType) {
        IRObject::FromCorpus_ElementOfImplCorpusType(ret, v);
    }
}

impl ElementOfImpl_OpKind {
    #[inline]
    pub unsafe fn SerializeCorpus(ret: *mut IRObject, this: *const Self, v: ElementOfImplCorpusType) {
        IRObject::FromCorpus_ElementOfImplCorpusType(ret, v);
    }
}

impl ElementOfImpl_SyntheticModuleKind {
    #[inline]
    pub unsafe fn SerializeCorpus(ret: *mut IRObject, this: *const Self, v: ElementOfImplCorpusType) {
        IRObject::FromCorpus_ElementOfImplCorpusType(ret, v);
    }
}

impl ElementOfImpl_ThenSettleKind {
    #[inline]
    pub unsafe fn SerializeCorpus(ret: *mut IRObject, this: *const Self, v: ElementOfImplCorpusType) {
        IRObject::FromCorpus_ElementOfImplCorpusType(ret, v);
    }
}

impl ElementOfImpl_WrapperKind {
    #[inline]
    pub unsafe fn SerializeCorpus(ret: *mut IRObject, this: *const Self, v: ElementOfImplCorpusType) {
        IRObject::FromCorpus_ElementOfImplCorpusType(ret, v);
    }
}

impl ElementOfImpl_SharedFlag {
    #[inline]
    pub unsafe fn SerializeCorpus(ret: *mut IRObject, this: *const Self, v: ElementOfImplCorpusType) {
        IRObject::FromCorpus_ElementOfImplCorpusType(ret, v);
    }
}

impl ElementOfImpl_FuzzExtMulPairwiseTree {
    #[inline]
    pub unsafe fn SerializeCorpus(ret: *mut IRObject, this: *const Self, v: ElementOfImplCorpusType) {
        IRObject::FromCorpus_ElementOfImplCorpusType(ret, v);
    }
}

impl ElementOfImpl_GenericKind {
    #[inline]
    pub unsafe fn SerializeCorpus(ret: *mut IRObject, this: *const Self, v: ElementOfImplCorpusType) {
        IRObject::FromCorpus_ElementOfImplCorpusType(ret, v);
    }
}

impl ElementOfImpl_Nullability {
    #[inline]
    pub unsafe fn SerializeCorpus(ret: *mut IRObject, this: *const Self, v: ElementOfImplCorpusType) {
        IRObject::FromCorpus_ElementOfImplCorpusType(ret, v);
    }
}

impl ElementOfImpl_ValueType {
    #[inline]
    pub unsafe fn SerializeCorpus(ret: *mut IRObject, this: *const Self, v: ElementOfImplCorpusType) {
        IRObject::FromCorpus_ElementOfImplCorpusType(ret, v);
    }
}

impl ElementOfImpl_WasmOpcode {
    #[inline]
    pub unsafe fn SerializeCorpus(ret: *mut IRObject, this: *const Self, v: ElementOfImplCorpusType) {
        IRObject::FromCorpus_ElementOfImplCorpusType(ret, v);
    }
}

impl ElementOfImpl_Value {
    #[inline]
    pub unsafe fn ValidateCorpusValue(ret: *mut Status, this: *const Self, corpus_value: ElementOfImplCorpusType) {
        if corpus_value < __Cr_vector_Value_e452e::size(&raw const (*this).values_) {
            OkStatus(ret);
            return;
        }
        InvalidArgumentError(
            ret,
            string_view { __data_: c"Invalid ElementOf() value".as_ptr(), __size_: 25 },
            SourceLocation::current(
                rt::zeroed!(SourceLocation_PrivateTag),
                114,
                c"../../third_party/fuzztest/src/fuzztest/internal/domains/element_of_impl.h".as_ptr(),
            ),
        );
    }
}

impl ElementOfImpl_bool {
    #[inline]
    pub unsafe fn ValidateCorpusValue(ret: *mut Status, this: *const Self, corpus_value: ElementOfImplCorpusType) {
        if corpus_value < vector_bool::size(&raw const (*this).values_) {
            OkStatus(ret);
            return;
        }
        InvalidArgumentError(
            ret,
            string_view { __data_: c"Invalid ElementOf() value".as_ptr(), __size_: 25 },
            SourceLocation::current(
                rt::zeroed!(SourceLocation_PrivateTag),
                114,
                c"../../third_party/fuzztest/src/fuzztest/internal/domains/element_of_impl.h".as_ptr(),
            ),
        );
    }
}

impl ElementOfImpl_i8 {
    #[inline]
    pub unsafe fn ValidateCorpusValue(ret: *mut Status, this: *const Self, corpus_value: ElementOfImplCorpusType) {
        if corpus_value < vector_i8::size(&raw const (*this).values_) {
            OkStatus(ret);
            return;
        }
        InvalidArgumentError(
            ret,
            string_view { __data_: c"Invalid ElementOf() value".as_ptr(), __size_: 25 },
            SourceLocation::current(
                rt::zeroed!(SourceLocation_PrivateTag),
                114,
                c"../../third_party/fuzztest/src/fuzztest/internal/domains/element_of_impl.h".as_ptr(),
            ),
        );
    }
}

impl ElementOfImpl_i32 {
    #[inline]
    pub unsafe fn ValidateCorpusValue(ret: *mut Status, this: *const Self, corpus_value: ElementOfImplCorpusType) {
        if corpus_value < vector_i32::size(&raw const (*this).values_) {
            OkStatus(ret);
            return;
        }
        InvalidArgumentError(
            ret,
            string_view { __data_: c"Invalid ElementOf() value".as_ptr(), __size_: 25 },
            SourceLocation::current(
                rt::zeroed!(SourceLocation_PrivateTag),
                114,
                c"../../third_party/fuzztest/src/fuzztest/internal/domains/element_of_impl.h".as_ptr(),
            ),
        );
    }
}

impl ElementOfImpl_vector_u8 {
    #[inline]
    pub unsafe fn ValidateCorpusValue(ret: *mut Status, this: *const Self, corpus_value: ElementOfImplCorpusType) {
        if corpus_value < vector_vector_u8::size(&raw const (*this).values_) {
            OkStatus(ret);
            return;
        }
        InvalidArgumentError(
            ret,
            string_view { __data_: c"Invalid ElementOf() value".as_ptr(), __size_: 25 },
            SourceLocation::current(
                rt::zeroed!(SourceLocation_PrivateTag),
                114,
                c"../../third_party/fuzztest/src/fuzztest/internal/domains/element_of_impl.h".as_ptr(),
            ),
        );
    }
}

impl ElementOfImpl_vector_u16 {
    #[inline]
    pub unsafe fn ValidateCorpusValue(ret: *mut Status, this: *const Self, corpus_value: ElementOfImplCorpusType) {
        if corpus_value < vector_vector_u16::size(&raw const (*this).values_) {
            OkStatus(ret);
            return;
        }
        InvalidArgumentError(
            ret,
            string_view { __data_: c"Invalid ElementOf() value".as_ptr(), __size_: 25 },
            SourceLocation::current(
                rt::zeroed!(SourceLocation_PrivateTag),
                114,
                c"../../third_party/fuzztest/src/fuzztest/internal/domains/element_of_impl.h".as_ptr(),
            ),
        );
    }
}

impl ElementOfImpl_u32 {
    #[inline]
    pub unsafe fn ValidateCorpusValue(ret: *mut Status, this: *const Self, corpus_value: ElementOfImplCorpusType) {
        if corpus_value < vector_u32::size(&raw const (*this).values_) {
            OkStatus(ret);
            return;
        }
        InvalidArgumentError(
            ret,
            string_view { __data_: c"Invalid ElementOf() value".as_ptr(), __size_: 25 },
            SourceLocation::current(
                rt::zeroed!(SourceLocation_PrivateTag),
                114,
                c"../../third_party/fuzztest/src/fuzztest/internal/domains/element_of_impl.h".as_ptr(),
            ),
        );
    }
}

impl ElementOfImpl_DefaultExportKind {
    #[inline]
    pub unsafe fn ValidateCorpusValue(ret: *mut Status, this: *const Self, corpus_value: ElementOfImplCorpusType) {
        if corpus_value < vector_DefaultExportKind::size(&raw const (*this).values_) {
            OkStatus(ret);
            return;
        }
        InvalidArgumentError(
            ret,
            string_view { __data_: c"Invalid ElementOf() value".as_ptr(), __size_: 25 },
            SourceLocation::current(
                rt::zeroed!(SourceLocation_PrivateTag),
                114,
                c"../../third_party/fuzztest/src/fuzztest/internal/domains/element_of_impl.h".as_ptr(),
            ),
        );
    }
}

impl ElementOfImpl_DriverActionKind {
    #[inline]
    pub unsafe fn ValidateCorpusValue(ret: *mut Status, this: *const Self, corpus_value: ElementOfImplCorpusType) {
        if corpus_value < vector_DriverActionKind::size(&raw const (*this).values_) {
            OkStatus(ret);
            return;
        }
        InvalidArgumentError(
            ret,
            string_view { __data_: c"Invalid ElementOf() value".as_ptr(), __size_: 25 },
            SourceLocation::current(
                rt::zeroed!(SourceLocation_PrivateTag),
                114,
                c"../../third_party/fuzztest/src/fuzztest/internal/domains/element_of_impl.h".as_ptr(),
            ),
        );
    }
}

impl ElementOfImpl_EdgeKind {
    #[inline]
    pub unsafe fn ValidateCorpusValue(ret: *mut Status, this: *const Self, corpus_value: ElementOfImplCorpusType) {
        if corpus_value < vector_EdgeKind::size(&raw const (*this).values_) {
            OkStatus(ret);
            return;
        }
        InvalidArgumentError(
            ret,
            string_view { __data_: c"Invalid ElementOf() value".as_ptr(), __size_: 25 },
            SourceLocation::current(
                rt::zeroed!(SourceLocation_PrivateTag),
                114,
                c"../../third_party/fuzztest/src/fuzztest/internal/domains/element_of_impl.h".as_ptr(),
            ),
        );
    }
}

impl ElementOfImpl_OpKind {
    #[inline]
    pub unsafe fn ValidateCorpusValue(ret: *mut Status, this: *const Self, corpus_value: ElementOfImplCorpusType) {
        if corpus_value < vector_OpKind::size(&raw const (*this).values_) {
            OkStatus(ret);
            return;
        }
        InvalidArgumentError(
            ret,
            string_view { __data_: c"Invalid ElementOf() value".as_ptr(), __size_: 25 },
            SourceLocation::current(
                rt::zeroed!(SourceLocation_PrivateTag),
                114,
                c"../../third_party/fuzztest/src/fuzztest/internal/domains/element_of_impl.h".as_ptr(),
            ),
        );
    }
}

impl ElementOfImpl_SyntheticModuleKind {
    #[inline]
    pub unsafe fn ValidateCorpusValue(ret: *mut Status, this: *const Self, corpus_value: ElementOfImplCorpusType) {
        if corpus_value < vector_SyntheticModuleKind::size(&raw const (*this).values_) {
            OkStatus(ret);
            return;
        }
        InvalidArgumentError(
            ret,
            string_view { __data_: c"Invalid ElementOf() value".as_ptr(), __size_: 25 },
            SourceLocation::current(
                rt::zeroed!(SourceLocation_PrivateTag),
                114,
                c"../../third_party/fuzztest/src/fuzztest/internal/domains/element_of_impl.h".as_ptr(),
            ),
        );
    }
}

impl ElementOfImpl_ThenSettleKind {
    #[inline]
    pub unsafe fn ValidateCorpusValue(ret: *mut Status, this: *const Self, corpus_value: ElementOfImplCorpusType) {
        if corpus_value < vector_ThenSettleKind::size(&raw const (*this).values_) {
            OkStatus(ret);
            return;
        }
        InvalidArgumentError(
            ret,
            string_view { __data_: c"Invalid ElementOf() value".as_ptr(), __size_: 25 },
            SourceLocation::current(
                rt::zeroed!(SourceLocation_PrivateTag),
                114,
                c"../../third_party/fuzztest/src/fuzztest/internal/domains/element_of_impl.h".as_ptr(),
            ),
        );
    }
}

impl ElementOfImpl_WrapperKind {
    #[inline]
    pub unsafe fn ValidateCorpusValue(ret: *mut Status, this: *const Self, corpus_value: ElementOfImplCorpusType) {
        if corpus_value < vector_WrapperKind::size(&raw const (*this).values_) {
            OkStatus(ret);
            return;
        }
        InvalidArgumentError(
            ret,
            string_view { __data_: c"Invalid ElementOf() value".as_ptr(), __size_: 25 },
            SourceLocation::current(
                rt::zeroed!(SourceLocation_PrivateTag),
                114,
                c"../../third_party/fuzztest/src/fuzztest/internal/domains/element_of_impl.h".as_ptr(),
            ),
        );
    }
}

impl ElementOfImpl_SharedFlag {
    #[inline]
    pub unsafe fn ValidateCorpusValue(ret: *mut Status, this: *const Self, corpus_value: ElementOfImplCorpusType) {
        if corpus_value < vector_SharedFlag::size(&raw const (*this).values_) {
            OkStatus(ret);
            return;
        }
        InvalidArgumentError(
            ret,
            string_view { __data_: c"Invalid ElementOf() value".as_ptr(), __size_: 25 },
            SourceLocation::current(
                rt::zeroed!(SourceLocation_PrivateTag),
                114,
                c"../../third_party/fuzztest/src/fuzztest/internal/domains/element_of_impl.h".as_ptr(),
            ),
        );
    }
}

impl ElementOfImpl_FuzzExtMulPairwiseTree {
    #[inline]
    pub unsafe fn ValidateCorpusValue(ret: *mut Status, this: *const Self, corpus_value: ElementOfImplCorpusType) {
        if corpus_value < vector_FuzzExtMulPairwiseTree::size(&raw const (*this).values_) {
            OkStatus(ret);
            return;
        }
        InvalidArgumentError(
            ret,
            string_view { __data_: c"Invalid ElementOf() value".as_ptr(), __size_: 25 },
            SourceLocation::current(
                rt::zeroed!(SourceLocation_PrivateTag),
                114,
                c"../../third_party/fuzztest/src/fuzztest/internal/domains/element_of_impl.h".as_ptr(),
            ),
        );
    }
}

impl ElementOfImpl_GenericKind {
    #[inline]
    pub unsafe fn ValidateCorpusValue(ret: *mut Status, this: *const Self, corpus_value: ElementOfImplCorpusType) {
        if corpus_value < vector_GenericKind::size(&raw const (*this).values_) {
            OkStatus(ret);
            return;
        }
        InvalidArgumentError(
            ret,
            string_view { __data_: c"Invalid ElementOf() value".as_ptr(), __size_: 25 },
            SourceLocation::current(
                rt::zeroed!(SourceLocation_PrivateTag),
                114,
                c"../../third_party/fuzztest/src/fuzztest/internal/domains/element_of_impl.h".as_ptr(),
            ),
        );
    }
}

impl ElementOfImpl_Nullability {
    #[inline]
    pub unsafe fn ValidateCorpusValue(ret: *mut Status, this: *const Self, corpus_value: ElementOfImplCorpusType) {
        if corpus_value < vector_Nullability::size(&raw const (*this).values_) {
            OkStatus(ret);
            return;
        }
        InvalidArgumentError(
            ret,
            string_view { __data_: c"Invalid ElementOf() value".as_ptr(), __size_: 25 },
            SourceLocation::current(
                rt::zeroed!(SourceLocation_PrivateTag),
                114,
                c"../../third_party/fuzztest/src/fuzztest/internal/domains/element_of_impl.h".as_ptr(),
            ),
        );
    }
}

impl ElementOfImpl_ValueType {
    #[inline]
    pub unsafe fn ValidateCorpusValue(ret: *mut Status, this: *const Self, corpus_value: ElementOfImplCorpusType) {
        if corpus_value < vector_ValueType::size(&raw const (*this).values_) {
            OkStatus(ret);
            return;
        }
        InvalidArgumentError(
            ret,
            string_view { __data_: c"Invalid ElementOf() value".as_ptr(), __size_: 25 },
            SourceLocation::current(
                rt::zeroed!(SourceLocation_PrivateTag),
                114,
                c"../../third_party/fuzztest/src/fuzztest/internal/domains/element_of_impl.h".as_ptr(),
            ),
        );
    }
}

impl ElementOfImpl_WasmOpcode {
    #[inline]
    pub unsafe fn ValidateCorpusValue(ret: *mut Status, this: *const Self, corpus_value: ElementOfImplCorpusType) {
        if corpus_value < vector_WasmOpcode::size(&raw const (*this).values_) {
            OkStatus(ret);
            return;
        }
        InvalidArgumentError(
            ret,
            string_view { __data_: c"Invalid ElementOf() value".as_ptr(), __size_: 25 },
            SourceLocation::current(
                rt::zeroed!(SourceLocation_PrivateTag),
                114,
                c"../../third_party/fuzztest/src/fuzztest/internal/domains/element_of_impl.h".as_ptr(),
            ),
        );
    }
}
