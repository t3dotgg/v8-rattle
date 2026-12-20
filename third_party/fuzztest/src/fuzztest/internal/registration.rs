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
// From third_party/fuzztest/src/fuzztest/internal/registration.h

use crate::experimental::fuzztests::modules_fuzztest;
use crate::experimental::fuzztests::modules_fuzztest::{ModuleGraphFuzzTest, ModuleGraphSpec};
use crate::experimental::redline::base::json_parser::ConstructCopy;
use crate::imports::{cerr, stderr};
use crate::lib::absl::numeric::int128::int128;
use crate::lib::absl::random::bit_gen_ref::BitGenRef;
use crate::lib::absl::strings::internal::str_format::bind::FormatSpecTemplate524292_524292_524292_2;
use crate::lib::absl::strings::str_format::{FormatRawSink, f_print_f_2};
use crate::lib::absl::types::source_location::{PrivateTag, SourceLocation};
use crate::lib::absl::types::span::Span;
use crate::lib::array::array;
use crate::lib::functional::{New, __policy_func, __policy_storage};
use crate::lib::memory::{allocator, default_delete, unique_ptr};
use crate::lib::optional::{OptionalMoveBaseCopyableAny, optional_2};
use crate::lib::ostream::basic_ostream;
use crate::lib::set::SetI32Allocator;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::tuple::{
    Get, Get_3, Get_6, TupleCopyableAnyCopyableAnyCopyableAny_2, TupleCopyableAnyCopyableAny_2, TupleFloat32_2,
    TupleFuzzExtMulPairwiseTreeSimd128, TupleI32U8U8, TupleI32U8U8Allocator, TupleSimd128ArraySimd128,
    TupleWasmOpcodeFuzzBinopOpFuzzBinopOp, TupleWasmOpcodeSimd128Simd128, TupleWasmOpcodeWasmOpcodeSimd128, get_t_0_2,
    get_t_0_tuple, get_t_0_tuple_2, get_t_1_tuple, get_t_1_tuple_2, get_t_2_tuple, get_t_3, get_t_4_3, get_t_8, tuple,
    tuple_2, tuple_3, tuple_4,
};
use crate::lib::type_traits::integral_constant;
use crate::lib::vector::{
    VectorCopyableAnyAllocator, VectorFuzzBinopOpAllocator, VectorI32Allocator, VectorModuleAllocator,
    VectorU16Allocator, VectorWasmType, vector,
};
use crate::src::base::flags::FlagsPropertyHandlerFlags;
use crate::src::common::simd128::Simd128;
use crate::src::utils::boxed_float::Float32;
use crate::src::wasm::wasm_opcodes::WasmOpcode;
use crate::test_::unittests::codegen::safepoint_table_unittest::SafepointTableFuzzTest;
use crate::test_::unittests::compiler::simplified_lowering_unittest::SimplifiedLoweringFuzzTest;
use crate::test_::unittests::copies::lib::absl::strings::internal::str_format::bind::FormatSpecTemplate;
use crate::test_::unittests::copies::lib::absl::strings::str_format::f_print_f_io_file;
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImplWasmOpcode;
use crate::test_::unittests::json::json_unittest::JSONTest;
use crate::test_::unittests::regexp::regexp_fuzzer::{RegExpOneByteTest, RegExpTwoByteTest};
use crate::test_::unittests::wasm::float32_cross_compiler_determinism_fuzztest::Float32CrossCompilerDeterminismTest;
use crate::test_::unittests::wasm::module_generation_fuzztest::ModuleGenerationTest;
use crate::test_::unittests::wasm::simd_cross_compiler_determinism_fuzztest::{
    FuzzExtMulPairwiseTree, SimdCrossCompilerDeterminismTest,
};
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::TypeCanonicalizerTest;
use crate::third_party::abseil_cpp::absl::status::status::{Status, invalid_argument_error, status_to_string_mode};
use crate::third_party::fuzztest::src::fuzztest::domain_core::{
    arbitrary_string, tuple_of, tuple_of_2, tuple_of_domain, tuple_of_float32, tuple_of_fuzz_ext_mul_pairwise_tree,
    tuple_of_i32_arbitrary_impl, tuple_of_i32_element_of_impl_one_of_impl, tuple_of_simd128,
    tuple_of_u8_array_aggregate_of_impl, tuple_of_u8_vector_sequence_container_of_impl, tuple_of_wasm_opcode,
};
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    AggregateOfImpl, AggregateOfImplI32ArbitraryImpl, AggregateOfImplI32ArbitraryImplBool,
    AggregateOfImplSimd128ArrayAggregateOfImpl, AggregateOfImplSimd128Domain, AggregateOfImplSimd128DomainSimd128,
    AggregateOfImplSimd128DomainSimd128Domain, AggregateOfImplStringArbitraryImplStringTuple,
    AggregateOfImplU8InRangeImpl, AggregateOfImplWasmOpcodeBool, AggregateOfImplWasmOpcodeFuzzBinopOp,
    AggregateOfImplWasmOpcodeSimd128, AggregateOfImplWasmOpcodeWasmOpcode,
    AggregateOfImplWasmOpcodeWasmOpcodeElementOfImpl, AggregateOfImpl_2, AggregateOfImpl_3, AggregateOfImpl_4, Call_14,
    Call_4, RequireCustomCorpusType,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::arbitrary_impl::{
    ArbitraryImpl, ArbitraryImplBool, ArbitraryImplString,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl::SequenceContainerOfImplU8;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain::{Domain, DomainString, DomainWasmOpcode};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_base::{
    DomainBase, DomainBaseStringTupleAggregateOfImplVoid, DomainBaseWasmOpcodeTupleAggregateOfImplSimd128,
    DomainBaseWasmOpcodeTupleAggregateOfImplWasmOpcodeElementOfImpl,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_type_erasure::{
    Construct, Construct_2, DomainModel, TypedClone, TypedDomainConceptFloat32, TypedDomainConceptVtable,
    TypedFromValue, UntypedValidateCorpusValue,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImplCorpusType;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::filter_impl::FilterImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_range_impl::InRangeImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::map_impl::{
    ReversibleMapImplArbitraryFloat32Closure, ReversibleMapImplArbitrarySimdClosure,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::one_of_impl::OneOfImplI32;
use crate::third_party::fuzztest::src::fuzztest::internal::meta::{
    ApplyIndex_17, apply_index_report_bad_seed_closure_2, apply_index_report_bad_seed_closure_3,
};
use crate::third_party::fuzztest::src::fuzztest::internal::printer::PrintMode;
use crate::third_party::fuzztest::src::fuzztest::internal::type_support::{
    AutodetectAggregatePrinter, CustomPrinter, IntegralPrinter, PrintUserValue_2, autodetect_type_printer,
    autodetect_type_printer_3, autodetect_type_printer_4, autodetect_type_printer_5,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicTestInfo {
    pub suite_name: basic_string<i8>,
    pub test_name: basic_string<i8>,
    pub file: basic_string<i8>,
    pub line: i32,
    pub uses_fixture: bool,
}

impl BasicTestInfo {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        <basic_string<i8>>::construct_copy(&raw mut (*this).suite_name, &raw const (*p1).suite_name);
        <basic_string<i8>>::construct_copy(&raw mut (*this).test_name, &raw const (*p1).test_name);
        <basic_string<i8>>::construct_copy(&raw mut (*this).file, &raw const (*p1).file);
        (*this).line = (*p1).line;
        (*this).uses_fixture = (*p1).uses_fixture;
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        <basic_string<i8>>::construct_move(&raw mut (*this).suite_name, &raw mut (*p1).suite_name);
        <basic_string<i8>>::construct_move(&raw mut (*this).test_name, &raw mut (*p1).test_name);
        <basic_string<i8>>::construct_move(&raw mut (*this).file, &raw mut (*p1).file);
        (*this).line = (*p1).line;
        (*this).uses_fixture = (*p1).uses_fixture;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <basic_string<i8>>::destroy(&raw mut (*this).file);
        <basic_string<i8>>::destroy(&raw mut (*this).test_name);
        <basic_string<i8>>::destroy(&raw mut (*this).suite_name);
    }
}

impl rt::Destroy for BasicTestInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicTestInfo) { BasicTestInfo::destroy(this) }
}

// Use base classes to progressively add members/behavior to the registerer
// object. This way we can statically assert that certain functions are called
// in the right order.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NoFixture {
    pub _empty: u8,
}

/// Initial base class. No custom domain, no seeds.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultRegistrationBase_3<Args0, Args1, Args2, Args3> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Args0, Args1, Args2, Args3)>,
}

pub type DefaultRegistrationBaseU8 = DefaultRegistrationBase_3<i32, i32, VectorWasmType, bool>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultRegistrationBase<Args0, Args1, Args2> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Args0, Args1, Args2)>,
}

pub type DefaultRegistrationBaseU8Allocator = DefaultRegistrationBase<i32, i32, VectorWasmType>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultRegistrationBase_2<Args0> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<Args0>,
}

pub type DefaultRegistrationBaseSimd128Simd128 =
    DefaultRegistrationBase_3<array<Simd128, 4>, FuzzExtMulPairwiseTree, i32, bool>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultRegistrationBase_4<Args0, Args1> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Args0, Args1)>,
}

pub type DefaultRegistrationBaseI8Allocator = DefaultRegistrationBase_4<basic_string<i8>, basic_string<i8>>;

pub type DefaultRegistrationBaseI8CharTraitsU8 =
    DefaultRegistrationBase<basic_string<i8>, FlagsPropertyHandlerFlags, VectorWasmType>;

pub type DefaultRegistrationBaseI8CharTraitsU16 =
    DefaultRegistrationBase<basic_string<i8>, FlagsPropertyHandlerFlags, VectorU16Allocator>;

pub type DefaultRegistrationBaseSimd128WasmOpcode = DefaultRegistrationBase_3<WasmOpcode, array<Simd128, 3>, i32, bool>;

pub type DefaultRegistrationBaseFloat32 = DefaultRegistrationBase<WasmOpcode, Float32, Float32>;

pub type DefaultRegistrationBaseFuzzBinopOp =
    DefaultRegistrationBase_3<WasmOpcode, WasmOpcode, Simd128, VectorFuzzBinopOpAllocator>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultRegistrationBaseU8Array {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultRegistrationBaseI32 {
    pub _empty: u8,
}

impl DefaultRegistrationBase_2<basic_string<i8>> {
    #[inline]
    pub unsafe fn get_domains(ret: *mut DomainString, this: Self) {
        *ret = {
            rt::temp!(t, ArbitraryImplString);
            rt::temp!(t_2, AggregateOfImplStringArbitraryImplStringTuple);
            tuple_of::<basic_string<i8>, ArbitraryImplString, basic_string<i8>>(t_2.p(), {
                arbitrary_string(t.p());
                t.live()
            });
            DomainString::new::<DomainBaseStringTupleAggregateOfImplVoid, AggregateOfImplStringArbitraryImplStringTuple>(
                t_2.live() as *mut DomainBaseStringTupleAggregateOfImplVoid,
            )
        };
    }
}

/// A custom domain was specified.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegistrationWithDomainsBase<Args0, Args1, Args2, Args3> {
    pub domains: Domain<tuple_4<Args0, Args1, Args2, Args3>>,
    pub _of: std::marker::PhantomData<(Args0, Args1, Args2, Args3)>,
}

pub type RegistrationWithDomainsBaseU8 = RegistrationWithDomainsBase<i32, i32, VectorWasmType, bool>;

impl<Args0: Copy, Args1: Copy, Args2: Copy, Args3: Copy> RegistrationWithDomainsBase<Args0, Args1, Args2, Args3> {
    #[inline]
    pub unsafe fn construct_move<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        T2_3: Copy,
    >(
        this: *mut Self,
        p1: *mut Self,
    ) where
        unique_ptr<
            TypedDomainConceptVtable<tuple_4<Args0, Args1, Args2, Args3>>,
            default_delete<TypedDomainConceptVtable<tuple_4<Args0, Args1, Args2, Args3>>>,
        >: rt::Destroy,
        DomainModel<
            AggregateOfImpl_3<
                tuple_4<Args0, Args1, Args2, Args3>,
                { RequireCustomCorpusType::No as i32 },
                V,
                W,
                X,
                Y,
                tuple_4<Z, T2, T2_2, T2_3>,
            >,
            tuple_4<Args0, Args1, Args2, Args3>,
        >: TypedClone<tuple_4<Args0, Args1, Args2, Args3>>,
    {
        Domain::<tuple_4<Args0, Args1, Args2, Args3>>::construct_copy::<
            T,
            U,
            AggregateOfImpl_3<
                tuple_4<Args0, Args1, Args2, Args3>,
                { RequireCustomCorpusType::No as i32 },
                V,
                W,
                X,
                Y,
                tuple_4<Z, T2, T2_2, T2_3>,
            >,
        >(&raw mut (*this).domains, &raw const (*p1).domains);
    }

    #[inline]
    pub unsafe fn get_domains(this: *const Self) -> *const Domain<tuple_4<Args0, Args1, Args2, Args3>> {
        &raw const (*this).domains
    }
}

pub trait ConstructMove<T, U, V, W, X, Y, Z, T2, T2_2, T2_3>: Sized {
    unsafe fn construct_move(this: *mut Self, p1: *mut Self);
}

impl<Args0: Copy, Args2: Copy, Args3: Copy> RegistrationWithDomainsBase<Args0, Args0, Args2, Args3> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        Domain::<tuple_4<Args0, Args0, Args2, Args3>>::destroy(&raw mut (*this).domains);
    }
}

pub trait Destroy: Sized {
    unsafe fn destroy(this: *mut Self);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegistrationWithDomainsBase_2<Args0, Args1, Args2> {
    pub domains: Domain<tuple_3<Args0, Args1, Args2>>,
    pub _of: std::marker::PhantomData<(Args0, Args1, Args2)>,
}

pub type RegistrationWithDomainsBaseU8Allocator = RegistrationWithDomainsBase_2<i32, i32, VectorWasmType>;

impl<Args0: Copy, Args1: Copy, Args2: Copy> RegistrationWithDomainsBase_2<Args0, Args1, Args2> {
    #[inline]
    pub unsafe fn construct_move<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>(
        this: *mut Self,
        p1: *mut Self,
    ) where
        unique_ptr<
            TypedDomainConceptVtable<tuple_3<Args0, Args1, Args2>>,
            default_delete<TypedDomainConceptVtable<tuple_3<Args0, Args1, Args2>>>,
        >: rt::Destroy,
        DomainModel<
            AggregateOfImpl_4<tuple_3<Args0, Args1, Args2>, { RequireCustomCorpusType::No as i32 }, V, W, X, Y, Z, T2>,
            tuple_3<Args0, Args1, Args2>,
        >: TypedClone<tuple_3<Args0, Args1, Args2>>,
    {
        Domain::<tuple_3<Args0, Args1, Args2>>::construct_copy::<
            T,
            U,
            AggregateOfImpl_4<tuple_3<Args0, Args1, Args2>, { RequireCustomCorpusType::No as i32 }, V, W, X, Y, Z, T2>,
        >(&raw mut (*this).domains, &raw const (*p1).domains);
    }

    #[inline]
    pub unsafe fn get_domains(this: *const Self) -> *const Domain<tuple_3<Args0, Args1, Args2>> {
        &raw const (*this).domains
    }
}

impl<Args0: Copy, Args1: Copy, T: Copy> RegistrationWithDomainsBase_2<Args0, Args1, vector<T, allocator<T>>> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        Domain::<tuple_3<Args0, Args1, vector<T, allocator<T>>>>::destroy(&raw mut (*this).domains);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegistrationWithDomainsBase_4<Args0> {
    pub domains: Domain<tuple<Args0>>,
    pub _of: std::marker::PhantomData<Args0>,
}

impl<Args0: Copy> RegistrationWithDomainsBase_4<Args0> {
    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self)
    where
        Domain<tuple<Args0>>: ConstructCopy<*const Domain<tuple<Args0>>, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        <Domain<tuple<Args0>> as ConstructCopy<
            *const Domain<tuple<Args0>>,
            0,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            0,
        >>::construct_copy(&raw mut (*this).domains, &raw const (*p1).domains);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Domain::<tuple<Args0>>::destroy(&raw mut (*this).domains); }

    #[inline]
    pub unsafe fn get_domains(this: *const Self) -> *const Domain<tuple<Args0>> { &raw const (*this).domains }
}

impl RegistrationWithDomainsBase_4<i32> {
    #[inline]
    pub unsafe fn destroy_i32(this: *mut Self) { Domain::<tuple<i32>>::destroy_2(&raw mut (*this).domains); }
}

pub type RegistrationWithDomainsBaseSimd128Simd128 =
    RegistrationWithDomainsBase<array<Simd128, 4>, FuzzExtMulPairwiseTree, i32, bool>;

impl<Args0: Copy, Args1: Copy> RegistrationWithDomainsBase<Args0, Args1, i32, bool> {
    #[inline]
    pub unsafe fn destroy_2(this: *mut Self) {
        Domain::<tuple_4<Args0, Args1, i32, bool>>::destroy_2(&raw mut (*this).domains);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegistrationWithDomainsBase_3<Args0, Args1> {
    pub domains: Domain<tuple_2<Args0, Args1>>,
    pub _of: std::marker::PhantomData<(Args0, Args1)>,
}

impl<Args0: Copy, Args1: Copy> RegistrationWithDomainsBase_3<Args0, Args1> {
    #[inline]
    pub unsafe fn construct_move<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(this: *mut Self, p1: *mut Self)
    where
        unique_ptr<
            TypedDomainConceptVtable<tuple_2<Args0, Args1>>,
            default_delete<TypedDomainConceptVtable<tuple_2<Args0, Args1>>>,
        >: rt::Destroy,
        DomainModel<
            AggregateOfImpl<tuple_2<Args0, Args1>, { RequireCustomCorpusType::No as i32 }, V, W, X, Y>,
            tuple_2<Args0, Args1>,
        >: TypedClone<tuple_2<Args0, Args1>>,
    {
        Domain::<tuple_2<Args0, Args1>>::construct_copy::<
            T,
            U,
            AggregateOfImpl<tuple_2<Args0, Args1>, { RequireCustomCorpusType::No as i32 }, V, W, X, Y>,
        >(&raw mut (*this).domains, &raw const (*p1).domains);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Domain::<tuple_2<Args0, Args1>>::destroy(&raw mut (*this).domains); }

    #[inline]
    pub unsafe fn get_domains(this: *const Self) -> *const Domain<tuple_2<Args0, Args1>> { &raw const (*this).domains }
}

pub type RegistrationWithDomainsBaseI8Allocator = RegistrationWithDomainsBase_3<basic_string<i8>, basic_string<i8>>;

pub type RegistrationWithDomainsBaseI8CharTraitsU8 =
    RegistrationWithDomainsBase_2<basic_string<i8>, FlagsPropertyHandlerFlags, VectorWasmType>;

pub type RegistrationWithDomainsBaseI8CharTraitsU16 =
    RegistrationWithDomainsBase_2<basic_string<i8>, FlagsPropertyHandlerFlags, VectorU16Allocator>;

pub type RegistrationWithDomainsBaseSimd128WasmOpcode =
    RegistrationWithDomainsBase<WasmOpcode, array<Simd128, 3>, i32, bool>;

pub type RegistrationWithDomainsBaseFloat32 = RegistrationWithDomainsBase_2<WasmOpcode, Float32, Float32>;

impl RegistrationWithDomainsBaseFloat32 {
    #[inline]
    pub unsafe fn destroy_wasm_opcode(this: *mut Self) {
        Domain::<TupleFloat32_2>::destroy_2(&raw mut (*this).domains);
    }
}

impl RegistrationWithDomainsBase_3<WasmOpcode, Float32> {
    #[inline]
    pub unsafe fn destroy_wasm_opcode(this: *mut Self) { DomainWasmOpcode::destroy_2(&raw mut (*this).domains); }
}

pub type RegistrationWithDomainsBaseFuzzBinopOp =
    RegistrationWithDomainsBase<WasmOpcode, WasmOpcode, Simd128, VectorFuzzBinopOpAllocator>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegistrationWithDomainsBaseU8Array {
    pub domains: Domain<TupleWasmOpcodeSimd128Simd128>,
}

impl RegistrationWithDomainsBaseU8Array {
    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        Domain::<TupleWasmOpcodeSimd128Simd128>::construct_copy::<
            unsafe fn(
                *mut TypedDomainConceptVtable<TupleWasmOpcodeSimd128Simd128>,
                BitGenRef,
            ) -> TupleWasmOpcodeSimd128Simd128,
            unsafe fn(
                *const TypedDomainConceptVtable<TupleWasmOpcodeSimd128Simd128>,
                *const CopyableAny,
            ) -> TupleWasmOpcodeSimd128Simd128,
            AggregateOfImplWasmOpcodeSimd128,
        >(&raw mut (*this).domains, &raw const (*p1).domains);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        Domain::<TupleWasmOpcodeSimd128Simd128>::destroy_2(&raw mut (*this).domains);
    }

    #[inline]
    pub unsafe fn get_domains(this: *const Self) -> *const Domain<TupleWasmOpcodeSimd128Simd128> {
        &raw const (*this).domains
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegistrationWithDomainsBaseI32 {
    pub domains: Domain<TupleWasmOpcodeWasmOpcodeSimd128>,
}

impl RegistrationWithDomainsBaseI32 {
    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        Domain::<TupleWasmOpcodeWasmOpcodeSimd128>::construct_copy::<
            unsafe fn(
                *mut TypedDomainConceptVtable<TupleWasmOpcodeWasmOpcodeSimd128>,
                BitGenRef,
            ) -> TupleWasmOpcodeWasmOpcodeSimd128,
            unsafe fn(
                *const TypedDomainConceptVtable<TupleWasmOpcodeWasmOpcodeSimd128>,
                *const CopyableAny,
            ) -> TupleWasmOpcodeWasmOpcodeSimd128,
            AggregateOfImplWasmOpcodeWasmOpcodeElementOfImpl,
        >(&raw mut (*this).domains, &raw const (*p1).domains);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        Domain::<TupleWasmOpcodeWasmOpcodeSimd128>::destroy_2(&raw mut (*this).domains);
    }

    #[inline]
    pub unsafe fn get_domains(this: *const Self) -> *const Domain<TupleWasmOpcodeWasmOpcodeSimd128> {
        &raw const (*this).domains
    }
}

impl<
    Args0: Copy,
    Args1: Copy,
    Args2: Copy,
    Args3: Copy,
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
    Y: Copy,
    Z: Copy,
    T2: Copy,
    T2_2: Copy,
    T2_3: Copy,
> ConstructMove<T, U, V, W, X, Y, Z, T2, T2_2, T2_3> for RegistrationWithDomainsBase<Args0, Args1, Args2, Args3>
where
    unique_ptr<
        TypedDomainConceptVtable<tuple_4<Args0, Args1, Args2, Args3>>,
        default_delete<TypedDomainConceptVtable<tuple_4<Args0, Args1, Args2, Args3>>>,
    >: rt::Destroy,
    DomainModel<
        AggregateOfImpl_3<
            tuple_4<Args0, Args1, Args2, Args3>,
            { RequireCustomCorpusType::No as i32 },
            V,
            W,
            X,
            Y,
            tuple_4<Z, T2, T2_2, T2_3>,
        >,
        tuple_4<Args0, Args1, Args2, Args3>,
    >: TypedClone<tuple_4<Args0, Args1, Args2, Args3>>,
{
    #[inline(always)]
    unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        RegistrationWithDomainsBase::<Args0, Args1, Args2, Args3>::construct_move::<T, U, V, W, X, Y, Z, T2, T2_2, T2_3>(
            this, p1,
        )
    }
}

impl Destroy for RegistrationWithDomainsBaseU8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { RegistrationWithDomainsBaseU8::destroy(this) }
}

impl Destroy for RegistrationWithDomainsBaseFuzzBinopOp {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { RegistrationWithDomainsBaseFuzzBinopOp::destroy(this) }
}

impl<Args0: Copy, Args1: Copy, Args2: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>
    ConstructMove<T, U, V, W, X, Y, Z, T2, (), ()> for RegistrationWithDomainsBase_2<Args0, Args1, Args2>
where
    unique_ptr<
        TypedDomainConceptVtable<tuple_3<Args0, Args1, Args2>>,
        default_delete<TypedDomainConceptVtable<tuple_3<Args0, Args1, Args2>>>,
    >: rt::Destroy,
    DomainModel<
        AggregateOfImpl_4<tuple_3<Args0, Args1, Args2>, { RequireCustomCorpusType::No as i32 }, V, W, X, Y, Z, T2>,
        tuple_3<Args0, Args1, Args2>,
    >: TypedClone<tuple_3<Args0, Args1, Args2>>,
{
    #[inline(always)]
    unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        RegistrationWithDomainsBase_2::<Args0, Args1, Args2>::construct_move::<T, U, V, W, X, Y, Z, T2>(this, p1)
    }
}

impl<Args0: Copy, Args1: Copy, T: Copy> Destroy
    for RegistrationWithDomainsBase_2<Args0, Args1, vector<T, allocator<T>>>
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) {
        RegistrationWithDomainsBase_2::<Args0, Args1, vector<T, allocator<T>>>::destroy(this)
    }
}

impl<Args0: Copy> ConstructMove<(), (), (), (), (), (), (), (), (), ()> for RegistrationWithDomainsBase_4<Args0>
where
    Domain<tuple<Args0>>: ConstructCopy<*const Domain<tuple<Args0>>, 0, (), (), (), (), (), (), (), (), (), (), 0>,
{
    #[inline(always)]
    unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        RegistrationWithDomainsBase_4::<Args0>::construct_move(this, p1)
    }
}

impl Destroy for RegistrationWithDomainsBase_4<i32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { RegistrationWithDomainsBase_4::<i32>::destroy_i32(this) }
}

impl<Args0: Copy, Args1: Copy> Destroy for RegistrationWithDomainsBase<Args0, Args1, i32, bool> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { RegistrationWithDomainsBase::<Args0, Args1, i32, bool>::destroy_2(this) }
}

impl<Args0: Copy, Args1: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>
    ConstructMove<T, U, V, W, X, Y, (), (), (), ()> for RegistrationWithDomainsBase_3<Args0, Args1>
where
    unique_ptr<
        TypedDomainConceptVtable<tuple_2<Args0, Args1>>,
        default_delete<TypedDomainConceptVtable<tuple_2<Args0, Args1>>>,
    >: rt::Destroy,
    DomainModel<
        AggregateOfImpl<tuple_2<Args0, Args1>, { RequireCustomCorpusType::No as i32 }, V, W, X, Y>,
        tuple_2<Args0, Args1>,
    >: TypedClone<tuple_2<Args0, Args1>>,
{
    #[inline(always)]
    unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        RegistrationWithDomainsBase_3::<Args0, Args1>::construct_move::<T, U, V, W, X, Y>(this, p1)
    }
}

impl Destroy for RegistrationWithDomainsBase_3<SetI32Allocator, SetI32Allocator> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) {
        RegistrationWithDomainsBase_3::<SetI32Allocator, SetI32Allocator>::destroy(this)
    }
}

impl Destroy for RegistrationWithDomainsBaseI8Allocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { RegistrationWithDomainsBaseI8Allocator::destroy(this) }
}

impl Destroy for RegistrationWithDomainsBase_3<VectorI32Allocator, i32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { RegistrationWithDomainsBase_3::<VectorI32Allocator, i32>::destroy(this) }
}

impl Destroy for RegistrationWithDomainsBase_4<basic_string<i8>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { RegistrationWithDomainsBase_4::<basic_string<i8>>::destroy(this) }
}

impl Destroy for RegistrationWithDomainsBase_4<VectorModuleAllocator> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { RegistrationWithDomainsBase_4::<VectorModuleAllocator>::destroy(this) }
}

impl Destroy for RegistrationWithDomainsBase_4<ModuleGraphSpec> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { RegistrationWithDomainsBase_4::<ModuleGraphSpec>::destroy(this) }
}

impl Destroy for RegistrationWithDomainsBaseFloat32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { RegistrationWithDomainsBaseFloat32::destroy_wasm_opcode(this) }
}

impl Destroy for RegistrationWithDomainsBase_3<WasmOpcode, Float32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) {
        RegistrationWithDomainsBase_3::<WasmOpcode, Float32>::destroy_wasm_opcode(this)
    }
}

impl ConstructMove<(), (), (), (), (), (), (), (), (), ()> for RegistrationWithDomainsBaseU8Array {
    #[inline(always)]
    unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        RegistrationWithDomainsBaseU8Array::construct_move(this, p1)
    }
}

impl Destroy for RegistrationWithDomainsBaseU8Array {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { RegistrationWithDomainsBaseU8Array::destroy(this) }
}

impl ConstructMove<(), (), (), (), (), (), (), (), (), ()> for RegistrationWithDomainsBaseI32 {
    #[inline(always)]
    unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        RegistrationWithDomainsBaseI32::construct_move(this, p1)
    }
}

impl Destroy for RegistrationWithDomainsBaseI32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { RegistrationWithDomainsBaseI32::destroy(this) }
}

impl rt::Destroy for RegistrationWithDomainsBaseU8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationWithDomainsBaseU8) { RegistrationWithDomainsBaseU8::destroy(this) }
}

impl rt::Destroy for RegistrationWithDomainsBaseU8Allocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationWithDomainsBaseU8Allocator) {
        RegistrationWithDomainsBaseU8Allocator::destroy(this)
    }
}

impl rt::Destroy for RegistrationWithDomainsBase_4<i32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationWithDomainsBase_4<i32>) {
        RegistrationWithDomainsBase_4::<i32>::destroy_i32(this)
    }
}

impl rt::Destroy for RegistrationWithDomainsBaseSimd128Simd128 {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationWithDomainsBaseSimd128Simd128) {
        RegistrationWithDomainsBaseSimd128Simd128::destroy_2(this)
    }
}

impl rt::Destroy for RegistrationWithDomainsBase_3<SetI32Allocator, SetI32Allocator> {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationWithDomainsBase_3<SetI32Allocator, SetI32Allocator>) {
        RegistrationWithDomainsBase_3::<SetI32Allocator, SetI32Allocator>::destroy(this)
    }
}

impl rt::Destroy for RegistrationWithDomainsBaseI8Allocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationWithDomainsBaseI8Allocator) {
        RegistrationWithDomainsBaseI8Allocator::destroy(this)
    }
}

impl rt::Destroy for RegistrationWithDomainsBaseI8CharTraitsU8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationWithDomainsBaseI8CharTraitsU8) {
        RegistrationWithDomainsBaseI8CharTraitsU8::destroy(this)
    }
}

impl rt::Destroy for RegistrationWithDomainsBaseI8CharTraitsU16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationWithDomainsBaseI8CharTraitsU16) {
        RegistrationWithDomainsBaseI8CharTraitsU16::destroy(this)
    }
}

impl rt::Destroy for RegistrationWithDomainsBase_4<basic_string<i8>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationWithDomainsBase_4<basic_string<i8>>) {
        RegistrationWithDomainsBase_4::<basic_string<i8>>::destroy(this)
    }
}

impl rt::Destroy for RegistrationWithDomainsBase_3<VectorI32Allocator, i32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationWithDomainsBase_3<VectorI32Allocator, i32>) {
        RegistrationWithDomainsBase_3::<VectorI32Allocator, i32>::destroy(this)
    }
}

impl rt::Destroy for RegistrationWithDomainsBase_4<VectorModuleAllocator> {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationWithDomainsBase_4<VectorModuleAllocator>) {
        RegistrationWithDomainsBase_4::<VectorModuleAllocator>::destroy(this)
    }
}

impl rt::Destroy for RegistrationWithDomainsBase_4<ModuleGraphSpec> {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationWithDomainsBase_4<ModuleGraphSpec>) {
        RegistrationWithDomainsBase_4::<ModuleGraphSpec>::destroy(this)
    }
}

impl rt::Destroy for RegistrationWithDomainsBaseSimd128WasmOpcode {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationWithDomainsBaseSimd128WasmOpcode) {
        RegistrationWithDomainsBaseSimd128WasmOpcode::destroy_2(this)
    }
}

impl rt::Destroy for RegistrationWithDomainsBaseFloat32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationWithDomainsBaseFloat32) {
        RegistrationWithDomainsBaseFloat32::destroy_wasm_opcode(this)
    }
}

impl rt::Destroy for RegistrationWithDomainsBase_3<WasmOpcode, Float32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationWithDomainsBase_3<WasmOpcode, Float32>) {
        RegistrationWithDomainsBase_3::<WasmOpcode, Float32>::destroy_wasm_opcode(this)
    }
}

impl rt::Destroy for RegistrationWithDomainsBaseFuzzBinopOp {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationWithDomainsBaseFuzzBinopOp) {
        RegistrationWithDomainsBaseFuzzBinopOp::destroy(this)
    }
}

impl rt::Destroy for RegistrationWithDomainsBaseU8Array {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationWithDomainsBaseU8Array) {
        RegistrationWithDomainsBaseU8Array::destroy(this)
    }
}

impl rt::Destroy for RegistrationWithDomainsBaseI32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationWithDomainsBaseI32) { RegistrationWithDomainsBaseI32::destroy(this) }
}

pub trait GetDomains<T>: Sized {
    unsafe fn get_domains(this: *const Self) -> *const Domain<T>;
}

impl<Args0: Copy, Args1: Copy, Args2: Copy, Args3: Copy> GetDomains<tuple_4<Args0, Args1, Args2, Args3>>
    for RegistrationWithDomainsBase<Args0, Args1, Args2, Args3>
{
    #[inline(always)]
    unsafe fn get_domains(this: *const Self) -> *const Domain<tuple_4<Args0, Args1, Args2, Args3>> {
        RegistrationWithDomainsBase::<Args0, Args1, Args2, Args3>::get_domains(this)
    }
}

impl<Args0: Copy, Args1: Copy, Args2: Copy> GetDomains<tuple_3<Args0, Args1, Args2>>
    for RegistrationWithDomainsBase_2<Args0, Args1, Args2>
{
    #[inline(always)]
    unsafe fn get_domains(this: *const Self) -> *const Domain<tuple_3<Args0, Args1, Args2>> {
        RegistrationWithDomainsBase_2::<Args0, Args1, Args2>::get_domains(this)
    }
}

impl<Args0: Copy> GetDomains<tuple<Args0>> for RegistrationWithDomainsBase_4<Args0> {
    #[inline(always)]
    unsafe fn get_domains(this: *const Self) -> *const Domain<tuple<Args0>> {
        RegistrationWithDomainsBase_4::<Args0>::get_domains(this)
    }
}

impl<Args0: Copy, Args1: Copy> GetDomains<tuple_2<Args0, Args1>> for RegistrationWithDomainsBase_3<Args0, Args1> {
    #[inline(always)]
    unsafe fn get_domains(this: *const Self) -> *const Domain<tuple_2<Args0, Args1>> {
        RegistrationWithDomainsBase_3::<Args0, Args1>::get_domains(this)
    }
}

impl GetDomains<TupleWasmOpcodeSimd128Simd128> for RegistrationWithDomainsBaseU8Array {
    #[inline(always)]
    unsafe fn get_domains(this: *const Self) -> *const Domain<TupleWasmOpcodeSimd128Simd128> {
        RegistrationWithDomainsBaseU8Array::get_domains(this)
    }
}

impl GetDomains<TupleWasmOpcodeWasmOpcodeSimd128> for RegistrationWithDomainsBaseI32 {
    #[inline(always)]
    unsafe fn get_domains(this: *const Self) -> *const Domain<TupleWasmOpcodeWasmOpcodeSimd128> {
        RegistrationWithDomainsBaseI32::get_domains(this)
    }
}

/// Seeds were specified. It derived from the existing base to augment it.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegistrationWithSeedsBase<Base> {
    pub base: Base,
    pub seeds: VectorCopyableAnyAllocator,
}

impl<Base: Copy> RegistrationWithSeedsBase<Base> {
    #[inline]
    pub unsafe fn construct_move<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        T2_3: Copy,
    >(
        this: *mut Self,
        p1: *mut Self,
    ) where
        Base: ConstructMove<T, U, V, W, X, Y, Z, T2, T2_2, T2_3>,
    {
        <Base as ConstructMove<T, U, V, W, X, Y, Z, T2, T2_2, T2_3>>::construct_move(
            this as *mut Base,
            p1 as *mut Base,
        );
        (*this).seeds = VectorCopyableAnyAllocator::new_move(&raw mut (*p1).seeds);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        Base: Destroy,
    {
        VectorCopyableAnyAllocator::destroy_2(&raw mut (*this).seeds);
        <Base as Destroy>::destroy(this as *mut Base);
    }

    #[inline]
    pub unsafe fn construct<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        T2_3: Copy,
    >(
        this: *mut Self,
        base: *mut Base,
    ) where
        Base: ConstructMove<T, U, V, W, X, Y, Z, T2, T2_2, T2_3>,
    {
        <Base as ConstructMove<T, U, V, W, X, Y, Z, T2, T2_2, T2_3>>::construct_move(this as *mut Base, base);
        (*this).seeds = VectorCopyableAnyAllocator::new();
    }
}

pub type RegistrationWithSeedsBaseWasmOpcode =
    RegistrationWithSeedsBase<RegistrationWithDomainsBase_3<WasmOpcode, Float32>>;

impl<Base: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy, T2_2: Copy, T2_3: Copy>
    ConstructMove<T, U, V, W, X, Y, Z, T2, T2_2, T2_3> for RegistrationWithSeedsBase<Base>
where
    Base: ConstructMove<T, U, V, W, X, Y, Z, T2, T2_2, T2_3>,
{
    #[inline(always)]
    unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        RegistrationWithSeedsBase::<Base>::construct_move::<T, U, V, W, X, Y, Z, T2, T2_2, T2_3>(this, p1)
    }
}

impl<Base: Copy> Destroy for RegistrationWithSeedsBase<Base>
where
    Base: Destroy,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { RegistrationWithSeedsBase::<Base>::destroy(this) }
}

impl<Base: Copy> rt::Destroy for RegistrationWithSeedsBase<Base>
where
    Base: Destroy,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationWithSeedsBase<Base>) { RegistrationWithSeedsBase::<Base>::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegistrationDefaultRegistrationBase<Fixture, TargetFunction, Base> {
    pub test_info: BasicTestInfo,
    pub target_function: TargetFunction,
    pub _of: std::marker::PhantomData<(Fixture, Base)>,
}

pub type RegistrationStringDefaultRegistrationBaseNoFixtureString = RegistrationDefaultRegistrationBase<
    NoFixture,
    Option<unsafe fn(*const basic_string<i8>, *const basic_string<i8>)>,
    DefaultRegistrationBaseI8Allocator,
>;

impl<Fixture: Copy, TargetFunction: Copy, Base: Copy>
    RegistrationDefaultRegistrationBase<Fixture, TargetFunction, Base>
{
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { BasicTestInfo::destroy(&raw mut (*this).test_info); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, info: *mut BasicTestInfo, target_function: TargetFunction) {
        BasicTestInfo::construct_move(&raw mut (*this).test_info, info);
        (*this).target_function = target_function;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Registration<Fixture, TargetFunction, Base> {
    pub base: Base,
    pub test_info: BasicTestInfo,
    pub target_function: TargetFunction,
    pub _of: std::marker::PhantomData<Fixture>,
}

pub type RegistrationStringRegistrationWithDomainsBaseNoFixture = Registration<
    NoFixture,
    Option<unsafe fn(*const basic_string<i8>, *const basic_string<i8>)>,
    RegistrationWithDomainsBaseI8Allocator,
>;

impl<Fixture: Copy, TargetFunction: Copy, Base: Copy> Registration<Fixture, TargetFunction, Base> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        Base: Destroy,
    {
        BasicTestInfo::destroy(&raw mut (*this).test_info);
        <Base as Destroy>::destroy(this as *mut Base);
    }

    #[inline]
    pub unsafe fn seeds(ret: *mut VectorCopyableAnyAllocator, this: *const Self) {
        *ret = VectorCopyableAnyAllocator::new();
    }

    #[inline]
    pub unsafe fn seed_provider(this: *mut Self) -> *mut rt::c_void { std::ptr::null_mut::<rt::c_void>() }

    #[inline]
    pub unsafe fn construct<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        T2_3: Copy,
    >(
        this: *mut Self,
        info: *mut BasicTestInfo,
        target_function: TargetFunction,
        base: *mut Base,
    ) where
        Base: ConstructMove<T, U, V, W, X, Y, Z, T2, T2_2, T2_3>,
    {
        <Base as ConstructMove<T, U, V, W, X, Y, Z, T2, T2_2, T2_3>>::construct_move(this as *mut Base, base);
        BasicTestInfo::construct_move(&raw mut (*this).test_info, info);
        (*this).target_function = target_function;
    }
}

pub type RegistrationStringDefaultRegistrationBaseNoFixtureI8 = RegistrationDefaultRegistrationBase<
    NoFixture,
    Option<unsafe fn(*mut basic_string<i8>)>,
    DefaultRegistrationBase_2<basic_string<i8>>,
>;

pub type RegistrationI32VectorDefaultRegistrationBase = RegistrationDefaultRegistrationBase<
    NoFixture,
    Option<unsafe fn(*mut VectorI32Allocator, i32)>,
    DefaultRegistrationBase_4<VectorI32Allocator, i32>,
>;

pub type RegistrationI32VectorRegistrationWithDomainsBase = Registration<
    NoFixture,
    Option<unsafe fn(*mut VectorI32Allocator, i32)>,
    RegistrationWithDomainsBase_3<VectorI32Allocator, i32>,
>;

pub type RegistrationStringDefaultRegistrationBaseJSONTest =
    RegistrationDefaultRegistrationBase<JSONTest, rt::MemberFn, DefaultRegistrationBase_2<basic_string<i8>>>;

pub type RegistrationStringRegistrationWithDomainsBaseJSONTest =
    Registration<JSONTest, rt::MemberFn, RegistrationWithDomainsBase_4<basic_string<i8>>>;

pub type RegistrationModuleGraphSpecDefaultRegistrationBase =
    RegistrationDefaultRegistrationBase<ModuleGraphFuzzTest, rt::MemberFn, DefaultRegistrationBase_2<ModuleGraphSpec>>;

pub type RegistrationModuleGraphSpecRegistrationWithDomainsBase =
    Registration<ModuleGraphFuzzTest, rt::MemberFn, RegistrationWithDomainsBase_4<ModuleGraphSpec>>;

pub type RegistrationStringDefaultRegistrationBaseRegExpOneByteTest =
    RegistrationDefaultRegistrationBase<RegExpOneByteTest, rt::MemberFn, DefaultRegistrationBaseI8CharTraitsU8>;

pub type RegistrationStringRegistrationWithDomainsBaseRegExpOneByteTest =
    Registration<RegExpOneByteTest, rt::MemberFn, RegistrationWithDomainsBaseI8CharTraitsU8>;

pub type RegistrationStringDefaultRegistrationBaseRegExpTwoByteTest =
    RegistrationDefaultRegistrationBase<RegExpTwoByteTest, rt::MemberFn, DefaultRegistrationBaseI8CharTraitsU16>;

pub type RegistrationStringRegistrationWithDomainsBaseRegExpTwoByteTest =
    Registration<RegExpTwoByteTest, rt::MemberFn, RegistrationWithDomainsBaseI8CharTraitsU16>;

pub type RegistrationI32SetDefaultRegistrationBase = RegistrationDefaultRegistrationBase<
    SafepointTableFuzzTest,
    rt::MemberFn,
    DefaultRegistrationBase_4<SetI32Allocator, SetI32Allocator>,
>;

pub type RegistrationI32SetRegistrationWithDomainsBase =
    Registration<SafepointTableFuzzTest, rt::MemberFn, RegistrationWithDomainsBase_3<SetI32Allocator, SetI32Allocator>>;

pub type RegistrationI32DefaultRegistrationBase =
    RegistrationDefaultRegistrationBase<SimplifiedLoweringFuzzTest, rt::MemberFn, DefaultRegistrationBase_2<i32>>;

pub type RegistrationI32RegistrationWithDomainsBase =
    Registration<SimplifiedLoweringFuzzTest, rt::MemberFn, RegistrationWithDomainsBase_4<i32>>;

pub type RegistrationWasmOpcodeDefaultRegistrationBase = RegistrationDefaultRegistrationBase<
    Float32CrossCompilerDeterminismTest,
    rt::MemberFn,
    DefaultRegistrationBase_4<WasmOpcode, Float32>,
>;

pub type RegistrationWasmOpcodeRegistrationWithDomainsBase =
    Registration<Float32CrossCompilerDeterminismTest, rt::MemberFn, RegistrationWithDomainsBase_3<WasmOpcode, Float32>>;

pub type RegistrationWasmOpcodeRegistrationWithDomainsBaseRegistrationWithSeedsBase =
    Registration<Float32CrossCompilerDeterminismTest, rt::MemberFn, RegistrationWithSeedsBaseWasmOpcode>;

impl<Fixture: Copy, T: Copy> Registration<Fixture, rt::MemberFn, RegistrationWithSeedsBase<T>> {
    #[inline]
    pub unsafe fn construct_move<
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        T2_3: Copy,
        T2_4: Copy,
    >(
        this: *mut Self,
        p1: *mut Self,
    ) where
        T: ConstructMove<U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4>,
    {
        RegistrationWithSeedsBase::<T>::construct_move::<U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4>(
            this as *mut RegistrationWithSeedsBase<T>,
            p1 as *mut RegistrationWithSeedsBase<T>,
        );
        BasicTestInfo::construct_move(&raw mut (*this).test_info, &raw mut (*p1).test_info);
        (*this).target_function = (*p1).target_function;
    }

    #[inline]
    pub unsafe fn report_bad_seed<U: Copy, const N: usize>(this: *mut Self, seed: *const U, status: *const Status)
    where
        RegistrationReportBadSeedClosure_2<Fixture, RegistrationWithSeedsBase<T>, U>: ApplyIndex_17<
                N,
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
            >,
    {
        {
            rt::temp!(t, basic_string<i8>);
            f_print_f_2::<
                524292,
                524292,
                655355,
                basic_string<i8>,
                basic_string<i8>,
                basic_string<i8>,
                i32,
                *const basic_string<i8>,
                basic_string<i8>,
            >(
                *stderr.p(),
                &FormatSpecTemplate524292_524292_524292_2::new(
                    c"\n[!] Skipping WithSeeds() value in %s.%s:\n%s:%d: %s:\n{".as_ptr(),
                ),
                &raw const (*this).test_info.suite_name,
                &raw const (*this).test_info.test_name,
                &raw const (*this).test_info.file,
                &raw const (*this).test_info.line,
                {
                    Status::to_string(t.p(), status, status_to_string_mode::DEFAULT);
                    t.live()
                },
            );
        }
        // We use a direct call to PrintUserValue because we don't have a
        // corpus_type object to pass to PrintValue.
        let mut print_one_arg = RegistrationReportBadSeedClosure::<Fixture, RegistrationWithSeedsBase<T>, U> {
            seed,
            first: true,
            _of: std::marker::PhantomData,
        };
        <RegistrationReportBadSeedClosure_2<Fixture, RegistrationWithSeedsBase<T>, U> as ApplyIndex_17<
            N,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >>::apply_index(RegistrationReportBadSeedClosure_2::<Fixture, RegistrationWithSeedsBase<T>, U> {
            print_one_arg: &raw mut print_one_arg,
            _of: std::marker::PhantomData,
        });
        f_print_f_io_file(*stderr.p(), &FormatSpecTemplate::new(c"}\n\n".as_ptr()));
    }

    #[inline]
    pub unsafe fn with_seeds_2<
        U: Copy,
        V: Copy,
        const N: usize,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        T2_3: Copy,
        T2_4: Copy,
        T2_5: Copy,
        T2_6: Copy,
    >(
        ret: *mut Self,
        this: *mut Self,
        seeds: Span<U>,
    ) where
        T: GetDomains<U> + ConstructMove<W, X, Y, Z, T2, T2_2, T2_3, T2_4, T2_5, T2_6>,
        DomainModel<V, U>: TypedFromValue<U> + UntypedValidateCorpusValue,
        Self: ReportBadSeed<U, N>,
    {
        let domains = <T as GetDomains<U>>::get_domains(this as *const T);
        for seed in rt::each(seeds.begin(), seeds.end()) {
            let mut corpus_value = rt::room!(optional_2<CopyableAny, OptionalMoveBaseCopyableAny>);
            Domain::<U>::from_value::<V>(&raw mut corpus_value, domains, seed);
            let _corpus_value = rt::guard(&raw mut corpus_value);
            if !optional_2::<CopyableAny, OptionalMoveBaseCopyableAny>::to_bool(&raw const corpus_value) {
                let mut status = rt::room!(Status);
                invalid_argument_error(
                    &raw mut status,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"Could not turn value into corpus type".as_ptr(),
                        __size: 37,
                        _of: std::marker::PhantomData,
                    },
                    SourceLocation::current(
                        rt::zeroed!(PrivateTag),
                        209,
                        c"../../third_party/fuzztest/src/fuzztest/internal/registration.h".as_ptr(),
                    ),
                );
                let _status = rt::guard(&raw mut status);
                <Self as ReportBadSeed<U, N>>::report_bad_seed(this, seed, &raw const status);
                continue;
            }
            let mut status = rt::room!(Status);
            Domain::<U>::validate_corpus_value_2::<V>(
                &raw mut status,
                domains,
                optional_2::<CopyableAny, OptionalMoveBaseCopyableAny>::deref_mut(&raw mut corpus_value),
            );
            let _status = rt::guard(&raw mut status);
            if !Status::ok(&raw const status) {
                <Self as ReportBadSeed<U, N>>::report_bad_seed(this, seed, &raw const status);
                continue;
            }
            VectorCopyableAnyAllocator::push_back_move_move_6(
                &raw mut (*this).base.seeds,
                optional_2::<CopyableAny, OptionalMoveBaseCopyableAny>::deref_mut_6(&raw mut corpus_value),
            );
        }
        Self::construct_move::<W, X, Y, Z, T2, T2_2, T2_3, T2_4, T2_5, T2_6>(ret, this);
    }

    #[inline]
    pub unsafe fn seeds_2(ret: *mut VectorCopyableAnyAllocator, this: *const Self) {
        VectorCopyableAnyAllocator::construct_copy_vector_2(ret, &raw const (*this).base.seeds);
    }
}

pub type RegistrationWasmOpcodeDefaultRegistrationBaseFloat32 = RegistrationDefaultRegistrationBase<
    Float32CrossCompilerDeterminismTest,
    rt::MemberFn,
    DefaultRegistrationBaseFloat32,
>;

pub type RegistrationWasmOpcodeRegistrationWithDomainsBaseFloat32 =
    Registration<Float32CrossCompilerDeterminismTest, rt::MemberFn, RegistrationWithDomainsBaseFloat32>;

pub type RegistrationWasmOpcodeRegistrationWithDomainsBaseRegistrationWithSeedsBaseFloat32 = Registration<
    Float32CrossCompilerDeterminismTest,
    rt::MemberFn,
    RegistrationWithSeedsBase<RegistrationWithDomainsBaseFloat32>,
>;

pub type RegistrationSimd128ArrayDefaultRegistrationBase = RegistrationDefaultRegistrationBase<
    SimdCrossCompilerDeterminismTest,
    rt::MemberFn,
    DefaultRegistrationBaseSimd128Simd128,
>;

pub type RegistrationSimd128ArrayRegistrationWithDomainsBase =
    Registration<SimdCrossCompilerDeterminismTest, rt::MemberFn, RegistrationWithDomainsBaseSimd128Simd128>;

pub type RegistrationWasmOpcodeDefaultRegistrationBaseI32 = RegistrationDefaultRegistrationBase<
    SimdCrossCompilerDeterminismTest,
    rt::MemberFn,
    DefaultRegistrationBaseSimd128WasmOpcode,
>;

pub type RegistrationWasmOpcodeRegistrationWithDomainsBaseI32 =
    Registration<SimdCrossCompilerDeterminismTest, rt::MemberFn, RegistrationWithDomainsBaseSimd128WasmOpcode>;

pub type RegistrationWasmOpcodeRegistrationWithDomainsBaseRegistrationWithSeedsBaseI32 = Registration<
    SimdCrossCompilerDeterminismTest,
    rt::MemberFn,
    RegistrationWithSeedsBase<RegistrationWithDomainsBaseSimd128WasmOpcode>,
>;

pub type RegistrationWasmOpcodeDefaultRegistrationBaseSimd128 = RegistrationDefaultRegistrationBase<
    SimdCrossCompilerDeterminismTest,
    rt::MemberFn,
    DefaultRegistrationBaseFuzzBinopOp,
>;

pub type RegistrationWasmOpcodeRegistrationWithDomainsBaseSimd128 =
    Registration<SimdCrossCompilerDeterminismTest, rt::MemberFn, RegistrationWithDomainsBaseFuzzBinopOp>;

pub type RegistrationWasmOpcodeDefaultRegistrationBaseWasmOpcodeSimd128 =
    RegistrationDefaultRegistrationBase<SimdCrossCompilerDeterminismTest, rt::MemberFn, DefaultRegistrationBaseU8Array>;

pub type RegistrationWasmOpcodeRegistrationWithDomainsBaseWasmOpcodeSimd128 =
    Registration<SimdCrossCompilerDeterminismTest, rt::MemberFn, RegistrationWithDomainsBaseU8Array>;

pub type RegistrationWasmOpcodeDefaultRegistrationBaseWasmOpcodeWasmOpcode =
    RegistrationDefaultRegistrationBase<SimdCrossCompilerDeterminismTest, rt::MemberFn, DefaultRegistrationBaseI32>;

pub type RegistrationWasmOpcodeRegistrationWithDomainsBaseWasmOpcodeWasmOpcode =
    Registration<SimdCrossCompilerDeterminismTest, rt::MemberFn, RegistrationWithDomainsBaseI32>;

pub type RegistrationWasmOpcodeRegistrationWithDomainsBaseRegistrationWithSeedsBaseWasmOpcode = Registration<
    SimdCrossCompilerDeterminismTest,
    rt::MemberFn,
    RegistrationWithSeedsBase<RegistrationWithDomainsBaseI32>,
>;

pub type RegistrationModuleVectorDefaultRegistrationBase = RegistrationDefaultRegistrationBase<
    TypeCanonicalizerTest,
    rt::MemberFn,
    DefaultRegistrationBase_2<VectorModuleAllocator>,
>;

pub type RegistrationModuleVectorRegistrationWithDomainsBase =
    Registration<TypeCanonicalizerTest, rt::MemberFn, RegistrationWithDomainsBase_4<VectorModuleAllocator>>;

pub type RegistrationI32DefaultRegistrationBaseU8 =
    RegistrationDefaultRegistrationBase<ModuleGenerationTest, rt::MemberFn, DefaultRegistrationBaseU8Allocator>;

pub type RegistrationI32RegistrationWithDomainsBaseU8 =
    Registration<ModuleGenerationTest, rt::MemberFn, RegistrationWithDomainsBaseU8Allocator>;

pub type RegistrationI32DefaultRegistrationBaseBool =
    RegistrationDefaultRegistrationBase<ModuleGenerationTest, rt::MemberFn, DefaultRegistrationBaseU8>;

pub type RegistrationI32RegistrationWithDomainsBaseBool =
    Registration<ModuleGenerationTest, rt::MemberFn, RegistrationWithDomainsBaseU8>;

pub type RegistrationI32RegistrationWithDomainsBaseRegistrationWithSeedsBase =
    Registration<ModuleGenerationTest, rt::MemberFn, RegistrationWithSeedsBase<RegistrationWithDomainsBaseU8>>;

impl<Fixture: Copy, TargetFunction: Copy, T: Copy, U: Copy>
    RegistrationDefaultRegistrationBase<Fixture, TargetFunction, DefaultRegistrationBase_4<T, U>>
{
    /// Registers domains for a property function as a `tuple_of` individual
    /// domains. This is useful when the domains are specified indirectly, e.g.,
    /// when they are returned from a helper function. For example:
    ///
    /// auto StringAndIndex(int size) {
    ///   return tuple_of(String().with_size(size), in_range(0, size - 1));
    /// }
    ///
    /// void MyProperty(std::string s, int i) { ... }
    /// FUZZ_TEST(MySuite, MyProperty).with_domains(StringAndIndex(10));
    #[inline]
    pub unsafe fn with_domains_2<NewDomains0: Copy, NewDomains1: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        ret: *mut Registration<Fixture, TargetFunction, RegistrationWithDomainsBase_3<T, U>>,
        this: *mut Self,
        domain: *mut AggregateOfImpl<
            tuple_2<T, U>,
            { RequireCustomCorpusType::No as i32 },
            NewDomains0,
            NewDomains1,
            V,
            W,
        >,
    ) where
        unique_ptr<TypedDomainConceptVtable<tuple_2<T, U>>, default_delete<TypedDomainConceptVtable<tuple_2<T, U>>>>:
            rt::Destroy,
        unique_ptr<
            DomainModel<
                AggregateOfImpl<tuple_2<T, U>, { RequireCustomCorpusType::No as i32 }, NewDomains0, NewDomains1, V, W>,
                tuple_2<T, U>,
            >,
            default_delete<
                DomainModel<
                    AggregateOfImpl<
                        tuple_2<T, U>,
                        { RequireCustomCorpusType::No as i32 },
                        NewDomains0,
                        NewDomains1,
                        V,
                        W,
                    >,
                    tuple_2<T, U>,
                >,
            >,
        >: rt::Destroy,
        RegistrationWithDomainsBase_3<T, U>: rt::Destroy,
        DomainModel<
            AggregateOfImpl<tuple_2<T, U>, { RequireCustomCorpusType::No as i32 }, NewDomains0, NewDomains1, V, W>,
            tuple_2<T, U>,
        >: TypedClone<tuple_2<T, U>>
            + Construct_2<
                AggregateOfImpl<tuple_2<T, U>, { RequireCustomCorpusType::No as i32 }, NewDomains0, NewDomains1, V, W>,
            >,
    {
        {
            rt::temp!(t, BasicTestInfo);
            rt::temp!(t_2, RegistrationWithDomainsBase_3<T, U>);
            BasicTestInfo::construct_move(t.p(), &raw mut (*this).test_info);
            Registration::<Fixture, TargetFunction, RegistrationWithDomainsBase_3<T, U>>::construct::<
                X,
                Y,
                NewDomains0,
                NewDomains1,
                V,
                W,
                (),
                (),
                (),
                (),
            >(ret, t.live(), (*this).target_function, {
                *t_2.p() = RegistrationWithDomainsBase_3::<T, U> {
                    domains: Domain::<tuple_2<T, U>>::new::<
                        DomainBase<
                            AggregateOfImpl<
                                tuple_2<T, U>,
                                { RequireCustomCorpusType::No as i32 },
                                NewDomains0,
                                NewDomains1,
                                V,
                                W,
                            >,
                            tuple_2<T, U>,
                            tuple_2<V, W>,
                            vector<tuple_2<V, W>, allocator<tuple_2<V, W>>>,
                            vector<tuple_2<T, U>, allocator<tuple_2<T, U>>>,
                        >,
                        AggregateOfImpl<
                            tuple_2<T, U>,
                            { RequireCustomCorpusType::No as i32 },
                            NewDomains0,
                            NewDomains1,
                            V,
                            W,
                        >,
                    >(
                        domain
                            as *mut DomainBase<
                                AggregateOfImpl<
                                    tuple_2<T, U>,
                                    { RequireCustomCorpusType::No as i32 },
                                    NewDomains0,
                                    NewDomains1,
                                    V,
                                    W,
                                >,
                                tuple_2<T, U>,
                                tuple_2<V, W>,
                                vector<tuple_2<V, W>, allocator<tuple_2<V, W>>>,
                                vector<tuple_2<T, U>, allocator<tuple_2<T, U>>>,
                            >,
                    ),
                    _of: std::marker::PhantomData,
                };
                t_2.live()
            });
        }
    }

    /// Registers a domain for each parameter of the property function. This is the
    /// recommended approach when domains are explicitly listed as part of the fuzz
    /// test definition. For example:
    ///
    /// void MyProperty(std::string s, int n) { ... }
    /// FUZZ_TEST(MySuite, MyProperty).with_domains(String(), Positive<int>());
    #[inline]
    pub unsafe fn with_domains_move_2<NewDomains0: Copy, NewDomains1: Copy, V: Copy, W: Copy>(
        ret: *mut Registration<Fixture, TargetFunction, RegistrationWithDomainsBase_3<T, U>>,
        this: *mut Self,
        domains: *mut NewDomains0,
        domains_2: *mut NewDomains1,
    ) where
        DomainModel<
            AggregateOfImpl<tuple_2<T, U>, { RequireCustomCorpusType::No as i32 }, NewDomains0, NewDomains1, V, W>,
            tuple_2<T, U>,
        >: rt::Destroy
            + Construct<
                AggregateOfImpl<tuple_2<T, U>, { RequireCustomCorpusType::No as i32 }, NewDomains0, NewDomains1, V, W>,
            > + TypedClone<tuple_2<T, U>>
            + Construct_2<
                AggregateOfImpl<tuple_2<T, U>, { RequireCustomCorpusType::No as i32 }, NewDomains0, NewDomains1, V, W>,
            >,
        NewDomains0: rt::Destroy + ConstructCopy<*mut NewDomains0, 0, (), (), (), (), (), (), (), (), (), (), 0>,
        NewDomains1: rt::Destroy + ConstructCopy<*mut NewDomains1, 0, (), (), (), (), (), (), (), (), (), (), 0>,
        unique_ptr<TypedDomainConceptVtable<tuple_2<T, U>>, default_delete<TypedDomainConceptVtable<tuple_2<T, U>>>>:
            rt::Destroy,
        unique_ptr<
            DomainModel<
                AggregateOfImpl<tuple_2<T, U>, { RequireCustomCorpusType::No as i32 }, NewDomains0, NewDomains1, V, W>,
                tuple_2<T, U>,
            >,
            default_delete<
                DomainModel<
                    AggregateOfImpl<
                        tuple_2<T, U>,
                        { RequireCustomCorpusType::No as i32 },
                        NewDomains0,
                        NewDomains1,
                        V,
                        W,
                    >,
                    tuple_2<T, U>,
                >,
            >,
        >: rt::Destroy,
        RegistrationWithDomainsBase_3<T, U>: rt::Destroy,
        AggregateOfImpl<tuple_2<T, U>, { RequireCustomCorpusType::No as i32 }, NewDomains0, NewDomains1, V, W>:
            rt::Destroy,
        __policy_func<unsafe fn(*mut vector<tuple_2<T, U>, allocator<tuple_2<T, U>>>, *const __policy_storage)>: New,
    {
        {
            rt::temp!(t, NewDomains0);
            rt::temp!(t_2, NewDomains1);
            rt::temp!(
                t_3,
                AggregateOfImpl<tuple_2<T, U>, { RequireCustomCorpusType::No as i32 }, NewDomains0, NewDomains1, V, W>
            );
            tuple_of_2::<T, U, NewDomains0, NewDomains1, V, W>(
                t_3.p(),
                {
                    <NewDomains0 as ConstructCopy<*mut NewDomains0, 0, (), (), (), (), (), (), (), (), (), (), 0>>::construct_copy(t.p(), domains);
                    t.live()
                },
                {
                    <NewDomains1 as ConstructCopy<*mut NewDomains1, 0, (), (), (), (), (), (), (), (), (), (), 0>>::construct_copy(t_2.p(), domains_2);
                    t_2.live()
                },
            );
            Self::with_domains_2::<
                NewDomains0,
                NewDomains1,
                V,
                W,
                unsafe fn(*mut tuple_2<T, U>, *mut TypedDomainConceptVtable<tuple_2<T, U>>, BitGenRef),
                unsafe fn(*mut tuple_2<T, U>, *const TypedDomainConceptVtable<tuple_2<T, U>>, *const CopyableAny),
            >(ret, this, t_3.live());
        }
    }
}

impl<Fixture: Copy, T: Copy> RegistrationDefaultRegistrationBase<Fixture, rt::MemberFn, DefaultRegistrationBase_2<T>> {
    #[inline]
    pub unsafe fn with_domains_tuple_aggregate_of_impl<NewDomains0: Copy, U: Copy>(
        ret: *mut Registration<Fixture, rt::MemberFn, RegistrationWithDomainsBase_4<T>>,
        this: *mut Self,
        domain: *mut AggregateOfImpl_2<tuple<T>, { RequireCustomCorpusType::No as i32 }, NewDomains0, U>,
    ) where
        unique_ptr<
            DomainModel<AggregateOfImpl_2<tuple<T>, { RequireCustomCorpusType::No as i32 }, NewDomains0, U>, tuple<T>>,
            default_delete<
                DomainModel<
                    AggregateOfImpl_2<tuple<T>, { RequireCustomCorpusType::No as i32 }, NewDomains0, U>,
                    tuple<T>,
                >,
            >,
        >: rt::Destroy,
        RegistrationWithDomainsBase_4<T>: rt::Destroy,
        Domain<tuple<T>>: ConstructCopy<*const Domain<tuple<T>>, 0, (), (), (), (), (), (), (), (), (), (), 0>,
        DomainModel<AggregateOfImpl_2<tuple<T>, { RequireCustomCorpusType::No as i32 }, NewDomains0, U>, tuple<T>>:
            Construct_2<AggregateOfImpl_2<tuple<T>, { RequireCustomCorpusType::No as i32 }, NewDomains0, U>>,
    {
        {
            rt::temp!(t, BasicTestInfo);
            rt::temp!(t_2, RegistrationWithDomainsBase_4<T>);
            BasicTestInfo::construct_move(t.p(), &raw mut (*this).test_info);
            Registration::<Fixture, rt::MemberFn, RegistrationWithDomainsBase_4<T>>::construct::<
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
            >(ret, t.live(), (*this).target_function, {
                *t_2.p() = RegistrationWithDomainsBase_4::<T> {
                    domains: Domain::<tuple<T>>::new::<
                        DomainBase<
                            AggregateOfImpl_2<tuple<T>, { RequireCustomCorpusType::No as i32 }, NewDomains0, U>,
                            tuple<T>,
                            tuple<U>,
                            vector<tuple<U>, allocator<tuple<U>>>,
                            vector<tuple<T>, allocator<tuple<T>>>,
                        >,
                        AggregateOfImpl_2<tuple<T>, { RequireCustomCorpusType::No as i32 }, NewDomains0, U>,
                    >(
                        domain
                            as *mut DomainBase<
                                AggregateOfImpl_2<tuple<T>, { RequireCustomCorpusType::No as i32 }, NewDomains0, U>,
                                tuple<T>,
                                tuple<U>,
                                vector<tuple<U>, allocator<tuple<U>>>,
                                vector<tuple<T>, allocator<tuple<T>>>,
                            >,
                    ),
                    _of: std::marker::PhantomData,
                };
                t_2.live()
            });
        }
    }

    #[inline]
    pub unsafe fn with_domains_move<NewDomains0: Copy, U: Copy>(
        ret: *mut Registration<Fixture, rt::MemberFn, RegistrationWithDomainsBase_4<T>>,
        this: *mut Self,
        domains: *mut NewDomains0,
    ) where
        DomainModel<AggregateOfImpl_2<tuple<T>, { RequireCustomCorpusType::No as i32 }, NewDomains0, U>, tuple<T>>:
            rt::Destroy
                + Construct<AggregateOfImpl_2<tuple<T>, { RequireCustomCorpusType::No as i32 }, NewDomains0, U>>
                + Construct_2<AggregateOfImpl_2<tuple<T>, { RequireCustomCorpusType::No as i32 }, NewDomains0, U>>,
        NewDomains0: rt::Destroy + ConstructCopy<*mut NewDomains0, 0, (), (), (), (), (), (), (), (), (), (), 0>,
        unique_ptr<
            DomainModel<AggregateOfImpl_2<tuple<T>, { RequireCustomCorpusType::No as i32 }, NewDomains0, U>, tuple<T>>,
            default_delete<
                DomainModel<
                    AggregateOfImpl_2<tuple<T>, { RequireCustomCorpusType::No as i32 }, NewDomains0, U>,
                    tuple<T>,
                >,
            >,
        >: rt::Destroy,
        RegistrationWithDomainsBase_4<T>: rt::Destroy,
        AggregateOfImpl_2<tuple<T>, { RequireCustomCorpusType::No as i32 }, NewDomains0, U>: rt::Destroy,
        __policy_func<unsafe fn(*mut vector<tuple<T>, allocator<tuple<T>>>, *const __policy_storage)>: New,
        Domain<tuple<T>>: ConstructCopy<*const Domain<tuple<T>>, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        {
            rt::temp!(t, NewDomains0);
            rt::temp!(t_2, AggregateOfImpl_2<tuple<T>, { RequireCustomCorpusType::No as i32 }, NewDomains0, U>);
            tuple_of::<T, NewDomains0, U>(t_2.p(), {
                <NewDomains0 as ConstructCopy<*mut NewDomains0, 0, (), (), (), (), (), (), (), (), (), (), 0>>::construct_copy(t.p(), domains);
                t.live()
            });
            Self::with_domains_tuple_aggregate_of_impl::<NewDomains0, U>(ret, this, t_2.live());
        }
    }
}

impl<Fixture: Copy, T: Copy, U: Copy, V: Copy>
    RegistrationDefaultRegistrationBase<Fixture, rt::MemberFn, DefaultRegistrationBase<T, U, V>>
{
    #[inline]
    pub unsafe fn with_domains_tuple_aggregate_of_impl_2<
        NewDomains0: Copy,
        NewDomains1: Copy,
        NewDomains2: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
    >(
        ret: *mut Registration<Fixture, rt::MemberFn, RegistrationWithDomainsBase_2<T, U, V>>,
        this: *mut Self,
        domain: *mut AggregateOfImpl_4<
            tuple_3<T, U, V>,
            { RequireCustomCorpusType::No as i32 },
            NewDomains0,
            NewDomains1,
            NewDomains2,
            W,
            X,
            Y,
        >,
    ) where
        unique_ptr<
            TypedDomainConceptVtable<tuple_3<T, U, V>>,
            default_delete<TypedDomainConceptVtable<tuple_3<T, U, V>>>,
        >: rt::Destroy,
        unique_ptr<
            DomainModel<
                AggregateOfImpl_4<
                    tuple_3<T, U, V>,
                    { RequireCustomCorpusType::No as i32 },
                    NewDomains0,
                    NewDomains1,
                    NewDomains2,
                    W,
                    X,
                    Y,
                >,
                tuple_3<T, U, V>,
            >,
            default_delete<
                DomainModel<
                    AggregateOfImpl_4<
                        tuple_3<T, U, V>,
                        { RequireCustomCorpusType::No as i32 },
                        NewDomains0,
                        NewDomains1,
                        NewDomains2,
                        W,
                        X,
                        Y,
                    >,
                    tuple_3<T, U, V>,
                >,
            >,
        >: rt::Destroy,
        RegistrationWithDomainsBase_2<T, U, V>: rt::Destroy,
        DomainModel<
            AggregateOfImpl_4<
                tuple_3<T, U, V>,
                { RequireCustomCorpusType::No as i32 },
                NewDomains0,
                NewDomains1,
                NewDomains2,
                W,
                X,
                Y,
            >,
            tuple_3<T, U, V>,
        >: TypedClone<tuple_3<T, U, V>>
            + Construct_2<
                AggregateOfImpl_4<
                    tuple_3<T, U, V>,
                    { RequireCustomCorpusType::No as i32 },
                    NewDomains0,
                    NewDomains1,
                    NewDomains2,
                    W,
                    X,
                    Y,
                >,
            >,
    {
        {
            rt::temp!(t, BasicTestInfo);
            rt::temp!(t_2, RegistrationWithDomainsBase_2<T, U, V>);
            BasicTestInfo::construct_move(t.p(), &raw mut (*this).test_info);
            Registration::<Fixture, rt::MemberFn, RegistrationWithDomainsBase_2<T, U, V>>::construct::<
                Z,
                T2,
                NewDomains0,
                NewDomains1,
                NewDomains2,
                W,
                X,
                Y,
                (),
                (),
            >(ret, t.live(), (*this).target_function, {
                *t_2.p() = RegistrationWithDomainsBase_2::<T, U, V> {
                    domains: Domain::<tuple_3<T, U, V>>::new::<
                        DomainBase<
                            AggregateOfImpl_4<
                                tuple_3<T, U, V>,
                                { RequireCustomCorpusType::No as i32 },
                                NewDomains0,
                                NewDomains1,
                                NewDomains2,
                                W,
                                X,
                                Y,
                            >,
                            tuple_3<T, U, V>,
                            tuple_3<W, X, Y>,
                            vector<tuple_3<W, X, Y>, allocator<tuple_3<W, X, Y>>>,
                            vector<tuple_3<T, U, V>, allocator<tuple_3<T, U, V>>>,
                        >,
                        AggregateOfImpl_4<
                            tuple_3<T, U, V>,
                            { RequireCustomCorpusType::No as i32 },
                            NewDomains0,
                            NewDomains1,
                            NewDomains2,
                            W,
                            X,
                            Y,
                        >,
                    >(
                        domain
                            as *mut DomainBase<
                                AggregateOfImpl_4<
                                    tuple_3<T, U, V>,
                                    { RequireCustomCorpusType::No as i32 },
                                    NewDomains0,
                                    NewDomains1,
                                    NewDomains2,
                                    W,
                                    X,
                                    Y,
                                >,
                                tuple_3<T, U, V>,
                                tuple_3<W, X, Y>,
                                vector<tuple_3<W, X, Y>, allocator<tuple_3<W, X, Y>>>,
                                vector<tuple_3<T, U, V>, allocator<tuple_3<T, U, V>>>,
                            >,
                    ),
                    _of: std::marker::PhantomData,
                };
                t_2.live()
            });
        }
    }

    #[inline]
    pub unsafe fn with_domains_move_domain<NewDomains0: Copy, W: Copy, X: Copy, Y: Copy>(
        ret: *mut Registration<Fixture, rt::MemberFn, RegistrationWithDomainsBase_2<T, U, V>>,
        this: *mut Self,
        domains: *mut NewDomains0,
        domains_2: *mut Domain<U>,
        domains_3: *mut Domain<V>,
    ) where
        DomainModel<
            AggregateOfImpl_4<
                tuple_3<T, U, V>,
                { RequireCustomCorpusType::No as i32 },
                NewDomains0,
                Domain<U>,
                Domain<V>,
                W,
            >,
            tuple_3<T, U, V>,
        >: rt::Destroy
            + Construct<
                AggregateOfImpl_4<
                    tuple_3<T, U, V>,
                    { RequireCustomCorpusType::No as i32 },
                    NewDomains0,
                    Domain<U>,
                    Domain<V>,
                    W,
                >,
            > + TypedClone<tuple_3<T, U, V>>
            + Construct_2<
                AggregateOfImpl_4<
                    tuple_3<T, U, V>,
                    { RequireCustomCorpusType::No as i32 },
                    NewDomains0,
                    Domain<U>,
                    Domain<V>,
                    W,
                >,
            >,
        NewDomains0: rt::Destroy + modules_fuzztest::New<*mut NewDomains0, false, (), (), (), false>,
        Domain<U>: rt::Destroy + ConstructCopy<*const Domain<U>, 0, (), (), (), (), (), (), (), (), (), (), 0>,
        Domain<V>: rt::Destroy + ConstructCopy<*const Domain<V>, 0, (), (), (), (), (), (), (), (), (), (), 0>,
        unique_ptr<
            TypedDomainConceptVtable<tuple_3<T, U, V>>,
            default_delete<TypedDomainConceptVtable<tuple_3<T, U, V>>>,
        >: rt::Destroy,
        unique_ptr<
            DomainModel<
                AggregateOfImpl_4<
                    tuple_3<T, U, V>,
                    { RequireCustomCorpusType::No as i32 },
                    NewDomains0,
                    Domain<U>,
                    Domain<V>,
                    W,
                >,
                tuple_3<T, U, V>,
            >,
            default_delete<
                DomainModel<
                    AggregateOfImpl_4<
                        tuple_3<T, U, V>,
                        { RequireCustomCorpusType::No as i32 },
                        NewDomains0,
                        Domain<U>,
                        Domain<V>,
                        W,
                    >,
                    tuple_3<T, U, V>,
                >,
            >,
        >: rt::Destroy,
        RegistrationWithDomainsBase_2<T, U, V>: rt::Destroy,
        AggregateOfImpl_4<
            tuple_3<T, U, V>,
            { RequireCustomCorpusType::No as i32 },
            NewDomains0,
            Domain<U>,
            Domain<V>,
            W,
        >: rt::Destroy,
        __policy_func<unsafe fn(*mut vector<tuple_3<T, U, V>, allocator<tuple_3<T, U, V>>>, *const __policy_storage)>:
            New,
        tuple_3<NewDomains0, Domain<U>, Domain<V>>:
            crate::lib::tuple::Construct<*mut NewDomains0, *mut Domain<U>, Domain<V>>,
    {
        {
            rt::temp!(t, NewDomains0);
            rt::temp!(t_2, Domain<U>);
            rt::temp!(t_3, Domain<V>);
            rt::temp!(
                t_4,
                AggregateOfImpl_4<
                    tuple_3<T, U, V>,
                    { RequireCustomCorpusType::No as i32 },
                    NewDomains0,
                    Domain<U>,
                    Domain<V>,
                    W,
                >
            );
            tuple_of_domain::<T, U, V, NewDomains0, W>(
                t_4.p(),
                {
                    *t.p() = <NewDomains0 as modules_fuzztest::New<*mut NewDomains0, false, (), (), (), false>>::new(
                        domains,
                    );
                    t.live()
                },
                {
                    <Domain<U> as ConstructCopy<*const Domain<U>, 0, (), (), (), (), (), (), (), (), (), (), 0>>::construct_copy(t_2.p(), domains_2);
                    t_2.live()
                },
                {
                    <Domain<V> as ConstructCopy<*const Domain<V>, 0, (), (), (), (), (), (), (), (), (), (), 0>>::construct_copy(t_3.p(), domains_3);
                    t_3.live()
                },
            );
            Self::with_domains_tuple_aggregate_of_impl_2::<
                NewDomains0,
                Domain<U>,
                Domain<V>,
                W,
                CopyableAny,
                CopyableAny,
                X,
                Y,
            >(ret, this, t_4.live());
        }
    }
}

impl<Fixture: Copy, T: Copy, U: Copy, V: Copy, W: Copy>
    RegistrationDefaultRegistrationBase<Fixture, rt::MemberFn, DefaultRegistrationBase_3<T, U, V, W>>
{
    #[inline]
    pub unsafe fn with_domains<
        NewDomains0: Copy,
        NewDomains1: Copy,
        NewDomains2: Copy,
        NewDomains3: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        T2_3: Copy,
    >(
        ret: *mut Registration<Fixture, rt::MemberFn, RegistrationWithDomainsBase<T, U, V, W>>,
        this: *mut Self,
        domain: *mut AggregateOfImpl_3<
            tuple_4<T, U, V, W>,
            { RequireCustomCorpusType::No as i32 },
            NewDomains0,
            NewDomains1,
            NewDomains2,
            NewDomains3,
            tuple_4<X, Y, Z, T2>,
        >,
    ) where
        unique_ptr<
            TypedDomainConceptVtable<tuple_4<T, U, V, W>>,
            default_delete<TypedDomainConceptVtable<tuple_4<T, U, V, W>>>,
        >: rt::Destroy,
        unique_ptr<
            DomainModel<
                AggregateOfImpl_3<
                    tuple_4<T, U, V, W>,
                    { RequireCustomCorpusType::No as i32 },
                    NewDomains0,
                    NewDomains1,
                    NewDomains2,
                    NewDomains3,
                    tuple_4<X, Y, Z, T2>,
                >,
                tuple_4<T, U, V, W>,
            >,
            default_delete<
                DomainModel<
                    AggregateOfImpl_3<
                        tuple_4<T, U, V, W>,
                        { RequireCustomCorpusType::No as i32 },
                        NewDomains0,
                        NewDomains1,
                        NewDomains2,
                        NewDomains3,
                        tuple_4<X, Y, Z, T2>,
                    >,
                    tuple_4<T, U, V, W>,
                >,
            >,
        >: rt::Destroy,
        RegistrationWithDomainsBase<T, U, V, W>: rt::Destroy,
        DomainModel<
            AggregateOfImpl_3<
                tuple_4<T, U, V, W>,
                { RequireCustomCorpusType::No as i32 },
                NewDomains0,
                NewDomains1,
                NewDomains2,
                NewDomains3,
                tuple_4<X, Y, Z, T2>,
            >,
            tuple_4<T, U, V, W>,
        >: TypedClone<tuple_4<T, U, V, W>>
            + Construct_2<
                AggregateOfImpl_3<
                    tuple_4<T, U, V, W>,
                    { RequireCustomCorpusType::No as i32 },
                    NewDomains0,
                    NewDomains1,
                    NewDomains2,
                    NewDomains3,
                    tuple_4<X, Y, Z, T2>,
                >,
            >,
    {
        {
            rt::temp!(t, BasicTestInfo);
            rt::temp!(t_2, RegistrationWithDomainsBase<T, U, V, W>);
            BasicTestInfo::construct_move(t.p(), &raw mut (*this).test_info);
            Registration::<Fixture, rt::MemberFn, RegistrationWithDomainsBase<T, U, V, W>>::construct::<
                T2_2,
                T2_3,
                NewDomains0,
                NewDomains1,
                NewDomains2,
                NewDomains3,
                X,
                Y,
                Z,
                T2,
            >(ret, t.live(), (*this).target_function, {
                *t_2.p() = RegistrationWithDomainsBase::<T, U, V, W> {
                    domains: Domain::<tuple_4<T, U, V, W>>::new::<
                        DomainBase<
                            AggregateOfImpl_3<
                                tuple_4<T, U, V, W>,
                                { RequireCustomCorpusType::No as i32 },
                                NewDomains0,
                                NewDomains1,
                                NewDomains2,
                                NewDomains3,
                                tuple_4<X, Y, Z, T2>,
                            >,
                            tuple_4<T, U, V, W>,
                            tuple_4<X, Y, Z, T2>,
                            vector<tuple_4<X, Y, Z, T2>, allocator<tuple_4<X, Y, Z, T2>>>,
                            vector<tuple_4<T, U, V, W>, allocator<tuple_4<T, U, V, W>>>,
                        >,
                        AggregateOfImpl_3<
                            tuple_4<T, U, V, W>,
                            { RequireCustomCorpusType::No as i32 },
                            NewDomains0,
                            NewDomains1,
                            NewDomains2,
                            NewDomains3,
                            tuple_4<X, Y, Z, T2>,
                        >,
                    >(
                        domain
                            as *mut DomainBase<
                                AggregateOfImpl_3<
                                    tuple_4<T, U, V, W>,
                                    { RequireCustomCorpusType::No as i32 },
                                    NewDomains0,
                                    NewDomains1,
                                    NewDomains2,
                                    NewDomains3,
                                    tuple_4<X, Y, Z, T2>,
                                >,
                                tuple_4<T, U, V, W>,
                                tuple_4<X, Y, Z, T2>,
                                vector<tuple_4<X, Y, Z, T2>, allocator<tuple_4<X, Y, Z, T2>>>,
                                vector<tuple_4<T, U, V, W>, allocator<tuple_4<T, U, V, W>>>,
                            >,
                    ),
                    _of: std::marker::PhantomData,
                };
                t_2.live()
            });
        }
    }
}

impl RegistrationWasmOpcodeDefaultRegistrationBaseWasmOpcodeSimd128 {
    #[inline]
    pub unsafe fn with_domains_simd128(
        ret: *mut RegistrationWasmOpcodeRegistrationWithDomainsBaseWasmOpcodeSimd128,
        this: *mut Self,
        domain: *mut AggregateOfImplWasmOpcodeSimd128,
    ) {
        {
            rt::temp!(t, BasicTestInfo);
            rt::temp!(t_2, RegistrationWithDomainsBaseU8Array);
            BasicTestInfo::construct_move(t.p(), &raw mut (*this).test_info);
            RegistrationWasmOpcodeRegistrationWithDomainsBaseWasmOpcodeSimd128::construct::<
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
            >(ret, t.live(), (*this).target_function, {
                *t_2.p() = RegistrationWithDomainsBaseU8Array {
                    domains: Domain::<TupleWasmOpcodeSimd128Simd128>::new::<
                        DomainBaseWasmOpcodeTupleAggregateOfImplSimd128,
                        AggregateOfImplWasmOpcodeSimd128,
                    >(domain as *mut DomainBaseWasmOpcodeTupleAggregateOfImplSimd128),
                };
                t_2.live()
            });
        }
    }

    #[inline]
    pub unsafe fn with_domains_move_i32_in_range_impl(
        ret: *mut RegistrationWasmOpcodeRegistrationWithDomainsBaseWasmOpcodeSimd128,
        this: *mut Self,
        domains: *mut ElementOfImplWasmOpcode,
        domains_2: *mut ElementOfImplWasmOpcode,
        domains_3: *mut ElementOfImplWasmOpcode,
        domains_4: *mut AggregateOfImplSimd128DomainSimd128Domain,
        domains_5: *mut AggregateOfImplU8InRangeImpl,
        domains_6: *mut AggregateOfImplU8InRangeImpl,
        domains_7: *mut AggregateOfImplU8InRangeImpl,
        domains_8: *mut AggregateOfImplU8InRangeImpl,
        domains_9: *mut AggregateOfImplU8InRangeImpl,
        domains_10: *mut AggregateOfImplU8InRangeImpl,
        domains_11: *mut InRangeImpl<i32>,
        domains_12: *mut ArbitraryImplBool,
    ) {
        {
            rt::temp!(t, ElementOfImplWasmOpcode);
            rt::temp!(t_10, ElementOfImplWasmOpcode);
            rt::temp!(t_11, ElementOfImplWasmOpcode);
            rt::temp!(t_2, AggregateOfImplSimd128DomainSimd128Domain);
            rt::temp!(t_3, AggregateOfImplU8InRangeImpl);
            rt::temp!(t_4, AggregateOfImplU8InRangeImpl);
            rt::temp!(t_5, AggregateOfImplU8InRangeImpl);
            rt::temp!(t_6, AggregateOfImplU8InRangeImpl);
            rt::temp!(t_7, AggregateOfImplU8InRangeImpl);
            rt::temp!(t_8, AggregateOfImplU8InRangeImpl);
            rt::temp!(t_9, InRangeImpl<i32>);
            rt::temp!(t_12, ArbitraryImplBool);
            rt::temp!(t_13, AggregateOfImplWasmOpcodeSimd128);
            tuple_of_u8_array_aggregate_of_impl(
                t_13.p(),
                {
                    *t.p() = ElementOfImplWasmOpcode::new_move(domains);
                    t.live()
                },
                {
                    *t_10.p() = ElementOfImplWasmOpcode::new_move(domains_2);
                    t_10.live()
                },
                {
                    *t_11.p() = ElementOfImplWasmOpcode::new_move(domains_3);
                    t_11.live()
                },
                {
                    AggregateOfImplSimd128DomainSimd128Domain::construct_move(t_2.p(), domains_4);
                    t_2.live()
                },
                {
                    AggregateOfImplU8InRangeImpl::construct_move(t_3.p(), domains_5);
                    t_3.live()
                },
                {
                    AggregateOfImplU8InRangeImpl::construct_move(t_4.p(), domains_6);
                    t_4.live()
                },
                {
                    AggregateOfImplU8InRangeImpl::construct_move(t_5.p(), domains_7);
                    t_5.live()
                },
                {
                    AggregateOfImplU8InRangeImpl::construct_move(t_6.p(), domains_8);
                    t_6.live()
                },
                {
                    AggregateOfImplU8InRangeImpl::construct_move(t_7.p(), domains_9);
                    t_7.live()
                },
                {
                    AggregateOfImplU8InRangeImpl::construct_move(t_8.p(), domains_10);
                    t_8.live()
                },
                {
                    InRangeImpl::<i32>::construct_move(t_9.p(), domains_11);
                    t_9.live()
                },
                {
                    *t_12.p() = ArbitraryImplBool::new_move(domains_12);
                    t_12.live()
                },
            );
            Self::with_domains_simd128(ret, this, t_13.live());
        }
    }
}

impl RegistrationWasmOpcodeDefaultRegistrationBaseWasmOpcodeWasmOpcode {
    #[inline]
    pub unsafe fn with_domains_wasm_opcode(
        ret: *mut RegistrationWasmOpcodeRegistrationWithDomainsBaseWasmOpcodeWasmOpcode,
        this: *mut Self,
        domain: *mut AggregateOfImplWasmOpcodeWasmOpcodeElementOfImpl,
    ) {
        {
            rt::temp!(t, BasicTestInfo);
            rt::temp!(t_2, RegistrationWithDomainsBaseI32);
            BasicTestInfo::construct_move(t.p(), &raw mut (*this).test_info);
            RegistrationWasmOpcodeRegistrationWithDomainsBaseWasmOpcodeWasmOpcode::construct::<
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
            >(ret, t.live(), (*this).target_function, {
                *t_2.p() = RegistrationWithDomainsBaseI32 {
                    domains: Domain::<TupleWasmOpcodeWasmOpcodeSimd128>::new::<
                        DomainBaseWasmOpcodeTupleAggregateOfImplWasmOpcodeElementOfImpl,
                        AggregateOfImplWasmOpcodeWasmOpcodeElementOfImpl,
                    >(
                        domain as *mut DomainBaseWasmOpcodeTupleAggregateOfImplWasmOpcodeElementOfImpl
                    ),
                };
                t_2.live()
            });
        }
    }

    #[inline]
    pub unsafe fn with_domains_move_member(
        ret: *mut RegistrationWasmOpcodeRegistrationWithDomainsBaseWasmOpcodeWasmOpcode,
        this: *mut Self,
        domains: *mut ElementOfImplWasmOpcode,
        domains_2: *mut ElementOfImplWasmOpcode,
        domains_3: *mut ElementOfImplWasmOpcode,
        domains_4: *mut ElementOfImplWasmOpcode,
        domains_5: *mut AggregateOfImplSimd128DomainSimd128,
        domains_6: *mut OneOfImplI32,
        domains_7: *mut InRangeImpl<u8>,
        domains_8: *mut InRangeImpl<i32>,
        domains_9: *mut ArbitraryImplBool,
    ) {
        {
            rt::temp!(t, ElementOfImplWasmOpcode);
            rt::temp!(t_6, ElementOfImplWasmOpcode);
            rt::temp!(t_7, ElementOfImplWasmOpcode);
            rt::temp!(t_8, ElementOfImplWasmOpcode);
            rt::temp!(t_2, AggregateOfImplSimd128DomainSimd128);
            rt::temp!(t_3, OneOfImplI32);
            rt::temp!(t_4, InRangeImpl<u8>);
            rt::temp!(t_5, InRangeImpl<i32>);
            rt::temp!(t_9, ArbitraryImplBool);
            rt::temp!(t_10, AggregateOfImplWasmOpcodeWasmOpcodeElementOfImpl);
            tuple_of_i32_element_of_impl_one_of_impl(
                t_10.p(),
                {
                    *t.p() = ElementOfImplWasmOpcode::new_move(domains);
                    t.live()
                },
                {
                    *t_6.p() = ElementOfImplWasmOpcode::new_move(domains_2);
                    t_6.live()
                },
                {
                    *t_7.p() = ElementOfImplWasmOpcode::new_move(domains_3);
                    t_7.live()
                },
                {
                    *t_8.p() = ElementOfImplWasmOpcode::new_move(domains_4);
                    t_8.live()
                },
                {
                    AggregateOfImplSimd128DomainSimd128::construct_move(t_2.p(), domains_5);
                    t_2.live()
                },
                {
                    OneOfImplI32::construct_move(t_3.p(), domains_6);
                    t_3.live()
                },
                {
                    InRangeImpl::<u8>::construct_move(t_4.p(), domains_7);
                    t_4.live()
                },
                {
                    InRangeImpl::<i32>::construct_move(t_5.p(), domains_8);
                    t_5.live()
                },
                {
                    *t_9.p() = ArbitraryImplBool::new_move(domains_9);
                    t_9.live()
                },
            );
            Self::with_domains_wasm_opcode(ret, this, t_10.live());
        }
    }
}

impl RegistrationWasmOpcodeDefaultRegistrationBase {
    #[inline]
    pub unsafe fn with_domains_move_float32(
        ret: *mut RegistrationWasmOpcodeRegistrationWithDomainsBase,
        this: *mut Self,
        domains: *mut ElementOfImplWasmOpcode,
        domains_2: *mut Domain<Float32>,
    ) {
        {
            rt::temp!(t, ElementOfImplWasmOpcode);
            rt::temp!(t_2, Domain<Float32>);
            rt::temp!(t_3, AggregateOfImplWasmOpcodeWasmOpcode);
            tuple_of_float32(
                t_3.p(),
                {
                    *t.p() = ElementOfImplWasmOpcode::new_move(domains);
                    t.live()
                },
                {
                    Domain::<Float32>::construct_copy::<
                        unsafe fn(*mut TypedDomainConceptVtable<Float32>, BitGenRef) -> Float32,
                        unsafe fn(*const TypedDomainConceptVtable<Float32>, *const CopyableAny) -> Float32,
                        ReversibleMapImplArbitraryFloat32Closure,
                    >(t_2.p(), domains_2);
                    t_2.live()
                },
            );
            Self::with_domains_2::<
                ElementOfImplWasmOpcode,
                Domain<Float32>,
                ElementOfImplCorpusType,
                CopyableAny,
                unsafe fn(*mut TypedDomainConceptFloat32, BitGenRef) -> tuple_2<WasmOpcode, Float32>,
                unsafe fn(*const TypedDomainConceptFloat32, *const CopyableAny) -> tuple_2<WasmOpcode, Float32>,
            >(ret, this, t_3.live());
        }
    }
}

impl RegistrationSimd128ArrayDefaultRegistrationBase {
    #[inline]
    pub unsafe fn with_domains_move_fuzz_ext_mul_pairwise_tree(
        ret: *mut RegistrationSimd128ArrayRegistrationWithDomainsBase,
        this: *mut Self,
        domains: *mut AggregateOfImplSimd128DomainSimd128Domain,
        domains_2: *mut Domain<FuzzExtMulPairwiseTree>,
        domains_3: *mut InRangeImpl<i32>,
        domains_4: *mut ArbitraryImplBool,
    ) {
        {
            rt::temp!(t, AggregateOfImplSimd128DomainSimd128Domain);
            rt::temp!(t_2, Domain<FuzzExtMulPairwiseTree>);
            rt::temp!(t_3, InRangeImpl<i32>);
            rt::temp!(t_4, ArbitraryImplBool);
            rt::temp!(t_5, AggregateOfImplSimd128ArrayAggregateOfImpl);
            tuple_of_fuzz_ext_mul_pairwise_tree(
                t_5.p(),
                {
                    AggregateOfImplSimd128DomainSimd128Domain::construct_move(t.p(), domains);
                    t.live()
                },
                {
                    Domain::<FuzzExtMulPairwiseTree>::construct_copy_3(t_2.p(), domains_2);
                    t_2.live()
                },
                {
                    InRangeImpl::<i32>::construct_move(t_3.p(), domains_3);
                    t_3.live()
                },
                {
                    *t_4.p() = ArbitraryImplBool::new_move(domains_4);
                    t_4.live()
                },
            );
            Self::with_domains::<
                AggregateOfImplSimd128DomainSimd128Domain,
                Domain<FuzzExtMulPairwiseTree>,
                InRangeImpl<i32>,
                ArbitraryImplBool,
                TupleCopyableAnyCopyableAnyCopyableAny_2,
                CopyableAny,
                i32,
                bool,
                unsafe fn(
                    *mut TypedDomainConceptVtable<TupleFuzzExtMulPairwiseTreeSimd128>,
                    BitGenRef,
                ) -> TupleFuzzExtMulPairwiseTreeSimd128,
                unsafe fn(
                    *const TypedDomainConceptVtable<TupleFuzzExtMulPairwiseTreeSimd128>,
                    *const CopyableAny,
                ) -> TupleFuzzExtMulPairwiseTreeSimd128,
            >(ret, this, t_5.live());
        }
    }
}

impl RegistrationWasmOpcodeDefaultRegistrationBaseI32 {
    #[inline]
    pub unsafe fn with_domains_move_simd128(
        ret: *mut RegistrationWasmOpcodeRegistrationWithDomainsBaseI32,
        this: *mut Self,
        domains: *mut ElementOfImplWasmOpcode,
        domains_2: *mut AggregateOfImplSimd128Domain,
        domains_3: *mut InRangeImpl<i32>,
        domains_4: *mut ArbitraryImplBool,
    ) {
        {
            rt::temp!(t, ElementOfImplWasmOpcode);
            rt::temp!(t_2, AggregateOfImplSimd128Domain);
            rt::temp!(t_3, InRangeImpl<i32>);
            rt::temp!(t_4, ArbitraryImplBool);
            rt::temp!(t_5, AggregateOfImplWasmOpcodeBool);
            tuple_of_simd128(
                t_5.p(),
                {
                    *t.p() = ElementOfImplWasmOpcode::new_move(domains);
                    t.live()
                },
                {
                    AggregateOfImplSimd128Domain::construct_move(t_2.p(), domains_2);
                    t_2.live()
                },
                {
                    InRangeImpl::<i32>::construct_move(t_3.p(), domains_3);
                    t_3.live()
                },
                {
                    *t_4.p() = ArbitraryImplBool::new_move(domains_4);
                    t_4.live()
                },
            );
            Self::with_domains::<
                ElementOfImplWasmOpcode,
                AggregateOfImplSimd128Domain,
                InRangeImpl<i32>,
                ArbitraryImplBool,
                ElementOfImplCorpusType,
                TupleCopyableAnyCopyableAny_2,
                i32,
                bool,
                unsafe fn(
                    *mut TypedDomainConceptVtable<TupleSimd128ArraySimd128>,
                    BitGenRef,
                ) -> TupleSimd128ArraySimd128,
                unsafe fn(
                    *const TypedDomainConceptVtable<TupleSimd128ArraySimd128>,
                    *const CopyableAny,
                ) -> TupleSimd128ArraySimd128,
            >(ret, this, t_5.live());
        }
    }
}

impl RegistrationWasmOpcodeDefaultRegistrationBaseSimd128 {
    #[inline]
    pub unsafe fn with_domains_move_wasm_opcode(
        ret: *mut RegistrationWasmOpcodeRegistrationWithDomainsBaseSimd128,
        this: *mut Self,
        domains: *mut ElementOfImplWasmOpcode,
        domains_2: *mut ElementOfImplWasmOpcode,
        domains_3: *mut Domain<Simd128>,
        domains_4: *mut FilterImpl<VectorFuzzBinopOpAllocator>,
    ) {
        {
            rt::temp!(t, ElementOfImplWasmOpcode);
            rt::temp!(t_4, ElementOfImplWasmOpcode);
            rt::temp!(t_2, Domain<Simd128>);
            rt::temp!(t_3, FilterImpl<VectorFuzzBinopOpAllocator>);
            rt::temp!(t_5, AggregateOfImplWasmOpcodeFuzzBinopOp);
            tuple_of_wasm_opcode(
                t_5.p(),
                {
                    *t.p() = ElementOfImplWasmOpcode::new_move(domains);
                    t.live()
                },
                {
                    *t_4.p() = ElementOfImplWasmOpcode::new_move(domains_2);
                    t_4.live()
                },
                {
                    Domain::<Simd128>::construct_copy::<
                        unsafe fn(*mut TypedDomainConceptVtable<Simd128>, BitGenRef) -> Simd128,
                        unsafe fn(*const TypedDomainConceptVtable<Simd128>, *const CopyableAny) -> Simd128,
                        ReversibleMapImplArbitrarySimdClosure,
                    >(t_2.p(), domains_3);
                    t_2.live()
                },
                {
                    FilterImpl::<VectorFuzzBinopOpAllocator>::construct_move(t_3.p(), domains_4);
                    t_3.live()
                },
            );
            Self::with_domains::<
                ElementOfImplWasmOpcode,
                ElementOfImplWasmOpcode,
                Domain<Simd128>,
                FilterImpl<VectorFuzzBinopOpAllocator>,
                ElementOfImplCorpusType,
                ElementOfImplCorpusType,
                CopyableAny,
                CopyableAny,
                unsafe fn(
                    *mut TupleWasmOpcodeFuzzBinopOpFuzzBinopOp,
                    *mut TypedDomainConceptVtable<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>,
                    BitGenRef,
                ),
                unsafe fn(
                    *mut TupleWasmOpcodeFuzzBinopOpFuzzBinopOp,
                    *const TypedDomainConceptVtable<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>,
                    *const CopyableAny,
                ),
            >(ret, this, t_5.live());
        }
    }
}

impl RegistrationI32DefaultRegistrationBaseU8 {
    #[inline]
    pub unsafe fn with_domains_move_u8(
        ret: *mut RegistrationI32RegistrationWithDomainsBaseU8,
        this: *mut Self,
        domains: *mut ArbitraryImpl<i32>,
        domains_2: *mut ArbitraryImpl<i32>,
        domains_3: *mut SequenceContainerOfImplU8,
    ) {
        {
            rt::temp!(t, ArbitraryImpl<i32>);
            rt::temp!(t_3, ArbitraryImpl<i32>);
            rt::temp!(t_2, SequenceContainerOfImplU8);
            rt::temp!(t_4, AggregateOfImplI32ArbitraryImpl);
            tuple_of_u8_vector_sequence_container_of_impl(
                t_4.p(),
                {
                    *t.p() = ArbitraryImpl::<i32>::new_move(domains);
                    t.live()
                },
                {
                    *t_3.p() = ArbitraryImpl::<i32>::new_move(domains_2);
                    t_3.live()
                },
                {
                    SequenceContainerOfImplU8::construct_move(t_2.p(), domains_3);
                    t_2.live()
                },
            );
            Self::with_domains_tuple_aggregate_of_impl_2::<
                ArbitraryImpl<i32>,
                ArbitraryImpl<i32>,
                SequenceContainerOfImplU8,
                i32,
                i32,
                VectorWasmType,
                unsafe fn(*mut TupleI32U8U8Allocator, *mut TypedDomainConceptVtable<TupleI32U8U8Allocator>, BitGenRef),
                unsafe fn(
                    *mut TupleI32U8U8Allocator,
                    *const TypedDomainConceptVtable<TupleI32U8U8Allocator>,
                    *const CopyableAny,
                ),
            >(ret, this, t_4.live());
        }
    }
}

impl RegistrationI32DefaultRegistrationBaseBool {
    #[inline]
    pub unsafe fn with_domains_move_i32(
        ret: *mut RegistrationI32RegistrationWithDomainsBaseBool,
        this: *mut Self,
        domains: *mut ArbitraryImpl<i32>,
        domains_2: *mut ArbitraryImpl<i32>,
        domains_3: *mut SequenceContainerOfImplU8,
        domains_4: *mut ArbitraryImplBool,
    ) {
        {
            rt::temp!(t, ArbitraryImpl<i32>);
            rt::temp!(t_3, ArbitraryImpl<i32>);
            rt::temp!(t_2, SequenceContainerOfImplU8);
            rt::temp!(t_4, ArbitraryImplBool);
            rt::temp!(t_5, AggregateOfImplI32ArbitraryImplBool);
            tuple_of_i32_arbitrary_impl(
                t_5.p(),
                {
                    *t.p() = ArbitraryImpl::<i32>::new_move(domains);
                    t.live()
                },
                {
                    *t_3.p() = ArbitraryImpl::<i32>::new_move(domains_2);
                    t_3.live()
                },
                {
                    SequenceContainerOfImplU8::construct_move(t_2.p(), domains_3);
                    t_2.live()
                },
                {
                    *t_4.p() = ArbitraryImplBool::new_move(domains_4);
                    t_4.live()
                },
            );
            Self::with_domains::<
                ArbitraryImpl<i32>,
                ArbitraryImpl<i32>,
                SequenceContainerOfImplU8,
                ArbitraryImplBool,
                i32,
                i32,
                VectorWasmType,
                bool,
                unsafe fn(*mut TupleI32U8U8, *mut TypedDomainConceptVtable<TupleI32U8U8>, BitGenRef),
                unsafe fn(*mut TupleI32U8U8, *const TypedDomainConceptVtable<TupleI32U8U8>, *const CopyableAny),
            >(ret, this, t_5.live());
        }
    }
}

impl RegistrationWasmOpcodeRegistrationWithDomainsBaseRegistrationWithSeedsBase {
    #[inline]
    pub unsafe fn report_bad_seed_wasm_opcode(
        this: *mut Self,
        seed: *const tuple_2<WasmOpcode, Float32>,
        status: *const Status,
    ) {
        {
            rt::temp!(t, basic_string<i8>);
            f_print_f_2::<
                524292,
                524292,
                655355,
                basic_string<i8>,
                basic_string<i8>,
                basic_string<i8>,
                i32,
                *const basic_string<i8>,
                basic_string<i8>,
            >(
                *stderr.p(),
                &FormatSpecTemplate524292_524292_524292_2::new(
                    c"\n[!] Skipping WithSeeds() value in %s.%s:\n%s:%d: %s:\n{".as_ptr(),
                ),
                &raw const (*this).test_info.suite_name,
                &raw const (*this).test_info.test_name,
                &raw const (*this).test_info.file,
                &raw const (*this).test_info.line,
                {
                    Status::to_string(t.p(), status, status_to_string_mode::DEFAULT);
                    t.live()
                },
            );
        }
        // We use a direct call to PrintUserValue because we don't have a
        // corpus_type object to pass to PrintValue.
        let mut print_one_arg =
            RegistrationReportBadSeedClosureFloat32 { seed, first: true, _of: std::marker::PhantomData };
        apply_index_report_bad_seed_closure_2(RegistrationReportBadSeedClosureFloat32_2 {
            print_one_arg: &raw mut print_one_arg,
            _of: std::marker::PhantomData,
        });
        f_print_f_io_file(*stderr.p(), &FormatSpecTemplate::new(c"}\n\n".as_ptr()));
    }
}

impl RegistrationWasmOpcodeRegistrationWithDomainsBaseRegistrationWithSeedsBaseFloat32 {
    #[inline]
    pub unsafe fn report_bad_seed_float32(this: *mut Self, seed: *const TupleFloat32_2, status: *const Status) {
        {
            rt::temp!(t, basic_string<i8>);
            f_print_f_2::<
                524292,
                524292,
                655355,
                basic_string<i8>,
                basic_string<i8>,
                basic_string<i8>,
                i32,
                *const basic_string<i8>,
                basic_string<i8>,
            >(
                *stderr.p(),
                &FormatSpecTemplate524292_524292_524292_2::new(
                    c"\n[!] Skipping WithSeeds() value in %s.%s:\n%s:%d: %s:\n{".as_ptr(),
                ),
                &raw const (*this).test_info.suite_name,
                &raw const (*this).test_info.test_name,
                &raw const (*this).test_info.file,
                &raw const (*this).test_info.line,
                {
                    Status::to_string(t.p(), status, status_to_string_mode::DEFAULT);
                    t.live()
                },
            );
        }
        // We use a direct call to PrintUserValue because we don't have a
        // corpus_type object to pass to PrintValue.
        let mut print_one_arg =
            RegistrationReportBadSeedClosureFloat32Float32 { seed, first: true, _of: std::marker::PhantomData };
        apply_index_report_bad_seed_closure_3(RegistrationReportBadSeedClosureFloat32Float32_2 {
            print_one_arg: &raw mut print_one_arg,
            _of: std::marker::PhantomData,
        });
        f_print_f_io_file(*stderr.p(), &FormatSpecTemplate::new(c"}\n\n".as_ptr()));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegistrationReportBadSeedClosure<Fixture, Base, T> {
    pub seed: *const T,
    pub first: bool,
    pub _of: std::marker::PhantomData<(Fixture, Base)>,
}

impl RegistrationReportBadSeedClosureFloat32 {
    #[inline]
    pub unsafe fn call_usize(this: *mut Self, i: integral_constant<usize>) {
        if !(*this).first {
            f_print_f_io_file(*stderr.p(), &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        (*this).first = false;
        IntegralPrinter::print_user_value_wasm_opcode(
            &autodetect_type_printer(),
            *get_t_0_tuple_2::<WasmOpcode, Float32>((*this).seed),
            FormatRawSink::new::<basic_ostream>(cerr.p()),
            PrintMode::HumanReadable,
        );
    }

    #[inline]
    pub unsafe fn call_usize_2(this: *mut Self, i: integral_constant<usize>) {
        if !(*this).first {
            f_print_f_io_file(*stderr.p(), &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        (*this).first = false;
        CustomPrinter::print_user_value::<Float32>(
            &mut autodetect_type_printer_5(),
            get_t_1_tuple_2::<WasmOpcode, Float32>((*this).seed),
            FormatRawSink::new::<basic_ostream>(cerr.p()),
            PrintMode::HumanReadable,
        );
    }
}

impl RegistrationReportBadSeedClosureFloat32Float32 {
    #[inline]
    pub unsafe fn call_float32(this: *mut Self, i: integral_constant<usize>) {
        if !(*this).first {
            f_print_f_io_file(*stderr.p(), &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        (*this).first = false;
        IntegralPrinter::print_user_value_wasm_opcode(
            &autodetect_type_printer(),
            *get_t_0_2::<WasmOpcode, Float32, Float32>((*this).seed),
            FormatRawSink::new::<basic_ostream>(cerr.p()),
            PrintMode::HumanReadable,
        );
    }

    #[inline]
    pub unsafe fn call<const N: usize>(this: *mut Self, i: integral_constant<usize>)
    where
        *const TupleFloat32_2: Get<*const Float32, N, WasmOpcode, Float32, Float32>,
    {
        if !(*this).first {
            f_print_f_io_file(*stderr.p(), &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        (*this).first = false;
        CustomPrinter::print_user_value::<Float32>(
            &mut autodetect_type_printer_5(),
            <*const TupleFloat32_2 as Get<*const Float32, N, WasmOpcode, Float32, Float32>>::get((*this).seed),
            FormatRawSink::new::<basic_ostream>(cerr.p()),
            PrintMode::HumanReadable,
        );
    }
}

impl RegistrationReportBadSeedClosureSimd128 {
    #[inline]
    pub unsafe fn call_i32(this: *mut Self, i: integral_constant<usize>) {
        if !(*this).first {
            f_print_f_io_file(*stderr.p(), &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        (*this).first = false;
        IntegralPrinter::print_user_value_wasm_opcode(
            &autodetect_type_printer(),
            *get_t_0_tuple::<WasmOpcode, array<Simd128, 3>, i32, bool>((*this).seed),
            FormatRawSink::new::<basic_ostream>(cerr.p()),
            PrintMode::HumanReadable,
        );
    }

    #[inline]
    pub unsafe fn call_i32_2(this: *mut Self, i: integral_constant<usize>) {
        if !(*this).first {
            f_print_f_io_file(*stderr.p(), &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        (*this).first = false;
        AutodetectAggregatePrinter::print_user_value_simd128_array_2(
            &mut autodetect_type_printer_3(),
            get_t_1_tuple::<WasmOpcode, array<Simd128, 3>, i32, bool>((*this).seed),
            FormatRawSink::new::<basic_ostream>(cerr.p()),
            PrintMode::HumanReadable,
        );
    }
}

impl<Fixture: Copy, T: Copy, U: Copy, V: Copy>
    RegistrationReportBadSeedClosure<
        Fixture,
        RegistrationWithSeedsBase<RegistrationWithDomainsBase<T, U, V, bool>>,
        tuple_4<T, U, V, bool>,
    >
{
    #[inline]
    pub unsafe fn call_2<const N: usize>(this: *mut Self, i: integral_constant<usize>)
    where
        *const tuple_4<T, U, V, bool>: Get_3<*const i32, N, T, U, V, bool>,
    {
        if !(*this).first {
            f_print_f_io_file(*stderr.p(), &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        (*this).first = false;
        IntegralPrinter::print_user_value::<i32, int128>(
            &autodetect_type_printer(),
            *<*const tuple_4<T, U, V, bool> as Get_3<*const i32, N, T, U, V, bool>>::get((*this).seed),
            FormatRawSink::new::<basic_ostream>(cerr.p()),
            PrintMode::HumanReadable,
        );
    }

    #[inline]
    pub unsafe fn call_3(this: *mut Self, i: integral_constant<usize>) {
        if !(*this).first {
            f_print_f_io_file(*stderr.p(), &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        (*this).first = false;
        IntegralPrinter::print_user_value_bool(
            &autodetect_type_printer(),
            *get_t_3::<T, U, V, bool>((*this).seed),
            FormatRawSink::new::<basic_ostream>(cerr.p()),
            PrintMode::HumanReadable,
        );
    }
}

impl RegistrationReportBadSeedClosureWasmOpcode {
    #[inline]
    pub unsafe fn call<const N: usize>(this: *mut Self, i: integral_constant<usize>)
    where
        *const TupleWasmOpcodeWasmOpcodeSimd128: Get_6<WasmOpcode, N>,
    {
        if !(*this).first {
            f_print_f_io_file(*stderr.p(), &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        (*this).first = false;
        IntegralPrinter::print_user_value_wasm_opcode(
            &autodetect_type_printer(),
            *<*const TupleWasmOpcodeWasmOpcodeSimd128 as Get_6<WasmOpcode, N>>::get((*this).seed),
            FormatRawSink::new::<basic_ostream>(cerr.p()),
            PrintMode::HumanReadable,
        );
    }

    #[inline]
    pub unsafe fn call_4<T: Copy, const N: usize>(this: *mut Self, i: integral_constant<usize>)
    where
        IntegralPrinter: PrintUserValue_2<T>,
        *const TupleWasmOpcodeWasmOpcodeSimd128: Get_6<T, N>,
    {
        if !(*this).first {
            f_print_f_io_file(*stderr.p(), &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        (*this).first = false;
        <IntegralPrinter as PrintUserValue_2<T>>::print_user_value(
            &autodetect_type_printer(),
            *<*const TupleWasmOpcodeWasmOpcodeSimd128 as Get_6<T, N>>::get((*this).seed),
            FormatRawSink::new::<basic_ostream>(cerr.p()),
            PrintMode::HumanReadable,
        );
    }

    #[inline]
    pub unsafe fn call_wasm_opcode(this: *mut Self, i: integral_constant<usize>) {
        if !(*this).first {
            f_print_f_io_file(*stderr.p(), &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        (*this).first = false;
        AutodetectAggregatePrinter::print_user_value_simd128_array(
            &mut autodetect_type_printer_3(),
            get_t_4_3::<WasmOpcode, array<Simd128, 2>, i32, u8, i32, bool>((*this).seed),
            FormatRawSink::new::<basic_ostream>(cerr.p()),
            PrintMode::HumanReadable,
        );
    }

    #[inline]
    pub unsafe fn call_wasm_opcode_2(this: *mut Self, i: integral_constant<usize>) {
        if !(*this).first {
            f_print_f_io_file(*stderr.p(), &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        (*this).first = false;
        IntegralPrinter::print_user_value_bool(
            &autodetect_type_printer(),
            *get_t_8::<WasmOpcode, array<Simd128, 2>, i32, u8, i32, bool>((*this).seed),
            FormatRawSink::new::<basic_ostream>(cerr.p()),
            PrintMode::HumanReadable,
        );
    }
}

impl RegistrationReportBadSeedClosureI32 {
    #[inline]
    pub unsafe fn call_u8(this: *mut Self, i: integral_constant<usize>) {
        if !(*this).first {
            f_print_f_io_file(*stderr.p(), &FormatSpecTemplate::new(c", ".as_ptr()));
        }
        (*this).first = false;
        autodetect_type_printer_4().print_user_value_u8(
            get_t_2_tuple::<i32, i32, VectorWasmType, bool>((*this).seed),
            FormatRawSink::new::<basic_ostream>(cerr.p()),
            PrintMode::HumanReadable,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegistrationReportBadSeedClosure_2<Fixture, Base, T> {
    pub print_one_arg: *mut RegistrationReportBadSeedClosure<Fixture, Base, T>,
    pub _of: std::marker::PhantomData<(Fixture, Base)>,
}

impl RegistrationReportBadSeedClosureFloat32_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>) {
        RegistrationReportBadSeedClosureFloat32::call_usize((*this).print_one_arg, i);
        RegistrationReportBadSeedClosureFloat32::call_usize_2((*this).print_one_arg, i_2);
    }
}

impl RegistrationReportBadSeedClosureFloat32Float32_2 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) {
        RegistrationReportBadSeedClosureFloat32Float32::call_float32((*this).print_one_arg, i);
        RegistrationReportBadSeedClosureFloat32Float32::call::<1>((*this).print_one_arg, i_2);
        RegistrationReportBadSeedClosureFloat32Float32::call::<2>((*this).print_one_arg, i_3);
    }
}

impl RegistrationReportBadSeedClosureSimd128_2 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
        i_4: integral_constant<usize>,
    ) {
        RegistrationReportBadSeedClosureSimd128::call_i32((*this).print_one_arg, i);
        RegistrationReportBadSeedClosureSimd128::call_i32_2((*this).print_one_arg, i_2);
        RegistrationReportBadSeedClosureSimd128::call_2::<2>((*this).print_one_arg, i_3);
        RegistrationReportBadSeedClosureSimd128::call_3((*this).print_one_arg, i_4);
    }
}

impl RegistrationReportBadSeedClosureWasmOpcode_2 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
        i_4: integral_constant<usize>,
        i_5: integral_constant<usize>,
        i_6: integral_constant<usize>,
        i_7: integral_constant<usize>,
        i_8: integral_constant<usize>,
        i_9: integral_constant<usize>,
    ) {
        RegistrationReportBadSeedClosureWasmOpcode::call::<0>((*this).print_one_arg, i);
        RegistrationReportBadSeedClosureWasmOpcode::call::<1>((*this).print_one_arg, i_2);
        RegistrationReportBadSeedClosureWasmOpcode::call::<2>((*this).print_one_arg, i_3);
        RegistrationReportBadSeedClosureWasmOpcode::call::<3>((*this).print_one_arg, i_4);
        RegistrationReportBadSeedClosureWasmOpcode::call_wasm_opcode((*this).print_one_arg, i_5);
        RegistrationReportBadSeedClosureWasmOpcode::call_4::<i32, 5>((*this).print_one_arg, i_6);
        RegistrationReportBadSeedClosureWasmOpcode::call_4::<u8, 6>((*this).print_one_arg, i_7);
        RegistrationReportBadSeedClosureWasmOpcode::call_4::<i32, 7>((*this).print_one_arg, i_8);
        RegistrationReportBadSeedClosureWasmOpcode::call_wasm_opcode_2((*this).print_one_arg, i_9);
    }
}

impl RegistrationReportBadSeedClosureI32_2 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
        i_4: integral_constant<usize>,
    ) {
        RegistrationReportBadSeedClosureI32::call_2::<0>((*this).print_one_arg, i);
        RegistrationReportBadSeedClosureI32::call_2::<1>((*this).print_one_arg, i_2);
        RegistrationReportBadSeedClosureI32::call_u8((*this).print_one_arg, i_3);
        RegistrationReportBadSeedClosureI32::call_3((*this).print_one_arg, i_4);
    }
}

impl<Fixture: Copy, Base: Copy> Registration<Fixture, rt::MemberFn, Base> {
    #[inline]
    pub unsafe fn with_seeds<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        T2_3: Copy,
        T2_4: Copy,
        T2_5: Copy,
        const N: usize,
    >(
        ret: *mut Registration<Fixture, rt::MemberFn, RegistrationWithSeedsBase<Base>>,
        this: *mut Self,
        seeds: Span<T>,
    ) where
        Base: rt::Destroy + ConstructMove<U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4> + GetDomains<T>,
        RegistrationWithSeedsBase<Base>: rt::Destroy,
        Registration<Fixture, rt::MemberFn, RegistrationWithSeedsBase<Base>>: rt::Destroy + ReportBadSeed<T, N>,
        DomainModel<T2_5, T>: TypedFromValue<T> + UntypedValidateCorpusValue,
    {
        {
            rt::temp!(t, BasicTestInfo);
            rt::temp!(t_2, Base);
            rt::temp!(t_3, RegistrationWithSeedsBase<Base>);
            rt::temp!(t_4, Registration<Fixture, rt::MemberFn, RegistrationWithSeedsBase<Base>>);
            Registration::<Fixture, rt::MemberFn, RegistrationWithSeedsBase<Base>>::construct::<
                U,
                V,
                W,
                X,
                Y,
                Z,
                T2,
                T2_2,
                T2_3,
                T2_4,
            >(
                t_4.p(),
                {
                    BasicTestInfo::construct_move(t.p(), &raw mut (*this).test_info);
                    t.live()
                },
                (*this).target_function,
                {
                    RegistrationWithSeedsBase::<Base>::construct::<U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4>(t_3.p(), {
                        <Base as ConstructMove<U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4>>::construct_move(
                            t_2.p(),
                            this as *mut Base,
                        );
                        t_2.live()
                    });
                    t_3.live()
                },
            );
            Registration::<Fixture, rt::MemberFn, RegistrationWithSeedsBase<Base>>::with_seeds_2::<
                T,
                T2_5,
                N,
                U,
                V,
                W,
                X,
                Y,
                Z,
                T2,
                T2_2,
                T2_3,
                T2_4,
            >(ret, t_4.live(), seeds);
        }
    }
}

impl RegistrationStringDefaultRegistrationBaseNoFixtureI8 {
    #[inline]
    pub unsafe fn seeds(ret: *mut VectorCopyableAnyAllocator, this: *const Self) {
        *ret = VectorCopyableAnyAllocator::new();
    }

    #[inline]
    pub unsafe fn seed_provider(this: *mut Self) -> *mut rt::c_void { std::ptr::null_mut::<rt::c_void>() }
}

impl<Fixture: Copy, TargetFunction: Copy, Base: Copy> rt::Destroy
    for RegistrationDefaultRegistrationBase<Fixture, TargetFunction, Base>
{
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationDefaultRegistrationBase<Fixture, TargetFunction, Base>) {
        RegistrationDefaultRegistrationBase::<Fixture, TargetFunction, Base>::destroy(this)
    }
}

impl<Fixture: Copy, TargetFunction: Copy, Base: Copy> rt::Destroy for Registration<Fixture, TargetFunction, Base>
where
    Base: Destroy,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Registration<Fixture, TargetFunction, Base>) {
        Registration::<Fixture, TargetFunction, Base>::destroy(this)
    }
}

pub trait ReportBadSeed<T, const N: usize>: Sized {
    unsafe fn report_bad_seed(this: *mut Self, seed: *const T, status: *const Status);
}

impl ReportBadSeed<tuple_2<WasmOpcode, Float32>, 0>
    for RegistrationWasmOpcodeRegistrationWithDomainsBaseRegistrationWithSeedsBase
{
    #[inline(always)]
    unsafe fn report_bad_seed(this: *mut Self, seed: *const tuple_2<WasmOpcode, Float32>, status: *const Status) {
        RegistrationWasmOpcodeRegistrationWithDomainsBaseRegistrationWithSeedsBase::report_bad_seed_wasm_opcode(
            this, seed, status,
        )
    }
}

impl ReportBadSeed<TupleFloat32_2, 0>
    for RegistrationWasmOpcodeRegistrationWithDomainsBaseRegistrationWithSeedsBaseFloat32
{
    #[inline(always)]
    unsafe fn report_bad_seed(this: *mut Self, seed: *const TupleFloat32_2, status: *const Status) {
        RegistrationWasmOpcodeRegistrationWithDomainsBaseRegistrationWithSeedsBaseFloat32::report_bad_seed_float32(
            this, seed, status,
        )
    }
}

impl<T: Copy, U: Copy, const N: usize> ReportBadSeed<T, N>
    for Registration<SimdCrossCompilerDeterminismTest, rt::MemberFn, RegistrationWithSeedsBase<U>>
where
    RegistrationReportBadSeedClosure_2<SimdCrossCompilerDeterminismTest, RegistrationWithSeedsBase<U>, T>:
        ApplyIndex_17<
                N,
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                (),
            >,
{
    #[inline(always)]
    unsafe fn report_bad_seed(this: *mut Self, seed: *const T, status: *const Status) {
        Registration::<SimdCrossCompilerDeterminismTest, rt::MemberFn, RegistrationWithSeedsBase<U>>::report_bad_seed::<
            T,
            N,
        >(this, seed, status)
    }
}

impl ReportBadSeed<TupleI32U8U8, 0> for RegistrationI32RegistrationWithDomainsBaseRegistrationWithSeedsBase {
    #[inline(always)]
    unsafe fn report_bad_seed(this: *mut Self, seed: *const TupleI32U8U8, status: *const Status) {
        RegistrationI32RegistrationWithDomainsBaseRegistrationWithSeedsBase::report_bad_seed::<TupleI32U8U8, 4>(
            this, seed, status,
        )
    }
}

pub type RegistrationReportBadSeedClosureWasmOpcode = RegistrationReportBadSeedClosure<
    SimdCrossCompilerDeterminismTest,
    RegistrationWithSeedsBase<RegistrationWithDomainsBaseI32>,
    TupleWasmOpcodeWasmOpcodeSimd128,
>;

pub type RegistrationReportBadSeedClosureI32 = RegistrationReportBadSeedClosure<
    ModuleGenerationTest,
    RegistrationWithSeedsBase<RegistrationWithDomainsBaseU8>,
    TupleI32U8U8,
>;

pub type RegistrationReportBadSeedClosureFloat32Float32 = RegistrationReportBadSeedClosure<
    Float32CrossCompilerDeterminismTest,
    RegistrationWithSeedsBase<RegistrationWithDomainsBaseFloat32>,
    TupleFloat32_2,
>;

pub type RegistrationReportBadSeedClosureSimd128 = RegistrationReportBadSeedClosure<
    SimdCrossCompilerDeterminismTest,
    RegistrationWithSeedsBase<RegistrationWithDomainsBaseSimd128WasmOpcode>,
    TupleSimd128ArraySimd128,
>;

pub type RegistrationReportBadSeedClosureFloat32 = RegistrationReportBadSeedClosure<
    Float32CrossCompilerDeterminismTest,
    RegistrationWithSeedsBaseWasmOpcode,
    tuple_2<WasmOpcode, Float32>,
>;

pub type RegistrationReportBadSeedClosureWasmOpcode_2 = RegistrationReportBadSeedClosure_2<
    SimdCrossCompilerDeterminismTest,
    RegistrationWithSeedsBase<RegistrationWithDomainsBaseI32>,
    TupleWasmOpcodeWasmOpcodeSimd128,
>;

pub type RegistrationReportBadSeedClosureSimd128_2 = RegistrationReportBadSeedClosure_2<
    SimdCrossCompilerDeterminismTest,
    RegistrationWithSeedsBase<RegistrationWithDomainsBaseSimd128WasmOpcode>,
    TupleSimd128ArraySimd128,
>;

pub type RegistrationReportBadSeedClosureFloat32_2 = RegistrationReportBadSeedClosure_2<
    Float32CrossCompilerDeterminismTest,
    RegistrationWithSeedsBaseWasmOpcode,
    tuple_2<WasmOpcode, Float32>,
>;

pub type RegistrationReportBadSeedClosureFloat32Float32_2 = RegistrationReportBadSeedClosure_2<
    Float32CrossCompilerDeterminismTest,
    RegistrationWithSeedsBase<RegistrationWithDomainsBaseFloat32>,
    TupleFloat32_2,
>;

pub type RegistrationReportBadSeedClosureI32_2 = RegistrationReportBadSeedClosure_2<
    ModuleGenerationTest,
    RegistrationWithSeedsBase<RegistrationWithDomainsBaseU8>,
    TupleI32U8U8,
>;

impl
    Call_4<
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
    > for RegistrationReportBadSeedClosureSimd128_2
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
        i_4: integral_constant<usize>,
    ) {
        RegistrationReportBadSeedClosureSimd128_2::call(this, i, i_2, i_3, i_4)
    }
}

impl Call_14 for RegistrationReportBadSeedClosureWasmOpcode_2 {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
        i_4: integral_constant<usize>,
        i_5: integral_constant<usize>,
        i_6: integral_constant<usize>,
        i_7: integral_constant<usize>,
        i_8: integral_constant<usize>,
        i_9: integral_constant<usize>,
    ) {
        RegistrationReportBadSeedClosureWasmOpcode_2::call(this, i, i_2, i_3, i_4, i_5, i_6, i_7, i_8, i_9)
    }
}

impl
    Call_4<
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
        (),
    > for RegistrationReportBadSeedClosureI32_2
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
        i_4: integral_constant<usize>,
    ) {
        RegistrationReportBadSeedClosureI32_2::call(this, i, i_2, i_3, i_4)
    }
}

/// Returns a registration for a fuzz test based on `Fixture` and
/// `target_function`. `target_function` must be a pointer to a member function
/// of `Fixture` or its base class.
///
/// This is an advanced API; in almost all cases you should prefer registring
/// your fixture-based fuzz tests with the FUZZ_TEST_F macro. Unlike the macro,
/// this function allows customizing `suite_name`, `test_name`, `file`, and
/// `line`. For example, it is suitable when you want to register fuzz tests with
/// dynamically generated test names.
///
/// Note: If `Fixture` is a GoogleTest fixture, make sure that all fuzz tests
/// registered with `suite_name` also use `Fixture`. Otherwise, you may encounter
/// undefined behavior when it comes to test suite setup and teardown.
pub unsafe fn get_registration_with_fixture<Fixture: Copy, T: Copy>(
    ret: *mut RegistrationDefaultRegistrationBase<Fixture, rt::MemberFn, T>,
    suite_name: *mut basic_string<i8>,
    test_name: *mut basic_string<i8>,
    file: *mut basic_string<i8>,
    line: i32,
    target_function: rt::MemberFn,
) {
    {
        rt::temp!(t, BasicTestInfo);
        let v = t.p();
        <basic_string<i8>>::construct_move(&raw mut (*v).suite_name, suite_name);
        <basic_string<i8>>::construct_move(&raw mut (*v).test_name, test_name);
        <basic_string<i8>>::construct_move(&raw mut (*v).file, file);
        (*v).line = line;
        (*v).uses_fixture = true;
        RegistrationDefaultRegistrationBase::<Fixture, rt::MemberFn, T>::construct(ret, t.live(), target_function);
    }
}

/// Returns a registration for a fuzz test based on `target_function`, which
/// should be a function pointer.
///
/// This is an advanced API; in almost all cases you should prefer registring
/// your fuzz tests with the FUZZ_TEST macro. Unlike the macro, this function
/// allows customizing `suite_name`, `test_name`, `file`, and `line`. For
/// example, it is suitable when you want to register fuzz tests with dynamically
/// generated test names.
pub unsafe fn get_registration<T: Copy, U: Copy>(
    ret: *mut RegistrationDefaultRegistrationBase<NoFixture, Option<T>, U>,
    suite_name: *mut basic_string<i8>,
    test_name: *mut basic_string<i8>,
    file: *mut basic_string<i8>,
    line: i32,
    target_function: Option<T>,
) {
    {
        rt::temp!(t, BasicTestInfo);
        let v = t.p();
        <basic_string<i8>>::construct_move(&raw mut (*v).suite_name, suite_name);
        <basic_string<i8>>::construct_move(&raw mut (*v).test_name, test_name);
        <basic_string<i8>>::construct_move(&raw mut (*v).file, file);
        (*v).line = line;
        (*v).uses_fixture = false;
        RegistrationDefaultRegistrationBase::<NoFixture, Option<T>, U>::construct(ret, t.live(), target_function);
    }
}
