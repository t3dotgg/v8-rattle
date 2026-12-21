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

use std::marker::PhantomData;
use crate::experimental::fuzztests::modules_fuzztest::ModuleGraphFuzzTest;
use crate::imports::{cerr, stderr};
use crate::lib::absl::numeric::int128::Int128;
use crate::lib::absl::random::bit_gen_ref::BitGenRef;
use crate::lib::absl::strings::internal::str_format::bind::FormatSpecTemplate524292;
use crate::lib::absl::strings::str_format::{FormatRawSink, fprintf_with_5_args};
use crate::lib::absl::types::source_location::{PrivateTag, SourceLocation};
use crate::lib::absl::types::span::Span;
use crate::lib::array::array;
use crate::lib::functional::{New, __policy_func, __policy_storage};
use crate::lib::memory::{Construct, ConstructCopy, allocator, default_delete, unique_ptr};
use crate::lib::optional::OptionalCopyableAny;
use crate::lib::ostream::ostream;
use crate::lib::set::SetI32AllocatorI32;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::tuple::{
    TupleCopyableAnyTupleCopyableAny, TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2, TupleI32I32U8, TupleI32I32U8Allocator,
    TupleSimd128ArraySimd128, TupleStringBasicStringFlagsU16, TupleStringBasicStringFlagsU8,
    TupleWasmOpcodeBoolSimd128, TupleWasmOpcodeFuzzBinopOpFuzzBinopOp, TupleWasmOpcodeSimd128Simd128,
    TupleWasmOpcodeWasmOpcodeSimd128, get_copy_0_2, get_copy_0_tuple, get_copy_1_2, get_copy_1_tuple, get_copy_2_2,
    get_copy_2_tuple, get_copy_3_2, tuple, tuple_1_2, tuple_4,
};
use crate::lib::type_traits::integral_constant;
use crate::lib::vector::vector;
use crate::src::base::flags::Flags;
use crate::src::common::simd128::Simd128;
use crate::src::utils::boxed_float::Float32;
use crate::src::wasm::wasm_opcodes::WasmOpcode;
use crate::test_::unittests::codegen::safepoint_table_unittest::SafepointTableFuzzTest;
use crate::test_::unittests::compiler::simplified_lowering_unittest::SimplifiedLoweringFuzzTest;
use crate::test_::unittests::copies::lib::absl::strings::internal::str_format::bind::FormatSpecTemplate0;
use crate::test_::unittests::copies::lib::absl::strings::str_format::fprintf_io_file;
use crate::test_::unittests::copies::lib::tuple::{
    TupleElementOfImplCorpusTypeCopyableAny, TupleI32Set, TupleI32VectorI32, TupleModule, TupleModuleGraphSpec,
    TupleStringArbitraryImplString, TupleStringBasicStringI8, TupleStringBasicStringString, TupleWasmOpcode,
    get_copy_float32_0, get_copy_float32_1, get_copy_wasm_opcode_4, get_copy_wasm_opcode_8,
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
use crate::third_party::fuzztest::src::fuzztest::domain_core;
use crate::third_party::fuzztest::src::fuzztest::domain_core::{
    ConstructString, Ctor, arbitrary_string, tuple_of, tuple_of_2, tuple_of_float32, tuple_of_float32_2,
    tuple_of_fuzz_ext_mul_pairwise_tree, tuple_of_i32_arbitrary_impl, tuple_of_i32_element_of_impl, tuple_of_simd128,
    tuple_of_u8_array, tuple_of_u8_vector, tuple_of_vector_domain, tuple_of_wasm_opcode,
};
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_base;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    AggregateOfImpl, AggregateOfImpl1, AggregateOfImpl3, AggregateOfImplFloat32, AggregateOfImplI32InRangeImplSimd128,
    AggregateOfImplI32InRangeImplWasmOpcode, AggregateOfImplSimd128, AggregateOfImplSimd128DomainFuzzBinopOp,
    AggregateOfImplSimd128DomainSimd128, AggregateOfImplSimd128DomainSimd128Domain,
    AggregateOfImplStringStringBasicString, AggregateOfImplU8SequenceContainerOfImplBool,
    AggregateOfImplU8SequenceContainerOfImplI32, AggregateOfImplWasmOpcode, RequireCustomCorpusType,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::arbitrary_impl::{
    ArbitraryImpl, ArbitraryImplBool, ArbitraryImplString,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl::{
    Destroy, SequenceContainerOfImplU8,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain::{
    Assign, Domain, TypedFromValue, UntypedValidateCorpusValue,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_base::PrintUserValueI32;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_type_erasure::{DomainModel, TypedDomainConcept};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImplCorpusType;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::filter_impl::FilterImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_grammar_impl::{ASTNode, InGrammarImpl};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_range_impl::InRangeImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::one_of_impl::GetBool;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::serialization_helpers::ApplyIndexUpdateMemoryDictionaryClosure;
use crate::third_party::fuzztest::src::fuzztest::internal::meta::{CallWith3Values_9, apply_index_report_bad_seed_closure};
use crate::third_party::fuzztest::src::fuzztest::internal::printer::PrintMode;
use crate::third_party::fuzztest::src::fuzztest::internal::registry::Seeds;
use crate::third_party::fuzztest::src::fuzztest::internal::type_support::{
    IntegralPrinter, autodetect_type_printer, autodetect_type_printer_3, autodetect_type_printer_4,
    autodetect_type_printer_5,
};
use rt::{Place as _, Ptr, Text as _};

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
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self {
            suite_name: string::new_copy(other.suite_name.p()),
            test_name: string::new_copy(other.test_name.p()),
            file: string::new_copy(other.file.p()),
            line: other.line,
            uses_fixture: other.uses_fixture,
        }
    }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self {
            suite_name: string::new_move(other.suite_name.p()),
            test_name: string::new_move(other.test_name.p()),
            file: string::new_move(other.file.p()),
            line: other.line,
            uses_fixture: other.uses_fixture,
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.file.destroy();
        self.test_name.destroy();
        self.suite_name.destroy();
    }
}

impl rt::Destroy for BasicTestInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicTestInfo) { BasicTestInfo::destroy(&*this) }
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
    pub _of: PhantomData<(Args0, Args1, Args2, Args3)>,
}

pub type DefaultRegistrationBaseU8 = DefaultRegistrationBase4<i32, i32, vector<u8, allocator<u8>>, bool>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultRegistrationBase<Args0, Args1, Args2> {
    pub _empty: u8,
    pub _of: PhantomData<(Args0, Args1, Args2)>,
}

pub type DefaultRegistrationBaseU8Allocator = DefaultRegistrationBase<i32, i32, vector<u8, allocator<u8>>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultRegistrationBase1<Args0> {
    pub _empty: u8,
    pub _of: PhantomData<Args0>,
}

pub type DefaultRegistrationBaseSimd128Simd128 =
    DefaultRegistrationBase4<array<Simd128, 4>, FuzzExtMulPairwiseTree, i32, bool>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultRegistrationBase2<Args0, Args1> {
    pub _empty: u8,
    pub _of: PhantomData<(Args0, Args1)>,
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
    pub unsafe fn get_domains(self, ret: Ptr<Domain<TupleStringBasicStringI8>>) {
        *ret.m() = {
            rt::object!(ArbitraryImplString, t = arbitrary_string());
            rt::object!(
                AggregateOfImplStringStringBasicString,
                t_2 = tuple_of::<
                    ArbitraryImplString,
                    TupleStringBasicStringI8,
                    TupleStringBasicStringI8,
                    TupleStringArbitraryImplString,
                >(t)
            );
            Domain::<TupleStringBasicStringI8>::new::<AggregateOfImplStringStringBasicString, TupleStringBasicStringI8>(
                t_2.cast(),
            )
        };
    }
}

/// A custom domain was specified.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegistrationWithDomainsBase<T> {
    pub domains: Domain<T>,
    pub _of: PhantomData<T>,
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
        T2_5: Copy,
        T2_6: Copy,
    >(
        &self,
        other: Ptr<Self>,
    ) where
        Domain<T>: Assign<U, V, W, X, Y, Z, T2_3, T2_4, T2_5, T2_6>,
    {
        self.domains.construct_copy::<U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4, T2_5, T2_6>(other.domains.p());
    }

    #[inline]
    pub unsafe fn destroy(&self)
    where
        Domain<T>: Destroy,
    {
        <Domain<T> as Destroy>::destroy(&self.domains);
    }

    #[inline]
    pub unsafe fn get_domains(&self) -> Ptr<Domain<T>> { self.domains.p() }
}

impl<T: Copy> rt::Destroy for RegistrationWithDomainsBase<T>
where
    Domain<T>: Destroy,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationWithDomainsBase<T>) { RegistrationWithDomainsBase::<T>::destroy(&*this) }
}

/// Seeds were specified. It derived from the existing base to augment it.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegistrationWithSeedsBase<Base> {
    pub base: Base,
    pub seeds: vector<CopyableAny, allocator<CopyableAny>>,
}

rt::derives!([Base: Copy] RegistrationWithSeedsBase<Base>, base: Base);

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
        T2_5: Copy,
        T2_6: Copy,
    >(
        &self,
        other: Ptr<Self>,
    ) where
        Domain<T>: Assign<U, V, W, X, Y, Z, T2_3, T2_4, T2_5, T2_6>,
    {
        RegistrationWithDomainsBase::<T>::construct_move::<U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4, T2_5, T2_6>(
            self,
            other.cast(),
        );
        self.m().seeds = vector::new_move(other.seeds.p());
    }

    #[inline]
    pub unsafe fn destroy(&self)
    where
        Domain<T>: Destroy,
    {
        self.seeds.destroy_2();
        RegistrationWithDomainsBase::<T>::destroy(self);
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
        T2_5: Copy,
        T2_6: Copy,
    >(
        &self,
        base: Ptr<RegistrationWithDomainsBase<T>>,
    ) where
        Domain<T>: Assign<U, V, W, X, Y, Z, T2_3, T2_4, T2_5, T2_6>,
    {
        RegistrationWithDomainsBase::<T>::construct_move::<U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4, T2_5, T2_6>(
            self, base,
        );
        self.m().seeds = vector::<CopyableAny, allocator<CopyableAny>>::new();
    }
}

pub type RegistrationWithSeedsBaseWasmOpcode =
    RegistrationWithSeedsBase<RegistrationWithDomainsBase<tuple<WasmOpcode, Float32, Float32>>>;

impl<T: Copy> rt::Destroy for RegistrationWithSeedsBase<RegistrationWithDomainsBase<T>>
where
    Domain<T>: Destroy,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationWithSeedsBase<RegistrationWithDomainsBase<T>>) {
        RegistrationWithSeedsBase::<RegistrationWithDomainsBase<T>>::destroy(&*this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegistrationDefaultRegistrationBase<Fixture, TargetFunction, Base> {
    pub test_info: BasicTestInfo,
    pub target_function: TargetFunction,
    pub _of: PhantomData<(Fixture, Base)>,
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
    pub unsafe fn destroy(&self) { self.test_info.destroy(); }

    #[inline]
    pub unsafe fn new(info: Ptr<BasicTestInfo>, target_function: TargetFunction) -> Self {
        Self { test_info: BasicTestInfo::new_move(info), target_function, _of: PhantomData }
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
        T2_7: Copy,
        T2_8: Copy,
    >(
        &self,
        ret: Ptr<Registration<Fixture, TargetFunction, RegistrationWithDomainsBase<T>>>,
        domain: Ptr<U>,
    ) where
        unique_ptr<DomainModel<U, T>, default_delete<DomainModel<U, T>>>: rt::Destroy,
        RegistrationWithDomainsBase<T>: rt::Destroy,
        Domain<T>: Assign<V, W, X, Y, Z, T2, T2_4, T2_5, T2_6, T2_7>,
        DomainModel<U, T>: Construct<U>,
    {
        ret.construct::<V, W, X, Y, Z, T2, T2_2, T2_3, T2_4, T2_5, T2_6, T2_7>(
            Ptr::to(&mut rt::scoped(BasicTestInfo::new_move(self.test_info.p())).0),
            self.target_function,
            Ptr::to(
                &mut rt::scoped(RegistrationWithDomainsBase::<T> {
                    domains: Domain::<T>::new::<U, T2_8>(domain.cast()),
                    _of: PhantomData,
                })
                .0,
            ),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Registration<Fixture, TargetFunction, Base> {
    pub base: Base,
    pub test_info: BasicTestInfo,
    pub target_function: TargetFunction,
    pub _of: PhantomData<Fixture>,
}

rt::derives!([Fixture: Copy, TargetFunction: Copy, Base: Copy] Registration<Fixture, TargetFunction, Base>, base: Base);

pub type RegistrationStringRegistrationWithDomainsBase = Registration<
    NoFixture,
    Option<unsafe fn(*const string, *const string)>,
    RegistrationWithDomainsBase<TupleStringBasicStringString>,
>;

impl<Fixture: Copy, TargetFunction: Copy, T: Copy>
    Registration<Fixture, TargetFunction, RegistrationWithDomainsBase<T>>
{
    #[inline]
    pub unsafe fn destroy(&self)
    where
        Domain<T>: Destroy,
    {
        self.test_info.destroy();
        RegistrationWithDomainsBase::<T>::destroy(self);
    }

    #[inline]
    pub unsafe fn seeds(&self, ret: Ptr<vector<CopyableAny, allocator<CopyableAny>>>) { *ret.m() = vector::new(); }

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
        T2_5: Copy,
        T2_6: Copy,
    >(
        &self,
        info: Ptr<BasicTestInfo>,
        target_function: TargetFunction,
        base: Ptr<RegistrationWithDomainsBase<T>>,
    ) where
        Domain<T>: Assign<U, V, W, X, Y, Z, T2_3, T2_4, T2_5, T2_6>,
    {
        RegistrationWithDomainsBase::<T>::construct_move::<U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4, T2_5, T2_6>(
            self, base,
        );
        self.m().test_info = BasicTestInfo::new_move(info);
        self.m().target_function = target_function;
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
    DefaultRegistrationBase2<SetI32AllocatorI32, SetI32AllocatorI32>,
>;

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
        T2_5: Copy,
        T2_6: Copy,
    >(
        &self,
        other: Ptr<Self>,
    ) where
        Domain<T>: Assign<U, V, W, X, Y, Z, T2_3, T2_4, T2_5, T2_6>,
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
            T2_5,
            T2_6,
        >(self, other.cast());
        self.m().test_info = BasicTestInfo::new_move(other.test_info.p());
        self.m().target_function = other.target_function;
    }

    #[inline]
    pub unsafe fn destroy(&self)
    where
        Domain<T>: Destroy,
    {
        self.test_info.destroy();
        RegistrationWithSeedsBase::<RegistrationWithDomainsBase<T>>::destroy(self);
    }

    #[inline]
    pub unsafe fn report_bad_seed<const N: usize>(&self, seed: Ptr<T>, status: Ptr<Status>)
    where
        RegistrationReportBadSeedClosure<Fixture, T>: ApplyIndexUpdateMemoryDictionaryClosure<
                N,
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
                0,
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
            >,
    {
        {
            rt::temp!(t, string);
            fprintf_with_5_args::<_, _, _, _, _, _, _, _, Ptr<string>>(
                *stderr.p(),
                Ptr::to(&mut FormatSpecTemplate524292::new(
                    c"\n[!] Skipping WithSeeds() value in %s.%s:\n%s:%d: %s:\n{".p(),
                )),
                self.test_info.suite_name.p(),
                self.test_info.test_name.p(),
                self.test_info.file.p(),
                self.test_info.line.p(),
                {
                    status.to_string(t.p(), status_to_string_mode::DEFAULT);
                    t.live()
                },
            );
        }
        // We use a direct call to PrintUserValue because we don't have a
        // corpus_type object to pass to PrintValue.
        let mut print_one_arg =
            RegistrationReportBadSeedClosure_2::<Fixture, T> { seed, first: true, _of: PhantomData };
        <RegistrationReportBadSeedClosure<Fixture, T> as ApplyIndexUpdateMemoryDictionaryClosure<
            N,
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
            0,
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
        >>::apply_index(RegistrationReportBadSeedClosure::<Fixture, T> {
            print_one_arg: print_one_arg.p(),
            _of: PhantomData,
        });
        fprintf_io_file(*stderr.p(), Ptr::to(&mut FormatSpecTemplate0::new(c"}\n\n".p())));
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
        T2_6: Copy,
        T2_7: Copy,
    >(
        &self,
        ret: Ptr<Self>,
        seeds: Span<T>,
    ) where
        DomainModel<U, T>: TypedFromValue<T> + UntypedValidateCorpusValue,
        Self: ReportBadSeed<T, N>,
        Domain<T>: Assign<V, W, X, Y, Z, T2, T2_4, T2_5, T2_6, T2_7>,
    {
        let domains = self.get_domains();
        for seed in rt::each(seeds.begin(), seeds.end()) {
            rt::object!(OptionalCopyableAny, mut corpus_value = domains.from_value::<U>(seed));
            if !corpus_value.to_bool() {
                rt::object!(Status, mut status = invalid_argument_error(string_view::of(c"Could not turn value into corpus type"), SourceLocation::current(rt::zeroed!(PrivateTag), 209, c"../../third_party/fuzztest/src/fuzztest/internal/registration.h".p())));
                <Self as ReportBadSeed<T, N>>::report_bad_seed(self, seed, status.p());
                continue;
            }
            rt::object!(Status, mut status = domains.validate_corpus_value::<U>(corpus_value.deref_mut()));
            if !status.ok() {
                <Self as ReportBadSeed<T, N>>::report_bad_seed(self, seed, status.p());
                continue;
            }
            self.seeds.push_back_move_2(corpus_value.deref_move());
        }
        ret.construct_move::<V, W, X, Y, Z, T2, T2_2, T2_3, T2_4, T2_5, T2_6, T2_7>(self.p());
    }

    #[inline]
    pub unsafe fn seeds(&self, ret: Ptr<vector<CopyableAny, allocator<CopyableAny>>>) {
        *ret.m() = vector::new_copy_vector(self.seeds.p());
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
        T2_5: Copy,
        T2_6: Copy,
    >(
        &self,
        info: Ptr<BasicTestInfo>,
        target_function: rt::MemberFn,
        base: Ptr<RegistrationWithSeedsBase<RegistrationWithDomainsBase<T>>>,
    ) where
        Domain<T>: Assign<U, V, W, X, Y, Z, T2_3, T2_4, T2_5, T2_6>,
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
            T2_5,
            T2_6,
        >(self, base);
        self.m().test_info = BasicTestInfo::new_move(info);
        self.m().target_function = target_function;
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
    pub unsafe fn with_domains_move<NewDomains0: Copy, NewDomains1: Copy, V: Copy, W: Copy, X: Copy>(
        &self,
        ret: Ptr<Registration<Fixture, TargetFunction, RegistrationWithDomainsBase<V>>>,
        domains: Ptr<NewDomains0>,
        domains_2: Ptr<NewDomains1>,
    ) where
        NewDomains0: rt::Destroy + Ctor<(), (), (), (), (), (), (), (), (), (), (), ()>,
        NewDomains1: rt::Destroy + Ctor<(), (), (), (), (), (), (), (), (), (), (), ()>,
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
        AggregateOfImpl<V, { RequireCustomCorpusType::No as i32 }, NewDomains0, NewDomains1, W, X>:
            rt::Destroy + ConstructString<NewDomains0, NewDomains1>,
        Domain<V>: Assign<(), (), (), (), (), (), (), (), (), ()>,
        DomainModel<AggregateOfImpl<V, { RequireCustomCorpusType::No as i32 }, NewDomains0, NewDomains1, W, X>, V>:
            Construct<AggregateOfImpl<V, { RequireCustomCorpusType::No as i32 }, NewDomains0, NewDomains1, W, X>>,
    {
        rt::object!(
            NewDomains0,
            t = <NewDomains0 as Ctor<(), (), (), (), (), (), (), (), (), (), (), ()>>::ctor(domains)
        );
        rt::object!(
            NewDomains1,
            t_2 = <NewDomains1 as Ctor<(), (), (), (), (), (), (), (), (), (), (), ()>>::ctor(domains_2)
        );
        rt::object!(AggregateOfImpl<V, { RequireCustomCorpusType::No as i32 }, NewDomains0, NewDomains1, W, X>, t_3 = tuple_of_2::<NewDomains0, NewDomains1, V, W, X>(t, t_2));
        self.with_domains::<_, _, (), (), (), (), (), (), (), (), (), (), (), (), W>(ret, t_3);
    }
}

impl<Fixture: Copy, T: Copy> RegistrationDefaultRegistrationBase<Fixture, rt::MemberFn, DefaultRegistrationBase1<T>> {
    #[inline]
    pub unsafe fn with_domains_move<NewDomains0: Copy, U: Copy, V: Copy, W: Copy>(
        &self,
        ret: Ptr<Registration<Fixture, rt::MemberFn, RegistrationWithDomainsBase<U>>>,
        domains: Ptr<NewDomains0>,
    ) where
        NewDomains0: rt::Destroy + Ctor<(), (), (), (), (), (), (), (), (), (), (), ()>,
        unique_ptr<
            DomainModel<AggregateOfImpl1<U, { RequireCustomCorpusType::No as i32 }, NewDomains0, V, W>, U>,
            default_delete<
                DomainModel<AggregateOfImpl1<U, { RequireCustomCorpusType::No as i32 }, NewDomains0, V, W>, U>,
            >,
        >: rt::Destroy,
        RegistrationWithDomainsBase<U>: rt::Destroy,
        AggregateOfImpl1<U, { RequireCustomCorpusType::No as i32 }, NewDomains0, V, W>:
            rt::Destroy + domain_core::Construct<NewDomains0>,
        Domain<U>: Assign<(), (), (), (), (), (), (), (), (), ()>,
        DomainModel<AggregateOfImpl1<U, { RequireCustomCorpusType::No as i32 }, NewDomains0, V, W>, U>:
            Construct<AggregateOfImpl1<U, { RequireCustomCorpusType::No as i32 }, NewDomains0, V, W>>,
    {
        rt::object!(
            NewDomains0,
            t = <NewDomains0 as Ctor<(), (), (), (), (), (), (), (), (), (), (), ()>>::ctor(domains)
        );
        rt::object!(AggregateOfImpl1<U, { RequireCustomCorpusType::No as i32 }, NewDomains0, V, W>, t_2 = tuple_of::<NewDomains0, U, V, W>(t));
        self.with_domains::<_, _, (), (), (), (), (), (), (), (), (), (), (), (), V>(ret, t_2);
    }
}

impl<Fixture: Copy, T: Copy>
    RegistrationDefaultRegistrationBase<
        Fixture,
        rt::MemberFn,
        DefaultRegistrationBase<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
    >
{
    #[inline]
    pub unsafe fn with_domains_move(
        &self,
        ret: Ptr<
            Registration<
                Fixture,
                rt::MemberFn,
                RegistrationWithDomainsBase<tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>>,
            >,
        >,
        domains: Ptr<InGrammarImpl>,
        domains_2: Ptr<Domain<Flags<i32, i32, i32>>>,
        domains_3: Ptr<Domain<vector<T, allocator<T>>>>,
    ) where
        unique_ptr<
            TypedDomainConcept<vector<T, allocator<T>>>,
            default_delete<TypedDomainConcept<vector<T, allocator<T>>>>,
        >: rt::Destroy,
        DomainModel<
            AggregateOfImpl3<
                tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
                { RequireCustomCorpusType::No as i32 },
                InGrammarImpl,
                Domain<Flags<i32, i32, i32>>,
                Domain<vector<T, allocator<T>>>,
                ASTNode,
            >,
            tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
        >: rt::Destroy
            + domain_base::Construct<
                AggregateOfImpl3<
                    tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
                    { RequireCustomCorpusType::No as i32 },
                    InGrammarImpl,
                    Domain<Flags<i32, i32, i32>>,
                    Domain<vector<T, allocator<T>>>,
                    ASTNode,
                >,
            > + ConstructCopy
            + Construct<
                AggregateOfImpl3<
                    tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
                    { RequireCustomCorpusType::No as i32 },
                    InGrammarImpl,
                    Domain<Flags<i32, i32, i32>>,
                    Domain<vector<T, allocator<T>>>,
                    ASTNode,
                >,
            >,
        Domain<vector<T, allocator<T>>>: rt::Destroy,
        unique_ptr<
            DomainModel<
                AggregateOfImpl3<
                    tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
                    { RequireCustomCorpusType::No as i32 },
                    InGrammarImpl,
                    Domain<Flags<i32, i32, i32>>,
                    Domain<vector<T, allocator<T>>>,
                    ASTNode,
                >,
                tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
            >,
            default_delete<
                DomainModel<
                    AggregateOfImpl3<
                        tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
                        { RequireCustomCorpusType::No as i32 },
                        InGrammarImpl,
                        Domain<Flags<i32, i32, i32>>,
                        Domain<vector<T, allocator<T>>>,
                        ASTNode,
                    >,
                    tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
                >,
            >,
        >: rt::Destroy,
        RegistrationWithDomainsBase<tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>>: rt::Destroy,
        unique_ptr<
            TypedDomainConcept<tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>>,
            default_delete<TypedDomainConcept<tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>>>,
        >: rt::Destroy,
        AggregateOfImpl3<
            tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
            { RequireCustomCorpusType::No as i32 },
            InGrammarImpl,
            Domain<Flags<i32, i32, i32>>,
            Domain<vector<T, allocator<T>>>,
            ASTNode,
        >: rt::Destroy,
        __policy_func<
            unsafe fn(
                *mut vector<
                    tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
                    allocator<tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>>,
                >,
                *const __policy_storage,
            ),
        >: New,
    {
        rt::scoped!(InGrammarImpl, t = InGrammarImpl::new_move(domains));
        rt::object!(
            Domain<Flags<i32, i32, i32>>,
            t_2 = Domain::<Flags<i32, i32, i32>>::construct_copy::<(), (), (), (), (), (), (), (), (), (), (), ()>(
                domains_2
            )
        );
        rt::object!(
            Domain<vector<T, allocator<T>>>,
            t_3 = Domain::<vector<T, allocator<T>>>::construct_copy::<(), (), (), (), (), (), (), (), (), (), (), ()>(
                domains_3
            )
        );
        rt::object!(
            AggregateOfImpl3<
                tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>,
                { RequireCustomCorpusType::No as i32 },
                InGrammarImpl,
                Domain<Flags<i32, i32, i32>>,
                Domain<vector<T, allocator<T>>>,
                ASTNode,
            >,
            t_4 = tuple_of_vector_domain::<T>(t.p(), t_2, t_3)
        );
        self.with_domains::<tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>, AggregateOfImpl3<tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>, { RequireCustomCorpusType::No as i32 }, InGrammarImpl, Domain<Flags<i32, i32, i32>>, Domain<vector<T, allocator<T>>>, ASTNode>, InGrammarImpl, Domain<Flags<i32, i32, i32>>, Domain<vector<T, allocator<T>>>, ASTNode, CopyableAny, CopyableAny, (), (), unsafe fn(*mut tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>, *mut TypedDomainConcept<tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>>, BitGenRef), unsafe fn(*mut tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>, *const TypedDomainConcept<tuple<string, Flags<i32, i32, i32>, vector<T, allocator<T>>>>, *const CopyableAny), (), (), tuple<ASTNode, CopyableAny, CopyableAny>>(ret, t_4);
    }
}

impl RegistrationWasmOpcodeDefaultRegistrationBase {
    #[inline]
    pub unsafe fn with_domains_move_wasm_opcode(
        &self,
        ret: Ptr<
            Registration<
                Float32CrossCompilerDeterminismTest,
                rt::MemberFn,
                RegistrationWithDomainsBase<TupleWasmOpcode>,
            >,
        >,
        domains: Ptr<ElementOfImplWasmOpcode>,
        domains_2: Ptr<Domain<Float32>>,
    ) {
        rt::scoped!(ElementOfImplWasmOpcode, t = ElementOfImplWasmOpcode::new_move(domains));
        rt::object!(
            Domain<Float32>,
            t_2 = Domain::<Float32>::construct_copy::<(), (), (), (), (), (), (), (), (), (), (), ()>(domains_2)
        );
        rt::object!(AggregateOfImplWasmOpcode, t_3 = tuple_of_float32(t.p(), t_2));
        self.with_domains::<_, _, _, _, _, _, _, _, (), (), _, _, _, _, TupleElementOfImplCorpusTypeCopyableAny>(
            ret, t_3,
        );
    }
}

impl RegistrationWasmOpcodeDefaultRegistrationBaseFloat32 {
    #[inline]
    pub unsafe fn with_domains_move(
        &self,
        ret: Ptr<RegistrationWasmOpcodeRegistrationWithDomainsBase>,
        domains: Ptr<ElementOfImplWasmOpcode>,
        domains_2: Ptr<Domain<Float32>>,
        domains_3: Ptr<Domain<Float32>>,
    ) {
        rt::scoped!(ElementOfImplWasmOpcode, t = ElementOfImplWasmOpcode::new_move(domains));
        rt::object!(
            Domain<Float32>,
            t_2 = Domain::<Float32>::construct_copy::<(), (), (), (), (), (), (), (), (), (), (), ()>(domains_2)
        );
        rt::object!(
            Domain<Float32>,
            t_3 = Domain::<Float32>::construct_copy::<(), (), (), (), (), (), (), (), (), (), (), ()>(domains_3)
        );
        rt::object!(AggregateOfImplFloat32, t_4 = tuple_of_float32_2(t.p(), t_2, t_3));
        self.with_domains::<_, _, ElementOfImplWasmOpcode, Domain<Float32>, Domain<Float32>, ElementOfImplCorpusType, CopyableAny, CopyableAny, (), (), unsafe fn(*mut TypedDomainConcept<tuple<WasmOpcode, Float32, Float32>>, BitGenRef) -> tuple<WasmOpcode, Float32, Float32>, unsafe fn(*const TypedDomainConcept<tuple<WasmOpcode, Float32, Float32>>, *const CopyableAny) -> tuple<WasmOpcode, Float32, Float32>, _, _, tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny>>(ret, t_4);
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
        &self,
        ret: Ptr<
            Registration<
                SimdCrossCompilerDeterminismTest,
                rt::MemberFn,
                RegistrationWithDomainsBase<TupleSimd128ArraySimd128>,
            >,
        >,
        domains: Ptr<AggregateOfImplSimd128DomainSimd128Domain>,
        domains_2: Ptr<Domain<FuzzExtMulPairwiseTree>>,
        domains_3: Ptr<InRangeImpl<i32>>,
        domains_4: Ptr<ArbitraryImplBool>,
    ) {
        rt::object!(t = AggregateOfImplSimd128DomainSimd128Domain::construct_move(domains));
        rt::object!(
            Domain<FuzzExtMulPairwiseTree>,
            t_2 = Domain::<FuzzExtMulPairwiseTree>::construct_copy::<(), (), (), (), (), (), (), (), (), (), (), ()>(
                domains_2
            )
        );
        rt::object!(t_3 = InRangeImpl::<i32>::construct_move(domains_3));
        rt::scoped!(ArbitraryImplBool, t_4 = ArbitraryImplBool::new_move(domains_4));
        rt::object!(
            AggregateOfImplI32InRangeImplSimd128,
            t_5 = tuple_of_fuzz_ext_mul_pairwise_tree(t, t_2, t_3, t_4.p())
        );
        self.with_domains::<_, _, AggregateOfImplSimd128DomainSimd128Domain, Domain<FuzzExtMulPairwiseTree>, InRangeImpl<i32>, ArbitraryImplBool, tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>, CopyableAny, i32, bool, i32, bool, unsafe fn(*mut TypedDomainConcept<TupleSimd128ArraySimd128>, BitGenRef) -> TupleSimd128ArraySimd128, unsafe fn(*const TypedDomainConcept<TupleSimd128ArraySimd128>, *const CopyableAny) -> TupleSimd128ArraySimd128, TupleCopyableAnyTupleCopyableAny>(ret, t_5);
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
        &self,
        ret: Ptr<
            Registration<
                SimdCrossCompilerDeterminismTest,
                rt::MemberFn,
                RegistrationWithDomainsBase<TupleWasmOpcodeBoolSimd128>,
            >,
        >,
        domains: Ptr<ElementOfImplWasmOpcode>,
        domains_2: Ptr<AggregateOfImplSimd128DomainSimd128>,
        domains_3: Ptr<InRangeImpl<i32>>,
        domains_4: Ptr<ArbitraryImplBool>,
    ) {
        rt::scoped!(ElementOfImplWasmOpcode, t = ElementOfImplWasmOpcode::new_move(domains));
        rt::object!(t_2 = AggregateOfImplSimd128DomainSimd128::construct_move(domains_2));
        rt::object!(t_3 = InRangeImpl::<i32>::construct_move(domains_3));
        rt::scoped!(ArbitraryImplBool, t_4 = ArbitraryImplBool::new_move(domains_4));
        rt::object!(AggregateOfImplI32InRangeImplWasmOpcode, t_5 = tuple_of_simd128(t.p(), t_2, t_3, t_4.p()));
        self.with_domains::<_, _, ElementOfImplWasmOpcode, AggregateOfImplSimd128DomainSimd128, InRangeImpl<i32>, ArbitraryImplBool, ElementOfImplCorpusType, tuple<CopyableAny, CopyableAny, CopyableAny>, i32, bool, i32, bool, unsafe fn(*mut TypedDomainConcept<TupleWasmOpcodeBoolSimd128>, BitGenRef) -> TupleWasmOpcodeBoolSimd128, unsafe fn(*const TypedDomainConcept<TupleWasmOpcodeBoolSimd128>, *const CopyableAny) -> TupleWasmOpcodeBoolSimd128, TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny>(ret, t_5);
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
        &self,
        ret: Ptr<
            Registration<
                SimdCrossCompilerDeterminismTest,
                rt::MemberFn,
                RegistrationWithDomainsBase<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>,
            >,
        >,
        domains: Ptr<ElementOfImplWasmOpcode>,
        domains_2: Ptr<ElementOfImplWasmOpcode>,
        domains_3: Ptr<Domain<Simd128>>,
        domains_4: Ptr<FilterImpl<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>>,
    ) {
        rt::scoped!(ElementOfImplWasmOpcode, t = ElementOfImplWasmOpcode::new_move(domains));
        rt::scoped!(ElementOfImplWasmOpcode, t_4 = ElementOfImplWasmOpcode::new_move(domains_2));
        rt::object!(
            Domain<Simd128>,
            t_2 = Domain::<Simd128>::construct_copy::<(), (), (), (), (), (), (), (), (), (), (), ()>(domains_3)
        );
        rt::object!(t_3 = FilterImpl::<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>::construct_move(domains_4));
        rt::object!(AggregateOfImplSimd128DomainFuzzBinopOp, t_5 = tuple_of_wasm_opcode(t.p(), t_4.p(), t_2, t_3));
        self.with_domains::<_, _, ElementOfImplWasmOpcode, ElementOfImplWasmOpcode, Domain<Simd128>, FilterImpl<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>, ElementOfImplCorpusType, ElementOfImplCorpusType, CopyableAny, CopyableAny, CopyableAny, CopyableAny, unsafe fn(*mut TupleWasmOpcodeFuzzBinopOpFuzzBinopOp, *mut TypedDomainConcept<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>, BitGenRef), unsafe fn(*mut TupleWasmOpcodeFuzzBinopOpFuzzBinopOp, *const TypedDomainConcept<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>, *const CopyableAny), tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, CopyableAny, CopyableAny>>(ret, t_5);
    }
}

impl
    RegistrationDefaultRegistrationBase<SimdCrossCompilerDeterminismTest, rt::MemberFn, DefaultRegistrationBaseU8Array>
{
    #[inline]
    pub unsafe fn with_domains_move(
        &self,
        ret: Ptr<
            Registration<
                SimdCrossCompilerDeterminismTest,
                rt::MemberFn,
                RegistrationWithDomainsBase<TupleWasmOpcodeSimd128Simd128>,
            >,
        >,
        domains: Ptr<ElementOfImplWasmOpcode>,
        domains_2: Ptr<ElementOfImplWasmOpcode>,
        domains_3: Ptr<ElementOfImplWasmOpcode>,
        domains_4: Ptr<AggregateOfImplSimd128DomainSimd128Domain>,
        domains_5: Ptr<AggregateOfImplU8InRangeImplU8>,
        domains_6: Ptr<AggregateOfImplU8InRangeImplU8>,
        domains_7: Ptr<AggregateOfImplU8InRangeImplU8>,
        domains_8: Ptr<AggregateOfImplU8InRangeImplU8>,
        domains_9: Ptr<AggregateOfImplU8InRangeImplU8>,
        domains_10: Ptr<AggregateOfImplU8InRangeImplU8>,
        domains_11: Ptr<InRangeImpl<i32>>,
        domains_12: Ptr<ArbitraryImplBool>,
    ) {
        rt::scoped!(ElementOfImplWasmOpcode, t = ElementOfImplWasmOpcode::new_move(domains));
        rt::scoped!(ElementOfImplWasmOpcode, t_10 = ElementOfImplWasmOpcode::new_move(domains_2));
        rt::scoped!(ElementOfImplWasmOpcode, t_11 = ElementOfImplWasmOpcode::new_move(domains_3));
        rt::object!(t_2 = AggregateOfImplSimd128DomainSimd128Domain::construct_move(domains_4));
        rt::object!(t_3 = AggregateOfImplU8InRangeImplU8::construct_move(domains_5));
        rt::object!(t_4 = AggregateOfImplU8InRangeImplU8::construct_move(domains_6));
        rt::object!(t_5 = AggregateOfImplU8InRangeImplU8::construct_move(domains_7));
        rt::object!(t_6 = AggregateOfImplU8InRangeImplU8::construct_move(domains_8));
        rt::object!(t_7 = AggregateOfImplU8InRangeImplU8::construct_move(domains_9));
        rt::object!(t_8 = AggregateOfImplU8InRangeImplU8::construct_move(domains_10));
        rt::object!(t_9 = InRangeImpl::<i32>::construct_move(domains_11));
        rt::scoped!(ArbitraryImplBool, t_12 = ArbitraryImplBool::new_move(domains_12));
        rt::object!(
            AggregateOfImplWasmOpcodeElementOfImplSimd128,
            t_13 = tuple_of_u8_array(t.p(), t_10.p(), t_11.p(), t_2, t_3, t_4, t_5, t_6, t_7, t_8, t_9, t_12.p())
        );
        self.with_domains::<_, _, _, _, _, _, _, _, (), (), _, _, _, _, TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2>(ret, t_13);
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
        &self,
        ret: Ptr<
            Registration<
                SimdCrossCompilerDeterminismTest,
                rt::MemberFn,
                RegistrationWithDomainsBase<TupleWasmOpcodeWasmOpcodeSimd128>,
            >,
        >,
        domains: Ptr<ElementOfImplWasmOpcode>,
        domains_2: Ptr<ElementOfImplWasmOpcode>,
        domains_3: Ptr<ElementOfImplWasmOpcode>,
        domains_4: Ptr<ElementOfImplWasmOpcode>,
        domains_5: Ptr<AggregateOfImplSimd128>,
        domains_6: Ptr<OneOfImplI32>,
        domains_7: Ptr<InRangeImpl<u8>>,
        domains_8: Ptr<InRangeImpl<i32>>,
        domains_9: Ptr<ArbitraryImplBool>,
    ) {
        rt::scoped!(ElementOfImplWasmOpcode, t = ElementOfImplWasmOpcode::new_move(domains));
        rt::scoped!(ElementOfImplWasmOpcode, t_6 = ElementOfImplWasmOpcode::new_move(domains_2));
        rt::scoped!(ElementOfImplWasmOpcode, t_7 = ElementOfImplWasmOpcode::new_move(domains_3));
        rt::scoped!(ElementOfImplWasmOpcode, t_8 = ElementOfImplWasmOpcode::new_move(domains_4));
        rt::object!(t_2 = AggregateOfImplSimd128::construct_move(domains_5));
        rt::object!(t_3 = OneOfImplI32::construct_move(domains_6));
        rt::object!(t_4 = InRangeImpl::<u8>::construct_move(domains_7));
        rt::object!(t_5 = InRangeImpl::<i32>::construct_move(domains_8));
        rt::scoped!(ArbitraryImplBool, t_9 = ArbitraryImplBool::new_move(domains_9));
        rt::object!(
            AggregateOfImplWasmOpcodeElementOfImplWasmOpcode,
            t_10 = tuple_of_i32_element_of_impl(t.p(), t_6.p(), t_7.p(), t_8.p(), t_2, t_3, t_4, t_5, t_9.p())
        );
        self.with_domains::<_, _, _, _, _, _, _, _, (), (), _, _, _, _, TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny>(ret, t_10);
    }
}

impl RegistrationDefaultRegistrationBase<ModuleGenerationTest, rt::MemberFn, DefaultRegistrationBaseU8Allocator> {
    #[inline]
    pub unsafe fn with_domains_move(
        &self,
        ret: Ptr<Registration<ModuleGenerationTest, rt::MemberFn, RegistrationWithDomainsBase<TupleI32I32U8>>>,
        domains: Ptr<ArbitraryImpl<i32>>,
        domains_2: Ptr<ArbitraryImpl<i32>>,
        domains_3: Ptr<SequenceContainerOfImplU8>,
    ) {
        rt::scoped!(ArbitraryImpl<i32>, t = ArbitraryImpl::new_move(domains));
        rt::scoped!(ArbitraryImpl<i32>, t_3 = ArbitraryImpl::new_move(domains_2));
        rt::object!(t_2 = SequenceContainerOfImplU8::construct_move(domains_3));
        rt::object!(AggregateOfImplU8SequenceContainerOfImplI32, t_4 = tuple_of_u8_vector(t.p(), t_3.p(), t_2));
        self.with_domains::<_, _, ArbitraryImpl<i32>, ArbitraryImpl<i32>, SequenceContainerOfImplU8, i32, i32, vector<u8, allocator<u8>>, (), (), unsafe fn(*mut TupleI32I32U8, *mut TypedDomainConcept<TupleI32I32U8>, BitGenRef), unsafe fn(*mut TupleI32I32U8, *const TypedDomainConcept<TupleI32I32U8>, *const CopyableAny), _, _, TupleI32I32U8>(ret, t_4);
    }
}

impl RegistrationDefaultRegistrationBase<ModuleGenerationTest, rt::MemberFn, DefaultRegistrationBaseU8> {
    #[inline]
    pub unsafe fn with_domains_move(
        &self,
        ret: Ptr<Registration<ModuleGenerationTest, rt::MemberFn, RegistrationWithDomainsBase<TupleI32I32U8Allocator>>>,
        domains: Ptr<ArbitraryImpl<i32>>,
        domains_2: Ptr<ArbitraryImpl<i32>>,
        domains_3: Ptr<SequenceContainerOfImplU8>,
        domains_4: Ptr<ArbitraryImplBool>,
    ) {
        rt::scoped!(ArbitraryImpl<i32>, t = ArbitraryImpl::new_move(domains));
        rt::scoped!(ArbitraryImpl<i32>, t_3 = ArbitraryImpl::new_move(domains_2));
        rt::object!(t_2 = SequenceContainerOfImplU8::construct_move(domains_3));
        rt::scoped!(ArbitraryImplBool, t_4 = ArbitraryImplBool::new_move(domains_4));
        rt::object!(
            AggregateOfImplU8SequenceContainerOfImplBool,
            t_5 = tuple_of_i32_arbitrary_impl(t.p(), t_3.p(), t_2, t_4.p())
        );
        self.with_domains::<_, _, ArbitraryImpl<i32>, ArbitraryImpl<i32>, SequenceContainerOfImplU8, ArbitraryImplBool, i32, i32, vector<u8, allocator<u8>>, bool, vector<u8, allocator<u8>>, bool, unsafe fn(*mut TupleI32I32U8Allocator, *mut TypedDomainConcept<TupleI32I32U8Allocator>, BitGenRef), unsafe fn(*mut TupleI32I32U8Allocator, *const TypedDomainConcept<TupleI32I32U8Allocator>, *const CopyableAny), TupleI32I32U8Allocator>(ret, t_5);
    }
}

impl RegistrationWasmOpcodeRegistrationWithSeedsBaseFloat32 {
    #[inline]
    pub unsafe fn report_bad_seed_float32_cross_compiler_determinism_test(
        &self,
        seed: Ptr<TupleWasmOpcode>,
        status: Ptr<Status>,
    ) {
        {
            rt::temp!(t, string);
            fprintf_with_5_args::<_, _, _, _, _, _, _, _, Ptr<string>>(
                *stderr.p(),
                Ptr::to(&mut FormatSpecTemplate524292::new(
                    c"\n[!] Skipping WithSeeds() value in %s.%s:\n%s:%d: %s:\n{".p(),
                )),
                self.test_info.suite_name.p(),
                self.test_info.test_name.p(),
                self.test_info.file.p(),
                self.test_info.line.p(),
                {
                    status.to_string(t.p(), status_to_string_mode::DEFAULT);
                    t.live()
                },
            );
        }
        // We use a direct call to PrintUserValue because we don't have a
        // corpus_type object to pass to PrintValue.
        let mut print_one_arg =
            RegistrationReportBadSeedClosure_2::<Float32CrossCompilerDeterminismTest, TupleWasmOpcode> {
                seed,
                first: true,
                _of: PhantomData,
            };
        apply_index_report_bad_seed_closure(RegistrationReportBadSeedClosure::<
            Float32CrossCompilerDeterminismTest,
            TupleWasmOpcode,
        > {
            print_one_arg: print_one_arg.p(),
            _of: PhantomData,
        });
        fprintf_io_file(*stderr.p(), Ptr::to(&mut FormatSpecTemplate0::new(c"}\n\n".p())));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegistrationReportBadSeedClosure_2<Fixture, T> {
    pub seed: Ptr<T>,
    pub first: bool,
    pub _of: PhantomData<Fixture>,
}

impl RegistrationReportBadSeedClosure_2<Float32CrossCompilerDeterminismTest, TupleWasmOpcode> {
    #[inline]
    pub unsafe fn call(&self, i: integral_constant<usize>) {
        if !self.first {
            fprintf_io_file(*stderr.p(), Ptr::to(&mut FormatSpecTemplate0::new(c", ".p())));
        }
        self.m().first = false;
        autodetect_type_printer().print_user_value_wasm_opcode(
            *get_copy_float32_0(self.seed),
            FormatRawSink::new::<ostream>(cerr.p()),
            PrintMode::HumanReadable,
        );
    }

    #[inline]
    pub unsafe fn call_usize(&self, i: integral_constant<usize>) {
        if !self.first {
            fprintf_io_file(*stderr.p(), Ptr::to(&mut FormatSpecTemplate0::new(c", ".p())));
        }
        self.m().first = false;
        Ptr::to(&mut autodetect_type_printer_3()).print_user_value(
            get_copy_float32_1(self.seed),
            FormatRawSink::new::<ostream>(cerr.p()),
            PrintMode::HumanReadable,
        );
    }
}

impl RegistrationReportBadSeedClosureFloat32CrossCompilerDeterminismTest {
    #[inline]
    pub unsafe fn call(&self, i: integral_constant<usize>) {
        if !self.first {
            fprintf_io_file(*stderr.p(), Ptr::to(&mut FormatSpecTemplate0::new(c", ".p())));
        }
        self.m().first = false;
        autodetect_type_printer().print_user_value_wasm_opcode(
            *get_copy_0_tuple(self.seed),
            FormatRawSink::new::<ostream>(cerr.p()),
            PrintMode::HumanReadable,
        );
    }

    #[inline]
    pub unsafe fn call_float32(&self, i: integral_constant<usize>) {
        if !self.first {
            fprintf_io_file(*stderr.p(), Ptr::to(&mut FormatSpecTemplate0::new(c", ".p())));
        }
        self.m().first = false;
        Ptr::to(&mut autodetect_type_printer_3()).print_user_value(
            get_copy_1_tuple(self.seed),
            FormatRawSink::new::<ostream>(cerr.p()),
            PrintMode::HumanReadable,
        );
    }

    #[inline]
    pub unsafe fn call_float32_2(&self, i: integral_constant<usize>) {
        if !self.first {
            fprintf_io_file(*stderr.p(), Ptr::to(&mut FormatSpecTemplate0::new(c", ".p())));
        }
        self.m().first = false;
        Ptr::to(&mut autodetect_type_printer_3()).print_user_value(
            get_copy_2_2(self.seed),
            FormatRawSink::new::<ostream>(cerr.p()),
            PrintMode::HumanReadable,
        );
    }
}

impl RegistrationReportBadSeedClosure_2<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeBoolSimd128> {
    #[inline]
    pub unsafe fn call_i32(&self, i: integral_constant<usize>) {
        if !self.first {
            fprintf_io_file(*stderr.p(), Ptr::to(&mut FormatSpecTemplate0::new(c", ".p())));
        }
        self.m().first = false;
        autodetect_type_printer().print_user_value_wasm_opcode(
            *get_copy_0_2(self.seed),
            FormatRawSink::new::<ostream>(cerr.p()),
            PrintMode::HumanReadable,
        );
    }

    #[inline]
    pub unsafe fn call_i32_2(&self, i: integral_constant<usize>) {
        if !self.first {
            fprintf_io_file(*stderr.p(), Ptr::to(&mut FormatSpecTemplate0::new(c", ".p())));
        }
        self.m().first = false;
        Ptr::to(&mut autodetect_type_printer_4()).print_user_value_simd128_2(
            get_copy_1_2(self.seed),
            FormatRawSink::new::<ostream>(cerr.p()),
            PrintMode::HumanReadable,
        );
    }
}

impl<Fixture: Copy, T: Copy, U: Copy, V: Copy> RegistrationReportBadSeedClosure_2<Fixture, tuple_4<T, U, V, bool>> {
    #[inline]
    pub unsafe fn call<const N: usize>(&self, i: integral_constant<usize>)
    where
        Ptr<tuple_4<T, U, V, bool>>: GetBool<i32, N>,
    {
        if !self.first {
            fprintf_io_file(*stderr.p(), Ptr::to(&mut FormatSpecTemplate0::new(c", ".p())));
        }
        self.m().first = false;
        autodetect_type_printer().print_user_value::<_, Int128>(
            *<Ptr<tuple_4<T, U, V, bool>> as GetBool<i32, N>>::get(self.seed),
            FormatRawSink::new::<ostream>(cerr.p()),
            PrintMode::HumanReadable,
        );
    }

    #[inline]
    pub unsafe fn call_2(&self, i: integral_constant<usize>) {
        if !self.first {
            fprintf_io_file(*stderr.p(), Ptr::to(&mut FormatSpecTemplate0::new(c", ".p())));
        }
        self.m().first = false;
        autodetect_type_printer().print_user_value_bool(
            *get_copy_3_2(self.seed),
            FormatRawSink::new::<ostream>(cerr.p()),
            PrintMode::HumanReadable,
        );
    }
}

impl RegistrationReportBadSeedClosure_2<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeWasmOpcodeSimd128> {
    #[inline]
    pub unsafe fn call<const N: usize>(&self, i: integral_constant<usize>)
    where
        Ptr<TupleWasmOpcodeWasmOpcodeSimd128>: Get<N>,
    {
        if !self.first {
            fprintf_io_file(*stderr.p(), Ptr::to(&mut FormatSpecTemplate0::new(c", ".p())));
        }
        self.m().first = false;
        autodetect_type_printer().print_user_value_wasm_opcode(
            *<Ptr<TupleWasmOpcodeWasmOpcodeSimd128> as Get<N>>::get(self.seed),
            FormatRawSink::new::<ostream>(cerr.p()),
            PrintMode::HumanReadable,
        );
    }

    #[inline]
    pub unsafe fn call_2<T: Copy, const N: usize>(&self, i: integral_constant<usize>)
    where
        IntegralPrinter: PrintUserValueI32<T>,
        Ptr<TupleWasmOpcodeWasmOpcodeSimd128>: Get_2<T, N>,
    {
        if !self.first {
            fprintf_io_file(*stderr.p(), Ptr::to(&mut FormatSpecTemplate0::new(c", ".p())));
        }
        self.m().first = false;
        <IntegralPrinter as PrintUserValueI32<T>>::print_user_value(
            &autodetect_type_printer(),
            *<Ptr<TupleWasmOpcodeWasmOpcodeSimd128> as Get_2<T, N>>::get(self.seed),
            FormatRawSink::new::<ostream>(cerr.p()),
            PrintMode::HumanReadable,
        );
    }

    #[inline]
    pub unsafe fn call_wasm_opcode(&self, i: integral_constant<usize>) {
        if !self.first {
            fprintf_io_file(*stderr.p(), Ptr::to(&mut FormatSpecTemplate0::new(c", ".p())));
        }
        self.m().first = false;
        Ptr::to(&mut autodetect_type_printer_4()).print_user_value_simd128(
            get_copy_wasm_opcode_4(self.seed),
            FormatRawSink::new::<ostream>(cerr.p()),
            PrintMode::HumanReadable,
        );
    }

    #[inline]
    pub unsafe fn call_wasm_opcode_2(&self, i: integral_constant<usize>) {
        if !self.first {
            fprintf_io_file(*stderr.p(), Ptr::to(&mut FormatSpecTemplate0::new(c", ".p())));
        }
        self.m().first = false;
        autodetect_type_printer().print_user_value_bool(
            *get_copy_wasm_opcode_8(self.seed),
            FormatRawSink::new::<ostream>(cerr.p()),
            PrintMode::HumanReadable,
        );
    }
}

impl RegistrationReportBadSeedClosure_2<ModuleGenerationTest, TupleI32I32U8Allocator> {
    #[inline]
    pub unsafe fn call_u8(&self, i: integral_constant<usize>) {
        if !self.first {
            fprintf_io_file(*stderr.p(), Ptr::to(&mut FormatSpecTemplate0::new(c", ".p())));
        }
        self.m().first = false;
        autodetect_type_printer().print_user_value::<_, Int128>(
            *get_copy_0_2(self.seed),
            FormatRawSink::new::<ostream>(cerr.p()),
            PrintMode::HumanReadable,
        );
    }

    #[inline]
    pub unsafe fn call_u8_2(&self, i: integral_constant<usize>) {
        if !self.first {
            fprintf_io_file(*stderr.p(), Ptr::to(&mut FormatSpecTemplate0::new(c", ".p())));
        }
        self.m().first = false;
        autodetect_type_printer_5().print_user_value_u8(
            get_copy_2_tuple(self.seed),
            FormatRawSink::new::<ostream>(cerr.p()),
            PrintMode::HumanReadable,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegistrationReportBadSeedClosure<Fixture, T> {
    pub print_one_arg: Ptr<RegistrationReportBadSeedClosure_2<Fixture, T>>,
    pub _of: PhantomData<Fixture>,
}

impl RegistrationReportBadSeedClosure<Float32CrossCompilerDeterminismTest, TupleWasmOpcode> {
    #[inline]
    pub unsafe fn call(&self, i: integral_constant<usize>, i_2: integral_constant<usize>) {
        self.print_one_arg.call(i);
        self.print_one_arg.call_usize(i_2);
    }
}

impl RegistrationReportBadSeedClosureFloat32CrossCompilerDeterminismTest_2 {
    #[inline]
    pub unsafe fn call(
        &self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) {
        self.print_one_arg.call(i);
        self.print_one_arg.call_float32(i_2);
        self.print_one_arg.call_float32_2(i_3);
    }
}

impl RegistrationReportBadSeedClosure<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeBoolSimd128> {
    #[inline]
    pub unsafe fn call(
        &self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
        i_4: integral_constant<usize>,
    ) {
        self.print_one_arg.call_i32(i);
        self.print_one_arg.call_i32_2(i_2);
        self.print_one_arg.call::<2>(i_3);
        self.print_one_arg.call_2(i_4);
    }
}

impl RegistrationReportBadSeedClosure<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeWasmOpcodeSimd128> {
    #[inline]
    pub unsafe fn call(
        &self,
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
        self.print_one_arg.call::<0>(i);
        self.print_one_arg.call::<1>(i_2);
        self.print_one_arg.call::<2>(i_3);
        self.print_one_arg.call::<3>(i_4);
        self.print_one_arg.call_wasm_opcode(i_5);
        self.print_one_arg.call_2::<i32, 5>(i_6);
        self.print_one_arg.call_2::<u8, 6>(i_7);
        self.print_one_arg.call_2::<i32, 7>(i_8);
        self.print_one_arg.call_wasm_opcode_2(i_9);
    }
}

impl RegistrationReportBadSeedClosure<ModuleGenerationTest, TupleI32I32U8Allocator> {
    #[inline]
    pub unsafe fn call(
        &self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
        i_4: integral_constant<usize>,
    ) {
        self.print_one_arg.call_u8(i);
        self.print_one_arg.call::<1>(i_2);
        self.print_one_arg.call_u8_2(i_3);
        self.print_one_arg.call_2(i_4);
    }
}

impl<Fixture: Copy, T: Copy> Registration<Fixture, rt::MemberFn, RegistrationWithDomainsBase<T>> {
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
        T2_6: Copy,
        T2_7: Copy,
        const N: usize,
    >(
        &self,
        ret: Ptr<Registration<Fixture, rt::MemberFn, RegistrationWithSeedsBase<RegistrationWithDomainsBase<T>>>>,
        seeds: Span<T>,
    ) where
        RegistrationWithDomainsBase<T>: rt::Destroy,
        RegistrationWithSeedsBase<RegistrationWithDomainsBase<T>>: rt::Destroy,
        Registration<Fixture, rt::MemberFn, RegistrationWithSeedsBase<RegistrationWithDomainsBase<T>>>:
            rt::Destroy + ReportBadSeed<T, N>,
        Domain<T>: Assign<U, V, W, X, Y, Z, T2_3, T2_4, T2_5, T2_6>,
        DomainModel<T2_7, T>: TypedFromValue<T> + UntypedValidateCorpusValue,
    {
        rt::temp!(t, BasicTestInfo);
        rt::temp!(t_3, RegistrationWithDomainsBase<T>);
        rt::temp!(t_2, RegistrationWithSeedsBase<RegistrationWithDomainsBase<T>>);
        rt::temp!(t_4, Registration<Fixture, rt::MemberFn, RegistrationWithSeedsBase<RegistrationWithDomainsBase<T>>>);
        ({
            *t.p().m() = BasicTestInfo::new_move(self.test_info.p());
            let a = t.live();
            let target_function = self.target_function;
            t_3.p().construct_move::<U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4, T2_5, T2_6>(self.p().cast());
            t_2.p().construct::<U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4, T2_5, T2_6>(t_3.live());
            t_4.p().construct::<U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4, T2_5, T2_6>(a, target_function, t_2.live());
            t_4.live()
        })
        .with_seeds::<T2_7, N, U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4, T2_5, T2_6>(ret, seeds);
    }
}

impl RegistrationDefaultRegistrationBase<NoFixture, Option<unsafe fn(*mut string)>, DefaultRegistrationBase1<string>> {
    #[inline]
    pub unsafe fn seeds(&self, ret: Ptr<vector<CopyableAny, allocator<CopyableAny>>>) { *ret.m() = vector::new(); }

    #[inline]
    pub unsafe fn seed_provider(&self) -> Ptr<rt::c_void> { Ptr::null() }
}

impl<Fixture: Copy, TargetFunction: Copy, Base: Copy> Registration<Fixture, TargetFunction, Base> {
    #[inline]
    pub unsafe fn seed_provider(&self) -> Ptr<rt::c_void> { Ptr::null() }
}

impl<Fixture: Copy, TargetFunction: Copy, Base: Copy> rt::Destroy
    for RegistrationDefaultRegistrationBase<Fixture, TargetFunction, Base>
{
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationDefaultRegistrationBase<Fixture, TargetFunction, Base>) {
        RegistrationDefaultRegistrationBase::<Fixture, TargetFunction, Base>::destroy(&*this)
    }
}

impl rt::Destroy for RegistrationStringRegistrationWithDomainsBase {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationStringRegistrationWithDomainsBase) {
        RegistrationStringRegistrationWithDomainsBase::destroy(&*this)
    }
}

impl rt::Destroy for RegistrationI32VectorRegistrationWithDomainsBase {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationI32VectorRegistrationWithDomainsBase) {
        RegistrationI32VectorRegistrationWithDomainsBase::destroy(&*this)
    }
}

impl rt::Destroy for Registration<JSONTest, rt::MemberFn, RegistrationWithDomainsBase<TupleStringBasicStringI8>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut Registration<JSONTest, rt::MemberFn, RegistrationWithDomainsBase<TupleStringBasicStringI8>>,
    ) {
        Registration::<JSONTest, rt::MemberFn, RegistrationWithDomainsBase<TupleStringBasicStringI8>>::destroy(&*this)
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
            &*this,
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
        Registration::<RegExpOneByteTest, rt::MemberFn, RegistrationWithDomainsBase<TupleStringBasicStringFlagsU8>>::destroy(&*this)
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
        Registration::<RegExpTwoByteTest, rt::MemberFn, RegistrationWithDomainsBase<TupleStringBasicStringFlagsU16>>::destroy(&*this)
    }
}

impl rt::Destroy for Registration<SafepointTableFuzzTest, rt::MemberFn, RegistrationWithDomainsBase<TupleI32Set>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut Registration<SafepointTableFuzzTest, rt::MemberFn, RegistrationWithDomainsBase<TupleI32Set>>,
    ) {
        Registration::<SafepointTableFuzzTest, rt::MemberFn, RegistrationWithDomainsBase<TupleI32Set>>::destroy(&*this)
    }
}

impl rt::Destroy for Registration<SimplifiedLoweringFuzzTest, rt::MemberFn, RegistrationWithDomainsBase<tuple_1_2>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut Registration<SimplifiedLoweringFuzzTest, rt::MemberFn, RegistrationWithDomainsBase<tuple_1_2>>,
    ) {
        Registration::<SimplifiedLoweringFuzzTest, rt::MemberFn, RegistrationWithDomainsBase<tuple_1_2>>::destroy(
            &*this,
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
        Registration::<Float32CrossCompilerDeterminismTest, rt::MemberFn, RegistrationWithDomainsBase<TupleWasmOpcode>>::destroy(&*this)
    }
}

impl rt::Destroy for RegistrationWasmOpcodeRegistrationWithSeedsBaseFloat32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationWasmOpcodeRegistrationWithSeedsBaseFloat32) {
        RegistrationWasmOpcodeRegistrationWithSeedsBaseFloat32::destroy(&*this)
    }
}

impl rt::Destroy for RegistrationWasmOpcodeRegistrationWithDomainsBase {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationWasmOpcodeRegistrationWithDomainsBase) {
        RegistrationWasmOpcodeRegistrationWithDomainsBase::destroy(&*this)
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
            &*this,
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
        >::destroy(&*this)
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
        >::destroy(&*this)
    }
}

impl rt::Destroy for RegistrationWasmOpcodeRegistrationWithSeedsBaseSimd128 {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationWasmOpcodeRegistrationWithSeedsBaseSimd128) {
        RegistrationWasmOpcodeRegistrationWithSeedsBaseSimd128::destroy(&*this)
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
        >::destroy(&*this)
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
        >::destroy(&*this)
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
        >::destroy(&*this)
    }
}

impl rt::Destroy for RegistrationWasmOpcodeRegistrationWithSeedsBaseWasmOpcode {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationWasmOpcodeRegistrationWithSeedsBaseWasmOpcode) {
        RegistrationWasmOpcodeRegistrationWithSeedsBaseWasmOpcode::destroy(&*this)
    }
}

impl rt::Destroy for Registration<TypeCanonicalizerTest, rt::MemberFn, RegistrationWithDomainsBase<TupleModule>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut Registration<TypeCanonicalizerTest, rt::MemberFn, RegistrationWithDomainsBase<TupleModule>>,
    ) {
        Registration::<TypeCanonicalizerTest, rt::MemberFn, RegistrationWithDomainsBase<TupleModule>>::destroy(&*this)
    }
}

impl rt::Destroy for Registration<ModuleGenerationTest, rt::MemberFn, RegistrationWithDomainsBase<TupleI32I32U8>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut Registration<ModuleGenerationTest, rt::MemberFn, RegistrationWithDomainsBase<TupleI32I32U8>>,
    ) {
        Registration::<ModuleGenerationTest, rt::MemberFn, RegistrationWithDomainsBase<TupleI32I32U8>>::destroy(&*this)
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
            &*this,
        )
    }
}

impl rt::Destroy for RegistrationI32RegistrationWithDomainsBase {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegistrationI32RegistrationWithDomainsBase) {
        RegistrationI32RegistrationWithDomainsBase::destroy(&*this)
    }
}

rt::forward!(RegistrationWasmOpcodeRegistrationWithSeedsBaseFloat32 as ReportBadSeed<TupleWasmOpcode, 0>: report_bad_seed(&self, seed: Ptr<TupleWasmOpcode>, status: Ptr<Status>) = Self::report_bad_seed_float32_cross_compiler_determinism_test);
rt::forward!(Registration<Float32CrossCompilerDeterminismTest, rt::MemberFn, RegistrationWithSeedsBaseWasmOpcode> as ReportBadSeed<tuple<WasmOpcode, Float32, Float32>, 0>: report_bad_seed(&self, seed: Ptr<tuple<WasmOpcode, Float32, Float32>>, status: Ptr<Status>) = Self::report_bad_seed::<3>);

impl<T: Copy, const N: usize> ReportBadSeed<T, N>
    for Registration<
        SimdCrossCompilerDeterminismTest,
        rt::MemberFn,
        RegistrationWithSeedsBase<RegistrationWithDomainsBase<T>>,
    >
where
    RegistrationReportBadSeedClosure<SimdCrossCompilerDeterminismTest, T>: ApplyIndexUpdateMemoryDictionaryClosure<
            N,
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
            0,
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
        >,
{
    #[inline(always)]
    unsafe fn report_bad_seed(&self, seed: Ptr<T>, status: Ptr<Status>) {
        Registration::<
            SimdCrossCompilerDeterminismTest,
            rt::MemberFn,
            RegistrationWithSeedsBase<RegistrationWithDomainsBase<T>>,
        >::report_bad_seed::<N>(self, seed, status)
    }
}

rt::forward!(RegistrationI32RegistrationWithDomainsBase as ReportBadSeed<TupleI32I32U8Allocator, 0>: report_bad_seed(&self, seed: Ptr<TupleI32I32U8Allocator>, status: Ptr<Status>) = Self::report_bad_seed::<4>);

pub type RegistrationReportBadSeedClosureFloat32CrossCompilerDeterminismTest =
    RegistrationReportBadSeedClosure_2<Float32CrossCompilerDeterminismTest, tuple<WasmOpcode, Float32, Float32>>;

pub trait Get<const IP: usize>: Sized {
    unsafe fn get(__t: Ptr<TupleWasmOpcodeWasmOpcodeSimd128>) -> Ptr<WasmOpcode>;
}

pub trait Get_2<T, const IP: usize>: Sized {
    unsafe fn get(__t: Ptr<TupleWasmOpcodeWasmOpcodeSimd128>) -> Ptr<T>;
}

pub type RegistrationReportBadSeedClosureFloat32CrossCompilerDeterminismTest_2 =
    RegistrationReportBadSeedClosure<Float32CrossCompilerDeterminismTest, tuple<WasmOpcode, Float32, Float32>>;

rt::forward!(RegistrationReportBadSeedClosure<SimdCrossCompilerDeterminismTest, TupleWasmOpcodeBoolSimd128> as CallWith3Values_9: call(&self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>, i_4: integral_constant<usize>) = Self::call);
rt::forward!(RegistrationReportBadSeedClosure<ModuleGenerationTest, TupleI32I32U8Allocator> as CallWith3Values_9: call(&self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>, i_4: integral_constant<usize>) = Self::call);

pub trait ReportBadSeed<T, const N: usize>: Sized {
    unsafe fn report_bad_seed(&self, seed: Ptr<T>, status: Ptr<Status>);
}

impl<Fixture: Copy, TargetFunction: Copy, T: Copy> Seeds
    for Registration<Fixture, TargetFunction, RegistrationWithDomainsBase<T>>
{
    #[inline(always)]
    unsafe fn seeds(&self, ret: Ptr<vector<CopyableAny, allocator<CopyableAny>>>) {
        Registration::<Fixture, TargetFunction, RegistrationWithDomainsBase<T>>::seeds(self, ret)
    }
}

impl<Fixture: Copy, T: Copy> Seeds
    for Registration<Fixture, rt::MemberFn, RegistrationWithSeedsBase<RegistrationWithDomainsBase<T>>>
{
    #[inline(always)]
    unsafe fn seeds(&self, ret: Ptr<vector<CopyableAny, allocator<CopyableAny>>>) {
        Registration::<Fixture, rt::MemberFn, RegistrationWithSeedsBase<RegistrationWithDomainsBase<T>>>::seeds(
            self, ret,
        )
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
    ret: Ptr<RegistrationDefaultRegistrationBase<Fixture, rt::MemberFn, T>>,
    suite_name: Ptr<string>,
    test_name: Ptr<string>,
    file: Ptr<string>,
    line: i32,
    target_function: rt::MemberFn,
) {
    *ret.m() = {
        RegistrationDefaultRegistrationBase::<Fixture, rt::MemberFn, T>::new(
            Ptr::to(
                &mut rt::scoped(BasicTestInfo {
                    suite_name: string::new_move(suite_name),
                    test_name: string::new_move(test_name),
                    file: string::new_move(file),
                    line,
                    uses_fixture: true,
                })
                .0,
            ),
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
    ret: Ptr<RegistrationDefaultRegistrationBase<NoFixture, Option<T>, U>>,
    suite_name: Ptr<string>,
    test_name: Ptr<string>,
    file: Ptr<string>,
    line: i32,
    target_function: Option<T>,
) {
    *ret.m() = {
        RegistrationDefaultRegistrationBase::<NoFixture, Option<T>, U>::new(
            Ptr::to(
                &mut rt::scoped(BasicTestInfo {
                    suite_name: string::new_move(suite_name),
                    test_name: string::new_move(test_name),
                    file: string::new_move(file),
                    line,
                    uses_fixture: false,
                })
                .0,
            ),
            target_function,
        )
    };
}
