//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__utility/default_three_way_comparator.h, third_party/libc++/src/include/__utility/in_place.h, third_party/libc++/src/include/__utility/integer_sequence.h, third_party/libc++/src/include/__utility/lazy_synth_three_way_comparator.h, third_party/libc++/src/include/__utility/pair.h, third_party/libc++/src/include/__utility/swap.h, third_party/libc++/src/include/__utility/try_key_extraction.h

use std::marker::PhantomData;
use crate::experimental::fuzztests::modules_fuzztest::{
    DefaultExportKind, DriverActionKind, DriverActionSpec, EdgeKind, EdgeSpec, ModuleGraphSpec, OpKind,
    SourceModuleSpec, StmtSpec, SyntheticModuleKind, ThenExportSpec, ThenSettleKind, WrapperKind,
};
use crate::imports::{construct_copy_value, construct_move_value};
use crate::include::v8_script;
use crate::include::v8_callbacks::CrashKeyId;
use crate::include::v8_isolate::UseCounterFeature;
use crate::include::v8_local_handle::Local;
use crate::include::v8_persistent_handle::Global;
use crate::include::v8_promise::Promise;
use crate::include::v8_wasm::WasmStreaming;
use crate::lib::array::array;
use crate::lib::hash_table::{
    HashNodeBoolString, HashNodeI32I32HashValueType, HashNodeI32String,
    HashTableEmplaceUniqueClosureI32HashValueTypeI32Pair, HashTableEmplaceUniqueClosureStringHashValueTypeI8,
    HashTableEmplaceUniqueClosureStringHashValueTypeStringConst, __hash_iterator,
};
use crate::lib::json::value::Value;
use crate::lib::list::{ListElementOfImplCorpusType, list};
use crate::lib::map::MapValueString;
use crate::lib::memory::{allocator, default_delete, shared_ptr, unique_ptr};
use crate::lib::set::SetI32AllocatorI32;
use crate::lib::string::string;
use crate::lib::tuple::{
    TupleArray, TupleCopyableAnyTupleCopyableAny, TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2, TupleElementOfImplCorpusTypeVariantList, TupleFlagVariant,
    TupleI32I32U8, TupleI32I32U8Allocator, TupleI8Variant, TupleSimd128ArraySimd128, TupleStringBasicStringFlagsU16,
    TupleStringBasicStringFlagsU8, TupleTuple, TupleU8ListTupleU8, TupleU8ListU8, TupleWasmOpcodeBoolSimd128,
    TupleWasmOpcodeFuzzBinopOpFuzzBinopOp, TupleWasmOpcodeSimd128Simd128, TupleWasmOpcodeWasmOpcodeSimd128,
    get_mut_tuple_ref_2, tuple, tuple_0, tuple_1, tuple_13, tuple_1_2, tuple_1_3, tuple_1_4,
};
use crate::lib::utility::{
    InPlaceTypeTCopyableAnyList, InPlaceTypeTCopyableAnyTuple, InPlaceTypeTElementOfImplCorpusTypeTupleCopyableAny,
    InPlaceTypeTElementOfImplCorpusTypeTupleElementOfImplCorpusType, InPlaceTypeTElementOfImplCorpusTypeTupleVariant,
    InPlaceTypeTElementOfImplCorpusTypeVariantI32, InPlaceTypeTElementOfImplCorpusTypeVariantU32, InPlaceTypeTFlag,
    InPlaceTypeTGenericKind, InPlaceTypeTI32, InPlaceTypeTI8, InPlaceTypeTString, InPlaceTypeTTuple,
    InPlaceTypeTVariant, LazyCompareResultIterationOrder, PairI32, PairI32Vector, PairI8Vector,
    PairMaglevCompilationInfo, PairStringBasicStringCrashKeyStoreEntry, PairU8SpanTestObject, PairVirtualMemory,
    __default_three_way_comparator, __integer_sequence, __integer_sequence_0, __lazy_compare_result, __priority_tag_0,
    __priority_tag_1, eq_2, in_place_index_t, in_place_type_t, pair, piecewise_construct_t,
};
use crate::lib::variant::{
    CopyAssignmentArrayType, CopyAssignmentElementOfImplCorpusType, CopyAssignmentElementOfImplCorpusTypeTuple,
    CopyConstructorElementOfImplCorpusType, CopyConstructorStringTuple, TraitsElementOfImplCorpusType, TraitsString,
    VariantCopyableAny, VariantElementOfImplCorpusType, VariantI8TupleU16, VariantI8TupleU8, VariantNumType,
    VariantVariant, variant, variant_2,
};
use crate::lib::vector::vector;
use crate::src::base::bounded_page_allocator::BoundedPageAllocator;
use crate::src::base::flags::Flags;
use crate::src::base::small_map::SmallMapIteratorI32Pair;
use crate::src::base::strong_alias::{ByteSize, SharedFlag};
use crate::src::codegen::source_position_table::PositionTableEntry;
use crate::src::common::globals::VariableAllocationInfo;
use crate::src::common::simd128::Simd128;
use crate::src::compiler::backend::instruction::{CompareOperandModuloType, InstructionOperand};
use crate::src::copies::lib::tuple::TupleBool;
use crate::src::copies::lib::utility::{IN_PLACE_INDEX_0, IN_PLACE_INDEX_1, IN_PLACE_INDEX_2, IN_PLACE_INDEX_3};
use crate::src::handles::handles::{Handle, Handle_2};
use crate::src::maglev::maglev_kna_map::KnaMap_2;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::{Boolean, Null, True, Undefined};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::union::Number;
use crate::src::torque::source_positions::LineAndColumn;
use crate::src::utils::allocation::VirtualMemory;
use crate::src::utils::boxed_float::Float32;
use crate::src::wasm::value_type::{CanonicalTypeIndex, IndependentValueType, Nullability, ValueType};
use crate::src::wasm::wasm_opcodes::WasmOpcode;
use crate::test_::unittests::compiler::gap_resolver_unittest::InterpreterStateKey;
use crate::test_::unittests::compiler::turboshaft::reducer_test::CapturedOperation;
use crate::test_::unittests::copies::lib::tuple::{
    TupleCopyableAny, TupleCopyableAnyCopyableAny, TupleElementOfImplCorpusTypeCopyableAny,
    TupleElementOfImplCorpusTypeTuple, TupleElementOfImplCorpusTypeU8, TupleElementOfImplCorpusTypeVariant,
    TupleElementOfImplCorpusTypeVariantVariant, TupleF64, TupleI32Set, TupleI32VectorI32, TupleI8, TupleModule,
    TupleModuleGraphSpec, TupleStringBasicStringCopyableAny, TupleStringBasicStringI8, TupleStringBasicStringString,
    TupleU8ElementOfImplCorpusType, TupleU8Tuple, TupleVariant, TupleWasmOpcode,
};
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::HasSubstrMatcher;
use crate::test_::unittests::interpreter::source_position_matcher::PositionTableEntryComparer;
use crate::test_::unittests::wasm::simd_cross_compiler_determinism_fuzztest::{FuzzBinopOp, FuzzExtMulPairwiseTree};
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::{
    ArrayType, FieldType, FunctionType, Module, NumType, RecursionGroup, RefType, StructType, SubType, ValType,
};
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain::Domain;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImplCorpusType;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_grammar_impl::ASTNode;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::regexp_dfa::{RegexpDFAEdge, StateTransition};
use crate::third_party::fuzztest::src::fuzztest::internal::runtime::FuzzTestFuzzerImplInput;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::PolymorphicMatcher;
use crate::third_party::re2::src::re2::prefilter::LengthThenLex;
use crate::third_party::re2::src::re2::regexp::{Regexp, RuneRange, RuneRangeLess};
use rt::{Place as _, Ptr, Text as _};

impl __default_three_way_comparator<f32> {
    #[inline]
    pub unsafe fn call(__lhs: f32, __rhs: f32) -> i32 {
        if __lhs < __rhs {
            return -1;
        }
        if __lhs > __rhs {
            return 1;
        }
        0
    }
}

impl __default_three_way_comparator<i64> {
    #[inline]
    pub unsafe fn call(__lhs: i64, __rhs: i64) -> i32 {
        if __lhs < __rhs {
            return -1;
        }
        if __lhs > __rhs {
            return 1;
        }
        0
    }
}

impl __default_three_way_comparator<i16> {
    #[inline]
    pub unsafe fn call(__lhs: i16, __rhs: i16) -> i32 {
        if __lhs < __rhs {
            return -1;
        }
        if __lhs > __rhs {
            return 1;
        }
        0
    }
}

impl __default_three_way_comparator<i8> {
    #[inline]
    pub unsafe fn call(__lhs: i8, __rhs: i8) -> i32 {
        if __lhs < __rhs {
            return -1;
        }
        if __lhs > __rhs {
            return 1;
        }
        0
    }
}

impl __default_three_way_comparator<u64> {
    #[inline]
    pub unsafe fn call(__lhs: u64, __rhs: u64) -> i32 {
        if __lhs < __rhs {
            return -1;
        }
        if __lhs > __rhs {
            return 1;
        }
        0
    }
}

pub const IN_PLACE_TYPE_VALUE: in_place_type_t<Value> = in_place_type_t::<Value> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_BOOL: in_place_type_t<bool> = in_place_type_t::<bool> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_I8: in_place_type_t<i8> = in_place_type_t::<i8> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_F64: in_place_type_t<f64> = in_place_type_t::<f64> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_VALUE_DOMAIN: in_place_type_t<Domain<Value>> =
    in_place_type_t::<Domain<Value>> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_COPYABLE_ANY: in_place_type_t<CopyableAny> =
    in_place_type_t::<CopyableAny> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_ELEMENT_OF_IMPL_CORPUS_TYPE: in_place_type_t<ElementOfImplCorpusType> =
    in_place_type_t::<ElementOfImplCorpusType> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_AST_NODE: in_place_type_t<ASTNode> = in_place_type_t::<ASTNode> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_I32: in_place_type_t<i32> = in_place_type_t::<i32> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_I32_ARRAY: in_place_type_t<array<i32, 4>> =
    in_place_type_t::<array<i32, 4>> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_U8_ARRAY: in_place_type_t<array<u8, 16>> =
    in_place_type_t::<array<u8, 16>> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_SIMD128_ARRAY: in_place_type_t<array<Simd128, 2>> =
    in_place_type_t::<array<Simd128, 2>> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_SIMD128_ARRAY_2: in_place_type_t<array<Simd128, 3>> =
    in_place_type_t::<array<Simd128, 3>> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_SIMD128_ARRAY_3: in_place_type_t<array<Simd128, 4>> =
    in_place_type_t::<array<Simd128, 4>> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_COPYABLE_ANY_LIST: in_place_type_t<list<CopyableAny, allocator<CopyableAny>>> =
    in_place_type_t::<list<CopyableAny, allocator<CopyableAny>>> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_ELEMENT_OF_IMPL_CORPUS_TYPE_LIST: in_place_type_t<
    list<ElementOfImplCorpusType, allocator<usize>>,
> = in_place_type_t::<list<ElementOfImplCorpusType, allocator<usize>>> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_I32_LIST: in_place_type_t<list<i32, allocator<i32>>> =
    in_place_type_t::<list<i32, allocator<i32>>> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_I8_LIST_TUPLE: in_place_type_t<list<TupleI8, allocator<TupleI8>>> =
    in_place_type_t::<list<TupleI8, allocator<TupleI8>>> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_LIST: in_place_type_t<ListElementOfImplCorpusType> =
    in_place_type_t::<ListElementOfImplCorpusType> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_LIST_2: in_place_type_t<
    list<TupleElementOfImplCorpusTypeU8, allocator<TupleElementOfImplCorpusTypeU8>>,
> = in_place_type_t::<list<TupleElementOfImplCorpusTypeU8, allocator<TupleElementOfImplCorpusTypeU8>>> {
    _empty: 0,
    _of: PhantomData,
};

pub const IN_PLACE_TYPE_U8_LIST_TUPLE: in_place_type_t<list<TupleU8ListU8, allocator<TupleU8ListU8>>> =
    in_place_type_t::<list<TupleU8ListU8, allocator<TupleU8ListU8>>> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_STRING_LIST: in_place_type_t<
    list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>,
> = in_place_type_t::<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>> {
    _empty: 0,
    _of: PhantomData,
};

pub const IN_PLACE_TYPE_I8_LIST_VARIANT: in_place_type_t<list<TupleI8Variant, allocator<TupleI8Variant>>> =
    in_place_type_t::<list<TupleI8Variant, allocator<TupleI8Variant>>> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_VARIANT_3: in_place_type_t<
    list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>,
> = in_place_type_t::<list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>> {
    _empty: 0,
    _of: PhantomData,
};

pub const IN_PLACE_TYPE_VARIANT_TUPLE: in_place_type_t<
    list<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>,
> = in_place_type_t::<
    list<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>,
> {
    _empty: 0,
    _of: PhantomData,
};

pub const IN_PLACE_TYPE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_VARIANT_8: in_place_type_t<
    list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>,
> = in_place_type_t::<
    list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>,
> {
    _empty: 0,
    _of: PhantomData,
};

pub const IN_PLACE_TYPE_U8_LIST: in_place_type_t<
    list<TupleU8ElementOfImplCorpusType, allocator<TupleU8ElementOfImplCorpusType>>,
> = in_place_type_t::<list<TupleU8ElementOfImplCorpusType, allocator<TupleU8ElementOfImplCorpusType>>> {
    _empty: 0,
    _of: PhantomData,
};

pub const IN_PLACE_TYPE_TUPLE_VARIANT_LIST: in_place_type_t<list<VariantVariant, allocator<VariantVariant>>> =
    in_place_type_t::<list<VariantVariant, allocator<VariantVariant>>> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_STRING_MAP: in_place_type_t<MapValueString> =
    in_place_type_t::<MapValueString> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_STRING_PAIR: in_place_type_t<pair<string, Value>> =
    in_place_type_t::<pair<string, Value>> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_I32_SET: in_place_type_t<SetI32AllocatorI32> =
    in_place_type_t::<SetI32AllocatorI32> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_STRING_BASIC_STRING: in_place_type_t<string> =
    in_place_type_t::<string> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_BOOL_TUPLE: in_place_type_t<TupleBool> =
    in_place_type_t::<TupleBool> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_I8_TUPLE_TUPLE: in_place_type_t<TupleI8> =
    in_place_type_t::<TupleI8> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_F64_TUPLE: in_place_type_t<TupleF64> =
    in_place_type_t::<TupleF64> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_COPYABLE_ANY_TUPLE: InPlaceTypeTCopyableAnyTuple =
    InPlaceTypeTCopyableAnyTuple { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_COPYABLE_ANY_TUPLE_2: in_place_type_t<tuple<CopyableAny, CopyableAny, CopyableAny>> =
    in_place_type_t::<tuple<CopyableAny, CopyableAny, CopyableAny>> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_COPYABLE_ANY_TUPLE_3: in_place_type_t<TupleCopyableAnyCopyableAny> =
    in_place_type_t::<TupleCopyableAnyCopyableAny> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_COPYABLE_ANY_TUPLE_4: in_place_type_t<TupleCopyableAny> =
    in_place_type_t::<TupleCopyableAny> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE: in_place_type_t<
    tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny>,
> = in_place_type_t::<tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny>> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_2: in_place_type_t<TupleElementOfImplCorpusTypeCopyableAny> =
    in_place_type_t::<TupleElementOfImplCorpusTypeCopyableAny> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_3: InPlaceTypeTElementOfImplCorpusTypeTupleCopyableAny =
    InPlaceTypeTElementOfImplCorpusTypeTupleCopyableAny { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_4: in_place_type_t<
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
> = in_place_type_t::<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_5: in_place_type_t<
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2,
> = in_place_type_t::<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_6:
    InPlaceTypeTElementOfImplCorpusTypeTupleElementOfImplCorpusType =
    InPlaceTypeTElementOfImplCorpusTypeTupleElementOfImplCorpusType { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_7: in_place_type_t<
    tuple_13<ElementOfImplCorpusType, u8, bool>,
> = in_place_type_t::<tuple_13<ElementOfImplCorpusType, u8, bool>> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_8: in_place_type_t<
    tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>,
> = in_place_type_t::<tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_9: in_place_type_t<
    TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
> = in_place_type_t::<TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_10: in_place_type_t<TupleElementOfImplCorpusTypeU8> =
    in_place_type_t::<TupleElementOfImplCorpusTypeU8> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_11: in_place_type_t<tuple_1_3> =
    in_place_type_t::<tuple_1_3> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_AST_NODE_TUPLE: in_place_type_t<tuple<ASTNode, CopyableAny, CopyableAny>> =
    in_place_type_t::<tuple<ASTNode, CopyableAny, CopyableAny>> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_I32_TUPLE: in_place_type_t<tuple<i32, i32, tuple_1_2>> =
    in_place_type_t::<tuple<i32, i32, tuple_1_2>> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_I32_TUPLE_2: in_place_type_t<TupleI32I32U8Allocator> =
    in_place_type_t::<TupleI32I32U8Allocator> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_I32_TUPLE_3: in_place_type_t<TupleI32I32U8> =
    in_place_type_t::<TupleI32I32U8> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_I32_TUPLE_4: in_place_type_t<tuple_1_2> =
    in_place_type_t::<tuple_1_2> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_I32_ARRAY_TUPLE: in_place_type_t<TupleArray<array<i32, 4>>> =
    in_place_type_t::<TupleArray<array<i32, 4>>> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_SIMD128_TUPLE: in_place_type_t<TupleSimd128ArraySimd128> =
    in_place_type_t::<TupleSimd128ArraySimd128> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_COPYABLE_ANY_LIST_TUPLE: InPlaceTypeTCopyableAnyList =
    InPlaceTypeTCopyableAnyList { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_I32_LIST_TUPLE: InPlaceTypeTI32 = InPlaceTypeTI32 { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_U8_TUPLE_LIST_2: in_place_type_t<TupleU8ListTupleU8> =
    in_place_type_t::<TupleU8ListTupleU8> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_STRING_TUPLE_LIST: InPlaceTypeTString = InPlaceTypeTString { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_VARIANT_4: InPlaceTypeTElementOfImplCorpusTypeTupleVariant =
    InPlaceTypeTElementOfImplCorpusTypeTupleVariant { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_TUPLE_LIST: in_place_type_t<TupleVariant> =
    in_place_type_t::<TupleVariant> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_TUPLE_VARIANT_VARIANT: InPlaceTypeTTuple = InPlaceTypeTTuple { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_U8_TUPLE_LIST: in_place_type_t<TupleU8ListU8> =
    in_place_type_t::<TupleU8ListU8> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_VARIANT_LIST: InPlaceTypeTVariant = InPlaceTypeTVariant { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_I32_SET_TUPLE: in_place_type_t<TupleI32Set> =
    in_place_type_t::<TupleI32Set> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_STRING_TUPLE: in_place_type_t<TupleStringBasicStringCopyableAny> =
    in_place_type_t::<TupleStringBasicStringCopyableAny> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_STRING_TUPLE_2: in_place_type_t<TupleStringBasicStringString> =
    in_place_type_t::<TupleStringBasicStringString> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_STRING_TUPLE_3: in_place_type_t<TupleStringBasicStringFlagsU8> =
    in_place_type_t::<TupleStringBasicStringFlagsU8> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_STRING_TUPLE_4: in_place_type_t<TupleStringBasicStringFlagsU16> =
    in_place_type_t::<TupleStringBasicStringFlagsU16> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_STRING_TUPLE_5: in_place_type_t<TupleStringBasicStringI8> =
    in_place_type_t::<TupleStringBasicStringI8> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_COPYABLE_ANY_TUPLE_TUPLE: in_place_type_t<TupleCopyableAnyTupleCopyableAny> =
    in_place_type_t::<TupleCopyableAnyTupleCopyableAny> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_COPYABLE_ANY_TUPLE_TUPLE_2: in_place_type_t<TupleTuple<TupleCopyableAny>> =
    in_place_type_t::<TupleTuple<TupleCopyableAny>> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_TUPLE: in_place_type_t<TupleTuple<tuple_1_3>> =
    in_place_type_t::<TupleTuple<tuple_1_3>> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_U8_TUPLE_TUPLE: in_place_type_t<TupleU8Tuple> =
    in_place_type_t::<TupleU8Tuple> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_VARIANT_9: in_place_type_t<
    TupleElementOfImplCorpusTypeTuple,
> = in_place_type_t::<TupleElementOfImplCorpusTypeTuple> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_I8_TUPLE_VARIANT: in_place_type_t<TupleI8Variant> =
    in_place_type_t::<TupleI8Variant> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_ELEMENT_OF_IMPL_CORPUS_TYPE_VARIANT_TUPLE: in_place_type_t<
    crate::lib::tuple::TupleElementOfImplCorpusTypeVariant,
> = in_place_type_t::<crate::lib::tuple::TupleElementOfImplCorpusTypeVariant> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_VARIANT_2: in_place_type_t<
    TupleElementOfImplCorpusTypeVariant,
> = in_place_type_t::<TupleElementOfImplCorpusTypeVariant> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_TUPLE_VARIANT_LIST_2: in_place_type_t<TupleElementOfImplCorpusTypeVariantList> =
    in_place_type_t::<TupleElementOfImplCorpusTypeVariantList> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_VARIANT_7: in_place_type_t<
    TupleElementOfImplCorpusTypeVariantVariant,
> = in_place_type_t::<TupleElementOfImplCorpusTypeVariantVariant> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_FLAG_TUPLE: in_place_type_t<TupleFlagVariant> =
    in_place_type_t::<TupleFlagVariant> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_I32_VECTOR_TUPLE: in_place_type_t<TupleI32VectorI32> =
    in_place_type_t::<TupleI32VectorI32> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_MODULE_TUPLE: in_place_type_t<TupleModule> =
    in_place_type_t::<TupleModule> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_U8_TUPLE: in_place_type_t<TupleU8ElementOfImplCorpusType> =
    in_place_type_t::<TupleU8ElementOfImplCorpusType> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_U32_TUPLE: in_place_type_t<tuple_1_4> =
    in_place_type_t::<tuple_1_4> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_MODULE_GRAPH_SPEC_TUPLE: in_place_type_t<TupleModuleGraphSpec> =
    in_place_type_t::<TupleModuleGraphSpec> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_WASM_OPCODE_TUPLE: in_place_type_t<TupleWasmOpcodeBoolSimd128> =
    in_place_type_t::<TupleWasmOpcodeBoolSimd128> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_WASM_OPCODE_TUPLE_2: in_place_type_t<tuple<WasmOpcode, Float32, Float32>> =
    in_place_type_t::<tuple<WasmOpcode, Float32, Float32>> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_WASM_OPCODE_TUPLE_3: in_place_type_t<TupleWasmOpcode> =
    in_place_type_t::<TupleWasmOpcode> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_WASM_OPCODE_TUPLE_4: in_place_type_t<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp> =
    in_place_type_t::<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_WASM_OPCODE_TUPLE_5: in_place_type_t<TupleWasmOpcodeSimd128Simd128> =
    in_place_type_t::<TupleWasmOpcodeSimd128Simd128> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_WASM_OPCODE_TUPLE_6: in_place_type_t<TupleWasmOpcodeWasmOpcodeSimd128> =
    in_place_type_t::<TupleWasmOpcodeWasmOpcodeSimd128> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_I8_VARIANT: InPlaceTypeTI8 = InPlaceTypeTI8 { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_COPYABLE_ANY_VARIANT: in_place_type_t<VariantCopyableAny> =
    in_place_type_t::<VariantCopyableAny> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_COPYABLE_ANY_VARIANT_2: in_place_type_t<variant<TraitsString, CopyConstructorStringTuple>> =
    in_place_type_t::<variant<TraitsString, CopyConstructorStringTuple>> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_ELEMENT_OF_IMPL_CORPUS_TYPE_VARIANT: in_place_type_t<
    variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>,
> = in_place_type_t::<variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>> {
    _empty: 0,
    _of: PhantomData,
};

pub const IN_PLACE_TYPE_ELEMENT_OF_IMPL_CORPUS_TYPE_VARIANT_2: InPlaceTypeTElementOfImplCorpusTypeVariantI32 =
    InPlaceTypeTElementOfImplCorpusTypeVariantI32 { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_ELEMENT_OF_IMPL_CORPUS_TYPE_VARIANT_3: in_place_type_t<VariantI8TupleU8> =
    in_place_type_t::<VariantI8TupleU8> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_ELEMENT_OF_IMPL_CORPUS_TYPE_VARIANT_4: in_place_type_t<VariantI8TupleU16> =
    in_place_type_t::<VariantI8TupleU16> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_ELEMENT_OF_IMPL_CORPUS_TYPE_VARIANT_5: InPlaceTypeTElementOfImplCorpusTypeVariantU32 =
    InPlaceTypeTElementOfImplCorpusTypeVariantU32 { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_VARIANT: in_place_type_t<
    variant_2<8, CopyAssignmentElementOfImplCorpusType>,
> = in_place_type_t::<variant_2<8, CopyAssignmentElementOfImplCorpusType>> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_VARIANT_5: in_place_type_t<VariantElementOfImplCorpusType> =
    in_place_type_t::<VariantElementOfImplCorpusType> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_LIST: in_place_type_t<VariantVariant> =
    in_place_type_t::<VariantVariant> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_VARIANT_6: in_place_type_t<
    variant_2<8, CopyAssignmentElementOfImplCorpusTypeTuple>,
> = in_place_type_t::<variant_2<8, CopyAssignmentElementOfImplCorpusTypeTuple>> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_FLAG_VARIANT: InPlaceTypeTFlag = InPlaceTypeTFlag { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_GENERIC_KIND_VARIANT: InPlaceTypeTGenericKind =
    InPlaceTypeTGenericKind { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_FUNCTION_TYPE_VARIANT: in_place_type_t<variant_2<8, CopyAssignmentArrayType>> =
    in_place_type_t::<variant_2<8, CopyAssignmentArrayType>> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_NUM_TYPE_VARIANT: in_place_type_t<VariantNumType> =
    in_place_type_t::<VariantNumType> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_VALUE_VECTOR: in_place_type_t<vector<Value, allocator<Value>>> =
    in_place_type_t::<vector<Value, allocator<Value>>> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_REGEXP_DFA_EDGE: in_place_type_t<vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>> =
    in_place_type_t::<vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_I32_VECTOR: in_place_type_t<vector<i32, allocator<i32>>> =
    in_place_type_t::<vector<i32, allocator<i32>>> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_U8_VECTOR: in_place_type_t<vector<u8, allocator<u8>>> =
    in_place_type_t::<vector<u8, allocator<u8>>> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_U16_VECTOR: in_place_type_t<vector<u16, allocator<u16>>> =
    in_place_type_t::<vector<u16, allocator<u16>>> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_DRIVER_ACTION_SPEC_VECTOR: in_place_type_t<
    vector<DriverActionSpec, allocator<DriverActionSpec>>,
> = in_place_type_t::<vector<DriverActionSpec, allocator<DriverActionSpec>>> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_EDGE_SPEC_VECTOR: in_place_type_t<vector<EdgeSpec, allocator<EdgeSpec>>> =
    in_place_type_t::<vector<EdgeSpec, allocator<EdgeSpec>>> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_SOURCE_MODULE_SPEC_VECTOR: in_place_type_t<
    vector<SourceModuleSpec, allocator<SourceModuleSpec>>,
> = in_place_type_t::<vector<SourceModuleSpec, allocator<SourceModuleSpec>>> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_STMT_SPEC_VECTOR: in_place_type_t<vector<StmtSpec, allocator<StmtSpec>>> =
    in_place_type_t::<vector<StmtSpec, allocator<StmtSpec>>> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_SYNTHETIC_MODULE_KIND_VECTOR: in_place_type_t<
    vector<SyntheticModuleKind, allocator<SyntheticModuleKind>>,
> = in_place_type_t::<vector<SyntheticModuleKind, allocator<SyntheticModuleKind>>> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_FUZZ_BINOP_OP_VECTOR: in_place_type_t<vector<FuzzBinopOp, allocator<FuzzBinopOp>>> =
    in_place_type_t::<vector<FuzzBinopOp, allocator<FuzzBinopOp>>> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_FIELD_TYPE_VECTOR: in_place_type_t<vector<FieldType, allocator<FieldType>>> =
    in_place_type_t::<vector<FieldType, allocator<FieldType>>> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_MODULE_VECTOR: in_place_type_t<vector<Module, allocator<Module>>> =
    in_place_type_t::<vector<Module, allocator<Module>>> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_RECURSION_GROUP_VECTOR: in_place_type_t<vector<RecursionGroup, allocator<RecursionGroup>>> =
    in_place_type_t::<vector<RecursionGroup, allocator<RecursionGroup>>> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_SUB_TYPE_VECTOR: in_place_type_t<vector<SubType, allocator<SubType>>> =
    in_place_type_t::<vector<SubType, allocator<SubType>>> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_VAL_TYPE_VECTOR: in_place_type_t<vector<ValType, allocator<ValType>>> =
    in_place_type_t::<vector<ValType, allocator<ValType>>> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_U8: in_place_type_t<u8> = in_place_type_t::<u8> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_U32: in_place_type_t<u32> = in_place_type_t::<u32> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_U16: in_place_type_t<u16> = in_place_type_t::<u16> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_DEFAULT_EXPORT_KIND: in_place_type_t<DefaultExportKind> =
    in_place_type_t::<DefaultExportKind> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_DRIVER_ACTION_KIND: in_place_type_t<DriverActionKind> =
    in_place_type_t::<DriverActionKind> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_DRIVER_ACTION_SPEC: in_place_type_t<DriverActionSpec> =
    in_place_type_t::<DriverActionSpec> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_EDGE_KIND: in_place_type_t<EdgeKind> =
    in_place_type_t::<EdgeKind> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_EDGE_SPEC: in_place_type_t<EdgeSpec> =
    in_place_type_t::<EdgeSpec> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_MODULE_GRAPH_SPEC: in_place_type_t<ModuleGraphSpec> =
    in_place_type_t::<ModuleGraphSpec> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_OP_KIND: in_place_type_t<OpKind> = in_place_type_t::<OpKind> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_SOURCE_MODULE_SPEC: in_place_type_t<SourceModuleSpec> =
    in_place_type_t::<SourceModuleSpec> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_STMT_SPEC: in_place_type_t<StmtSpec> =
    in_place_type_t::<StmtSpec> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_SYNTHETIC_MODULE_KIND: in_place_type_t<SyntheticModuleKind> =
    in_place_type_t::<SyntheticModuleKind> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_THEN_EXPORT_SPEC: in_place_type_t<ThenExportSpec> =
    in_place_type_t::<ThenExportSpec> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_THEN_SETTLE_KIND: in_place_type_t<ThenSettleKind> =
    in_place_type_t::<ThenSettleKind> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_WRAPPER_KIND: in_place_type_t<WrapperKind> =
    in_place_type_t::<WrapperKind> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_FLAGS: in_place_type_t<Flags<i32, i32, i32>> =
    in_place_type_t::<Flags<i32, i32, i32>> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_SHARED_FLAG: in_place_type_t<SharedFlag> =
    in_place_type_t::<SharedFlag> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_FLOAT32: in_place_type_t<Float32> = in_place_type_t::<Float32> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_SIMD128: in_place_type_t<Simd128> = in_place_type_t::<Simd128> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_FLAG: in_place_type_t<i32> = in_place_type_t::<i32> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_FUZZ_BINOP_OP: in_place_type_t<FuzzBinopOp> =
    in_place_type_t::<FuzzBinopOp> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_FUZZ_EXT_MUL_PAIRWISE_TREE: in_place_type_t<FuzzExtMulPairwiseTree> =
    in_place_type_t::<FuzzExtMulPairwiseTree> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_GENERIC_KIND: in_place_type_t<u32> = in_place_type_t::<u32> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_NULLABILITY: in_place_type_t<Nullability> =
    in_place_type_t::<Nullability> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_VALUE_TYPE: in_place_type_t<ValueType> =
    in_place_type_t::<ValueType> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_WASM_OPCODE: in_place_type_t<u32> = in_place_type_t::<u32> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_ARRAY_TYPE: in_place_type_t<ArrayType> =
    in_place_type_t::<ArrayType> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_FIELD_TYPE: in_place_type_t<FieldType> =
    in_place_type_t::<FieldType> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_FUNCTION_TYPE: in_place_type_t<FunctionType> =
    in_place_type_t::<FunctionType> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_MODULE: in_place_type_t<Module> = in_place_type_t::<Module> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_NUM_TYPE: in_place_type_t<NumType> = in_place_type_t::<NumType> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_RECURSION_GROUP: in_place_type_t<RecursionGroup> =
    in_place_type_t::<RecursionGroup> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_REF_TYPE: in_place_type_t<RefType> = in_place_type_t::<RefType> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_STRUCT_TYPE: in_place_type_t<StructType> =
    in_place_type_t::<StructType> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_SUB_TYPE: in_place_type_t<SubType> = in_place_type_t::<SubType> { _empty: 0, _of: PhantomData };

pub const IN_PLACE_TYPE_VAL_TYPE: in_place_type_t<ValType> = in_place_type_t::<ValType> { _empty: 0, _of: PhantomData };

pub static IN_PLACE_INDEX_0_STATIC: rt::Const<in_place_index_t<0>> = rt::Const::new(IN_PLACE_INDEX_0);

pub static IN_PLACE_INDEX_1_STATIC: rt::Const<in_place_index_t<1>> = rt::Const::new(IN_PLACE_INDEX_1);

pub static IN_PLACE_INDEX_2_STATIC: rt::Const<in_place_index_t<2>> = rt::Const::new(IN_PLACE_INDEX_2);

pub static IN_PLACE_INDEX_3_STATIC: rt::Const<in_place_index_t<3>> = rt::Const::new(IN_PLACE_INDEX_3);

pub const IN_PLACE_INDEX: in_place_index_t<4> = in_place_index_t::<4> { _empty: 0 };

#[repr(C)]
#[derive(Clone, Copy)]
pub struct integer_sequence_17 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct integer_sequence_15 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct integer_sequence_14 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct integer_sequence_13 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct integer_sequence_11 {
    pub _empty: u8,
}

impl __lazy_compare_result<LengthThenLex, string> {
    #[inline]
    pub unsafe fn __less(&self) -> bool {
        let result = self.__comp.call(self.__lhs, self.__rhs);
        result
    }

    #[inline]
    pub unsafe fn __greater(&self) -> bool {
        let result = self.__comp.call(self.__rhs, self.__lhs);
        result
    }
}

impl __lazy_compare_result<RuneRangeLess, RuneRange> {
    #[inline]
    pub unsafe fn __less(&self) -> bool {
        let result = self.__comp.call(*self.__lhs, *self.__rhs);
        result
    }

    #[inline]
    pub unsafe fn __greater(&self) -> bool {
        let result = self.__comp.call(*self.__rhs, *self.__lhs);
        result
    }
}

impl __lazy_compare_result<CompareOperandModuloType, InstructionOperand> {
    #[inline]
    pub unsafe fn __less(&self) -> bool {
        let result = self.__comp.call(self.__lhs, self.__rhs);
        result
    }

    #[inline]
    pub unsafe fn __greater(&self) -> bool {
        let result = self.__comp.call(self.__rhs, self.__lhs);
        result
    }
}

impl LazyCompareResultIterationOrder {
    #[inline]
    pub unsafe fn __less(&self) -> bool {
        let result = self.__comp.call(self.__lhs, self.__rhs);
        result
    }

    #[inline]
    pub unsafe fn __greater(&self) -> bool {
        let result = self.__comp.call(self.__rhs, self.__lhs);
        result
    }
}

impl __lazy_compare_result<PositionTableEntryComparer, PositionTableEntry> {
    #[inline]
    pub unsafe fn __less(&self) -> bool {
        let result = self.__comp.call(*self.__lhs, *self.__rhs);
        result
    }

    #[inline]
    pub unsafe fn __greater(&self) -> bool {
        let result = self.__comp.call(*self.__rhs, *self.__lhs);
        result
    }
}

impl pair<string, Global<v8_script::Module>> {
    #[inline]
    pub unsafe fn destroy_module(&self) {
        self.second.destroy();
        self.first.destroy();
    }

    #[inline]
    pub unsafe fn construct_with_u1(&self, __u1: Ptr<string>, __u2: Ptr<Global<v8_script::Module>>) {
        self.m().first = string::new_copy(__u1);
        self.second.construct_move(__u2);
    }
}

impl pair<string, CapturedOperation> {
    #[inline]
    pub unsafe fn destroy_captured_operation(&self) {
        self.second.destroy();
        self.first.destroy();
    }

    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        self.m().first = string::new_copy(other.first.p());
        self.second.construct_move(other.second.p());
    }

    #[inline]
    pub unsafe fn construct_with_u1(&self, __u1: Ptr<string>, __u2: Ptr<CapturedOperation>) {
        self.m().first = string::new_copy(__u1);
        self.second.construct_move(__u2);
    }

    #[inline]
    pub unsafe fn construct_with_piecewise_construct_t(
        &self,
        p1: piecewise_construct_t,
        __first_args: Ptr<tuple_1<Ptr<string>>>,
        __second_args: tuple_0,
        p4: __integer_sequence_0,
        p5: __integer_sequence,
    ) {
        self.m().first = string::new_copy(get_mut_tuple_ref_2(__first_args));
        self.m().second = rt::zeroed!(CapturedOperation);
        self.second.construct();
    }
}

impl PairI32 {
    #[inline]
    pub unsafe fn destroy(&self) { self.second.destroy(); }

    #[inline]
    pub unsafe fn new_move_i32(other: Ptr<Self>) -> Self {
        Self { first: other.first, second: KnaMap_2::<i32, i32, 4, 5>::new_move(other.second.p()) }
    }

    #[inline]
    pub unsafe fn assign_move_i32(&self, __p: Ptr<Self>) -> Ptr<Self> {
        self.m().first = __p.first;
        self.second.assign_move(__p.second.p());
        self.p()
    }
}

impl pair<PolymorphicMatcher<HasSubstrMatcher>, LineAndColumn> {
    #[inline]
    pub unsafe fn destroy(&self) { self.first.destroy(); }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self { first: PolymorphicMatcher::new_copy(other.first.p()), second: other.second }
    }

    #[inline]
    pub unsafe fn with_u1_string_polymorphic_matcher(
        __u1: Ptr<PolymorphicMatcher<HasSubstrMatcher>>,
        __u2: Ptr<LineAndColumn>,
    ) -> Self {
        Self { first: PolymorphicMatcher::new_copy(__u1), second: *__u2 }
    }
}

impl PairVirtualMemory {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.second.destroy::<(), (), (), ()>();
        self.first.destroy();
    }

    #[inline]
    pub unsafe fn construct_with_u1(
        &self,
        __u1: Ptr<VirtualMemory>,
        __u2: Ptr<unique_ptr<BoundedPageAllocator, default_delete<BoundedPageAllocator>>>,
    ) {
        self.first.construct_move(__u1);
        self.m().second = unique_ptr::new_move(__u2);
    }
}

impl PairI32Vector {
    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self { first: vector::new_copy(other.first.p()), second: vector::new_copy(other.second.p()) }
    }
}

impl pair<string, Value> {
    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        self.m().first = string::new_move(other.first.p());
        construct_move_value(self.second.p().raw(), other.second.p().raw());
    }

    #[inline]
    pub unsafe fn construct_with_u1(&self, __u1: Ptr<string>, __u2: Ptr<Value>) {
        self.m().first = string::new_move(__u1);
        construct_move_value(self.second.p().raw(), __u2.raw());
    }

    #[inline]
    pub unsafe fn construct_from_string(&self, __p: Ptr<pair<string, Value>>) {
        self.m().first = string::new_copy(__p.first.p());
        construct_copy_value(self.second.p().raw(), __p.second.p().raw());
    }

    #[inline]
    pub unsafe fn construct_from_pair(&self, __p: Ptr<pair<string, Value>>) {
        self.m().first = string::new_move(__p.first.p());
        construct_move_value(self.second.p().raw(), __p.second.p().raw());
    }
}

impl pair<SmallMapIteratorI32Pair, bool> {
    #[inline]
    pub unsafe fn new_small_map_iterator() -> Self { Self { first: SmallMapIteratorI32Pair::new(), second: false } }
}

impl PairStringBasicStringCrashKeyStoreEntry {
    #[inline]
    pub unsafe fn with_u1_string_const(__u1: Ptr<i8>, __u2: Ptr<Ptr<rt::c_void>>) -> Self {
        Self {
            first: string::with_value(__u1, rt::zeroed!(allocator<i8>)),
            second: unique_ptr::from_ptrrtcvoid(Ptr::null()),
        }
    }
}

impl pair<ValueType, bool> {
    #[inline]
    pub unsafe fn with_u1_value_type_independent_value_type(__u1: IndependentValueType, __u2: bool) -> Self {
        Self { first: __u1.to_value_type(), second: __u2 }
    }
}

impl pair<Option<unsafe fn()>, Option<unsafe fn()>> {
    #[inline]
    pub unsafe fn with_u1_fn(__u1: Ptr<Ptr<rt::c_void>>, __u2: Ptr<Ptr<rt::c_void>>) -> Self {
        Self { first: None, second: None }
    }
}

impl pair<Ptr<i8>, Handle<Object>> {
    #[inline]
    pub unsafe fn from_pair(__p: pair<Ptr<i8>, Handle_2<Boolean>>) -> Self {
        Self { first: __p.first, second: Handle::from_handle(__p.second) }
    }

    #[inline]
    pub unsafe fn from_pair_heap_number(__p: pair<Ptr<i8>, Handle_2<HeapNumber>>) -> Self {
        Self { first: __p.first, second: Handle::from_handle(__p.second) }
    }

    #[inline]
    pub unsafe fn from_pair_null(__p: pair<Ptr<i8>, Handle_2<Null>>) -> Self {
        Self { first: __p.first, second: Handle::from_handle(__p.second) }
    }

    #[inline]
    pub unsafe fn from_pair_smi(__p: pair<Ptr<i8>, Handle<Smi>>) -> Self {
        Self { first: __p.first, second: Handle::from_handle_smi(__p.second) }
    }

    #[inline]
    pub unsafe fn from_pair_string(__p: pair<Ptr<i8>, Handle_2<String>>) -> Self {
        Self { first: __p.first, second: Handle::from_handle(__p.second) }
    }

    #[inline]
    pub unsafe fn from_pair_true(__p: pair<Ptr<i8>, Handle_2<True>>) -> Self {
        Self { first: __p.first, second: Handle::from_handle(__p.second) }
    }

    #[inline]
    pub unsafe fn from_pair_undefined(__p: pair<Ptr<i8>, Handle_2<Undefined>>) -> Self {
        Self { first: __p.first, second: Handle::from_handle(__p.second) }
    }

    #[inline]
    pub unsafe fn from_pair_number(__p: pair<Ptr<i8>, Handle<Number>>) -> Self {
        Self { first: __p.first, second: Handle::from_handle_number(__p.second) }
    }
}

impl pair<string, Handle<Object>> {
    #[inline]
    pub unsafe fn from_pair(__p: Ptr<pair<Ptr<i8>, Handle<Smi>>>) -> Self {
        Self {
            first: string::with_value(__p.first, rt::zeroed!(allocator<i8>)),
            second: Handle::from_handle_smi(__p.second),
        }
    }

    #[inline]
    pub unsafe fn from_pair_smi(__p: Ptr<pair<string, Handle<Smi>>>) -> Self {
        Self { first: string::new_move(__p.first.p()), second: Handle::from_handle_smi(__p.second) }
    }
}

impl rt::Destroy for pair<string, i32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<string, i32>) { pair::<string, i32>::destroy(&*this) }
}

impl rt::Destroy for pair<usize, string> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<usize, string>) { pair::<usize, string>::destroy_2(&*this) }
}

impl rt::Destroy for pair<CrashKeyId, string> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<CrashKeyId, string>) { pair::<CrashKeyId, string>::destroy_2(&*this) }
}

impl rt::Destroy for PairU8SpanTestObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut PairU8SpanTestObject) { PairU8SpanTestObject::destroy_2(&*this) }
}

impl rt::Destroy for pair<string, Value> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<string, Value>) { pair::<string, Value>::destroy_2(&*this) }
}

impl rt::Destroy for pair<string, Ptr<Regexp>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<string, Ptr<Regexp>>) { pair::<string, Ptr<Regexp>>::destroy(&*this) }
}

impl rt::Destroy for pair<string, ByteSize> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<string, ByteSize>) { pair::<string, ByteSize>::destroy(&*this) }
}

impl rt::Destroy for pair<string, Handle<Object>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<string, Handle<Object>>) { pair::<string, Handle<Object>>::destroy(&*this) }
}

impl rt::Destroy for pair<string, Handle<Smi>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<string, Handle<Smi>>) { pair::<string, Handle<Smi>>::destroy(&*this) }
}

impl rt::Destroy for pair<string, CanonicalTypeIndex> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<string, CanonicalTypeIndex>) {
        pair::<string, CanonicalTypeIndex>::destroy(&*this)
    }
}

impl rt::Destroy for PairMaglevCompilationInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut PairMaglevCompilationInfo) { PairMaglevCompilationInfo::destroy(&*this) }
}

impl rt::Destroy for PairI32Vector {
    #[inline(always)]
    unsafe fn destroy(this: *mut PairI32Vector) { PairI32Vector::destroy(&*this) }
}

impl rt::Destroy for PairI8Vector {
    #[inline(always)]
    unsafe fn destroy(this: *mut PairI8Vector) { PairI8Vector::destroy(&*this) }
}

impl rt::Destroy for pair<PolymorphicMatcher<HasSubstrMatcher>, LineAndColumn> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<PolymorphicMatcher<HasSubstrMatcher>, LineAndColumn>) {
        pair::<PolymorphicMatcher<HasSubstrMatcher>, LineAndColumn>::destroy(&*this)
    }
}

impl rt::Destroy for pair<Local<Promise>, shared_ptr<WasmStreaming>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<Local<Promise>, shared_ptr<WasmStreaming>>) {
        pair::<Local<Promise>, shared_ptr<WasmStreaming>>::destroy_2(&*this)
    }
}

impl rt::Destroy for PairVirtualMemory {
    #[inline(always)]
    unsafe fn destroy(this: *mut PairVirtualMemory) { PairVirtualMemory::destroy(&*this) }
}

// [pairs.spec], specialized algorithms

#[inline]
pub unsafe fn eq_i32(__x: pair<i32, pair<i32, i32>>, __y: pair<i32, pair<i32, i32>>) -> bool {
    __x.first == __y.first && eq_2(__x.second, __y.second)
}

#[inline]
pub unsafe fn eq_use_counter_feature(__x: pair<UseCounterFeature, i32>, __y: pair<UseCounterFeature, i32>) -> bool {
    __x.first == __y.first && __x.second == __y.second
}

#[inline]
pub unsafe fn eq_interpreter_state_key(
    __x: Ptr<pair<InterpreterStateKey, InterpreterStateKey>>,
    __y: Ptr<pair<InterpreterStateKey, InterpreterStateKey>>,
) -> bool {
    __x.first.eq(__y.first) && __x.second.eq(__y.second)
}

#[inline]
pub unsafe fn eq_u32(__x: pair<u32, u8>, __y: pair<u32, u8>) -> bool {
    __x.first == __y.first && __x.second == __y.second
}

#[inline]
pub unsafe fn eq_variable_allocation_info(
    __x: pair<VariableAllocationInfo, i32>,
    __y: pair<VariableAllocationInfo, i32>,
) -> bool {
    __x.first == __y.first && __x.second == __y.second
}

#[inline]
pub unsafe fn swap_fuzz_test_fuzzer_impl_input(__x: Ptr<FuzzTestFuzzerImplInput>, __y: Ptr<FuzzTestFuzzerImplInput>) {
    rt::scoped!(FuzzTestFuzzerImplInput, t = FuzzTestFuzzerImplInput::new_move(__x));
    __x.assign_move(__y);
    __y.assign_move(t.p());
}

#[inline]
pub unsafe fn swap_state_transition(__x: Ptr<StateTransition>, __y: Ptr<StateTransition>) {
    rt::scoped!(StateTransition, t = StateTransition::new_move(__x));
    __x.assign_move(__y);
    __y.assign_move(t.p());
}

pub unsafe fn __try_key_extraction_impl(
    p1: __priority_tag_0,
    p2: HashTableEmplaceUniqueClosureStringHashValueTypeI8,
    __without_key: impl Fn(Ptr<pair<Ptr<i8>, bool>>) -> pair<__hash_iterator<Ptr<HashNodeBoolString>>, bool> + Copy,
    __args: Ptr<pair<Ptr<i8>, bool>>,
) -> pair<__hash_iterator<Ptr<HashNodeBoolString>>, bool> {
    __without_key(__args)
}

pub unsafe fn __try_key_extraction_impl_arg_i32(
    p1: __priority_tag_1,
    __with_key: HashTableEmplaceUniqueClosureI32HashValueTypeI32Pair,
    p3: impl Fn(pair<i32, i32>) -> pair<__hash_iterator<Ptr<HashNodeI32I32HashValueType>>, bool> + Copy,
    __arg: Ptr<pair<i32, i32>>,
) -> pair<__hash_iterator<Ptr<HashNodeI32I32HashValueType>>, bool> {
    __with_key.call_i32(__arg.first.p(), __arg)
}

pub unsafe fn __try_key_extraction_impl_arg_string(
    p1: __priority_tag_1,
    __with_key: HashTableEmplaceUniqueClosureStringHashValueTypeStringConst,
    p3: impl Fn(Ptr<pair<string, i32>>) -> pair<__hash_iterator<Ptr<HashNodeI32String>>, bool> + Copy,
    __arg: Ptr<pair<string, i32>>,
) -> pair<__hash_iterator<Ptr<HashNodeI32String>>, bool> {
    __with_key.call_string_hash_value_type(__arg.first.p(), __arg)
}

/// This function tries extracting the given _KeyT from _Args...
/// If it succeeds to extract the key, it calls the `__with_key` function with the extracted key and all of the
/// arguments. Otherwise it calls the `__without_key` function with all of the arguments.
///
/// Both `__with_key` and `__without_key` must take all arguments by reference.
pub unsafe fn __try_key_extraction_i32(
    __with_key: HashTableEmplaceUniqueClosureI32HashValueTypeI32Pair,
    __without_key: impl Fn(pair<i32, i32>) -> pair<__hash_iterator<Ptr<HashNodeI32I32HashValueType>>, bool> + Copy,
    __args: Ptr<pair<i32, i32>>,
) -> pair<__hash_iterator<Ptr<HashNodeI32I32HashValueType>>, bool> {
    __try_key_extraction_impl_arg_i32(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_string(
    __with_key: HashTableEmplaceUniqueClosureStringHashValueTypeStringConst,
    __without_key: impl Fn(Ptr<pair<string, i32>>) -> pair<__hash_iterator<Ptr<HashNodeI32String>>, bool> + Copy,
    __args: Ptr<pair<string, i32>>,
) -> pair<__hash_iterator<Ptr<HashNodeI32String>>, bool> {
    __try_key_extraction_impl_arg_string(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}
