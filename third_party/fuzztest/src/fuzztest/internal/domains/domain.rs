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
// From third_party/fuzztest/src/fuzztest/internal/domains/domain.h

use crate::lib::json::value::Value;
use crate::lib::string_view::string_view;
use crate::lib::third_party::abseil_cpp::absl::random::bit_gen_ref::BitGenRef;
use crate::lib::third_party::abseil_cpp::absl::strings::str_format::FormatRawSink;
use crate::src::common::simd128::Simd128;
use crate::src::copies::base::flags::Flags;
use crate::src::copies::lib::__vector::vector::{__Cr_vector_u16_afb8d, vector_u8};
use crate::src::utils::boxed_float::Float32;
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_514d_e514d, __Cr_unique_ptr_9782_d9782, __Cr_unique_ptr_a4bc_da4bc, make_unique_080f,
    make_unique_0ee4_AggregateOfImpl_fd18_ref, make_unique_21eb, make_unique_22ea, make_unique_28fe, make_unique_2fd0,
    make_unique_3101, make_unique_3413, make_unique_506c_AggregateOfImpl_0700_ref, make_unique_5111, make_unique_5e80,
    make_unique_5f9d, make_unique_6859, make_unique_6a93, make_unique_6db3, make_unique_6dd8,
    make_unique_6eff_FilterImpl_Flags_ref, make_unique_722c, make_unique_752d,
    make_unique_752d_AggregateOfImpl_85b5_ref, make_unique_783a, make_unique_7c95, make_unique_7dae, make_unique_80d4,
    make_unique_83d4, make_unique_8a73, make_unique_a87e, make_unique_aedd, make_unique_bd36,
    make_unique_c927_AggregateOfImpl_ef16_ref, make_unique_d1b4, make_unique_d2c7, make_unique_dc90, make_unique_de4b,
    make_unique_ed1f, make_unique_f220, make_unique_fbd4_AggregateOfImpl_tuple_string_0_cf4a_ref, unique_ptr_01d6,
    unique_ptr_1713, unique_ptr_180b, unique_ptr_2046, unique_ptr_33cd, unique_ptr_40e9, unique_ptr_426e,
    unique_ptr_453f, unique_ptr_9035, unique_ptr_9cbd, unique_ptr_TypedDomainConcept_Flags,
    unique_ptr_TypedDomainConcept_Float32, unique_ptr_TypedDomainConcept_FuzzBinopOp,
    unique_ptr_TypedDomainConcept_Module, unique_ptr_TypedDomainConcept_Simd128, unique_ptr_TypedDomainConcept_Value,
    unique_ptr_TypedDomainConcept_tuple_i32, unique_ptr_TypedDomainConcept_tuple_string,
    unique_ptr_TypedDomainConcept_vector_u16, unique_ptr_TypedDomainConcept_vector_u8, unique_ptr_UntypedDomainConcept,
    unique_ptr_b094, unique_ptr_b572, unique_ptr_c4ab, unique_ptr_d506, unique_ptr_fed5,
};
use crate::test_::unittests::copies::lib::__optional::optional::optional_CopyableAny;
use crate::test_::unittests::copies::lib::__vector::vector::vector_FuzzBinopOp;
use crate::test_::unittests::copies::lib::third_party::abseil_cpp::absl::functional::function_ref::absl_FunctionRef_fn_60d35;
use crate::test_::unittests::copies::lib::tuple::{
    tuple_WasmOpcode_25df, tuple_WasmOpcode_7741, tuple_WasmOpcode_Float32, tuple_WasmOpcode_Float32_Float32,
    tuple_i32_i32_vector_u8_bool,
};
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::status::statusor::StatusOr_CopyableAny;
use crate::test_::unittests::wasm::simd_cross_compiler_determinism_fuzztest::{FuzzBinopOp, FuzzExtMulPairwiseTree};
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::Module;
use crate::third_party::abseil_cpp::absl::status::status::Status;
use crate::third_party::fuzztest::src::fuzztest::domain_core::{
    DomainBuilder_IndirectDomain_Value, DomainBuilder_OwningDomain_Value,
};
use crate::third_party::fuzztest::src::fuzztest::internal::any::{CopyableAny, MoveOnlyAny};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    AggregateOfImpl_0512, AggregateOfImpl_0700, AggregateOfImpl_0be6, AggregateOfImpl_0eec, AggregateOfImpl_501d,
    AggregateOfImpl_6a30, AggregateOfImpl_85b5, AggregateOfImpl_860a, AggregateOfImpl_Module_1_7774,
    AggregateOfImpl_a0e1, AggregateOfImpl_a415, AggregateOfImpl_aa58, AggregateOfImpl_c116, AggregateOfImpl_daa3,
    AggregateOfImpl_ef16, AggregateOfImpl_fd18, AggregateOfImpl_fdc7, AggregateOfImpl_tuple_i32_0_InRangeImpl_i32,
    AggregateOfImpl_tuple_string_0_4be0, AggregateOfImpl_tuple_string_0_cf4a,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl::SequenceContainerOfImpl_a678;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_base::{
    DomainBase_04c2, DomainBase_052d, DomainBase_0ac7, DomainBase_0b2a, DomainBase_10e0, DomainBase_1879,
    DomainBase_2360, DomainBase_2799, DomainBase_2914, DomainBase_29c2, DomainBase_35d0, DomainBase_37e8,
    DomainBase_4325, DomainBase_4868, DomainBase_49a0, DomainBase_4eac, DomainBase_57a8, DomainBase_58c0,
    DomainBase_5c71, DomainBase_5e44, DomainBase_7be0, DomainBase_7ff8, DomainBase_8c57, DomainBase_8d27,
    DomainBase_FilterImpl_Flags_f0f9, DomainBase_adc5, DomainBase_af1a, DomainBase_b87e, DomainBase_bd3e,
    DomainBase_d061, DomainBase_d879, DomainBase_dc40, DomainBase_e16f, DomainBase_e3a6, DomainBase_e618,
    DomainBase_f3e1, domain_implementor_DomainBase_0147_00147,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_type_erasure::{
    DomainModel_007d, DomainModel_0928, DomainModel_1ac2, DomainModel_2911, DomainModel_2a94, DomainModel_5309,
    DomainModel_547c, DomainModel_6ad8, DomainModel_6d25, DomainModel_79cf, DomainModel_7a6b, DomainModel_97a3,
    DomainModel_a950, DomainModel_ac3f, DomainModel_b4c2, DomainModel_cf5f, DomainModel_d200, DomainModel_dca2,
    DomainModel_f34f, DomainModel_f683, DomainModel_fb84, TypedDomainConcept_245a, TypedDomainConcept_3c71,
    TypedDomainConcept_65c9, TypedDomainConcept_9cc5, TypedDomainConcept_Flags, TypedDomainConcept_Flags_vtable,
    TypedDomainConcept_Float32, TypedDomainConcept_FuzzBinopOp, TypedDomainConcept_FuzzExtMulPairwiseTree,
    TypedDomainConcept_FuzzExtMulPairwiseTree_vtable, TypedDomainConcept_Module, TypedDomainConcept_Simd128,
    TypedDomainConcept_Value, TypedDomainConcept_Value_vtable, TypedDomainConcept_d2f3,
    TypedDomainConcept_tuple_ModuleGraphSpec, TypedDomainConcept_tuple_WasmOpcode_Float32,
    TypedDomainConcept_tuple_WasmOpcode_Float32_Float32, TypedDomainConcept_tuple_i32,
    TypedDomainConcept_tuple_i32_i32_vector_u8, TypedDomainConcept_tuple_i32_i32_vector_u8_bool,
    TypedDomainConcept_tuple_set_i32_set_i32, TypedDomainConcept_tuple_string,
    TypedDomainConcept_tuple_string_Flags_vector_u16, TypedDomainConcept_tuple_string_Flags_vector_u8,
    TypedDomainConcept_tuple_string_string, TypedDomainConcept_tuple_string_vtable,
    TypedDomainConcept_tuple_vector_Module, TypedDomainConcept_tuple_vector_i32_i32,
    TypedDomainConcept_vector_FuzzBinopOp, TypedDomainConcept_vector_FuzzBinopOp_vtable, TypedDomainConcept_vector_u16,
    TypedDomainConcept_vector_u16_vtable, TypedDomainConcept_vector_u8, TypedDomainConcept_vector_u8_vtable,
    UntypedDomainConcept, UntypedDomainConcept_vtable,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImpl_Value;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::filter_impl::FilterImpl_Flags;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::map_impl::{
    MapImpl_Lambda_1679, MapImpl_Lambda_8872, MapImpl_Lambda_ArbitraryImpl_bool, MapImpl_Lambda_ArbitraryImpl_f64,
    MapImpl_Lambda_ArbitraryImpl_string, ReversibleMapImpl_Lambda_Lambda_6b8c,
    ReversibleMapImpl_Lambda_Lambda_ArbitraryImpl_u32,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::mutation_metadata::MutationMetadata;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::one_of_impl::{
    OneOfImpl_2674, OneOfImpl_9a48, OneOfImpl_9f26, OneOfImpl_Domain_Value_48b3, OneOfImpl_Domain_Value_566e,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::traversal_context::{
    InitTraversalContext_Domain_Flags, InitTraversalContext_Domain_Float32, InitTraversalContext_Domain_FuzzBinopOp,
    InitTraversalContext_Domain_FuzzExtMulPairwiseTree, InitTraversalContext_Domain_Module,
    InitTraversalContext_Domain_Simd128, InitTraversalContext_Domain_Value,
    InitTraversalContext_Domain_vector_FuzzBinopOp, InitTraversalContext_Domain_vector_u16,
    InitTraversalContext_Domain_vector_u8, InitTraversalContext_UntypedDomainConcept,
};
use crate::third_party::fuzztest::src::fuzztest::internal::printer::PrintMode;
use crate::third_party::fuzztest::src::fuzztest::internal::serialization::IRObject;
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::TablesOfRecentCompares;

// Generic printer used by `Domain<T>` and `UntypedDomain` that delegates
// printing to the actual printers through `UntypedDomainConcept`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenericPrinter {
    pub domain: *const UntypedDomainConcept,
}

impl GenericPrinter {
    #[inline]
    pub unsafe fn PrintCorpusValue(this: *const Self, val: *const CopyableAny, out: FormatRawSink, mode: PrintMode) {
        ((**((*this).domain as *const *const UntypedDomainConcept_vtable)).UntypedPrintCorpusValue)(
            (*this).domain,
            val,
            out,
            mode,
        );
    }

    #[inline]
    pub unsafe fn PrintFormattedAggregateValue(
        this: *const Self,
        val: *const CopyableAny,
        out: FormatRawSink,
        mode: PrintMode,
        prefix: string_view,
        suffix: string_view,
        element_formatter: absl_FunctionRef_fn_60d35,
    ) {
        ((**((*this).domain as *const *const UntypedDomainConcept_vtable)).UntypedPrintFormattedAggregateValue)(
            (*this).domain,
            val,
            out,
            mode,
            prefix,
            suffix,
            element_formatter,
        );
    }
}

// `Domain<T>` is the type-erased domain interface.
//
// It can be constructed from any object derived from `DomainBase` that
// implements the domain methods for the value type `T`. A Domain object is not
// thread-safe. It's the domain object owner's responsibility to make sure the
// domain object is not accessed concurrently by multiple threads.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Domain_Value {
    // The wrapped inner domain.
    pub inner_: unique_ptr_TypedDomainConcept_Value,
}

impl rt::Destroy for Domain_Value {
    #[inline(always)]
    unsafe fn destroy(this: *mut Domain_Value) { Domain_Value::dtor(this) }
}

impl Domain_Value {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_TypedDomainConcept_Value::dtor(&raw mut (*this).inner_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Domain_tuple_i32_i32_vector_u8_bool {
    // The wrapped inner domain.
    pub inner_: __Cr_unique_ptr_a4bc_da4bc,
}

impl rt::Destroy for Domain_tuple_i32_i32_vector_u8_bool {
    #[inline(always)]
    unsafe fn destroy(this: *mut Domain_tuple_i32_i32_vector_u8_bool) {
        Domain_tuple_i32_i32_vector_u8_bool::dtor(this)
    }
}

impl Domain_tuple_i32_i32_vector_u8_bool {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_unique_ptr_a4bc_da4bc::dtor(&raw mut (*this).inner_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Domain_tuple_i32_i32_vector_u8 {
    // The wrapped inner domain.
    pub inner_: unique_ptr_c4ab,
}

impl rt::Destroy for Domain_tuple_i32_i32_vector_u8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut Domain_tuple_i32_i32_vector_u8) { Domain_tuple_i32_i32_vector_u8::dtor(this) }
}

impl Domain_tuple_i32_i32_vector_u8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_c4ab::dtor(&raw mut (*this).inner_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Domain_tuple_i32 {
    // The wrapped inner domain.
    pub inner_: unique_ptr_TypedDomainConcept_tuple_i32,
}

impl rt::Destroy for Domain_tuple_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut Domain_tuple_i32) { Domain_tuple_i32::dtor(this) }
}

impl Domain_tuple_i32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_TypedDomainConcept_tuple_i32::dtor(&raw mut (*this).inner_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Domain_7d8e {
    // The wrapped inner domain.
    pub inner_: unique_ptr_01d6,
}

impl rt::Destroy for Domain_7d8e {
    #[inline(always)]
    unsafe fn destroy(this: *mut Domain_7d8e) { Domain_7d8e::dtor(this) }
}

impl Domain_7d8e {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_01d6::dtor(&raw mut (*this).inner_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Domain_tuple_set_i32_set_i32 {
    // The wrapped inner domain.
    pub inner_: unique_ptr_b572,
}

impl rt::Destroy for Domain_tuple_set_i32_set_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut Domain_tuple_set_i32_set_i32) { Domain_tuple_set_i32_set_i32::dtor(this) }
}

impl Domain_tuple_set_i32_set_i32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_b572::dtor(&raw mut (*this).inner_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Domain_tuple_string_string {
    // The wrapped inner domain.
    pub inner_: unique_ptr_1713,
}

impl rt::Destroy for Domain_tuple_string_string {
    #[inline(always)]
    unsafe fn destroy(this: *mut Domain_tuple_string_string) { Domain_tuple_string_string::dtor(this) }
}

impl Domain_tuple_string_string {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_1713::dtor(&raw mut (*this).inner_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Domain_tuple_string_Flags_vector_u8 {
    // The wrapped inner domain.
    pub inner_: __Cr_unique_ptr_514d_e514d,
}

impl rt::Destroy for Domain_tuple_string_Flags_vector_u8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut Domain_tuple_string_Flags_vector_u8) {
        Domain_tuple_string_Flags_vector_u8::dtor(this)
    }
}

impl Domain_tuple_string_Flags_vector_u8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_unique_ptr_514d_e514d::dtor(&raw mut (*this).inner_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Domain_tuple_string_Flags_vector_u16 {
    // The wrapped inner domain.
    pub inner_: unique_ptr_426e,
}

impl rt::Destroy for Domain_tuple_string_Flags_vector_u16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut Domain_tuple_string_Flags_vector_u16) {
        Domain_tuple_string_Flags_vector_u16::dtor(this)
    }
}

impl Domain_tuple_string_Flags_vector_u16 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_426e::dtor(&raw mut (*this).inner_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Domain_tuple_string {
    // The wrapped inner domain.
    pub inner_: unique_ptr_TypedDomainConcept_tuple_string,
}

impl rt::Destroy for Domain_tuple_string {
    #[inline(always)]
    unsafe fn destroy(this: *mut Domain_tuple_string) { Domain_tuple_string::dtor(this) }
}

impl Domain_tuple_string {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_TypedDomainConcept_tuple_string::dtor(&raw mut (*this).inner_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Domain_tuple_vector_i32_i32 {
    // The wrapped inner domain.
    pub inner_: unique_ptr_2046,
}

impl rt::Destroy for Domain_tuple_vector_i32_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut Domain_tuple_vector_i32_i32) { Domain_tuple_vector_i32_i32::dtor(this) }
}

impl Domain_tuple_vector_i32_i32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_2046::dtor(&raw mut (*this).inner_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Domain_tuple_vector_Module {
    // The wrapped inner domain.
    pub inner_: unique_ptr_33cd,
}

impl rt::Destroy for Domain_tuple_vector_Module {
    #[inline(always)]
    unsafe fn destroy(this: *mut Domain_tuple_vector_Module) { Domain_tuple_vector_Module::dtor(this) }
}

impl Domain_tuple_vector_Module {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_33cd::dtor(&raw mut (*this).inner_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Domain_tuple_ModuleGraphSpec {
    // The wrapped inner domain.
    pub inner_: unique_ptr_453f,
}

impl rt::Destroy for Domain_tuple_ModuleGraphSpec {
    #[inline(always)]
    unsafe fn destroy(this: *mut Domain_tuple_ModuleGraphSpec) { Domain_tuple_ModuleGraphSpec::dtor(this) }
}

impl Domain_tuple_ModuleGraphSpec {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_453f::dtor(&raw mut (*this).inner_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Domain_e303 {
    // The wrapped inner domain.
    pub inner_: unique_ptr_40e9,
}

impl rt::Destroy for Domain_e303 {
    #[inline(always)]
    unsafe fn destroy(this: *mut Domain_e303) { Domain_e303::dtor(this) }
}

impl Domain_e303 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_40e9::dtor(&raw mut (*this).inner_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Domain_tuple_WasmOpcode_Float32_Float32 {
    // The wrapped inner domain.
    pub inner_: unique_ptr_9cbd,
}

impl rt::Destroy for Domain_tuple_WasmOpcode_Float32_Float32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut Domain_tuple_WasmOpcode_Float32_Float32) {
        Domain_tuple_WasmOpcode_Float32_Float32::dtor(this)
    }
}

impl Domain_tuple_WasmOpcode_Float32_Float32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_9cbd::dtor(&raw mut (*this).inner_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Domain_tuple_WasmOpcode_Float32 {
    // The wrapped inner domain.
    pub inner_: __Cr_unique_ptr_9782_d9782,
}

impl rt::Destroy for Domain_tuple_WasmOpcode_Float32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut Domain_tuple_WasmOpcode_Float32) { Domain_tuple_WasmOpcode_Float32::dtor(this) }
}

impl Domain_tuple_WasmOpcode_Float32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_unique_ptr_9782_d9782::dtor(&raw mut (*this).inner_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Domain_5b9d {
    // The wrapped inner domain.
    pub inner_: unique_ptr_9035,
}

impl rt::Destroy for Domain_5b9d {
    #[inline(always)]
    unsafe fn destroy(this: *mut Domain_5b9d) { Domain_5b9d::dtor(this) }
}

impl Domain_5b9d {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_9035::dtor(&raw mut (*this).inner_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Domain_e5c6 {
    // The wrapped inner domain.
    pub inner_: unique_ptr_fed5,
}

impl rt::Destroy for Domain_e5c6 {
    #[inline(always)]
    unsafe fn destroy(this: *mut Domain_e5c6) { Domain_e5c6::dtor(this) }
}

impl Domain_e5c6 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_fed5::dtor(&raw mut (*this).inner_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Domain_38bd {
    // The wrapped inner domain.
    pub inner_: unique_ptr_d506,
}

impl rt::Destroy for Domain_38bd {
    #[inline(always)]
    unsafe fn destroy(this: *mut Domain_38bd) { Domain_38bd::dtor(this) }
}

impl Domain_38bd {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_d506::dtor(&raw mut (*this).inner_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Domain_vector_u8 {
    // The wrapped inner domain.
    pub inner_: unique_ptr_TypedDomainConcept_vector_u8,
}

impl rt::Destroy for Domain_vector_u8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut Domain_vector_u8) { Domain_vector_u8::dtor(this) }
}

impl Domain_vector_u8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_TypedDomainConcept_vector_u8::dtor(&raw mut (*this).inner_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Domain_vector_u16 {
    // The wrapped inner domain.
    pub inner_: unique_ptr_TypedDomainConcept_vector_u16,
}

impl rt::Destroy for Domain_vector_u16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut Domain_vector_u16) { Domain_vector_u16::dtor(this) }
}

impl Domain_vector_u16 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_TypedDomainConcept_vector_u16::dtor(&raw mut (*this).inner_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Domain_vector_FuzzBinopOp {
    // The wrapped inner domain.
    pub inner_: unique_ptr_b094,
}

impl rt::Destroy for Domain_vector_FuzzBinopOp {
    #[inline(always)]
    unsafe fn destroy(this: *mut Domain_vector_FuzzBinopOp) { Domain_vector_FuzzBinopOp::dtor(this) }
}

impl Domain_vector_FuzzBinopOp {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_b094::dtor(&raw mut (*this).inner_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Domain_Flags {
    // The wrapped inner domain.
    pub inner_: unique_ptr_TypedDomainConcept_Flags,
}

impl rt::Destroy for Domain_Flags {
    #[inline(always)]
    unsafe fn destroy(this: *mut Domain_Flags) { Domain_Flags::dtor(this) }
}

impl Domain_Flags {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_TypedDomainConcept_Flags::dtor(&raw mut (*this).inner_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Domain_Float32 {
    // The wrapped inner domain.
    pub inner_: unique_ptr_TypedDomainConcept_Float32,
}

impl rt::Destroy for Domain_Float32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut Domain_Float32) { Domain_Float32::dtor(this) }
}

impl Domain_Float32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_TypedDomainConcept_Float32::dtor(&raw mut (*this).inner_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Domain_Simd128 {
    // The wrapped inner domain.
    pub inner_: unique_ptr_TypedDomainConcept_Simd128,
}

impl rt::Destroy for Domain_Simd128 {
    #[inline(always)]
    unsafe fn destroy(this: *mut Domain_Simd128) { Domain_Simd128::dtor(this) }
}

impl Domain_Simd128 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_TypedDomainConcept_Simd128::dtor(&raw mut (*this).inner_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Domain_FuzzBinopOp {
    // The wrapped inner domain.
    pub inner_: unique_ptr_TypedDomainConcept_FuzzBinopOp,
}

impl rt::Destroy for Domain_FuzzBinopOp {
    #[inline(always)]
    unsafe fn destroy(this: *mut Domain_FuzzBinopOp) { Domain_FuzzBinopOp::dtor(this) }
}

impl Domain_FuzzBinopOp {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_TypedDomainConcept_FuzzBinopOp::dtor(&raw mut (*this).inner_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Domain_FuzzExtMulPairwiseTree {
    // The wrapped inner domain.
    pub inner_: unique_ptr_180b,
}

impl rt::Destroy for Domain_FuzzExtMulPairwiseTree {
    #[inline(always)]
    unsafe fn destroy(this: *mut Domain_FuzzExtMulPairwiseTree) { Domain_FuzzExtMulPairwiseTree::dtor(this) }
}

impl Domain_FuzzExtMulPairwiseTree {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_180b::dtor(&raw mut (*this).inner_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Domain_Module {
    // The wrapped inner domain.
    pub inner_: unique_ptr_TypedDomainConcept_Module,
}

impl rt::Destroy for Domain_Module {
    #[inline(always)]
    unsafe fn destroy(this: *mut Domain_Module) { Domain_Module::dtor(this) }
}

impl Domain_Module {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_TypedDomainConcept_Module::dtor(&raw mut (*this).inner_); }
}

impl Domain_Value {
    #[inline]
    pub unsafe fn new_IndirectDomain_Value_CopyableAny(inner: *mut DomainBase_5c71) -> Self {
        Self {
            inner_: {
                unique_ptr_TypedDomainConcept_Value::new_001b(
                    &mut rt::scoped(make_unique_6859(inner as *mut DomainBuilder_IndirectDomain_Value)).0,
                )
            },
        }
    }

    #[inline]
    pub unsafe fn new_OwningDomain_Value_CopyableAny(inner: *mut DomainBase_57a8) -> Self {
        Self {
            inner_: {
                unique_ptr_TypedDomainConcept_Value::new_91db(
                    &mut rt::scoped(make_unique_3413(inner as *mut DomainBuilder_OwningDomain_Value)).0,
                )
            },
        }
    }

    #[inline]
    pub unsafe fn new_fe8e(inner: *mut DomainBase_d061) -> Self {
        Self {
            inner_: {
                unique_ptr_TypedDomainConcept_Value::new_17aa(
                    &mut rt::scoped(make_unique_28fe(inner as *mut ElementOfImpl_Value)).0,
                )
            },
        }
    }

    #[inline]
    pub unsafe fn new_b506(inner: *mut DomainBase_2914) -> Self {
        Self {
            inner_: {
                unique_ptr_TypedDomainConcept_Value::new_65c8(
                    &mut rt::scoped(make_unique_6dd8(inner as *mut MapImpl_Lambda_ArbitraryImpl_bool)).0,
                )
            },
        }
    }

    #[inline]
    pub unsafe fn new_d6ff(inner: *mut DomainBase_0b2a) -> Self {
        Self {
            inner_: {
                unique_ptr_TypedDomainConcept_Value::new_39ce(
                    &mut rt::scoped(make_unique_a87e(inner as *mut MapImpl_Lambda_ArbitraryImpl_f64)).0,
                )
            },
        }
    }

    #[inline]
    pub unsafe fn new_3e66(inner: *mut DomainBase_1879) -> Self {
        Self {
            inner_: {
                unique_ptr_TypedDomainConcept_Value::new_97cc(
                    &mut rt::scoped(make_unique_722c(inner as *mut MapImpl_Lambda_ArbitraryImpl_string)).0,
                )
            },
        }
    }

    #[inline]
    pub unsafe fn new_ca83(inner: *mut DomainBase_5e44) -> Self {
        Self {
            inner_: {
                unique_ptr_TypedDomainConcept_Value::new_c2b3(
                    &mut rt::scoped(make_unique_f220(inner as *mut OneOfImpl_Domain_Value_566e)).0,
                )
            },
        }
    }

    #[inline]
    pub unsafe fn new_b4bf(inner: *mut DomainBase_bd3e) -> Self {
        Self {
            inner_: {
                unique_ptr_TypedDomainConcept_Value::new_05ef(
                    &mut rt::scoped(make_unique_22ea(inner as *mut OneOfImpl_Domain_Value_48b3)).0,
                )
            },
        }
    }
}

impl Domain_tuple_i32_i32_vector_u8_bool {
    #[inline]
    pub unsafe fn new_b7cd(inner: *mut DomainBase_dc40) -> Self {
        Self {
            inner_: {
                __Cr_unique_ptr_a4bc_da4bc::new_1758(
                    &mut rt::scoped(make_unique_080f(inner as *mut AggregateOfImpl_a415)).0,
                )
            },
        }
    }
}

impl Domain_tuple_i32_i32_vector_u8 {
    #[inline]
    pub unsafe fn new_ffe3(inner: *mut DomainBase_2360) -> Self {
        Self {
            inner_: {
                unique_ptr_c4ab::new_c423(&mut rt::scoped(make_unique_dc90(inner as *mut AggregateOfImpl_daa3)).0)
            },
        }
    }
}

impl Domain_tuple_i32 {
    #[inline]
    pub unsafe fn new_29c5(inner: *mut DomainBase_7ff8) -> Self {
        Self {
            inner_: {
                unique_ptr_TypedDomainConcept_tuple_i32::new_0fb3(
                    &mut rt::scoped(make_unique_d2c7(inner as *mut AggregateOfImpl_tuple_i32_0_InRangeImpl_i32)).0,
                )
            },
        }
    }
}

impl Domain_7d8e {
    #[inline]
    pub unsafe fn new_2671(inner: *mut DomainBase_29c2) -> Self {
        Self {
            inner_: {
                unique_ptr_01d6::new_7e4f(&mut rt::scoped(make_unique_783a(inner as *mut AggregateOfImpl_0eec)).0)
            },
        }
    }
}

impl Domain_tuple_set_i32_set_i32 {
    #[inline]
    pub unsafe fn new_cd39(inner: *mut DomainBase_04c2) -> Self {
        Self {
            inner_: {
                unique_ptr_b572::new_6303(
                    &mut rt::scoped(make_unique_506c_AggregateOfImpl_0700_ref(inner as *mut AggregateOfImpl_0700)).0,
                )
            },
        }
    }
}

impl Domain_tuple_string_string {
    #[inline]
    pub unsafe fn new_e596(inner: *mut DomainBase_49a0) -> Self {
        Self {
            inner_: {
                unique_ptr_1713::new_ae3d(
                    &mut rt::scoped(make_unique_c927_AggregateOfImpl_ef16_ref(inner as *mut AggregateOfImpl_ef16)).0,
                )
            },
        }
    }
}

impl Domain_tuple_string_Flags_vector_u8 {
    #[inline]
    pub unsafe fn new_56a7(inner: *mut DomainBase_e618) -> Self {
        Self {
            inner_: {
                __Cr_unique_ptr_514d_e514d::new_2f06(
                    &mut rt::scoped(make_unique_0ee4_AggregateOfImpl_fd18_ref(inner as *mut AggregateOfImpl_fd18)).0,
                )
            },
        }
    }
}

impl Domain_tuple_string_Flags_vector_u16 {
    #[inline]
    pub unsafe fn new_42dc(inner: *mut DomainBase_2799) -> Self {
        Self {
            inner_: {
                unique_ptr_426e::new_b29e(&mut rt::scoped(make_unique_5e80(inner as *mut AggregateOfImpl_6a30)).0)
            },
        }
    }
}

impl Domain_tuple_string {
    #[inline]
    pub unsafe fn new_a3ca(inner: *mut DomainBase_7be0) -> Self {
        Self {
            inner_: {
                unique_ptr_TypedDomainConcept_tuple_string::new_2ba9(
                    &mut rt::scoped(make_unique_fbd4_AggregateOfImpl_tuple_string_0_cf4a_ref(
                        inner as *mut AggregateOfImpl_tuple_string_0_cf4a,
                    ))
                    .0,
                )
            },
        }
    }

    #[inline]
    pub unsafe fn new_095a(inner: *mut DomainBase_0ac7) -> Self {
        Self {
            inner_: {
                unique_ptr_TypedDomainConcept_tuple_string::new_b175(
                    &mut rt::scoped(make_unique_5f9d(inner as *mut AggregateOfImpl_tuple_string_0_4be0)).0,
                )
            },
        }
    }
}

impl Domain_tuple_vector_i32_i32 {
    #[inline]
    pub unsafe fn new_ffb7(inner: *mut DomainBase_052d) -> Self {
        Self {
            inner_: {
                unique_ptr_2046::new_977e(
                    &mut rt::scoped(make_unique_752d_AggregateOfImpl_85b5_ref(inner as *mut AggregateOfImpl_85b5)).0,
                )
            },
        }
    }
}

impl Domain_tuple_vector_Module {
    #[inline]
    pub unsafe fn new_e3bf(inner: *mut DomainBase_58c0) -> Self {
        Self {
            inner_: {
                unique_ptr_33cd::new_4df8(&mut rt::scoped(make_unique_aedd(inner as *mut AggregateOfImpl_0512)).0)
            },
        }
    }
}

impl Domain_tuple_ModuleGraphSpec {
    #[inline]
    pub unsafe fn new_b4b2(inner: *mut DomainBase_adc5) -> Self {
        Self {
            inner_: {
                unique_ptr_453f::new_99f4(&mut rt::scoped(make_unique_7c95(inner as *mut AggregateOfImpl_c116)).0)
            },
        }
    }
}

impl Domain_e303 {
    #[inline]
    pub unsafe fn new_d2a5(inner: *mut DomainBase_f3e1) -> Self {
        Self {
            inner_: {
                unique_ptr_40e9::new_3356(&mut rt::scoped(make_unique_3101(inner as *mut AggregateOfImpl_a0e1)).0)
            },
        }
    }
}

impl Domain_tuple_WasmOpcode_Float32_Float32 {
    #[inline]
    pub unsafe fn new_b791(inner: *mut DomainBase_4868) -> Self {
        Self {
            inner_: {
                unique_ptr_9cbd::new_9f6e(&mut rt::scoped(make_unique_bd36(inner as *mut AggregateOfImpl_fdc7)).0)
            },
        }
    }
}

impl Domain_tuple_WasmOpcode_Float32 {
    #[inline]
    pub unsafe fn new_bf92(inner: *mut DomainBase_10e0) -> Self {
        Self {
            inner_: {
                __Cr_unique_ptr_9782_d9782::new_65f8(
                    &mut rt::scoped(make_unique_80d4(inner as *mut AggregateOfImpl_501d)).0,
                )
            },
        }
    }
}

impl Domain_5b9d {
    #[inline]
    pub unsafe fn new_bff4(inner: *mut DomainBase_af1a) -> Self {
        Self {
            inner_: {
                unique_ptr_9035::new_d12a(&mut rt::scoped(make_unique_7dae(inner as *mut AggregateOfImpl_860a)).0)
            },
        }
    }
}

impl Domain_e5c6 {
    #[inline]
    pub unsafe fn new_f1f8(inner: *mut DomainBase_b87e) -> Self {
        Self {
            inner_: {
                unique_ptr_fed5::new_4441(&mut rt::scoped(make_unique_ed1f(inner as *mut AggregateOfImpl_aa58)).0)
            },
        }
    }
}

impl Domain_38bd {
    #[inline]
    pub unsafe fn new_25a6(inner: *mut DomainBase_d879) -> Self {
        Self {
            inner_: {
                unique_ptr_d506::new_b309(&mut rt::scoped(make_unique_2fd0(inner as *mut AggregateOfImpl_0be6)).0)
            },
        }
    }
}

impl Domain_vector_u8 {
    #[inline]
    pub unsafe fn new_9040(inner: *mut DomainBase_35d0) -> Self {
        Self {
            inner_: {
                unique_ptr_TypedDomainConcept_vector_u8::new_25c0(
                    &mut rt::scoped(make_unique_752d(inner as *mut OneOfImpl_9a48)).0,
                )
            },
        }
    }
}

impl Domain_vector_u16 {
    #[inline]
    pub unsafe fn new_3461(inner: *mut DomainBase_e16f) -> Self {
        Self {
            inner_: {
                unique_ptr_TypedDomainConcept_vector_u16::new_dad3(
                    &mut rt::scoped(make_unique_21eb(inner as *mut OneOfImpl_2674)).0,
                )
            },
        }
    }
}

impl Domain_vector_FuzzBinopOp {
    #[inline]
    pub unsafe fn new_6f0a(inner: *mut domain_implementor_DomainBase_0147_00147) -> Self {
        Self {
            inner_: {
                unique_ptr_b094::new_8a2d(
                    &mut rt::scoped(make_unique_d1b4(inner as *mut SequenceContainerOfImpl_a678)).0,
                )
            },
        }
    }
}

impl Domain_Flags {
    #[inline]
    pub unsafe fn new_FilterImpl_Flags_CopyableAny(inner: *mut DomainBase_FilterImpl_Flags_f0f9) -> Self {
        Self {
            inner_: {
                unique_ptr_TypedDomainConcept_Flags::new_4ba6(
                    &mut rt::scoped(make_unique_6eff_FilterImpl_Flags_ref(inner as *mut FilterImpl_Flags)).0,
                )
            },
        }
    }

    #[inline]
    pub unsafe fn new_5caa(inner: *mut DomainBase_8c57) -> Self {
        Self {
            inner_: {
                unique_ptr_TypedDomainConcept_Flags::new_76b9(
                    &mut rt::scoped(make_unique_de4b(inner as *mut MapImpl_Lambda_1679)).0,
                )
            },
        }
    }
}

impl Domain_Float32 {
    #[inline]
    pub unsafe fn new_5867(inner: *mut DomainBase_4eac) -> Self {
        Self {
            inner_: {
                unique_ptr_TypedDomainConcept_Float32::new_fefe(
                    &mut rt::scoped(make_unique_8a73(inner as *mut ReversibleMapImpl_Lambda_Lambda_ArbitraryImpl_u32))
                        .0,
                )
            },
        }
    }
}

impl Domain_Simd128 {
    #[inline]
    pub unsafe fn new_5181(inner: *mut DomainBase_4325) -> Self {
        Self {
            inner_: {
                unique_ptr_TypedDomainConcept_Simd128::new_0891(
                    &mut rt::scoped(make_unique_6db3(inner as *mut ReversibleMapImpl_Lambda_Lambda_6b8c)).0,
                )
            },
        }
    }
}

impl Domain_FuzzBinopOp {
    #[inline]
    pub unsafe fn new_bcce(inner: *mut DomainBase_8d27) -> Self {
        Self {
            inner_: {
                unique_ptr_TypedDomainConcept_FuzzBinopOp::new_9def(
                    &mut rt::scoped(make_unique_83d4(inner as *mut MapImpl_Lambda_8872)).0,
                )
            },
        }
    }
}

impl Domain_FuzzExtMulPairwiseTree {
    #[inline]
    pub unsafe fn new_1d47(inner: *mut DomainBase_37e8) -> Self {
        Self {
            inner_: { unique_ptr_180b::new_be31(&mut rt::scoped(make_unique_5111(inner as *mut OneOfImpl_9f26)).0) },
        }
    }
}

impl Domain_Module {
    #[inline]
    pub unsafe fn new_9012(inner: *mut DomainBase_e3a6) -> Self {
        Self {
            inner_: {
                unique_ptr_TypedDomainConcept_Module::new_a990(
                    &mut rt::scoped(make_unique_6a93(inner as *mut AggregateOfImpl_Module_1_7774)).0,
                )
            },
        }
    }
}

impl Domain_Value {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, other: *const Self) {
        (*this).inner_ = unique_ptr_TypedDomainConcept_Value::new_656f();
        Self::op_assign(this, other);
    }
}

impl Domain_tuple_i32_i32_vector_u8_bool {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, other: *const Self) {
        (*this).inner_ = __Cr_unique_ptr_a4bc_da4bc::new_f82b();
        Self::op_assign(this, other);
    }
}

impl Domain_tuple_i32_i32_vector_u8 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, other: *const Self) {
        (*this).inner_ = unique_ptr_c4ab::new_966a();
        Self::op_assign(this, other);
    }
}

impl Domain_tuple_i32 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, other: *const Self) {
        (*this).inner_ = unique_ptr_TypedDomainConcept_tuple_i32::new_9aa5();
        Self::op_assign(this, other);
    }
}

impl Domain_7d8e {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, other: *const Self) {
        (*this).inner_ = unique_ptr_01d6::new_1e11();
        Self::op_assign(this, other);
    }
}

impl Domain_tuple_set_i32_set_i32 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, other: *const Self) {
        (*this).inner_ = unique_ptr_b572::new_70f1();
        Self::op_assign(this, other);
    }
}

impl Domain_tuple_string_string {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, other: *const Self) {
        (*this).inner_ = unique_ptr_1713::new_d126();
        Self::op_assign(this, other);
    }
}

impl Domain_tuple_string_Flags_vector_u8 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, other: *const Self) {
        (*this).inner_ = __Cr_unique_ptr_514d_e514d::new_eb87();
        Self::op_assign(this, other);
    }
}

impl Domain_tuple_string_Flags_vector_u16 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, other: *const Self) {
        (*this).inner_ = unique_ptr_426e::new_86a9();
        Self::op_assign(this, other);
    }
}

impl Domain_tuple_string {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, other: *const Self) {
        (*this).inner_ = unique_ptr_TypedDomainConcept_tuple_string::new_009a();
        Self::op_assign(this, other);
    }
}

impl Domain_tuple_vector_i32_i32 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, other: *const Self) {
        (*this).inner_ = unique_ptr_2046::new_5aa3();
        Self::op_assign(this, other);
    }
}

impl Domain_tuple_vector_Module {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, other: *const Self) {
        (*this).inner_ = unique_ptr_33cd::new_d621();
        Self::op_assign(this, other);
    }
}

impl Domain_tuple_ModuleGraphSpec {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, other: *const Self) {
        (*this).inner_ = unique_ptr_453f::new_e3a2();
        Self::op_assign(this, other);
    }
}

impl Domain_e303 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, other: *const Self) {
        (*this).inner_ = unique_ptr_40e9::new_96d3();
        Self::op_assign(this, other);
    }
}

impl Domain_tuple_WasmOpcode_Float32_Float32 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, other: *const Self) {
        (*this).inner_ = unique_ptr_9cbd::new_2015();
        Self::op_assign(this, other);
    }
}

impl Domain_tuple_WasmOpcode_Float32 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, other: *const Self) {
        (*this).inner_ = __Cr_unique_ptr_9782_d9782::new_cec4();
        Self::op_assign(this, other);
    }
}

impl Domain_5b9d {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, other: *const Self) {
        (*this).inner_ = unique_ptr_9035::new_a645();
        Self::op_assign(this, other);
    }
}

impl Domain_e5c6 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, other: *const Self) {
        (*this).inner_ = unique_ptr_fed5::new_323f();
        Self::op_assign(this, other);
    }
}

impl Domain_38bd {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, other: *const Self) {
        (*this).inner_ = unique_ptr_d506::new_a8fb();
        Self::op_assign(this, other);
    }
}

impl Domain_vector_u8 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, other: *const Self) {
        (*this).inner_ = unique_ptr_TypedDomainConcept_vector_u8::new_38c6();
        Self::op_assign(this, other);
    }
}

impl Domain_vector_u16 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, other: *const Self) {
        (*this).inner_ = unique_ptr_TypedDomainConcept_vector_u16::new_379b();
        Self::op_assign(this, other);
    }
}

impl Domain_vector_FuzzBinopOp {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, other: *const Self) {
        (*this).inner_ = unique_ptr_b094::new_0f35();
        Self::op_assign(this, other);
    }
}

impl Domain_Flags {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, other: *const Self) {
        (*this).inner_ = unique_ptr_TypedDomainConcept_Flags::new_644f();
        Self::op_assign(this, other);
    }
}

impl Domain_Float32 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, other: *const Self) {
        (*this).inner_ = unique_ptr_TypedDomainConcept_Float32::new_38cc();
        Self::op_assign(this, other);
    }
}

impl Domain_Simd128 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, other: *const Self) {
        (*this).inner_ = unique_ptr_TypedDomainConcept_Simd128::new_f8f9();
        Self::op_assign(this, other);
    }
}

impl Domain_FuzzBinopOp {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, other: *const Self) {
        (*this).inner_ = unique_ptr_TypedDomainConcept_FuzzBinopOp::new_49a3();
        Self::op_assign(this, other);
    }
}

impl Domain_FuzzExtMulPairwiseTree {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, other: *const Self) {
        (*this).inner_ = unique_ptr_180b::new_9671();
        Self::op_assign(this, other);
    }
}

impl Domain_Module {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, other: *const Self) {
        (*this).inner_ = unique_ptr_TypedDomainConcept_Module::new_3d15();
        Self::op_assign(this, other);
    }
}

impl Domain_Value {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: *const Self) -> *mut Self {
        let this_1 = (*other).inner_.op_arrow() as *const TypedDomainConcept_Value;
        unique_ptr_TypedDomainConcept_Value::op_assign(
            &raw mut (*this).inner_,
            &mut rt::scoped(((**(this_1 as *const *const TypedDomainConcept_Value_vtable)).TypedClone)(this_1)).0,
        );
        this
    }
}

impl Domain_tuple_i32_i32_vector_u8_bool {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: *const Self) -> *mut Self {
        let this_1 = (*other).inner_.op_arrow() as *const TypedDomainConcept_tuple_i32_i32_vector_u8_bool;
        __Cr_unique_ptr_a4bc_da4bc::op_assign(
            &raw mut (*this).inner_,
            &mut rt::scoped(DomainModel_cf5f::TypedClone(this_1 as *const DomainModel_cf5f)).0,
        );
        this
    }
}

impl Domain_tuple_i32_i32_vector_u8 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: *const Self) -> *mut Self {
        let this_1 = (*other).inner_.op_arrow() as *const TypedDomainConcept_tuple_i32_i32_vector_u8;
        unique_ptr_c4ab::op_assign(
            &raw mut (*this).inner_,
            &mut rt::scoped(DomainModel_dca2::TypedClone(this_1 as *const DomainModel_dca2)).0,
        );
        this
    }
}

impl Domain_tuple_i32 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: *const Self) -> *mut Self {
        let this_1 = (*other).inner_.op_arrow() as *const TypedDomainConcept_tuple_i32;
        unique_ptr_TypedDomainConcept_tuple_i32::op_assign(
            &raw mut (*this).inner_,
            &mut rt::scoped(DomainModel_f683::TypedClone(this_1 as *const DomainModel_f683)).0,
        );
        this
    }
}

impl Domain_7d8e {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: *const Self) -> *mut Self {
        let this_1 = (*other).inner_.op_arrow() as *const TypedDomainConcept_245a;
        unique_ptr_01d6::op_assign(
            &raw mut (*this).inner_,
            &mut rt::scoped(DomainModel_d200::TypedClone(this_1 as *const DomainModel_d200)).0,
        );
        this
    }
}

impl Domain_tuple_set_i32_set_i32 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: *const Self) -> *mut Self {
        let this_1 = (*other).inner_.op_arrow() as *const TypedDomainConcept_tuple_set_i32_set_i32;
        unique_ptr_b572::op_assign(
            &raw mut (*this).inner_,
            &mut rt::scoped(DomainModel_1ac2::TypedClone(this_1 as *const DomainModel_1ac2)).0,
        );
        this
    }
}

impl Domain_tuple_string_string {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: *const Self) -> *mut Self {
        let this_1 = (*other).inner_.op_arrow() as *const TypedDomainConcept_tuple_string_string;
        unique_ptr_1713::op_assign(
            &raw mut (*this).inner_,
            &mut rt::scoped(DomainModel_2a94::TypedClone(this_1 as *const DomainModel_2a94)).0,
        );
        this
    }
}

impl Domain_tuple_string_Flags_vector_u8 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: *const Self) -> *mut Self {
        let this_1 = (*other).inner_.op_arrow() as *const TypedDomainConcept_tuple_string_Flags_vector_u8;
        __Cr_unique_ptr_514d_e514d::op_assign(
            &raw mut (*this).inner_,
            &mut rt::scoped(DomainModel_7a6b::TypedClone(this_1 as *const DomainModel_7a6b)).0,
        );
        this
    }
}

impl Domain_tuple_string_Flags_vector_u16 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: *const Self) -> *mut Self {
        let this_1 = (*other).inner_.op_arrow() as *const TypedDomainConcept_tuple_string_Flags_vector_u16;
        unique_ptr_426e::op_assign(
            &raw mut (*this).inner_,
            &mut rt::scoped(DomainModel_5309::TypedClone(this_1 as *const DomainModel_5309)).0,
        );
        this
    }
}

impl Domain_tuple_string {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: *const Self) -> *mut Self {
        let this_1 = (*other).inner_.op_arrow() as *const TypedDomainConcept_tuple_string;
        unique_ptr_TypedDomainConcept_tuple_string::op_assign(
            &raw mut (*this).inner_,
            &mut rt::scoped(((**(this_1 as *const *const TypedDomainConcept_tuple_string_vtable)).TypedClone)(this_1))
                .0,
        );
        this
    }
}

impl Domain_tuple_vector_i32_i32 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: *const Self) -> *mut Self {
        let this_1 = (*other).inner_.op_arrow() as *const TypedDomainConcept_tuple_vector_i32_i32;
        unique_ptr_2046::op_assign(
            &raw mut (*this).inner_,
            &mut rt::scoped(DomainModel_b4c2::TypedClone(this_1 as *const DomainModel_b4c2)).0,
        );
        this
    }
}

impl Domain_tuple_vector_Module {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: *const Self) -> *mut Self {
        let this_1 = (*other).inner_.op_arrow() as *const TypedDomainConcept_tuple_vector_Module;
        unique_ptr_33cd::op_assign(
            &raw mut (*this).inner_,
            &mut rt::scoped(DomainModel_6ad8::TypedClone(this_1 as *const DomainModel_6ad8)).0,
        );
        this
    }
}

impl Domain_tuple_ModuleGraphSpec {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: *const Self) -> *mut Self {
        let this_1 = (*other).inner_.op_arrow() as *const TypedDomainConcept_tuple_ModuleGraphSpec;
        unique_ptr_453f::op_assign(
            &raw mut (*this).inner_,
            &mut rt::scoped(DomainModel_007d::TypedClone(this_1 as *const DomainModel_007d)).0,
        );
        this
    }
}

impl Domain_e303 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: *const Self) -> *mut Self {
        let this_1 = (*other).inner_.op_arrow() as *const TypedDomainConcept_3c71;
        unique_ptr_40e9::op_assign(
            &raw mut (*this).inner_,
            &mut rt::scoped(DomainModel_0928::TypedClone(this_1 as *const DomainModel_0928)).0,
        );
        this
    }
}

impl Domain_tuple_WasmOpcode_Float32_Float32 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: *const Self) -> *mut Self {
        let this_1 = (*other).inner_.op_arrow() as *const TypedDomainConcept_tuple_WasmOpcode_Float32_Float32;
        unique_ptr_9cbd::op_assign(
            &raw mut (*this).inner_,
            &mut rt::scoped(DomainModel_79cf::TypedClone(this_1 as *const DomainModel_79cf)).0,
        );
        this
    }
}

impl Domain_tuple_WasmOpcode_Float32 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: *const Self) -> *mut Self {
        let this_1 = (*other).inner_.op_arrow() as *const TypedDomainConcept_tuple_WasmOpcode_Float32;
        __Cr_unique_ptr_9782_d9782::op_assign(
            &raw mut (*this).inner_,
            &mut rt::scoped(DomainModel_97a3::TypedClone(this_1 as *const DomainModel_97a3)).0,
        );
        this
    }
}

impl Domain_5b9d {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: *const Self) -> *mut Self {
        let this_1 = (*other).inner_.op_arrow() as *const TypedDomainConcept_65c9;
        unique_ptr_9035::op_assign(
            &raw mut (*this).inner_,
            &mut rt::scoped(DomainModel_2911::TypedClone(this_1 as *const DomainModel_2911)).0,
        );
        this
    }
}

impl Domain_e5c6 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: *const Self) -> *mut Self {
        let this_1 = (*other).inner_.op_arrow() as *const TypedDomainConcept_9cc5;
        unique_ptr_fed5::op_assign(
            &raw mut (*this).inner_,
            &mut rt::scoped(DomainModel_a950::TypedClone(this_1 as *const DomainModel_a950)).0,
        );
        this
    }
}

impl Domain_38bd {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: *const Self) -> *mut Self {
        let this_1 = (*other).inner_.op_arrow() as *const TypedDomainConcept_d2f3;
        unique_ptr_d506::op_assign(
            &raw mut (*this).inner_,
            &mut rt::scoped(DomainModel_fb84::TypedClone(this_1 as *const DomainModel_fb84)).0,
        );
        this
    }
}

impl Domain_vector_u8 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: *const Self) -> *mut Self {
        let this_1 = (*other).inner_.op_arrow() as *const TypedDomainConcept_vector_u8;
        unique_ptr_TypedDomainConcept_vector_u8::op_assign(
            &raw mut (*this).inner_,
            &mut rt::scoped(((**(this_1 as *const *const TypedDomainConcept_vector_u8_vtable)).TypedClone)(this_1)).0,
        );
        this
    }
}

impl Domain_vector_u16 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: *const Self) -> *mut Self {
        let this_1 = (*other).inner_.op_arrow() as *const TypedDomainConcept_vector_u16;
        unique_ptr_TypedDomainConcept_vector_u16::op_assign(
            &raw mut (*this).inner_,
            &mut rt::scoped(((**(this_1 as *const *const TypedDomainConcept_vector_u16_vtable)).TypedClone)(this_1)).0,
        );
        this
    }
}

impl Domain_vector_FuzzBinopOp {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: *const Self) -> *mut Self {
        let this_1 = (*other).inner_.op_arrow() as *const TypedDomainConcept_vector_FuzzBinopOp;
        unique_ptr_b094::op_assign(
            &raw mut (*this).inner_,
            &mut rt::scoped(((**(this_1 as *const *const TypedDomainConcept_vector_FuzzBinopOp_vtable)).TypedClone)(
                this_1,
            ))
            .0,
        );
        this
    }
}

impl Domain_Flags {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: *const Self) -> *mut Self {
        let this_1 = (*other).inner_.op_arrow() as *const TypedDomainConcept_Flags;
        unique_ptr_TypedDomainConcept_Flags::op_assign(
            &raw mut (*this).inner_,
            &mut rt::scoped(((**(this_1 as *const *const TypedDomainConcept_Flags_vtable)).TypedClone)(this_1)).0,
        );
        this
    }
}

impl Domain_Float32 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: *const Self) -> *mut Self {
        let this_1 = (*other).inner_.op_arrow() as *const TypedDomainConcept_Float32;
        unique_ptr_TypedDomainConcept_Float32::op_assign(
            &raw mut (*this).inner_,
            &mut rt::scoped(DomainModel_547c::TypedClone(this_1 as *const DomainModel_547c)).0,
        );
        this
    }
}

impl Domain_Simd128 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: *const Self) -> *mut Self {
        let this_1 = (*other).inner_.op_arrow() as *const TypedDomainConcept_Simd128;
        unique_ptr_TypedDomainConcept_Simd128::op_assign(
            &raw mut (*this).inner_,
            &mut rt::scoped(DomainModel_f34f::TypedClone(this_1 as *const DomainModel_f34f)).0,
        );
        this
    }
}

impl Domain_FuzzBinopOp {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: *const Self) -> *mut Self {
        let this_1 = (*other).inner_.op_arrow() as *const TypedDomainConcept_FuzzBinopOp;
        unique_ptr_TypedDomainConcept_FuzzBinopOp::op_assign(
            &raw mut (*this).inner_,
            &mut rt::scoped(DomainModel_ac3f::TypedClone(this_1 as *const DomainModel_ac3f)).0,
        );
        this
    }
}

impl Domain_FuzzExtMulPairwiseTree {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: *const Self) -> *mut Self {
        let this_1 = (*other).inner_.op_arrow() as *const TypedDomainConcept_FuzzExtMulPairwiseTree;
        unique_ptr_180b::op_assign(
            &raw mut (*this).inner_,
            &mut rt::scoped(
                ((**(this_1 as *const *const TypedDomainConcept_FuzzExtMulPairwiseTree_vtable)).TypedClone)(this_1)
            )
            .0,
        );
        this
    }
}

impl Domain_Module {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: *const Self) -> *mut Self {
        let this_1 = (*other).inner_.op_arrow() as *const TypedDomainConcept_Module;
        unique_ptr_TypedDomainConcept_Module::op_assign(
            &raw mut (*this).inner_,
            &mut rt::scoped(DomainModel_6d25::TypedClone(this_1 as *const DomainModel_6d25)).0,
        );
        this
    }
}

impl Domain_Value {
    // `Init()` generates a random value of `corpus_type`.
    //
    // Used to create initial values for fuzzing.The generated value can often be
    // a "special value" (e.g., 0, MAX_INT, NaN, infinity, empty vector, etc.).
    // For basic, fixed-size data types (e.g., `optional<int>`), `Init()` might
    // give any value. For variable-size data types (e.g., containers, linked
    // lists, trees, etc.), `Init()` typically returns a smaller-sized value.
    // Larger-sized values however can be created through calls to `Mutate()`.
    //
    // ENSURES: That `Init()` is non-deterministic, i.e., it doesn't always return
    // the same value. This is because `Mutate()` often relies on `Init()` giving
    // different values (e.g., when growing a `std::set<T>` and adding new `T`
    // values).
    #[inline]
    pub unsafe fn Init(ret: *mut CopyableAny, this: *mut Self, prng: BitGenRef) {
        let this_1 = (*this).inner_.op_arrow() as *mut UntypedDomainConcept;
        ((**(this_1 as *const *const UntypedDomainConcept_vtable)).UntypedInit)(ret, this_1, prng);
    }
}

impl Domain_vector_u8 {
    #[inline]
    pub unsafe fn Init(ret: *mut CopyableAny, this: *mut Self, prng: BitGenRef) {
        let this_1 = (*this).inner_.op_arrow() as *mut UntypedDomainConcept;
        ((**(this_1 as *const *const UntypedDomainConcept_vtable)).UntypedInit)(ret, this_1, prng);
    }
}

impl Domain_vector_u16 {
    #[inline]
    pub unsafe fn Init(ret: *mut CopyableAny, this: *mut Self, prng: BitGenRef) {
        let this_1 = (*this).inner_.op_arrow() as *mut UntypedDomainConcept;
        ((**(this_1 as *const *const UntypedDomainConcept_vtable)).UntypedInit)(ret, this_1, prng);
    }
}

impl Domain_vector_FuzzBinopOp {
    #[inline]
    pub unsafe fn Init(ret: *mut CopyableAny, this: *mut Self, prng: BitGenRef) {
        let this_1 = (*this).inner_.op_arrow() as *mut UntypedDomainConcept;
        ((**(this_1 as *const *const UntypedDomainConcept_vtable)).UntypedInit)(ret, this_1, prng);
    }
}

impl Domain_Flags {
    #[inline]
    pub unsafe fn Init(ret: *mut CopyableAny, this: *mut Self, prng: BitGenRef) {
        let this_1 = (*this).inner_.op_arrow() as *mut UntypedDomainConcept;
        ((**(this_1 as *const *const UntypedDomainConcept_vtable)).UntypedInit)(ret, this_1, prng);
    }
}

impl Domain_Float32 {
    #[inline]
    pub unsafe fn Init(ret: *mut CopyableAny, this: *mut Self, prng: BitGenRef) {
        let this_1 = (*this).inner_.op_arrow() as *mut UntypedDomainConcept;
        DomainModel_547c::UntypedInit(ret, this_1 as *mut DomainModel_547c, prng);
    }
}

impl Domain_Simd128 {
    #[inline]
    pub unsafe fn Init(ret: *mut CopyableAny, this: *mut Self, prng: BitGenRef) {
        let this_1 = (*this).inner_.op_arrow() as *mut UntypedDomainConcept;
        DomainModel_f34f::UntypedInit(ret, this_1 as *mut DomainModel_f34f, prng);
    }
}

impl Domain_FuzzBinopOp {
    #[inline]
    pub unsafe fn Init(ret: *mut CopyableAny, this: *mut Self, prng: BitGenRef) {
        let this_1 = (*this).inner_.op_arrow() as *mut UntypedDomainConcept;
        DomainModel_ac3f::UntypedInit(ret, this_1 as *mut DomainModel_ac3f, prng);
    }
}

impl Domain_FuzzExtMulPairwiseTree {
    #[inline]
    pub unsafe fn Init(ret: *mut CopyableAny, this: *mut Self, prng: BitGenRef) {
        let this_1 = (*this).inner_.op_arrow() as *mut UntypedDomainConcept;
        ((**(this_1 as *const *const UntypedDomainConcept_vtable)).UntypedInit)(ret, this_1, prng);
    }
}

impl Domain_Module {
    #[inline]
    pub unsafe fn Init(ret: *mut CopyableAny, this: *mut Self, prng: BitGenRef) {
        let this_1 = (*this).inner_.op_arrow() as *mut UntypedDomainConcept;
        DomainModel_6d25::UntypedInit(ret, this_1 as *mut DomainModel_6d25, prng);
    }
}

impl Domain_Value {
    #[inline]
    pub unsafe fn InitWithTraversalCtx(
        ret: *mut StatusOr_CopyableAny,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext_Domain_Value,
    ) {
        {
            rt::temp!(t_2, InitTraversalContext_UntypedDomainConcept);
            let this_1 = (*this).inner_.op_arrow() as *mut UntypedDomainConcept;
            ((**(this_1 as *const *const UntypedDomainConcept_vtable)).UntypedInitWithTraversalCtx)(
                ret,
                this_1,
                prng,
                {
                    InitTraversalContext_UntypedDomainConcept::Passthrough_Domain_Value(t_2.p(), ctx);
                    t_2.live()
                },
            );
        }
    }
}

impl Domain_vector_u8 {
    #[inline]
    pub unsafe fn InitWithTraversalCtx(
        ret: *mut StatusOr_CopyableAny,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext_Domain_vector_u8,
    ) {
        {
            rt::temp!(t_2, InitTraversalContext_UntypedDomainConcept);
            let this_1 = (*this).inner_.op_arrow() as *mut UntypedDomainConcept;
            ((**(this_1 as *const *const UntypedDomainConcept_vtable)).UntypedInitWithTraversalCtx)(
                ret,
                this_1,
                prng,
                {
                    InitTraversalContext_UntypedDomainConcept::Passthrough_Domain_vector_u8(t_2.p(), ctx);
                    t_2.live()
                },
            );
        }
    }
}

impl Domain_vector_u16 {
    #[inline]
    pub unsafe fn InitWithTraversalCtx(
        ret: *mut StatusOr_CopyableAny,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext_Domain_vector_u16,
    ) {
        {
            rt::temp!(t_2, InitTraversalContext_UntypedDomainConcept);
            let this_1 = (*this).inner_.op_arrow() as *mut UntypedDomainConcept;
            ((**(this_1 as *const *const UntypedDomainConcept_vtable)).UntypedInitWithTraversalCtx)(
                ret,
                this_1,
                prng,
                {
                    InitTraversalContext_UntypedDomainConcept::Passthrough_Domain_vector_u16(t_2.p(), ctx);
                    t_2.live()
                },
            );
        }
    }
}

impl Domain_vector_FuzzBinopOp {
    #[inline]
    pub unsafe fn InitWithTraversalCtx(
        ret: *mut StatusOr_CopyableAny,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext_Domain_vector_FuzzBinopOp,
    ) {
        {
            rt::temp!(t_2, InitTraversalContext_UntypedDomainConcept);
            let this_1 = (*this).inner_.op_arrow() as *mut UntypedDomainConcept;
            ((**(this_1 as *const *const UntypedDomainConcept_vtable)).UntypedInitWithTraversalCtx)(
                ret,
                this_1,
                prng,
                {
                    InitTraversalContext_UntypedDomainConcept::Passthrough_Domain_vector_FuzzBinopOp(t_2.p(), ctx);
                    t_2.live()
                },
            );
        }
    }
}

impl Domain_Flags {
    #[inline]
    pub unsafe fn InitWithTraversalCtx(
        ret: *mut StatusOr_CopyableAny,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext_Domain_Flags,
    ) {
        {
            rt::temp!(t_2, InitTraversalContext_UntypedDomainConcept);
            let this_1 = (*this).inner_.op_arrow() as *mut UntypedDomainConcept;
            ((**(this_1 as *const *const UntypedDomainConcept_vtable)).UntypedInitWithTraversalCtx)(
                ret,
                this_1,
                prng,
                {
                    InitTraversalContext_UntypedDomainConcept::Passthrough_Domain_Flags(t_2.p(), ctx);
                    t_2.live()
                },
            );
        }
    }
}

impl Domain_Float32 {
    #[inline]
    pub unsafe fn InitWithTraversalCtx(
        ret: *mut StatusOr_CopyableAny,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext_Domain_Float32,
    ) {
        {
            rt::temp!(t_2, InitTraversalContext_UntypedDomainConcept);
            let this_1 = (*this).inner_.op_arrow() as *mut UntypedDomainConcept;
            DomainModel_547c::UntypedInitWithTraversalCtx(ret, this_1 as *mut DomainModel_547c, prng, {
                InitTraversalContext_UntypedDomainConcept::Passthrough_Domain_Float32(t_2.p(), ctx);
                t_2.live()
            });
        }
    }
}

impl Domain_Simd128 {
    #[inline]
    pub unsafe fn InitWithTraversalCtx(
        ret: *mut StatusOr_CopyableAny,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext_Domain_Simd128,
    ) {
        {
            rt::temp!(t_2, InitTraversalContext_UntypedDomainConcept);
            let this_1 = (*this).inner_.op_arrow() as *mut UntypedDomainConcept;
            DomainModel_f34f::UntypedInitWithTraversalCtx(ret, this_1 as *mut DomainModel_f34f, prng, {
                InitTraversalContext_UntypedDomainConcept::Passthrough_Domain_Simd128(t_2.p(), ctx);
                t_2.live()
            });
        }
    }
}

impl Domain_FuzzBinopOp {
    #[inline]
    pub unsafe fn InitWithTraversalCtx(
        ret: *mut StatusOr_CopyableAny,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext_Domain_FuzzBinopOp,
    ) {
        {
            rt::temp!(t_2, InitTraversalContext_UntypedDomainConcept);
            let this_1 = (*this).inner_.op_arrow() as *mut UntypedDomainConcept;
            DomainModel_ac3f::UntypedInitWithTraversalCtx(ret, this_1 as *mut DomainModel_ac3f, prng, {
                InitTraversalContext_UntypedDomainConcept::Passthrough_Domain_FuzzBinopOp(t_2.p(), ctx);
                t_2.live()
            });
        }
    }
}

impl Domain_FuzzExtMulPairwiseTree {
    #[inline]
    pub unsafe fn InitWithTraversalCtx(
        ret: *mut StatusOr_CopyableAny,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext_Domain_FuzzExtMulPairwiseTree,
    ) {
        {
            rt::temp!(t_2, InitTraversalContext_UntypedDomainConcept);
            let this_1 = (*this).inner_.op_arrow() as *mut UntypedDomainConcept;
            ((**(this_1 as *const *const UntypedDomainConcept_vtable)).UntypedInitWithTraversalCtx)(
                ret,
                this_1,
                prng,
                {
                    InitTraversalContext_UntypedDomainConcept::Passthrough_Domain_FuzzExtMulPairwiseTree(t_2.p(), ctx);
                    t_2.live()
                },
            );
        }
    }
}

impl Domain_Module {
    #[inline]
    pub unsafe fn InitWithTraversalCtx(
        ret: *mut StatusOr_CopyableAny,
        this: *mut Self,
        prng: BitGenRef,
        ctx: *mut InitTraversalContext_Domain_Module,
    ) {
        {
            rt::temp!(t_2, InitTraversalContext_UntypedDomainConcept);
            let this_1 = (*this).inner_.op_arrow() as *mut UntypedDomainConcept;
            DomainModel_6d25::UntypedInitWithTraversalCtx(ret, this_1 as *mut DomainModel_6d25, prng, {
                InitTraversalContext_UntypedDomainConcept::Passthrough_Domain_Module(t_2.p(), ctx);
                t_2.live()
            });
        }
    }
}

impl Domain_Value {
    // Mutate() makes a relatively small modification on `val` of `corpus_type`.
    //
    // Used during coverage-guided fuzzing. When `only_shrink` is true,
    // the mutated value is always "simpler" (e.g., smaller). This is used for
    // input minimization ("shrinking").
    //
    // ENSURES: That the mutated value is not the same as the original.
    #[inline]
    pub unsafe fn Mutate(
        this: *mut Self,
        val: *mut CopyableAny,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        let this_1 = (*this).inner_.op_arrow() as *mut UntypedDomainConcept;
        ((**(this_1 as *const *const UntypedDomainConcept_vtable)).UntypedMutate)(
            this_1,
            val,
            prng,
            metadata,
            only_shrink,
        );
    }
}

impl Domain_vector_u8 {
    #[inline]
    pub unsafe fn Mutate(
        this: *mut Self,
        val: *mut CopyableAny,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        let this_1 = (*this).inner_.op_arrow() as *mut UntypedDomainConcept;
        ((**(this_1 as *const *const UntypedDomainConcept_vtable)).UntypedMutate)(
            this_1,
            val,
            prng,
            metadata,
            only_shrink,
        );
    }
}

impl Domain_vector_u16 {
    #[inline]
    pub unsafe fn Mutate(
        this: *mut Self,
        val: *mut CopyableAny,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        let this_1 = (*this).inner_.op_arrow() as *mut UntypedDomainConcept;
        ((**(this_1 as *const *const UntypedDomainConcept_vtable)).UntypedMutate)(
            this_1,
            val,
            prng,
            metadata,
            only_shrink,
        );
    }
}

impl Domain_vector_FuzzBinopOp {
    #[inline]
    pub unsafe fn Mutate(
        this: *mut Self,
        val: *mut CopyableAny,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        let this_1 = (*this).inner_.op_arrow() as *mut UntypedDomainConcept;
        ((**(this_1 as *const *const UntypedDomainConcept_vtable)).UntypedMutate)(
            this_1,
            val,
            prng,
            metadata,
            only_shrink,
        );
    }
}

impl Domain_Flags {
    #[inline]
    pub unsafe fn Mutate(
        this: *mut Self,
        val: *mut CopyableAny,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        let this_1 = (*this).inner_.op_arrow() as *mut UntypedDomainConcept;
        ((**(this_1 as *const *const UntypedDomainConcept_vtable)).UntypedMutate)(
            this_1,
            val,
            prng,
            metadata,
            only_shrink,
        );
    }
}

impl Domain_Float32 {
    #[inline]
    pub unsafe fn Mutate(
        this: *mut Self,
        val: *mut CopyableAny,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        let this_1 = (*this).inner_.op_arrow() as *mut UntypedDomainConcept;
        DomainModel_547c::UntypedMutate(this_1 as *mut DomainModel_547c, val, prng, metadata, only_shrink);
    }
}

impl Domain_Simd128 {
    #[inline]
    pub unsafe fn Mutate(
        this: *mut Self,
        val: *mut CopyableAny,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        let this_1 = (*this).inner_.op_arrow() as *mut UntypedDomainConcept;
        DomainModel_f34f::UntypedMutate(this_1 as *mut DomainModel_f34f, val, prng, metadata, only_shrink);
    }
}

impl Domain_FuzzBinopOp {
    #[inline]
    pub unsafe fn Mutate(
        this: *mut Self,
        val: *mut CopyableAny,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        let this_1 = (*this).inner_.op_arrow() as *mut UntypedDomainConcept;
        DomainModel_ac3f::UntypedMutate(this_1 as *mut DomainModel_ac3f, val, prng, metadata, only_shrink);
    }
}

impl Domain_FuzzExtMulPairwiseTree {
    #[inline]
    pub unsafe fn Mutate(
        this: *mut Self,
        val: *mut CopyableAny,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        let this_1 = (*this).inner_.op_arrow() as *mut UntypedDomainConcept;
        ((**(this_1 as *const *const UntypedDomainConcept_vtable)).UntypedMutate)(
            this_1,
            val,
            prng,
            metadata,
            only_shrink,
        );
    }
}

impl Domain_Module {
    #[inline]
    pub unsafe fn Mutate(
        this: *mut Self,
        val: *mut CopyableAny,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        let this_1 = (*this).inner_.op_arrow() as *mut UntypedDomainConcept;
        DomainModel_6d25::UntypedMutate(this_1 as *mut DomainModel_6d25, val, prng, metadata, only_shrink);
    }
}

impl Domain_Value {
    // Turns `corpus_value` into the user value.
    //
    // Used before passing the user value to the property function.
    #[inline]
    pub unsafe fn GetValue(ret: *mut Value, this: *const Self, corpus_value: *const CopyableAny) {
        let this_1 = (*this).inner_.op_arrow() as *const TypedDomainConcept_Value;
        ((**(this_1 as *const *const TypedDomainConcept_Value_vtable)).TypedGetValue)(ret, this_1, corpus_value);
    }
}

impl Domain_vector_u8 {
    #[inline]
    pub unsafe fn GetValue(ret: *mut vector_u8, this: *const Self, corpus_value: *const CopyableAny) {
        let this_1 = (*this).inner_.op_arrow() as *const TypedDomainConcept_vector_u8;
        ((**(this_1 as *const *const TypedDomainConcept_vector_u8_vtable)).TypedGetValue)(ret, this_1, corpus_value);
    }
}

impl Domain_vector_u16 {
    #[inline]
    pub unsafe fn GetValue(ret: *mut __Cr_vector_u16_afb8d, this: *const Self, corpus_value: *const CopyableAny) {
        let this_1 = (*this).inner_.op_arrow() as *const TypedDomainConcept_vector_u16;
        ((**(this_1 as *const *const TypedDomainConcept_vector_u16_vtable)).TypedGetValue)(ret, this_1, corpus_value);
    }
}

impl Domain_vector_FuzzBinopOp {
    #[inline]
    pub unsafe fn GetValue(ret: *mut vector_FuzzBinopOp, this: *const Self, corpus_value: *const CopyableAny) {
        let this_1 = (*this).inner_.op_arrow() as *const TypedDomainConcept_vector_FuzzBinopOp;
        ((**(this_1 as *const *const TypedDomainConcept_vector_FuzzBinopOp_vtable)).TypedGetValue)(
            ret,
            this_1,
            corpus_value,
        );
    }
}

impl Domain_Flags {
    #[inline]
    pub unsafe fn GetValue(this: *const Self, corpus_value: *const CopyableAny) -> Flags {
        let this_1 = (*this).inner_.op_arrow() as *const TypedDomainConcept_Flags;
        ((**(this_1 as *const *const TypedDomainConcept_Flags_vtable)).TypedGetValue)(this_1, corpus_value)
    }
}

impl Domain_Float32 {
    #[inline]
    pub unsafe fn GetValue(this: *const Self, corpus_value: *const CopyableAny) -> Float32 {
        let this_1 = (*this).inner_.op_arrow() as *const TypedDomainConcept_Float32;
        DomainModel_547c::TypedGetValue(this_1 as *const DomainModel_547c, corpus_value)
    }
}

impl Domain_Simd128 {
    #[inline]
    pub unsafe fn GetValue(this: *const Self, corpus_value: *const CopyableAny) -> Simd128 {
        let this_1 = (*this).inner_.op_arrow() as *const TypedDomainConcept_Simd128;
        DomainModel_f34f::TypedGetValue(this_1 as *const DomainModel_f34f, corpus_value)
    }
}

impl Domain_FuzzBinopOp {
    #[inline]
    pub unsafe fn GetValue(this: *const Self, corpus_value: *const CopyableAny) -> FuzzBinopOp {
        let this_1 = (*this).inner_.op_arrow() as *const TypedDomainConcept_FuzzBinopOp;
        DomainModel_ac3f::TypedGetValue(this_1 as *const DomainModel_ac3f, corpus_value)
    }
}

impl Domain_FuzzExtMulPairwiseTree {
    #[inline]
    pub unsafe fn GetValue(this: *const Self, corpus_value: *const CopyableAny) -> FuzzExtMulPairwiseTree {
        let this_1 = (*this).inner_.op_arrow() as *const TypedDomainConcept_FuzzExtMulPairwiseTree;
        ((**(this_1 as *const *const TypedDomainConcept_FuzzExtMulPairwiseTree_vtable)).TypedGetValue)(
            this_1,
            corpus_value,
        )
    }
}

impl Domain_Module {
    #[inline]
    pub unsafe fn GetValue(ret: *mut Module, this: *const Self, corpus_value: *const CopyableAny) {
        let this_1 = (*this).inner_.op_arrow() as *const TypedDomainConcept_Module;
        DomainModel_6d25::TypedGetValue(ret, this_1 as *const DomainModel_6d25, corpus_value);
    }
}

impl Domain_Value {
    // Turns `user_value` back to a corpus value **without validation**.
    //
    // This is necessary to support `WithSeeds()` for a domain: `WithSeeds()`
    // takes user values. In order to mutate the provided seeds, they need to be
    // turned into corpus values first. Some domains might not support this
    // method.
    //
    // Note that validation must be done with `ValidateCorpusValue()` after
    // calling this function.
    #[inline]
    pub unsafe fn FromValue(ret: *mut optional_CopyableAny, this: *const Self, user_value: *const Value) {
        let this_1 = (*this).inner_.op_arrow() as *const TypedDomainConcept_Value;
        ((**(this_1 as *const *const TypedDomainConcept_Value_vtable)).TypedFromValue)(ret, this_1, user_value);
    }
}

impl Domain_tuple_i32_i32_vector_u8_bool {
    #[inline]
    pub unsafe fn FromValue(
        ret: *mut optional_CopyableAny,
        this: *const Self,
        user_value: *const tuple_i32_i32_vector_u8_bool,
    ) {
        let this_1 = (*this).inner_.op_arrow() as *const TypedDomainConcept_tuple_i32_i32_vector_u8_bool;
        DomainModel_cf5f::TypedFromValue(ret, this_1 as *const DomainModel_cf5f, user_value);
    }
}

impl Domain_e303 {
    #[inline]
    pub unsafe fn FromValue(
        ret: *mut optional_CopyableAny,
        this: *const Self,
        user_value: *const tuple_WasmOpcode_7741,
    ) {
        let this_1 = (*this).inner_.op_arrow() as *const TypedDomainConcept_3c71;
        DomainModel_0928::TypedFromValue(ret, this_1 as *const DomainModel_0928, user_value);
    }
}

impl Domain_tuple_WasmOpcode_Float32_Float32 {
    #[inline]
    pub unsafe fn FromValue(
        ret: *mut optional_CopyableAny,
        this: *const Self,
        user_value: *const tuple_WasmOpcode_Float32_Float32,
    ) {
        let this_1 = (*this).inner_.op_arrow() as *const TypedDomainConcept_tuple_WasmOpcode_Float32_Float32;
        DomainModel_79cf::TypedFromValue(ret, this_1 as *const DomainModel_79cf, user_value);
    }
}

impl Domain_tuple_WasmOpcode_Float32 {
    #[inline]
    pub unsafe fn FromValue(
        ret: *mut optional_CopyableAny,
        this: *const Self,
        user_value: *const tuple_WasmOpcode_Float32,
    ) {
        let this_1 = (*this).inner_.op_arrow() as *const TypedDomainConcept_tuple_WasmOpcode_Float32;
        DomainModel_97a3::TypedFromValue(ret, this_1 as *const DomainModel_97a3, user_value);
    }
}

impl Domain_38bd {
    #[inline]
    pub unsafe fn FromValue(
        ret: *mut optional_CopyableAny,
        this: *const Self,
        user_value: *const tuple_WasmOpcode_25df,
    ) {
        let this_1 = (*this).inner_.op_arrow() as *const TypedDomainConcept_d2f3;
        DomainModel_fb84::TypedFromValue(ret, this_1 as *const DomainModel_fb84, user_value);
    }
}

impl Domain_vector_u8 {
    #[inline]
    pub unsafe fn FromValue(ret: *mut optional_CopyableAny, this: *const Self, user_value: *const vector_u8) {
        let this_1 = (*this).inner_.op_arrow() as *const TypedDomainConcept_vector_u8;
        ((**(this_1 as *const *const TypedDomainConcept_vector_u8_vtable)).TypedFromValue)(ret, this_1, user_value);
    }
}

impl Domain_vector_u16 {
    #[inline]
    pub unsafe fn FromValue(
        ret: *mut optional_CopyableAny,
        this: *const Self,
        user_value: *const __Cr_vector_u16_afb8d,
    ) {
        let this_1 = (*this).inner_.op_arrow() as *const TypedDomainConcept_vector_u16;
        ((**(this_1 as *const *const TypedDomainConcept_vector_u16_vtable)).TypedFromValue)(ret, this_1, user_value);
    }
}

impl Domain_vector_FuzzBinopOp {
    #[inline]
    pub unsafe fn FromValue(ret: *mut optional_CopyableAny, this: *const Self, user_value: *const vector_FuzzBinopOp) {
        let this_1 = (*this).inner_.op_arrow() as *const TypedDomainConcept_vector_FuzzBinopOp;
        ((**(this_1 as *const *const TypedDomainConcept_vector_FuzzBinopOp_vtable)).TypedFromValue)(
            ret, this_1, user_value,
        );
    }
}

impl Domain_Flags {
    #[inline]
    pub unsafe fn FromValue(ret: *mut optional_CopyableAny, this: *const Self, user_value: *const Flags) {
        let this_1 = (*this).inner_.op_arrow() as *const TypedDomainConcept_Flags;
        ((**(this_1 as *const *const TypedDomainConcept_Flags_vtable)).TypedFromValue)(ret, this_1, user_value);
    }
}

impl Domain_Float32 {
    #[inline]
    pub unsafe fn FromValue(ret: *mut optional_CopyableAny, this: *const Self, user_value: *const Float32) {
        let this_1 = (*this).inner_.op_arrow() as *const TypedDomainConcept_Float32;
        DomainModel_547c::TypedFromValue(ret, this_1 as *const DomainModel_547c, user_value);
    }
}

impl Domain_Simd128 {
    #[inline]
    pub unsafe fn FromValue(ret: *mut optional_CopyableAny, this: *const Self, user_value: *const Simd128) {
        let this_1 = (*this).inner_.op_arrow() as *const TypedDomainConcept_Simd128;
        DomainModel_f34f::TypedFromValue(ret, this_1 as *const DomainModel_f34f, user_value);
    }
}

impl Domain_FuzzBinopOp {
    #[inline]
    pub unsafe fn FromValue(ret: *mut optional_CopyableAny, this: *const Self, user_value: *const FuzzBinopOp) {
        let this_1 = (*this).inner_.op_arrow() as *const TypedDomainConcept_FuzzBinopOp;
        DomainModel_ac3f::TypedFromValue(ret, this_1 as *const DomainModel_ac3f, user_value);
    }
}

impl Domain_FuzzExtMulPairwiseTree {
    #[inline]
    pub unsafe fn FromValue(
        ret: *mut optional_CopyableAny,
        this: *const Self,
        user_value: *const FuzzExtMulPairwiseTree,
    ) {
        let this_1 = (*this).inner_.op_arrow() as *const TypedDomainConcept_FuzzExtMulPairwiseTree;
        ((**(this_1 as *const *const TypedDomainConcept_FuzzExtMulPairwiseTree_vtable)).TypedFromValue)(
            ret, this_1, user_value,
        );
    }
}

impl Domain_Module {
    #[inline]
    pub unsafe fn FromValue(ret: *mut optional_CopyableAny, this: *const Self, user_value: *const Module) {
        let this_1 = (*this).inner_.op_arrow() as *const TypedDomainConcept_Module;
        DomainModel_6d25::TypedFromValue(ret, this_1 as *const DomainModel_6d25, user_value);
    }
}

impl Domain_Value {
    // Turns an `IRObject` value `obj` into corpus value **without validation**.
    //
    // Validation must be done with `ValidateCorpusValue()` after parsing.
    //
    // TODO(lszekeres): Return StatusOr<corpus_type>.
    #[inline]
    pub unsafe fn ParseCorpus(ret: *mut optional_CopyableAny, this: *const Self, obj: *const IRObject) {
        let this_1 = (*this).inner_.op_arrow() as *const UntypedDomainConcept;
        ((**(this_1 as *const *const UntypedDomainConcept_vtable)).UntypedParseCorpus)(ret, this_1, obj);
    }
}

impl Domain_vector_u8 {
    #[inline]
    pub unsafe fn ParseCorpus(ret: *mut optional_CopyableAny, this: *const Self, obj: *const IRObject) {
        let this_1 = (*this).inner_.op_arrow() as *const UntypedDomainConcept;
        ((**(this_1 as *const *const UntypedDomainConcept_vtable)).UntypedParseCorpus)(ret, this_1, obj);
    }
}

impl Domain_vector_u16 {
    #[inline]
    pub unsafe fn ParseCorpus(ret: *mut optional_CopyableAny, this: *const Self, obj: *const IRObject) {
        let this_1 = (*this).inner_.op_arrow() as *const UntypedDomainConcept;
        ((**(this_1 as *const *const UntypedDomainConcept_vtable)).UntypedParseCorpus)(ret, this_1, obj);
    }
}

impl Domain_vector_FuzzBinopOp {
    #[inline]
    pub unsafe fn ParseCorpus(ret: *mut optional_CopyableAny, this: *const Self, obj: *const IRObject) {
        let this_1 = (*this).inner_.op_arrow() as *const UntypedDomainConcept;
        ((**(this_1 as *const *const UntypedDomainConcept_vtable)).UntypedParseCorpus)(ret, this_1, obj);
    }
}

impl Domain_Flags {
    #[inline]
    pub unsafe fn ParseCorpus(ret: *mut optional_CopyableAny, this: *const Self, obj: *const IRObject) {
        let this_1 = (*this).inner_.op_arrow() as *const UntypedDomainConcept;
        ((**(this_1 as *const *const UntypedDomainConcept_vtable)).UntypedParseCorpus)(ret, this_1, obj);
    }
}

impl Domain_Float32 {
    #[inline]
    pub unsafe fn ParseCorpus(ret: *mut optional_CopyableAny, this: *const Self, obj: *const IRObject) {
        let this_1 = (*this).inner_.op_arrow() as *const UntypedDomainConcept;
        DomainModel_547c::UntypedParseCorpus(ret, this_1 as *const DomainModel_547c, obj);
    }
}

impl Domain_Simd128 {
    #[inline]
    pub unsafe fn ParseCorpus(ret: *mut optional_CopyableAny, this: *const Self, obj: *const IRObject) {
        let this_1 = (*this).inner_.op_arrow() as *const UntypedDomainConcept;
        DomainModel_f34f::UntypedParseCorpus(ret, this_1 as *const DomainModel_f34f, obj);
    }
}

impl Domain_FuzzBinopOp {
    #[inline]
    pub unsafe fn ParseCorpus(ret: *mut optional_CopyableAny, this: *const Self, obj: *const IRObject) {
        let this_1 = (*this).inner_.op_arrow() as *const UntypedDomainConcept;
        DomainModel_ac3f::UntypedParseCorpus(ret, this_1 as *const DomainModel_ac3f, obj);
    }
}

impl Domain_FuzzExtMulPairwiseTree {
    #[inline]
    pub unsafe fn ParseCorpus(ret: *mut optional_CopyableAny, this: *const Self, obj: *const IRObject) {
        let this_1 = (*this).inner_.op_arrow() as *const UntypedDomainConcept;
        ((**(this_1 as *const *const UntypedDomainConcept_vtable)).UntypedParseCorpus)(ret, this_1, obj);
    }
}

impl Domain_Module {
    #[inline]
    pub unsafe fn ParseCorpus(ret: *mut optional_CopyableAny, this: *const Self, obj: *const IRObject) {
        let this_1 = (*this).inner_.op_arrow() as *const UntypedDomainConcept;
        DomainModel_6d25::UntypedParseCorpus(ret, this_1 as *const DomainModel_6d25, obj);
    }
}

impl Domain_Value {
    // Turns `corpus_value` to an `IRObject`.
    #[inline]
    pub unsafe fn SerializeCorpus(ret: *mut IRObject, this: *const Self, corpus_value: *const CopyableAny) {
        let this_1 = (*this).inner_.op_arrow() as *const UntypedDomainConcept;
        ((**(this_1 as *const *const UntypedDomainConcept_vtable)).UntypedSerializeCorpus)(ret, this_1, corpus_value);
    }
}

impl Domain_vector_u8 {
    #[inline]
    pub unsafe fn SerializeCorpus(ret: *mut IRObject, this: *const Self, corpus_value: *const CopyableAny) {
        let this_1 = (*this).inner_.op_arrow() as *const UntypedDomainConcept;
        ((**(this_1 as *const *const UntypedDomainConcept_vtable)).UntypedSerializeCorpus)(ret, this_1, corpus_value);
    }
}

impl Domain_vector_u16 {
    #[inline]
    pub unsafe fn SerializeCorpus(ret: *mut IRObject, this: *const Self, corpus_value: *const CopyableAny) {
        let this_1 = (*this).inner_.op_arrow() as *const UntypedDomainConcept;
        ((**(this_1 as *const *const UntypedDomainConcept_vtable)).UntypedSerializeCorpus)(ret, this_1, corpus_value);
    }
}

impl Domain_vector_FuzzBinopOp {
    #[inline]
    pub unsafe fn SerializeCorpus(ret: *mut IRObject, this: *const Self, corpus_value: *const CopyableAny) {
        let this_1 = (*this).inner_.op_arrow() as *const UntypedDomainConcept;
        ((**(this_1 as *const *const UntypedDomainConcept_vtable)).UntypedSerializeCorpus)(ret, this_1, corpus_value);
    }
}

impl Domain_Flags {
    #[inline]
    pub unsafe fn SerializeCorpus(ret: *mut IRObject, this: *const Self, corpus_value: *const CopyableAny) {
        let this_1 = (*this).inner_.op_arrow() as *const UntypedDomainConcept;
        ((**(this_1 as *const *const UntypedDomainConcept_vtable)).UntypedSerializeCorpus)(ret, this_1, corpus_value);
    }
}

impl Domain_Float32 {
    #[inline]
    pub unsafe fn SerializeCorpus(ret: *mut IRObject, this: *const Self, corpus_value: *const CopyableAny) {
        let this_1 = (*this).inner_.op_arrow() as *const UntypedDomainConcept;
        DomainModel_547c::UntypedSerializeCorpus(ret, this_1 as *const DomainModel_547c, corpus_value);
    }
}

impl Domain_Simd128 {
    #[inline]
    pub unsafe fn SerializeCorpus(ret: *mut IRObject, this: *const Self, corpus_value: *const CopyableAny) {
        let this_1 = (*this).inner_.op_arrow() as *const UntypedDomainConcept;
        DomainModel_f34f::UntypedSerializeCorpus(ret, this_1 as *const DomainModel_f34f, corpus_value);
    }
}

impl Domain_FuzzBinopOp {
    #[inline]
    pub unsafe fn SerializeCorpus(ret: *mut IRObject, this: *const Self, corpus_value: *const CopyableAny) {
        let this_1 = (*this).inner_.op_arrow() as *const UntypedDomainConcept;
        DomainModel_ac3f::UntypedSerializeCorpus(ret, this_1 as *const DomainModel_ac3f, corpus_value);
    }
}

impl Domain_FuzzExtMulPairwiseTree {
    #[inline]
    pub unsafe fn SerializeCorpus(ret: *mut IRObject, this: *const Self, corpus_value: *const CopyableAny) {
        let this_1 = (*this).inner_.op_arrow() as *const UntypedDomainConcept;
        ((**(this_1 as *const *const UntypedDomainConcept_vtable)).UntypedSerializeCorpus)(ret, this_1, corpus_value);
    }
}

impl Domain_Module {
    #[inline]
    pub unsafe fn SerializeCorpus(ret: *mut IRObject, this: *const Self, corpus_value: *const CopyableAny) {
        let this_1 = (*this).inner_.op_arrow() as *const UntypedDomainConcept;
        DomainModel_6d25::UntypedSerializeCorpus(ret, this_1 as *const DomainModel_6d25, corpus_value);
    }
}

impl Domain_Value {
    // Checks the validity of `corpus_value`, e.g., if it matches the domain's
    // constraints.
    //
    // After creating a corpus value, either via `ParseCorpus()` or via
    // `FromValue()`, this method should be used to determine if the corpus value
    // is valid.
    #[inline]
    pub unsafe fn ValidateCorpusValue(ret: *mut Status, this: *const Self, corpus_value: *const CopyableAny) {
        let this_1 = (*this).inner_.op_arrow() as *const UntypedDomainConcept;
        ((**(this_1 as *const *const UntypedDomainConcept_vtable)).UntypedValidateCorpusValue)(
            ret,
            this_1,
            corpus_value,
        );
    }
}

impl Domain_tuple_i32_i32_vector_u8_bool {
    #[inline]
    pub unsafe fn ValidateCorpusValue(ret: *mut Status, this: *const Self, corpus_value: *const CopyableAny) {
        let this_1 = (*this).inner_.op_arrow() as *const UntypedDomainConcept;
        DomainModel_cf5f::UntypedValidateCorpusValue(ret, this_1 as *const DomainModel_cf5f, corpus_value);
    }
}

impl Domain_e303 {
    #[inline]
    pub unsafe fn ValidateCorpusValue(ret: *mut Status, this: *const Self, corpus_value: *const CopyableAny) {
        let this_1 = (*this).inner_.op_arrow() as *const UntypedDomainConcept;
        DomainModel_0928::UntypedValidateCorpusValue(ret, this_1 as *const DomainModel_0928, corpus_value);
    }
}

impl Domain_tuple_WasmOpcode_Float32_Float32 {
    #[inline]
    pub unsafe fn ValidateCorpusValue(ret: *mut Status, this: *const Self, corpus_value: *const CopyableAny) {
        let this_1 = (*this).inner_.op_arrow() as *const UntypedDomainConcept;
        DomainModel_79cf::UntypedValidateCorpusValue(ret, this_1 as *const DomainModel_79cf, corpus_value);
    }
}

impl Domain_tuple_WasmOpcode_Float32 {
    #[inline]
    pub unsafe fn ValidateCorpusValue(ret: *mut Status, this: *const Self, corpus_value: *const CopyableAny) {
        let this_1 = (*this).inner_.op_arrow() as *const UntypedDomainConcept;
        DomainModel_97a3::UntypedValidateCorpusValue(ret, this_1 as *const DomainModel_97a3, corpus_value);
    }
}

impl Domain_38bd {
    #[inline]
    pub unsafe fn ValidateCorpusValue(ret: *mut Status, this: *const Self, corpus_value: *const CopyableAny) {
        let this_1 = (*this).inner_.op_arrow() as *const UntypedDomainConcept;
        DomainModel_fb84::UntypedValidateCorpusValue(ret, this_1 as *const DomainModel_fb84, corpus_value);
    }
}

impl Domain_vector_u8 {
    #[inline]
    pub unsafe fn ValidateCorpusValue(ret: *mut Status, this: *const Self, corpus_value: *const CopyableAny) {
        let this_1 = (*this).inner_.op_arrow() as *const UntypedDomainConcept;
        ((**(this_1 as *const *const UntypedDomainConcept_vtable)).UntypedValidateCorpusValue)(
            ret,
            this_1,
            corpus_value,
        );
    }
}

impl Domain_vector_u16 {
    #[inline]
    pub unsafe fn ValidateCorpusValue(ret: *mut Status, this: *const Self, corpus_value: *const CopyableAny) {
        let this_1 = (*this).inner_.op_arrow() as *const UntypedDomainConcept;
        ((**(this_1 as *const *const UntypedDomainConcept_vtable)).UntypedValidateCorpusValue)(
            ret,
            this_1,
            corpus_value,
        );
    }
}

impl Domain_vector_FuzzBinopOp {
    #[inline]
    pub unsafe fn ValidateCorpusValue(ret: *mut Status, this: *const Self, corpus_value: *const CopyableAny) {
        let this_1 = (*this).inner_.op_arrow() as *const UntypedDomainConcept;
        ((**(this_1 as *const *const UntypedDomainConcept_vtable)).UntypedValidateCorpusValue)(
            ret,
            this_1,
            corpus_value,
        );
    }
}

impl Domain_Flags {
    #[inline]
    pub unsafe fn ValidateCorpusValue(ret: *mut Status, this: *const Self, corpus_value: *const CopyableAny) {
        let this_1 = (*this).inner_.op_arrow() as *const UntypedDomainConcept;
        ((**(this_1 as *const *const UntypedDomainConcept_vtable)).UntypedValidateCorpusValue)(
            ret,
            this_1,
            corpus_value,
        );
    }
}

impl Domain_Float32 {
    #[inline]
    pub unsafe fn ValidateCorpusValue(ret: *mut Status, this: *const Self, corpus_value: *const CopyableAny) {
        let this_1 = (*this).inner_.op_arrow() as *const UntypedDomainConcept;
        DomainModel_547c::UntypedValidateCorpusValue(ret, this_1 as *const DomainModel_547c, corpus_value);
    }
}

impl Domain_Simd128 {
    #[inline]
    pub unsafe fn ValidateCorpusValue(ret: *mut Status, this: *const Self, corpus_value: *const CopyableAny) {
        let this_1 = (*this).inner_.op_arrow() as *const UntypedDomainConcept;
        DomainModel_f34f::UntypedValidateCorpusValue(ret, this_1 as *const DomainModel_f34f, corpus_value);
    }
}

impl Domain_FuzzBinopOp {
    #[inline]
    pub unsafe fn ValidateCorpusValue(ret: *mut Status, this: *const Self, corpus_value: *const CopyableAny) {
        let this_1 = (*this).inner_.op_arrow() as *const UntypedDomainConcept;
        DomainModel_ac3f::UntypedValidateCorpusValue(ret, this_1 as *const DomainModel_ac3f, corpus_value);
    }
}

impl Domain_FuzzExtMulPairwiseTree {
    #[inline]
    pub unsafe fn ValidateCorpusValue(ret: *mut Status, this: *const Self, corpus_value: *const CopyableAny) {
        let this_1 = (*this).inner_.op_arrow() as *const UntypedDomainConcept;
        ((**(this_1 as *const *const UntypedDomainConcept_vtable)).UntypedValidateCorpusValue)(
            ret,
            this_1,
            corpus_value,
        );
    }
}

impl Domain_Module {
    #[inline]
    pub unsafe fn ValidateCorpusValue(ret: *mut Status, this: *const Self, corpus_value: *const CopyableAny) {
        let this_1 = (*this).inner_.op_arrow() as *const UntypedDomainConcept;
        DomainModel_6d25::UntypedValidateCorpusValue(ret, this_1 as *const DomainModel_6d25, corpus_value);
    }
}

impl Domain_Value {
    // Returns the printer to be used to print values.
    #[inline]
    pub unsafe fn GetPrinter(this: *const Self) -> GenericPrinter {
        GenericPrinter {
            domain: (*this).inner_.op_deref_TypedDomainConcept_Value_ptr_0() as *const UntypedDomainConcept,
        }
    }
}

impl Domain_vector_u8 {
    #[inline]
    pub unsafe fn GetPrinter(this: *const Self) -> GenericPrinter {
        GenericPrinter { domain: (*this).inner_.op_deref_0ab6() as *const UntypedDomainConcept }
    }
}

impl Domain_vector_u16 {
    #[inline]
    pub unsafe fn GetPrinter(this: *const Self) -> GenericPrinter {
        GenericPrinter { domain: (*this).inner_.op_deref_61f7() as *const UntypedDomainConcept }
    }
}

impl Domain_vector_FuzzBinopOp {
    #[inline]
    pub unsafe fn GetPrinter(this: *const Self) -> GenericPrinter {
        GenericPrinter { domain: (*this).inner_.op_deref_1171() as *const UntypedDomainConcept }
    }
}

impl Domain_Flags {
    #[inline]
    pub unsafe fn GetPrinter(this: *const Self) -> GenericPrinter {
        GenericPrinter {
            domain: (*this).inner_.op_deref_TypedDomainConcept_Flags_ptr_0() as *const UntypedDomainConcept,
        }
    }
}

impl Domain_Float32 {
    #[inline]
    pub unsafe fn GetPrinter(this: *const Self) -> GenericPrinter {
        GenericPrinter {
            domain: (*this).inner_.op_deref_TypedDomainConcept_Float32_ptr_0() as *const UntypedDomainConcept,
        }
    }
}

impl Domain_Simd128 {
    #[inline]
    pub unsafe fn GetPrinter(this: *const Self) -> GenericPrinter {
        GenericPrinter {
            domain: (*this).inner_.op_deref_TypedDomainConcept_Simd128_ptr_0() as *const UntypedDomainConcept,
        }
    }
}

impl Domain_FuzzBinopOp {
    #[inline]
    pub unsafe fn GetPrinter(this: *const Self) -> GenericPrinter {
        GenericPrinter { domain: (*this).inner_.op_deref_f878() as *const UntypedDomainConcept }
    }
}

impl Domain_FuzzExtMulPairwiseTree {
    #[inline]
    pub unsafe fn GetPrinter(this: *const Self) -> GenericPrinter {
        GenericPrinter { domain: (*this).inner_.op_deref_5b73() as *const UntypedDomainConcept }
    }
}

impl Domain_Module {
    #[inline]
    pub unsafe fn GetPrinter(this: *const Self) -> GenericPrinter {
        GenericPrinter {
            domain: (*this).inner_.op_deref_TypedDomainConcept_Module_ptr_0() as *const UntypedDomainConcept,
        }
    }
}

impl Domain_Value {
    // Try to update the dynamic memory dictionary.
    // If it propagates to a domain that's compatible with dynamic
    // dictionary, it will try to match and save dictionary entries from
    // dynamic data collected by SanCov.
    //
    // TODO(b/303324603): Using an extension mechanism, expose this method in
    // the interface only for user value types `T` for which it makes sense.
    #[inline]
    pub unsafe fn UpdateMemoryDictionary(
        this: *mut Self,
        corpus_value: *const CopyableAny,
        cmp_tables: *const TablesOfRecentCompares,
    ) {
        let this_1 = (*this).inner_.op_arrow() as *mut UntypedDomainConcept;
        ((**(this_1 as *const *const UntypedDomainConcept_vtable)).UntypedUpdateMemoryDictionary)(
            this_1,
            corpus_value,
            cmp_tables,
        );
    }
}

impl Domain_vector_u8 {
    #[inline]
    pub unsafe fn UpdateMemoryDictionary(
        this: *mut Self,
        corpus_value: *const CopyableAny,
        cmp_tables: *const TablesOfRecentCompares,
    ) {
        let this_1 = (*this).inner_.op_arrow() as *mut UntypedDomainConcept;
        ((**(this_1 as *const *const UntypedDomainConcept_vtable)).UntypedUpdateMemoryDictionary)(
            this_1,
            corpus_value,
            cmp_tables,
        );
    }
}

impl Domain_vector_u16 {
    #[inline]
    pub unsafe fn UpdateMemoryDictionary(
        this: *mut Self,
        corpus_value: *const CopyableAny,
        cmp_tables: *const TablesOfRecentCompares,
    ) {
        let this_1 = (*this).inner_.op_arrow() as *mut UntypedDomainConcept;
        ((**(this_1 as *const *const UntypedDomainConcept_vtable)).UntypedUpdateMemoryDictionary)(
            this_1,
            corpus_value,
            cmp_tables,
        );
    }
}

impl Domain_Flags {
    #[inline]
    pub unsafe fn UpdateMemoryDictionary(
        this: *mut Self,
        corpus_value: *const CopyableAny,
        cmp_tables: *const TablesOfRecentCompares,
    ) {
        let this_1 = (*this).inner_.op_arrow() as *mut UntypedDomainConcept;
        ((**(this_1 as *const *const UntypedDomainConcept_vtable)).UntypedUpdateMemoryDictionary)(
            this_1,
            corpus_value,
            cmp_tables,
        );
    }
}

impl Domain_Float32 {
    #[inline]
    pub unsafe fn UpdateMemoryDictionary(
        this: *mut Self,
        corpus_value: *const CopyableAny,
        cmp_tables: *const TablesOfRecentCompares,
    ) {
        let this_1 = (*this).inner_.op_arrow() as *mut UntypedDomainConcept;
        DomainModel_547c::UntypedUpdateMemoryDictionary(this_1 as *mut DomainModel_547c, corpus_value, cmp_tables);
    }
}

impl Domain_Simd128 {
    #[inline]
    pub unsafe fn UpdateMemoryDictionary(
        this: *mut Self,
        corpus_value: *const CopyableAny,
        cmp_tables: *const TablesOfRecentCompares,
    ) {
        let this_1 = (*this).inner_.op_arrow() as *mut UntypedDomainConcept;
        DomainModel_f34f::UntypedUpdateMemoryDictionary(this_1 as *mut DomainModel_f34f, corpus_value, cmp_tables);
    }
}

impl Domain_FuzzExtMulPairwiseTree {
    #[inline]
    pub unsafe fn UpdateMemoryDictionary(
        this: *mut Self,
        corpus_value: *const CopyableAny,
        cmp_tables: *const TablesOfRecentCompares,
    ) {
        let this_1 = (*this).inner_.op_arrow() as *mut UntypedDomainConcept;
        ((**(this_1 as *const *const UntypedDomainConcept_vtable)).UntypedUpdateMemoryDictionary)(
            this_1,
            corpus_value,
            cmp_tables,
        );
    }
}

impl Domain_Value {
    // Return the field counts of `corpus_value` if `corpus_value` is
    // a `ProtobufDomainImpl::corpus_type`. Otherwise propagate it
    // to inner domains and returns the sum of inner results. The corpus value is
    // taken as mutable reference to allow memoization.
    //
    // TODO(b/303324603): Using an extension mechanism, expose this method in
    // the interface only for user value types `T` for which it makes sense.
    #[inline]
    pub unsafe fn CountNumberOfFields(this: *mut Self, corpus_value: *mut CopyableAny) -> usize {
        let this_1 = (*this).inner_.op_arrow() as *mut UntypedDomainConcept;
        ((**(this_1 as *const *const UntypedDomainConcept_vtable)).UntypedCountNumberOfFields)(this_1, corpus_value)
    }
}

impl Domain_FuzzBinopOp {
    #[inline]
    pub unsafe fn CountNumberOfFields(this: *mut Self, corpus_value: *mut CopyableAny) -> usize {
        let this_1 = (*this).inner_.op_arrow() as *mut UntypedDomainConcept;
        DomainModel_ac3f::UntypedCountNumberOfFields(this_1 as *mut DomainModel_ac3f, corpus_value)
    }
}

impl Domain_Module {
    #[inline]
    pub unsafe fn CountNumberOfFields(this: *mut Self, corpus_value: *mut CopyableAny) -> usize {
        let this_1 = (*this).inner_.op_arrow() as *mut UntypedDomainConcept;
        DomainModel_6d25::UntypedCountNumberOfFields(this_1 as *mut DomainModel_6d25, corpus_value)
    }
}

impl Domain_Value {
    // Mutate the selected protobuf field using `selected_field_index`.
    // Return value is the same as CountNumberOfFields.
    //
    // TODO(b/303324603): Using an extension mechanism, expose this method in
    // the interface only for user value types `T` for which it makes sense.
    #[inline]
    pub unsafe fn MutateSelectedField(
        this: *mut Self,
        corpus_value: *mut CopyableAny,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
        selected_field_index: usize,
    ) -> usize {
        let this_1 = (*this).inner_.op_arrow() as *mut UntypedDomainConcept;
        ((**(this_1 as *const *const UntypedDomainConcept_vtable)).UntypedMutateSelectedField)(
            this_1,
            corpus_value,
            prng,
            metadata,
            only_shrink,
            selected_field_index,
        )
    }
}

impl Domain_FuzzBinopOp {
    #[inline]
    pub unsafe fn MutateSelectedField(
        this: *mut Self,
        corpus_value: *mut CopyableAny,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
        selected_field_index: usize,
    ) -> usize {
        let this_1 = (*this).inner_.op_arrow() as *mut UntypedDomainConcept;
        DomainModel_ac3f::UntypedMutateSelectedField(
            this_1 as *mut DomainModel_ac3f,
            corpus_value,
            prng,
            metadata,
            only_shrink,
            selected_field_index,
        )
    }
}

impl Domain_Module {
    #[inline]
    pub unsafe fn MutateSelectedField(
        this: *mut Self,
        corpus_value: *mut CopyableAny,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
        selected_field_index: usize,
    ) -> usize {
        let this_1 = (*this).inner_.op_arrow() as *mut UntypedDomainConcept;
        DomainModel_6d25::UntypedMutateSelectedField(
            this_1 as *mut DomainModel_6d25,
            corpus_value,
            prng,
            metadata,
            only_shrink,
            selected_field_index,
        )
    }
}

// `UntypedDomain` is the version of the domain interface where the user value
// type is also type-erased. For now, this only has the minimal interface needed
// by the FuzzTest runtime.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UntypedDomain {
    // The wrapped inner domain.
    pub inner_: unique_ptr_UntypedDomainConcept,
}

impl UntypedDomain {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_UntypedDomainConcept::dtor(&raw mut (*this).inner_); }

    // Allows implicit conversion from `Domain<ValueType>` to `UntypedDomain`.
    #[inline]
    pub unsafe fn new_tuple_i32_i32_vector_u8_bool(domain: *const Domain_tuple_i32_i32_vector_u8_bool) -> Self {
        Self { inner_: TypedDomainConcept_tuple_i32_i32_vector_u8_bool::UntypedClone((*domain).inner_.op_arrow()) }
    }

    #[inline]
    pub unsafe fn new_tuple_i32_i32_vector_u8(domain: *const Domain_tuple_i32_i32_vector_u8) -> Self {
        Self { inner_: TypedDomainConcept_tuple_i32_i32_vector_u8::UntypedClone((*domain).inner_.op_arrow()) }
    }

    #[inline]
    pub unsafe fn new_tuple_i32(domain: *const Domain_tuple_i32) -> Self {
        Self { inner_: TypedDomainConcept_tuple_i32::UntypedClone((*domain).inner_.op_arrow()) }
    }

    #[inline]
    pub unsafe fn new_6dae(domain: *const Domain_7d8e) -> Self {
        Self { inner_: TypedDomainConcept_245a::UntypedClone((*domain).inner_.op_arrow()) }
    }

    #[inline]
    pub unsafe fn new_tuple_set_i32_set_i32(domain: *const Domain_tuple_set_i32_set_i32) -> Self {
        Self { inner_: TypedDomainConcept_tuple_set_i32_set_i32::UntypedClone((*domain).inner_.op_arrow()) }
    }

    #[inline]
    pub unsafe fn new_tuple_string_string(domain: *const Domain_tuple_string_string) -> Self {
        Self { inner_: TypedDomainConcept_tuple_string_string::UntypedClone((*domain).inner_.op_arrow()) }
    }

    #[inline]
    pub unsafe fn new_tuple_string_Flags_vector_u8(domain: *const Domain_tuple_string_Flags_vector_u8) -> Self {
        Self { inner_: TypedDomainConcept_tuple_string_Flags_vector_u8::UntypedClone((*domain).inner_.op_arrow()) }
    }

    #[inline]
    pub unsafe fn new_tuple_string_Flags_vector_u16(domain: *const Domain_tuple_string_Flags_vector_u16) -> Self {
        Self { inner_: TypedDomainConcept_tuple_string_Flags_vector_u16::UntypedClone((*domain).inner_.op_arrow()) }
    }

    #[inline]
    pub unsafe fn new_tuple_string(domain: *const Domain_tuple_string) -> Self {
        Self { inner_: TypedDomainConcept_tuple_string::UntypedClone((*domain).inner_.op_arrow()) }
    }

    #[inline]
    pub unsafe fn new_tuple_vector_i32_i32(domain: *const Domain_tuple_vector_i32_i32) -> Self {
        Self { inner_: TypedDomainConcept_tuple_vector_i32_i32::UntypedClone((*domain).inner_.op_arrow()) }
    }

    #[inline]
    pub unsafe fn new_tuple_vector_Module(domain: *const Domain_tuple_vector_Module) -> Self {
        Self { inner_: TypedDomainConcept_tuple_vector_Module::UntypedClone((*domain).inner_.op_arrow()) }
    }

    #[inline]
    pub unsafe fn new_tuple_ModuleGraphSpec(domain: *const Domain_tuple_ModuleGraphSpec) -> Self {
        Self { inner_: TypedDomainConcept_tuple_ModuleGraphSpec::UntypedClone((*domain).inner_.op_arrow()) }
    }

    #[inline]
    pub unsafe fn new_cd6f(domain: *const Domain_e303) -> Self {
        Self { inner_: TypedDomainConcept_3c71::UntypedClone((*domain).inner_.op_arrow()) }
    }

    #[inline]
    pub unsafe fn new_tuple_WasmOpcode_Float32_Float32(domain: *const Domain_tuple_WasmOpcode_Float32_Float32) -> Self {
        Self { inner_: TypedDomainConcept_tuple_WasmOpcode_Float32_Float32::UntypedClone((*domain).inner_.op_arrow()) }
    }

    #[inline]
    pub unsafe fn new_tuple_WasmOpcode_Float32(domain: *const Domain_tuple_WasmOpcode_Float32) -> Self {
        Self { inner_: TypedDomainConcept_tuple_WasmOpcode_Float32::UntypedClone((*domain).inner_.op_arrow()) }
    }

    #[inline]
    pub unsafe fn new_8a59(domain: *const Domain_5b9d) -> Self {
        Self { inner_: TypedDomainConcept_65c9::UntypedClone((*domain).inner_.op_arrow()) }
    }

    #[inline]
    pub unsafe fn new_e405(domain: *const Domain_e5c6) -> Self {
        Self { inner_: TypedDomainConcept_9cc5::UntypedClone((*domain).inner_.op_arrow()) }
    }

    #[inline]
    pub unsafe fn new_8815(domain: *const Domain_38bd) -> Self {
        Self { inner_: TypedDomainConcept_d2f3::UntypedClone((*domain).inner_.op_arrow()) }
    }

    #[inline]
    pub unsafe fn Init(ret: *mut CopyableAny, this: *mut Self, prng: BitGenRef) {
        let this_1 = (*this).inner_.op_arrow();
        ((**(this_1 as *const *const UntypedDomainConcept_vtable)).UntypedInit)(ret, this_1, prng);
    }

    #[inline]
    pub unsafe fn Mutate(
        this: *mut Self,
        corpus_value: *mut CopyableAny,
        prng: BitGenRef,
        metadata: *const MutationMetadata,
        only_shrink: bool,
    ) {
        let this_1 = (*this).inner_.op_arrow();
        ((**(this_1 as *const *const UntypedDomainConcept_vtable)).UntypedMutate)(
            this_1,
            corpus_value,
            prng,
            metadata,
            only_shrink,
        );
    }

    #[inline]
    pub unsafe fn GetValue(ret: *mut MoveOnlyAny, this: *const Self, corpus_value: *const CopyableAny) {
        let this_1 = (*this).inner_.op_arrow() as *const UntypedDomainConcept;
        ((**(this_1 as *const *const UntypedDomainConcept_vtable)).UntypedGetValue)(ret, this_1, corpus_value);
    }

    #[inline]
    pub unsafe fn ParseCorpus(ret: *mut optional_CopyableAny, this: *const Self, obj: *const IRObject) {
        let this_1 = (*this).inner_.op_arrow() as *const UntypedDomainConcept;
        ((**(this_1 as *const *const UntypedDomainConcept_vtable)).UntypedParseCorpus)(ret, this_1, obj);
    }

    #[inline]
    pub unsafe fn SerializeCorpus(ret: *mut IRObject, this: *const Self, corpus_value: *const CopyableAny) {
        let this_1 = (*this).inner_.op_arrow() as *const UntypedDomainConcept;
        ((**(this_1 as *const *const UntypedDomainConcept_vtable)).UntypedSerializeCorpus)(ret, this_1, corpus_value);
    }

    #[inline]
    pub unsafe fn ValidateCorpusValue(ret: *mut Status, this: *const Self, corpus_value: *const CopyableAny) {
        let this_1 = (*this).inner_.op_arrow() as *const UntypedDomainConcept;
        ((**(this_1 as *const *const UntypedDomainConcept_vtable)).UntypedValidateCorpusValue)(
            ret,
            this_1,
            corpus_value,
        );
    }

    #[inline]
    pub unsafe fn GetPrinter(this: *const Self) -> GenericPrinter {
        GenericPrinter { domain: (*this).inner_.op_deref_UntypedDomainConcept_ptr_0() }
    }

    #[inline]
    pub unsafe fn UpdateMemoryDictionary(
        this: *mut Self,
        corpus_value: *const CopyableAny,
        cmp_tables: *const TablesOfRecentCompares,
    ) {
        let this_1 = (*this).inner_.op_arrow();
        ((**(this_1 as *const *const UntypedDomainConcept_vtable)).UntypedUpdateMemoryDictionary)(
            this_1,
            corpus_value,
            cmp_tables,
        );
    }
}
