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
// From third_party/fuzztest/src/fuzztest/internal/domains/domain_base.h

use std::marker::PhantomData;
use std::ptr;
use crate::experimental::fuzztests::modules_fuzztest::ModuleGraphSpec;
use crate::imports::{cerr, exit, stderr};
use crate::lib::bit_reference;
use crate::lib::absl::random::bit_gen_ref::BitGenRef;
use crate::lib::absl::random::distributions::{bernoulli, uniform_bit_gen_ref, uniform_bit_gen_ref_u32};
use crate::lib::absl::strings::internal::str_format::bind::FormatSpecTemplate;
use crate::lib::absl::strings::str_format::{FormatRawSink, fprintf_with_arg};
use crate::lib::absl::types::source_location::{PrivateTag, SourceLocation};
use crate::lib::bit_reference::__bit_iterator;
use crate::lib::functional::{eq, function, invoke_fn};
use crate::lib::list::list;
use crate::lib::memory::allocator;
use crate::lib::optional::{
    NULLOPT, OptionalASTNode, OptionalCopyableAnyTuple, OptionalCopyableAnyTupleCopyableAnyCopyableAny,
    OptionalCopyableAnyTupleCopyableAnyCopyableAny_2, OptionalCopyableAnyTupleTuple,
    OptionalElementOfImplCorpusTypeList, OptionalElementOfImplCorpusTypeTupleBool,
    OptionalElementOfImplCorpusTypeTupleCopyableAny, OptionalElementOfImplCorpusTypeTupleCopyableAnyTuple,
    OptionalElementOfImplCorpusTypeTupleCopyableAny_3, OptionalElementOfImplCorpusTypeTupleElementOfImplCorpusType,
    OptionalElementOfImplCorpusTypeVariantU32, OptionalElementOfImplCorpusTypeVariantVariant, OptionalFlag,
    OptionalI32Array, OptionalI32Tuple, OptionalRegexpDFAEdge, OptionalStorageBaseCopyableAnyTuple,
    OptionalStorageBaseCopyableAnyTupleCopyableAny, OptionalStorageBaseElementOfImplCorpusTypeList,
    OptionalStorageBaseElementOfImplCorpusTypeTupleCopyableAnyCopyableAny,
    OptionalStorageBaseElementOfImplCorpusTypeTupleCopyableAnyElementOfImplCorpusType,
    OptionalStorageBaseElementOfImplCorpusTypeVariantU32, OptionalStorageBaseI32TupleArray,
    OptionalStorageBaseRegexpDFAEdge, OptionalStorageBaseTupleVariant, OptionalTupleVariantList_2,
    OptionalTupleVariantVariant, OptionalU8TupleList, __optional_destruct_base, __optional_storage_base, optional,
};
use crate::lib::ostream::ostream;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::tuple::{
    TupleCopyableAnyTupleCopyableAny, TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2, TupleElementOfImplCorpusTypeVariantList, TupleI32I32U8,
    TupleI32I32U8Allocator, TupleSimd128ArraySimd128, TupleU8ListTupleU8, TupleWasmOpcodeBoolSimd128,
    TupleWasmOpcodeFuzzBinopOpFuzzBinopOp, TupleWasmOpcodeSimd128Simd128, TupleWasmOpcodeWasmOpcodeSimd128,
};
use crate::lib::vector::{
    VectorCopyableAnyTuple, VectorCopyableAnyTupleTuple, VectorElementOfImplCorpusTypeList,
    VectorElementOfImplCorpusTypeTupleCopyableAny, VectorElementOfImplCorpusTypeTupleCopyableAny_2,
    VectorElementOfImplCorpusTypeVariantU32, VectorFlagVariant, VectorFunctionType, VectorI32TupleArray,
    VectorRegexpDFAEdge, VectorSimd128_3, VectorSimd128_4, VectorSyntheticModuleKind, VectorTupleVariant,
    VectorWasmOpcode, vector,
};
use crate::src::common::simd128::Simd128;
use crate::src::copies::lib::vector::VectorBool;
use crate::src::regexp::regexp_flags::Flag;
use crate::src::wasm::value_type::GenericKind;
use crate::src::wasm::wasm_opcodes::WasmOpcode;
use crate::test_::unittests::copies::lib::absl::strings::internal::str_format::bind::FormatSpecTemplate0;
use crate::test_::unittests::copies::lib::absl::strings::str_format::fprintf_io_file;
use crate::test_::unittests::copies::lib::tuple::{TupleCopyableAny, TupleElementOfImplCorpusTypeVariantVariant};
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::type_support;
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    AggregateOfImplWasmOpcodeElementOfImplSimd128, AggregateOfImplWasmOpcodeElementOfImplWasmOpcode,
};
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::{
    ElementOfImplGenericKind, ElementOfImplWasmOpcode,
};
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::one_of_impl::{
    OneOfImplFlag, OneOfImplU32,
};
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::{FieldType, StructType, SubType};
use crate::third_party::abseil_cpp::absl::status::status::{Status, invalid_argument_error, status_to_string_mode};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    AggregateOfImplConstructorOfClosure, AggregateOfImplDriverActionSpec, AggregateOfImplFieldType,
    AggregateOfImplFloat32, AggregateOfImplI32InRangeImplSimd128, AggregateOfImplI32InRangeImplWasmOpcode,
    AggregateOfImplSimd128DomainFuzzBinopOp, AggregateOfImplSimd128DomainSimd128,
    AggregateOfImplSimd128DomainSimd128Domain,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::arbitrary_impl::ArbitraryImplBool;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::bit_flag_combination_of_impl::BitFlagCombinationOfImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl::{
    ContainerOfImplBaseSyntheticModuleKind, SequenceContainerOfImplSyntheticModuleKind,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_base::{
    DomainBase, DomainBaseArbitraryBinopStructureClosure, DomainBaseArbitrarySimdClosure, DomainBaseBoolArbitraryImpl,
    DomainBaseBoolElementOfImpl, DomainBaseF64, DomainBaseFlag, DomainBaseFlagOneOfImpl, DomainBaseFunctionTypeVariant,
    DomainBaseI32SetAssociativeContainerOfImpl, DomainBaseI32TupleI32, DomainBaseI32TupleU8, DomainBaseInRegexpImpl,
    DomainBaseSimd128Simd128, DomainBaseSimd128Simd128Domain, DomainBaseStructType, DomainBaseSyntheticModuleKind,
    DomainBaseU16ArbitraryImpl, DomainBaseU32ElementOfImpl, DomainBaseWasmOpcodeFloat32,
    DomainBaseWasmOpcodeWasmOpcode,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_type_erasure::{
    DomainModel, DomainModelGenericKindElementOfImpl, DomainModelWasmOpcodeElementOfImpl,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::{
    ElementOfImpl, ElementOfImplCorpusType,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_grammar_impl::{ASTNode, InGrammarImpl};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_regexp_impl::InRegexpImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::map_impl::{
    MapImplBoolArbitraryImpl, MapImplI32, MapImplValue, ReversibleMapImplArbitrarySimdClosure,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::mutation_metadata::MutationMetadata;
use crate::third_party::fuzztest::src::fuzztest::internal::printer::PrintMode;
use crate::third_party::fuzztest::src::fuzztest::internal::serialization::IRObject;
use crate::third_party::fuzztest::src::fuzztest::internal::type_support::{
    FloatingPrinter, IntegralPrinter, autodetect_type_printer,
};

impl DomainBaseSimd128Simd128 {
    #[inline]
    pub unsafe fn destroy_copyable_any(this: *mut Self) {
        function::destroy(&raw mut (*this).seed_provider);
        VectorCopyableAnyTupleTuple::destroy_5(&raw mut (*this).seeds);
    }

    /// Stores `seeds` to be occasionally sampled from during value initialization.
    /// When called multiple times, appends to the previously added seeds.
    ///
    /// Note: Beware of the weird corner case when calling `.WithSeeds({0})`. This
    /// will result in an ambiguous call, since `{0}` can be interpreted as
    /// `std::function`. Use `.WithSeeds(std::vector{0})` instead.
    #[inline]
    pub unsafe fn with_seeds_simd128_aggregate_of_impl(
        this: *mut Self,
        seeds: *const VectorSimd128_3,
    ) -> *mut AggregateOfImplSimd128DomainSimd128 {
        VectorCopyableAnyTupleTuple::reserve_copyable_any_allocator(
            &raw mut (*this).seeds,
            VectorCopyableAnyTupleTuple::size(&raw const (*this).seeds).wrapping_add(VectorSimd128_3::size(seeds)),
        );
        for seed in rt::each(VectorSimd128_3::begin(seeds).__i, VectorSimd128_3::end(seeds).__i) {
            let mut corpus_value = rt::room!(OptionalCopyableAnyTupleCopyableAnyCopyableAny_2);
            AggregateOfImplSimd128DomainSimd128::from_value(&raw mut corpus_value, Self::derived(this), seed);
            let _corpus_value = rt::guard(&raw mut corpus_value);
            if !OptionalStorageBaseCopyableAnyTuple::has_value(&raw const corpus_value.base.base.base.base.base) {
                {
                    rt::temp!(t, Status);
                    invalid_argument_error(
                        t.p(),
                        string_view::of(c"Seed could not be converted to the internal corpus value"),
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            190,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/domain_base.h".as_ptr(),
                        ),
                    );
                    Self::report_bad_seed_and_exit(seed, t.live());
                }
            }
            let mut valid = rt::room!(Status);
            AggregateOfImplSimd128DomainSimd128::validate_corpus_value(
                &raw mut valid,
                Self::derived(this),
                OptionalCopyableAnyTupleCopyableAnyCopyableAny_2::deref_mut(&raw mut corpus_value),
            );
            let _valid = rt::guard(&raw mut valid);
            if !Status::ok(&raw const valid) {
                Self::report_bad_seed_and_exit(seed, &raw const valid);
            }
            VectorCopyableAnyTupleTuple::push_back_copyable_any(
                &raw mut (*this).seeds,
                OptionalCopyableAnyTupleCopyableAnyCopyableAny_2::deref_move(&raw mut corpus_value),
            );
        }
        Self::derived(this)
    }
}

impl DomainBaseSimd128Simd128Domain {
    #[inline]
    pub unsafe fn destroy_4(this: *mut Self) {
        function::destroy(&raw mut (*this).seed_provider);
        VectorCopyableAnyTuple::destroy_copyable_any(&raw mut (*this).seeds);
    }

    #[inline]
    pub unsafe fn with_seeds_simd128_aggregate_of_impl(
        this: *mut Self,
        seeds: *const VectorSimd128_4,
    ) -> *mut AggregateOfImplSimd128DomainSimd128Domain {
        VectorCopyableAnyTuple::reserve_copyable_any_allocator(
            &raw mut (*this).seeds,
            VectorCopyableAnyTuple::size(&raw const (*this).seeds).wrapping_add(VectorSimd128_4::size(seeds)),
        );
        for seed in rt::each(VectorSimd128_4::begin(seeds).__i, VectorSimd128_4::end(seeds).__i) {
            let mut corpus_value = rt::room!(OptionalCopyableAnyTupleCopyableAnyCopyableAny);
            AggregateOfImplSimd128DomainSimd128Domain::from_value(&raw mut corpus_value, Self::derived(this), seed);
            let _corpus_value = rt::guard(&raw mut corpus_value);
            if !OptionalStorageBaseCopyableAnyTupleCopyableAny::has_value(
                &raw const corpus_value.base.base.base.base.base,
            ) {
                {
                    rt::temp!(t, Status);
                    invalid_argument_error(
                        t.p(),
                        string_view::of(c"Seed could not be converted to the internal corpus value"),
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            190,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/domain_base.h".as_ptr(),
                        ),
                    );
                    Self::report_bad_seed_and_exit(seed, t.live());
                }
            }
            let mut valid = rt::room!(Status);
            AggregateOfImplSimd128DomainSimd128Domain::validate_corpus_value(
                &raw mut valid,
                Self::derived(this),
                OptionalCopyableAnyTupleCopyableAnyCopyableAny::deref_mut_2(&raw mut corpus_value),
            );
            let _valid = rt::guard(&raw mut valid);
            if !Status::ok(&raw const valid) {
                Self::report_bad_seed_and_exit(seed, &raw const valid);
            }
            VectorCopyableAnyTuple::push_back_copyable_any(
                &raw mut (*this).seeds,
                OptionalCopyableAnyTupleCopyableAnyCopyableAny::deref_move_2(&raw mut corpus_value),
            );
        }
        Self::derived(this)
    }
}

impl DomainBaseI32TupleI32 {
    #[inline]
    pub unsafe fn destroy_i32(this: *mut Self) {
        function::destroy(&raw mut (*this).seed_provider);
        vector::<TupleI32I32U8Allocator, allocator<TupleI32I32U8Allocator>>::destroy_i32_tuple(&raw mut (*this).seeds);
    }
}

impl DomainBaseI32TupleU8 {
    #[inline]
    pub unsafe fn new_copy_i32(other: *const Self) -> Self {
        Self {
            seeds: vector::<TupleI32I32U8, allocator<TupleI32I32U8>>::new_copy_i32(&raw const (*other).seeds),
            seed_provider: function::new_copy(&raw const (*other).seed_provider),
            _of: PhantomData,
        }
    }

    #[inline]
    pub unsafe fn destroy_u8(this: *mut Self) {
        function::destroy(&raw mut (*this).seed_provider);
        vector::<TupleI32I32U8, allocator<TupleI32I32U8>>::destroy_i32_tuple(&raw mut (*this).seeds);
    }
}

impl DomainBase<AggregateOfImplI32InRangeImplSimd128, TupleSimd128ArraySimd128, TupleCopyableAnyTupleCopyableAny> {
    #[inline]
    pub unsafe fn destroy_fuzz_ext_mul_pairwise_tree(this: *mut Self) {
        function::destroy(&raw mut (*this).seed_provider);
        vector::<TupleCopyableAnyTupleCopyableAny, allocator<TupleCopyableAnyTupleCopyableAny>>::destroy_copyable_any_tuple(&raw mut (*this).seeds);
    }

    #[inline]
    pub unsafe fn with_seeds_simd128_tuple(
        this: *mut Self,
        seeds: *const vector<TupleSimd128ArraySimd128, allocator<TupleSimd128ArraySimd128>>,
    ) -> *mut AggregateOfImplI32InRangeImplSimd128 {
        vector::<TupleCopyableAnyTupleCopyableAny, allocator<TupleCopyableAnyTupleCopyableAny>>::reserve_copyable_any_tuple(&raw mut (*this).seeds, vector::size(&raw const (*this).seeds).wrapping_add(vector::size(seeds)));
        for seed in rt::each(vector::begin(seeds).__i, vector::end(seeds).__i) {
            let mut corpus_value = rt::room!(OptionalCopyableAnyTupleTuple);
            AggregateOfImplI32InRangeImplSimd128::from_value(&raw mut corpus_value, Self::derived(this), seed);
            let _corpus_value = rt::guard(&raw mut corpus_value);
            if !__optional_storage_base::<
                TupleCopyableAnyTupleCopyableAny,
                __optional_destruct_base<TupleCopyableAnyTupleCopyableAny>,
            >::has_value(&raw const corpus_value.base.base.base.base.base)
            {
                {
                    rt::temp!(t, Status);
                    invalid_argument_error(
                        t.p(),
                        string_view::of(c"Seed could not be converted to the internal corpus value"),
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            190,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/domain_base.h".as_ptr(),
                        ),
                    );
                    Self::report_bad_seed_and_exit(seed, t.live());
                }
            }
            let mut valid = rt::room!(Status);
            AggregateOfImplI32InRangeImplSimd128::validate_corpus_value(
                &raw mut valid,
                Self::derived(this),
                OptionalCopyableAnyTupleTuple::deref_mut_2(&raw mut corpus_value),
            );
            let _valid = rt::guard(&raw mut valid);
            if !Status::ok(&raw const valid) {
                Self::report_bad_seed_and_exit(seed, &raw const valid);
            }
            vector::<TupleCopyableAnyTupleCopyableAny, allocator<TupleCopyableAnyTupleCopyableAny>>::push_back_copyable_any_tuple(&raw mut (*this).seeds, OptionalCopyableAnyTupleTuple::deref_move_2(&raw mut corpus_value));
        }
        Self::derived(this)
    }
}

impl
    DomainBase<
        AggregateOfImplI32InRangeImplWasmOpcode,
        TupleWasmOpcodeBoolSimd128,
        TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
    >
{
    #[inline]
    pub unsafe fn destroy_simd128(this: *mut Self) {
        function::destroy(&raw mut (*this).seed_provider);
        vector::<
            TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
            allocator<TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny>,
        >::destroy_element_of_impl_corpus_type(&raw mut (*this).seeds);
    }

    #[inline]
    pub unsafe fn with_seeds_wasm_opcode(
        this: *mut Self,
        seeds: *const vector<TupleWasmOpcodeBoolSimd128, allocator<TupleWasmOpcodeBoolSimd128>>,
    ) -> *mut AggregateOfImplI32InRangeImplWasmOpcode {
        vector::<
            TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
            allocator<TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny>,
        >::reserve_element_of_impl_corpus_type(
            &raw mut (*this).seeds,
            vector::size(&raw const (*this).seeds).wrapping_add(vector::size(seeds)),
        );
        for seed in rt::each(vector::begin(seeds).__i, vector::end(seeds).__i) {
            let mut corpus_value = rt::room!(OptionalElementOfImplCorpusTypeTupleBool);
            AggregateOfImplI32InRangeImplWasmOpcode::from_value(&raw mut corpus_value, Self::derived(this), seed);
            let _corpus_value = rt::guard(&raw mut corpus_value);
            if !__optional_storage_base::<
                TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
                __optional_destruct_base<TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny>,
            >::has_value(&raw const corpus_value.base.base.base.base.base)
            {
                {
                    rt::temp!(t, Status);
                    invalid_argument_error(
                        t.p(),
                        string_view::of(c"Seed could not be converted to the internal corpus value"),
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            190,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/domain_base.h".as_ptr(),
                        ),
                    );
                    Self::report_bad_seed_and_exit(seed, t.live());
                }
            }
            let mut valid = rt::room!(Status);
            AggregateOfImplI32InRangeImplWasmOpcode::validate_corpus_value(
                &raw mut valid,
                Self::derived(this),
                OptionalElementOfImplCorpusTypeTupleBool::deref_mut_2(&raw mut corpus_value),
            );
            let _valid = rt::guard(&raw mut valid);
            if !Status::ok(&raw const valid) {
                Self::report_bad_seed_and_exit(seed, &raw const valid);
            }
            vector::<
                TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
                allocator<TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny>,
            >::push_back_element_of_impl_corpus_type(
                &raw mut (*this).seeds,
                OptionalElementOfImplCorpusTypeTupleBool::deref_move_2(&raw mut corpus_value),
            );
        }
        Self::derived(this)
    }
}

impl DomainBaseWasmOpcodeFloat32 {
    #[inline]
    pub unsafe fn new_copy_wasm_opcode_tuple(other: *const Self) -> Self {
        Self {
            seeds: VectorElementOfImplCorpusTypeTupleCopyableAny::new_copy_element_of_impl_corpus_type(
                &raw const (*other).seeds,
            ),
            seed_provider: function::new_copy(&raw const (*other).seed_provider),
            _of: PhantomData,
        }
    }

    #[inline]
    pub unsafe fn destroy_float32(this: *mut Self) {
        function::destroy(&raw mut (*this).seed_provider);
        VectorElementOfImplCorpusTypeTupleCopyableAny::destroy_element_of_impl_corpus_type(&raw mut (*this).seeds);
    }

    #[inline]
    pub unsafe fn with_seeds_wasm_opcode(
        this: *mut Self,
        seeds: *const VectorWasmOpcode,
    ) -> *mut AggregateOfImplFloat32 {
        VectorElementOfImplCorpusTypeTupleCopyableAny::reserve_element_of_impl_corpus_type(
            &raw mut (*this).seeds,
            VectorElementOfImplCorpusTypeTupleCopyableAny::size(&raw const (*this).seeds)
                .wrapping_add(VectorWasmOpcode::size(seeds)),
        );
        for seed in rt::each(VectorWasmOpcode::begin(seeds).__i, VectorWasmOpcode::end(seeds).__i) {
            let mut corpus_value = rt::room!(OptionalElementOfImplCorpusTypeTupleCopyableAny);
            AggregateOfImplFloat32::from_value_wasm_opcode(&raw mut corpus_value, Self::derived(this), seed);
            let _corpus_value = rt::guard(&raw mut corpus_value);
            if !OptionalStorageBaseElementOfImplCorpusTypeTupleCopyableAnyCopyableAny::has_value(
                &raw const corpus_value.base.base.base.base.base,
            ) {
                {
                    rt::temp!(t, Status);
                    invalid_argument_error(
                        t.p(),
                        string_view::of(c"Seed could not be converted to the internal corpus value"),
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            190,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/domain_base.h".as_ptr(),
                        ),
                    );
                    Self::report_bad_seed_and_exit(seed, t.live());
                }
            }
            let mut valid = rt::room!(Status);
            AggregateOfImplFloat32::validate_corpus_value(
                &raw mut valid,
                Self::derived(this),
                OptionalElementOfImplCorpusTypeTupleCopyableAny::deref_mut(&raw mut corpus_value),
            );
            let _valid = rt::guard(&raw mut valid);
            if !Status::ok(&raw const valid) {
                Self::report_bad_seed_and_exit(seed, &raw const valid);
            }
            VectorElementOfImplCorpusTypeTupleCopyableAny::push_back_element_of_impl_corpus_type(
                &raw mut (*this).seeds,
                OptionalElementOfImplCorpusTypeTupleCopyableAny::deref_move(&raw mut corpus_value),
            );
        }
        Self::derived(this)
    }
}

impl DomainBaseWasmOpcodeWasmOpcode {
    #[inline]
    pub unsafe fn destroy_wasm_opcode(this: *mut Self) {
        function::destroy(&raw mut (*this).seed_provider);
        VectorElementOfImplCorpusTypeTupleCopyableAny_2::destroy_element_of_impl_corpus_type(&raw mut (*this).seeds);
    }

    #[inline]
    pub unsafe fn with_seeds_wasm_opcode(
        this: *mut Self,
        seeds: *const vector<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp, allocator<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>>,
    ) -> *mut AggregateOfImplSimd128DomainFuzzBinopOp {
        VectorElementOfImplCorpusTypeTupleCopyableAny_2::reserve_element_of_impl_corpus_type(
            &raw mut (*this).seeds,
            VectorElementOfImplCorpusTypeTupleCopyableAny_2::size(&raw const (*this).seeds)
                .wrapping_add(vector::size(seeds)),
        );
        for seed in rt::each(vector::begin(seeds).__i, vector::end(seeds).__i) {
            let mut corpus_value = rt::room!(OptionalElementOfImplCorpusTypeTupleCopyableAny_3);
            AggregateOfImplSimd128DomainFuzzBinopOp::from_value(&raw mut corpus_value, Self::derived(this), seed);
            let _corpus_value = rt::guard(&raw mut corpus_value);
            if !OptionalStorageBaseElementOfImplCorpusTypeTupleCopyableAnyElementOfImplCorpusType::has_value(
                &raw const corpus_value.base.base.base.base.base,
            ) {
                {
                    rt::temp!(t, Status);
                    invalid_argument_error(
                        t.p(),
                        string_view::of(c"Seed could not be converted to the internal corpus value"),
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            190,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/domain_base.h".as_ptr(),
                        ),
                    );
                    Self::report_bad_seed_and_exit(seed, t.live());
                }
            }
            let mut valid = rt::room!(Status);
            AggregateOfImplSimd128DomainFuzzBinopOp::validate_corpus_value(
                &raw mut valid,
                Self::derived(this),
                OptionalElementOfImplCorpusTypeTupleCopyableAny_3::deref_mut(&raw mut corpus_value),
            );
            let _valid = rt::guard(&raw mut valid);
            if !Status::ok(&raw const valid) {
                Self::report_bad_seed_and_exit(seed, &raw const valid);
            }
            VectorElementOfImplCorpusTypeTupleCopyableAny_2::push_back_element_of_impl_corpus_type(
                &raw mut (*this).seeds,
                OptionalElementOfImplCorpusTypeTupleCopyableAny_3::deref_move(&raw mut corpus_value),
            );
        }
        Self::derived(this)
    }
}

impl DomainBase<AggregateOfImplDriverActionSpec, ModuleGraphSpec, TupleU8ListTupleU8> {
    #[inline]
    pub unsafe fn destroy_element_of_impl_corpus_type_list(this: *mut Self) {
        function::destroy(&raw mut (*this).seed_provider);
        vector::<TupleU8ListTupleU8, allocator<TupleU8ListTupleU8>>::destroy_u8_tuple(&raw mut (*this).seeds);
    }

    #[inline]
    pub unsafe fn with_seeds_module_graph_spec(
        this: *mut Self,
        seeds: *const vector<ModuleGraphSpec, allocator<ModuleGraphSpec>>,
    ) -> *mut AggregateOfImplDriverActionSpec {
        vector::<TupleU8ListTupleU8, allocator<TupleU8ListTupleU8>>::reserve_u8(
            &raw mut (*this).seeds,
            vector::size(&raw const (*this).seeds).wrapping_add(vector::size(seeds)),
        );
        for seed in rt::each(vector::begin(seeds).__i, vector::end(seeds).__i) {
            let mut corpus_value = rt::room!(OptionalU8TupleList);
            AggregateOfImplDriverActionSpec::from_value(&raw mut corpus_value, Self::derived(this), seed);
            let _corpus_value = rt::guard(&raw mut corpus_value);
            if !__optional_storage_base::<TupleU8ListTupleU8, __optional_destruct_base<TupleU8ListTupleU8>>::has_value(
                &raw const corpus_value.base.base.base.base.base,
            ) {
                {
                    rt::temp!(t, Status);
                    invalid_argument_error(
                        t.p(),
                        string_view::of(c"Seed could not be converted to the internal corpus value"),
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            190,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/domain_base.h".as_ptr(),
                        ),
                    );
                    Self::report_bad_seed_and_exit_4(seed, t.live());
                }
            }
            let mut valid = rt::room!(Status);
            AggregateOfImplDriverActionSpec::validate_corpus_value(
                &raw mut valid,
                Self::derived(this),
                OptionalU8TupleList::deref_mut_2(&raw mut corpus_value),
            );
            let _valid = rt::guard(&raw mut valid);
            if !Status::ok(&raw const valid) {
                Self::report_bad_seed_and_exit_4(seed, &raw const valid);
            }
            vector::<TupleU8ListTupleU8, allocator<TupleU8ListTupleU8>>::push_back_u8(
                &raw mut (*this).seeds,
                OptionalU8TupleList::deref_move_2(&raw mut corpus_value),
            );
        }
        Self::derived(this)
    }

    /// `Derived::Init()` can use this to sample seeds for this domain.
    #[inline]
    pub unsafe fn maybe_get_random_seed_module_graph_spec(
        ret: *mut OptionalU8TupleList,
        this: *mut Self,
        mut prng: BitGenRef,
    ) {
        if !eq(&raw const (*this).seed_provider, ptr::null_mut()) {
            {
                rt::temp!(t, vector<ModuleGraphSpec, allocator<ModuleGraphSpec>>);
                invoke_fn(t.p(), &raw mut (*this).seed_provider);
                Self::with_seeds_module_graph_spec(this, t.live());
            }
            function::assign_mutrtcvoid(&raw mut (*this).seed_provider, ptr::null_mut());
        }
        if vector::empty(&raw const (*this).seeds) || !bernoulli(&raw mut prng, PROBABILITY_TO_RETURN_SEED) {
            *ret = OptionalU8TupleList::from_nullopt_t(NULLOPT);
            return;
        }
        OptionalU8TupleList::construct_from_value_ref(
            ret,
            vector::index_mut(
                &raw mut (*this).seeds,
                uniform_bit_gen_ref_u32(&raw mut prng, 0, vector::size(&raw const (*this).seeds)),
            ),
        );
    }
}

impl DomainBaseStructType {
    #[inline]
    pub unsafe fn destroy_element_of_impl_corpus_type_variant(this: *mut Self) {
        function::destroy(&raw mut (*this).seed_provider);
        VectorTupleVariant::destroy_tuple_variant(&raw mut (*this).seeds);
    }

    #[inline]
    pub unsafe fn with_seeds_struct_type(
        this: *mut Self,
        seeds: *const vector<StructType, allocator<StructType>>,
    ) -> *mut AggregateOfImplFieldType {
        VectorTupleVariant::reserve_variant_variant(
            &raw mut (*this).seeds,
            VectorTupleVariant::size(&raw const (*this).seeds).wrapping_add(vector::size(seeds)),
        );
        for seed in rt::each(vector::begin(seeds).__i, vector::end(seeds).__i) {
            let mut corpus_value = rt::room!(OptionalTupleVariantVariant);
            AggregateOfImplFieldType::from_value(&raw mut corpus_value, Self::derived(this), seed);
            let _corpus_value = rt::guard(&raw mut corpus_value);
            if !OptionalStorageBaseTupleVariant::has_value(&raw const corpus_value.base.base.base.base.base) {
                {
                    rt::temp!(t, Status);
                    invalid_argument_error(
                        t.p(),
                        string_view::of(c"Seed could not be converted to the internal corpus value"),
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            190,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/domain_base.h".as_ptr(),
                        ),
                    );
                    Self::report_bad_seed_and_exit(seed, t.live());
                }
            }
            let mut valid = rt::room!(Status);
            AggregateOfImplFieldType::validate_corpus_value::<
                vector<FieldType, allocator<FieldType>>,
                AggregateOfImplConstructorOfClosure,
                list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>,
                bool,
                optional<bool>,
                (),
            >(
                &raw mut valid, Self::derived(this), OptionalTupleVariantVariant::deref_mut(&raw mut corpus_value)
            );
            let _valid = rt::guard(&raw mut valid);
            if !Status::ok(&raw const valid) {
                Self::report_bad_seed_and_exit(seed, &raw const valid);
            }
            VectorTupleVariant::push_back_tuple_variant(
                &raw mut (*this).seeds,
                OptionalTupleVariantVariant::deref_move(&raw mut corpus_value),
            );
        }
        Self::derived(this)
    }

    #[inline]
    pub unsafe fn maybe_get_random_seed_struct_type(
        ret: *mut OptionalTupleVariantVariant,
        this: *mut Self,
        mut prng: BitGenRef,
    ) {
        if !eq(&raw const (*this).seed_provider, ptr::null_mut()) {
            {
                rt::temp!(t, vector<StructType, allocator<StructType>>);
                invoke_fn(t.p(), &raw mut (*this).seed_provider);
                Self::with_seeds_struct_type(this, t.live());
            }
            function::assign_mutrtcvoid(&raw mut (*this).seed_provider, ptr::null_mut());
        }
        if VectorTupleVariant::empty(&raw const (*this).seeds) || !bernoulli(&raw mut prng, PROBABILITY_TO_RETURN_SEED)
        {
            *ret = OptionalTupleVariantVariant::from_nullopt_t(NULLOPT);
            return;
        }
        OptionalTupleVariantVariant::construct_from_value_ref(
            ret,
            VectorTupleVariant::index_mut(
                &raw mut (*this).seeds,
                uniform_bit_gen_ref_u32(&raw mut prng, 0, VectorTupleVariant::size(&raw const (*this).seeds)),
            ),
        );
    }
}

impl DomainBaseBoolArbitraryImpl {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        VectorBool::construct_copy(&raw mut (*this).seeds, &raw const (*other).seeds);
        (*this).seed_provider = function::new_copy(&raw const (*other).seed_provider);
    }

    #[inline]
    pub unsafe fn with_seeds(this: *mut Self, seeds: *const VectorBool) -> *mut ArbitraryImplBool {
        VectorBool::reserve(
            &raw mut (*this).seeds,
            VectorBool::size(&raw const (*this).seeds).wrapping_add(VectorBool::size(seeds)),
        );
        let mut begin = VectorBool::begin(seeds);
        let end = VectorBool::end(seeds);
        while !bit_reference::eq(begin, end) {
            {
                let seed = begin.deref();
                let mut corpus_value = Self::from_value(Self::derived(this) as *const Self, seed);
                if !corpus_value.base.base.base.base.base.has_value() {
                    {
                        rt::temp!(t, Status);
                        invalid_argument_error(
                            t.p(),
                            string_view::of(c"Seed could not be converted to the internal corpus value"),
                            SourceLocation::current(
                                rt::zeroed!(PrivateTag),
                                190,
                                c"../../third_party/fuzztest/src/fuzztest/internal/domains/domain_base.h".as_ptr(),
                            ),
                        );
                        Self::report_bad_seed_and_exit_6(&raw const seed, t.live());
                    }
                }
                let mut valid = rt::room!(Status);
                ArbitraryImplBool::validate_corpus_value(
                    &raw mut valid,
                    Self::derived(this),
                    optional::deref_mut(&raw mut corpus_value),
                );
                let _valid = rt::guard(&raw mut valid);
                if !Status::ok(&raw const valid) {
                    Self::report_bad_seed_and_exit_6(&raw const seed, &raw const valid);
                }
                VectorBool::push_back(&raw mut (*this).seeds, optional::deref_move(&raw mut corpus_value));
            }
            <__bit_iterator<VectorBool, true>>::inc(&raw mut begin);
        }
        Self::derived(this)
    }

    #[inline]
    pub unsafe fn maybe_get_random_seed(this: *mut Self, mut prng: BitGenRef) -> optional<bool> {
        if !eq(&raw const (*this).seed_provider, ptr::null_mut()) {
            {
                rt::temp!(t, VectorBool);
                invoke_fn(t.p(), &raw mut (*this).seed_provider);
                Self::with_seeds(this, t.live());
            }
            function::assign_mutrtcvoid(&raw mut (*this).seed_provider, ptr::null_mut());
        }
        if VectorBool::empty(&raw const (*this).seeds) || !bernoulli(&raw mut prng, PROBABILITY_TO_RETURN_SEED) {
            return optional::<bool>::from_nullopt_t_bool(NULLOPT);
        }
        optional::<bool>::from_value_bool_vector(VectorBool::index_mut(
            &raw mut (*this).seeds,
            uniform_bit_gen_ref_u32(&raw mut prng, 0, VectorBool::size(&raw const (*this).seeds)),
        ))
    }
}

impl DomainBase<ElementOfImplGenericKind, GenericKind, ElementOfImplCorpusType> {
    #[inline]
    pub unsafe fn new_copy_generic_kind(other: *const Self) -> Self {
        Self {
            seeds: vector::new_copy(&raw const (*other).seeds),
            seed_provider: <function<*mut vector<u32, allocator<u32>>>>::new_copy_fn(&raw const (*other).seed_provider),
            _of: PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_move_generic_kind(other: *mut Self) -> Self {
        Self {
            seeds: vector::new_move(&raw mut (*other).seeds),
            seed_provider: <function<*mut vector<u32, allocator<u32>>>>::new_move_fn(&raw mut (*other).seed_provider),
            _of: PhantomData,
        }
    }

    #[inline]
    pub unsafe fn destroy_generic_kind(this: *mut Self) {
        <function<*mut vector<u32, allocator<u32>>>>::destroy_fn(&raw mut (*this).seed_provider);
        vector::destroy(&raw mut (*this).seeds);
    }

    #[inline]
    pub unsafe fn new_generic_kind() -> Self {
        let this = Self {
            seeds: vector::new(),
            seed_provider: <function<*mut vector<u32, allocator<u32>>>>::new_fn(),
            _of: PhantomData,
        };
        // Check that the interface of `Derived` matches the requirements for a
        // domain implementation. We check these inside the constructor of
        // `DomainBase`, where `Derived` is already fully defined. If we try to
        // check them at class scope we would see an incomplete `Derived` class and
        // the checks would not work.
        // Check that `Derived` type-checks against the type-erased `Domain<T>`
        // interface by forcing the `DomainModel` template specialization.
        let domain: *mut ElementOfImplGenericKind = ptr::null_mut();
        if !domain.is_null() {
            &mut rt::scoped(DomainModelGenericKindElementOfImpl::new(domain)).0
                as *mut DomainModelGenericKindElementOfImpl;
        }
        this
    }

    #[inline]
    pub unsafe fn maybe_get_random_seed_generic_kind(this: *mut Self, mut prng: BitGenRef) -> optional<usize> {
        if !eq(&raw const (*this).seed_provider, ptr::null_mut()) {
            {
                rt::temp!(t, vector<u32, allocator<u32>>);
                invoke_fn(t.p(), &raw mut (*this).seed_provider);
                Self::with_seeds_3(this, t.live());
            }
            <function<*mut vector<u32, allocator<u32>>>>::assign_mutrtcvoid_fn(
                &raw mut (*this).seed_provider,
                ptr::null_mut(),
            );
        }
        if vector::empty(&raw const (*this).seeds) || !bernoulli(&raw mut prng, PROBABILITY_TO_RETURN_SEED) {
            return optional::<usize>::from_nullopt_t_nullopt_t(NULLOPT);
        }
        optional::from_value_ref(*vector::index_mut(
            &raw mut (*this).seeds,
            uniform_bit_gen_ref_u32(&raw mut prng, 0, vector::size(&raw const (*this).seeds)),
        ))
    }

    #[inline]
    pub unsafe fn report_bad_seed_and_exit_generic_kind(seed: *const GenericKind, status: *const Status) {
        // This may run during fuzz test registration (i.e., global variable
        // initialization), so we can't use `get_stderr()`.
        {
            rt::temp!(t, string);
            fprintf_with_arg::<string, _>(
                *stderr.p(),
                &FormatSpecTemplate::<524292>::new(c"[!] Invalid seed value (%s):\n\n{".as_ptr()),
                {
                    Status::to_string(t.p(), status, status_to_string_mode::DEFAULT);
                    t.live()
                },
            );
        }
        IntegralPrinter::print_user_value_generic_kind(
            &autodetect_type_printer(),
            *seed,
            FormatRawSink::new::<ostream>(cerr.p()),
            PrintMode::HumanReadable,
        );
        fprintf_io_file(*stderr.p(), &FormatSpecTemplate0::new(c"}\n".as_ptr()));
        exit(1)
    }
}

impl DomainBase<ElementOfImplWasmOpcode, WasmOpcode, ElementOfImplCorpusType> {
    #[inline]
    pub unsafe fn new_copy_wasm_opcode_element_of_impl(other: *const Self) -> Self {
        Self {
            seeds: vector::new_copy(&raw const (*other).seeds),
            seed_provider: <function<*mut vector<u32, allocator<u32>>>>::new_copy_fn_2(
                &raw const (*other).seed_provider,
            ),
            _of: PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_move_wasm_opcode(other: *mut Self) -> Self {
        Self {
            seeds: vector::new_move(&raw mut (*other).seeds),
            seed_provider: <function<*mut vector<u32, allocator<u32>>>>::new_move_fn_2(&raw mut (*other).seed_provider),
            _of: PhantomData,
        }
    }

    #[inline]
    pub unsafe fn destroy_wasm_opcode(this: *mut Self) {
        <function<*mut vector<u32, allocator<u32>>>>::destroy_fn_2(&raw mut (*this).seed_provider);
        vector::destroy(&raw mut (*this).seeds);
    }

    #[inline]
    pub unsafe fn new_wasm_opcode() -> Self {
        let this = Self {
            seeds: vector::new(),
            seed_provider: <function<*mut vector<u32, allocator<u32>>>>::new_fn_2(),
            _of: PhantomData,
        };
        // Check that the interface of `Derived` matches the requirements for a
        // domain implementation. We check these inside the constructor of
        // `DomainBase`, where `Derived` is already fully defined. If we try to
        // check them at class scope we would see an incomplete `Derived` class and
        // the checks would not work.
        // Check that `Derived` type-checks against the type-erased `Domain<T>`
        // interface by forcing the `DomainModel` template specialization.
        let domain: *mut ElementOfImplWasmOpcode = ptr::null_mut();
        if !domain.is_null() {
            &mut rt::scoped(DomainModelWasmOpcodeElementOfImpl::new(domain)).0
                as *mut DomainModelWasmOpcodeElementOfImpl;
        }
        this
    }

    #[inline]
    pub unsafe fn maybe_get_random_seed_wasm_opcode_element_of_impl(
        this: *mut Self,
        mut prng: BitGenRef,
    ) -> optional<usize> {
        if !eq(&raw const (*this).seed_provider, ptr::null_mut()) {
            {
                rt::temp!(t, vector<u32, allocator<u32>>);
                invoke_fn(t.p(), &raw mut (*this).seed_provider);
                Self::with_seeds_3(this, t.live());
            }
            <function<*mut vector<u32, allocator<u32>>>>::assign_mutrtcvoid_fn_2(
                &raw mut (*this).seed_provider,
                ptr::null_mut(),
            );
        }
        if vector::empty(&raw const (*this).seeds) || !bernoulli(&raw mut prng, PROBABILITY_TO_RETURN_SEED) {
            return optional::<usize>::from_nullopt_t_nullopt_t(NULLOPT);
        }
        optional::from_value_ref(*vector::index_mut(
            &raw mut (*this).seeds,
            uniform_bit_gen_ref_u32(&raw mut prng, 0, vector::size(&raw const (*this).seeds)),
        ))
    }

    #[inline]
    pub unsafe fn report_bad_seed_and_exit_wasm_opcode(seed: *const WasmOpcode, status: *const Status) {
        // This may run during fuzz test registration (i.e., global variable
        // initialization), so we can't use `get_stderr()`.
        {
            rt::temp!(t, string);
            fprintf_with_arg::<string, _>(
                *stderr.p(),
                &FormatSpecTemplate::<524292>::new(c"[!] Invalid seed value (%s):\n\n{".as_ptr()),
                {
                    Status::to_string(t.p(), status, status_to_string_mode::DEFAULT);
                    t.live()
                },
            );
        }
        IntegralPrinter::print_user_value_wasm_opcode(
            &autodetect_type_printer(),
            *seed,
            FormatRawSink::new::<ostream>(cerr.p()),
            PrintMode::HumanReadable,
        );
        fprintf_io_file(*stderr.p(), &FormatSpecTemplate0::new(c"}\n".as_ptr()));
        exit(1)
    }
}

impl DomainBase<MapImplBoolArbitraryImpl, SubType, TupleElementOfImplCorpusTypeVariantList> {
    #[inline]
    pub unsafe fn destroy_function_type(this: *mut Self) {
        function::destroy(&raw mut (*this).seed_provider);
        vector::<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>::destroy_tuple_list(&raw mut (*this).seeds);
    }

    #[inline]
    pub unsafe fn with_seeds_constructor_of_closure(
        this: *mut Self,
        seeds: *const vector<SubType, allocator<SubType>>,
    ) -> *mut MapImplBoolArbitraryImpl {
        vector::<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>::reserve_variant_list(&raw mut (*this).seeds, vector::size(&raw const (*this).seeds).wrapping_add(vector::size(seeds)));
        for seed in rt::each(vector::begin(seeds).__i, vector::end(seeds).__i) {
            rt::object!(
                OptionalTupleVariantList_2,
                corpus_value = MapImplBoolArbitraryImpl::from_value_constructor_of_closure(Self::derived(this), seed)
            );
            if !__optional_storage_base::<
                TupleElementOfImplCorpusTypeVariantList,
                __optional_destruct_base<TupleElementOfImplCorpusTypeVariantList>,
            >::has_value(
                corpus_value
                    as *const __optional_storage_base<
                        TupleElementOfImplCorpusTypeVariantList,
                        __optional_destruct_base<TupleElementOfImplCorpusTypeVariantList>,
                    >,
            ) {
                {
                    rt::temp!(t, Status);
                    invalid_argument_error(
                        t.p(),
                        string_view::of(c"Seed could not be converted to the internal corpus value"),
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            190,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/domain_base.h".as_ptr(),
                        ),
                    );
                    Self::report_bad_seed_and_exit_2(seed, t.live());
                }
            }
            let mut valid = rt::room!(Status);
            MapImplBoolArbitraryImpl::validate_corpus_value(
                &raw mut valid,
                Self::derived(this),
                OptionalTupleVariantList_2::deref_mut_2(corpus_value),
            );
            let _valid = rt::guard(&raw mut valid);
            if !Status::ok(&raw const valid) {
                Self::report_bad_seed_and_exit_2(seed, &raw const valid);
            }
            vector::<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>::push_back_tuple_list(&raw mut (*this).seeds, OptionalTupleVariantList_2::deref_move_2(corpus_value));
        }
        Self::derived(this)
    }

    #[inline]
    pub unsafe fn maybe_get_random_seed_constructor_of_closure(
        ret: *mut OptionalTupleVariantList_2,
        this: *mut Self,
        mut prng: BitGenRef,
    ) {
        if !eq(&raw const (*this).seed_provider, ptr::null_mut()) {
            {
                rt::temp!(t, vector<SubType, allocator<SubType>>);
                invoke_fn(t.p(), &raw mut (*this).seed_provider);
                Self::with_seeds_constructor_of_closure(this, t.live());
            }
            function::assign_mutrtcvoid(&raw mut (*this).seed_provider, ptr::null_mut());
        }
        if vector::empty(&raw const (*this).seeds) || !bernoulli(&raw mut prng, PROBABILITY_TO_RETURN_SEED) {
            *ret = OptionalTupleVariantList_2::from_nullopt_t(NULLOPT);
            return;
        }
        OptionalTupleVariantList_2::construct_from_value_ref(
            ret,
            vector::index_mut(
                &raw mut (*this).seeds,
                uniform_bit_gen_ref_u32(&raw mut prng, 0, vector::size(&raw const (*this).seeds)),
            ),
        );
    }
}

impl DomainBaseI32SetAssociativeContainerOfImpl {
    pub const HAS_CUSTOM_CORPUS_TYPE: bool = true;
}

pub const HAS_CUSTOM_CORPUS_TYPE: bool = false;

impl DomainBaseFlag {
    #[inline]
    pub unsafe fn new_flag() -> Self {
        let this = Self {
            seeds: vector::new(),
            seed_provider: <function<*mut vector<i32, allocator<i32>>>>::new_fn(),
            _of: PhantomData,
        };
        // Check that the interface of `Derived` matches the requirements for a
        // domain implementation. We check these inside the constructor of
        // `DomainBase`, where `Derived` is already fully defined. If we try to
        // check them at class scope we would see an incomplete `Derived` class and
        // the checks would not work.
        // Check that `Derived` type-checks against the type-erased `Domain<T>`
        // interface by forcing the `DomainModel` template specialization.
        let domain: *mut BitFlagCombinationOfImpl = ptr::null_mut();
        if !domain.is_null() {
            &mut rt::scoped(DomainModel::<BitFlagCombinationOfImpl, Flag>::from_copy(domain)).0
                as *mut DomainModel<BitFlagCombinationOfImpl, Flag>;
        }
        this
    }

    #[inline]
    pub unsafe fn parse_corpus_flag(this: *const Self, obj: *const IRObject) -> optional<i32> {
        IRObject::to_corpus_flag(obj)
    }

    #[inline]
    pub unsafe fn with_seeds_flag(
        this: *mut Self,
        seeds: *const vector<i32, allocator<i32>>,
    ) -> *mut BitFlagCombinationOfImpl {
        vector::reserve(
            &raw mut (*this).seeds,
            vector::size(&raw const (*this).seeds).wrapping_add(vector::size(seeds)),
        );
        for seed in rt::each(vector::begin(seeds).__i, vector::end(seeds).__i) {
            let mut corpus_value = Self::from_value(Self::derived(this) as *const Self, *seed);
            if !corpus_value.base.base.base.base.base.has_value() {
                {
                    rt::temp!(t, Status);
                    invalid_argument_error(
                        t.p(),
                        string_view::of(c"Seed could not be converted to the internal corpus value"),
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            190,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/domain_base.h".as_ptr(),
                        ),
                    );
                    Self::report_bad_seed_and_exit_flag(seed, t.live());
                }
            }
            let mut valid = rt::room!(Status);
            BitFlagCombinationOfImpl::validate_corpus_value(
                &raw mut valid,
                Self::derived(this),
                *optional::deref_mut(&raw mut corpus_value),
            );
            let _valid = rt::guard(&raw mut valid);
            if !Status::ok(&raw const valid) {
                Self::report_bad_seed_and_exit_flag(seed, &raw const valid);
            }
            vector::push_back(&raw mut (*this).seeds, *optional::deref_move(&raw mut corpus_value));
        }
        Self::derived(this)
    }

    #[inline]
    pub unsafe fn maybe_get_random_seed_flag(this: *mut Self, mut prng: BitGenRef) -> optional<i32> {
        if !eq(&raw const (*this).seed_provider, ptr::null_mut()) {
            {
                rt::temp!(t, vector<i32, allocator<i32>>);
                invoke_fn(t.p(), &raw mut (*this).seed_provider);
                Self::with_seeds_flag(this, t.live());
            }
            <function<*mut vector<i32, allocator<i32>>>>::assign_mutrtcvoid_fn(
                &raw mut (*this).seed_provider,
                ptr::null_mut(),
            );
        }
        if vector::empty(&raw const (*this).seeds) || !bernoulli(&raw mut prng, PROBABILITY_TO_RETURN_SEED) {
            return optional::<i32>::from_nullopt_t_nullopt_t(NULLOPT);
        }
        optional::from_value_ref(*vector::index_mut(
            &raw mut (*this).seeds,
            uniform_bit_gen_ref_u32(&raw mut prng, 0, vector::size(&raw const (*this).seeds)),
        ))
    }
}

impl DomainBaseFlagOneOfImpl {
    #[inline]
    pub unsafe fn new_flag_one_of_impl() -> Self {
        let this = Self {
            seeds: VectorFlagVariant::new(),
            seed_provider: <function<*mut vector<i32, allocator<i32>>>>::new_fn(),
            _of: PhantomData,
        };
        // Check that the interface of `Derived` matches the requirements for a
        // domain implementation. We check these inside the constructor of
        // `DomainBase`, where `Derived` is already fully defined. If we try to
        // check them at class scope we would see an incomplete `Derived` class and
        // the checks would not work.
        // Check that `Derived` type-checks against the type-erased `Domain<T>`
        // interface by forcing the `DomainModel` template specialization.
        let domain: *mut OneOfImplFlag = ptr::null_mut();
        if !domain.is_null() {
            {
                rt::temp!(t, DomainModel<OneOfImplFlag, Flag>);
                DomainModel::<OneOfImplFlag, Flag>::construct_from_copy(t.p(), domain);
                t.live();
            }
        }
        this
    }

    #[inline]
    pub unsafe fn with_seeds_flag_one_of_impl(
        this: *mut Self,
        seeds: *const vector<i32, allocator<i32>>,
    ) -> *mut OneOfImplFlag {
        VectorFlagVariant::reserve(
            &raw mut (*this).seeds,
            VectorFlagVariant::size(&raw const (*this).seeds).wrapping_add(vector::size(seeds)),
        );
        for seed in rt::each(vector::begin(seeds).__i, vector::end(seeds).__i) {
            let mut corpus_value = OneOfImplFlag::from_value(Self::derived(this), seed);
            if !corpus_value.base.base.base.base.base.has_value() {
                {
                    rt::temp!(t, Status);
                    invalid_argument_error(
                        t.p(),
                        string_view::of(c"Seed could not be converted to the internal corpus value"),
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            190,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/domain_base.h".as_ptr(),
                        ),
                    );
                    Self::report_bad_seed_and_exit_flag(seed, t.live());
                }
            }
            let mut valid = rt::room!(Status);
            OneOfImplFlag::validate_corpus_value(
                &raw mut valid,
                Self::derived(this),
                OptionalFlag::deref_mut(&raw mut corpus_value),
            );
            let _valid = rt::guard(&raw mut valid);
            if !Status::ok(&raw const valid) {
                Self::report_bad_seed_and_exit_flag(seed, &raw const valid);
            }
            VectorFlagVariant::push_back(&raw mut (*this).seeds, *OptionalFlag::deref_move(&raw mut corpus_value));
        }
        Self::derived(this)
    }

    #[inline]
    pub unsafe fn maybe_get_random_seed_flag_one_of_impl(this: *mut Self, mut prng: BitGenRef) -> OptionalFlag {
        if !eq(&raw const (*this).seed_provider, ptr::null_mut()) {
            {
                rt::temp!(t, vector<i32, allocator<i32>>);
                invoke_fn(t.p(), &raw mut (*this).seed_provider);
                Self::with_seeds_flag_one_of_impl(this, t.live());
            }
            <function<*mut vector<i32, allocator<i32>>>>::assign_mutrtcvoid_fn(
                &raw mut (*this).seed_provider,
                ptr::null_mut(),
            );
        }
        if VectorFlagVariant::empty(&raw const (*this).seeds) || !bernoulli(&raw mut prng, PROBABILITY_TO_RETURN_SEED) {
            return OptionalFlag::from_nullopt_t(NULLOPT);
        }
        OptionalFlag::from_value_ref(*VectorFlagVariant::index_mut(
            &raw mut (*this).seeds,
            uniform_bit_gen_ref_u32(&raw mut prng, 0, VectorFlagVariant::size(&raw const (*this).seeds)),
        ))
    }
}

impl DomainBase<ElementOfImpl<u32>, u32, ElementOfImplCorpusType> {
    /// Returns a random user value from the domain. In general, doesn't provide
    /// guarantees on the distribution of the returned values. Provides the same
    /// stability/reproducibility guarantees as `prng`.
    #[inline]
    pub unsafe fn get_random_value_u32(this: *mut Self, prng: BitGenRef) -> u32 {
        <ElementOfImpl<u32>>::get_value_u32(
            Self::derived(this),
            Self::get_random_corpus_value_u32(Self::derived(this) as *mut Self, prng),
        )
    }

    #[inline]
    pub unsafe fn with_seeds_u32_element_of_impl(
        this: *mut Self,
        seeds: *const vector<u32, allocator<u32>>,
    ) -> *mut ElementOfImpl<u32> {
        vector::reserve(
            &raw mut (*this).seeds,
            vector::size(&raw const (*this).seeds).wrapping_add(vector::<u32, allocator<u32>>::size_u32(seeds)),
        );
        for seed in rt::each(vector::begin(seeds).__i, vector::end(seeds).__i) {
            let mut corpus_value = ElementOfImpl::from_value_3(Self::derived(this), *seed);
            if !corpus_value.base.base.base.base.base.has_value() {
                {
                    rt::temp!(t, Status);
                    invalid_argument_error(
                        t.p(),
                        string_view::of(c"Seed could not be converted to the internal corpus value"),
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            190,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/domain_base.h".as_ptr(),
                        ),
                    );
                    Self::report_bad_seed_and_exit_3(seed, t.live());
                }
            }
            let mut valid = rt::room!(Status);
            <ElementOfImpl<u32>>::validate_corpus_value_u32(
                &raw mut valid,
                Self::derived(this),
                *optional::deref_mut(&raw mut corpus_value),
            );
            let _valid = rt::guard(&raw mut valid);
            if !Status::ok(&raw const valid) {
                Self::report_bad_seed_and_exit_3(seed, &raw const valid);
            }
            vector::push_back(&raw mut (*this).seeds, *optional::deref_move(&raw mut corpus_value));
        }
        Self::derived(this)
    }

    /// Default implementation of GetRandomCorpusValue() without guarantees on the
    /// distribution of the returned values. If possible, the derived domain should
    /// override this with a better implementation.
    #[inline]
    pub unsafe fn get_random_corpus_value_u32(this: *mut Self, mut prng: BitGenRef) -> ElementOfImplCorpusType {
        let mut corpus_val = <ElementOfImpl<u32>>::init_u32(Self::derived(this), prng);
        // Mutate a random number of times (including zero times). This eliminates
        // potential cyclicity issues (e.g., even number of mutations cancel out)
        // and allows returning an initial value with small but positive
        // probability.
        let max_mutations: i32 = 1000;
        let mut i = uniform_bit_gen_ref(&raw mut prng, 0, max_mutations);
        while i > 0 {
            <ElementOfImpl<u32>>::mutate_u32(
                Self::derived(this),
                &raw mut corpus_val,
                prng,
                &MutationMetadata { cmp_tables: ptr::null() },
                /* only_shrink= */ false,
            );
            i -= 1;
        }
        corpus_val
    }

    #[inline]
    pub unsafe fn maybe_get_random_seed_u32(this: *mut Self, mut prng: BitGenRef) -> optional<usize> {
        if !eq(&raw const (*this).seed_provider, ptr::null_mut()) {
            {
                rt::temp!(t, vector<u32, allocator<u32>>);
                invoke_fn(t.p(), &raw mut (*this).seed_provider);
                Self::with_seeds_u32_element_of_impl(this, t.live());
            }
            function::assign_mutrtcvoid(&raw mut (*this).seed_provider, ptr::null_mut());
        }
        if vector::empty(&raw const (*this).seeds) || !bernoulli(&raw mut prng, PROBABILITY_TO_RETURN_SEED) {
            return optional::<usize>::from_nullopt_t_nullopt_t(NULLOPT);
        }
        optional::from_value_ref(*vector::index_mut(
            &raw mut (*this).seeds,
            uniform_bit_gen_ref_u32(&raw mut prng, 0, vector::size(&raw const (*this).seeds)),
        ))
    }
}

impl
    DomainBase<
        AggregateOfImplWasmOpcodeElementOfImplWasmOpcode,
        TupleWasmOpcodeWasmOpcodeSimd128,
        TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
    >
{
    #[inline]
    pub unsafe fn with_seeds_wasm_opcode(
        this: *mut Self,
        seeds: *const vector<TupleWasmOpcodeWasmOpcodeSimd128, allocator<TupleWasmOpcodeWasmOpcodeSimd128>>,
    ) -> *mut AggregateOfImplWasmOpcodeElementOfImplWasmOpcode {
        vector::reserve_2(
            &raw mut (*this).seeds,
            vector::size(&raw const (*this).seeds).wrapping_add(vector::size(seeds)),
        );
        for seed in rt::each(vector::begin(seeds).__i, vector::end(seeds).__i) {
            let mut corpus_value = rt::room!(OptionalElementOfImplCorpusTypeTupleElementOfImplCorpusType);
            AggregateOfImplWasmOpcodeElementOfImplWasmOpcode::from_value(
                &raw mut corpus_value,
                Self::derived(this),
                seed,
            );
            let _corpus_value = rt::guard(&raw mut corpus_value);
            if !__optional_storage_base::<
                TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
                __optional_destruct_base<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny>,
            >::has_value(&raw const corpus_value.base.base.base.base.base)
            {
                {
                    rt::temp!(t, Status);
                    invalid_argument_error(
                        t.p(),
                        string_view::of(c"Seed could not be converted to the internal corpus value"),
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            190,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/domain_base.h".as_ptr(),
                        ),
                    );
                    Self::report_bad_seed_and_exit(seed, t.live());
                }
            }
            let mut valid = rt::room!(Status);
            AggregateOfImplWasmOpcodeElementOfImplWasmOpcode::validate_corpus_value(
                &raw mut valid,
                Self::derived(this),
                OptionalElementOfImplCorpusTypeTupleElementOfImplCorpusType::deref_mut_2(&raw mut corpus_value),
            );
            let _valid = rt::guard(&raw mut valid);
            if !Status::ok(&raw const valid) {
                Self::report_bad_seed_and_exit(seed, &raw const valid);
            }
            vector::push_back_move_5(
                &raw mut (*this).seeds,
                OptionalElementOfImplCorpusTypeTupleElementOfImplCorpusType::deref_move_2(&raw mut corpus_value),
            );
        }
        Self::derived(this)
    }
}

impl DomainBaseBoolElementOfImpl {
    #[inline]
    pub unsafe fn with_seeds(this: *mut Self, seeds: *const VectorBool) -> *mut ElementOfImpl<bool, VectorBool> {
        vector::reserve(
            &raw mut (*this).seeds,
            vector::size(&raw const (*this).seeds).wrapping_add(VectorBool::size(seeds)),
        );
        let mut begin = VectorBool::begin(seeds);
        let end = VectorBool::end(seeds);
        while !bit_reference::eq(begin, end) {
            {
                let seed = begin.deref();
                let mut corpus_value = ElementOfImpl::<bool, VectorBool>::from_value(Self::derived(this), seed);
                if !corpus_value.base.base.base.base.base.has_value() {
                    {
                        rt::temp!(t, Status);
                        invalid_argument_error(
                            t.p(),
                            string_view::of(c"Seed could not be converted to the internal corpus value"),
                            SourceLocation::current(
                                rt::zeroed!(PrivateTag),
                                190,
                                c"../../third_party/fuzztest/src/fuzztest/internal/domains/domain_base.h".as_ptr(),
                            ),
                        );
                        Self::report_bad_seed_and_exit_6(&raw const seed, t.live());
                    }
                }
                let mut valid = rt::room!(Status);
                ElementOfImpl::validate_corpus_value(
                    &raw mut valid,
                    Self::derived(this),
                    *optional::deref_mut(&raw mut corpus_value),
                );
                let _valid = rt::guard(&raw mut valid);
                if !Status::ok(&raw const valid) {
                    Self::report_bad_seed_and_exit_6(&raw const seed, &raw const valid);
                }
                vector::push_back(&raw mut (*this).seeds, *optional::deref_move(&raw mut corpus_value));
            }
            <__bit_iterator<VectorBool, true>>::inc(&raw mut begin);
        }
        Self::derived(this)
    }
}

impl DomainBaseInRegexpImpl {
    #[inline]
    pub unsafe fn with_seeds_in_regexp_impl(
        this: *mut Self,
        seeds: *const vector<string, allocator<string>>,
    ) -> *mut InRegexpImpl {
        VectorRegexpDFAEdge::reserve(
            &raw mut (*this).seeds,
            VectorRegexpDFAEdge::size(&raw const (*this).seeds)
                .wrapping_add(vector::<string, allocator<string>>::size_string(seeds)),
        );
        for seed in rt::each(vector::begin(seeds).__i, vector::end(seeds).__i) {
            rt::object!(OptionalRegexpDFAEdge, corpus_value = InRegexpImpl::from_value(Self::derived(this), seed));
            if !OptionalStorageBaseRegexpDFAEdge::has_value(&raw const (*corpus_value).base.base.base.base.base) {
                {
                    rt::temp!(t, Status);
                    invalid_argument_error(
                        t.p(),
                        string_view::of(c"Seed could not be converted to the internal corpus value"),
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            190,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/domain_base.h".as_ptr(),
                        ),
                    );
                    Self::report_bad_seed_and_exit_5(seed, t.live());
                }
            }
            rt::object!(
                Status,
                valid = InRegexpImpl::validate_corpus_value(
                    Self::derived(this),
                    OptionalRegexpDFAEdge::deref_mut(corpus_value)
                )
            );
            if !Status::ok(valid) {
                Self::report_bad_seed_and_exit_5(seed, valid);
            }
            VectorRegexpDFAEdge::push_back_move(
                &raw mut (*this).seeds,
                OptionalRegexpDFAEdge::deref_move(corpus_value),
            );
        }
        Self::derived(this)
    }
}

impl DomainBaseArbitraryBinopStructureClosure {
    #[inline]
    pub unsafe fn with_seeds(this: *mut Self, seeds: *const VectorBool) -> *mut MapImplI32 {
        vector::reserve(
            &raw mut (*this).seeds,
            vector::size(&raw const (*this).seeds).wrapping_add(VectorBool::size(seeds)),
        );
        let mut begin = VectorBool::begin(seeds);
        let end = VectorBool::end(seeds);
        while !bit_reference::eq(begin, end) {
            {
                let seed = begin.deref();
                let mut corpus_value = MapImplI32::from_value(Self::derived(this), &raw const seed);
                if !corpus_value.base.base.base.base.base.has_value() {
                    {
                        rt::temp!(t, Status);
                        invalid_argument_error(
                            t.p(),
                            string_view::of(c"Seed could not be converted to the internal corpus value"),
                            SourceLocation::current(
                                rt::zeroed!(PrivateTag),
                                190,
                                c"../../third_party/fuzztest/src/fuzztest/internal/domains/domain_base.h".as_ptr(),
                            ),
                        );
                        Self::report_bad_seed_and_exit_6(&raw const seed, t.live());
                    }
                }
                let mut valid = rt::room!(Status);
                MapImplI32::validate_corpus_value(
                    &raw mut valid,
                    Self::derived(this),
                    OptionalI32Tuple::deref_mut(&raw mut corpus_value),
                );
                let _valid = rt::guard(&raw mut valid);
                if !Status::ok(&raw const valid) {
                    Self::report_bad_seed_and_exit_6(&raw const seed, &raw const valid);
                }
                vector::push_back(&raw mut (*this).seeds, *OptionalI32Tuple::deref_move_2(&raw mut corpus_value));
            }
            <__bit_iterator<VectorBool, true>>::inc(&raw mut begin);
        }
        Self::derived(this)
    }
}

impl DomainBase<MapImplValue, string, TupleCopyableAny> {
    #[inline]
    pub unsafe fn with_seeds_fn(this: *mut Self, seeds: *const vector<string, allocator<string>>) -> *mut MapImplValue {
        vector::reserve_2(
            &raw mut (*this).seeds,
            vector::size(&raw const (*this).seeds)
                .wrapping_add(vector::<string, allocator<string>>::size_string(seeds)),
        );
        for seed in rt::each(vector::begin(seeds).__i, vector::end(seeds).__i) {
            let mut corpus_value = rt::room!(OptionalCopyableAnyTuple);
            MapImplValue::from_value_2(&raw mut corpus_value, Self::derived(this), seed);
            let _corpus_value = rt::guard(&raw mut corpus_value);
            if !__optional_storage_base::<TupleCopyableAny, __optional_destruct_base<TupleCopyableAny>>::has_value(
                &raw const corpus_value.base.base.base.base.base,
            ) {
                {
                    rt::temp!(t, Status);
                    invalid_argument_error(
                        t.p(),
                        string_view::of(c"Seed could not be converted to the internal corpus value"),
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            190,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/domain_base.h".as_ptr(),
                        ),
                    );
                    Self::report_bad_seed_and_exit_5(seed, t.live());
                }
            }
            let mut valid = rt::room!(Status);
            MapImplValue::validate_corpus_value(
                &raw mut valid,
                Self::derived(this),
                OptionalCopyableAnyTuple::deref_mut(&raw mut corpus_value),
            );
            let _valid = rt::guard(&raw mut valid);
            if !Status::ok(&raw const valid) {
                Self::report_bad_seed_and_exit_5(seed, &raw const valid);
            }
            vector::push_back_move_5(
                &raw mut (*this).seeds,
                OptionalCopyableAnyTuple::deref_move(&raw mut corpus_value),
            );
        }
        Self::derived(this)
    }
}

impl DomainBaseU32ElementOfImpl {
    #[inline]
    pub unsafe fn with_seeds_u32_one_of_impl(
        this: *mut Self,
        seeds: *const vector<u32, allocator<u32>>,
    ) -> *mut OneOfImplU32 {
        VectorElementOfImplCorpusTypeVariantU32::reserve(
            &raw mut (*this).seeds,
            VectorElementOfImplCorpusTypeVariantU32::size(&raw const (*this).seeds).wrapping_add(vector::<
                u32,
                allocator<u32>,
            >::size_u32(
                seeds
            )),
        );
        for seed in rt::each(vector::begin(seeds).__i, vector::end(seeds).__i) {
            let mut corpus_value = OneOfImplU32::from_value(Self::derived(this), seed);
            if !OptionalStorageBaseElementOfImplCorpusTypeVariantU32::has_value_2(
                &raw const corpus_value.base.base.base.base.base,
            ) {
                {
                    rt::temp!(t, Status);
                    invalid_argument_error(
                        t.p(),
                        string_view::of(c"Seed could not be converted to the internal corpus value"),
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            190,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/domain_base.h".as_ptr(),
                        ),
                    );
                    Self::report_bad_seed_and_exit_3(seed, t.live());
                }
            }
            let mut valid = rt::room!(Status);
            OneOfImplU32::validate_corpus_value(
                &raw mut valid,
                Self::derived(this),
                OptionalElementOfImplCorpusTypeVariantU32::deref_mut_2(&raw mut corpus_value),
            );
            let _valid = rt::guard(&raw mut valid);
            if !Status::ok(&raw const valid) {
                Self::report_bad_seed_and_exit_3(seed, &raw const valid);
            }
            VectorElementOfImplCorpusTypeVariantU32::push_back(
                &raw mut (*this).seeds,
                *OptionalElementOfImplCorpusTypeVariantU32::deref_move_2(&raw mut corpus_value),
            );
        }
        Self::derived(this)
    }

    #[inline]
    pub unsafe fn maybe_get_random_seed_u32_one_of_impl(
        this: *mut Self,
        mut prng: BitGenRef,
    ) -> OptionalElementOfImplCorpusTypeVariantU32 {
        if !eq(&raw const (*this).seed_provider, ptr::null_mut()) {
            {
                rt::temp!(t, vector<u32, allocator<u32>>);
                invoke_fn(t.p(), &raw mut (*this).seed_provider);
                Self::with_seeds_u32_one_of_impl(this, t.live());
            }
            function::assign_mutrtcvoid(&raw mut (*this).seed_provider, ptr::null_mut());
        }
        if VectorElementOfImplCorpusTypeVariantU32::empty(&raw const (*this).seeds)
            || !bernoulli(&raw mut prng, PROBABILITY_TO_RETURN_SEED)
        {
            return OptionalElementOfImplCorpusTypeVariantU32::from_nullopt_t(NULLOPT);
        }
        OptionalElementOfImplCorpusTypeVariantU32::from_value_ref(*VectorElementOfImplCorpusTypeVariantU32::index_mut(
            &raw mut (*this).seeds,
            uniform_bit_gen_ref_u32(
                &raw mut prng,
                0,
                VectorElementOfImplCorpusTypeVariantU32::size(&raw const (*this).seeds),
            ),
        ))
    }
}

impl DomainBaseArbitrarySimdClosure {
    #[inline]
    pub unsafe fn with_seeds_arbitrary_simd_closure(
        this: *mut Self,
        seeds: *const vector<Simd128, allocator<Simd128>>,
    ) -> *mut ReversibleMapImplArbitrarySimdClosure {
        VectorI32TupleArray::reserve(
            &raw mut (*this).seeds,
            VectorI32TupleArray::size(&raw const (*this).seeds).wrapping_add(vector::size(seeds)),
        );
        for seed in rt::each(vector::begin(seeds).__i, vector::end(seeds).__i) {
            let mut corpus_value = ReversibleMapImplArbitrarySimdClosure::from_value(Self::derived(this), *seed);
            if !OptionalStorageBaseI32TupleArray::has_value_2(&raw const corpus_value.base.base.base.base.base) {
                {
                    rt::temp!(t, Status);
                    invalid_argument_error(
                        t.p(),
                        string_view::of(c"Seed could not be converted to the internal corpus value"),
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            190,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/domain_base.h".as_ptr(),
                        ),
                    );
                    Self::report_bad_seed_and_exit_4(seed, t.live());
                }
            }
            let mut valid = rt::room!(Status);
            ReversibleMapImplArbitrarySimdClosure::validate_corpus_value(
                &raw mut valid,
                Self::derived(this),
                OptionalI32Array::deref_mut_2(&raw mut corpus_value),
            );
            let _valid = rt::guard(&raw mut valid);
            if !Status::ok(&raw const valid) {
                Self::report_bad_seed_and_exit_4(seed, &raw const valid);
            }
            VectorI32TupleArray::push_back(
                &raw mut (*this).seeds,
                *OptionalI32Array::deref_move(&raw mut corpus_value),
            );
        }
        Self::derived(this)
    }
}

impl DomainBaseSyntheticModuleKind {
    #[inline]
    pub unsafe fn with_seeds_synthetic_module_kind(
        this: *mut Self,
        seeds: *const VectorSyntheticModuleKind,
    ) -> *mut SequenceContainerOfImplSyntheticModuleKind {
        VectorElementOfImplCorpusTypeList::reserve_8(
            &raw mut (*this).seeds,
            VectorElementOfImplCorpusTypeList::size(&raw const (*this).seeds)
                .wrapping_add(VectorSyntheticModuleKind::size(seeds)),
        );
        for seed in rt::each(VectorSyntheticModuleKind::begin(seeds).__i, VectorSyntheticModuleKind::end(seeds).__i) {
            let mut corpus_value = rt::room!(OptionalElementOfImplCorpusTypeList);
            ContainerOfImplBaseSyntheticModuleKind::from_value_synthetic_module_kind(
                &raw mut corpus_value,
                Self::derived(this) as *const ContainerOfImplBaseSyntheticModuleKind,
                seed,
            );
            let _corpus_value = rt::guard(&raw mut corpus_value);
            if !OptionalStorageBaseElementOfImplCorpusTypeList::has_value(
                &raw const corpus_value.base.base.base.base.base,
            ) {
                {
                    rt::temp!(t, Status);
                    invalid_argument_error(
                        t.p(),
                        string_view::of(c"Seed could not be converted to the internal corpus value"),
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            190,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/domain_base.h".as_ptr(),
                        ),
                    );
                    Self::report_bad_seed_and_exit_2(seed, t.live());
                }
            }
            let mut valid = rt::room!(Status);
            ContainerOfImplBaseSyntheticModuleKind::validate_corpus_value_synthetic_module_kind(
                &raw mut valid,
                Self::derived(this) as *const ContainerOfImplBaseSyntheticModuleKind,
                OptionalElementOfImplCorpusTypeList::deref_mut(&raw mut corpus_value),
            );
            let _valid = rt::guard(&raw mut valid);
            if !Status::ok(&raw const valid) {
                Self::report_bad_seed_and_exit_2(seed, &raw const valid);
            }
            VectorElementOfImplCorpusTypeList::push_back_list(
                &raw mut (*this).seeds,
                OptionalElementOfImplCorpusTypeList::deref_move(&raw mut corpus_value),
            );
        }
        Self::derived(this)
    }

    #[inline]
    pub unsafe fn maybe_get_random_seed_synthetic_module_kind(
        ret: *mut OptionalElementOfImplCorpusTypeList,
        this: *mut Self,
        mut prng: BitGenRef,
    ) {
        if !eq(&raw const (*this).seed_provider, ptr::null_mut()) {
            {
                rt::temp!(t, VectorSyntheticModuleKind);
                invoke_fn(t.p(), &raw mut (*this).seed_provider);
                Self::with_seeds_synthetic_module_kind(this, t.live());
            }
            function::assign_mutrtcvoid(&raw mut (*this).seed_provider, ptr::null_mut());
        }
        if VectorElementOfImplCorpusTypeList::empty(&raw const (*this).seeds)
            || !bernoulli(&raw mut prng, PROBABILITY_TO_RETURN_SEED)
        {
            *ret = OptionalElementOfImplCorpusTypeList::from_nullopt_t(NULLOPT);
            return;
        }
        OptionalElementOfImplCorpusTypeList::construct_from_value_ref(
            ret,
            VectorElementOfImplCorpusTypeList::index_mut(
                &raw mut (*this).seeds,
                uniform_bit_gen_ref_u32(
                    &raw mut prng,
                    0,
                    VectorElementOfImplCorpusTypeList::size(&raw const (*this).seeds),
                ),
            ),
        );
    }
}

impl DomainBase<InGrammarImpl, string, ASTNode> {
    #[inline]
    pub unsafe fn with_seeds_pattern_node(
        this: *mut Self,
        seeds: *const vector<string, allocator<string>>,
    ) -> *mut InGrammarImpl {
        vector::reserve_3(
            &raw mut (*this).seeds,
            vector::size(&raw const (*this).seeds)
                .wrapping_add(vector::<string, allocator<string>>::size_string(seeds)),
        );
        for seed in rt::each(vector::begin(seeds).__i, vector::end(seeds).__i) {
            let mut corpus_value = rt::room!(OptionalASTNode);
            InGrammarImpl::from_value(&raw mut corpus_value, Self::derived(this), seed);
            let _corpus_value = rt::guard(&raw mut corpus_value);
            if !__optional_storage_base::<ASTNode, __optional_destruct_base<ASTNode>>::has_value(
                &raw const corpus_value.base.base.base.base.base,
            ) {
                {
                    rt::temp!(t, Status);
                    invalid_argument_error(
                        t.p(),
                        string_view::of(c"Seed could not be converted to the internal corpus value"),
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            190,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/domain_base.h".as_ptr(),
                        ),
                    );
                    Self::report_bad_seed_and_exit_5(seed, t.live());
                }
            }
            let mut valid = rt::room!(Status);
            InGrammarImpl::validate_corpus_value(
                &raw mut valid,
                Self::derived(this),
                OptionalASTNode::deref_mut(&raw mut corpus_value),
            );
            let _valid = rt::guard(&raw mut valid);
            if !Status::ok(&raw const valid) {
                Self::report_bad_seed_and_exit_5(seed, &raw const valid);
            }
            vector::push_back_move_2(&raw mut (*this).seeds, OptionalASTNode::deref_move(&raw mut corpus_value));
        }
        Self::derived(this)
    }
}

impl
    DomainBase<
        AggregateOfImplWasmOpcodeElementOfImplSimd128,
        TupleWasmOpcodeSimd128Simd128,
        TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2,
    >
{
    #[inline]
    pub unsafe fn maybe_get_random_seed_wasm_opcode_tuple(
        ret: *mut OptionalElementOfImplCorpusTypeTupleCopyableAnyTuple,
        this: *mut Self,
        mut prng: BitGenRef,
    ) {
        if !eq(&raw const (*this).seed_provider, ptr::null_mut()) {
            {
                rt::temp!(t, vector<TupleWasmOpcodeSimd128Simd128, allocator<TupleWasmOpcodeSimd128Simd128>>);
                invoke_fn(t.p(), &raw mut (*this).seed_provider);
                Self::with_seeds_5(this, t.live());
            }
            function::assign_mutrtcvoid(&raw mut (*this).seed_provider, ptr::null_mut());
        }
        if vector::empty(&raw const (*this).seeds) || !bernoulli(&raw mut prng, PROBABILITY_TO_RETURN_SEED) {
            OptionalElementOfImplCorpusTypeTupleCopyableAnyTuple::construct_from_nullopt_t(ret, NULLOPT);
            return;
        }
        OptionalElementOfImplCorpusTypeTupleCopyableAnyTuple::construct_from_value_ref(
            ret,
            vector::index_mut(
                &raw mut (*this).seeds,
                uniform_bit_gen_ref_u32(&raw mut prng, 0, vector::size(&raw const (*this).seeds)),
            ),
        );
    }
}

impl DomainBaseF64 {
    #[inline]
    pub unsafe fn maybe_get_random_seed_f64(this: *mut Self, mut prng: BitGenRef) -> optional<f64> {
        if !eq(&raw const (*this).seed_provider, ptr::null_mut()) {
            {
                rt::temp!(t, vector<f64, allocator<f64>>);
                invoke_fn(t.p(), &raw mut (*this).seed_provider);
                Self::with_seeds_2(this, t.live());
            }
            function::assign_mutrtcvoid(&raw mut (*this).seed_provider, ptr::null_mut());
        }
        if vector::empty(&raw const (*this).seeds) || !bernoulli(&raw mut prng, PROBABILITY_TO_RETURN_SEED) {
            return optional::<f64>::from_nullopt_t_f64(NULLOPT);
        }
        optional::from_value_ref(*vector::index_mut(
            &raw mut (*this).seeds,
            uniform_bit_gen_ref_u32(&raw mut prng, 0, vector::size(&raw const (*this).seeds)),
        ))
    }

    #[inline]
    pub unsafe fn report_bad_seed_and_exit_f64(seed: *const f64, status: *const Status) {
        // This may run during fuzz test registration (i.e., global variable
        // initialization), so we can't use `get_stderr()`.
        {
            rt::temp!(t, string);
            fprintf_with_arg::<string, _>(
                *stderr.p(),
                &FormatSpecTemplate::<524292>::new(c"[!] Invalid seed value (%s):\n\n{".as_ptr()),
                {
                    Status::to_string(t.p(), status, status_to_string_mode::DEFAULT);
                    t.live()
                },
            );
        }
        FloatingPrinter::print_user_value_f64(
            &type_support::autodetect_type_printer(),
            *seed,
            FormatRawSink::new::<ostream>(cerr.p()),
            PrintMode::HumanReadable,
        );
        fprintf_io_file(*stderr.p(), &FormatSpecTemplate0::new(c"}\n".as_ptr()));
        exit(1)
    }
}

impl DomainBaseU16ArbitraryImpl {
    #[inline]
    pub unsafe fn maybe_get_random_seed_u16(this: *mut Self, mut prng: BitGenRef) -> optional<u16> {
        if !eq(&raw const (*this).seed_provider, ptr::null_mut()) {
            {
                rt::temp!(t, vector<u16, allocator<u16>>);
                invoke_fn(t.p(), &raw mut (*this).seed_provider);
                Self::with_seeds_2(this, t.live());
            }
            function::assign_mutrtcvoid(&raw mut (*this).seed_provider, ptr::null_mut());
        }
        if vector::empty(&raw const (*this).seeds) || !bernoulli(&raw mut prng, PROBABILITY_TO_RETURN_SEED) {
            return optional::<u16>::from_nullopt_t_u16(NULLOPT);
        }
        optional::from_value_ref(*vector::index_mut(
            &raw mut (*this).seeds,
            uniform_bit_gen_ref_u32(&raw mut prng, 0, vector::size(&raw const (*this).seeds)),
        ))
    }
}

impl DomainBaseFunctionTypeVariant {
    #[inline]
    pub unsafe fn maybe_get_random_seed_function_type(
        ret: *mut OptionalElementOfImplCorpusTypeVariantVariant,
        this: *mut Self,
        mut prng: BitGenRef,
    ) {
        if !eq(&raw const (*this).seed_provider, ptr::null_mut()) {
            {
                rt::temp!(t, VectorFunctionType);
                invoke_fn(t.p(), &raw mut (*this).seed_provider);
                Self::with_seeds_5(this, t.live());
            }
            function::assign_mutrtcvoid(&raw mut (*this).seed_provider, ptr::null_mut());
        }
        if vector::empty(&raw const (*this).seeds) || !bernoulli(&raw mut prng, PROBABILITY_TO_RETURN_SEED) {
            *ret = OptionalElementOfImplCorpusTypeVariantVariant::from_nullopt_t(NULLOPT);
            return;
        }
        OptionalElementOfImplCorpusTypeVariantVariant::construct_from_value_ref(
            ret,
            vector::index_mut(
                &raw mut (*this).seeds,
                uniform_bit_gen_ref_u32(&raw mut prng, 0, vector::size(&raw const (*this).seeds)),
            ),
        );
    }
}

pub const PROBABILITY_TO_RETURN_SEED: f64 = 0.5;
