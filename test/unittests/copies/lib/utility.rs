//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__utility/default_three_way_comparator.h, third_party/libc++/src/include/__utility/in_place.h, third_party/libc++/src/include/__utility/integer_sequence.h, third_party/libc++/src/include/__utility/lazy_synth_three_way_comparator.h, third_party/libc++/src/include/__utility/pair.h, third_party/libc++/src/include/__utility/try_key_extraction.h

use crate::experimental::fuzztests::modules_fuzztest::{
    DefaultExportKind, DriverActionKind, DriverActionSpec, EdgeKind, EdgeSpec, ModuleGraphSpec, OpKind,
    SourceModuleSpec, StmtSpec, SyntheticModuleKind, ThenExportSpec, ThenSettleKind, WrapperKind,
};
use crate::imports::{construct_copy_value, construct_move_value};
use crate::include::v8_isolate::UseCounterFeature;
use crate::lib::functional::LessVoid;
use crate::lib::hash_table::{
    HashIteratorUsizeHashValueTypeHashNodePtr, HashTableEmplaceUniqueClosureI32HashValueTypeI32I32,
    HashTableEmplaceUniqueClosureI32HashValueTypeI32I32Const, HashTableEmplaceUniqueClosureI32HashValueTypeI32Pair,
    HashTableEmplaceUniqueClosureI32HashValueTypeI32Pair_2, HashTableEmplaceUniqueClosureUsizeHashValueTypeString,
    HashTableEmplaceUniqueClosureUsizeHashValueTypeString_2,
};
use crate::lib::json::value::Value;
use crate::lib::list::{
    ListCopyableAny, ListElementOfImplCorpusTypeAllocator,
    ListElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusType, ListElementOfImplCorpusTypeTupleAllocatorU8,
    ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
    ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator, ListI32Allocator, ListI8TupleAllocator,
    ListI8VariantTupleAllocator, ListString, ListU8TupleAllocator, ListU8TupleListTupleAllocator, ListVariant,
};
use crate::lib::map::MapValueString;
use crate::lib::memory::{
    UniquePtrBoundedPageAllocator, UniquePtrCrashKeyStoreEntry, UniquePtrMaglevCompilationInfo, allocator,
};
use crate::lib::set::SetI32Allocator;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::tree::{
    TreeEmplaceHintUniqueClosureString, TreeEmplaceHintUniqueClosureString_2,
    TreeEmplaceUniqueClosureI32I32MapValueCompareI32, TreeEmplaceUniqueClosureI32I32MapValueCompareI32_6,
    TreeEmplaceUniqueClosureI32MachineRepresentation, TreeEmplaceUniqueClosureI32MachineRepresentation_2,
    TreeIteratorI32I32ValueType, TreeIteratorI32MachineRepresentation, TreeIteratorValue,
};
use crate::lib::tuple::{
    TupleBoolElementOfImplCorpusType, TupleCopyableAnyASTNode_2, TupleCopyableAnyCopyableAnyCopyableAny_2,
    TupleCopyableAnyCopyableAnyTupleCopyableAny, TupleCopyableAnyCopyableAny_2,
    TupleCopyableAnyElementOfImplCorpusType_2, TupleCopyableAnyStringBasicString, TupleCopyableAnyTupleCopyableAny,
    TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny, TupleElementOfImplCorpusTypeCopyableAny_2,
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeTupleU8,
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeVariant, TupleElementOfImplCorpusTypeElementOfImplCorpusType_3,
    TupleElementOfImplCorpusTypeListU8,
    TupleElementOfImplCorpusTypeTupleVariantTupleVariantTupleElementOfImplCorpusType,
    TupleElementOfImplCorpusTypeU8ElementOfImplCorpusType_2, TupleElementOfImplCorpusTypeU8U8, TupleFlagsFlagsU16,
    TupleFlagsFlagsU8, TupleFloat32_2, TupleFuzzExtMulPairwiseTreeSimd128, TupleI32Array, TupleI32I32Tuple,
    TupleI32U8U8, TupleI32U8U8Allocator, TupleSimd128ArraySimd128, TupleStringBasicStringString,
    TupleWasmOpcodeFuzzBinopOpFuzzBinopOp, TupleWasmOpcodeSimd128Simd128, TupleWasmOpcodeWasmOpcodeSimd128, get_0,
    tuple,
};
use crate::lib::utility::{
    InPlaceTypeTCopyableAnyTuple, InPlaceTypeTCopyableAnyTupleTuple,
    InPlaceTypeTElementOfImplCorpusTypeTupleCopyableAny, InPlaceTypeTElementOfImplCorpusTypeTupleTuple,
    InPlaceTypeTElementOfImplCorpusTypeTupleU8, InPlaceTypeTElementOfImplCorpusTypeTupleVariantTupleListTuple,
    InPlaceTypeTElementOfImplCorpusTypeTupleVariantTupleVariantTuple, InPlaceTypeTI32Array, InPlaceTypeTI32ListTuple,
    InPlaceTypeTI32SetTuple, InPlaceTypeTI32VectorTuple, InPlaceTypeTSharedFlag, InPlaceTypeTSimd128_2,
    InPlaceTypeTSimd128_3, InPlaceTypeTSimd128_4, InPlaceTypeTString, InPlaceTypeTTuple, InPlaceTypeTU8Array,
    InPlaceTypeTU8Tuple, InPlaceTypeTWasmOpcode, IntegerSequence0_3, LazyCompareResultString, PairCrashKeyId,
    PairI32HashValueTypeHashNodePtrHashIterator, PairPromise, PairStrBoolean, PairStrHeapNumber, PairStrNull,
    PairStrObject, PairStrSmi, PairStrString, PairStrTrue, PairStrUndefined, PairStringBasicStringByteSize,
    PairStringBasicStringConstBool, PairStringBasicStringConstCanonicalTypeIndex,
    PairStringBasicStringConstCrashKeyStoreEntry, PairStringBasicStringConstI32, PairStringBasicStringConstValue,
    PairStringBasicStringObject, PairStringBasicStringRegexp, PairStringBasicStringSmi,
    PairStringHasSubstrMatcherPolymorphicMatcher, PairStringViewBasicStringViewStringView, PairU8SpanTestObject,
    PairUsizeConstString, PriorityTag1, __default_three_way_comparator, __lazy_compare_result, in_place_index_t,
    in_place_type_t, pair, piecewise_construct_t,
};
use crate::lib::variant::{
    VariantCopyableAny, VariantCopyableAnyListTuple, VariantElementOfImplCorpusTypeElementOfImplCorpusType,
    VariantElementOfImplCorpusTypeI8, VariantFlag, VariantI32, VariantI8U16, VariantI8U8, VariantStructType,
    VariantTupleListTupleVariantTupleListTuple, VariantTupleVariantTupleVariantTupleListTuple,
    VariantU32ElementOfImplCorpusType, VariantU32GenericKind,
};
use crate::lib::vector::{
    VectorDriverActionSpecAllocator, VectorEdgeSpecAllocator, VectorFieldTypeAllocator, VectorFuzzBinopOpAllocator,
    VectorI32Allocator, VectorI8Allocator, VectorModuleAllocator, VectorRecursionGroupAllocator,
    VectorRegexpDFAEdgeAllocator, VectorSourceModuleSpecAllocator, VectorStmtSpecAllocator, VectorSubTypeAllocator,
    VectorSyntheticModuleKindAllocator, VectorU16Allocator, VectorValTypeAllocator, VectorValueAllocator,
    VectorWasmType,
};
use crate::src::base::flags::FlagsPropertyHandlerFlags;
use crate::src::base::small_map::SmallMapIteratorI32Pair;
use crate::src::codegen::machine_type::MachineRepresentation;
use crate::src::codegen::source_position_table::PositionTableEntry;
use crate::src::common::globals::VariableAllocationInfo;
use crate::src::common::simd128::Simd128;
use crate::src::compiler::backend::instruction::{CompareOperandModuloType, InstructionOperand};
use crate::src::copies::lib::utility::{IN_PLACE_INDEX_0, IN_PLACE_INDEX_1, IN_PLACE_INDEX_2, IN_PLACE_INDEX_3};
use crate::src::handles::handles::{Handle, HandleHeapNumber};
use crate::src::maglev::maglev_graph::Graph;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::{Boolean, Null, True, Undefined};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::union::Union;
use crate::src::utils::allocation::VirtualMemory;
use crate::src::utils::boxed_float::Float32;
use crate::src::wasm::value_type::{IndependentValueType, Nullability, ValueType};
use crate::test_::unittests::compiler::gap_resolver_unittest::InterpreterStateKey;
use crate::test_::unittests::copies::lib::list::ListTuple;
use crate::test_::unittests::copies::lib::variant::{
    VariantElementOfImplCorpusTypeTupleTuple, VariantElementOfImplCorpusTypeVariantTuple, VariantRefType,
};
use crate::test_::unittests::interpreter::source_position_matcher::PositionTableEntryComparer;
use crate::test_::unittests::wasm::run_wasm_simd_unittest::ShuffleKey;
use crate::test_::unittests::wasm::simd_cross_compiler_determinism_fuzztest::{FuzzBinopOp, FuzzExtMulPairwiseTree};
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::{
    ArrayType, FieldType, FunctionType, Module, NumType, RecursionGroup, RefType, StructType, SubType, ValType,
};
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain::Domain;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImplCorpusType;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_grammar_impl::ASTNode;
use crate::third_party::re2::src::re2::regexp::{RuneRange, RuneRangeLess};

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

pub const IN_PLACE_TYPE_VALUE: in_place_type_t<Value> =
    in_place_type_t::<Value> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_BOOL: in_place_type_t<bool> =
    in_place_type_t::<bool> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_I8: in_place_type_t<i8> = in_place_type_t::<i8> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_F64: in_place_type_t<f64> = in_place_type_t::<f64> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_VALUE_DOMAIN: in_place_type_t<Domain<Value>> =
    in_place_type_t::<Domain<Value>> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_COPYABLE_ANY: in_place_type_t<CopyableAny> =
    in_place_type_t::<CopyableAny> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_ELEMENT_OF_IMPL_CORPUS_TYPE: in_place_type_t<ElementOfImplCorpusType> =
    in_place_type_t::<ElementOfImplCorpusType> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_AST_NODE: in_place_type_t<ASTNode> =
    in_place_type_t::<ASTNode> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_I32: in_place_type_t<i32> = in_place_type_t::<i32> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_I32_ARRAY: InPlaceTypeTI32Array =
    InPlaceTypeTI32Array { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_U8_ARRAY: InPlaceTypeTU8Array =
    InPlaceTypeTU8Array { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_SIMD128_ARRAY: InPlaceTypeTSimd128_2 =
    InPlaceTypeTSimd128_2 { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_SIMD128_ARRAY_2: InPlaceTypeTSimd128_3 =
    InPlaceTypeTSimd128_3 { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_SIMD128_ARRAY_3: InPlaceTypeTSimd128_4 =
    InPlaceTypeTSimd128_4 { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_COPYABLE_ANY_LIST: in_place_type_t<ListCopyableAny> =
    in_place_type_t::<ListCopyableAny> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_ELEMENT_OF_IMPL_CORPUS_TYPE_LIST: in_place_type_t<ListElementOfImplCorpusTypeAllocator> =
    in_place_type_t::<ListElementOfImplCorpusTypeAllocator> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_I32_LIST: in_place_type_t<ListI32Allocator> =
    in_place_type_t::<ListI32Allocator> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_I8_TUPLE_LIST: in_place_type_t<ListI8TupleAllocator> =
    in_place_type_t::<ListI8TupleAllocator> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_LIST: in_place_type_t<
    ListElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusType,
> = in_place_type_t::<ListElementOfImplCorpusTypeTupleAllocatorElementOfImplCorpusType> {
    _empty: 0,
    _of: std::marker::PhantomData,
};

pub const IN_PLACE_TYPE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_LIST_2: in_place_type_t<
    ListElementOfImplCorpusTypeTupleAllocatorU8,
> = in_place_type_t::<ListElementOfImplCorpusTypeTupleAllocatorU8> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_U8_TUPLE_LIST_TUPLE_LIST: in_place_type_t<ListU8TupleListTupleAllocator> =
    in_place_type_t::<ListU8TupleListTupleAllocator> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_STRING_TUPLE_LIST: in_place_type_t<ListString> =
    in_place_type_t::<ListString> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_I8_VARIANT_TUPLE_LIST: in_place_type_t<ListI8VariantTupleAllocator> =
    in_place_type_t::<ListI8VariantTupleAllocator> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_VARIANT_TUPLE_LIST: in_place_type_t<
    ListElementOfImplCorpusTypeTupleVariantTupleAllocator,
> = in_place_type_t::<ListElementOfImplCorpusTypeTupleVariantTupleAllocator> {
    _empty: 0,
    _of: std::marker::PhantomData,
};

pub const IN_PLACE_TYPE_VARIANT_TUPLE_LIST_TUPLE_VARIANT_TUPLE_LIST: in_place_type_t<ListVariant> =
    in_place_type_t::<ListVariant> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_VARIANT_TUPLE_VARIANT_TUPLE_LIST: in_place_type_t<
    ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator,
> = in_place_type_t::<ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator> {
    _empty: 0,
    _of: std::marker::PhantomData,
};

pub const IN_PLACE_TYPE_U8_TUPLE_LIST: in_place_type_t<ListU8TupleAllocator> =
    in_place_type_t::<ListU8TupleAllocator> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_TUPLE_VARIANT_TUPLE_LIST_TUPLE_VARIANT_LIST: in_place_type_t<ListTuple> =
    in_place_type_t::<ListTuple> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_STRING_MAP: in_place_type_t<MapValueString> =
    in_place_type_t::<MapValueString> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_STRING_PAIR: in_place_type_t<PairStringBasicStringConstValue> =
    in_place_type_t::<PairStringBasicStringConstValue> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_I32_SET: in_place_type_t<SetI32Allocator> =
    in_place_type_t::<SetI32Allocator> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_STRING_BASIC_STRING: in_place_type_t<basic_string<i8>> =
    in_place_type_t::<basic_string<i8>> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_BOOL_TUPLE: in_place_type_t<tuple<bool>> =
    in_place_type_t::<tuple<bool>> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_I8_TUPLE: in_place_type_t<tuple<i8>> =
    in_place_type_t::<tuple<i8>> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_F64_TUPLE: in_place_type_t<tuple<f64>> =
    in_place_type_t::<tuple<f64>> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_COPYABLE_ANY_TUPLE: in_place_type_t<TupleCopyableAnyCopyableAnyCopyableAny_2> =
    in_place_type_t::<TupleCopyableAnyCopyableAnyCopyableAny_2> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_COPYABLE_ANY_TUPLE_2: in_place_type_t<TupleCopyableAnyCopyableAny_2> =
    in_place_type_t::<TupleCopyableAnyCopyableAny_2> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_COPYABLE_ANY_TUPLE_3: InPlaceTypeTCopyableAnyTuple =
    InPlaceTypeTCopyableAnyTuple { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_COPYABLE_ANY_TUPLE_4: in_place_type_t<tuple<CopyableAny>> =
    in_place_type_t::<tuple<CopyableAny>> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE: in_place_type_t<TupleCopyableAnyElementOfImplCorpusType_2> =
    in_place_type_t::<TupleCopyableAnyElementOfImplCorpusType_2> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_2: InPlaceTypeTElementOfImplCorpusTypeTupleCopyableAny =
    InPlaceTypeTElementOfImplCorpusTypeTupleCopyableAny { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_3: in_place_type_t<
    TupleElementOfImplCorpusTypeCopyableAny_2,
> = in_place_type_t::<TupleElementOfImplCorpusTypeCopyableAny_2> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_4: in_place_type_t<
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
> = in_place_type_t::<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny> {
    _empty: 0,
    _of: std::marker::PhantomData,
};

pub const IN_PLACE_TYPE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_5: in_place_type_t<
    TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
> = in_place_type_t::<TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny> {
    _empty: 0,
    _of: std::marker::PhantomData,
};

pub const IN_PLACE_TYPE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_6: in_place_type_t<
    TupleElementOfImplCorpusTypeU8ElementOfImplCorpusType_2,
> = in_place_type_t::<TupleElementOfImplCorpusTypeU8ElementOfImplCorpusType_2> {
    _empty: 0,
    _of: std::marker::PhantomData,
};

pub const IN_PLACE_TYPE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_7: in_place_type_t<TupleElementOfImplCorpusTypeU8U8> =
    in_place_type_t::<TupleElementOfImplCorpusTypeU8U8> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_8: in_place_type_t<
    TupleElementOfImplCorpusTypeElementOfImplCorpusType_3,
> = in_place_type_t::<TupleElementOfImplCorpusTypeElementOfImplCorpusType_3> {
    _empty: 0,
    _of: std::marker::PhantomData,
};

pub const IN_PLACE_TYPE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_9: in_place_type_t<TupleCopyableAnyTupleCopyableAny> =
    in_place_type_t::<TupleCopyableAnyTupleCopyableAny> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_10: InPlaceTypeTElementOfImplCorpusTypeTupleU8 =
    InPlaceTypeTElementOfImplCorpusTypeTupleU8 { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_11: in_place_type_t<tuple<usize>> =
    in_place_type_t::<tuple<usize>> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_AST_NODE_TUPLE: in_place_type_t<TupleCopyableAnyASTNode_2> =
    in_place_type_t::<TupleCopyableAnyASTNode_2> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_I32_TUPLE: in_place_type_t<TupleI32I32Tuple> =
    in_place_type_t::<TupleI32I32Tuple> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_I32_TUPLE_2: in_place_type_t<TupleI32U8U8> =
    in_place_type_t::<TupleI32U8U8> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_I32_TUPLE_3: in_place_type_t<TupleI32U8U8Allocator> =
    in_place_type_t::<TupleI32U8U8Allocator> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_I32_TUPLE_4: in_place_type_t<tuple<i32>> =
    in_place_type_t::<tuple<i32>> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_I32_ARRAY_TUPLE: in_place_type_t<TupleI32Array> =
    in_place_type_t::<TupleI32Array> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_SIMD128_ARRAY_TUPLE: in_place_type_t<TupleFuzzExtMulPairwiseTreeSimd128> =
    in_place_type_t::<TupleFuzzExtMulPairwiseTreeSimd128> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_COPYABLE_ANY_LIST_TUPLE: in_place_type_t<tuple<ListCopyableAny>> =
    in_place_type_t::<tuple<ListCopyableAny>> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_I32_LIST_TUPLE: InPlaceTypeTI32ListTuple =
    InPlaceTypeTI32ListTuple { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_U8_TUPLE_LIST_TUPLE_LIST_TUPLE: in_place_type_t<TupleElementOfImplCorpusTypeListU8> =
    in_place_type_t::<TupleElementOfImplCorpusTypeListU8> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_STRING_TUPLE_LIST_TUPLE: in_place_type_t<tuple<ListString>> =
    in_place_type_t::<tuple<ListString>> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_VARIANT_TUPLE_LIST_TUPLE:
    InPlaceTypeTElementOfImplCorpusTypeTupleVariantTupleListTuple =
    InPlaceTypeTElementOfImplCorpusTypeTupleVariantTupleListTuple { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_TUPLE_LIST_TUPLE_VARIANT_TUPLE_LIST_TUPLE: InPlaceTypeTTuple =
    InPlaceTypeTTuple { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_TUPLE_VARIANT_TUPLE_VARIANT_TUPLE_LIST_TUPLE: in_place_type_t<
    tuple<ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator>,
> = in_place_type_t::<tuple<ListElementOfImplCorpusTypeTupleVariantTupleVariantTupleAllocator>> {
    _empty: 0,
    _of: std::marker::PhantomData,
};

pub const IN_PLACE_TYPE_U8_TUPLE_LIST_TUPLE: in_place_type_t<
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeTupleU8,
> = in_place_type_t::<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeTupleU8> {
    _empty: 0,
    _of: std::marker::PhantomData,
};

pub const IN_PLACE_TYPE_VARIANT_TUPLE_LIST_TUPLE_VARIANT_LIST_TUPLE: in_place_type_t<tuple<ListTuple>> =
    in_place_type_t::<tuple<ListTuple>> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_I32_SET_TUPLE: InPlaceTypeTI32SetTuple =
    InPlaceTypeTI32SetTuple { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_STRING_TUPLE: in_place_type_t<TupleCopyableAnyStringBasicString> =
    in_place_type_t::<TupleCopyableAnyStringBasicString> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_STRING_TUPLE_2: in_place_type_t<TupleStringBasicStringString> =
    in_place_type_t::<TupleStringBasicStringString> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_STRING_TUPLE_3: in_place_type_t<TupleFlagsFlagsU8> =
    in_place_type_t::<TupleFlagsFlagsU8> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_STRING_TUPLE_4: in_place_type_t<TupleFlagsFlagsU16> =
    in_place_type_t::<TupleFlagsFlagsU16> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_STRING_TUPLE_5: InPlaceTypeTString =
    InPlaceTypeTString { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_COPYABLE_ANY_TUPLE_TUPLE: in_place_type_t<TupleCopyableAnyCopyableAnyTupleCopyableAny> =
    in_place_type_t::<TupleCopyableAnyCopyableAnyTupleCopyableAny> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_COPYABLE_ANY_TUPLE_TUPLE_2: InPlaceTypeTCopyableAnyTupleTuple =
    InPlaceTypeTCopyableAnyTupleTuple { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_TUPLE: InPlaceTypeTElementOfImplCorpusTypeTupleTuple =
    InPlaceTypeTElementOfImplCorpusTypeTupleTuple { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_U8_TUPLE_LIST_TUPLE_LIST_TUPLE_TUPLE: in_place_type_t<
    tuple<TupleElementOfImplCorpusTypeListU8>,
> = in_place_type_t::<tuple<TupleElementOfImplCorpusTypeListU8>> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_VARIANT_TUPLE_VARIANT_TUPLE_TUPLE: in_place_type_t<
    TupleElementOfImplCorpusTypeTupleVariantTupleVariantTupleElementOfImplCorpusType,
> = in_place_type_t::<TupleElementOfImplCorpusTypeTupleVariantTupleVariantTupleElementOfImplCorpusType> {
    _empty: 0,
    _of: std::marker::PhantomData,
};

pub const IN_PLACE_TYPE_I8_VARIANT_TUPLE: in_place_type_t<tuple<VariantElementOfImplCorpusTypeI8>> =
    in_place_type_t::<tuple<VariantElementOfImplCorpusTypeI8>> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_ELEMENT_OF_IMPL_CORPUS_TYPE_VARIANT_TUPLE: in_place_type_t<
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeVariant,
> = in_place_type_t::<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeVariant> {
    _empty: 0,
    _of: std::marker::PhantomData,
};

pub const IN_PLACE_TYPE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_VARIANT_TUPLE: in_place_type_t<
    tuple<VariantElementOfImplCorpusTypeVariantTuple>,
> = in_place_type_t::<tuple<VariantElementOfImplCorpusTypeVariantTuple>> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_TUPLE_VARIANT_TUPLE_LIST_TUPLE_VARIANT_TUPLE: in_place_type_t<
    TupleBoolElementOfImplCorpusType,
> = in_place_type_t::<TupleBoolElementOfImplCorpusType> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_VARIANT_TUPLE_VARIANT_TUPLE:
    InPlaceTypeTElementOfImplCorpusTypeTupleVariantTupleVariantTuple =
    InPlaceTypeTElementOfImplCorpusTypeTupleVariantTupleVariantTuple { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_FLAG_VARIANT_TUPLE: in_place_type_t<tuple<VariantFlag>> =
    in_place_type_t::<tuple<VariantFlag>> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_I32_VECTOR_TUPLE: InPlaceTypeTI32VectorTuple =
    InPlaceTypeTI32VectorTuple { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_MODULE_VECTOR_TUPLE: in_place_type_t<tuple<VectorModuleAllocator>> =
    in_place_type_t::<tuple<VectorModuleAllocator>> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_U8_TUPLE: InPlaceTypeTU8Tuple =
    InPlaceTypeTU8Tuple { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_U32_TUPLE: in_place_type_t<tuple<u32>> =
    in_place_type_t::<tuple<u32>> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_MODULE_GRAPH_SPEC_TUPLE: in_place_type_t<tuple<ModuleGraphSpec>> =
    in_place_type_t::<tuple<ModuleGraphSpec>> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_WASM_OPCODE_TUPLE: in_place_type_t<TupleSimd128ArraySimd128> =
    in_place_type_t::<TupleSimd128ArraySimd128> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_WASM_OPCODE_TUPLE_2: in_place_type_t<TupleFloat32_2> =
    in_place_type_t::<TupleFloat32_2> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_WASM_OPCODE_TUPLE_3: InPlaceTypeTWasmOpcode =
    InPlaceTypeTWasmOpcode { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_WASM_OPCODE_TUPLE_4: in_place_type_t<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp> =
    in_place_type_t::<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_WASM_OPCODE_TUPLE_5: in_place_type_t<TupleWasmOpcodeSimd128Simd128> =
    in_place_type_t::<TupleWasmOpcodeSimd128Simd128> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_WASM_OPCODE_TUPLE_6: in_place_type_t<TupleWasmOpcodeWasmOpcodeSimd128> =
    in_place_type_t::<TupleWasmOpcodeWasmOpcodeSimd128> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_I8_VARIANT: in_place_type_t<VariantElementOfImplCorpusTypeI8> =
    in_place_type_t::<VariantElementOfImplCorpusTypeI8> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_COPYABLE_ANY_VARIANT: in_place_type_t<VariantCopyableAny> =
    in_place_type_t::<VariantCopyableAny> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_COPYABLE_ANY_VARIANT_2: in_place_type_t<VariantCopyableAnyListTuple> =
    in_place_type_t::<VariantCopyableAnyListTuple> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_ELEMENT_OF_IMPL_CORPUS_TYPE_VARIANT: in_place_type_t<
    VariantElementOfImplCorpusTypeElementOfImplCorpusType,
> = in_place_type_t::<VariantElementOfImplCorpusTypeElementOfImplCorpusType> {
    _empty: 0,
    _of: std::marker::PhantomData,
};

pub const IN_PLACE_TYPE_ELEMENT_OF_IMPL_CORPUS_TYPE_VARIANT_2: in_place_type_t<VariantI32> =
    in_place_type_t::<VariantI32> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_ELEMENT_OF_IMPL_CORPUS_TYPE_VARIANT_3: in_place_type_t<VariantI8U8> =
    in_place_type_t::<VariantI8U8> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_ELEMENT_OF_IMPL_CORPUS_TYPE_VARIANT_4: in_place_type_t<VariantI8U16> =
    in_place_type_t::<VariantI8U16> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_ELEMENT_OF_IMPL_CORPUS_TYPE_VARIANT_5: in_place_type_t<VariantU32ElementOfImplCorpusType> =
    in_place_type_t::<VariantU32ElementOfImplCorpusType> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_VARIANT: in_place_type_t<
    VariantElementOfImplCorpusTypeVariantTuple,
> = in_place_type_t::<VariantElementOfImplCorpusTypeVariantTuple> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_VARIANT_TUPLE_LIST_TUPLE_VARIANT: in_place_type_t<
    VariantTupleVariantTupleVariantTupleListTuple,
> = in_place_type_t::<VariantTupleVariantTupleVariantTupleListTuple> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_LIST: in_place_type_t<VariantTupleListTupleVariantTupleListTuple> =
    in_place_type_t::<VariantTupleListTupleVariantTupleListTuple> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_VARIANT_TUPLE_VARIANT: in_place_type_t<
    VariantElementOfImplCorpusTypeTupleTuple,
> = in_place_type_t::<VariantElementOfImplCorpusTypeTupleTuple> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_FLAG_VARIANT: in_place_type_t<VariantFlag> =
    in_place_type_t::<VariantFlag> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_GENERIC_KIND_VARIANT: in_place_type_t<VariantU32GenericKind> =
    in_place_type_t::<VariantU32GenericKind> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_FUNCTION_TYPE_VARIANT: in_place_type_t<VariantStructType> =
    in_place_type_t::<VariantStructType> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_NUM_TYPE_VARIANT: in_place_type_t<VariantRefType> =
    in_place_type_t::<VariantRefType> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_VALUE_VECTOR: in_place_type_t<VectorValueAllocator> =
    in_place_type_t::<VectorValueAllocator> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_REGEXP_DFA_EDGE: in_place_type_t<VectorRegexpDFAEdgeAllocator> =
    in_place_type_t::<VectorRegexpDFAEdgeAllocator> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_I32_VECTOR: in_place_type_t<VectorI32Allocator> =
    in_place_type_t::<VectorI32Allocator> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_U8_VECTOR: in_place_type_t<VectorWasmType> =
    in_place_type_t::<VectorWasmType> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_U16_VECTOR: in_place_type_t<VectorU16Allocator> =
    in_place_type_t::<VectorU16Allocator> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_DRIVER_ACTION_SPEC_VECTOR: in_place_type_t<VectorDriverActionSpecAllocator> =
    in_place_type_t::<VectorDriverActionSpecAllocator> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_EDGE_SPEC_VECTOR: in_place_type_t<VectorEdgeSpecAllocator> =
    in_place_type_t::<VectorEdgeSpecAllocator> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_SOURCE_MODULE_SPEC_VECTOR: in_place_type_t<VectorSourceModuleSpecAllocator> =
    in_place_type_t::<VectorSourceModuleSpecAllocator> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_STMT_SPEC_VECTOR: in_place_type_t<VectorStmtSpecAllocator> =
    in_place_type_t::<VectorStmtSpecAllocator> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_SYNTHETIC_MODULE_KIND_VECTOR: in_place_type_t<VectorSyntheticModuleKindAllocator> =
    in_place_type_t::<VectorSyntheticModuleKindAllocator> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_FUZZ_BINOP_OP_VECTOR: in_place_type_t<VectorFuzzBinopOpAllocator> =
    in_place_type_t::<VectorFuzzBinopOpAllocator> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_FIELD_TYPE_VECTOR: in_place_type_t<VectorFieldTypeAllocator> =
    in_place_type_t::<VectorFieldTypeAllocator> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_MODULE_VECTOR: in_place_type_t<VectorModuleAllocator> =
    in_place_type_t::<VectorModuleAllocator> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_RECURSION_GROUP_VECTOR: in_place_type_t<VectorRecursionGroupAllocator> =
    in_place_type_t::<VectorRecursionGroupAllocator> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_SUB_TYPE_VECTOR: in_place_type_t<VectorSubTypeAllocator> =
    in_place_type_t::<VectorSubTypeAllocator> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_VAL_TYPE_VECTOR: in_place_type_t<VectorValTypeAllocator> =
    in_place_type_t::<VectorValTypeAllocator> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_U8: in_place_type_t<u8> = in_place_type_t::<u8> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_U32: in_place_type_t<u32> = in_place_type_t::<u32> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_U16: in_place_type_t<u16> = in_place_type_t::<u16> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_DEFAULT_EXPORT_KIND: in_place_type_t<DefaultExportKind> =
    in_place_type_t::<DefaultExportKind> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_DRIVER_ACTION_KIND: in_place_type_t<DriverActionKind> =
    in_place_type_t::<DriverActionKind> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_DRIVER_ACTION_SPEC: in_place_type_t<DriverActionSpec> =
    in_place_type_t::<DriverActionSpec> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_EDGE_KIND: in_place_type_t<EdgeKind> =
    in_place_type_t::<EdgeKind> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_EDGE_SPEC: in_place_type_t<EdgeSpec> =
    in_place_type_t::<EdgeSpec> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_MODULE_GRAPH_SPEC: in_place_type_t<ModuleGraphSpec> =
    in_place_type_t::<ModuleGraphSpec> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_OP_KIND: in_place_type_t<OpKind> =
    in_place_type_t::<OpKind> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_SOURCE_MODULE_SPEC: in_place_type_t<SourceModuleSpec> =
    in_place_type_t::<SourceModuleSpec> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_STMT_SPEC: in_place_type_t<StmtSpec> =
    in_place_type_t::<StmtSpec> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_SYNTHETIC_MODULE_KIND: in_place_type_t<SyntheticModuleKind> =
    in_place_type_t::<SyntheticModuleKind> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_THEN_EXPORT_SPEC: in_place_type_t<ThenExportSpec> =
    in_place_type_t::<ThenExportSpec> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_THEN_SETTLE_KIND: in_place_type_t<ThenSettleKind> =
    in_place_type_t::<ThenSettleKind> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_WRAPPER_KIND: in_place_type_t<WrapperKind> =
    in_place_type_t::<WrapperKind> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_FLAGS: in_place_type_t<FlagsPropertyHandlerFlags> =
    in_place_type_t::<FlagsPropertyHandlerFlags> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_SHARED_FLAG: InPlaceTypeTSharedFlag =
    InPlaceTypeTSharedFlag { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_FLOAT32: in_place_type_t<Float32> =
    in_place_type_t::<Float32> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_SIMD128: in_place_type_t<Simd128> =
    in_place_type_t::<Simd128> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_FLAG: in_place_type_t<i32> =
    in_place_type_t::<i32> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_FUZZ_BINOP_OP: in_place_type_t<FuzzBinopOp> =
    in_place_type_t::<FuzzBinopOp> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_FUZZ_EXT_MUL_PAIRWISE_TREE: in_place_type_t<FuzzExtMulPairwiseTree> =
    in_place_type_t::<FuzzExtMulPairwiseTree> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_GENERIC_KIND: in_place_type_t<u32> =
    in_place_type_t::<u32> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_NULLABILITY: in_place_type_t<Nullability> =
    in_place_type_t::<Nullability> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_VALUE_TYPE: in_place_type_t<ValueType> =
    in_place_type_t::<ValueType> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_WASM_OPCODE: in_place_type_t<u32> =
    in_place_type_t::<u32> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_ARRAY_TYPE: in_place_type_t<ArrayType> =
    in_place_type_t::<ArrayType> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_FIELD_TYPE: in_place_type_t<FieldType> =
    in_place_type_t::<FieldType> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_FUNCTION_TYPE: in_place_type_t<FunctionType> =
    in_place_type_t::<FunctionType> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_MODULE: in_place_type_t<Module> =
    in_place_type_t::<Module> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_NUM_TYPE: in_place_type_t<NumType> =
    in_place_type_t::<NumType> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_RECURSION_GROUP: in_place_type_t<RecursionGroup> =
    in_place_type_t::<RecursionGroup> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_REF_TYPE: in_place_type_t<RefType> =
    in_place_type_t::<RefType> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_STRUCT_TYPE: in_place_type_t<StructType> =
    in_place_type_t::<StructType> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_SUB_TYPE: in_place_type_t<SubType> =
    in_place_type_t::<SubType> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_VAL_TYPE: in_place_type_t<ValType> =
    in_place_type_t::<ValType> { _empty: 0, _of: std::marker::PhantomData };

pub static IN_PLACE_INDEX_0_STATIC: rt::Const<in_place_index_t<0>> = rt::Const::new(IN_PLACE_INDEX_0);

pub static IN_PLACE_INDEX_1_STATIC: rt::Const<in_place_index_t<1>> = rt::Const::new(IN_PLACE_INDEX_1);

pub static IN_PLACE_INDEX_2_STATIC: rt::Const<in_place_index_t<2>> = rt::Const::new(IN_PLACE_INDEX_2);

pub static IN_PLACE_INDEX_3_STATIC: rt::Const<in_place_index_t<3>> = rt::Const::new(IN_PLACE_INDEX_3);

pub const IN_PLACE_INDEX: in_place_index_t<4> = in_place_index_t::<4> { _empty: 0 };

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntegerSequenceI32_14_15 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntegerSequenceI32_14 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntegerSequenceI32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntegerSequenceUsize1_6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntegerSequenceUsize1_6_2 {
    pub _empty: u8,
}

impl LazyCompareResultString {
    #[inline]
    pub unsafe fn __less_string(this: *const Self) -> bool {
        let result = (*(*this).__comp).call((*this).__lhs, (*this).__rhs);
        result
    }

    #[inline]
    pub unsafe fn __greater_string(this: *const Self) -> bool {
        let result = (*(*this).__comp).call((*this).__rhs, (*this).__lhs);
        result
    }
}

impl __lazy_compare_result<RuneRangeLess, RuneRange> {
    #[inline]
    pub unsafe fn __less_rune_range(this: *const Self) -> bool {
        let result = (*(*this).__comp).call(*(*this).__lhs, *(*this).__rhs);
        result
    }

    #[inline]
    pub unsafe fn __greater_rune_range(this: *const Self) -> bool {
        let result = (*(*this).__comp).call(*(*this).__rhs, *(*this).__lhs);
        result
    }
}

impl __lazy_compare_result<LessVoid, UseCounterFeature> {
    #[inline]
    pub unsafe fn __less_use_counter_feature(this: *const Self) -> bool {
        let result = (*(*this).__comp).call_use_counter_feature(*(*this).__lhs, *(*this).__rhs);
        result
    }

    #[inline]
    pub unsafe fn __greater_use_counter_feature(this: *const Self) -> bool {
        let result = (*(*this).__comp).call_use_counter_feature(*(*this).__rhs, *(*this).__lhs);
        result
    }
}

impl __lazy_compare_result<LessVoid, MachineRepresentation> {
    #[inline]
    pub unsafe fn __less_machine_representation(this: *const Self) -> bool {
        let result = (*(*this).__comp).call_machine_representation(*(*this).__lhs, *(*this).__rhs);
        result
    }

    #[inline]
    pub unsafe fn __greater_machine_representation(this: *const Self) -> bool {
        let result = (*(*this).__comp).call_machine_representation(*(*this).__rhs, *(*this).__lhs);
        result
    }
}

impl __lazy_compare_result<LessVoid, InterpreterStateKey> {
    #[inline]
    pub unsafe fn __less_interpreter_state_key(this: *const Self) -> bool {
        let result = (*(*this).__comp).call_interpreter_state_key(*(*this).__lhs, *(*this).__rhs);
        result
    }

    #[inline]
    pub unsafe fn __greater_interpreter_state_key(this: *const Self) -> bool {
        let result = (*(*this).__comp).call_interpreter_state_key(*(*this).__rhs, *(*this).__lhs);
        result
    }
}

impl __lazy_compare_result<LessVoid, ShuffleKey> {
    #[inline]
    pub unsafe fn __less_shuffle_key(this: *const Self) -> bool {
        let result = (*(*this).__comp).call_shuffle_key(*(*this).__lhs, *(*this).__rhs);
        result
    }

    #[inline]
    pub unsafe fn __greater_shuffle_key(this: *const Self) -> bool {
        let result = (*(*this).__comp).call_shuffle_key(*(*this).__rhs, *(*this).__lhs);
        result
    }
}

impl __lazy_compare_result<CompareOperandModuloType, InstructionOperand> {
    #[inline]
    pub unsafe fn __less_instruction_operand(this: *const Self) -> bool {
        let result = (*(*this).__comp).call((*this).__lhs, (*this).__rhs);
        result
    }

    #[inline]
    pub unsafe fn __greater_instruction_operand(this: *const Self) -> bool {
        let result = (*(*this).__comp).call((*this).__rhs, (*this).__lhs);
        result
    }
}

impl __lazy_compare_result<PositionTableEntryComparer, PositionTableEntry> {
    #[inline]
    pub unsafe fn __less_position_table_entry(this: *const Self) -> bool {
        let result = (*(*this).__comp).call(*(*this).__lhs, *(*this).__rhs);
        result
    }

    #[inline]
    pub unsafe fn __greater_position_table_entry(this: *const Self) -> bool {
        let result = (*(*this).__comp).call(*(*this).__rhs, *(*this).__lhs);
        result
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PairTupleVariantTupleListTupleVariantPtr {
    pub first: *const VariantTupleListTupleVariantTupleListTuple,
    pub second: *const VariantTupleListTupleVariantTupleListTuple,
}

impl PairStringBasicStringConstValue {
    #[inline]
    pub unsafe fn construct_move_string_basic_string(this: *mut Self, p1: *mut Self) {
        <basic_string<i8>>::construct_move(&raw mut (*this).first, &raw mut (*p1).first);
        construct_move_value(&raw mut (*this).second, &raw mut (*p1).second);
    }

    #[inline]
    pub unsafe fn construct_with_u1_value(this: *mut Self, __u1: *mut basic_string<i8>, __u2: *mut Value) {
        <basic_string<i8>>::construct_move(&raw mut (*this).first, __u1);
        construct_move_value(&raw mut (*this).second, __u2);
    }

    #[inline]
    pub unsafe fn construct_from_string(this: *mut Self, __p: *const PairStringBasicStringConstValue) {
        <basic_string<i8>>::construct_copy(&raw mut (*this).first, &raw const (*__p).first);
        construct_copy_value(&raw mut (*this).second, &raw const (*__p).second);
    }

    #[inline]
    pub unsafe fn construct_from_pair_value(this: *mut Self, __p: *mut Self) {
        <basic_string<i8>>::construct_move(&raw mut (*this).first, &raw mut (*__p).first);
        construct_move_value(&raw mut (*this).second, &raw mut (*__p).second);
    }
}

impl pair<SmallMapIteratorI32Pair, bool> {
    #[inline]
    pub unsafe fn new_small_map_iterator() -> Self { Self { first: SmallMapIteratorI32Pair::new(), second: false } }
}

impl PairStringBasicStringConstCrashKeyStoreEntry {
    #[inline]
    pub unsafe fn construct_with_u1_mutrtcvoid(this: *mut Self, __u1: *const i8, __u2: *mut *mut rt::c_void) {
        <basic_string<i8>>::construct_with_s(&raw mut (*this).first, __u1, rt::zeroed!(allocator<i8>));
        (*this).second = UniquePtrCrashKeyStoreEntry::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
    }
}

impl PairTupleVariantTupleListTupleVariantPtr {
    #[inline]
    pub unsafe fn new(
        __u1: *const VariantTupleListTupleVariantTupleListTuple,
        __u2: *const VariantTupleListTupleVariantTupleListTuple,
    ) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl PairStringViewBasicStringViewStringView {
    #[inline]
    pub unsafe fn with_u1_string_view_string(
        __u1: basic_string_view<i8, CharTraitsI8>,
        __u2: *const basic_string<i8>,
    ) -> Self {
        Self { first: __u1, second: <basic_string<i8>>::to_string_view(__u2) }
    }

    #[inline]
    pub unsafe fn with_u1_string_view_string_basic_string(
        __u1: basic_string_view<i8, CharTraitsI8>,
        __u2: *mut basic_string<i8>,
    ) -> Self {
        Self { first: __u1, second: <basic_string<i8>>::to_string_view(__u2) }
    }
}

impl pair<ValueType, bool> {
    #[inline]
    pub unsafe fn with_u1_independent_value_type(__u1: IndependentValueType, __u2: bool) -> Self {
        Self { first: __u1.to_value_type(), second: __u2 }
    }
}

impl pair<Option<unsafe fn()>, Option<unsafe fn()>> {
    #[inline]
    pub unsafe fn with_u1_mutrtcvoid_mutrtcvoid(__u1: *mut *mut rt::c_void, __u2: *mut *mut rt::c_void) -> Self {
        Self { first: None, second: None }
    }
}

impl PairStrObject {
    #[inline]
    pub unsafe fn from_pair_move_boolean(__p: PairStrBoolean) -> Self {
        Self { first: __p.first, second: Handle::<Object>::from_handle::<Boolean>(__p.second) }
    }

    #[inline]
    pub unsafe fn from_pair_move_heap_number(__p: PairStrHeapNumber) -> Self {
        Self { first: __p.first, second: Handle::<Object>::from_handle::<HeapNumber>(__p.second) }
    }

    #[inline]
    pub unsafe fn from_pair_move_null(__p: PairStrNull) -> Self {
        Self { first: __p.first, second: Handle::<Object>::from_handle::<Null>(__p.second) }
    }

    #[inline]
    pub unsafe fn from_pair_move_smi(__p: PairStrSmi) -> Self {
        Self { first: __p.first, second: Handle::<Object>::from_handle::<Smi>(__p.second) }
    }

    #[inline]
    pub unsafe fn from_pair_move_string_handle(__p: PairStrString) -> Self {
        Self { first: __p.first, second: Handle::<Object>::from_handle::<String>(__p.second) }
    }

    #[inline]
    pub unsafe fn from_pair_move_true(__p: PairStrTrue) -> Self {
        Self { first: __p.first, second: Handle::<Object>::from_handle::<True>(__p.second) }
    }

    #[inline]
    pub unsafe fn from_pair_move_undefined(__p: PairStrUndefined) -> Self {
        Self { first: __p.first, second: Handle::<Object>::from_handle::<Undefined>(__p.second) }
    }

    #[inline]
    pub unsafe fn from_pair_move_number(__p: pair<*const i8, HandleHeapNumber>) -> Self {
        Self { first: __p.first, second: Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(__p.second) }
    }
}

impl PairStringBasicStringConstBool {
    #[inline]
    pub unsafe fn construct_from_pair_bool(this: *mut Self, __p: *mut pair<*mut i8, bool>) {
        <basic_string<i8>>::construct_with_s(&raw mut (*this).first, (*__p).first, rt::zeroed!(allocator<i8>));
        (*this).second = (*__p).second;
    }
}

impl PairStringBasicStringObject {
    #[inline]
    pub unsafe fn construct_from_pair_smi_str(this: *mut Self, __p: *mut PairStrSmi) {
        <basic_string<i8>>::construct_with_s(&raw mut (*this).first, (*__p).first, rt::zeroed!(allocator<i8>));
        (*this).second = Handle::<Object>::from_handle::<Smi>((*__p).second);
    }

    #[inline]
    pub unsafe fn construct_from_pair_smi_string(this: *mut Self, __p: *mut PairStringBasicStringSmi) {
        <basic_string<i8>>::construct_move(&raw mut (*this).first, &raw mut (*__p).first);
        (*this).second = Handle::<Object>::from_handle::<Smi>((*__p).second);
    }
}

impl pair<i32, i32> {
    #[inline]
    pub unsafe fn with_piecewise_construct_t_i32_move(
        p1: piecewise_construct_t,
        __first_args: *mut tuple<*mut i32>,
        __second_args: *mut tuple<*const i32>,
        p4: IntegerSequence0_3,
        p5: IntegerSequence0_3,
    ) -> Self {
        Self { first: *get_0::<*mut i32>(__first_args), second: *get_0::<*const i32>(__second_args) }
    }
}

impl rt::Destroy for PairStringBasicStringConstI32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut PairStringBasicStringConstI32) { PairStringBasicStringConstI32::destroy_4(this) }
}

impl rt::Destroy for PairUsizeConstString {
    #[inline(always)]
    unsafe fn destroy(this: *mut PairUsizeConstString) { PairUsizeConstString::destroy::<(), 0>(this) }
}

impl rt::Destroy for PairCrashKeyId {
    #[inline(always)]
    unsafe fn destroy(this: *mut PairCrashKeyId) { PairCrashKeyId::destroy::<(), 0>(this) }
}

impl rt::Destroy for PairU8SpanTestObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut PairU8SpanTestObject) { PairU8SpanTestObject::destroy_2(this) }
}

impl rt::Destroy for PairStringBasicStringConstValue {
    #[inline(always)]
    unsafe fn destroy(this: *mut PairStringBasicStringConstValue) { PairStringBasicStringConstValue::destroy_7(this) }
}

impl rt::Destroy for PairStringBasicStringRegexp {
    #[inline(always)]
    unsafe fn destroy(this: *mut PairStringBasicStringRegexp) { PairStringBasicStringRegexp::destroy_4(this) }
}

impl rt::Destroy for PairStringBasicStringByteSize {
    #[inline(always)]
    unsafe fn destroy(this: *mut PairStringBasicStringByteSize) { PairStringBasicStringByteSize::destroy_4(this) }
}

impl rt::Destroy for PairStringBasicStringObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut PairStringBasicStringObject) { PairStringBasicStringObject::destroy_4(this) }
}

impl rt::Destroy for PairStringBasicStringSmi {
    #[inline(always)]
    unsafe fn destroy(this: *mut PairStringBasicStringSmi) { PairStringBasicStringSmi::destroy_4(this) }
}

impl rt::Destroy for PairStringBasicStringConstCanonicalTypeIndex {
    #[inline(always)]
    unsafe fn destroy(this: *mut PairStringBasicStringConstCanonicalTypeIndex) {
        PairStringBasicStringConstCanonicalTypeIndex::destroy_4(this)
    }
}

impl rt::Destroy for pair<UniquePtrMaglevCompilationInfo, *mut Graph> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<UniquePtrMaglevCompilationInfo, *mut Graph>) {
        pair::<UniquePtrMaglevCompilationInfo, *mut Graph>::destroy_13(this)
    }
}

impl rt::Destroy for pair<VectorI32Allocator, VectorI32Allocator> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<VectorI32Allocator, VectorI32Allocator>) {
        pair::<VectorI32Allocator, VectorI32Allocator>::destroy_6(this)
    }
}

impl rt::Destroy for pair<VectorI8Allocator, VectorI32Allocator> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<VectorI8Allocator, VectorI32Allocator>) {
        pair::<VectorI8Allocator, VectorI32Allocator>::destroy_6(this)
    }
}

impl rt::Destroy for PairStringHasSubstrMatcherPolymorphicMatcher {
    #[inline(always)]
    unsafe fn destroy(this: *mut PairStringHasSubstrMatcherPolymorphicMatcher) {
        PairStringHasSubstrMatcherPolymorphicMatcher::destroy_4(this)
    }
}

impl rt::Destroy for PairPromise {
    #[inline(always)]
    unsafe fn destroy(this: *mut PairPromise) { PairPromise::destroy::<(), 0>(this) }
}

impl rt::Destroy for pair<VirtualMemory, UniquePtrBoundedPageAllocator> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<VirtualMemory, UniquePtrBoundedPageAllocator>) {
        pair::<VirtualMemory, UniquePtrBoundedPageAllocator>::destroy_6(this)
    }
}

// [pairs.spec], specialized algorithms

#[inline]
pub unsafe fn eq_use_counter_feature(__x: pair<UseCounterFeature, i32>, __y: pair<UseCounterFeature, i32>) -> bool {
    __x.first == __y.first && __x.second == __y.second
}

#[inline]
pub unsafe fn eq_interpreter_state_key(
    __x: *const pair<InterpreterStateKey, InterpreterStateKey>,
    __y: *const pair<InterpreterStateKey, InterpreterStateKey>,
) -> bool {
    (*__x).first.eq((*__y).first) && (*__x).second.eq((*__y).second)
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
pub unsafe fn make_pair(
    __t1: *mut UniquePtrMaglevCompilationInfo,
    __t2: *mut *mut Graph,
) -> pair<UniquePtrMaglevCompilationInfo, *mut Graph> {
    pair::<UniquePtrMaglevCompilationInfo, *mut Graph>::with_u1_move(__t1, __t2)
}

pub unsafe fn __try_key_extraction_impl_i32_pair(
    p1: PriorityTag1,
    __with_key: HashTableEmplaceUniqueClosureI32HashValueTypeI32Pair,
    p3: HashTableEmplaceUniqueClosureI32HashValueTypeI32Pair_2,
    __arg: *const pair<i32, i32>,
) -> PairI32HashValueTypeHashNodePtrHashIterator {
    HashTableEmplaceUniqueClosureI32HashValueTypeI32Pair::call_i32___hash_value_type_i32_pair_2(
        &raw const __with_key,
        &raw const (*__arg).first,
        __arg,
    )
}

pub unsafe fn __try_key_extraction_impl_i32_pair_move(
    p1: PriorityTag1,
    __with_key: HashTableEmplaceUniqueClosureI32HashValueTypeI32I32,
    p3: HashTableEmplaceUniqueClosureI32HashValueTypeI32I32Const,
    __arg: *mut pair<i32, i32>,
) -> PairI32HashValueTypeHashNodePtrHashIterator {
    HashTableEmplaceUniqueClosureI32HashValueTypeI32I32::call_i32___hash_value_type_i32_i32_const(
        &raw const __with_key,
        &raw const (*__arg).first,
        __arg,
    )
}

pub unsafe fn __try_key_extraction_impl_i32_pair_move_2(
    p1: PriorityTag1,
    __with_key: HashTableEmplaceUniqueClosureI32HashValueTypeI32I32,
    p3: HashTableEmplaceUniqueClosureI32HashValueTypeI32I32Const,
    __arg: *mut pair<i32, i32>,
) -> PairI32HashValueTypeHashNodePtrHashIterator {
    HashTableEmplaceUniqueClosureI32HashValueTypeI32I32::call_i32___hash_value_type_i32_i32(
        &raw const __with_key,
        &raw const (*__arg).first,
        __arg,
    )
}

pub unsafe fn __try_key_extraction_impl_string(
    p1: PriorityTag1,
    __with_key: TreeEmplaceHintUniqueClosureString,
    p3: TreeEmplaceHintUniqueClosureString_2,
    __arg: *mut PairStringBasicStringConstValue,
) -> pair<TreeIteratorValue, bool> {
    TreeEmplaceHintUniqueClosureString::call::<basic_string<i8>, *mut PairStringBasicStringConstValue>(
        &raw const __with_key,
        &raw const (*__arg).first,
        __arg,
    )
}

pub unsafe fn __try_key_extraction_impl_usize(
    p1: PriorityTag1,
    __with_key: HashTableEmplaceUniqueClosureUsizeHashValueTypeString,
    p3: HashTableEmplaceUniqueClosureUsizeHashValueTypeString_2,
    __arg: *mut PairUsizeConstString,
) -> pair<HashIteratorUsizeHashValueTypeHashNodePtr, bool> {
    HashTableEmplaceUniqueClosureUsizeHashValueTypeString::call_usize___hash_value_type(
        &raw const __with_key,
        &raw const (*__arg).first,
        __arg,
    )
}

pub unsafe fn __try_key_extraction_impl_emplace_unique_closure_i32(
    p1: PriorityTag1,
    __with_key: TreeEmplaceUniqueClosureI32I32MapValueCompareI32,
    p3: TreeEmplaceUniqueClosureI32I32MapValueCompareI32_6,
    __arg1: *const i32,
    __arg2: *const i32,
) -> pair<TreeIteratorI32I32ValueType, bool> {
    TreeEmplaceUniqueClosureI32I32MapValueCompareI32::call_i32(&raw const __with_key, __arg1, __arg1, __arg2)
}

pub unsafe fn __try_key_extraction_impl_emplace_unique_closure_machine_representation(
    p1: PriorityTag1,
    __with_key: TreeEmplaceUniqueClosureI32MachineRepresentation,
    p3: TreeEmplaceUniqueClosureI32MachineRepresentation_2,
    __arg1: *mut MachineRepresentation,
    __arg2: *const i32,
) -> pair<TreeIteratorI32MachineRepresentation, bool> {
    TreeEmplaceUniqueClosureI32MachineRepresentation::call_machine_representation(
        &raw const __with_key,
        __arg1,
        __arg1,
        __arg2,
    )
}

/// This function tries extracting the given _KeyT from _Args...
/// If it succeeds to extract the key, it calls the `__with_key` function with the extracted key and all of the
/// arguments. Otherwise it calls the `__without_key` function with all of the arguments.
///
/// Both `__with_key` and `__without_key` must take all arguments by reference.
pub unsafe fn __try_key_extraction_i32_pair_i32_pair(
    __with_key: HashTableEmplaceUniqueClosureI32HashValueTypeI32Pair,
    __without_key: HashTableEmplaceUniqueClosureI32HashValueTypeI32Pair_2,
    __args: *const pair<i32, i32>,
) -> PairI32HashValueTypeHashNodePtrHashIterator {
    __try_key_extraction_impl_i32_pair(rt::zeroed!(PriorityTag1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_i32_pair_i32_pair_move(
    __with_key: HashTableEmplaceUniqueClosureI32HashValueTypeI32I32,
    __without_key: HashTableEmplaceUniqueClosureI32HashValueTypeI32I32Const,
    __args: *mut pair<i32, i32>,
) -> PairI32HashValueTypeHashNodePtrHashIterator {
    __try_key_extraction_impl_i32_pair_move(rt::zeroed!(PriorityTag1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_i32_pair_i32_pair_move_2(
    __with_key: HashTableEmplaceUniqueClosureI32HashValueTypeI32I32,
    __without_key: HashTableEmplaceUniqueClosureI32HashValueTypeI32I32Const,
    __args: *mut pair<i32, i32>,
) -> PairI32HashValueTypeHashNodePtrHashIterator {
    __try_key_extraction_impl_i32_pair_move_2(rt::zeroed!(PriorityTag1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_i32(
    __with_key: TreeEmplaceUniqueClosureI32I32MapValueCompareI32,
    __without_key: TreeEmplaceUniqueClosureI32I32MapValueCompareI32_6,
    __args: *const i32,
    __args_4: *const i32,
) -> pair<TreeIteratorI32I32ValueType, bool> {
    __try_key_extraction_impl_emplace_unique_closure_i32(
        rt::zeroed!(PriorityTag1),
        __with_key,
        __without_key,
        __args,
        __args_4,
    )
}

pub unsafe fn __try_key_extraction_string(
    __with_key: TreeEmplaceHintUniqueClosureString,
    __without_key: TreeEmplaceHintUniqueClosureString_2,
    __args: *mut PairStringBasicStringConstValue,
) -> pair<TreeIteratorValue, bool> {
    __try_key_extraction_impl_string(rt::zeroed!(PriorityTag1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_usize(
    __with_key: HashTableEmplaceUniqueClosureUsizeHashValueTypeString,
    __without_key: HashTableEmplaceUniqueClosureUsizeHashValueTypeString_2,
    __args: *mut PairUsizeConstString,
) -> pair<HashIteratorUsizeHashValueTypeHashNodePtr, bool> {
    __try_key_extraction_impl_usize(rt::zeroed!(PriorityTag1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_machine_representation(
    __with_key: TreeEmplaceUniqueClosureI32MachineRepresentation,
    __without_key: TreeEmplaceUniqueClosureI32MachineRepresentation_2,
    __args: *mut MachineRepresentation,
    __args_4: *const i32,
) -> pair<TreeIteratorI32MachineRepresentation, bool> {
    __try_key_extraction_impl_emplace_unique_closure_machine_representation(
        rt::zeroed!(PriorityTag1),
        __with_key,
        __without_key,
        __args,
        __args_4,
    )
}
