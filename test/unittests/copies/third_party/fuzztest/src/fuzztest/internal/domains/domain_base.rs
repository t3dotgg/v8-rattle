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

use crate::experimental::fuzztests::modules_fuzztest::ModuleGraphSpec;
use crate::imports::{cerr, exit, stderr};
use crate::lib::bit_reference;
use crate::lib::absl::random::bit_gen_ref::BitGenRef;
use crate::lib::absl::random::distributions::{bernoulli, uniform_bit_gen_ref, uniform_bit_gen_ref_u32};
use crate::lib::absl::random::uniform_int_distribution::uniform_int_distribution;
use crate::lib::absl::strings::internal::str_format::bind::FormatSpecTemplate;
use crate::lib::absl::strings::str_format::{FormatRawSink, f_print_f};
use crate::lib::absl::types::source_location::{PrivateTag, SourceLocation};
use crate::lib::bit_reference::__bit_iterator;
use crate::lib::functional::{eq, function, invoke_fn};
use crate::lib::list::list;
use crate::lib::memory::allocator;
use crate::lib::optional::{
    NULLOPT, OptionalCopyableAnyTupleCopyableAnyCopyableAny, OptionalCopyableAnyTupleCopyableAnyCopyableAny_2,
    OptionalCopyableAnyTupleTuple, OptionalElementOfImplCorpusTypeList, OptionalElementOfImplCorpusTypeTupleBool,
    OptionalElementOfImplCorpusTypeTupleCopyableAny, OptionalElementOfImplCorpusTypeTupleCopyableAnyTuple,
    OptionalElementOfImplCorpusTypeTupleCopyableAny_3, OptionalElementOfImplCorpusTypeTupleElementOfImplCorpusType,
    OptionalElementOfImplCorpusTypeVariantVariant, OptionalFlag, OptionalI32Array, OptionalI32Tuple,
    OptionalRegexpDFAEdge, OptionalStorageBaseCopyableAnyTuple, OptionalStorageBaseCopyableAnyTupleCopyableAny,
    OptionalStorageBaseElementOfImplCorpusTypeList,
    OptionalStorageBaseElementOfImplCorpusTypeTupleCopyableAnyCopyableAny,
    OptionalStorageBaseElementOfImplCorpusTypeTupleCopyableAnyElementOfImplCorpusType,
    OptionalStorageBaseI32TupleArray, OptionalStorageBaseRegexpDFAEdge, OptionalStorageBaseTupleVariant,
    OptionalTupleVariantList_2, OptionalTupleVariantVariant, OptionalU8TupleList, __optional_destruct_base,
    __optional_storage_base, optional,
};
use crate::lib::ostream::ostream;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::tuple::{
    TupleCopyableAnyTupleCopyableAny, TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2, TupleElementOfImplCorpusTypeVariantList, TupleI32I32U8,
    TupleI32I32U8Allocator, TupleSimd128ArraySimd128, TupleU8ListTupleU8, TupleWasmOpcodeBoolSimd128,
    TupleWasmOpcodeFuzzBinopOpFuzzBinopOp, TupleWasmOpcodeSimd128Simd128, TupleWasmOpcodeWasmOpcodeSimd128, tuple_1_3,
};
use crate::lib::variant::VariantElementOfImplCorpusType;
use crate::lib::vector::{
    VectorCopyableAnyTuple, VectorCopyableAnyTupleTuple, VectorElementOfImplCorpusTypeList,
    VectorElementOfImplCorpusTypeTupleCopyableAny, VectorElementOfImplCorpusTypeTupleCopyableAny_2, VectorFlagVariant,
    VectorFunctionType, VectorI32TupleArray, VectorRegexpDFAEdge, VectorSimd128_3, VectorSimd128_4,
    VectorSyntheticModuleKind, VectorTupleVariant, VectorU8Vector, VectorWasmOpcode, vector,
};
use crate::src::common::simd128::Simd128;
use crate::src::copies::lib::vector::VectorBool;
use crate::src::regexp::regexp_flags::Flag;
use crate::src::wasm::value_type::GenericKind;
use crate::src::wasm::wasm_opcodes::WasmOpcode;
use crate::test_::unittests::copies::lib::absl::strings::internal::str_format::bind::FormatSpecTemplate0;
use crate::test_::unittests::copies::lib::absl::strings::str_format::f_print_f_io_file;
use crate::test_::unittests::copies::lib::tuple::TupleElementOfImplCorpusTypeVariantVariant;
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::type_support;
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    AggregateOfImplWasmOpcodeElementOfImplSimd128, AggregateOfImplWasmOpcodeElementOfImplWasmOpcode,
};
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::{
    ElementOfImplGenericKind, ElementOfImplWasmOpcode,
};
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::one_of_impl::OneOfImplFlag;
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::{FieldType, StructType, SubType};
use crate::third_party::abseil_cpp::absl::status::status::{Status, invalid_argument_error, status_to_string_mode};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    AggregateOfImplConstructorOfClosure, AggregateOfImplDriverActionSpec, AggregateOfImplFieldType,
    AggregateOfImplFloat32, AggregateOfImplI32InRangeImplSimd128, AggregateOfImplI32InRangeImplWasmOpcode,
    AggregateOfImplSimd128DomainFuzzBinopOp, AggregateOfImplSimd128DomainSimd128,
    AggregateOfImplSimd128DomainSimd128Domain,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::arbitrary_impl::{ArbitraryImpl, ArbitraryImplBool};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::bit_flag_combination_of_impl::BitFlagCombinationOfImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl::{
    ContainerOfImplBaseSyntheticModuleKind, ContainerOfImplBaseU8, SequenceContainerOfImplBaseU8,
    SequenceContainerOfImplSyntheticModuleKind,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_base::{
    DomainBase, DomainBaseArbitraryBinopStructureClosure, DomainBaseArbitrarySimdClosure, DomainBaseBoolArbitraryImpl,
    DomainBaseBoolElementOfImpl, DomainBaseF64, DomainBaseFlag, DomainBaseFlagOneOfImpl, DomainBaseFunctionTypeVariant,
    DomainBaseI32SetAssociativeContainerOfImpl, DomainBaseI32TupleI32, DomainBaseI32TupleU8, DomainBaseI8ArbitraryImpl,
    DomainBaseInRegexpImpl, DomainBaseSimd128Simd128, DomainBaseSimd128Simd128Domain, DomainBaseStructType,
    DomainBaseSyntheticModuleKind, DomainBaseU16ArbitraryImpl, DomainBaseU8ArbitraryImpl,
    DomainBaseU8SequenceContainerOfImplU8, DomainBaseWasmOpcodeFloat32, DomainBaseWasmOpcodeWasmOpcode,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_type_erasure::{
    DomainModel, DomainModelGenericKindElementOfImpl, DomainModelWasmOpcodeElementOfImpl,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::{
    ElementOfImpl, ElementOfImplCorpusType,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_regexp_impl::InRegexpImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::map_impl::{
    MapImplBoolArbitraryImpl, MapImplI32, ReversibleMapImplArbitrarySimdClosure,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::mutation_metadata::MutationMetadata;
use crate::third_party::fuzztest::src::fuzztest::internal::printer::PrintMode;
use crate::third_party::fuzztest::src::fuzztest::internal::serialization::IRObject;
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::TablesOfRecentCompares;
use crate::third_party::fuzztest::src::fuzztest::internal::type_support::{
    FloatingPrinter, IntegralPrinter, autodetect_type_printer,
};

impl DomainBaseSimd128Simd128 {
    #[inline]
    pub unsafe fn destroy_copyable_any(this: *mut Self) {
        <function<*mut VectorSimd128_3>>::destroy(&raw mut (*this).seed_provider);
        VectorCopyableAnyTupleTuple::destroy_5(&raw mut (*this).seeds);
    }

    /// Stores `seeds` to be occasionally sampled from during value initialization.
    /// When called multiple times, appends to the previously added seeds.
    ///
    /// Note: Beware of the weird corner case when calling `.WithSeeds({0})`. This
    /// will result in an ambiguous call, since `{0}` can be interpreted as
    /// `std::function`. Use `.WithSeeds(std::vector{0})` instead.
    #[inline]
    pub unsafe fn with_seeds_simd128(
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
        <function<*mut VectorSimd128_4>>::destroy(&raw mut (*this).seed_provider);
        VectorCopyableAnyTuple::destroy_copyable_any(&raw mut (*this).seeds);
    }

    #[inline]
    pub unsafe fn with_seeds_simd128_domain(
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
        <function<*mut vector<TupleI32I32U8Allocator, allocator<TupleI32I32U8Allocator>>>>::destroy(
            &raw mut (*this).seed_provider,
        );
        vector::<TupleI32I32U8Allocator, allocator<TupleI32I32U8Allocator>>::destroy_i32_tuple(&raw mut (*this).seeds);
    }
}

impl DomainBaseI32TupleU8 {
    #[inline]
    pub unsafe fn new_copy_i32(other: *const Self) -> Self {
        Self {
            seeds: vector::<TupleI32I32U8, allocator<TupleI32I32U8>>::new_copy_i32(&raw const (*other).seeds),
            seed_provider: <function<*mut vector<TupleI32I32U8, allocator<TupleI32I32U8>>>>::new_copy(
                &raw const (*other).seed_provider,
            ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn destroy_u8(this: *mut Self) {
        <function<*mut vector<TupleI32I32U8, allocator<TupleI32I32U8>>>>::destroy(&raw mut (*this).seed_provider);
        vector::<TupleI32I32U8, allocator<TupleI32I32U8>>::destroy_i32_tuple(&raw mut (*this).seeds);
    }
}

impl DomainBase<AggregateOfImplI32InRangeImplSimd128, TupleSimd128ArraySimd128, TupleCopyableAnyTupleCopyableAny> {
    #[inline]
    pub unsafe fn destroy_fuzz_ext_mul_pairwise_tree(this: *mut Self) {
        <function<*mut vector<TupleSimd128ArraySimd128, allocator<TupleSimd128ArraySimd128>>>>::destroy(
            &raw mut (*this).seed_provider,
        );
        vector::<TupleCopyableAnyTupleCopyableAny, allocator<TupleCopyableAnyTupleCopyableAny>>::destroy_copyable_any_tuple(&raw mut (*this).seeds);
    }

    #[inline]
    pub unsafe fn with_seeds_bool_arbitrary_impl(
        this: *mut Self,
        seeds: *const vector<TupleSimd128ArraySimd128, allocator<TupleSimd128ArraySimd128>>,
    ) -> *mut AggregateOfImplI32InRangeImplSimd128 {
        vector::<TupleCopyableAnyTupleCopyableAny, allocator<TupleCopyableAnyTupleCopyableAny>>::reserve_copyable_any_tuple(&raw mut (*this).seeds, vector::<TupleCopyableAnyTupleCopyableAny, allocator<TupleCopyableAnyTupleCopyableAny>>::size(&raw const (*this).seeds).wrapping_add(vector::<TupleSimd128ArraySimd128, allocator<TupleSimd128ArraySimd128>>::size(seeds)));
        for seed in rt::each(
            vector::<TupleSimd128ArraySimd128, allocator<TupleSimd128ArraySimd128>>::begin(seeds).__i,
            vector::<TupleSimd128ArraySimd128, allocator<TupleSimd128ArraySimd128>>::end(seeds).__i,
        ) {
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
        <function<*mut vector<TupleWasmOpcodeBoolSimd128, allocator<TupleWasmOpcodeBoolSimd128>>>>::destroy(
            &raw mut (*this).seed_provider,
        );
        vector::<
            TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
            allocator<TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny>,
        >::destroy_element_of_impl_corpus_type(&raw mut (*this).seeds);
    }

    #[inline]
    pub unsafe fn with_seeds_bool_arbitrary_impl(
        this: *mut Self,
        seeds: *const vector<TupleWasmOpcodeBoolSimd128, allocator<TupleWasmOpcodeBoolSimd128>>,
    ) -> *mut AggregateOfImplI32InRangeImplWasmOpcode {
        vector::<
            TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
            allocator<TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny>,
        >::reserve_element_of_impl_corpus_type(
            &raw mut (*this).seeds,
            vector::<
                TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
                allocator<TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny>,
            >::size(&raw const (*this).seeds)
            .wrapping_add(vector::<TupleWasmOpcodeBoolSimd128, allocator<TupleWasmOpcodeBoolSimd128>>::size(seeds)),
        );
        for seed in rt::each(
            vector::<TupleWasmOpcodeBoolSimd128, allocator<TupleWasmOpcodeBoolSimd128>>::begin(seeds).__i,
            vector::<TupleWasmOpcodeBoolSimd128, allocator<TupleWasmOpcodeBoolSimd128>>::end(seeds).__i,
        ) {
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
            seed_provider: <function<*mut VectorWasmOpcode>>::new_copy(&raw const (*other).seed_provider),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn destroy_float32(this: *mut Self) {
        <function<*mut VectorWasmOpcode>>::destroy(&raw mut (*this).seed_provider);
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
        <function<*mut vector<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp, allocator<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>>>>::destroy(&raw mut (*this).seed_provider);
        VectorElementOfImplCorpusTypeTupleCopyableAny_2::destroy_element_of_impl_corpus_type(&raw mut (*this).seeds);
    }

    #[inline]
    pub unsafe fn with_seeds_fuzz_binop_op(
        this: *mut Self,
        seeds: *const vector<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp, allocator<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>>,
    ) -> *mut AggregateOfImplSimd128DomainFuzzBinopOp {
        VectorElementOfImplCorpusTypeTupleCopyableAny_2::reserve_element_of_impl_corpus_type(
            &raw mut (*this).seeds,
            VectorElementOfImplCorpusTypeTupleCopyableAny_2::size(&raw const (*this).seeds).wrapping_add(vector::<
                TupleWasmOpcodeFuzzBinopOpFuzzBinopOp,
                allocator<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>,
            >::size(
                seeds
            )),
        );
        for seed in rt::each(
            vector::<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp, allocator<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>>::begin(
                seeds,
            )
            .__i,
            vector::<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp, allocator<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>>::end(
                seeds,
            )
            .__i,
        ) {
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
        <function<*mut vector<ModuleGraphSpec, allocator<ModuleGraphSpec>>>>::destroy(&raw mut (*this).seed_provider);
        vector::<TupleU8ListTupleU8, allocator<TupleU8ListTupleU8>>::destroy_u8_tuple(&raw mut (*this).seeds);
    }

    #[inline]
    pub unsafe fn with_seeds_u8(
        this: *mut Self,
        seeds: *const vector<ModuleGraphSpec, allocator<ModuleGraphSpec>>,
    ) -> *mut AggregateOfImplDriverActionSpec {
        vector::<TupleU8ListTupleU8, allocator<TupleU8ListTupleU8>>::reserve_u8(
            &raw mut (*this).seeds,
            vector::<TupleU8ListTupleU8, allocator<TupleU8ListTupleU8>>::size(&raw const (*this).seeds)
                .wrapping_add(vector::<ModuleGraphSpec, allocator<ModuleGraphSpec>>::size(seeds)),
        );
        for seed in rt::each(
            vector::<ModuleGraphSpec, allocator<ModuleGraphSpec>>::begin(seeds).__i,
            vector::<ModuleGraphSpec, allocator<ModuleGraphSpec>>::end(seeds).__i,
        ) {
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
        if !eq::<function<*mut vector<ModuleGraphSpec, allocator<ModuleGraphSpec>>>>(
            &raw const (*this).seed_provider,
            std::ptr::null_mut::<rt::c_void>(),
        ) {
            {
                rt::temp!(t, vector<ModuleGraphSpec, allocator<ModuleGraphSpec>>);
                invoke_fn::<vector<ModuleGraphSpec, allocator<ModuleGraphSpec>>>(t.p(), &raw mut (*this).seed_provider);
                Self::with_seeds_u8(this, t.live());
            }
            <function<*mut vector<ModuleGraphSpec, allocator<ModuleGraphSpec>>>>::assign_mutrtcvoid(
                &raw mut (*this).seed_provider,
                std::ptr::null_mut::<rt::c_void>(),
            );
        }
        if vector::<TupleU8ListTupleU8, allocator<TupleU8ListTupleU8>>::empty(&raw const (*this).seeds)
            || !bernoulli(&raw mut prng, PROBABILITY_TO_RETURN_SEED)
        {
            *ret = OptionalU8TupleList::from_nullopt_t(NULLOPT);
            return;
        }
        OptionalU8TupleList::construct_from_v_ref(
            ret,
            vector::<TupleU8ListTupleU8, allocator<TupleU8ListTupleU8>>::index_mut(
                &raw mut (*this).seeds,
                uniform_bit_gen_ref_u32(
                    &raw mut prng,
                    0,
                    vector::<TupleU8ListTupleU8, allocator<TupleU8ListTupleU8>>::size(&raw const (*this).seeds),
                ),
            ),
        );
    }
}

impl DomainBaseStructType {
    #[inline]
    pub unsafe fn destroy_element_of_impl_corpus_type_variant(this: *mut Self) {
        <function<*mut vector<StructType, allocator<StructType>>>>::destroy(&raw mut (*this).seed_provider);
        VectorTupleVariant::destroy_tuple_variant(&raw mut (*this).seeds);
    }

    #[inline]
    pub unsafe fn with_seeds_field_type(
        this: *mut Self,
        seeds: *const vector<StructType, allocator<StructType>>,
    ) -> *mut AggregateOfImplFieldType {
        VectorTupleVariant::reserve_variant_variant(
            &raw mut (*this).seeds,
            VectorTupleVariant::size(&raw const (*this).seeds)
                .wrapping_add(vector::<StructType, allocator<StructType>>::size(seeds)),
        );
        for seed in rt::each(
            vector::<StructType, allocator<StructType>>::begin(seeds).__i,
            vector::<StructType, allocator<StructType>>::end(seeds).__i,
        ) {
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
        if !eq::<function<*mut vector<StructType, allocator<StructType>>>>(
            &raw const (*this).seed_provider,
            std::ptr::null_mut::<rt::c_void>(),
        ) {
            {
                rt::temp!(t, vector<StructType, allocator<StructType>>);
                invoke_fn::<vector<StructType, allocator<StructType>>>(t.p(), &raw mut (*this).seed_provider);
                Self::with_seeds_field_type(this, t.live());
            }
            <function<*mut vector<StructType, allocator<StructType>>>>::assign_mutrtcvoid(
                &raw mut (*this).seed_provider,
                std::ptr::null_mut::<rt::c_void>(),
            );
        }
        if VectorTupleVariant::empty(&raw const (*this).seeds) || !bernoulli(&raw mut prng, PROBABILITY_TO_RETURN_SEED)
        {
            *ret = OptionalTupleVariantVariant::from_nullopt_t(NULLOPT);
            return;
        }
        OptionalTupleVariantVariant::construct_from_v_ref(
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
        (*this).seed_provider = <function<*mut VectorBool>>::new_copy(&raw const (*other).seed_provider);
    }

    #[inline]
    pub unsafe fn with_seeds(this: *mut Self, seeds: *const VectorBool) -> *mut ArbitraryImplBool {
        VectorBool::reserve(
            &raw mut (*this).seeds,
            VectorBool::size(&raw const (*this).seeds).wrapping_add(VectorBool::size(seeds)),
        );
        let mut begin = VectorBool::begin(seeds);
        let end = VectorBool::end(seeds);
        while !bit_reference::eq::<VectorBool>(begin, end) {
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
                        Self::report_bad_seed_and_exit_5(&raw const seed, t.live());
                    }
                }
                let mut valid = rt::room!(Status);
                ArbitraryImplBool::validate_corpus_value(
                    &raw mut valid,
                    Self::derived(this),
                    optional::<bool>::deref_mut(&raw mut corpus_value),
                );
                let _valid = rt::guard(&raw mut valid);
                if !Status::ok(&raw const valid) {
                    Self::report_bad_seed_and_exit_5(&raw const seed, &raw const valid);
                }
                VectorBool::push_back(&raw mut (*this).seeds, optional::<bool>::deref_move(&raw mut corpus_value));
            }
            <__bit_iterator<VectorBool, true>>::inc(&raw mut begin);
        }
        Self::derived(this)
    }

    #[inline]
    pub unsafe fn maybe_get_random_seed(this: *mut Self, mut prng: BitGenRef) -> optional<bool> {
        if !eq::<function<*mut VectorBool>>(&raw const (*this).seed_provider, std::ptr::null_mut::<rt::c_void>()) {
            {
                rt::temp!(t, VectorBool);
                invoke_fn::<VectorBool>(t.p(), &raw mut (*this).seed_provider);
                Self::with_seeds(this, t.live());
            }
            <function<*mut VectorBool>>::assign_mutrtcvoid(
                &raw mut (*this).seed_provider,
                std::ptr::null_mut::<rt::c_void>(),
            );
        }
        if VectorBool::empty(&raw const (*this).seeds) || !bernoulli(&raw mut prng, PROBABILITY_TO_RETURN_SEED) {
            return optional::<bool>::from_nullopt_t_bool(NULLOPT);
        }
        optional::<bool>::from_v_bool_vector(VectorBool::index_mut(
            &raw mut (*this).seeds,
            uniform_bit_gen_ref_u32(&raw mut prng, 0, VectorBool::size(&raw const (*this).seeds)),
        ))
    }
}

impl DomainBase<ElementOfImplGenericKind, GenericKind, ElementOfImplCorpusType> {
    #[inline]
    pub unsafe fn new_copy_generic_kind(other: *const Self) -> Self {
        Self {
            seeds: vector::<usize, allocator<usize>>::new_copy(&raw const (*other).seeds),
            seed_provider: <function<*mut vector<u32, allocator<u32>>>>::new_copy_fn(&raw const (*other).seed_provider),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_move_generic_kind(other: *mut Self) -> Self {
        Self {
            seeds: vector::<usize, allocator<usize>>::new_move(&raw mut (*other).seeds),
            seed_provider: <function<*mut vector<u32, allocator<u32>>>>::new_move_fn(&raw mut (*other).seed_provider),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn destroy_generic_kind(this: *mut Self) {
        <function<*mut vector<u32, allocator<u32>>>>::destroy_fn(&raw mut (*this).seed_provider);
        vector::<usize, allocator<usize>>::destroy(&raw mut (*this).seeds);
    }

    #[inline]
    pub unsafe fn new_generic_kind() -> Self {
        let this = Self {
            seeds: vector::<usize, allocator<usize>>::new(),
            seed_provider: <function<*mut vector<u32, allocator<u32>>>>::new_fn(),
            _of: std::marker::PhantomData,
        };
        // Check that the interface of `Derived` matches the requirements for a
        // domain implementation. We check these inside the constructor of
        // `DomainBase`, where `Derived` is already fully defined. If we try to
        // check them at class scope we would see an incomplete `Derived` class and
        // the checks would not work.
        // Check that `Derived` type-checks against the type-erased `Domain<T>`
        // interface by forcing the `DomainModel` template specialization.
        let domain: *mut ElementOfImplGenericKind = std::ptr::null_mut::<ElementOfImplGenericKind>();
        if !domain.is_null() {
            &mut rt::scoped(DomainModelGenericKindElementOfImpl::new(domain)).0
                as *mut DomainModelGenericKindElementOfImpl;
        }
        this
    }

    #[inline]
    pub unsafe fn maybe_get_random_seed_generic_kind(this: *mut Self, mut prng: BitGenRef) -> optional<usize> {
        if !eq::<function<*mut vector<u32, allocator<u32>>>>(
            &raw const (*this).seed_provider,
            std::ptr::null_mut::<rt::c_void>(),
        ) {
            {
                rt::temp!(t, vector<u32, allocator<u32>>);
                invoke_fn::<vector<u32, allocator<u32>>>(t.p(), &raw mut (*this).seed_provider);
                Self::with_seeds_vector_3(this, t.live());
            }
            <function<*mut vector<u32, allocator<u32>>>>::assign_mutrtcvoid_fn(
                &raw mut (*this).seed_provider,
                std::ptr::null_mut::<rt::c_void>(),
            );
        }
        if vector::<usize, allocator<usize>>::empty(&raw const (*this).seeds)
            || !bernoulli(&raw mut prng, PROBABILITY_TO_RETURN_SEED)
        {
            return optional::<usize>::from_nullopt_t_nullopt_t(NULLOPT);
        }
        optional::from_v_ref(*vector::<usize, allocator<usize>>::index_mut(
            &raw mut (*this).seeds,
            uniform_bit_gen_ref_u32(
                &raw mut prng,
                0,
                vector::<usize, allocator<usize>>::size(&raw const (*this).seeds),
            ),
        ))
    }

    #[inline]
    pub unsafe fn report_bad_seed_and_exit_generic_kind(seed: *const GenericKind, status: *const Status) {
        // This may run during fuzz test registration (i.e., global variable
        // initialization), so we can't use `get_stderr()`.
        {
            rt::temp!(t, string);
            f_print_f::<524292, string>(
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
        f_print_f_io_file(*stderr.p(), &FormatSpecTemplate0::new(c"}\n".as_ptr()));
        exit(1)
    }
}

impl DomainBase<ElementOfImplWasmOpcode, WasmOpcode, ElementOfImplCorpusType> {
    #[inline]
    pub unsafe fn new_copy_wasm_opcode_element_of_impl(other: *const Self) -> Self {
        Self {
            seeds: vector::<usize, allocator<usize>>::new_copy(&raw const (*other).seeds),
            seed_provider: <function<*mut vector<u32, allocator<u32>>>>::new_copy_fn_2(
                &raw const (*other).seed_provider,
            ),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_move_wasm_opcode(other: *mut Self) -> Self {
        Self {
            seeds: vector::<usize, allocator<usize>>::new_move(&raw mut (*other).seeds),
            seed_provider: <function<*mut vector<u32, allocator<u32>>>>::new_move_fn_2(&raw mut (*other).seed_provider),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn destroy_wasm_opcode(this: *mut Self) {
        <function<*mut vector<u32, allocator<u32>>>>::destroy_fn_2(&raw mut (*this).seed_provider);
        vector::<usize, allocator<usize>>::destroy(&raw mut (*this).seeds);
    }

    #[inline]
    pub unsafe fn new_wasm_opcode() -> Self {
        let this = Self {
            seeds: vector::<usize, allocator<usize>>::new(),
            seed_provider: <function<*mut vector<u32, allocator<u32>>>>::new_fn_2(),
            _of: std::marker::PhantomData,
        };
        // Check that the interface of `Derived` matches the requirements for a
        // domain implementation. We check these inside the constructor of
        // `DomainBase`, where `Derived` is already fully defined. If we try to
        // check them at class scope we would see an incomplete `Derived` class and
        // the checks would not work.
        // Check that `Derived` type-checks against the type-erased `Domain<T>`
        // interface by forcing the `DomainModel` template specialization.
        let domain: *mut ElementOfImplWasmOpcode = std::ptr::null_mut::<ElementOfImplWasmOpcode>();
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
        if !eq::<function<*mut vector<u32, allocator<u32>>>>(
            &raw const (*this).seed_provider,
            std::ptr::null_mut::<rt::c_void>(),
        ) {
            {
                rt::temp!(t, vector<u32, allocator<u32>>);
                invoke_fn::<vector<u32, allocator<u32>>>(t.p(), &raw mut (*this).seed_provider);
                Self::with_seeds_vector_3(this, t.live());
            }
            <function<*mut vector<u32, allocator<u32>>>>::assign_mutrtcvoid_fn_2(
                &raw mut (*this).seed_provider,
                std::ptr::null_mut::<rt::c_void>(),
            );
        }
        if vector::<usize, allocator<usize>>::empty(&raw const (*this).seeds)
            || !bernoulli(&raw mut prng, PROBABILITY_TO_RETURN_SEED)
        {
            return optional::<usize>::from_nullopt_t_nullopt_t(NULLOPT);
        }
        optional::from_v_ref(*vector::<usize, allocator<usize>>::index_mut(
            &raw mut (*this).seeds,
            uniform_bit_gen_ref_u32(
                &raw mut prng,
                0,
                vector::<usize, allocator<usize>>::size(&raw const (*this).seeds),
            ),
        ))
    }

    #[inline]
    pub unsafe fn report_bad_seed_and_exit_wasm_opcode(seed: *const WasmOpcode, status: *const Status) {
        // This may run during fuzz test registration (i.e., global variable
        // initialization), so we can't use `get_stderr()`.
        {
            rt::temp!(t, string);
            f_print_f::<524292, string>(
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
        f_print_f_io_file(*stderr.p(), &FormatSpecTemplate0::new(c"}\n".as_ptr()));
        exit(1)
    }
}

impl DomainBase<MapImplBoolArbitraryImpl, SubType, TupleElementOfImplCorpusTypeVariantList> {
    #[inline]
    pub unsafe fn destroy_function_type(this: *mut Self) {
        <function<*mut vector<SubType, allocator<SubType>>>>::destroy(&raw mut (*this).seed_provider);
        vector::<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>::destroy_tuple_list(&raw mut (*this).seeds);
    }

    #[inline]
    pub unsafe fn with_seeds_bool(
        this: *mut Self,
        seeds: *const vector<SubType, allocator<SubType>>,
    ) -> *mut MapImplBoolArbitraryImpl {
        vector::<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>::reserve_variant_list(&raw mut (*this).seeds, vector::<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>::size(&raw const (*this).seeds).wrapping_add(vector::<SubType, allocator<SubType>>::size(seeds)));
        for seed in rt::each(
            vector::<SubType, allocator<SubType>>::begin(seeds).__i,
            vector::<SubType, allocator<SubType>>::end(seeds).__i,
        ) {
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
        if !eq::<function<*mut vector<SubType, allocator<SubType>>>>(
            &raw const (*this).seed_provider,
            std::ptr::null_mut::<rt::c_void>(),
        ) {
            {
                rt::temp!(t, vector<SubType, allocator<SubType>>);
                invoke_fn::<vector<SubType, allocator<SubType>>>(t.p(), &raw mut (*this).seed_provider);
                Self::with_seeds_bool(this, t.live());
            }
            <function<*mut vector<SubType, allocator<SubType>>>>::assign_mutrtcvoid(
                &raw mut (*this).seed_provider,
                std::ptr::null_mut::<rt::c_void>(),
            );
        }
        if vector::<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>::empty(
            &raw const (*this).seeds,
        ) || !bernoulli(&raw mut prng, PROBABILITY_TO_RETURN_SEED)
        {
            *ret = OptionalTupleVariantList_2::from_nullopt_t(NULLOPT);
            return;
        }
        OptionalTupleVariantList_2::construct_from_v_ref(ret, vector::<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>::index_mut(&raw mut (*this).seeds, uniform_bit_gen_ref_u32(&raw mut prng, 0, vector::<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>::size(&raw const (*this).seeds))));
    }
}

impl DomainBaseU8SequenceContainerOfImplU8 {
    #[inline]
    pub unsafe fn new_copy_u8(other: *const Self) -> Self {
        Self {
            seeds: VectorU8Vector::new_copy_u8(&raw const (*other).seeds),
            seed_provider: <function<*mut VectorU8Vector>>::new_copy(&raw const (*other).seed_provider),
            _of: std::marker::PhantomData,
        }
    }

    /// Returns a random user value from the domain. In general, doesn't provide
    /// guarantees on the distribution of the returned values. Provides the same
    /// stability/reproducibility guarantees as `prng`.
    #[inline]
    pub unsafe fn get_random_value_u8_vector(ret: *mut vector<u8, allocator<u8>>, this: *mut Self, prng: BitGenRef) {
        {
            rt::temp!(t, vector<u8, allocator<u8>>);
            ContainerOfImplBaseU8::get_value_u8(ret, Self::derived(this) as *const ContainerOfImplBaseU8, {
                Self::get_random_corpus_value_u8(t.p(), Self::derived(this) as *mut Self, prng);
                t.live()
            });
        }
    }

    /// Default implementation of GetRandomCorpusValue() without guarantees on the
    /// distribution of the returned values. If possible, the derived domain should
    /// override this with a better implementation.
    #[inline]
    pub unsafe fn get_random_corpus_value_u8(
        ret: *mut vector<u8, allocator<u8>>,
        this: *mut Self,
        mut prng: BitGenRef,
    ) {
        SequenceContainerOfImplBaseU8::init_u8(ret, Self::derived(this) as *mut SequenceContainerOfImplBaseU8, prng);
        let _corpus_val = rt::guard(ret);
        // Mutate a random number of times (including zero times). This eliminates
        // potential cyclicity issues (e.g., even number of mutations cancel out)
        // and allows returning an initial value with small but positive
        // probability.
        let max_mutations: i32 = 1000;
        let mut i = uniform_bit_gen_ref::<i32, uniform_int_distribution<i32, u32>>(&raw mut prng, 0, max_mutations);
        while i > 0 {
            ContainerOfImplBaseU8::mutate_u8(
                Self::derived(this) as *mut ContainerOfImplBaseU8,
                ret,
                prng,
                &MutationMetadata { cmp_tables: std::ptr::null::<TablesOfRecentCompares>() },
                /* only_shrink= */ false,
            );
            i -= 1;
        }
        core::mem::forget(_corpus_val);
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
            seeds: vector::<i32, allocator<i32>>::new(),
            seed_provider: <function<*mut vector<i32, allocator<i32>>>>::new_fn(),
            _of: std::marker::PhantomData,
        };
        // Check that the interface of `Derived` matches the requirements for a
        // domain implementation. We check these inside the constructor of
        // `DomainBase`, where `Derived` is already fully defined. If we try to
        // check them at class scope we would see an incomplete `Derived` class and
        // the checks would not work.
        // Check that `Derived` type-checks against the type-erased `Domain<T>`
        // interface by forcing the `DomainModel` template specialization.
        let domain: *mut BitFlagCombinationOfImpl = std::ptr::null_mut::<BitFlagCombinationOfImpl>();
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
        vector::<i32, allocator<i32>>::reserve(
            &raw mut (*this).seeds,
            vector::<i32, allocator<i32>>::size(&raw const (*this).seeds)
                .wrapping_add(vector::<i32, allocator<i32>>::size(seeds)),
        );
        for seed in
            rt::each(vector::<i32, allocator<i32>>::begin(seeds).__i, vector::<i32, allocator<i32>>::end(seeds).__i)
        {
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
                *optional::<i32>::deref_mut(&raw mut corpus_value),
            );
            let _valid = rt::guard(&raw mut valid);
            if !Status::ok(&raw const valid) {
                Self::report_bad_seed_and_exit_flag(seed, &raw const valid);
            }
            vector::<i32, allocator<i32>>::push_back_move(
                &raw mut (*this).seeds,
                *optional::<i32>::deref_move(&raw mut corpus_value),
            );
        }
        Self::derived(this)
    }

    #[inline]
    pub unsafe fn maybe_get_random_seed_flag(this: *mut Self, mut prng: BitGenRef) -> optional<i32> {
        if !eq::<function<*mut vector<i32, allocator<i32>>>>(
            &raw const (*this).seed_provider,
            std::ptr::null_mut::<rt::c_void>(),
        ) {
            {
                rt::temp!(t, vector<i32, allocator<i32>>);
                invoke_fn::<vector<i32, allocator<i32>>>(t.p(), &raw mut (*this).seed_provider);
                Self::with_seeds_flag(this, t.live());
            }
            <function<*mut vector<i32, allocator<i32>>>>::assign_mutrtcvoid_fn(
                &raw mut (*this).seed_provider,
                std::ptr::null_mut::<rt::c_void>(),
            );
        }
        if vector::<i32, allocator<i32>>::empty(&raw const (*this).seeds)
            || !bernoulli(&raw mut prng, PROBABILITY_TO_RETURN_SEED)
        {
            return optional::<i32>::from_nullopt_t_nullopt_t(NULLOPT);
        }
        optional::from_v_ref(*vector::<i32, allocator<i32>>::index_mut(
            &raw mut (*this).seeds,
            uniform_bit_gen_ref_u32(&raw mut prng, 0, vector::<i32, allocator<i32>>::size(&raw const (*this).seeds)),
        ))
    }
}

impl DomainBaseFlagOneOfImpl {
    #[inline]
    pub unsafe fn new_flag_one_of_impl() -> Self {
        let this = Self {
            seeds: VectorFlagVariant::new(),
            seed_provider: <function<*mut vector<i32, allocator<i32>>>>::new_fn(),
            _of: std::marker::PhantomData,
        };
        // Check that the interface of `Derived` matches the requirements for a
        // domain implementation. We check these inside the constructor of
        // `DomainBase`, where `Derived` is already fully defined. If we try to
        // check them at class scope we would see an incomplete `Derived` class and
        // the checks would not work.
        // Check that `Derived` type-checks against the type-erased `Domain<T>`
        // interface by forcing the `DomainModel` template specialization.
        let domain: *mut OneOfImplFlag = std::ptr::null_mut::<OneOfImplFlag>();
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
    pub unsafe fn with_seeds_flag(this: *mut Self, seeds: *const vector<i32, allocator<i32>>) -> *mut OneOfImplFlag {
        VectorFlagVariant::reserve(
            &raw mut (*this).seeds,
            VectorFlagVariant::size(&raw const (*this).seeds).wrapping_add(vector::<i32, allocator<i32>>::size(seeds)),
        );
        for seed in
            rt::each(vector::<i32, allocator<i32>>::begin(seeds).__i, vector::<i32, allocator<i32>>::end(seeds).__i)
        {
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
            VectorFlagVariant::push_back_move(&raw mut (*this).seeds, *OptionalFlag::deref_move(&raw mut corpus_value));
        }
        Self::derived(this)
    }

    #[inline]
    pub unsafe fn maybe_get_random_seed_flag_one_of_impl(this: *mut Self, mut prng: BitGenRef) -> OptionalFlag {
        if !eq::<function<*mut vector<i32, allocator<i32>>>>(
            &raw const (*this).seed_provider,
            std::ptr::null_mut::<rt::c_void>(),
        ) {
            {
                rt::temp!(t, vector<i32, allocator<i32>>);
                invoke_fn::<vector<i32, allocator<i32>>>(t.p(), &raw mut (*this).seed_provider);
                Self::with_seeds_flag(this, t.live());
            }
            <function<*mut vector<i32, allocator<i32>>>>::assign_mutrtcvoid_fn(
                &raw mut (*this).seed_provider,
                std::ptr::null_mut::<rt::c_void>(),
            );
        }
        if VectorFlagVariant::empty(&raw const (*this).seeds) || !bernoulli(&raw mut prng, PROBABILITY_TO_RETURN_SEED) {
            return OptionalFlag::from_nullopt_t(NULLOPT);
        }
        OptionalFlag::from_v_ref(*VectorFlagVariant::index_mut(
            &raw mut (*this).seeds,
            uniform_bit_gen_ref_u32(&raw mut prng, 0, VectorFlagVariant::size(&raw const (*this).seeds)),
        ))
    }
}

impl DomainBaseI8ArbitraryImpl {
    #[inline]
    pub unsafe fn get_random_value_i8(this: *mut Self, prng: BitGenRef) -> i8 {
        Self::get_value(
            Self::derived(this) as *const Self,
            ArbitraryImpl::<i8>::get_random_corpus_value_i8(Self::derived(this), prng),
        )
    }
}

impl DomainBaseU8ArbitraryImpl {
    #[inline]
    pub unsafe fn get_random_value_u8_arbitrary_impl(this: *mut Self, prng: BitGenRef) -> u8 {
        Self::get_value(
            Self::derived(this) as *const Self,
            ArbitraryImpl::<u8>::get_random_corpus_value_u8(Self::derived(this), prng),
        )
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
    pub unsafe fn with_seeds_wasm_opcode_element_of_impl(
        this: *mut Self,
        seeds: *const vector<TupleWasmOpcodeWasmOpcodeSimd128, allocator<TupleWasmOpcodeWasmOpcodeSimd128>>,
    ) -> *mut AggregateOfImplWasmOpcodeElementOfImplWasmOpcode {
        vector::<
            TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
            allocator<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny>,
        >::reserve_2(
            &raw mut (*this).seeds,
            vector::<
                TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
                allocator<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny>,
            >::size(&raw const (*this).seeds)
            .wrapping_add(
                vector::<TupleWasmOpcodeWasmOpcodeSimd128, allocator<TupleWasmOpcodeWasmOpcodeSimd128>>::size(seeds),
            ),
        );
        for seed in rt::each(
            vector::<TupleWasmOpcodeWasmOpcodeSimd128, allocator<TupleWasmOpcodeWasmOpcodeSimd128>>::begin(seeds).__i,
            vector::<TupleWasmOpcodeWasmOpcodeSimd128, allocator<TupleWasmOpcodeWasmOpcodeSimd128>>::end(seeds).__i,
        ) {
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
            vector::<
                TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
                allocator<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny>,
            >::push_back_move_6(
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
        vector::<usize, allocator<usize>>::reserve(
            &raw mut (*this).seeds,
            vector::<usize, allocator<usize>>::size(&raw const (*this).seeds).wrapping_add(VectorBool::size(seeds)),
        );
        let mut begin = VectorBool::begin(seeds);
        let end = VectorBool::end(seeds);
        while !bit_reference::eq::<VectorBool>(begin, end) {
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
                        Self::report_bad_seed_and_exit_5(&raw const seed, t.live());
                    }
                }
                let mut valid = rt::room!(Status);
                ElementOfImpl::<bool, VectorBool>::validate_corpus_value(
                    &raw mut valid,
                    Self::derived(this),
                    *optional::<usize>::deref_mut(&raw mut corpus_value),
                );
                let _valid = rt::guard(&raw mut valid);
                if !Status::ok(&raw const valid) {
                    Self::report_bad_seed_and_exit_5(&raw const seed, &raw const valid);
                }
                vector::<usize, allocator<usize>>::push_back_move(
                    &raw mut (*this).seeds,
                    *optional::<usize>::deref_move(&raw mut corpus_value),
                );
            }
            <__bit_iterator<VectorBool, true>>::inc(&raw mut begin);
        }
        Self::derived(this)
    }
}

impl DomainBaseInRegexpImpl {
    #[inline]
    pub unsafe fn with_seeds_i8(this: *mut Self, seeds: *const vector<string, allocator<string>>) -> *mut InRegexpImpl {
        VectorRegexpDFAEdge::reserve(
            &raw mut (*this).seeds,
            VectorRegexpDFAEdge::size(&raw const (*this).seeds)
                .wrapping_add(vector::<string, allocator<string>>::size(seeds)),
        );
        for seed in rt::each(
            vector::<string, allocator<string>>::begin(seeds).__i,
            vector::<string, allocator<string>>::end(seeds).__i,
        ) {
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
                    Self::report_bad_seed_and_exit_string(seed, t.live());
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
                Self::report_bad_seed_and_exit_string(seed, valid);
            }
            VectorRegexpDFAEdge::push_back(&raw mut (*this).seeds, OptionalRegexpDFAEdge::deref_move(corpus_value));
        }
        Self::derived(this)
    }
}

impl DomainBaseArbitraryBinopStructureClosure {
    #[inline]
    pub unsafe fn with_seeds(this: *mut Self, seeds: *const VectorBool) -> *mut MapImplI32 {
        vector::<tuple_1_3, allocator<tuple_1_3>>::reserve(
            &raw mut (*this).seeds,
            vector::<tuple_1_3, allocator<tuple_1_3>>::size(&raw const (*this).seeds)
                .wrapping_add(VectorBool::size(seeds)),
        );
        let mut begin = VectorBool::begin(seeds);
        let end = VectorBool::end(seeds);
        while !bit_reference::eq::<VectorBool>(begin, end) {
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
                        Self::report_bad_seed_and_exit_5(&raw const seed, t.live());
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
                    Self::report_bad_seed_and_exit_5(&raw const seed, &raw const valid);
                }
                vector::<tuple_1_3, allocator<tuple_1_3>>::push_back_move(
                    &raw mut (*this).seeds,
                    *OptionalI32Tuple::deref_move_2(&raw mut corpus_value),
                );
            }
            <__bit_iterator<VectorBool, true>>::inc(&raw mut begin);
        }
        Self::derived(this)
    }
}

impl DomainBaseArbitrarySimdClosure {
    #[inline]
    pub unsafe fn with_seeds_no(
        this: *mut Self,
        seeds: *const vector<Simd128, allocator<Simd128>>,
    ) -> *mut ReversibleMapImplArbitrarySimdClosure {
        VectorI32TupleArray::reserve(
            &raw mut (*this).seeds,
            VectorI32TupleArray::size(&raw const (*this).seeds)
                .wrapping_add(vector::<Simd128, allocator<Simd128>>::size(seeds)),
        );
        for seed in rt::each(
            vector::<Simd128, allocator<Simd128>>::begin(seeds).__i,
            vector::<Simd128, allocator<Simd128>>::end(seeds).__i,
        ) {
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
            VectorI32TupleArray::push_back_move(
                &raw mut (*this).seeds,
                *OptionalI32Array::deref_move(&raw mut corpus_value),
            );
        }
        Self::derived(this)
    }
}

impl DomainBaseSyntheticModuleKind {
    #[inline]
    pub unsafe fn with_seeds_element_of_impl_corpus_type(
        this: *mut Self,
        seeds: *const VectorSyntheticModuleKind,
    ) -> *mut SequenceContainerOfImplSyntheticModuleKind {
        VectorElementOfImplCorpusTypeList::reserve_9(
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
        if !eq::<function<*mut VectorSyntheticModuleKind>>(
            &raw const (*this).seed_provider,
            std::ptr::null_mut::<rt::c_void>(),
        ) {
            {
                rt::temp!(t, VectorSyntheticModuleKind);
                invoke_fn::<VectorSyntheticModuleKind>(t.p(), &raw mut (*this).seed_provider);
                Self::with_seeds_element_of_impl_corpus_type(this, t.live());
            }
            <function<*mut VectorSyntheticModuleKind>>::assign_mutrtcvoid(
                &raw mut (*this).seed_provider,
                std::ptr::null_mut::<rt::c_void>(),
            );
        }
        if VectorElementOfImplCorpusTypeList::empty(&raw const (*this).seeds)
            || !bernoulli(&raw mut prng, PROBABILITY_TO_RETURN_SEED)
        {
            *ret = OptionalElementOfImplCorpusTypeList::from_nullopt_t(NULLOPT);
            return;
        }
        OptionalElementOfImplCorpusTypeList::construct_from_v_ref(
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
        if !eq::<function<*mut vector<TupleWasmOpcodeSimd128Simd128, allocator<TupleWasmOpcodeSimd128Simd128>>>>(
            &raw const (*this).seed_provider,
            std::ptr::null_mut::<rt::c_void>(),
        ) {
            {
                rt::temp!(t, vector<TupleWasmOpcodeSimd128Simd128, allocator<TupleWasmOpcodeSimd128Simd128>>);
                invoke_fn::<vector<TupleWasmOpcodeSimd128Simd128, allocator<TupleWasmOpcodeSimd128Simd128>>>(
                    t.p(),
                    &raw mut (*this).seed_provider,
                );
                Self::with_seeds_vector_5(this, t.live());
            }
            <function<*mut vector<TupleWasmOpcodeSimd128Simd128, allocator<TupleWasmOpcodeSimd128Simd128>>>>::assign_mutrtcvoid(&raw mut (*this).seed_provider, std::ptr::null_mut::<rt::c_void>());
        }
        if vector::<
            TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2,
            allocator<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2>,
        >::empty(&raw const (*this).seeds)
            || !bernoulli(&raw mut prng, PROBABILITY_TO_RETURN_SEED)
        {
            OptionalElementOfImplCorpusTypeTupleCopyableAnyTuple::construct_from_nullopt_t(ret, NULLOPT);
            return;
        }
        OptionalElementOfImplCorpusTypeTupleCopyableAnyTuple::construct_from_v_ref(
            ret,
            vector::<
                TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2,
                allocator<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2>,
            >::index_mut(
                &raw mut (*this).seeds,
                uniform_bit_gen_ref_u32(
                    &raw mut prng,
                    0,
                    vector::<
                        TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2,
                        allocator<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2>,
                    >::size(&raw const (*this).seeds),
                ),
            ),
        );
    }
}

impl DomainBaseF64 {
    #[inline]
    pub unsafe fn maybe_get_random_seed_f64(this: *mut Self, mut prng: BitGenRef) -> optional<f64> {
        if !eq::<function<*mut vector<f64, allocator<f64>>>>(
            &raw const (*this).seed_provider,
            std::ptr::null_mut::<rt::c_void>(),
        ) {
            {
                rt::temp!(t, vector<f64, allocator<f64>>);
                invoke_fn::<vector<f64, allocator<f64>>>(t.p(), &raw mut (*this).seed_provider);
                Self::with_seeds_vector_2(this, t.live());
            }
            <function<*mut vector<f64, allocator<f64>>>>::assign_mutrtcvoid(
                &raw mut (*this).seed_provider,
                std::ptr::null_mut::<rt::c_void>(),
            );
        }
        if vector::<f64, allocator<f64>>::empty(&raw const (*this).seeds)
            || !bernoulli(&raw mut prng, PROBABILITY_TO_RETURN_SEED)
        {
            return optional::<f64>::from_nullopt_t_f64(NULLOPT);
        }
        optional::from_v_ref(*vector::<f64, allocator<f64>>::index_mut(
            &raw mut (*this).seeds,
            uniform_bit_gen_ref_u32(&raw mut prng, 0, vector::<f64, allocator<f64>>::size(&raw const (*this).seeds)),
        ))
    }

    #[inline]
    pub unsafe fn report_bad_seed_and_exit_f64(seed: *const f64, status: *const Status) {
        // This may run during fuzz test registration (i.e., global variable
        // initialization), so we can't use `get_stderr()`.
        {
            rt::temp!(t, string);
            f_print_f::<524292, string>(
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
        f_print_f_io_file(*stderr.p(), &FormatSpecTemplate0::new(c"}\n".as_ptr()));
        exit(1)
    }
}

impl DomainBaseU16ArbitraryImpl {
    #[inline]
    pub unsafe fn maybe_get_random_seed_u16(this: *mut Self, mut prng: BitGenRef) -> optional<u16> {
        if !eq::<function<*mut vector<u16, allocator<u16>>>>(
            &raw const (*this).seed_provider,
            std::ptr::null_mut::<rt::c_void>(),
        ) {
            {
                rt::temp!(t, vector<u16, allocator<u16>>);
                invoke_fn::<vector<u16, allocator<u16>>>(t.p(), &raw mut (*this).seed_provider);
                Self::with_seeds_vector_2(this, t.live());
            }
            <function<*mut vector<u16, allocator<u16>>>>::assign_mutrtcvoid(
                &raw mut (*this).seed_provider,
                std::ptr::null_mut::<rt::c_void>(),
            );
        }
        if vector::<u16, allocator<u16>>::empty(&raw const (*this).seeds)
            || !bernoulli(&raw mut prng, PROBABILITY_TO_RETURN_SEED)
        {
            return optional::<u16>::from_nullopt_t_u16(NULLOPT);
        }
        optional::from_v_ref(*vector::<u16, allocator<u16>>::index_mut(
            &raw mut (*this).seeds,
            uniform_bit_gen_ref_u32(&raw mut prng, 0, vector::<u16, allocator<u16>>::size(&raw const (*this).seeds)),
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
        if !eq::<function<*mut VectorFunctionType>>(
            &raw const (*this).seed_provider,
            std::ptr::null_mut::<rt::c_void>(),
        ) {
            {
                rt::temp!(t, VectorFunctionType);
                invoke_fn::<VectorFunctionType>(t.p(), &raw mut (*this).seed_provider);
                Self::with_seeds_vector_5(this, t.live());
            }
            <function<*mut VectorFunctionType>>::assign_mutrtcvoid(
                &raw mut (*this).seed_provider,
                std::ptr::null_mut::<rt::c_void>(),
            );
        }
        if vector::<VariantElementOfImplCorpusType, allocator<VariantElementOfImplCorpusType>>::empty(
            &raw const (*this).seeds,
        ) || !bernoulli(&raw mut prng, PROBABILITY_TO_RETURN_SEED)
        {
            *ret = OptionalElementOfImplCorpusTypeVariantVariant::from_nullopt_t(NULLOPT);
            return;
        }
        OptionalElementOfImplCorpusTypeVariantVariant::construct_from_v_ref(
            ret,
            vector::<VariantElementOfImplCorpusType, allocator<VariantElementOfImplCorpusType>>::index_mut(
                &raw mut (*this).seeds,
                uniform_bit_gen_ref_u32(
                    &raw mut prng,
                    0,
                    vector::<VariantElementOfImplCorpusType, allocator<VariantElementOfImplCorpusType>>::size(
                        &raw const (*this).seeds,
                    ),
                ),
            ),
        );
    }
}

pub const PROBABILITY_TO_RETURN_SEED: f64 = 0.5;
