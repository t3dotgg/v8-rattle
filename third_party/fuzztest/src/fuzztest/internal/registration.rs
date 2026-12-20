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

use crate::experimental::fuzztests::modules_fuzztest::ModuleGraphFuzzTest;
use crate::imports::{cerr, stderr};
use crate::include::v8_maybe::NewWithZone;
use crate::lib::absl::numeric::int128::Int128;
use crate::lib::absl::random::bit_gen_ref::BitGenRef;
use crate::lib::absl::strings::internal::str_format::bind::FormatSpecTemplate524292;
use crate::lib::absl::strings::str_format::{FormatRawSink, f_print_f_2};
use crate::lib::absl::types::source_location::{PrivateTag, SourceLocation};
use crate::lib::absl::types::span::Span;
use crate::lib::array::array;
use crate::lib::functional::{New, __policy_func, __policy_storage};
use crate::lib::memory::{ConstructWithDomain, allocator, default_delete, unique_ptr};
use crate::lib::optional::OptionalCopyableAny;
use crate::lib::ostream::ostream;
use crate::lib::set::SetI32Allocator;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::tuple::{
    TupleCopyableAnyTupleCopyableAny, TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2, TupleI32I32U8, TupleI32I32U8Allocator,
    TupleSimd128ArraySimd128, TupleStringBasicStringFlagsU16, TupleStringBasicStringFlagsU8, TupleTuple,
    TupleWasmOpcodeBoolSimd128, TupleWasmOpcodeFuzzBinopOpFuzzBinopOp, TupleWasmOpcodeSimd128Simd128,
    TupleWasmOpcodeWasmOpcodeSimd128, get_copy_0_3, get_copy_0_tuple, get_copy_1_3, get_copy_2_tuple, get_copy_3_2,
    tuple, tuple_1_3, tuple_4,
};
use crate::lib::type_traits::integral_constant;
use crate::lib::vector::vector;
use crate::src::base::template_utils;
use crate::src::base::flags::Flags;
use crate::src::common::simd128::Simd128;
use crate::src::compiler::turboshaft::assembler;
use crate::src::heap::memory_pool;
use crate::src::utils::boxed_float::Float32;
use crate::src::wasm::wasm_opcodes::WasmOpcode;
use crate::test_::unittests::codegen::safepoint_table_unittest::SafepointTableFuzzTest;
use crate::test_::unittests::compiler::simplified_lowering_unittest::SimplifiedLoweringFuzzTest;
use crate::test_::unittests::copies::lib::absl::strings::internal::str_format::bind::FormatSpecTemplate0;
use crate::test_::unittests::copies::lib::absl::strings::str_format::f_print_f_io_file;
use crate::test_::unittests::copies::lib::tuple::{
    TupleCopyableAny, TupleElementOfImplCorpusTypeCopyableAny, TupleI32Set, TupleI32VectorI32, TupleModule,
    TupleModuleGraphSpec, TupleStringArbitraryImplString, TupleStringBasicStringI8, TupleStringBasicStringString,
    TupleWasmOpcode, get_copy_float32_0, get_copy_float32_1, get_copy_wasm_opcode_4, get_copy_wasm_opcode_8,
};
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::domain_core::{
    arbitrary_string, tuple_of_fn, tuple_of_fuzz_ext_mul_pairwise_tree, tuple_of_i32_arbitrary_impl,
    tuple_of_i32_element_of_impl, tuple_of_simd128, tuple_of_u8_array, tuple_of_u8_vector, tuple_of_wasm_opcode,
    tuple_of_wasm_opcode_2,
};
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    AggregateOfImplU8InRangeImplU8, AggregateOfImplWasmOpcodeElementOfImplSimd128,
    AggregateOfImplWasmOpcodeElementOfImplWasmOpcode,
};
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImplWasmOpcode;
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::one_of_impl::OneOfImplI32;
use crate::test_::unittests::json::json_unittest::JSONTest;
use crate::test_::unittests::regexp::regexp_fuzzer::{RegExpOneByteTest, RegExpTwoByteTest};
use crate::test_::unittests::wasm::float32_cross_compiler_determinism_fuzztest::Float32CrossCompilerDeterminismTest;
use crate::test_::unittests::wasm::module_generation_fuzztest::ModuleGenerationTest;
use crate::test_::unittests::wasm::simd_cross_compiler_determinism_fuzztest::{
    FuzzBinopOp, FuzzExtMulPairwiseTree, SimdCrossCompilerDeterminismTest,
};
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::{Module, TypeCanonicalizerTest};
use crate::third_party::abseil_cpp::absl::status::status::{Status, invalid_argument_error, status_to_string_mode};
use crate::third_party::fuzztest::src::fuzztest::domain_core::{tuple_of, tuple_of_2, tuple_of_domain};
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    AggregateOfImpl, AggregateOfImpl1, AggregateOfImpl3, AggregateOfImplFn, AggregateOfImplI32InRangeImplSimd128,
    AggregateOfImplI32InRangeImplWasmOpcode, AggregateOfImplSimd128, AggregateOfImplSimd128DomainFuzzBinopOp,
    AggregateOfImplSimd128DomainSimd128, AggregateOfImplSimd128DomainSimd128Domain,
    AggregateOfImplStringStringBasicString, AggregateOfImplU8SequenceContainerOfImplBool,
    AggregateOfImplU8SequenceContainerOfImplI32, AggregateOfImplWasmOpcode, ConstructBool, ConstructI32,
    RequireCustomCorpusType,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::arbitrary_impl::{
    ArbitraryImpl, ArbitraryImplBool, ArbitraryImplString,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl::SequenceContainerOfImplU8;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain::{
    Domain, TypedClone, TypedFromValue, UntypedValidateCorpusValue,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_base::{
    Construct, DomainBase, DomainBaseStringTupleVoid, PrintUserValueI32,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_type_erasure::{DomainModel, TypedDomainConcept};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImplCorpusType;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::filter_impl::FilterImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_range_impl::InRangeImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::map_impl::{
    MapImplValue, ReversibleMapImplArbitraryFloat32Closure, ReversibleMapImplArbitrarySimdClosure,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::serialization_helpers::ApplyIndexUpdateMemoryDictionaryClosure;
use crate::third_party::fuzztest::src::fuzztest::internal::meta::{
    CallWith3I_2, CallWith8I, CallWithI_2, apply_index_report_bad_seed_closure,
};
use crate::third_party::fuzztest::src::fuzztest::internal::printer::PrintMode;
use crate::third_party::fuzztest::src::fuzztest::internal::registry::Seeds;
use crate::third_party::fuzztest::src::fuzztest::internal::type_support::{
    AutodetectAggregatePrinter, CustomPrinter, IntegralPrinter, autodetect_type_printer, autodetect_type_printer_3,
    autodetect_type_printer_4, autodetect_type_printer_5,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicTestInfo {
    pub suite_name: string,
    pub test_name: string,
    pub file: string,
    pub line: i32,
    pub uses_fixture: bool,
}

impl BasicTestInfo {
    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        Self {
            suite_name: string::new_copy(&raw const (*other).suite_name),
            test_name: string::new_copy(&raw const (*other).test_name),
            file: string::new_copy(&raw const (*other).file),
            line: (*other).line,
            uses_fixture: (*other).uses_fixture,
        }
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self {
            suite_name: string::new_move(&raw mut (*other).suite_name),
            test_name: string::new_move(&raw mut (*other).test_name),
            file: string::new_move(&raw mut (*other).file),
            line: (*other).line,
            uses_fixture: (*other).uses_fixture,
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        string::destroy(&raw mut (*this).file);
        string::destroy(&raw mut (*this).test_name);
        string::destroy(&raw mut (*this).suite_name);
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
pub struct DefaultRegistrationBase4<Args0, Args1, Args2, Args3> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Args0, Args1, Args2, Args3)>,
}

pub type DefaultRegistrationBaseU8 = DefaultRegistrationBase4<i32, i32, vector<u8, allocator<u8>>, bool>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultRegistrationBase<Args0, Args1, Args2> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Args0, Args1, Args2)>,
}

pub type DefaultRegistrationBaseU8Allocator = DefaultRegistrationBase<i32, i32, vector<u8, allocator<u8>>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultRegistrationBase1<Args0> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<Args0>,
}

pub type DefaultRegistrationBaseSimd128Simd128 =
    DefaultRegistrationBase4<array<Simd128, 4>, FuzzExtMulPairwiseTree, i32, bool>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultRegistrationBase2<Args0, Args1> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Args0, Args1)>,
}

pub type DefaultRegistrationBaseI8U8 = DefaultRegistrationBase<string, Flags<i32, i32, i32>, vector<u8, allocator<u8>>>;

pub type DefaultRegistrationBaseI8U16 =
    DefaultRegistrationBase<string, Flags<i32, i32, i32>, vector<u16, allocator<u16>>>;

pub type DefaultRegistrationBaseI32 = DefaultRegistrationBase2<vector<i32, allocator<i32>>, i32>;

pub type DefaultRegistrationBaseSimd128WasmOpcode = DefaultRegistrationBase4<WasmOpcode, array<Simd128, 3>, i32, bool>;

pub type DefaultRegistrationBaseFuzzBinopOp =
    DefaultRegistrationBase4<WasmOpcode, WasmOpcode, Simd128, vector<FuzzBinopOp, allocator<FuzzBinopOp>>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultRegistrationBaseU8Array {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultRegistrationBaseSimd128Array {
    pub _empty: u8,
}

impl DefaultRegistrationBase1<string> {
    #[inline]
    pub unsafe fn get_domains(ret: *mut Domain<TupleStringBasicStringI8>, this: Self) {
        *ret = {
            rt::temp!(t, ArbitraryImplString);
            rt::temp!(t_2, AggregateOfImplStringStringBasicString);
            tuple_of::<
                TupleStringBasicStringI8,
                ArbitraryImplString,
                TupleStringBasicStringI8,
                TupleStringArbitraryImplString,
            >(t_2.p(), {
                arbitrary_string(t.p());
                t.live()
            });
            Domain::<TupleStringBasicStringI8>::new::<AggregateOfImplStringStringBasicString, TupleStringBasicStringI8>(
                t_2.live() as *mut DomainBaseStringTupleVoid,
            )
        };
    }
}

/// A custom domain was specified.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegistrationWithDomainsBase<T> {
    pub domains: Domain<T>,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> RegistrationWithDomainsBase<T> {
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
        other: *mut Self,
    ) where
        Domain<T>: memory_pool::ConstructMove<*const Domain<T>, 0, U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4>,
    {
        <Domain<T> as memory_pool::ConstructMove<*const Domain<T>, 0, U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4>>::construct_move(&raw mut (*this).domains, &raw const (*other).domains);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Domain::<T>::destroy(&raw mut (*this).domains); }

    #[inline]
    pub unsafe fn destroy_2(this: *mut Self) { Domain::<T>::destroy_2(&raw mut (*this).domains); }

    #[inline]
    pub unsafe fn get_domains(this: *const Self) -> *const Domain<T> { &raw const (*this).domains }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy, T2_2: Copy, T2_3: Copy, T2_4: Copy>
    ConstructMove<U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4> for RegistrationWithDomainsBase<T>
where
    Domain<T>: memory_pool::ConstructMove<*const Domain<T>, 0, U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4>,
{
    #[inline(always)]
    unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        RegistrationWithDomainsBase::<T>::construct_move::<U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4>(this, other)
    }
}

impl<T: Copy> Destroy for RegistrationWithDomainsBase<T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { RegistrationWithDomainsBase::<T>::destroy(this) }
}

impl rt::Destroy for RegistrationWithDomainsBase<TupleI32I32U8Allocator> {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationWithDomainsBase<TupleI32I32U8Allocator>) {
        RegistrationWithDomainsBase::<TupleI32I32U8Allocator>::destroy(this)
    }
}

impl rt::Destroy for RegistrationWithDomainsBase<TupleI32I32U8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationWithDomainsBase<TupleI32I32U8>) {
        RegistrationWithDomainsBase::<TupleI32I32U8>::destroy(this)
    }
}

impl rt::Destroy for RegistrationWithDomainsBase<tuple_1_3> {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationWithDomainsBase<tuple_1_3>) {
        RegistrationWithDomainsBase::<tuple_1_3>::destroy_2(this)
    }
}

impl rt::Destroy for RegistrationWithDomainsBase<TupleSimd128ArraySimd128> {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationWithDomainsBase<TupleSimd128ArraySimd128>) {
        RegistrationWithDomainsBase::<TupleSimd128ArraySimd128>::destroy_2(this)
    }
}

impl rt::Destroy for RegistrationWithDomainsBase<TupleI32Set> {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationWithDomainsBase<TupleI32Set>) {
        RegistrationWithDomainsBase::<TupleI32Set>::destroy(this)
    }
}

impl rt::Destroy for RegistrationWithDomainsBase<TupleStringBasicStringString> {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationWithDomainsBase<TupleStringBasicStringString>) {
        RegistrationWithDomainsBase::<TupleStringBasicStringString>::destroy(this)
    }
}

impl rt::Destroy for RegistrationWithDomainsBase<TupleStringBasicStringFlagsU8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationWithDomainsBase<TupleStringBasicStringFlagsU8>) {
        RegistrationWithDomainsBase::<TupleStringBasicStringFlagsU8>::destroy(this)
    }
}

impl rt::Destroy for RegistrationWithDomainsBase<TupleStringBasicStringFlagsU16> {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationWithDomainsBase<TupleStringBasicStringFlagsU16>) {
        RegistrationWithDomainsBase::<TupleStringBasicStringFlagsU16>::destroy(this)
    }
}

impl rt::Destroy for RegistrationWithDomainsBase<TupleStringBasicStringI8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationWithDomainsBase<TupleStringBasicStringI8>) {
        RegistrationWithDomainsBase::<TupleStringBasicStringI8>::destroy(this)
    }
}

impl rt::Destroy for RegistrationWithDomainsBase<TupleI32VectorI32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationWithDomainsBase<TupleI32VectorI32>) {
        RegistrationWithDomainsBase::<TupleI32VectorI32>::destroy(this)
    }
}

impl rt::Destroy for RegistrationWithDomainsBase<TupleModule> {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationWithDomainsBase<TupleModule>) {
        RegistrationWithDomainsBase::<TupleModule>::destroy(this)
    }
}

impl rt::Destroy for RegistrationWithDomainsBase<TupleModuleGraphSpec> {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationWithDomainsBase<TupleModuleGraphSpec>) {
        RegistrationWithDomainsBase::<TupleModuleGraphSpec>::destroy(this)
    }
}

impl rt::Destroy for RegistrationWithDomainsBase<TupleWasmOpcodeBoolSimd128> {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationWithDomainsBase<TupleWasmOpcodeBoolSimd128>) {
        RegistrationWithDomainsBase::<TupleWasmOpcodeBoolSimd128>::destroy_2(this)
    }
}

impl rt::Destroy for RegistrationWithDomainsBase<tuple<WasmOpcode, Float32, Float32>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationWithDomainsBase<tuple<WasmOpcode, Float32, Float32>>) {
        RegistrationWithDomainsBase::<tuple<WasmOpcode, Float32, Float32>>::destroy_2(this)
    }
}

impl rt::Destroy for RegistrationWithDomainsBase<TupleWasmOpcode> {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationWithDomainsBase<TupleWasmOpcode>) {
        RegistrationWithDomainsBase::<TupleWasmOpcode>::destroy_2(this)
    }
}

impl rt::Destroy for RegistrationWithDomainsBase<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp> {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationWithDomainsBase<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>) {
        RegistrationWithDomainsBase::<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>::destroy(this)
    }
}

impl rt::Destroy for RegistrationWithDomainsBase<TupleWasmOpcodeSimd128Simd128> {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationWithDomainsBase<TupleWasmOpcodeSimd128Simd128>) {
        RegistrationWithDomainsBase::<TupleWasmOpcodeSimd128Simd128>::destroy_2(this)
    }
}

impl rt::Destroy for RegistrationWithDomainsBase<TupleWasmOpcodeWasmOpcodeSimd128> {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationWithDomainsBase<TupleWasmOpcodeWasmOpcodeSimd128>) {
        RegistrationWithDomainsBase::<TupleWasmOpcodeWasmOpcodeSimd128>::destroy_2(this)
    }
}

/// Seeds were specified. It derived from the existing base to augment it.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegistrationWithSeedsBase<Base> {
    pub base: Base,
    pub seeds: vector<CopyableAny, allocator<CopyableAny>>,
}

impl<T: Copy> RegistrationWithSeedsBase<RegistrationWithDomainsBase<T>> {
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
        other: *mut Self,
    ) where
        Domain<T>: memory_pool::ConstructMove<*const Domain<T>, 0, U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4>,
    {
        RegistrationWithDomainsBase::<T>::construct_move::<U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4>(
            this as *mut RegistrationWithDomainsBase<T>,
            other as *mut RegistrationWithDomainsBase<T>,
        );
        (*this).seeds = vector::<CopyableAny, allocator<CopyableAny>>::new_move(&raw mut (*other).seeds);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        vector::<CopyableAny, allocator<CopyableAny>>::destroy_2(&raw mut (*this).seeds);
        RegistrationWithDomainsBase::<T>::destroy_2(this as *mut RegistrationWithDomainsBase<T>);
    }

    #[inline]
    pub unsafe fn construct<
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
        base: *mut RegistrationWithDomainsBase<T>,
    ) where
        Domain<T>: memory_pool::ConstructMove<*const Domain<T>, 0, U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4>,
    {
        RegistrationWithDomainsBase::<T>::construct_move::<U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4>(
            this as *mut RegistrationWithDomainsBase<T>,
            base,
        );
        (*this).seeds = vector::<CopyableAny, allocator<CopyableAny>>::new();
    }
}

impl RegistrationWithSeedsBase<RegistrationWithDomainsBase<TupleI32I32U8Allocator>> {
    #[inline]
    pub unsafe fn destroy_i32(this: *mut Self) {
        vector::<CopyableAny, allocator<CopyableAny>>::destroy_2(&raw mut (*this).seeds);
        RegistrationWithDomainsBase::<TupleI32I32U8Allocator>::destroy(
            this as *mut RegistrationWithDomainsBase<TupleI32I32U8Allocator>,
        );
    }
}

pub type RegistrationWithSeedsBaseWasmOpcode =
    RegistrationWithSeedsBase<RegistrationWithDomainsBase<tuple<WasmOpcode, Float32, Float32>>>;

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy, T2_2: Copy, T2_3: Copy, T2_4: Copy>
    ConstructMove<U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4> for RegistrationWithSeedsBase<RegistrationWithDomainsBase<T>>
where
    Domain<T>: memory_pool::ConstructMove<*const Domain<T>, 0, U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4>,
{
    #[inline(always)]
    unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        RegistrationWithSeedsBase::<RegistrationWithDomainsBase<T>>::construct_move::<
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
        >(this, other)
    }
}

impl<T: Copy> Destroy for RegistrationWithSeedsBase<RegistrationWithDomainsBase<T>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { RegistrationWithSeedsBase::<RegistrationWithDomainsBase<T>>::destroy(this) }
}

impl rt::Destroy for RegistrationWithSeedsBase<RegistrationWithDomainsBase<TupleI32I32U8Allocator>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationWithSeedsBase<RegistrationWithDomainsBase<TupleI32I32U8Allocator>>) {
        RegistrationWithSeedsBase::<RegistrationWithDomainsBase<TupleI32I32U8Allocator>>::destroy_i32(this)
    }
}

impl rt::Destroy for RegistrationWithSeedsBase<RegistrationWithDomainsBase<TupleWasmOpcodeBoolSimd128>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationWithSeedsBase<RegistrationWithDomainsBase<TupleWasmOpcodeBoolSimd128>>) {
        RegistrationWithSeedsBase::<RegistrationWithDomainsBase<TupleWasmOpcodeBoolSimd128>>::destroy(this)
    }
}

impl rt::Destroy for RegistrationWithSeedsBaseWasmOpcode {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationWithSeedsBaseWasmOpcode) {
        RegistrationWithSeedsBaseWasmOpcode::destroy(this)
    }
}

impl rt::Destroy for RegistrationWithSeedsBase<RegistrationWithDomainsBase<TupleWasmOpcode>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationWithSeedsBase<RegistrationWithDomainsBase<TupleWasmOpcode>>) {
        RegistrationWithSeedsBase::<RegistrationWithDomainsBase<TupleWasmOpcode>>::destroy(this)
    }
}

impl rt::Destroy for RegistrationWithSeedsBase<RegistrationWithDomainsBase<TupleWasmOpcodeWasmOpcodeSimd128>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut RegistrationWithSeedsBase<RegistrationWithDomainsBase<TupleWasmOpcodeWasmOpcodeSimd128>>,
    ) {
        RegistrationWithSeedsBase::<RegistrationWithDomainsBase<TupleWasmOpcodeWasmOpcodeSimd128>>::destroy(this)
    }
}

pub trait Destroy: Sized {
    unsafe fn destroy(this: *mut Self);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegistrationDefaultRegistrationBase<Fixture, TargetFunction, Base> {
    pub test_info: BasicTestInfo,
    pub target_function: TargetFunction,
    pub _of: std::marker::PhantomData<(Fixture, Base)>,
}

pub type RegistrationStringDefaultRegistrationBase = RegistrationDefaultRegistrationBase<
    NoFixture,
    Option<unsafe fn(*const string, *const string)>,
    DefaultRegistrationBase2<string, string>,
>;

impl<Fixture: Copy, TargetFunction: Copy, Base: Copy>
    RegistrationDefaultRegistrationBase<Fixture, TargetFunction, Base>
{
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { BasicTestInfo::destroy(&raw mut (*this).test_info); }

    #[inline]
    pub unsafe fn new(info: *mut BasicTestInfo, target_function: TargetFunction) -> Self {
        Self { test_info: BasicTestInfo::new_move(info), target_function, _of: std::marker::PhantomData }
    }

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
    pub unsafe fn with_domains<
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
        T2_6: Copy,
    >(
        ret: *mut Registration<Fixture, TargetFunction, RegistrationWithDomainsBase<T>>,
        this: *mut Self,
        domain: *mut U,
    ) where
        unique_ptr<DomainModel<U, T>, default_delete<DomainModel<U, T>>>: rt::Destroy,
        RegistrationWithDomainsBase<T>: rt::Destroy,
        Domain<T>: memory_pool::ConstructMove<*const Domain<T>, 0, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4, T2_5>,
        DomainModel<U, T>: ConstructWithDomain<U>,
    {
        Registration::<Fixture, TargetFunction, RegistrationWithDomainsBase<T>>::construct::<
            V,
            W,
            X,
            Y,
            Z,
            T2,
            T2_2,
            T2_3,
            T2_4,
            T2_5,
        >(
            ret,
            &mut rt::scoped(BasicTestInfo::new_move(&raw mut (*this).test_info)).0,
            (*this).target_function,
            &mut rt::scoped(RegistrationWithDomainsBase::<T> {
                domains: Domain::<T>::new::<U, T2_6>(
                    domain as *mut DomainBase<U, T, T2_6, vector<T2_6, allocator<T2_6>>, vector<T, allocator<T>>>,
                ),
                _of: std::marker::PhantomData,
            })
            .0,
        );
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

pub type RegistrationStringRegistrationWithDomainsBase = Registration<
    NoFixture,
    Option<unsafe fn(*const string, *const string)>,
    RegistrationWithDomainsBase<TupleStringBasicStringString>,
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
        (*this).test_info = BasicTestInfo::new_move(info);
        (*this).target_function = target_function;
    }
}

pub type RegistrationI32VectorDefaultRegistrationBase = RegistrationDefaultRegistrationBase<
    NoFixture,
    Option<unsafe fn(*mut vector<i32, allocator<i32>>, i32)>,
    DefaultRegistrationBaseI32,
>;

pub type RegistrationI32VectorRegistrationWithDomainsBase = Registration<
    NoFixture,
    Option<unsafe fn(*mut vector<i32, allocator<i32>>, i32)>,
    RegistrationWithDomainsBase<TupleI32VectorI32>,
>;

pub type RegistrationI32Set = RegistrationDefaultRegistrationBase<
    SafepointTableFuzzTest,
    rt::MemberFn,
    DefaultRegistrationBase2<SetI32Allocator, SetI32Allocator>,
>;

impl<Fixture: Copy, T: Copy> Registration<Fixture, rt::MemberFn, RegistrationWithDomainsBase<T>> {
    #[inline]
    pub unsafe fn destroy_2(this: *mut Self) {
        BasicTestInfo::destroy(&raw mut (*this).test_info);
        RegistrationWithDomainsBase::<T>::destroy_2(this as *mut RegistrationWithDomainsBase<T>);
    }

    #[inline]
    pub unsafe fn with_seeds<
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
        ret: *mut Registration<Fixture, rt::MemberFn, RegistrationWithSeedsBase<RegistrationWithDomainsBase<T>>>,
        this: *mut Self,
        seeds: Span<T>,
    ) where
        RegistrationWithDomainsBase<T>: rt::Destroy,
        RegistrationWithSeedsBase<RegistrationWithDomainsBase<T>>: rt::Destroy,
        Registration<Fixture, rt::MemberFn, RegistrationWithSeedsBase<RegistrationWithDomainsBase<T>>>:
            rt::Destroy + ReportBadSeed<T, N>,
        Domain<T>: memory_pool::ConstructMove<*const Domain<T>, 0, U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4>,
        DomainModel<T2_5, T>: TypedFromValue<T> + UntypedValidateCorpusValue,
    {
        {
            rt::temp!(t, BasicTestInfo);
            rt::temp!(t_3, RegistrationWithDomainsBase<T>);
            rt::temp!(t_2, RegistrationWithSeedsBase<RegistrationWithDomainsBase<T>>);
            rt::temp!(t_4, Registration<Fixture, rt::MemberFn, RegistrationWithSeedsBase<RegistrationWithDomainsBase<T>>>);
            Registration::<Fixture, rt::MemberFn, RegistrationWithSeedsBase<RegistrationWithDomainsBase<T>>>::construct::<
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
                    *t.p() = BasicTestInfo::new_move(&raw mut (*this).test_info);
                    t.live()
                },
                (*this).target_function,
                {
                    RegistrationWithSeedsBase::<RegistrationWithDomainsBase<T>>::construct::<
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
                    >(t_2.p(), {
                        RegistrationWithDomainsBase::<T>::construct_move::<U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4>(
                            t_3.p(),
                            this as *mut RegistrationWithDomainsBase<T>,
                        );
                        t_3.live()
                    });
                    t_2.live()
                },
            );
            Registration::<Fixture, rt::MemberFn, RegistrationWithSeedsBase<RegistrationWithDomainsBase<T>>>::with_seeds::<T2_5, N, U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4>(ret, t_4.live(), seeds);
        }
    }
}

pub type RegistrationWasmOpcodeDefaultRegistrationBase = RegistrationDefaultRegistrationBase<
    Float32CrossCompilerDeterminismTest,
    rt::MemberFn,
    DefaultRegistrationBase2<WasmOpcode, Float32>,
>;

pub type RegistrationWasmOpcodeRegistrationWithSeedsBaseFloat32 = Registration<
    Float32CrossCompilerDeterminismTest,
    rt::MemberFn,
    RegistrationWithSeedsBase<RegistrationWithDomainsBase<TupleWasmOpcode>>,
>;

impl<Fixture: Copy, T: Copy>
    Registration<Fixture, rt::MemberFn, RegistrationWithSeedsBase<RegistrationWithDomainsBase<T>>>
{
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
        other: *mut Self,
    ) where
        Domain<T>: memory_pool::ConstructMove<*const Domain<T>, 0, U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4>,
    {
        RegistrationWithSeedsBase::<RegistrationWithDomainsBase<T>>::construct_move::<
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
            this as *mut RegistrationWithSeedsBase<RegistrationWithDomainsBase<T>>,
            other as *mut RegistrationWithSeedsBase<RegistrationWithDomainsBase<T>>,
        );
        (*this).test_info = BasicTestInfo::new_move(&raw mut (*other).test_info);
        (*this).target_function = (*other).target_function;
    }

    #[inline]
    pub unsafe fn report_bad_seed<const N: usize>(this: *mut Self, seed: *const T, status: *const Status)
    where
        RegistrationReportBadSeedClosure_2<Fixture, T>: ApplyIndexUpdateMemoryDictionaryClosure<
                N,
                (),
                (),
                0,
                (),
                (),
                (),
                (),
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
                0,
            >,
    {
        {
            rt::temp!(t, string);
            f_print_f_2::<524292, 524292, 655355, string, string, string, i32, *const string, string>(
                *stderr.p(),
                &FormatSpecTemplate524292::new(c"\n[!] Skipping WithSeeds() value in %s.%s:\n%s:%d: %s:\n{".as_ptr()),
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
            RegistrationReportBadSeedClosure::<Fixture, T> { seed, first: true, _of: std::marker::PhantomData };
        <RegistrationReportBadSeedClosure_2<Fixture, T> as ApplyIndexUpdateMemoryDictionaryClosure<
            N,
            (),
            (),
            0,
            (),
            (),
            (),
            (),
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
            0,
        >>::apply_index(RegistrationReportBadSeedClosure_2::<Fixture, T> {
            print_one_arg: &raw mut print_one_arg,
            _of: std::marker::PhantomData,
        });
        f_print_f_io_file(*stderr.p(), &FormatSpecTemplate0::new(c"}\n\n".as_ptr()));
    }

    #[inline]
    pub unsafe fn with_seeds<
        U: Copy,
        const N: usize,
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
    >(
        ret: *mut Self,
        this: *mut Self,
        seeds: Span<T>,
    ) where
        DomainModel<U, T>: TypedFromValue<T> + UntypedValidateCorpusValue,
        Self: ReportBadSeed<T, N>,
        Domain<T>: memory_pool::ConstructMove<*const Domain<T>, 0, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4, T2_5>,
    {
        let domains = RegistrationWithDomainsBase::<T>::get_domains(this as *const RegistrationWithDomainsBase<T>);
        for seed in rt::each(seeds.begin(), seeds.end()) {
            let mut corpus_value = rt::room!(OptionalCopyableAny);
            Domain::<T>::from_value::<U>(&raw mut corpus_value, domains, seed);
            let _corpus_value = rt::guard(&raw mut corpus_value);
            if !OptionalCopyableAny::to_bool(&raw const corpus_value) {
                let mut status = rt::room!(Status);
                invalid_argument_error(
                    &raw mut status,
                    string_view::of(c"Could not turn value into corpus type"),
                    SourceLocation::current(
                        rt::zeroed!(PrivateTag),
                        209,
                        c"../../third_party/fuzztest/src/fuzztest/internal/registration.h".as_ptr(),
                    ),
                );
                let _status = rt::guard(&raw mut status);
                <Self as ReportBadSeed<T, N>>::report_bad_seed(this, seed, &raw const status);
                continue;
            }
            let mut status = rt::room!(Status);
            Domain::<T>::validate_corpus_value_2::<U>(
                &raw mut status,
                domains,
                OptionalCopyableAny::deref_mut(&raw mut corpus_value),
            );
            let _status = rt::guard(&raw mut status);
            if !Status::ok(&raw const status) {
                <Self as ReportBadSeed<T, N>>::report_bad_seed(this, seed, &raw const status);
                continue;
            }
            vector::<CopyableAny, allocator<CopyableAny>>::push_back_move_6(
                &raw mut (*this).base.seeds,
                OptionalCopyableAny::deref_move(&raw mut corpus_value),
            );
        }
        Self::construct_move::<V, W, X, Y, Z, T2, T2_2, T2_3, T2_4, T2_5>(ret, this);
    }

    #[inline]
    pub unsafe fn seeds(ret: *mut vector<CopyableAny, allocator<CopyableAny>>, this: *const Self) {
        *ret = vector::<CopyableAny, allocator<CopyableAny>>::new_copy_vector_2(&raw const (*this).base.seeds);
    }
}

pub type RegistrationWasmOpcodeDefaultRegistrationBaseFloat32 = RegistrationDefaultRegistrationBase<
    Float32CrossCompilerDeterminismTest,
    rt::MemberFn,
    DefaultRegistrationBase<WasmOpcode, Float32, Float32>,
>;

pub type RegistrationWasmOpcodeRegistrationWithDomainsBase = Registration<
    Float32CrossCompilerDeterminismTest,
    rt::MemberFn,
    RegistrationWithDomainsBase<tuple<WasmOpcode, Float32, Float32>>,
>;

pub type RegistrationWasmOpcodeRegistrationWithSeedsBaseSimd128 = Registration<
    SimdCrossCompilerDeterminismTest,
    rt::MemberFn,
    RegistrationWithSeedsBase<RegistrationWithDomainsBase<TupleWasmOpcodeBoolSimd128>>,
>;

pub type RegistrationWasmOpcodeRegistrationWithSeedsBaseWasmOpcode = Registration<
    SimdCrossCompilerDeterminismTest,
    rt::MemberFn,
    RegistrationWithSeedsBase<RegistrationWithDomainsBase<TupleWasmOpcodeWasmOpcodeSimd128>>,
>;

pub type RegistrationModule = RegistrationDefaultRegistrationBase<
    TypeCanonicalizerTest,
    rt::MemberFn,
    DefaultRegistrationBase1<vector<Module, allocator<Module>>>,
>;

pub type RegistrationI32RegistrationWithDomainsBase = Registration<
    ModuleGenerationTest,
    rt::MemberFn,
    RegistrationWithSeedsBase<RegistrationWithDomainsBase<TupleI32I32U8Allocator>>,
>;

impl RegistrationI32RegistrationWithDomainsBase {
    #[inline]
    pub unsafe fn destroy_module_generation_test(this: *mut Self) {
        BasicTestInfo::destroy(&raw mut (*this).test_info);
        RegistrationWithSeedsBase::<RegistrationWithDomainsBase<TupleI32I32U8Allocator>>::destroy_i32(
            this as *mut RegistrationWithSeedsBase<RegistrationWithDomainsBase<TupleI32I32U8Allocator>>,
        );
    }
}

impl<Fixture: Copy, TargetFunction: Copy, T: Copy, U: Copy>
    RegistrationDefaultRegistrationBase<Fixture, TargetFunction, DefaultRegistrationBase2<T, U>>
{
    /// Registers a domain for each parameter of the property function. This is the
    /// recommended approach when domains are explicitly listed as part of the fuzz
    /// test definition. For example:
    ///
    /// void MyProperty(std::string s, int n) { ... }
    /// FUZZ_TEST(MySuite, MyProperty).with_domains(String(), Positive<int>());
    #[inline]
    pub unsafe fn with_domains_move<V: Copy, NewDomains0: Copy, NewDomains1: Copy, W: Copy, X: Copy>(
        ret: *mut Registration<Fixture, TargetFunction, RegistrationWithDomainsBase<V>>,
        this: *mut Self,
        domains: *mut NewDomains0,
        domains_2: *mut NewDomains1,
    ) where
        DomainModel<AggregateOfImpl<V, { RequireCustomCorpusType::No as i32 }, NewDomains0, NewDomains1, W, X>, V>:
            rt::Destroy
                + Construct<AggregateOfImpl<V, { RequireCustomCorpusType::No as i32 }, NewDomains0, NewDomains1, W, X>>
                + ConstructWithDomain<
                    AggregateOfImpl<V, { RequireCustomCorpusType::No as i32 }, NewDomains0, NewDomains1, W, X>,
                >,
        NewDomains0:
            rt::Destroy + memory_pool::ConstructMove<*mut NewDomains0, 0, (), (), (), (), (), (), (), (), (), ()>,
        NewDomains1:
            rt::Destroy + memory_pool::ConstructMove<*mut NewDomains1, 0, (), (), (), (), (), (), (), (), (), ()>,
        unique_ptr<
            DomainModel<AggregateOfImpl<V, { RequireCustomCorpusType::No as i32 }, NewDomains0, NewDomains1, W, X>, V>,
            default_delete<
                DomainModel<
                    AggregateOfImpl<V, { RequireCustomCorpusType::No as i32 }, NewDomains0, NewDomains1, W, X>,
                    V,
                >,
            >,
        >: rt::Destroy,
        RegistrationWithDomainsBase<V>: rt::Destroy,
        AggregateOfImpl<V, { RequireCustomCorpusType::No as i32 }, NewDomains0, NewDomains1, W, X>: rt::Destroy,
        __policy_func<unsafe fn(*mut vector<V, allocator<V>>, *const __policy_storage)>: New,
        X: ConstructI32<NewDomains0, NewDomains1>,
        Domain<V>: memory_pool::ConstructMove<*const Domain<V>, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        {
            rt::temp!(t, NewDomains0);
            rt::temp!(t_2, NewDomains1);
            rt::temp!(t_3, AggregateOfImpl<V, { RequireCustomCorpusType::No as i32 }, NewDomains0, NewDomains1, W, X>);
            tuple_of_2::<V, NewDomains0, NewDomains1, W, X>(
                t_3.p(),
                {
                    <NewDomains0 as memory_pool::ConstructMove<
                        *mut NewDomains0,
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
                    >>::construct_move(t.p(), domains);
                    t.live()
                },
                {
                    <NewDomains1 as memory_pool::ConstructMove<
                        *mut NewDomains1,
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
                    >>::construct_move(t_2.p(), domains_2);
                    t_2.live()
                },
            );
            Self::with_domains::<
                V,
                AggregateOfImpl<V, { RequireCustomCorpusType::No as i32 }, NewDomains0, NewDomains1, W, X>,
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
                W,
            >(ret, this, t_3.live());
        }
    }
}

impl RegistrationDefaultRegistrationBase<JSONTest, rt::MemberFn, DefaultRegistrationBase1<string>> {
    #[inline]
    pub unsafe fn with_domains_move_fn(
        ret: *mut Registration<JSONTest, rt::MemberFn, RegistrationWithDomainsBase<TupleStringBasicStringI8>>,
        this: *mut Self,
        domains: *mut MapImplValue,
    ) {
        {
            rt::temp!(t, MapImplValue);
            rt::temp!(t_2, AggregateOfImplFn);
            tuple_of_fn(t_2.p(), {
                MapImplValue::construct_move_fn(t.p(), domains);
                t.live()
            });
            Self::with_domains::<
                TupleStringBasicStringI8,
                AggregateOfImplFn,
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
                TupleTuple<TupleCopyableAny>,
            >(ret, this, t_2.live());
        }
    }
}

impl<Fixture: Copy, T: Copy> RegistrationDefaultRegistrationBase<Fixture, rt::MemberFn, DefaultRegistrationBase1<T>> {
    #[inline]
    pub unsafe fn with_domains_move<U: Copy, NewDomains0: Copy, V: Copy, W: Copy>(
        ret: *mut Registration<Fixture, rt::MemberFn, RegistrationWithDomainsBase<U>>,
        this: *mut Self,
        domains: *mut NewDomains0,
    ) where
        DomainModel<AggregateOfImpl1<U, { RequireCustomCorpusType::No as i32 }, NewDomains0, V, W>, U>:
            rt::Destroy
                + Construct<AggregateOfImpl1<U, { RequireCustomCorpusType::No as i32 }, NewDomains0, V, W>>
                + ConstructWithDomain<AggregateOfImpl1<U, { RequireCustomCorpusType::No as i32 }, NewDomains0, V, W>>,
        NewDomains0:
            rt::Destroy + memory_pool::ConstructMove<*mut NewDomains0, 0, (), (), (), (), (), (), (), (), (), ()>,
        unique_ptr<
            DomainModel<AggregateOfImpl1<U, { RequireCustomCorpusType::No as i32 }, NewDomains0, V, W>, U>,
            default_delete<
                DomainModel<AggregateOfImpl1<U, { RequireCustomCorpusType::No as i32 }, NewDomains0, V, W>, U>,
            >,
        >: rt::Destroy,
        RegistrationWithDomainsBase<U>: rt::Destroy,
        AggregateOfImpl1<U, { RequireCustomCorpusType::No as i32 }, NewDomains0, V, W>: rt::Destroy,
        __policy_func<unsafe fn(*mut vector<U, allocator<U>>, *const __policy_storage)>: New,
        W: aggregate_of_impl::Construct<NewDomains0>,
        Domain<U>: memory_pool::ConstructMove<*const Domain<U>, 0, (), (), (), (), (), (), (), (), (), ()>,
    {
        {
            rt::temp!(t, NewDomains0);
            rt::temp!(t_2, AggregateOfImpl1<U, { RequireCustomCorpusType::No as i32 }, NewDomains0, V, W>);
            tuple_of::<U, NewDomains0, V, W>(t_2.p(), {
                <NewDomains0 as memory_pool::ConstructMove<
                    *mut NewDomains0,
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
                >>::construct_move(t.p(), domains);
                t.live()
            });
            Self::with_domains::<
                U,
                AggregateOfImpl1<U, { RequireCustomCorpusType::No as i32 }, NewDomains0, V, W>,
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
                V,
            >(ret, this, t_2.live());
        }
    }
}

impl<Fixture: Copy, T: Copy, U: Copy, V: Copy>
    RegistrationDefaultRegistrationBase<Fixture, rt::MemberFn, DefaultRegistrationBase<T, U, V>>
{
    #[inline]
    pub unsafe fn with_domains_move<NewDomains0: Copy, W: Copy, X: Copy, Y: Copy>(
        ret: *mut Registration<Fixture, rt::MemberFn, RegistrationWithDomainsBase<tuple<T, U, V>>>,
        this: *mut Self,
        domains: *mut NewDomains0,
        domains_2: *mut Domain<U>,
        domains_3: *mut Domain<V>,
    ) where
        DomainModel<
            AggregateOfImpl3<
                tuple<T, U, V>,
                { RequireCustomCorpusType::No as i32 },
                NewDomains0,
                Domain<U>,
                Domain<V>,
                W,
            >,
            tuple<T, U, V>,
        >: rt::Destroy
            + Construct<
                AggregateOfImpl3<
                    tuple<T, U, V>,
                    { RequireCustomCorpusType::No as i32 },
                    NewDomains0,
                    Domain<U>,
                    Domain<V>,
                    W,
                >,
            > + TypedClone<tuple<T, U, V>>
            + ConstructWithDomain<
                AggregateOfImpl3<
                    tuple<T, U, V>,
                    { RequireCustomCorpusType::No as i32 },
                    NewDomains0,
                    Domain<U>,
                    Domain<V>,
                    W,
                >,
            >,
        NewDomains0: rt::Destroy + NewWithZone<*mut NewDomains0, (), false, (), (), false>,
        Domain<U>:
            rt::Destroy + memory_pool::ConstructMove<*const Domain<U>, 0, (), (), (), (), (), (), (), (), (), ()>,
        Domain<V>:
            rt::Destroy + memory_pool::ConstructMove<*const Domain<V>, 0, (), (), (), (), (), (), (), (), (), ()>,
        unique_ptr<
            DomainModel<
                AggregateOfImpl3<
                    tuple<T, U, V>,
                    { RequireCustomCorpusType::No as i32 },
                    NewDomains0,
                    Domain<U>,
                    Domain<V>,
                    W,
                >,
                tuple<T, U, V>,
            >,
            default_delete<
                DomainModel<
                    AggregateOfImpl3<
                        tuple<T, U, V>,
                        { RequireCustomCorpusType::No as i32 },
                        NewDomains0,
                        Domain<U>,
                        Domain<V>,
                        W,
                    >,
                    tuple<T, U, V>,
                >,
            >,
        >: rt::Destroy,
        RegistrationWithDomainsBase<tuple<T, U, V>>: rt::Destroy,
        unique_ptr<TypedDomainConcept<tuple<T, U, V>>, default_delete<TypedDomainConcept<tuple<T, U, V>>>>: rt::Destroy,
        AggregateOfImpl3<tuple<T, U, V>, { RequireCustomCorpusType::No as i32 }, NewDomains0, Domain<U>, Domain<V>, W>:
            rt::Destroy,
        __policy_func<unsafe fn(*mut vector<tuple<T, U, V>, allocator<tuple<T, U, V>>>, *const __policy_storage)>: New,
        tuple<NewDomains0, Domain<U>, Domain<V>>:
            ConstructBool<*mut NewDomains0, *mut Domain<U>, Domain<V>, NewDomains0>,
    {
        {
            rt::temp!(t, NewDomains0);
            rt::temp!(t_2, Domain<U>);
            rt::temp!(t_3, Domain<V>);
            rt::temp!(
                t_4,
                AggregateOfImpl3<
                    tuple<T, U, V>,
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
                    *t.p() = <NewDomains0 as NewWithZone<*mut NewDomains0, (), false, (), (), false>>::new(domains);
                    t.live()
                },
                {
                    <Domain<U> as memory_pool::ConstructMove<
                        *const Domain<U>,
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
                    >>::construct_move(t_2.p(), domains_2);
                    t_2.live()
                },
                {
                    <Domain<V> as memory_pool::ConstructMove<
                        *const Domain<V>,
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
                    >>::construct_move(t_3.p(), domains_3);
                    t_3.live()
                },
            );
            Self::with_domains::<
                tuple<T, U, V>,
                AggregateOfImpl3<
                    tuple<T, U, V>,
                    { RequireCustomCorpusType::No as i32 },
                    NewDomains0,
                    Domain<U>,
                    Domain<V>,
                    W,
                >,
                X,
                Y,
                NewDomains0,
                Domain<U>,
                Domain<V>,
                W,
                CopyableAny,
                CopyableAny,
                (),
                (),
                tuple<W, CopyableAny, CopyableAny>,
            >(ret, this, t_4.live());
        }
    }
}

impl RegistrationWasmOpcodeDefaultRegistrationBase {
    #[inline]
    pub unsafe fn with_domains_move_wasm_opcode(
        ret: *mut Registration<
            Float32CrossCompilerDeterminismTest,
            rt::MemberFn,
            RegistrationWithDomainsBase<TupleWasmOpcode>,
        >,
        this: *mut Self,
        domains: *mut ElementOfImplWasmOpcode,
        domains_2: *mut Domain<Float32>,
    ) {
        {
            rt::temp!(t, ElementOfImplWasmOpcode);
            rt::temp!(t_2, Domain<Float32>);
            rt::temp!(t_3, AggregateOfImplWasmOpcode);
            tuple_of_wasm_opcode(
                t_3.p(),
                {
                    *t.p() = ElementOfImplWasmOpcode::new_move(domains);
                    t.live()
                },
                {
                    Domain::<Float32>::construct_copy::<
                        unsafe fn(*mut TypedDomainConcept<Float32>, BitGenRef) -> Float32,
                        unsafe fn(*const TypedDomainConcept<Float32>, *const CopyableAny) -> Float32,
                        ReversibleMapImplArbitraryFloat32Closure,
                    >(t_2.p(), domains_2);
                    t_2.live()
                },
            );
            Self::with_domains::<
                TupleWasmOpcode,
                AggregateOfImplWasmOpcode,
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
                TupleElementOfImplCorpusTypeCopyableAny,
            >(ret, this, t_3.live());
        }
    }
}

impl
    RegistrationDefaultRegistrationBase<
        SimdCrossCompilerDeterminismTest,
        rt::MemberFn,
        DefaultRegistrationBaseSimd128Simd128,
    >
{
    #[inline]
    pub unsafe fn with_domains_move(
        ret: *mut Registration<
            SimdCrossCompilerDeterminismTest,
            rt::MemberFn,
            RegistrationWithDomainsBase<TupleSimd128ArraySimd128>,
        >,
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
            rt::temp!(t_5, AggregateOfImplI32InRangeImplSimd128);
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
                TupleSimd128ArraySimd128,
                AggregateOfImplI32InRangeImplSimd128,
                unsafe fn(*mut TypedDomainConcept<TupleSimd128ArraySimd128>, BitGenRef) -> TupleSimd128ArraySimd128,
                unsafe fn(
                    *const TypedDomainConcept<TupleSimd128ArraySimd128>,
                    *const CopyableAny,
                ) -> TupleSimd128ArraySimd128,
                AggregateOfImplSimd128DomainSimd128Domain,
                Domain<FuzzExtMulPairwiseTree>,
                InRangeImpl<i32>,
                ArbitraryImplBool,
                tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>,
                CopyableAny,
                i32,
                bool,
                TupleCopyableAnyTupleCopyableAny,
            >(ret, this, t_5.live());
        }
    }
}

impl
    RegistrationDefaultRegistrationBase<
        SimdCrossCompilerDeterminismTest,
        rt::MemberFn,
        DefaultRegistrationBaseSimd128WasmOpcode,
    >
{
    #[inline]
    pub unsafe fn with_domains_move(
        ret: *mut Registration<
            SimdCrossCompilerDeterminismTest,
            rt::MemberFn,
            RegistrationWithDomainsBase<TupleWasmOpcodeBoolSimd128>,
        >,
        this: *mut Self,
        domains: *mut ElementOfImplWasmOpcode,
        domains_2: *mut AggregateOfImplSimd128DomainSimd128,
        domains_3: *mut InRangeImpl<i32>,
        domains_4: *mut ArbitraryImplBool,
    ) {
        {
            rt::temp!(t, ElementOfImplWasmOpcode);
            rt::temp!(t_2, AggregateOfImplSimd128DomainSimd128);
            rt::temp!(t_3, InRangeImpl<i32>);
            rt::temp!(t_4, ArbitraryImplBool);
            rt::temp!(t_5, AggregateOfImplI32InRangeImplWasmOpcode);
            tuple_of_simd128(
                t_5.p(),
                {
                    *t.p() = ElementOfImplWasmOpcode::new_move(domains);
                    t.live()
                },
                {
                    AggregateOfImplSimd128DomainSimd128::construct_move(t_2.p(), domains_2);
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
                TupleWasmOpcodeBoolSimd128,
                AggregateOfImplI32InRangeImplWasmOpcode,
                unsafe fn(*mut TypedDomainConcept<TupleWasmOpcodeBoolSimd128>, BitGenRef) -> TupleWasmOpcodeBoolSimd128,
                unsafe fn(
                    *const TypedDomainConcept<TupleWasmOpcodeBoolSimd128>,
                    *const CopyableAny,
                ) -> TupleWasmOpcodeBoolSimd128,
                ElementOfImplWasmOpcode,
                AggregateOfImplSimd128DomainSimd128,
                InRangeImpl<i32>,
                ArbitraryImplBool,
                ElementOfImplCorpusType,
                tuple<CopyableAny, CopyableAny, CopyableAny>,
                i32,
                bool,
                TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
            >(ret, this, t_5.live());
        }
    }
}

impl
    RegistrationDefaultRegistrationBase<
        SimdCrossCompilerDeterminismTest,
        rt::MemberFn,
        DefaultRegistrationBaseFuzzBinopOp,
    >
{
    #[inline]
    pub unsafe fn with_domains_move(
        ret: *mut Registration<
            SimdCrossCompilerDeterminismTest,
            rt::MemberFn,
            RegistrationWithDomainsBase<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>,
        >,
        this: *mut Self,
        domains: *mut ElementOfImplWasmOpcode,
        domains_2: *mut ElementOfImplWasmOpcode,
        domains_3: *mut Domain<Simd128>,
        domains_4: *mut FilterImpl<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>,
    ) {
        {
            rt::temp!(t, ElementOfImplWasmOpcode);
            rt::temp!(t_4, ElementOfImplWasmOpcode);
            rt::temp!(t_2, Domain<Simd128>);
            rt::temp!(t_3, FilterImpl<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>);
            rt::temp!(t_5, AggregateOfImplSimd128DomainFuzzBinopOp);
            tuple_of_wasm_opcode_2(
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
                        unsafe fn(*mut TypedDomainConcept<Simd128>, BitGenRef) -> Simd128,
                        unsafe fn(*const TypedDomainConcept<Simd128>, *const CopyableAny) -> Simd128,
                        ReversibleMapImplArbitrarySimdClosure,
                    >(t_2.p(), domains_3);
                    t_2.live()
                },
                {
                    FilterImpl::<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>::construct_move(t_3.p(), domains_4);
                    t_3.live()
                },
            );
            Self::with_domains::<
                TupleWasmOpcodeFuzzBinopOpFuzzBinopOp,
                AggregateOfImplSimd128DomainFuzzBinopOp,
                unsafe fn(
                    *mut TupleWasmOpcodeFuzzBinopOpFuzzBinopOp,
                    *mut TypedDomainConcept<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>,
                    BitGenRef,
                ),
                unsafe fn(
                    *mut TupleWasmOpcodeFuzzBinopOpFuzzBinopOp,
                    *const TypedDomainConcept<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>,
                    *const CopyableAny,
                ),
                ElementOfImplWasmOpcode,
                ElementOfImplWasmOpcode,
                Domain<Simd128>,
                FilterImpl<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>,
                ElementOfImplCorpusType,
                ElementOfImplCorpusType,
                CopyableAny,
                CopyableAny,
                tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, CopyableAny, CopyableAny>,
            >(ret, this, t_5.live());
        }
    }
}

impl
    RegistrationDefaultRegistrationBase<SimdCrossCompilerDeterminismTest, rt::MemberFn, DefaultRegistrationBaseU8Array>
{
    #[inline]
    pub unsafe fn with_domains_move(
        ret: *mut Registration<
            SimdCrossCompilerDeterminismTest,
            rt::MemberFn,
            RegistrationWithDomainsBase<TupleWasmOpcodeSimd128Simd128>,
        >,
        this: *mut Self,
        domains: *mut ElementOfImplWasmOpcode,
        domains_2: *mut ElementOfImplWasmOpcode,
        domains_3: *mut ElementOfImplWasmOpcode,
        domains_4: *mut AggregateOfImplSimd128DomainSimd128Domain,
        domains_5: *mut AggregateOfImplU8InRangeImplU8,
        domains_6: *mut AggregateOfImplU8InRangeImplU8,
        domains_7: *mut AggregateOfImplU8InRangeImplU8,
        domains_8: *mut AggregateOfImplU8InRangeImplU8,
        domains_9: *mut AggregateOfImplU8InRangeImplU8,
        domains_10: *mut AggregateOfImplU8InRangeImplU8,
        domains_11: *mut InRangeImpl<i32>,
        domains_12: *mut ArbitraryImplBool,
    ) {
        {
            rt::temp!(t, ElementOfImplWasmOpcode);
            rt::temp!(t_10, ElementOfImplWasmOpcode);
            rt::temp!(t_11, ElementOfImplWasmOpcode);
            rt::temp!(t_2, AggregateOfImplSimd128DomainSimd128Domain);
            rt::temp!(t_3, AggregateOfImplU8InRangeImplU8);
            rt::temp!(t_4, AggregateOfImplU8InRangeImplU8);
            rt::temp!(t_5, AggregateOfImplU8InRangeImplU8);
            rt::temp!(t_6, AggregateOfImplU8InRangeImplU8);
            rt::temp!(t_7, AggregateOfImplU8InRangeImplU8);
            rt::temp!(t_8, AggregateOfImplU8InRangeImplU8);
            rt::temp!(t_9, InRangeImpl<i32>);
            rt::temp!(t_12, ArbitraryImplBool);
            rt::temp!(t_13, AggregateOfImplWasmOpcodeElementOfImplSimd128);
            tuple_of_u8_array(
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
                    AggregateOfImplU8InRangeImplU8::construct_move(t_3.p(), domains_5);
                    t_3.live()
                },
                {
                    AggregateOfImplU8InRangeImplU8::construct_move(t_4.p(), domains_6);
                    t_4.live()
                },
                {
                    AggregateOfImplU8InRangeImplU8::construct_move(t_5.p(), domains_7);
                    t_5.live()
                },
                {
                    AggregateOfImplU8InRangeImplU8::construct_move(t_6.p(), domains_8);
                    t_6.live()
                },
                {
                    AggregateOfImplU8InRangeImplU8::construct_move(t_7.p(), domains_9);
                    t_7.live()
                },
                {
                    AggregateOfImplU8InRangeImplU8::construct_move(t_8.p(), domains_10);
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
            Self::with_domains::<
                TupleWasmOpcodeSimd128Simd128,
                AggregateOfImplWasmOpcodeElementOfImplSimd128,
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
                TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2,
            >(ret, this, t_13.live());
        }
    }
}

impl
    RegistrationDefaultRegistrationBase<
        SimdCrossCompilerDeterminismTest,
        rt::MemberFn,
        DefaultRegistrationBaseSimd128Array,
    >
{
    #[inline]
    pub unsafe fn with_domains_move(
        ret: *mut Registration<
            SimdCrossCompilerDeterminismTest,
            rt::MemberFn,
            RegistrationWithDomainsBase<TupleWasmOpcodeWasmOpcodeSimd128>,
        >,
        this: *mut Self,
        domains: *mut ElementOfImplWasmOpcode,
        domains_2: *mut ElementOfImplWasmOpcode,
        domains_3: *mut ElementOfImplWasmOpcode,
        domains_4: *mut ElementOfImplWasmOpcode,
        domains_5: *mut AggregateOfImplSimd128,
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
            rt::temp!(t_2, AggregateOfImplSimd128);
            rt::temp!(t_3, OneOfImplI32);
            rt::temp!(t_4, InRangeImpl<u8>);
            rt::temp!(t_5, InRangeImpl<i32>);
            rt::temp!(t_9, ArbitraryImplBool);
            rt::temp!(t_10, AggregateOfImplWasmOpcodeElementOfImplWasmOpcode);
            tuple_of_i32_element_of_impl(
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
                    AggregateOfImplSimd128::construct_move(t_2.p(), domains_5);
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
            Self::with_domains::<
                TupleWasmOpcodeWasmOpcodeSimd128,
                AggregateOfImplWasmOpcodeElementOfImplWasmOpcode,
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
                TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
            >(ret, this, t_10.live());
        }
    }
}

impl RegistrationDefaultRegistrationBase<ModuleGenerationTest, rt::MemberFn, DefaultRegistrationBaseU8Allocator> {
    #[inline]
    pub unsafe fn with_domains_move_i32(
        ret: *mut Registration<ModuleGenerationTest, rt::MemberFn, RegistrationWithDomainsBase<TupleI32I32U8>>,
        this: *mut Self,
        domains: *mut ArbitraryImpl<i32>,
        domains_2: *mut ArbitraryImpl<i32>,
        domains_3: *mut SequenceContainerOfImplU8,
    ) {
        {
            rt::temp!(t, ArbitraryImpl<i32>);
            rt::temp!(t_3, ArbitraryImpl<i32>);
            rt::temp!(t_2, SequenceContainerOfImplU8);
            rt::temp!(t_4, AggregateOfImplU8SequenceContainerOfImplI32);
            tuple_of_u8_vector(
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
            Self::with_domains::<
                TupleI32I32U8,
                AggregateOfImplU8SequenceContainerOfImplI32,
                unsafe fn(*mut TupleI32I32U8, *mut TypedDomainConcept<TupleI32I32U8>, BitGenRef),
                unsafe fn(*mut TupleI32I32U8, *const TypedDomainConcept<TupleI32I32U8>, *const CopyableAny),
                ArbitraryImpl<i32>,
                ArbitraryImpl<i32>,
                SequenceContainerOfImplU8,
                i32,
                i32,
                vector<u8, allocator<u8>>,
                (),
                (),
                TupleI32I32U8,
            >(ret, this, t_4.live());
        }
    }
}

impl RegistrationDefaultRegistrationBase<ModuleGenerationTest, rt::MemberFn, DefaultRegistrationBaseU8> {
    #[inline]
    pub unsafe fn with_domains_move(
        ret: *mut Registration<ModuleGenerationTest, rt::MemberFn, RegistrationWithDomainsBase<TupleI32I32U8Allocator>>,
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
            rt::temp!(t_5, AggregateOfImplU8SequenceContainerOfImplBool);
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
                TupleI32I32U8Allocator,
                AggregateOfImplU8SequenceContainerOfImplBool,
                unsafe fn(*mut TupleI32I32U8Allocator, *mut TypedDomainConcept<TupleI32I32U8Allocator>, BitGenRef),
                unsafe fn(
                    *mut TupleI32I32U8Allocator,
                    *const TypedDomainConcept<TupleI32I32U8Allocator>,
                    *const CopyableAny,
                ),
                ArbitraryImpl<i32>,
                ArbitraryImpl<i32>,
                SequenceContainerOfImplU8,
                ArbitraryImplBool,
                i32,
                i32,
                vector<u8, allocator<u8>>,
                bool,
                TupleI32I32U8Allocator,
            >(ret, this, t_5.live());
        }
    }
}

impl Registration<Float32CrossCompilerDeterminismTest, rt::MemberFn, RegistrationWithSeedsBaseWasmOpcode> {
    #[inline]
    pub unsafe fn report_bad_seed_float32_cross_compiler_determinism_test(
        this: *mut Self,
        seed: *const tuple<WasmOpcode, Float32, Float32>,
        status: *const Status,
    ) {
        {
            rt::temp!(t, string);
            f_print_f_2::<524292, 524292, 655355, string, string, string, i32, *const string, string>(
                *stderr.p(),
                &FormatSpecTemplate524292::new(c"\n[!] Skipping WithSeeds() value in %s.%s:\n%s:%d: %s:\n{".as_ptr()),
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
        let mut print_one_arg = RegistrationReportBadSeedClosureFloat32CrossCompilerDeterminismTest {
            seed,
            first: true,
            _of: std::marker::PhantomData,
        };
        apply_index_report_bad_seed_closure(RegistrationReportBadSeedClosureFloat32CrossCompilerDeterminismTest_2 {
            print_one_arg: &raw mut print_one_arg,
            _of: std::marker::PhantomData,
        });
        f_print_f_io_file(*stderr.p(), &FormatSpecTemplate0::new(c"}\n\n".as_ptr()));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegistrationReportBadSeedClosure<Fixture, T> {
    pub seed: *const T,
    pub first: bool,
    pub _of: std::marker::PhantomData<Fixture>,
}

impl RegistrationReportBadSeedClosure<Float32CrossCompilerDeterminismTest, TupleWasmOpcode> {
    #[inline]
    pub unsafe fn call(this: *mut Self, i: integral_constant<usize>) {
        if !(*this).first {
            f_print_f_io_file(*stderr.p(), &FormatSpecTemplate0::new(c", ".as_ptr()));
        }
        (*this).first = false;
        IntegralPrinter::print_user_value_wasm_opcode(
            &autodetect_type_printer(),
            *get_copy_float32_0((*this).seed),
            FormatRawSink::new::<ostream>(cerr.p()),
            PrintMode::HumanReadable,
        );
    }

    #[inline]
    pub unsafe fn call_usize(this: *mut Self, i: integral_constant<usize>) {
        if !(*this).first {
            f_print_f_io_file(*stderr.p(), &FormatSpecTemplate0::new(c", ".as_ptr()));
        }
        (*this).first = false;
        CustomPrinter::print_user_value::<Float32>(
            &mut autodetect_type_printer_4(),
            get_copy_float32_1((*this).seed),
            FormatRawSink::new::<ostream>(cerr.p()),
            PrintMode::HumanReadable,
        );
    }
}

impl RegistrationReportBadSeedClosureFloat32CrossCompilerDeterminismTest {
    #[inline]
    pub unsafe fn call_float32(this: *mut Self, i: integral_constant<usize>) {
        if !(*this).first {
            f_print_f_io_file(*stderr.p(), &FormatSpecTemplate0::new(c", ".as_ptr()));
        }
        (*this).first = false;
        IntegralPrinter::print_user_value_wasm_opcode(
            &autodetect_type_printer(),
            *get_copy_0_tuple::<WasmOpcode, Float32, Float32>((*this).seed),
            FormatRawSink::new::<ostream>(cerr.p()),
            PrintMode::HumanReadable,
        );
    }

    #[inline]
    pub unsafe fn call<const N: usize>(this: *mut Self, i: integral_constant<usize>)
    where
        *const tuple<WasmOpcode, Float32, Float32>: assembler::Get<*const Float32, N, WasmOpcode, Float32, Float32>,
    {
        if !(*this).first {
            f_print_f_io_file(*stderr.p(), &FormatSpecTemplate0::new(c", ".as_ptr()));
        }
        (*this).first = false;
        CustomPrinter::print_user_value::<Float32>(
            &mut autodetect_type_printer_4(),
            <*const tuple<WasmOpcode, Float32, Float32> as assembler::Get<
                *const Float32,
                N,
                WasmOpcode,
                Float32,
                Float32,
            >>::get((*this).seed),
            FormatRawSink::new::<ostream>(cerr.p()),
            PrintMode::HumanReadable,
        );
    }
}

impl RegistrationReportBadSeedClosure<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeBoolSimd128> {
    #[inline]
    pub unsafe fn call_i32(this: *mut Self, i: integral_constant<usize>) {
        if !(*this).first {
            f_print_f_io_file(*stderr.p(), &FormatSpecTemplate0::new(c", ".as_ptr()));
        }
        (*this).first = false;
        IntegralPrinter::print_user_value_wasm_opcode(
            &autodetect_type_printer(),
            *get_copy_0_3::<WasmOpcode, array<Simd128, 3>, i32, bool>((*this).seed),
            FormatRawSink::new::<ostream>(cerr.p()),
            PrintMode::HumanReadable,
        );
    }

    #[inline]
    pub unsafe fn call_i32_2(this: *mut Self, i: integral_constant<usize>) {
        if !(*this).first {
            f_print_f_io_file(*stderr.p(), &FormatSpecTemplate0::new(c", ".as_ptr()));
        }
        (*this).first = false;
        AutodetectAggregatePrinter::print_user_value_simd128_2(
            &mut autodetect_type_printer_3(),
            get_copy_1_3::<WasmOpcode, array<Simd128, 3>, i32, bool>((*this).seed),
            FormatRawSink::new::<ostream>(cerr.p()),
            PrintMode::HumanReadable,
        );
    }
}

impl<Fixture: Copy, T: Copy, U: Copy, V: Copy> RegistrationReportBadSeedClosure<Fixture, tuple_4<T, U, V, bool>> {
    #[inline]
    pub unsafe fn call<const N: usize>(this: *mut Self, i: integral_constant<usize>)
    where
        *const tuple_4<T, U, V, bool>: template_utils::Get<*const i32, N, T, U, V, bool, 0>,
    {
        if !(*this).first {
            f_print_f_io_file(*stderr.p(), &FormatSpecTemplate0::new(c", ".as_ptr()));
        }
        (*this).first = false;
        IntegralPrinter::print_user_value::<i32, Int128>(
            &autodetect_type_printer(),
            *<*const tuple_4<T, U, V, bool> as template_utils::Get<*const i32, N, T, U, V, bool, 0>>::get((*this).seed),
            FormatRawSink::new::<ostream>(cerr.p()),
            PrintMode::HumanReadable,
        );
    }

    #[inline]
    pub unsafe fn call_2(this: *mut Self, i: integral_constant<usize>) {
        if !(*this).first {
            f_print_f_io_file(*stderr.p(), &FormatSpecTemplate0::new(c", ".as_ptr()));
        }
        (*this).first = false;
        IntegralPrinter::print_user_value_bool(
            &autodetect_type_printer(),
            *get_copy_3_2::<T, U, V, bool>((*this).seed),
            FormatRawSink::new::<ostream>(cerr.p()),
            PrintMode::HumanReadable,
        );
    }
}

impl RegistrationReportBadSeedClosure<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeWasmOpcodeSimd128> {
    #[inline]
    pub unsafe fn call<const N: usize>(this: *mut Self, i: integral_constant<usize>)
    where
        *const TupleWasmOpcodeWasmOpcodeSimd128: Get<N>,
    {
        if !(*this).first {
            f_print_f_io_file(*stderr.p(), &FormatSpecTemplate0::new(c", ".as_ptr()));
        }
        (*this).first = false;
        IntegralPrinter::print_user_value_wasm_opcode(
            &autodetect_type_printer(),
            *<*const TupleWasmOpcodeWasmOpcodeSimd128 as Get<N>>::get((*this).seed),
            FormatRawSink::new::<ostream>(cerr.p()),
            PrintMode::HumanReadable,
        );
    }

    #[inline]
    pub unsafe fn call_2<T: Copy, const N: usize>(this: *mut Self, i: integral_constant<usize>)
    where
        IntegralPrinter: PrintUserValueI32<T>,
        *const TupleWasmOpcodeWasmOpcodeSimd128: Get_2<T, N>,
    {
        if !(*this).first {
            f_print_f_io_file(*stderr.p(), &FormatSpecTemplate0::new(c", ".as_ptr()));
        }
        (*this).first = false;
        <IntegralPrinter as PrintUserValueI32<T>>::print_user_value(
            &autodetect_type_printer(),
            *<*const TupleWasmOpcodeWasmOpcodeSimd128 as Get_2<T, N>>::get((*this).seed),
            FormatRawSink::new::<ostream>(cerr.p()),
            PrintMode::HumanReadable,
        );
    }

    #[inline]
    pub unsafe fn call_wasm_opcode(this: *mut Self, i: integral_constant<usize>) {
        if !(*this).first {
            f_print_f_io_file(*stderr.p(), &FormatSpecTemplate0::new(c", ".as_ptr()));
        }
        (*this).first = false;
        AutodetectAggregatePrinter::print_user_value_simd128(
            &mut autodetect_type_printer_3(),
            get_copy_wasm_opcode_4((*this).seed),
            FormatRawSink::new::<ostream>(cerr.p()),
            PrintMode::HumanReadable,
        );
    }

    #[inline]
    pub unsafe fn call_wasm_opcode_2(this: *mut Self, i: integral_constant<usize>) {
        if !(*this).first {
            f_print_f_io_file(*stderr.p(), &FormatSpecTemplate0::new(c", ".as_ptr()));
        }
        (*this).first = false;
        IntegralPrinter::print_user_value_bool(
            &autodetect_type_printer(),
            *get_copy_wasm_opcode_8((*this).seed),
            FormatRawSink::new::<ostream>(cerr.p()),
            PrintMode::HumanReadable,
        );
    }
}

impl RegistrationReportBadSeedClosure<ModuleGenerationTest, TupleI32I32U8Allocator> {
    #[inline]
    pub unsafe fn call_u8(this: *mut Self, i: integral_constant<usize>) {
        if !(*this).first {
            f_print_f_io_file(*stderr.p(), &FormatSpecTemplate0::new(c", ".as_ptr()));
        }
        (*this).first = false;
        autodetect_type_printer_5().print_user_value_u8(
            get_copy_2_tuple::<i32, i32, vector<u8, allocator<u8>>, bool>((*this).seed),
            FormatRawSink::new::<ostream>(cerr.p()),
            PrintMode::HumanReadable,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegistrationReportBadSeedClosure_2<Fixture, T> {
    pub print_one_arg: *mut RegistrationReportBadSeedClosure<Fixture, T>,
    pub _of: std::marker::PhantomData<Fixture>,
}

impl RegistrationReportBadSeedClosure_2<Float32CrossCompilerDeterminismTest, TupleWasmOpcode> {
    #[inline]
    pub unsafe fn call(this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>) {
        RegistrationReportBadSeedClosure::<Float32CrossCompilerDeterminismTest, TupleWasmOpcode>::call(
            (*this).print_one_arg,
            i,
        );
        RegistrationReportBadSeedClosure::<Float32CrossCompilerDeterminismTest, TupleWasmOpcode>::call_usize(
            (*this).print_one_arg,
            i_2,
        );
    }
}

impl RegistrationReportBadSeedClosureFloat32CrossCompilerDeterminismTest_2 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) {
        RegistrationReportBadSeedClosureFloat32CrossCompilerDeterminismTest::call_float32((*this).print_one_arg, i);
        RegistrationReportBadSeedClosureFloat32CrossCompilerDeterminismTest::call::<1>((*this).print_one_arg, i_2);
        RegistrationReportBadSeedClosureFloat32CrossCompilerDeterminismTest::call::<2>((*this).print_one_arg, i_3);
    }
}

impl RegistrationReportBadSeedClosure_2<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeBoolSimd128> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
        i_4: integral_constant<usize>,
    ) {
        RegistrationReportBadSeedClosure::<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeBoolSimd128>::call_i32(
            (*this).print_one_arg,
            i,
        );
        RegistrationReportBadSeedClosure::<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeBoolSimd128>::call_i32_2(
            (*this).print_one_arg,
            i_2,
        );
        RegistrationReportBadSeedClosure::<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeBoolSimd128>::call::<2>(
            (*this).print_one_arg,
            i_3,
        );
        RegistrationReportBadSeedClosure::<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeBoolSimd128>::call_2(
            (*this).print_one_arg,
            i_4,
        );
    }
}

impl RegistrationReportBadSeedClosure_2<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeWasmOpcodeSimd128> {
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
        RegistrationReportBadSeedClosure::<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeWasmOpcodeSimd128>::call::<0>(
            (*this).print_one_arg,
            i,
        );
        RegistrationReportBadSeedClosure::<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeWasmOpcodeSimd128>::call::<1>(
            (*this).print_one_arg,
            i_2,
        );
        RegistrationReportBadSeedClosure::<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeWasmOpcodeSimd128>::call::<2>(
            (*this).print_one_arg,
            i_3,
        );
        RegistrationReportBadSeedClosure::<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeWasmOpcodeSimd128>::call::<3>(
            (*this).print_one_arg,
            i_4,
        );
        RegistrationReportBadSeedClosure::<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeWasmOpcodeSimd128>::call_wasm_opcode((*this).print_one_arg, i_5);
        RegistrationReportBadSeedClosure::<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeWasmOpcodeSimd128>::call_2::<
            i32,
            5,
        >((*this).print_one_arg, i_6);
        RegistrationReportBadSeedClosure::<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeWasmOpcodeSimd128>::call_2::<
            u8,
            6,
        >((*this).print_one_arg, i_7);
        RegistrationReportBadSeedClosure::<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeWasmOpcodeSimd128>::call_2::<
            i32,
            7,
        >((*this).print_one_arg, i_8);
        RegistrationReportBadSeedClosure::<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeWasmOpcodeSimd128>::call_wasm_opcode_2((*this).print_one_arg, i_9);
    }
}

impl RegistrationReportBadSeedClosure_2<ModuleGenerationTest, TupleI32I32U8Allocator> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
        i_4: integral_constant<usize>,
    ) {
        RegistrationReportBadSeedClosure::<ModuleGenerationTest, TupleI32I32U8Allocator>::call::<0>(
            (*this).print_one_arg,
            i,
        );
        RegistrationReportBadSeedClosure::<ModuleGenerationTest, TupleI32I32U8Allocator>::call::<1>(
            (*this).print_one_arg,
            i_2,
        );
        RegistrationReportBadSeedClosure::<ModuleGenerationTest, TupleI32I32U8Allocator>::call_u8(
            (*this).print_one_arg,
            i_3,
        );
        RegistrationReportBadSeedClosure::<ModuleGenerationTest, TupleI32I32U8Allocator>::call_2(
            (*this).print_one_arg,
            i_4,
        );
    }
}

impl<Fixture: Copy, TargetFunction: Copy, T: Copy>
    Registration<Fixture, TargetFunction, RegistrationWithDomainsBase<T>>
{
    #[inline]
    pub unsafe fn seeds(ret: *mut vector<CopyableAny, allocator<CopyableAny>>, this: *const Self) {
        *ret = vector::<CopyableAny, allocator<CopyableAny>>::new();
    }
}

impl RegistrationDefaultRegistrationBase<NoFixture, Option<unsafe fn(*mut string)>, DefaultRegistrationBase1<string>> {
    #[inline]
    pub unsafe fn seeds(ret: *mut vector<CopyableAny, allocator<CopyableAny>>, this: *const Self) {
        *ret = vector::<CopyableAny, allocator<CopyableAny>>::new();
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

impl rt::Destroy for RegistrationStringRegistrationWithDomainsBase {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationStringRegistrationWithDomainsBase) {
        RegistrationStringRegistrationWithDomainsBase::destroy(this)
    }
}

impl rt::Destroy for RegistrationI32VectorRegistrationWithDomainsBase {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationI32VectorRegistrationWithDomainsBase) {
        RegistrationI32VectorRegistrationWithDomainsBase::destroy(this)
    }
}

impl rt::Destroy for Registration<JSONTest, rt::MemberFn, RegistrationWithDomainsBase<TupleStringBasicStringI8>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut Registration<JSONTest, rt::MemberFn, RegistrationWithDomainsBase<TupleStringBasicStringI8>>,
    ) {
        Registration::<JSONTest, rt::MemberFn, RegistrationWithDomainsBase<TupleStringBasicStringI8>>::destroy(this)
    }
}

impl rt::Destroy
    for Registration<ModuleGraphFuzzTest, rt::MemberFn, RegistrationWithDomainsBase<TupleModuleGraphSpec>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut Registration<ModuleGraphFuzzTest, rt::MemberFn, RegistrationWithDomainsBase<TupleModuleGraphSpec>>,
    ) {
        Registration::<ModuleGraphFuzzTest, rt::MemberFn, RegistrationWithDomainsBase<TupleModuleGraphSpec>>::destroy(
            this,
        )
    }
}

impl rt::Destroy
    for Registration<RegExpOneByteTest, rt::MemberFn, RegistrationWithDomainsBase<TupleStringBasicStringFlagsU8>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut Registration<
            RegExpOneByteTest,
            rt::MemberFn,
            RegistrationWithDomainsBase<TupleStringBasicStringFlagsU8>,
        >,
    ) {
        Registration::<RegExpOneByteTest, rt::MemberFn, RegistrationWithDomainsBase<TupleStringBasicStringFlagsU8>>::destroy(this)
    }
}

impl rt::Destroy
    for Registration<RegExpTwoByteTest, rt::MemberFn, RegistrationWithDomainsBase<TupleStringBasicStringFlagsU16>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut Registration<
            RegExpTwoByteTest,
            rt::MemberFn,
            RegistrationWithDomainsBase<TupleStringBasicStringFlagsU16>,
        >,
    ) {
        Registration::<RegExpTwoByteTest, rt::MemberFn, RegistrationWithDomainsBase<TupleStringBasicStringFlagsU16>>::destroy(this)
    }
}

impl rt::Destroy for Registration<SafepointTableFuzzTest, rt::MemberFn, RegistrationWithDomainsBase<TupleI32Set>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut Registration<SafepointTableFuzzTest, rt::MemberFn, RegistrationWithDomainsBase<TupleI32Set>>,
    ) {
        Registration::<SafepointTableFuzzTest, rt::MemberFn, RegistrationWithDomainsBase<TupleI32Set>>::destroy(this)
    }
}

impl rt::Destroy for Registration<SimplifiedLoweringFuzzTest, rt::MemberFn, RegistrationWithDomainsBase<tuple_1_3>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut Registration<SimplifiedLoweringFuzzTest, rt::MemberFn, RegistrationWithDomainsBase<tuple_1_3>>,
    ) {
        Registration::<SimplifiedLoweringFuzzTest, rt::MemberFn, RegistrationWithDomainsBase<tuple_1_3>>::destroy_2(
            this,
        )
    }
}

impl rt::Destroy
    for Registration<Float32CrossCompilerDeterminismTest, rt::MemberFn, RegistrationWithDomainsBase<TupleWasmOpcode>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut Registration<
            Float32CrossCompilerDeterminismTest,
            rt::MemberFn,
            RegistrationWithDomainsBase<TupleWasmOpcode>,
        >,
    ) {
        Registration::<Float32CrossCompilerDeterminismTest, rt::MemberFn, RegistrationWithDomainsBase<TupleWasmOpcode>>::destroy_2(this)
    }
}

impl rt::Destroy for RegistrationWasmOpcodeRegistrationWithSeedsBaseFloat32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationWasmOpcodeRegistrationWithSeedsBaseFloat32) {
        RegistrationWasmOpcodeRegistrationWithSeedsBaseFloat32::destroy(this)
    }
}

impl rt::Destroy for RegistrationWasmOpcodeRegistrationWithDomainsBase {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationWasmOpcodeRegistrationWithDomainsBase) {
        RegistrationWasmOpcodeRegistrationWithDomainsBase::destroy_2(this)
    }
}

impl rt::Destroy
    for Registration<Float32CrossCompilerDeterminismTest, rt::MemberFn, RegistrationWithSeedsBaseWasmOpcode>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut Registration<Float32CrossCompilerDeterminismTest, rt::MemberFn, RegistrationWithSeedsBaseWasmOpcode>,
    ) {
        Registration::<Float32CrossCompilerDeterminismTest, rt::MemberFn, RegistrationWithSeedsBaseWasmOpcode>::destroy(
            this,
        )
    }
}

impl rt::Destroy
    for Registration<
        SimdCrossCompilerDeterminismTest,
        rt::MemberFn,
        RegistrationWithDomainsBase<TupleSimd128ArraySimd128>,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut Registration<
            SimdCrossCompilerDeterminismTest,
            rt::MemberFn,
            RegistrationWithDomainsBase<TupleSimd128ArraySimd128>,
        >,
    ) {
        Registration::<
            SimdCrossCompilerDeterminismTest,
            rt::MemberFn,
            RegistrationWithDomainsBase<TupleSimd128ArraySimd128>,
        >::destroy_2(this)
    }
}

impl rt::Destroy
    for Registration<
        SimdCrossCompilerDeterminismTest,
        rt::MemberFn,
        RegistrationWithDomainsBase<TupleWasmOpcodeBoolSimd128>,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut Registration<
            SimdCrossCompilerDeterminismTest,
            rt::MemberFn,
            RegistrationWithDomainsBase<TupleWasmOpcodeBoolSimd128>,
        >,
    ) {
        Registration::<
            SimdCrossCompilerDeterminismTest,
            rt::MemberFn,
            RegistrationWithDomainsBase<TupleWasmOpcodeBoolSimd128>,
        >::destroy_2(this)
    }
}

impl rt::Destroy for RegistrationWasmOpcodeRegistrationWithSeedsBaseSimd128 {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationWasmOpcodeRegistrationWithSeedsBaseSimd128) {
        RegistrationWasmOpcodeRegistrationWithSeedsBaseSimd128::destroy(this)
    }
}

impl rt::Destroy
    for Registration<
        SimdCrossCompilerDeterminismTest,
        rt::MemberFn,
        RegistrationWithDomainsBase<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut Registration<
            SimdCrossCompilerDeterminismTest,
            rt::MemberFn,
            RegistrationWithDomainsBase<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>,
        >,
    ) {
        Registration::<
            SimdCrossCompilerDeterminismTest,
            rt::MemberFn,
            RegistrationWithDomainsBase<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>,
        >::destroy(this)
    }
}

impl rt::Destroy
    for Registration<
        SimdCrossCompilerDeterminismTest,
        rt::MemberFn,
        RegistrationWithDomainsBase<TupleWasmOpcodeSimd128Simd128>,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut Registration<
            SimdCrossCompilerDeterminismTest,
            rt::MemberFn,
            RegistrationWithDomainsBase<TupleWasmOpcodeSimd128Simd128>,
        >,
    ) {
        Registration::<
            SimdCrossCompilerDeterminismTest,
            rt::MemberFn,
            RegistrationWithDomainsBase<TupleWasmOpcodeSimd128Simd128>,
        >::destroy_2(this)
    }
}

impl rt::Destroy
    for Registration<
        SimdCrossCompilerDeterminismTest,
        rt::MemberFn,
        RegistrationWithDomainsBase<TupleWasmOpcodeWasmOpcodeSimd128>,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut Registration<
            SimdCrossCompilerDeterminismTest,
            rt::MemberFn,
            RegistrationWithDomainsBase<TupleWasmOpcodeWasmOpcodeSimd128>,
        >,
    ) {
        Registration::<
            SimdCrossCompilerDeterminismTest,
            rt::MemberFn,
            RegistrationWithDomainsBase<TupleWasmOpcodeWasmOpcodeSimd128>,
        >::destroy_2(this)
    }
}

impl rt::Destroy for RegistrationWasmOpcodeRegistrationWithSeedsBaseWasmOpcode {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationWasmOpcodeRegistrationWithSeedsBaseWasmOpcode) {
        RegistrationWasmOpcodeRegistrationWithSeedsBaseWasmOpcode::destroy(this)
    }
}

impl rt::Destroy for Registration<TypeCanonicalizerTest, rt::MemberFn, RegistrationWithDomainsBase<TupleModule>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut Registration<TypeCanonicalizerTest, rt::MemberFn, RegistrationWithDomainsBase<TupleModule>>,
    ) {
        Registration::<TypeCanonicalizerTest, rt::MemberFn, RegistrationWithDomainsBase<TupleModule>>::destroy(this)
    }
}

impl rt::Destroy for Registration<ModuleGenerationTest, rt::MemberFn, RegistrationWithDomainsBase<TupleI32I32U8>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut Registration<ModuleGenerationTest, rt::MemberFn, RegistrationWithDomainsBase<TupleI32I32U8>>,
    ) {
        Registration::<ModuleGenerationTest, rt::MemberFn, RegistrationWithDomainsBase<TupleI32I32U8>>::destroy(this)
    }
}

impl rt::Destroy
    for Registration<ModuleGenerationTest, rt::MemberFn, RegistrationWithDomainsBase<TupleI32I32U8Allocator>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut Registration<
            ModuleGenerationTest,
            rt::MemberFn,
            RegistrationWithDomainsBase<TupleI32I32U8Allocator>,
        >,
    ) {
        Registration::<ModuleGenerationTest, rt::MemberFn, RegistrationWithDomainsBase<TupleI32I32U8Allocator>>::destroy(
            this,
        )
    }
}

impl rt::Destroy for RegistrationI32RegistrationWithDomainsBase {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationI32RegistrationWithDomainsBase) {
        RegistrationI32RegistrationWithDomainsBase::destroy_module_generation_test(this)
    }
}

rt::forward!(RegistrationWasmOpcodeRegistrationWithSeedsBaseFloat32 as ReportBadSeed<TupleWasmOpcode, 0>: report_bad_seed(this: *mut Self, seed: *const TupleWasmOpcode, status: *const Status) = Self::report_bad_seed::<2>);

impl<T: Copy, const N: usize> ReportBadSeed<T, N>
    for Registration<
        SimdCrossCompilerDeterminismTest,
        rt::MemberFn,
        RegistrationWithSeedsBase<RegistrationWithDomainsBase<T>>,
    >
where
    RegistrationReportBadSeedClosure_2<SimdCrossCompilerDeterminismTest, T>: ApplyIndexUpdateMemoryDictionaryClosure<
            N,
            (),
            (),
            0,
            (),
            (),
            (),
            (),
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
            0,
        >,
{
    #[inline(always)]
    unsafe fn report_bad_seed(this: *mut Self, seed: *const T, status: *const Status) {
        Registration::<
            SimdCrossCompilerDeterminismTest,
            rt::MemberFn,
            RegistrationWithSeedsBase<RegistrationWithDomainsBase<T>>,
        >::report_bad_seed::<N>(this, seed, status)
    }
}

rt::forward!(RegistrationI32RegistrationWithDomainsBase as ReportBadSeed<TupleI32I32U8Allocator, 0>: report_bad_seed(this: *mut Self, seed: *const TupleI32I32U8Allocator, status: *const Status) = Self::report_bad_seed::<4>);
rt::forward!(Registration<Float32CrossCompilerDeterminismTest, rt::MemberFn, RegistrationWithSeedsBaseWasmOpcode> as ReportBadSeed<tuple<WasmOpcode, Float32, Float32>, 0>: report_bad_seed(this: *mut Self, seed: *const tuple<WasmOpcode, Float32, Float32>, status: *const Status) = Registration::<Float32CrossCompilerDeterminismTest, rt::MemberFn, RegistrationWithSeedsBaseWasmOpcode>::report_bad_seed_float32_cross_compiler_determinism_test);

pub type RegistrationReportBadSeedClosureFloat32CrossCompilerDeterminismTest =
    RegistrationReportBadSeedClosure<Float32CrossCompilerDeterminismTest, tuple<WasmOpcode, Float32, Float32>>;

pub trait Get<const IP: usize>: Sized {
    unsafe fn get(__t: *const TupleWasmOpcodeWasmOpcodeSimd128) -> *const WasmOpcode;
}

pub trait Get_2<T, const IP: usize>: Sized {
    unsafe fn get(__t: *const TupleWasmOpcodeWasmOpcodeSimd128) -> *const T;
}

pub type RegistrationReportBadSeedClosureFloat32CrossCompilerDeterminismTest_2 =
    RegistrationReportBadSeedClosure_2<Float32CrossCompilerDeterminismTest, tuple<WasmOpcode, Float32, Float32>>;

rt::forward!(RegistrationReportBadSeedClosure_2<Float32CrossCompilerDeterminismTest, TupleWasmOpcode> as CallWithI_2<(), (), (), (), 0, (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), 0>: call(this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>) = RegistrationReportBadSeedClosure_2::<Float32CrossCompilerDeterminismTest, TupleWasmOpcode>::call);
rt::forward!(RegistrationReportBadSeedClosure_2<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeBoolSimd128> as CallWith3I_2<(), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), 0, 0>: call(this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>, i_4: integral_constant<usize>) = RegistrationReportBadSeedClosure_2::<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeBoolSimd128>::call);
rt::forward!(RegistrationReportBadSeedClosure_2<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeWasmOpcodeSimd128> as CallWith8I: call(this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>, i_4: integral_constant<usize>, i_5: integral_constant<usize>, i_6: integral_constant<usize>, i_7: integral_constant<usize>, i_8: integral_constant<usize>, i_9: integral_constant<usize>) = RegistrationReportBadSeedClosure_2::<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeWasmOpcodeSimd128>::call);
rt::forward!(RegistrationReportBadSeedClosure_2<ModuleGenerationTest, TupleI32I32U8Allocator> as CallWith3I_2<(), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), (), 0, 0>: call(this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>, i_4: integral_constant<usize>) = RegistrationReportBadSeedClosure_2::<ModuleGenerationTest, TupleI32I32U8Allocator>::call);

pub trait ReportBadSeed<T, const N: usize>: Sized {
    unsafe fn report_bad_seed(this: *mut Self, seed: *const T, status: *const Status);
}

impl<Fixture: Copy, TargetFunction: Copy, T: Copy> Seeds
    for Registration<Fixture, TargetFunction, RegistrationWithDomainsBase<T>>
{
    #[inline(always)]
    unsafe fn seeds(ret: *mut vector<CopyableAny, allocator<CopyableAny>>, this: *const Self) {
        Registration::<Fixture, TargetFunction, RegistrationWithDomainsBase<T>>::seeds(ret, this)
    }
}

impl<Fixture: Copy, T: Copy> Seeds
    for Registration<Fixture, rt::MemberFn, RegistrationWithSeedsBase<RegistrationWithDomainsBase<T>>>
{
    #[inline(always)]
    unsafe fn seeds(ret: *mut vector<CopyableAny, allocator<CopyableAny>>, this: *const Self) {
        Registration::<Fixture, rt::MemberFn, RegistrationWithSeedsBase<RegistrationWithDomainsBase<T>>>::seeds(
            ret, this,
        )
    }
}

pub trait ConstructMove<T, U, V, W, X, Y, Z, T2, T2_2, T2_3>: Sized {
    unsafe fn construct_move(this: *mut Self, other: *mut Self);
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
    suite_name: *mut string,
    test_name: *mut string,
    file: *mut string,
    line: i32,
    target_function: rt::MemberFn,
) {
    *ret = {
        RegistrationDefaultRegistrationBase::<Fixture, rt::MemberFn, T>::new(
            &mut rt::scoped(BasicTestInfo {
                suite_name: string::new_move(suite_name),
                test_name: string::new_move(test_name),
                file: string::new_move(file),
                line,
                uses_fixture: true,
            })
            .0,
            target_function,
        )
    };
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
    suite_name: *mut string,
    test_name: *mut string,
    file: *mut string,
    line: i32,
    target_function: Option<T>,
) {
    *ret = {
        RegistrationDefaultRegistrationBase::<NoFixture, Option<T>, U>::new(
            &mut rt::scoped(BasicTestInfo {
                suite_name: string::new_move(suite_name),
                test_name: string::new_move(test_name),
                file: string::new_move(file),
                line,
                uses_fixture: false,
            })
            .0,
            target_function,
        )
    };
}
