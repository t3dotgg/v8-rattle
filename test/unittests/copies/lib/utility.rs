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
    DefaultExportKind, DriverActionKind, DriverActionSpec, EdgeKind, EdgeSpec, ExportSnapshot, ModuleGraphSpec, OpKind,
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
use crate::lib::functional::LessVoid;
use crate::lib::hash_table::{
    HashNodeBoolString, HashNodeI32I32HashValueType, HashNodeStringBasicStringUsize,
    HashTableEmplaceUniqueClosureI32HashValueTypeI32, HashTableEmplaceUniqueClosureI32HashValueTypeI32Pair,
    HashTableEmplaceUniqueClosureMutrtcvoid, HashTableEmplaceUniqueClosureStringHashValueTypeI8,
    HashTableEmplaceUniqueClosureUsizeHashValueTypeString, __hash_iterator,
};
use crate::lib::json::value::Value;
use crate::lib::list::{ListElementOfImplCorpusType, list};
use crate::lib::map::MapValueString;
use crate::lib::memory::{allocator, default_delete, shared_ptr, unique_ptr};
use crate::lib::set::SetI32Allocator;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::tree::{TreeIteratorI32MoveOnlyType, TreeIteratorI8, TreeIteratorModule, TreeIteratorUsizeMoveOnlyType};
use crate::lib::tuple::{
    TupleArray, TupleCopyableAnyTupleCopyableAny, TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2, TupleElementOfImplCorpusTypeVariantList, TupleFlagVariant,
    TupleI32I32U8, TupleI32I32U8Allocator, TupleI8Variant, TupleSimd128ArraySimd128, TupleStringBasicStringFlagsU16,
    TupleStringBasicStringFlagsU8, TupleTuple, TupleU8ListTupleU8, TupleU8ListU8, TupleWasmOpcodeBoolSimd128,
    TupleWasmOpcodeFuzzBinopOpFuzzBinopOp, TupleWasmOpcodeSimd128Simd128, TupleWasmOpcodeWasmOpcodeSimd128,
    get_mut_tuple_ref_2, get_mut_tuple_ref_3, tuple, tuple_0, tuple_1, tuple_13, tuple_1_2, tuple_1_3, tuple_1_4,
    tuple_1_5,
};
use crate::lib::utility::{
    InPlaceTypeTCopyableAnyList, InPlaceTypeTCopyableAnyTuple, InPlaceTypeTElementOfImplCorpusTypeTupleCopyableAny,
    InPlaceTypeTElementOfImplCorpusTypeTupleElementOfImplCorpusType, InPlaceTypeTElementOfImplCorpusTypeTupleVariant,
    InPlaceTypeTElementOfImplCorpusTypeVariantI32, InPlaceTypeTElementOfImplCorpusTypeVariantU32, InPlaceTypeTFlag,
    InPlaceTypeTGenericKind, InPlaceTypeTI32, InPlaceTypeTI8, InPlaceTypeTString, InPlaceTypeTTuple,
    InPlaceTypeTVariant, PairBasePageTreeIterator, PairCopyAssignableTreeIterator, PairF32TreeIterator,
    PairF64TreeIterator, PairI16TreeIterator, PairI32ValueTypeBlock, PairI32ValueTypeConstant, PairI32ValueTypeI32,
    PairI32ValueTypeMutablePage, PairI32ValueTypeString, PairI32ValueTypeU32, PairI32Vector, PairI64TreeIterator,
    PairI8TreeIterator, PairI8Vector, PairInstructionOperandValueTypeMachineRepresentation, PairInterpreterStateKey,
    PairIsizeTreeIterator, PairMachineRepresentationValueTypeAllocatedOperand,
    PairMachineRepresentationValueTypeConstantOperand, PairMachineRepresentationValueTypeI32,
    PairMaglevCompilationInfo, PairMoveAssignableTreeIterator, PairNodeTreeIterator_2, PairNormalPageTreeIterator,
    PairNotAssignableTreeIterator, PairRuneRangeTreeIterator, PairSmiTreeIterator,
    PairStringBasicStringCrashKeyStoreEntry, PairStringHashValueType, PairStringValueTypeCanonicalTypeIndex,
    PairStringValueTypeCapturedOperation, PairStringValueTypeExportSnapshot, PairStringValueTypeGcHistogram,
    PairStringValueTypeI32, PairStringValueTypeI32Vector, PairStringValueTypeJsonValue, PairU16TreeIterator,
    PairU32ValueTypeCompilationPriority, PairU64TreeIterator, PairU8SpanTestObject, PairU8TreeIterator,
    PairUseCounterFeatureValueType, PairUsizeValueTypeBool, PairVirtualMemory, PairVoidTreeIterator,
    __default_three_way_comparator, __integer_sequence_0, __lazy_compare_result, __priority_tag_0, __priority_tag_1,
    in_place_index_t, in_place_type_t, pair, piecewise_construct_t,
};
use crate::lib::variant::{
    CopyAssignmentArrayType, CopyAssignmentElementOfImplCorpusType, CopyAssignmentElementOfImplCorpusTypeTuple,
    CopyConstructorElementOfImplCorpusType, CopyConstructorStringTuple, TraitsElementOfImplCorpusType, TraitsString,
    VariantCopyableAny, VariantElementOfImplCorpusType, VariantI8TupleU16, VariantI8TupleU8, VariantNumType,
    VariantVariant, variant, variant_3,
};
use crate::lib::vector::vector;
use crate::src::base::address_region::AddressRegion;
use crate::src::base::flags::Flags;
use crate::src::base::small_map::SmallMapIteratorI32Pair;
use crate::src::base::strong_alias::{ByteSize, SharedFlag};
use crate::src::codegen::machine_type::MachineRepresentation;
use crate::src::codegen::source_position_table::PositionTableEntry;
use crate::src::common::globals::VariableAllocationInfo;
use crate::src::common::simd128::Simd128;
use crate::src::compiler::backend::instruction::{
    AllocatedOperand, CompareOperandModuloType, Constant, ConstantOperand, InstructionOperand,
};
use crate::src::compiler::turboshaft::graph::Block;
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::copies::lib::tuple::TupleBool;
use crate::src::copies::lib::utility::{IN_PLACE_INDEX_0, IN_PLACE_INDEX_1, IN_PLACE_INDEX_2, IN_PLACE_INDEX_3};
use crate::src::handles::handles::Handle;
use crate::src::heap::cppgc_internal::heap_page::BasePage;
use crate::src::heap::normal_page::NormalPage;
use crate::src::maglev::maglev_compilation_info::MaglevCompilationInfo;
use crate::src::maglev::maglev_graph::Graph;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::{Boolean, Null, True, Undefined};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::tagged::TaggedSmi;
use crate::src::objects::union::Number;
use crate::src::regexp::regexp_nodes::Node;
use crate::src::torque::source_positions::LineAndColumn;
use crate::src::utils::boxed_float::Float32;
use crate::src::wasm::value_type::{CanonicalTypeIndex, IndependentValueType, Nullability, ValueType};
use crate::src::wasm::wasm_opcodes::WasmOpcode;
use crate::test_::unittests::base::smallmap_unittest::MoveOnlyType;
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
use crate::test_::unittests::test_utils::CrashKeyStoreEntry;
use crate::test_::unittests::wasm::run_wasm_simd_unittest::ShuffleKey;
use crate::test_::unittests::wasm::simd_cross_compiler_determinism_fuzztest::{FuzzBinopOp, FuzzExtMulPairwiseTree};
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::{
    ArrayType, FieldType, FunctionType, Module, NumType, RecursionGroup, RefType, StructType, SubType, ValType,
};
use crate::test_::unittests::zone::zone_vector_unittest::{CopyAssignable, MoveAssignable, NotAssignable};
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain::Domain;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImplCorpusType;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_grammar_impl::ASTNode;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::regexp_dfa::RegexpDFAEdge;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::PolymorphicMatcher;
use crate::third_party::re2::src::re2::prefilter::LengthThenLex;
use crate::third_party::re2::src::re2::regexp::{Regexp, RuneRange, RuneRangeLess};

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

pub const IN_PLACE_TYPE_I32_ARRAY: in_place_type_t<array<i32, 4>> =
    in_place_type_t::<array<i32, 4>> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_U8_ARRAY: in_place_type_t<array<u8, 16>> =
    in_place_type_t::<array<u8, 16>> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_SIMD128_ARRAY: in_place_type_t<array<Simd128, 2>> =
    in_place_type_t::<array<Simd128, 2>> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_SIMD128_ARRAY_2: in_place_type_t<array<Simd128, 3>> =
    in_place_type_t::<array<Simd128, 3>> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_SIMD128_ARRAY_3: in_place_type_t<array<Simd128, 4>> =
    in_place_type_t::<array<Simd128, 4>> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_COPYABLE_ANY_LIST: in_place_type_t<list<CopyableAny, allocator<CopyableAny>>> =
    in_place_type_t::<list<CopyableAny, allocator<CopyableAny>>> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_ELEMENT_OF_IMPL_CORPUS_TYPE_LIST: in_place_type_t<
    list<ElementOfImplCorpusType, allocator<usize>>,
> = in_place_type_t::<list<ElementOfImplCorpusType, allocator<usize>>> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_I32_LIST: in_place_type_t<list<i32, allocator<i32>>> =
    in_place_type_t::<list<i32, allocator<i32>>> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_I8_LIST_TUPLE: in_place_type_t<list<TupleI8, allocator<TupleI8>>> =
    in_place_type_t::<list<TupleI8, allocator<TupleI8>>> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_LIST: in_place_type_t<ListElementOfImplCorpusType> =
    in_place_type_t::<ListElementOfImplCorpusType> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_LIST_2: in_place_type_t<
    list<TupleElementOfImplCorpusTypeU8, allocator<TupleElementOfImplCorpusTypeU8>>,
> = in_place_type_t::<list<TupleElementOfImplCorpusTypeU8, allocator<TupleElementOfImplCorpusTypeU8>>> {
    _empty: 0,
    _of: std::marker::PhantomData,
};

pub const IN_PLACE_TYPE_U8_LIST_TUPLE: in_place_type_t<list<TupleU8ListU8, allocator<TupleU8ListU8>>> =
    in_place_type_t::<list<TupleU8ListU8, allocator<TupleU8ListU8>>> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_STRING_LIST: in_place_type_t<
    list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>,
> = in_place_type_t::<list<TupleStringBasicStringCopyableAny, allocator<TupleStringBasicStringCopyableAny>>> {
    _empty: 0,
    _of: std::marker::PhantomData,
};

pub const IN_PLACE_TYPE_I8_LIST_VARIANT: in_place_type_t<list<TupleI8Variant, allocator<TupleI8Variant>>> =
    in_place_type_t::<list<TupleI8Variant, allocator<TupleI8Variant>>> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_VARIANT_3: in_place_type_t<
    list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>,
> = in_place_type_t::<list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>> {
    _empty: 0,
    _of: std::marker::PhantomData,
};

pub const IN_PLACE_TYPE_VARIANT_TUPLE: in_place_type_t<
    list<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>,
> = in_place_type_t::<
    list<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>,
> {
    _empty: 0,
    _of: std::marker::PhantomData,
};

pub const IN_PLACE_TYPE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_VARIANT_8: in_place_type_t<
    list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>,
> = in_place_type_t::<
    list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>,
> {
    _empty: 0,
    _of: std::marker::PhantomData,
};

pub const IN_PLACE_TYPE_U8_LIST: in_place_type_t<
    list<TupleU8ElementOfImplCorpusType, allocator<TupleU8ElementOfImplCorpusType>>,
> = in_place_type_t::<list<TupleU8ElementOfImplCorpusType, allocator<TupleU8ElementOfImplCorpusType>>> {
    _empty: 0,
    _of: std::marker::PhantomData,
};

pub const IN_PLACE_TYPE_TUPLE_VARIANT_LIST: in_place_type_t<list<VariantVariant, allocator<VariantVariant>>> =
    in_place_type_t::<list<VariantVariant, allocator<VariantVariant>>> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_STRING_MAP: in_place_type_t<MapValueString> =
    in_place_type_t::<MapValueString> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_STRING_PAIR: in_place_type_t<pair<string, Value>> =
    in_place_type_t::<pair<string, Value>> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_I32_SET: in_place_type_t<SetI32Allocator> =
    in_place_type_t::<SetI32Allocator> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_STRING_BASIC_STRING: in_place_type_t<string> =
    in_place_type_t::<string> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_BOOL_TUPLE: in_place_type_t<TupleBool> =
    in_place_type_t::<TupleBool> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_I8_TUPLE_TUPLE: in_place_type_t<TupleI8> =
    in_place_type_t::<TupleI8> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_F64_TUPLE: in_place_type_t<TupleF64> =
    in_place_type_t::<TupleF64> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_COPYABLE_ANY_TUPLE: InPlaceTypeTCopyableAnyTuple =
    InPlaceTypeTCopyableAnyTuple { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_COPYABLE_ANY_TUPLE_2: in_place_type_t<tuple<CopyableAny, CopyableAny, CopyableAny>> =
    in_place_type_t::<tuple<CopyableAny, CopyableAny, CopyableAny>> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_COPYABLE_ANY_TUPLE_3: in_place_type_t<TupleCopyableAnyCopyableAny> =
    in_place_type_t::<TupleCopyableAnyCopyableAny> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_COPYABLE_ANY_TUPLE_4: in_place_type_t<TupleCopyableAny> =
    in_place_type_t::<TupleCopyableAny> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE: in_place_type_t<
    tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny>,
> = in_place_type_t::<tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny>> {
    _empty: 0,
    _of: std::marker::PhantomData,
};

pub const IN_PLACE_TYPE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_2: in_place_type_t<TupleElementOfImplCorpusTypeCopyableAny> =
    in_place_type_t::<TupleElementOfImplCorpusTypeCopyableAny> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_3: InPlaceTypeTElementOfImplCorpusTypeTupleCopyableAny =
    InPlaceTypeTElementOfImplCorpusTypeTupleCopyableAny { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_4: in_place_type_t<
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
> = in_place_type_t::<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny> {
    _empty: 0,
    _of: std::marker::PhantomData,
};

pub const IN_PLACE_TYPE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_5: in_place_type_t<
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2,
> = in_place_type_t::<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2> {
    _empty: 0,
    _of: std::marker::PhantomData,
};

pub const IN_PLACE_TYPE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_6:
    InPlaceTypeTElementOfImplCorpusTypeTupleElementOfImplCorpusType =
    InPlaceTypeTElementOfImplCorpusTypeTupleElementOfImplCorpusType { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_7: in_place_type_t<
    tuple_13<ElementOfImplCorpusType, u8, bool>,
> = in_place_type_t::<tuple_13<ElementOfImplCorpusType, u8, bool>> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_8: in_place_type_t<
    tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>,
> = in_place_type_t::<tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>> {
    _empty: 0,
    _of: std::marker::PhantomData,
};

pub const IN_PLACE_TYPE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_9: in_place_type_t<
    TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
> = in_place_type_t::<TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny> {
    _empty: 0,
    _of: std::marker::PhantomData,
};

pub const IN_PLACE_TYPE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_10: in_place_type_t<TupleElementOfImplCorpusTypeU8> =
    in_place_type_t::<TupleElementOfImplCorpusTypeU8> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_11: in_place_type_t<tuple_1_4> =
    in_place_type_t::<tuple_1_4> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_AST_NODE_TUPLE: in_place_type_t<tuple<ASTNode, CopyableAny, CopyableAny>> =
    in_place_type_t::<tuple<ASTNode, CopyableAny, CopyableAny>> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_I32_TUPLE: in_place_type_t<tuple<i32, i32, tuple_1_3>> =
    in_place_type_t::<tuple<i32, i32, tuple_1_3>> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_I32_TUPLE_2: in_place_type_t<TupleI32I32U8Allocator> =
    in_place_type_t::<TupleI32I32U8Allocator> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_I32_TUPLE_3: in_place_type_t<TupleI32I32U8> =
    in_place_type_t::<TupleI32I32U8> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_I32_TUPLE_4: in_place_type_t<tuple_1_3> =
    in_place_type_t::<tuple_1_3> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_I32_ARRAY_TUPLE: in_place_type_t<TupleArray<array<i32, 4>>> =
    in_place_type_t::<TupleArray<array<i32, 4>>> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_SIMD128_TUPLE: in_place_type_t<TupleSimd128ArraySimd128> =
    in_place_type_t::<TupleSimd128ArraySimd128> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_COPYABLE_ANY_LIST_TUPLE: InPlaceTypeTCopyableAnyList =
    InPlaceTypeTCopyableAnyList { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_I32_LIST_TUPLE: InPlaceTypeTI32 = InPlaceTypeTI32 { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_U8_TUPLE_LIST_2: in_place_type_t<TupleU8ListTupleU8> =
    in_place_type_t::<TupleU8ListTupleU8> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_STRING_TUPLE_LIST: InPlaceTypeTString =
    InPlaceTypeTString { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_VARIANT_4: InPlaceTypeTElementOfImplCorpusTypeTupleVariant =
    InPlaceTypeTElementOfImplCorpusTypeTupleVariant { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_TUPLE_LIST: in_place_type_t<TupleVariant> =
    in_place_type_t::<TupleVariant> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_TUPLE_VARIANT_VARIANT: InPlaceTypeTTuple =
    InPlaceTypeTTuple { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_U8_TUPLE_LIST: in_place_type_t<TupleU8ListU8> =
    in_place_type_t::<TupleU8ListU8> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_VARIANT_LIST: InPlaceTypeTVariant =
    InPlaceTypeTVariant { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_I32_SET_TUPLE: in_place_type_t<TupleI32Set> =
    in_place_type_t::<TupleI32Set> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_STRING_TUPLE: in_place_type_t<TupleStringBasicStringCopyableAny> =
    in_place_type_t::<TupleStringBasicStringCopyableAny> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_STRING_TUPLE_2: in_place_type_t<TupleStringBasicStringString> =
    in_place_type_t::<TupleStringBasicStringString> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_STRING_TUPLE_3: in_place_type_t<TupleStringBasicStringFlagsU8> =
    in_place_type_t::<TupleStringBasicStringFlagsU8> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_STRING_TUPLE_4: in_place_type_t<TupleStringBasicStringFlagsU16> =
    in_place_type_t::<TupleStringBasicStringFlagsU16> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_STRING_TUPLE_5: in_place_type_t<TupleStringBasicStringI8> =
    in_place_type_t::<TupleStringBasicStringI8> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_COPYABLE_ANY_TUPLE_TUPLE: in_place_type_t<TupleCopyableAnyTupleCopyableAny> =
    in_place_type_t::<TupleCopyableAnyTupleCopyableAny> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_COPYABLE_ANY_TUPLE_TUPLE_2: in_place_type_t<TupleTuple<TupleCopyableAny>> =
    in_place_type_t::<TupleTuple<TupleCopyableAny>> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_TUPLE: in_place_type_t<TupleTuple<tuple_1_4>> =
    in_place_type_t::<TupleTuple<tuple_1_4>> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_U8_TUPLE_TUPLE: in_place_type_t<TupleU8Tuple> =
    in_place_type_t::<TupleU8Tuple> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_VARIANT_9: in_place_type_t<
    TupleElementOfImplCorpusTypeTuple,
> = in_place_type_t::<TupleElementOfImplCorpusTypeTuple> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_I8_TUPLE_VARIANT: in_place_type_t<TupleI8Variant> =
    in_place_type_t::<TupleI8Variant> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_ELEMENT_OF_IMPL_CORPUS_TYPE_VARIANT_TUPLE: in_place_type_t<
    crate::lib::tuple::TupleElementOfImplCorpusTypeVariant,
> = in_place_type_t::<crate::lib::tuple::TupleElementOfImplCorpusTypeVariant> {
    _empty: 0,
    _of: std::marker::PhantomData,
};

pub const IN_PLACE_TYPE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_VARIANT_2: in_place_type_t<
    TupleElementOfImplCorpusTypeVariant,
> = in_place_type_t::<TupleElementOfImplCorpusTypeVariant> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_TUPLE_VARIANT_LIST_2: in_place_type_t<TupleElementOfImplCorpusTypeVariantList> =
    in_place_type_t::<TupleElementOfImplCorpusTypeVariantList> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_VARIANT_7: in_place_type_t<
    TupleElementOfImplCorpusTypeVariantVariant,
> = in_place_type_t::<TupleElementOfImplCorpusTypeVariantVariant> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_FLAG_TUPLE: in_place_type_t<TupleFlagVariant> =
    in_place_type_t::<TupleFlagVariant> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_I32_VECTOR_TUPLE: in_place_type_t<TupleI32VectorI32> =
    in_place_type_t::<TupleI32VectorI32> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_MODULE_TUPLE: in_place_type_t<TupleModule> =
    in_place_type_t::<TupleModule> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_U8_TUPLE: in_place_type_t<TupleU8ElementOfImplCorpusType> =
    in_place_type_t::<TupleU8ElementOfImplCorpusType> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_U32_TUPLE: in_place_type_t<tuple_1_5> =
    in_place_type_t::<tuple_1_5> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_MODULE_GRAPH_SPEC_TUPLE: in_place_type_t<TupleModuleGraphSpec> =
    in_place_type_t::<TupleModuleGraphSpec> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_WASM_OPCODE_TUPLE: in_place_type_t<TupleWasmOpcodeBoolSimd128> =
    in_place_type_t::<TupleWasmOpcodeBoolSimd128> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_WASM_OPCODE_TUPLE_2: in_place_type_t<tuple<WasmOpcode, Float32, Float32>> =
    in_place_type_t::<tuple<WasmOpcode, Float32, Float32>> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_WASM_OPCODE_TUPLE_3: in_place_type_t<TupleWasmOpcode> =
    in_place_type_t::<TupleWasmOpcode> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_WASM_OPCODE_TUPLE_4: in_place_type_t<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp> =
    in_place_type_t::<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_WASM_OPCODE_TUPLE_5: in_place_type_t<TupleWasmOpcodeSimd128Simd128> =
    in_place_type_t::<TupleWasmOpcodeSimd128Simd128> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_WASM_OPCODE_TUPLE_6: in_place_type_t<TupleWasmOpcodeWasmOpcodeSimd128> =
    in_place_type_t::<TupleWasmOpcodeWasmOpcodeSimd128> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_I8_VARIANT: InPlaceTypeTI8 = InPlaceTypeTI8 { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_COPYABLE_ANY_VARIANT: in_place_type_t<VariantCopyableAny> =
    in_place_type_t::<VariantCopyableAny> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_COPYABLE_ANY_VARIANT_2: in_place_type_t<variant<TraitsString, CopyConstructorStringTuple>> =
    in_place_type_t::<variant<TraitsString, CopyConstructorStringTuple>> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_ELEMENT_OF_IMPL_CORPUS_TYPE_VARIANT: in_place_type_t<
    variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>,
> = in_place_type_t::<variant<TraitsElementOfImplCorpusType, CopyConstructorElementOfImplCorpusType>> {
    _empty: 0,
    _of: std::marker::PhantomData,
};

pub const IN_PLACE_TYPE_ELEMENT_OF_IMPL_CORPUS_TYPE_VARIANT_2: InPlaceTypeTElementOfImplCorpusTypeVariantI32 =
    InPlaceTypeTElementOfImplCorpusTypeVariantI32 { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_ELEMENT_OF_IMPL_CORPUS_TYPE_VARIANT_3: in_place_type_t<VariantI8TupleU8> =
    in_place_type_t::<VariantI8TupleU8> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_ELEMENT_OF_IMPL_CORPUS_TYPE_VARIANT_4: in_place_type_t<VariantI8TupleU16> =
    in_place_type_t::<VariantI8TupleU16> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_ELEMENT_OF_IMPL_CORPUS_TYPE_VARIANT_5: InPlaceTypeTElementOfImplCorpusTypeVariantU32 =
    InPlaceTypeTElementOfImplCorpusTypeVariantU32 { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_VARIANT: in_place_type_t<
    variant_3<8, CopyAssignmentElementOfImplCorpusType>,
> = in_place_type_t::<variant_3<8, CopyAssignmentElementOfImplCorpusType>> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_VARIANT_5: in_place_type_t<VariantElementOfImplCorpusType> =
    in_place_type_t::<VariantElementOfImplCorpusType> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_LIST: in_place_type_t<VariantVariant> =
    in_place_type_t::<VariantVariant> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_ELEMENT_OF_IMPL_CORPUS_TYPE_TUPLE_VARIANT_6: in_place_type_t<
    variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple>,
> = in_place_type_t::<variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple>> {
    _empty: 0,
    _of: std::marker::PhantomData,
};

pub const IN_PLACE_TYPE_FLAG_VARIANT: InPlaceTypeTFlag = InPlaceTypeTFlag { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_GENERIC_KIND_VARIANT: InPlaceTypeTGenericKind =
    InPlaceTypeTGenericKind { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_FUNCTION_TYPE_VARIANT: in_place_type_t<variant_3<8, CopyAssignmentArrayType>> =
    in_place_type_t::<variant_3<8, CopyAssignmentArrayType>> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_NUM_TYPE_VARIANT: in_place_type_t<VariantNumType> =
    in_place_type_t::<VariantNumType> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_VALUE_VECTOR: in_place_type_t<vector<Value, allocator<Value>>> =
    in_place_type_t::<vector<Value, allocator<Value>>> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_REGEXP_DFA_EDGE: in_place_type_t<vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>> =
    in_place_type_t::<vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_I32_VECTOR: in_place_type_t<vector<i32, allocator<i32>>> =
    in_place_type_t::<vector<i32, allocator<i32>>> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_U8_VECTOR: in_place_type_t<vector<u8, allocator<u8>>> =
    in_place_type_t::<vector<u8, allocator<u8>>> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_U16_VECTOR: in_place_type_t<vector<u16, allocator<u16>>> =
    in_place_type_t::<vector<u16, allocator<u16>>> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_DRIVER_ACTION_SPEC_VECTOR: in_place_type_t<
    vector<DriverActionSpec, allocator<DriverActionSpec>>,
> = in_place_type_t::<vector<DriverActionSpec, allocator<DriverActionSpec>>> {
    _empty: 0,
    _of: std::marker::PhantomData,
};

pub const IN_PLACE_TYPE_EDGE_SPEC_VECTOR: in_place_type_t<vector<EdgeSpec, allocator<EdgeSpec>>> =
    in_place_type_t::<vector<EdgeSpec, allocator<EdgeSpec>>> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_SOURCE_MODULE_SPEC_VECTOR: in_place_type_t<
    vector<SourceModuleSpec, allocator<SourceModuleSpec>>,
> = in_place_type_t::<vector<SourceModuleSpec, allocator<SourceModuleSpec>>> {
    _empty: 0,
    _of: std::marker::PhantomData,
};

pub const IN_PLACE_TYPE_STMT_SPEC_VECTOR: in_place_type_t<vector<StmtSpec, allocator<StmtSpec>>> =
    in_place_type_t::<vector<StmtSpec, allocator<StmtSpec>>> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_SYNTHETIC_MODULE_KIND_VECTOR: in_place_type_t<
    vector<SyntheticModuleKind, allocator<SyntheticModuleKind>>,
> = in_place_type_t::<vector<SyntheticModuleKind, allocator<SyntheticModuleKind>>> {
    _empty: 0,
    _of: std::marker::PhantomData,
};

pub const IN_PLACE_TYPE_FUZZ_BINOP_OP_VECTOR: in_place_type_t<vector<FuzzBinopOp, allocator<FuzzBinopOp>>> =
    in_place_type_t::<vector<FuzzBinopOp, allocator<FuzzBinopOp>>> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_FIELD_TYPE_VECTOR: in_place_type_t<vector<FieldType, allocator<FieldType>>> =
    in_place_type_t::<vector<FieldType, allocator<FieldType>>> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_MODULE_VECTOR: in_place_type_t<vector<Module, allocator<Module>>> =
    in_place_type_t::<vector<Module, allocator<Module>>> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_RECURSION_GROUP_VECTOR: in_place_type_t<vector<RecursionGroup, allocator<RecursionGroup>>> =
    in_place_type_t::<vector<RecursionGroup, allocator<RecursionGroup>>> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_SUB_TYPE_VECTOR: in_place_type_t<vector<SubType, allocator<SubType>>> =
    in_place_type_t::<vector<SubType, allocator<SubType>>> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_VAL_TYPE_VECTOR: in_place_type_t<vector<ValType, allocator<ValType>>> =
    in_place_type_t::<vector<ValType, allocator<ValType>>> { _empty: 0, _of: std::marker::PhantomData };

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

pub const IN_PLACE_TYPE_FLAGS: in_place_type_t<Flags<i32, i32, i32>> =
    in_place_type_t::<Flags<i32, i32, i32>> { _empty: 0, _of: std::marker::PhantomData };

pub const IN_PLACE_TYPE_SHARED_FLAG: in_place_type_t<SharedFlag> =
    in_place_type_t::<SharedFlag> { _empty: 0, _of: std::marker::PhantomData };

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
    pub unsafe fn __less(this: *const Self) -> bool {
        let result = (*(*this).__comp).call((*this).__lhs, (*this).__rhs);
        result
    }

    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result = (*(*this).__comp).call((*this).__rhs, (*this).__lhs);
        result
    }
}

impl __lazy_compare_result<RuneRangeLess, RuneRange> {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result = (*(*this).__comp).call(*(*this).__lhs, *(*this).__rhs);
        result
    }

    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result = (*(*this).__comp).call(*(*this).__rhs, *(*this).__lhs);
        result
    }
}

impl __lazy_compare_result<LessVoid, UseCounterFeature> {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result = (*(*this).__comp).call_use_counter_feature(*(*this).__lhs, *(*this).__rhs);
        result
    }

    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result = (*(*this).__comp).call_use_counter_feature(*(*this).__rhs, *(*this).__lhs);
        result
    }
}

impl __lazy_compare_result<LessVoid, MachineRepresentation> {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result = (*(*this).__comp).call_machine_representation(*(*this).__lhs, *(*this).__rhs);
        result
    }

    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result = (*(*this).__comp).call_machine_representation(*(*this).__rhs, *(*this).__lhs);
        result
    }
}

impl __lazy_compare_result<LessVoid, InterpreterStateKey> {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result = (*(*this).__comp).call_interpreter_state_key(*(*this).__lhs, *(*this).__rhs);
        result
    }

    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result = (*(*this).__comp).call_interpreter_state_key(*(*this).__rhs, *(*this).__lhs);
        result
    }
}

impl __lazy_compare_result<LessVoid, ShuffleKey> {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result = (*(*this).__comp).call_shuffle_key(*(*this).__lhs, *(*this).__rhs);
        result
    }

    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result = (*(*this).__comp).call_shuffle_key(*(*this).__rhs, *(*this).__lhs);
        result
    }
}

impl __lazy_compare_result<CompareOperandModuloType, InstructionOperand> {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result = (*(*this).__comp).call((*this).__lhs, (*this).__rhs);
        result
    }

    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result = (*(*this).__comp).call((*this).__rhs, (*this).__lhs);
        result
    }
}

impl __lazy_compare_result<PositionTableEntryComparer, PositionTableEntry> {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result = (*(*this).__comp).call(*(*this).__lhs, *(*this).__rhs);
        result
    }

    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result = (*(*this).__comp).call(*(*this).__rhs, *(*this).__lhs);
        result
    }
}

impl PairI32Vector {
    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        Self {
            first: vector::<i32, allocator<i32>>::new_copy(&raw const (*other).first),
            second: vector::<i32, allocator<i32>>::new_copy(&raw const (*other).second),
        }
    }

    #[inline]
    pub unsafe fn with_t1_i32(
        __t1: *const vector<i32, allocator<i32>>,
        __t2: *const vector<i32, allocator<i32>>,
    ) -> Self {
        Self {
            first: vector::<i32, allocator<i32>>::new_copy(__t1),
            second: vector::<i32, allocator<i32>>::new_copy(__t2),
        }
    }
}

impl pair<string, CapturedOperation> {
    #[inline]
    pub unsafe fn construct_move_string_const(this: *mut Self, other: *mut Self) {
        (*this).first = string::new_copy(&raw const (*other).first);
        CapturedOperation::construct_move(&raw mut (*this).second, &raw mut (*other).second);
    }
}

impl pair<string, Value> {
    #[inline]
    pub unsafe fn construct_move_string(this: *mut Self, other: *mut Self) {
        (*this).first = string::new_move(&raw mut (*other).first);
        construct_move_value(&raw mut (*this).second, &raw mut (*other).second);
    }

    #[inline]
    pub unsafe fn construct_with_u1_string_basic_string(this: *mut Self, __u1: *mut string, __u2: *mut Value) {
        (*this).first = string::new_move(__u1);
        construct_move_value(&raw mut (*this).second, __u2);
    }

    #[inline]
    pub unsafe fn construct_from_string(this: *mut Self, __p: *const pair<string, Value>) {
        (*this).first = string::new_copy(&raw const (*__p).first);
        construct_copy_value(&raw mut (*this).second, &raw const (*__p).second);
    }

    #[inline]
    pub unsafe fn construct_from_pair(this: *mut Self, __p: *mut pair<string, Value>) {
        (*this).first = string::new_move(&raw mut (*__p).first);
        construct_move_value(&raw mut (*this).second, &raw mut (*__p).second);
    }
}

impl pair<SmallMapIteratorI32Pair, bool> {
    #[inline]
    pub unsafe fn new_small_map_iterator() -> Self { Self { first: SmallMapIteratorI32Pair::new(), second: false } }
}

impl PairI8Vector {
    #[inline]
    pub unsafe fn with_t1_i8(__t1: *const vector<i8, allocator<i8>>, __t2: *const vector<i32, allocator<i32>>) -> Self {
        Self {
            first: vector::<i8, allocator<i8>>::new_copy_vector(__t1),
            second: vector::<i32, allocator<i32>>::new_copy(__t2),
        }
    }
}

impl PairStringBasicStringCrashKeyStoreEntry {
    #[inline]
    pub unsafe fn with_u1_str_ref(__u1: *const i8, __u2: *mut *mut rt::c_void) -> Self {
        Self {
            first: string::with_s(__u1, rt::zeroed!(allocator<i8>)),
            second: unique_ptr::<CrashKeyStoreEntry, default_delete<CrashKeyStoreEntry>>::from_mutrtcvoid(
                std::ptr::null_mut::<rt::c_void>(),
            ),
        }
    }
}

impl pair<string, Global<v8_script::Module>> {
    #[inline]
    pub unsafe fn construct_with_u1_string_ref(
        this: *mut Self,
        __u1: *mut string,
        __u2: *mut Global<v8_script::Module>,
    ) {
        (*this).first = string::new_copy(__u1);
        Global::<v8_script::Module>::construct_move(&raw mut (*this).second, __u2);
    }
}

impl pair<string_view, string_view> {
    #[inline]
    pub unsafe fn with_u1_string_view(__u1: string_view, __u2: *const string) -> Self {
        Self { first: __u1, second: string::to_string_view(__u2) }
    }

    #[inline]
    pub unsafe fn with_u1_string_view_basic_string(__u1: string_view, __u2: *mut string) -> Self {
        Self { first: __u1, second: string::to_string_view(__u2) }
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

impl pair<*const i8, Handle<Object>> {
    #[inline]
    pub unsafe fn from_pair(__p: pair<*const i8, Handle<Boolean>>) -> Self {
        Self { first: __p.first, second: Handle::<Object>::from_handle::<Boolean>(__p.second) }
    }

    #[inline]
    pub unsafe fn from_pair_heap_number(__p: pair<*const i8, Handle<HeapNumber>>) -> Self {
        Self { first: __p.first, second: Handle::<Object>::from_handle::<HeapNumber>(__p.second) }
    }

    #[inline]
    pub unsafe fn from_pair_null(__p: pair<*const i8, Handle<Null>>) -> Self {
        Self { first: __p.first, second: Handle::<Object>::from_handle::<Null>(__p.second) }
    }

    #[inline]
    pub unsafe fn from_pair_smi(__p: pair<*const i8, Handle<Smi>>) -> Self {
        Self { first: __p.first, second: Handle::<Object>::from_handle::<Smi>(__p.second) }
    }

    #[inline]
    pub unsafe fn from_pair_string(__p: pair<*const i8, Handle<String>>) -> Self {
        Self { first: __p.first, second: Handle::<Object>::from_handle::<String>(__p.second) }
    }

    #[inline]
    pub unsafe fn from_pair_true(__p: pair<*const i8, Handle<True>>) -> Self {
        Self { first: __p.first, second: Handle::<Object>::from_handle::<True>(__p.second) }
    }

    #[inline]
    pub unsafe fn from_pair_undefined(__p: pair<*const i8, Handle<Undefined>>) -> Self {
        Self { first: __p.first, second: Handle::<Object>::from_handle::<Undefined>(__p.second) }
    }

    #[inline]
    pub unsafe fn from_pair_number(__p: pair<*const i8, Handle<Number>>) -> Self {
        Self { first: __p.first, second: Handle::<Object>::from_handle::<Number>(__p.second) }
    }
}

impl pair<string, bool> {
    #[inline]
    pub unsafe fn from_pair_bool(__p: *mut pair<*mut i8, bool>) -> Self {
        Self { first: string::with_s((*__p).first, rt::zeroed!(allocator<i8>)), second: (*__p).second }
    }
}

impl pair<string, Handle<Object>> {
    #[inline]
    pub unsafe fn from_pair(__p: *mut pair<*const i8, Handle<Smi>>) -> Self {
        Self {
            first: string::with_s((*__p).first, rt::zeroed!(allocator<i8>)),
            second: Handle::<Object>::from_handle::<Smi>((*__p).second),
        }
    }

    #[inline]
    pub unsafe fn from_pair_smi(__p: *mut pair<string, Handle<Smi>>) -> Self {
        Self {
            first: string::new_move(&raw mut (*__p).first),
            second: Handle::<Object>::from_handle::<Smi>((*__p).second),
        }
    }
}

impl pair<i32, i32> {
    #[inline]
    pub unsafe fn with_piecewise_construct_t_0_i32(
        p1: piecewise_construct_t,
        __first_args: *mut tuple_1_2<*mut i32>,
        __second_args: *mut tuple_1<*const i32>,
        p4: __integer_sequence_0,
        p5: __integer_sequence_0,
    ) -> Self {
        Self { first: *get_mut_tuple_ref_3::<i32>(__first_args), second: *get_mut_tuple_ref_2::<i32>(__second_args) }
    }
}

impl rt::Destroy for pair<string, i32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<string, i32>) { pair::<string, i32>::destroy_2(this) }
}

impl rt::Destroy for pair<usize, string> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<usize, string>) { pair::<usize, string>::destroy::<(), 0>(this) }
}

impl rt::Destroy for pair<CrashKeyId, string> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<CrashKeyId, string>) { pair::<CrashKeyId, string>::destroy::<(), 0>(this) }
}

impl rt::Destroy for PairU8SpanTestObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut PairU8SpanTestObject) { PairU8SpanTestObject::destroy_4(this) }
}

impl rt::Destroy for pair<string, Value> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<string, Value>) { pair::<string, Value>::destroy_4(this) }
}

impl rt::Destroy for pair<string, *mut Regexp> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<string, *mut Regexp>) { pair::<string, *mut Regexp>::destroy_2(this) }
}

impl rt::Destroy for pair<string, ByteSize> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<string, ByteSize>) { pair::<string, ByteSize>::destroy_2(this) }
}

impl rt::Destroy for pair<string, Handle<Object>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<string, Handle<Object>>) { pair::<string, Handle<Object>>::destroy_2(this) }
}

impl rt::Destroy for pair<string, Handle<Smi>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<string, Handle<Smi>>) { pair::<string, Handle<Smi>>::destroy_2(this) }
}

impl rt::Destroy for pair<string, CanonicalTypeIndex> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<string, CanonicalTypeIndex>) {
        pair::<string, CanonicalTypeIndex>::destroy_2(this)
    }
}

impl rt::Destroy for PairMaglevCompilationInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut PairMaglevCompilationInfo) { PairMaglevCompilationInfo::destroy_5(this) }
}

impl rt::Destroy for PairI32Vector {
    #[inline(always)]
    unsafe fn destroy(this: *mut PairI32Vector) { PairI32Vector::destroy_3(this) }
}

impl rt::Destroy for PairI8Vector {
    #[inline(always)]
    unsafe fn destroy(this: *mut PairI8Vector) { PairI8Vector::destroy_3(this) }
}

impl rt::Destroy for pair<PolymorphicMatcher<HasSubstrMatcher>, LineAndColumn> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<PolymorphicMatcher<HasSubstrMatcher>, LineAndColumn>) {
        pair::<PolymorphicMatcher<HasSubstrMatcher>, LineAndColumn>::destroy_2(this)
    }
}

impl rt::Destroy for pair<Local<Promise>, shared_ptr<WasmStreaming>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<Local<Promise>, shared_ptr<WasmStreaming>>) {
        pair::<Local<Promise>, shared_ptr<WasmStreaming>>::destroy::<(), 0>(this)
    }
}

impl rt::Destroy for PairVirtualMemory {
    #[inline(always)]
    unsafe fn destroy(this: *mut PairVirtualMemory) { PairVirtualMemory::destroy_3(this) }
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
    __t1: *mut unique_ptr<MaglevCompilationInfo, default_delete<MaglevCompilationInfo>>,
    __t2: *mut *mut Graph,
) -> PairMaglevCompilationInfo {
    PairMaglevCompilationInfo::with_u1_5::<*mut unique_ptr<MaglevCompilationInfo, default_delete<MaglevCompilationInfo>>>(
        __t1, __t2,
    )
}

pub unsafe fn __try_key_extraction_impl_i8(
    p1: __priority_tag_0,
    p2: HashTableEmplaceUniqueClosureStringHashValueTypeI8,
    __without_key: impl Fn(*mut pair<*mut i8, bool>) -> pair<__hash_iterator<*mut HashNodeBoolString>, bool> + Copy,
    __args: *mut pair<*mut i8, bool>,
) -> pair<__hash_iterator<*mut HashNodeBoolString>, bool> {
    __without_key(__args)
}

pub unsafe fn __try_key_extraction_impl_str(
    p1: __priority_tag_0,
    p2: HashTableEmplaceUniqueClosureMutrtcvoid,
    __without_key: impl Fn(*mut *const i8, *mut *mut rt::c_void) -> PairStringHashValueType + Copy,
    __args: *mut *const i8,
    __args_2: *mut *mut rt::c_void,
) -> PairStringHashValueType {
    __without_key(__args, __args_2)
}

pub unsafe fn __try_key_extraction_impl_closure_copy_assignable(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const *const CopyAssignable, *const *const CopyAssignable) -> PairCopyAssignableTreeIterator + Copy,
    p3: impl Fn(*const CopyAssignable) -> PairCopyAssignableTreeIterator + Copy,
    __arg: *const *const CopyAssignable,
) -> PairCopyAssignableTreeIterator {
    __with_key(__arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_closure_move_assignable(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const *const MoveAssignable, *const *const MoveAssignable) -> PairMoveAssignableTreeIterator + Copy,
    p3: impl Fn(*const MoveAssignable) -> PairMoveAssignableTreeIterator + Copy,
    __arg: *const *const MoveAssignable,
) -> PairMoveAssignableTreeIterator {
    __with_key(__arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_closure_not_assignable(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const *const NotAssignable, *const *const NotAssignable) -> PairNotAssignableTreeIterator + Copy,
    p3: impl Fn(*const NotAssignable) -> PairNotAssignableTreeIterator + Copy,
    __arg: *const *const NotAssignable,
) -> PairNotAssignableTreeIterator {
    __with_key(__arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_closure_base_page(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const *mut BasePage, *const *mut BasePage) -> PairBasePageTreeIterator + Copy,
    p3: impl Fn(*mut BasePage) -> PairBasePageTreeIterator + Copy,
    __arg: *const *mut BasePage,
) -> PairBasePageTreeIterator {
    __with_key(__arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_closure_f64(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const f64, *const f64) -> PairF64TreeIterator + Copy,
    p3: impl Fn(f64) -> PairF64TreeIterator + Copy,
    __arg: *const f64,
) -> PairF64TreeIterator {
    __with_key(__arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_closure_f32(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const f32, *const f32) -> PairF32TreeIterator + Copy,
    p3: impl Fn(f32) -> PairF32TreeIterator + Copy,
    __arg: *const f32,
) -> PairF32TreeIterator {
    __with_key(__arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_closure_i32(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const i32, *const i32) + Copy,
    p3: impl Fn(i32) + Copy,
    __arg: *const i32,
) {
    __with_key(__arg, __arg);
}

pub unsafe fn __try_key_extraction_impl_closure_i64(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const i64, *const i64) -> PairI64TreeIterator + Copy,
    p3: impl Fn(i64) -> PairI64TreeIterator + Copy,
    __arg: *const i64,
) -> PairI64TreeIterator {
    __with_key(__arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_closure_isize(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const isize, *const isize) -> PairIsizeTreeIterator + Copy,
    p3: impl Fn(isize) -> PairIsizeTreeIterator + Copy,
    __arg: *const isize,
) -> PairIsizeTreeIterator {
    __with_key(__arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_closure_isize_move(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const isize, *mut isize) -> PairIsizeTreeIterator + Copy,
    p3: impl Fn(isize) -> PairIsizeTreeIterator + Copy,
    __arg: *mut isize,
) -> PairIsizeTreeIterator {
    __with_key(__arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_closure_rune_range(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const RuneRange, *const RuneRange) -> PairRuneRangeTreeIterator + Copy,
    p3: impl Fn(RuneRange) -> PairRuneRangeTreeIterator + Copy,
    __arg: *const RuneRange,
) -> PairRuneRangeTreeIterator {
    __with_key(__arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_closure_rune_range_move(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const RuneRange, *mut RuneRange) -> PairRuneRangeTreeIterator + Copy,
    p3: impl Fn(RuneRange) -> PairRuneRangeTreeIterator + Copy,
    __arg: *mut RuneRange,
) -> PairRuneRangeTreeIterator {
    __with_key(__arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_closure_i16(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const i16, *const i16) -> PairI16TreeIterator + Copy,
    p3: impl Fn(i16) -> PairI16TreeIterator + Copy,
    __arg: *const i16,
) -> PairI16TreeIterator {
    __with_key(__arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_closure_i8(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const i8, *const i8) -> PairI8TreeIterator + Copy,
    p3: impl Fn(i8) -> PairI8TreeIterator + Copy,
    __arg: *const i8,
) -> PairI8TreeIterator {
    __with_key(__arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_closure_u8(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const u8, *const u8) -> PairU8TreeIterator + Copy,
    p3: impl Fn(u8) -> PairU8TreeIterator + Copy,
    __arg: *const u8,
) -> PairU8TreeIterator {
    __with_key(__arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_closure_u64(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const u64, *const u64) -> PairU64TreeIterator + Copy,
    p3: impl Fn(u64) -> PairU64TreeIterator + Copy,
    __arg: *const u64,
) -> PairU64TreeIterator {
    __with_key(__arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_closure_usize(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const usize, *const usize) + Copy,
    p3: impl Fn(usize) + Copy,
    __arg: *const usize,
) {
    __with_key(__arg, __arg);
}

pub unsafe fn __try_key_extraction_impl_closure_u16(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const u16, *const u16) -> PairU16TreeIterator + Copy,
    p3: impl Fn(u16) -> PairU16TreeIterator + Copy,
    __arg: *const u16,
) -> PairU16TreeIterator {
    __with_key(__arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_closure_address_region(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const AddressRegion, *const AddressRegion) + Copy,
    p3: impl Fn(AddressRegion) + Copy,
    __arg: *const AddressRegion,
) {
    __with_key(__arg, __arg);
}

pub unsafe fn __try_key_extraction_impl_closure_normal_page(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const *mut NormalPage, *mut *mut NormalPage) -> PairNormalPageTreeIterator + Copy,
    p3: impl Fn(*mut NormalPage) -> PairNormalPageTreeIterator + Copy,
    __arg: *mut *mut NormalPage,
) -> PairNormalPageTreeIterator {
    __with_key(__arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_closure_position_table_entry(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const PositionTableEntry, *const PositionTableEntry) + Copy,
    p3: impl Fn(PositionTableEntry) + Copy,
    __arg: *const PositionTableEntry,
) {
    __with_key(__arg, __arg);
}

pub unsafe fn __try_key_extraction_impl_closure_smi(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const TaggedSmi, *mut TaggedSmi) -> PairSmiTreeIterator + Copy,
    p3: impl Fn(TaggedSmi) -> PairSmiTreeIterator + Copy,
    __arg: *mut TaggedSmi,
) -> PairSmiTreeIterator {
    __with_key(__arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_closure_op_index(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const OpIndex, *const OpIndex) + Copy,
    p3: impl Fn(OpIndex) + Copy,
    __arg: *const OpIndex,
) {
    __with_key(__arg, __arg);
}

pub unsafe fn __try_key_extraction_impl_closure_node(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const *mut Node, *const *mut Node) -> PairNodeTreeIterator_2 + Copy,
    p3: impl Fn(*mut Node) -> PairNodeTreeIterator_2 + Copy,
    __arg: *const *mut Node,
) -> PairNodeTreeIterator_2 {
    __with_key(__arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_closure_void_move(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const *mut rt::c_void, *mut *mut rt::c_void) -> PairVoidTreeIterator + Copy,
    p3: impl Fn(*mut rt::c_void) -> PairVoidTreeIterator + Copy,
    __arg: *mut *mut rt::c_void,
) -> PairVoidTreeIterator {
    __with_key(__arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_closure_void(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const *mut rt::c_void, *const *mut rt::c_void) + Copy,
    p3: impl Fn(*mut rt::c_void) + Copy,
    __arg: *const *mut rt::c_void,
) {
    __with_key(__arg, __arg);
}

pub unsafe fn __try_key_extraction_impl_with_key_closure_i32(
    p1: __priority_tag_1,
    __with_key: HashTableEmplaceUniqueClosureI32HashValueTypeI32Pair,
    p3: impl Fn(pair<i32, i32>) -> pair<__hash_iterator<*mut HashNodeI32I32HashValueType>, bool> + Copy,
    __arg: *const pair<i32, i32>,
) -> pair<__hash_iterator<*mut HashNodeI32I32HashValueType>, bool> {
    HashTableEmplaceUniqueClosureI32HashValueTypeI32Pair::call(&raw const __with_key, &raw const (*__arg).first, __arg)
}

pub unsafe fn __try_key_extraction_impl_with_key_closure_i32_2(
    p1: __priority_tag_1,
    __with_key: HashTableEmplaceUniqueClosureI32HashValueTypeI32Pair,
    p3: impl Fn(pair<i32, i32>) -> pair<__hash_iterator<*mut HashNodeI32I32HashValueType>, bool> + Copy,
    __arg: *const pair<i32, i32>,
) -> pair<__hash_iterator<*mut HashNodeI32I32HashValueType>, bool> {
    HashTableEmplaceUniqueClosureI32HashValueTypeI32Pair::call_i32_pair(
        &raw const __with_key,
        &raw const (*__arg).first,
        __arg,
    )
}

pub unsafe fn __try_key_extraction_impl_with_key_closure_i32_move(
    p1: __priority_tag_1,
    __with_key: HashTableEmplaceUniqueClosureI32HashValueTypeI32,
    p3: impl Fn(pair<i32, i32>) -> pair<__hash_iterator<*mut HashNodeI32I32HashValueType>, bool> + Copy,
    __arg: *mut pair<i32, i32>,
) -> pair<__hash_iterator<*mut HashNodeI32I32HashValueType>, bool> {
    HashTableEmplaceUniqueClosureI32HashValueTypeI32::call(&raw const __with_key, &raw const (*__arg).first, __arg)
}

pub unsafe fn __try_key_extraction_impl_with_key_closure_i32_move_2(
    p1: __priority_tag_1,
    __with_key: HashTableEmplaceUniqueClosureI32HashValueTypeI32,
    p3: impl Fn(pair<i32, i32>) -> pair<__hash_iterator<*mut HashNodeI32I32HashValueType>, bool> + Copy,
    __arg: *mut pair<i32, i32>,
) -> pair<__hash_iterator<*mut HashNodeI32I32HashValueType>, bool> {
    HashTableEmplaceUniqueClosureI32HashValueTypeI32::call_i32_pair(
        &raw const __with_key,
        &raw const (*__arg).first,
        __arg,
    )
}

pub unsafe fn __try_key_extraction_impl_with_key_i32_move(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const i32, *mut pair<i32, MoveOnlyType<i32>>) -> pair<TreeIteratorI32MoveOnlyType, bool> + Copy,
    p3: impl Fn(*mut pair<i32, MoveOnlyType<i32>>) -> pair<TreeIteratorI32MoveOnlyType, bool> + Copy,
    __arg: *mut pair<i32, MoveOnlyType<i32>>,
) -> pair<TreeIteratorI32MoveOnlyType, bool> {
    __with_key(&raw const (*__arg).first, __arg)
}

pub unsafe fn __try_key_extraction_impl_with_key_i32_move_2(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const i32, *mut pair<i32, Constant>) -> PairI32ValueTypeConstant + Copy,
    p3: impl Fn(*mut pair<i32, Constant>) -> PairI32ValueTypeConstant + Copy,
    __arg: *mut pair<i32, Constant>,
) -> PairI32ValueTypeConstant {
    __with_key(&raw const (*__arg).first, __arg)
}

pub unsafe fn __try_key_extraction_impl_with_key_i32_move_3(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const i32, *mut pair<i32, *mut Block>) -> PairI32ValueTypeBlock + Copy,
    p3: impl Fn(pair<i32, *mut Block>) -> PairI32ValueTypeBlock + Copy,
    __arg: *mut pair<i32, *mut Block>,
) -> PairI32ValueTypeBlock {
    __with_key(&raw const (*__arg).first, __arg)
}

pub unsafe fn __try_key_extraction_impl_with_key_i32(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const i32, *const pair<i32, i32>) + Copy,
    p3: impl Fn(pair<i32, i32>) + Copy,
    __arg: *const pair<i32, i32>,
) {
    __with_key(&raw const (*__arg).first, __arg);
}

pub unsafe fn __try_key_extraction_impl_with_key_string(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const string, *mut pair<string, i32>) -> PairStringValueTypeI32 + Copy,
    p3: impl Fn(*mut pair<string, i32>) -> PairStringValueTypeI32 + Copy,
    __arg: *mut pair<string, i32>,
) -> PairStringValueTypeI32 {
    __with_key(&raw const (*__arg).first, __arg)
}

pub unsafe fn __try_key_extraction_impl_with_key_string_2(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const string, *mut pair<string, CapturedOperation>) -> PairStringValueTypeCapturedOperation + Copy,
    p3: impl Fn(*mut pair<string, CapturedOperation>) -> PairStringValueTypeCapturedOperation + Copy,
    __arg: *mut pair<string, CapturedOperation>,
) -> PairStringValueTypeCapturedOperation {
    __with_key(&raw const (*__arg).first, __arg)
}

pub unsafe fn __try_key_extraction_impl_with_key_string_3(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const string, *mut pair<string, CanonicalTypeIndex>) -> PairStringValueTypeCanonicalTypeIndex
    + Copy,
    p3: impl Fn(*mut pair<string, CanonicalTypeIndex>) -> PairStringValueTypeCanonicalTypeIndex + Copy,
    __arg: *mut pair<string, CanonicalTypeIndex>,
) -> PairStringValueTypeCanonicalTypeIndex {
    __with_key(&raw const (*__arg).first, __arg)
}

pub unsafe fn __try_key_extraction_impl_with_key_closure_usize(
    p1: __priority_tag_1,
    __with_key: HashTableEmplaceUniqueClosureUsizeHashValueTypeString,
    p3: impl Fn(*mut pair<usize, string>) -> pair<__hash_iterator<*mut HashNodeStringBasicStringUsize>, bool> + Copy,
    __arg: *mut pair<usize, string>,
) -> pair<__hash_iterator<*mut HashNodeStringBasicStringUsize>, bool> {
    HashTableEmplaceUniqueClosureUsizeHashValueTypeString::call_usize_pair(
        &raw const __with_key,
        &raw const (*__arg).first,
        __arg,
    )
}

pub unsafe fn __try_key_extraction_impl_with_key_usize(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const usize, *mut pair<usize, MoveOnlyType<usize>>) -> pair<TreeIteratorUsizeMoveOnlyType, bool>
    + Copy,
    p3: impl Fn(*mut pair<usize, MoveOnlyType<usize>>) -> pair<TreeIteratorUsizeMoveOnlyType, bool> + Copy,
    __arg: *mut pair<usize, MoveOnlyType<usize>>,
) -> pair<TreeIteratorUsizeMoveOnlyType, bool> {
    __with_key(&raw const (*__arg).first, __arg)
}

pub unsafe fn __try_key_extraction_impl_with_key_machine_representation(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const MachineRepresentation, *const pair<MachineRepresentation, i32>) + Copy,
    p3: impl Fn(pair<MachineRepresentation, i32>) + Copy,
    __arg: *const pair<MachineRepresentation, i32>,
) {
    __with_key(&raw const (*__arg).first, __arg);
}

pub unsafe fn __try_key_extraction_impl_with_key_instruction_operand(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const InstructionOperand,
        *mut pair<InstructionOperand, MachineRepresentation>,
    ) -> PairInstructionOperandValueTypeMachineRepresentation
    + Copy,
    p3: impl Fn(pair<InstructionOperand, MachineRepresentation>) -> PairInstructionOperandValueTypeMachineRepresentation
    + Copy,
    __arg: *mut pair<InstructionOperand, MachineRepresentation>,
) -> PairInstructionOperandValueTypeMachineRepresentation {
    __with_key(&raw const (*__arg).first, __arg)
}

pub unsafe fn __try_key_extraction_impl_with_key_shuffle_key(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const ShuffleKey, *const pair<ShuffleKey, array<i8, 16>>) + Copy,
    p3: impl Fn(*const pair<ShuffleKey, array<i8, 16>>) + Copy,
    __arg: *const pair<ShuffleKey, array<i8, 16>>,
) {
    __with_key(&raw const (*__arg).first, __arg);
}

pub unsafe fn __try_key_extraction_impl_closure_with_arg2_u32(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const i32, *const i32, *const u32) -> PairI32ValueTypeU32 + Copy,
    p3: impl Fn(*const i32, *const u32) -> PairI32ValueTypeU32 + Copy,
    __arg1: *const i32,
    __arg2: *const u32,
) -> PairI32ValueTypeU32 {
    __with_key(__arg1, __arg1, __arg2)
}

pub unsafe fn __try_key_extraction_impl_closure_with_arg2_u32_ref(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const i32, *mut i32, *mut u32) -> PairI32ValueTypeU32 + Copy,
    p3: impl Fn(*mut i32, *mut u32) -> PairI32ValueTypeU32 + Copy,
    __arg1: *mut i32,
    __arg2: *mut u32,
) -> PairI32ValueTypeU32 {
    __with_key(__arg1, __arg1, __arg2)
}

pub unsafe fn __try_key_extraction_impl_closure_with_arg2_export_snapshot(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const string, *const string, *mut ExportSnapshot) -> PairStringValueTypeExportSnapshot + Copy,
    p3: impl Fn(*const string, *mut ExportSnapshot) -> PairStringValueTypeExportSnapshot + Copy,
    __arg1: *const string,
    __arg2: *mut ExportSnapshot,
) -> PairStringValueTypeExportSnapshot {
    __with_key(__arg1, __arg1, __arg2)
}

pub unsafe fn __try_key_extraction_impl_closure_with_arg2_module(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const string, *mut string, *mut Global<v8_script::Module>) -> pair<TreeIteratorModule, bool> + Copy,
    p3: impl Fn(*mut string, *mut Global<v8_script::Module>) -> pair<TreeIteratorModule, bool> + Copy,
    __arg1: *mut string,
    __arg2: *mut Global<v8_script::Module>,
) -> pair<TreeIteratorModule, bool> {
    __with_key(__arg1, __arg1, __arg2)
}

pub unsafe fn __try_key_extraction_impl_closure_with_arg2_usize(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const usize, *mut usize, *mut MoveOnlyType<usize>) -> pair<TreeIteratorUsizeMoveOnlyType, bool>
    + Copy,
    p3: impl Fn(usize, *mut MoveOnlyType<usize>) -> pair<TreeIteratorUsizeMoveOnlyType, bool> + Copy,
    __arg1: *mut usize,
    __arg2: *mut MoveOnlyType<usize>,
) -> pair<TreeIteratorUsizeMoveOnlyType, bool> {
    __with_key(__arg1, __arg1, __arg2)
}

pub unsafe fn __try_key_extraction_impl_closure_with_arg2_i32(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const MachineRepresentation,
        *mut MachineRepresentation,
        *const i32,
    ) -> PairMachineRepresentationValueTypeI32
    + Copy,
    p3: impl Fn(MachineRepresentation, i32) -> PairMachineRepresentationValueTypeI32 + Copy,
    __arg1: *mut MachineRepresentation,
    __arg2: *const i32,
) -> PairMachineRepresentationValueTypeI32 {
    __with_key(__arg1, __arg1, __arg2)
}

pub unsafe fn __try_key_extraction_impl_closure_with_arg2_allocated_operand(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const MachineRepresentation,
        *mut MachineRepresentation,
        *mut vector<AllocatedOperand, allocator<AllocatedOperand>>,
    ) -> PairMachineRepresentationValueTypeAllocatedOperand
    + Copy,
    p3: impl Fn(
        *mut MachineRepresentation,
        *mut vector<AllocatedOperand, allocator<AllocatedOperand>>,
    ) -> PairMachineRepresentationValueTypeAllocatedOperand
    + Copy,
    __arg1: *mut MachineRepresentation,
    __arg2: *mut vector<AllocatedOperand, allocator<AllocatedOperand>>,
) -> PairMachineRepresentationValueTypeAllocatedOperand {
    __with_key(__arg1, __arg1, __arg2)
}

pub unsafe fn __try_key_extraction_impl_closure_with_arg2_constant_operand(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const MachineRepresentation,
        *mut MachineRepresentation,
        *mut vector<ConstantOperand, allocator<ConstantOperand>>,
    ) -> PairMachineRepresentationValueTypeConstantOperand
    + Copy,
    p3: impl Fn(
        *mut MachineRepresentation,
        *mut vector<ConstantOperand, allocator<ConstantOperand>>,
    ) -> PairMachineRepresentationValueTypeConstantOperand
    + Copy,
    __arg1: *mut MachineRepresentation,
    __arg2: *mut vector<ConstantOperand, allocator<ConstantOperand>>,
) -> PairMachineRepresentationValueTypeConstantOperand {
    __with_key(__arg1, __arg1, __arg2)
}

pub unsafe fn __try_key_extraction_impl_closure_piecewise_construct_t_i32_tuple_tuple(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const i32, piecewise_construct_t, *mut tuple_1<*const i32>, tuple_0) -> PairI32ValueTypeI32 + Copy,
    p3: impl Fn(piecewise_construct_t, tuple_1<*const i32>, tuple_0) -> PairI32ValueTypeI32 + Copy,
    __pc: piecewise_construct_t,
    __tuple1: *mut tuple_1<*const i32>,
    __tuple2: tuple_0,
) -> PairI32ValueTypeI32 {
    __with_key(get_mut_tuple_ref_2::<i32>(__tuple1), __pc, __tuple1, __tuple2)
}

pub unsafe fn __try_key_extraction_impl_closure_piecewise_construct_t_i32_tuple_i32(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const i32,
        piecewise_construct_t,
        *mut tuple_1<*const i32>,
        *mut tuple_1_2<*mut i32>,
    ) -> PairI32ValueTypeI32
    + Copy,
    p3: impl Fn(piecewise_construct_t, tuple_1<*const i32>, tuple_1_2<*mut i32>) -> PairI32ValueTypeI32 + Copy,
    __pc: piecewise_construct_t,
    __tuple1: *mut tuple_1<*const i32>,
    __tuple2: *mut tuple_1_2<*mut i32>,
) -> PairI32ValueTypeI32 {
    __with_key(get_mut_tuple_ref_2::<i32>(__tuple1), __pc, __tuple1, __tuple2)
}

pub unsafe fn __try_key_extraction_impl_closure_piecewise_construct_t_i32_move_i32(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const i32,
        piecewise_construct_t,
        *mut tuple_1_2<*mut i32>,
        *mut tuple_1<*const i32>,
    ) -> PairI32ValueTypeI32
    + Copy,
    p3: impl Fn(piecewise_construct_t, tuple_1_2<*mut i32>, tuple_1<*const i32>) -> PairI32ValueTypeI32 + Copy,
    __pc: piecewise_construct_t,
    __tuple1: *mut tuple_1_2<*mut i32>,
    __tuple2: *mut tuple_1<*const i32>,
) -> PairI32ValueTypeI32 {
    __with_key(get_mut_tuple_ref_3::<i32>(__tuple1), __pc, __tuple1, __tuple2)
}

pub unsafe fn __try_key_extraction_impl_closure_piecewise_construct_t_i32_tuple_tuple_2(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const i32,
        *const piecewise_construct_t,
        *mut tuple_1<*const i32>,
        *mut tuple_0,
    ) -> PairI32ValueTypeString
    + Copy,
    p3: impl Fn(*const piecewise_construct_t, *mut tuple_1<*const i32>, *mut tuple_0) -> PairI32ValueTypeString + Copy,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_1<*const i32>,
    __tuple2: *mut tuple_0,
) -> PairI32ValueTypeString {
    __with_key(get_mut_tuple_ref_2::<i32>(__tuple1), __pc, __tuple1, __tuple2)
}

pub unsafe fn __try_key_extraction_impl_closure_piecewise_construct_t_i32_move_tuple(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const i32,
        *const piecewise_construct_t,
        *mut tuple_1_2<*mut i32>,
        *mut tuple_0,
    ) -> PairI32ValueTypeString
    + Copy,
    p3: impl Fn(*const piecewise_construct_t, *mut tuple_1_2<*mut i32>, *mut tuple_0) -> PairI32ValueTypeString + Copy,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_1_2<*mut i32>,
    __tuple2: *mut tuple_0,
) -> PairI32ValueTypeString {
    __with_key(get_mut_tuple_ref_3::<i32>(__tuple1), __pc, __tuple1, __tuple2)
}

pub unsafe fn __try_key_extraction_impl_closure_piecewise_construct_t_i32_tuple_tuple_3(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const i32,
        piecewise_construct_t,
        *mut tuple_1<*const i32>,
        tuple_0,
    ) -> pair<TreeIteratorI32MoveOnlyType, bool>
    + Copy,
    p3: impl Fn(piecewise_construct_t, tuple_1<*const i32>, tuple_0) -> pair<TreeIteratorI32MoveOnlyType, bool> + Copy,
    __pc: piecewise_construct_t,
    __tuple1: *mut tuple_1<*const i32>,
    __tuple2: tuple_0,
) -> pair<TreeIteratorI32MoveOnlyType, bool> {
    __with_key(get_mut_tuple_ref_2::<i32>(__tuple1), __pc, __tuple1, __tuple2)
}

pub unsafe fn __try_key_extraction_impl_closure_piecewise_construct_t_i32_tuple_tuple_4(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const i32, piecewise_construct_t, *mut tuple_1<*const i32>, tuple_0) -> PairI32ValueTypeMutablePage
    + Copy,
    p3: impl Fn(piecewise_construct_t, tuple_1<*const i32>, tuple_0) -> PairI32ValueTypeMutablePage + Copy,
    __pc: piecewise_construct_t,
    __tuple1: *mut tuple_1<*const i32>,
    __tuple2: tuple_0,
) -> PairI32ValueTypeMutablePage {
    __with_key(get_mut_tuple_ref_2::<i32>(__tuple1), __pc, __tuple1, __tuple2)
}

pub unsafe fn __try_key_extraction_impl_closure_piecewise_construct_t_i32_tuple_tuple_5(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const i32, piecewise_construct_t, *mut tuple_1<*const i32>, tuple_0) -> PairI32ValueTypeBlock
    + Copy,
    p3: impl Fn(piecewise_construct_t, tuple_1<*const i32>, tuple_0) -> PairI32ValueTypeBlock + Copy,
    __pc: piecewise_construct_t,
    __tuple1: *mut tuple_1<*const i32>,
    __tuple2: tuple_0,
) -> PairI32ValueTypeBlock {
    __with_key(get_mut_tuple_ref_2::<i32>(__tuple1), __pc, __tuple1, __tuple2)
}

pub unsafe fn __try_key_extraction_impl_closure_piecewise_construct_t_string_move(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const string,
        *const piecewise_construct_t,
        *mut tuple_1_2<*mut string>,
        *mut tuple_0,
    ) -> PairStringValueTypeI32
    + Copy,
    p3: impl Fn(*const piecewise_construct_t, *mut tuple_1_2<*mut string>, *mut tuple_0) -> PairStringValueTypeI32 + Copy,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_1_2<*mut string>,
    __tuple2: *mut tuple_0,
) -> PairStringValueTypeI32 {
    __with_key(get_mut_tuple_ref_3::<string>(__tuple1), __pc, __tuple1, __tuple2)
}

pub unsafe fn __try_key_extraction_impl_closure_piecewise_construct_t_string_move_2(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const string,
        *const piecewise_construct_t,
        *mut tuple_1_2<*mut string>,
        *mut tuple_0,
    ) -> PairStringValueTypeI32Vector
    + Copy,
    p3: impl Fn(*const piecewise_construct_t, *mut tuple_1_2<*mut string>, *mut tuple_0) -> PairStringValueTypeI32Vector
    + Copy,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_1_2<*mut string>,
    __tuple2: *mut tuple_0,
) -> PairStringValueTypeI32Vector {
    __with_key(get_mut_tuple_ref_3::<string>(__tuple1), __pc, __tuple1, __tuple2)
}

pub unsafe fn __try_key_extraction_impl_closure_piecewise_construct_t_string_move_3(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const string,
        *const piecewise_construct_t,
        *mut tuple_1_2<*mut string>,
        *mut tuple_0,
    ) -> PairStringValueTypeGcHistogram
    + Copy,
    p3: impl Fn(*const piecewise_construct_t, *mut tuple_1_2<*mut string>, *mut tuple_0) -> PairStringValueTypeGcHistogram
    + Copy,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_1_2<*mut string>,
    __tuple2: *mut tuple_0,
) -> PairStringValueTypeGcHistogram {
    __with_key(get_mut_tuple_ref_3::<string>(__tuple1), __pc, __tuple1, __tuple2)
}

pub unsafe fn __try_key_extraction_impl_closure_piecewise_construct_t_string_tuple(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const string,
        *const piecewise_construct_t,
        *mut tuple_1<*const string>,
        *mut tuple_0,
    ) -> PairStringValueTypeCapturedOperation
    + Copy,
    p3: impl Fn(
        *const piecewise_construct_t,
        *mut tuple_1<*const string>,
        *mut tuple_0,
    ) -> PairStringValueTypeCapturedOperation
    + Copy,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_1<*const string>,
    __tuple2: *mut tuple_0,
) -> PairStringValueTypeCapturedOperation {
    __with_key(get_mut_tuple_ref_2::<string>(__tuple1), __pc, __tuple1, __tuple2)
}

pub unsafe fn __try_key_extraction_impl_closure_piecewise_construct_t_string_move_4(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const string,
        *const piecewise_construct_t,
        *mut tuple_1_2<*mut string>,
        *mut tuple_0,
    ) -> PairStringValueTypeJsonValue
    + Copy,
    p3: impl Fn(*const piecewise_construct_t, *mut tuple_1_2<*mut string>, *mut tuple_0) -> PairStringValueTypeJsonValue
    + Copy,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_1_2<*mut string>,
    __tuple2: *mut tuple_0,
) -> PairStringValueTypeJsonValue {
    __with_key(get_mut_tuple_ref_3::<string>(__tuple1), __pc, __tuple1, __tuple2)
}

pub unsafe fn __try_key_extraction_impl_closure_piecewise_construct_t_u32(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const u32,
        piecewise_construct_t,
        *mut tuple_1_2<*mut u32>,
        tuple_0,
    ) -> PairU32ValueTypeCompilationPriority
    + Copy,
    p3: impl Fn(piecewise_construct_t, tuple_1_2<*mut u32>, tuple_0) -> PairU32ValueTypeCompilationPriority + Copy,
    __pc: piecewise_construct_t,
    __tuple1: *mut tuple_1_2<*mut u32>,
    __tuple2: tuple_0,
) -> PairU32ValueTypeCompilationPriority {
    __with_key(get_mut_tuple_ref_3::<u32>(__tuple1), __pc, __tuple1, __tuple2)
}

pub unsafe fn __try_key_extraction_impl_closure_piecewise_construct_t_usize_tuple(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const usize, piecewise_construct_t, *mut tuple_1<*const usize>, tuple_0) -> PairUsizeValueTypeBool
    + Copy,
    p3: impl Fn(piecewise_construct_t, tuple_1<*const usize>, tuple_0) -> PairUsizeValueTypeBool + Copy,
    __pc: piecewise_construct_t,
    __tuple1: *mut tuple_1<*const usize>,
    __tuple2: tuple_0,
) -> PairUsizeValueTypeBool {
    __with_key(get_mut_tuple_ref_2::<usize>(__tuple1), __pc, __tuple1, __tuple2)
}

pub unsafe fn __try_key_extraction_impl_closure_piecewise_construct_t_usize_move(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const usize, piecewise_construct_t, *mut tuple_1_2<*mut usize>, tuple_0) -> PairUsizeValueTypeBool
    + Copy,
    p3: impl Fn(piecewise_construct_t, tuple_1_2<*mut usize>, tuple_0) -> PairUsizeValueTypeBool + Copy,
    __pc: piecewise_construct_t,
    __tuple1: *mut tuple_1_2<*mut usize>,
    __tuple2: tuple_0,
) -> PairUsizeValueTypeBool {
    __with_key(get_mut_tuple_ref_3::<usize>(__tuple1), __pc, __tuple1, __tuple2)
}

pub unsafe fn __try_key_extraction_impl_closure_piecewise_construct_t_use_counter_feature(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const UseCounterFeature,
        piecewise_construct_t,
        *mut tuple_1<*const UseCounterFeature>,
        tuple_0,
    ) -> PairUseCounterFeatureValueType
    + Copy,
    p3: impl Fn(piecewise_construct_t, tuple_1<*const UseCounterFeature>, tuple_0) -> PairUseCounterFeatureValueType + Copy,
    __pc: piecewise_construct_t,
    __tuple1: *mut tuple_1<*const UseCounterFeature>,
    __tuple2: tuple_0,
) -> PairUseCounterFeatureValueType {
    __with_key(get_mut_tuple_ref_2::<UseCounterFeature>(__tuple1), __pc, __tuple1, __tuple2)
}

pub unsafe fn __try_key_extraction_impl_closure_piecewise_construct_t_machine_representation(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const MachineRepresentation,
        *const piecewise_construct_t,
        *mut tuple_1<*const MachineRepresentation>,
        *mut tuple_0,
    ) -> PairMachineRepresentationValueTypeAllocatedOperand
    + Copy,
    p3: impl Fn(
        *const piecewise_construct_t,
        *mut tuple_1<*const MachineRepresentation>,
        *mut tuple_0,
    ) -> PairMachineRepresentationValueTypeAllocatedOperand
    + Copy,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_1<*const MachineRepresentation>,
    __tuple2: *mut tuple_0,
) -> PairMachineRepresentationValueTypeAllocatedOperand {
    __with_key(get_mut_tuple_ref_2::<MachineRepresentation>(__tuple1), __pc, __tuple1, __tuple2)
}

pub unsafe fn __try_key_extraction_impl_closure_piecewise_construct_t_machine_representation_2(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const MachineRepresentation,
        *const piecewise_construct_t,
        *mut tuple_1<*const MachineRepresentation>,
        *mut tuple_0,
    ) -> PairMachineRepresentationValueTypeConstantOperand
    + Copy,
    p3: impl Fn(
        *const piecewise_construct_t,
        *mut tuple_1<*const MachineRepresentation>,
        *mut tuple_0,
    ) -> PairMachineRepresentationValueTypeConstantOperand
    + Copy,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_1<*const MachineRepresentation>,
    __tuple2: *mut tuple_0,
) -> PairMachineRepresentationValueTypeConstantOperand {
    __with_key(get_mut_tuple_ref_2::<MachineRepresentation>(__tuple1), __pc, __tuple1, __tuple2)
}

pub unsafe fn __try_key_extraction_impl_closure_piecewise_construct_t_interpreter_state_key(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const InterpreterStateKey,
        piecewise_construct_t,
        *mut tuple_1_2<*mut InterpreterStateKey>,
        tuple_0,
    ) -> PairInterpreterStateKey
    + Copy,
    p3: impl Fn(piecewise_construct_t, tuple_1_2<*mut InterpreterStateKey>, tuple_0) -> PairInterpreterStateKey + Copy,
    __pc: piecewise_construct_t,
    __tuple1: *mut tuple_1_2<*mut InterpreterStateKey>,
    __tuple2: tuple_0,
) -> PairInterpreterStateKey {
    __with_key(get_mut_tuple_ref_3::<InterpreterStateKey>(__tuple1), __pc, __tuple1, __tuple2)
}

pub unsafe fn __try_key_extraction_impl_closure_piecewise_construct_t_shuffle_key(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const ShuffleKey,
        piecewise_construct_t,
        *mut tuple_1_2<*mut ShuffleKey>,
        tuple_0,
    ) -> pair<TreeIteratorI8, bool>
    + Copy,
    p3: impl Fn(piecewise_construct_t, tuple_1_2<*mut ShuffleKey>, tuple_0) -> pair<TreeIteratorI8, bool> + Copy,
    __pc: piecewise_construct_t,
    __tuple1: *mut tuple_1_2<*mut ShuffleKey>,
    __tuple2: tuple_0,
) -> pair<TreeIteratorI8, bool> {
    __with_key(get_mut_tuple_ref_3::<ShuffleKey>(__tuple1), __pc, __tuple1, __tuple2)
}

/// This function tries extracting the given _KeyT from _Args...
/// If it succeeds to extract the key, it calls the `__with_key` function with the extracted key and all of the
/// arguments. Otherwise it calls the `__without_key` function with all of the arguments.
///
/// Both `__with_key` and `__without_key` must take all arguments by reference.
pub unsafe fn __try_key_extraction_copy_assignable(
    __with_key: impl Fn(*const *const CopyAssignable, *const *const CopyAssignable) -> PairCopyAssignableTreeIterator + Copy,
    __without_key: impl Fn(*const CopyAssignable) -> PairCopyAssignableTreeIterator + Copy,
    __args: *const *const CopyAssignable,
) -> PairCopyAssignableTreeIterator {
    __try_key_extraction_impl_closure_copy_assignable(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_move_assignable(
    __with_key: impl Fn(*const *const MoveAssignable, *const *const MoveAssignable) -> PairMoveAssignableTreeIterator + Copy,
    __without_key: impl Fn(*const MoveAssignable) -> PairMoveAssignableTreeIterator + Copy,
    __args: *const *const MoveAssignable,
) -> PairMoveAssignableTreeIterator {
    __try_key_extraction_impl_closure_move_assignable(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_not_assignable(
    __with_key: impl Fn(*const *const NotAssignable, *const *const NotAssignable) -> PairNotAssignableTreeIterator + Copy,
    __without_key: impl Fn(*const NotAssignable) -> PairNotAssignableTreeIterator + Copy,
    __args: *const *const NotAssignable,
) -> PairNotAssignableTreeIterator {
    __try_key_extraction_impl_closure_not_assignable(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_base_page(
    __with_key: impl Fn(*const *mut BasePage, *const *mut BasePage) -> PairBasePageTreeIterator + Copy,
    __without_key: impl Fn(*mut BasePage) -> PairBasePageTreeIterator + Copy,
    __args: *const *mut BasePage,
) -> PairBasePageTreeIterator {
    __try_key_extraction_impl_closure_base_page(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_f64(
    __with_key: impl Fn(*const f64, *const f64) -> PairF64TreeIterator + Copy,
    __without_key: impl Fn(f64) -> PairF64TreeIterator + Copy,
    __args: *const f64,
) -> PairF64TreeIterator {
    __try_key_extraction_impl_closure_f64(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_f32(
    __with_key: impl Fn(*const f32, *const f32) -> PairF32TreeIterator + Copy,
    __without_key: impl Fn(f32) -> PairF32TreeIterator + Copy,
    __args: *const f32,
) -> PairF32TreeIterator {
    __try_key_extraction_impl_closure_f32(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_emplace_unique_closure_i32(
    __with_key: HashTableEmplaceUniqueClosureI32HashValueTypeI32Pair,
    __without_key: impl Fn(pair<i32, i32>) -> pair<__hash_iterator<*mut HashNodeI32I32HashValueType>, bool> + Copy,
    __args: *const pair<i32, i32>,
) -> pair<__hash_iterator<*mut HashNodeI32I32HashValueType>, bool> {
    __try_key_extraction_impl_with_key_closure_i32(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_emplace_unique_closure_i32_2(
    __with_key: HashTableEmplaceUniqueClosureI32HashValueTypeI32Pair,
    __without_key: impl Fn(pair<i32, i32>) -> pair<__hash_iterator<*mut HashNodeI32I32HashValueType>, bool> + Copy,
    __args: *const pair<i32, i32>,
) -> pair<__hash_iterator<*mut HashNodeI32I32HashValueType>, bool> {
    __try_key_extraction_impl_with_key_closure_i32_2(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_emplace_unique_closure_i32_move(
    __with_key: HashTableEmplaceUniqueClosureI32HashValueTypeI32,
    __without_key: impl Fn(pair<i32, i32>) -> pair<__hash_iterator<*mut HashNodeI32I32HashValueType>, bool> + Copy,
    __args: *mut pair<i32, i32>,
) -> pair<__hash_iterator<*mut HashNodeI32I32HashValueType>, bool> {
    __try_key_extraction_impl_with_key_closure_i32_move(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
    )
}

pub unsafe fn __try_key_extraction_emplace_unique_closure_i32_move_2(
    __with_key: HashTableEmplaceUniqueClosureI32HashValueTypeI32,
    __without_key: impl Fn(pair<i32, i32>) -> pair<__hash_iterator<*mut HashNodeI32I32HashValueType>, bool> + Copy,
    __args: *mut pair<i32, i32>,
) -> pair<__hash_iterator<*mut HashNodeI32I32HashValueType>, bool> {
    __try_key_extraction_impl_with_key_closure_i32_move_2(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
    )
}

pub unsafe fn __try_key_extraction_i32_u32(
    __with_key: impl Fn(*const i32, *const i32, *const u32) -> PairI32ValueTypeU32 + Copy,
    __without_key: impl Fn(*const i32, *const u32) -> PairI32ValueTypeU32 + Copy,
    __args: *const i32,
    __args_2: *const u32,
) -> PairI32ValueTypeU32 {
    __try_key_extraction_impl_closure_with_arg2_u32(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
    )
}

pub unsafe fn __try_key_extraction_piecewise_construct_t_i32_tuple_tuple_2(
    __with_key: impl Fn(*const i32, piecewise_construct_t, *mut tuple_1<*const i32>, tuple_0) -> PairI32ValueTypeMutablePage
    + Copy,
    __without_key: impl Fn(piecewise_construct_t, tuple_1<*const i32>, tuple_0) -> PairI32ValueTypeMutablePage + Copy,
    __args: piecewise_construct_t,
    __args_2: *mut tuple_1<*const i32>,
    __args_3: tuple_0,
) -> PairI32ValueTypeMutablePage {
    __try_key_extraction_impl_closure_piecewise_construct_t_i32_tuple_tuple_4(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}

pub unsafe fn __try_key_extraction_piecewise_construct_t_i32_tuple_tuple_3(
    __with_key: impl Fn(
        *const i32,
        piecewise_construct_t,
        *mut tuple_1<*const i32>,
        tuple_0,
    ) -> pair<TreeIteratorI32MoveOnlyType, bool>
    + Copy,
    __without_key: impl Fn(piecewise_construct_t, tuple_1<*const i32>, tuple_0) -> pair<TreeIteratorI32MoveOnlyType, bool>
    + Copy,
    __args: piecewise_construct_t,
    __args_2: *mut tuple_1<*const i32>,
    __args_3: tuple_0,
) -> pair<TreeIteratorI32MoveOnlyType, bool> {
    __try_key_extraction_impl_closure_piecewise_construct_t_i32_tuple_tuple_3(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}

pub unsafe fn __try_key_extraction_piecewise_construct_t_i32_tuple_tuple_4(
    __with_key: impl Fn(*const i32, piecewise_construct_t, *mut tuple_1<*const i32>, tuple_0) -> PairI32ValueTypeBlock
    + Copy,
    __without_key: impl Fn(piecewise_construct_t, tuple_1<*const i32>, tuple_0) -> PairI32ValueTypeBlock + Copy,
    __args: piecewise_construct_t,
    __args_2: *mut tuple_1<*const i32>,
    __args_3: tuple_0,
) -> PairI32ValueTypeBlock {
    __try_key_extraction_impl_closure_piecewise_construct_t_i32_tuple_tuple_5(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}

pub unsafe fn __try_key_extraction_piecewise_construct_t_i32_tuple_tuple(
    __with_key: impl Fn(*const i32, piecewise_construct_t, *mut tuple_1<*const i32>, tuple_0) -> PairI32ValueTypeI32 + Copy,
    __without_key: impl Fn(piecewise_construct_t, tuple_1<*const i32>, tuple_0) -> PairI32ValueTypeI32 + Copy,
    __args: piecewise_construct_t,
    __args_2: *mut tuple_1<*const i32>,
    __args_3: tuple_0,
) -> PairI32ValueTypeI32 {
    __try_key_extraction_impl_closure_piecewise_construct_t_i32_tuple_tuple(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}

pub unsafe fn __try_key_extraction_piecewise_construct_t_i32_tuple_tuple_5(
    __with_key: impl Fn(
        *const i32,
        *const piecewise_construct_t,
        *mut tuple_1<*const i32>,
        *mut tuple_0,
    ) -> PairI32ValueTypeString
    + Copy,
    __without_key: impl Fn(*const piecewise_construct_t, *mut tuple_1<*const i32>, *mut tuple_0) -> PairI32ValueTypeString
    + Copy,
    __args: *const piecewise_construct_t,
    __args_2: *mut tuple_1<*const i32>,
    __args_3: *mut tuple_0,
) -> PairI32ValueTypeString {
    __try_key_extraction_impl_closure_piecewise_construct_t_i32_tuple_tuple_2(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}

pub unsafe fn __try_key_extraction_piecewise_construct_t_i32_tuple_i32(
    __with_key: impl Fn(
        *const i32,
        piecewise_construct_t,
        *mut tuple_1<*const i32>,
        *mut tuple_1_2<*mut i32>,
    ) -> PairI32ValueTypeI32
    + Copy,
    __without_key: impl Fn(piecewise_construct_t, tuple_1<*const i32>, tuple_1_2<*mut i32>) -> PairI32ValueTypeI32 + Copy,
    __args: piecewise_construct_t,
    __args_2: *mut tuple_1<*const i32>,
    __args_3: *mut tuple_1_2<*mut i32>,
) -> PairI32ValueTypeI32 {
    __try_key_extraction_impl_closure_piecewise_construct_t_i32_tuple_i32(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}

pub unsafe fn __try_key_extraction_piecewise_construct_t_i32_move_tuple(
    __with_key: impl Fn(
        *const i32,
        *const piecewise_construct_t,
        *mut tuple_1_2<*mut i32>,
        *mut tuple_0,
    ) -> PairI32ValueTypeString
    + Copy,
    __without_key: impl Fn(*const piecewise_construct_t, *mut tuple_1_2<*mut i32>, *mut tuple_0) -> PairI32ValueTypeString
    + Copy,
    __args: *const piecewise_construct_t,
    __args_2: *mut tuple_1_2<*mut i32>,
    __args_3: *mut tuple_0,
) -> PairI32ValueTypeString {
    __try_key_extraction_impl_closure_piecewise_construct_t_i32_move_tuple(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}

pub unsafe fn __try_key_extraction_piecewise_construct_t_i32_move_i32(
    __with_key: impl Fn(
        *const i32,
        piecewise_construct_t,
        *mut tuple_1_2<*mut i32>,
        *mut tuple_1<*const i32>,
    ) -> PairI32ValueTypeI32
    + Copy,
    __without_key: impl Fn(piecewise_construct_t, tuple_1_2<*mut i32>, tuple_1<*const i32>) -> PairI32ValueTypeI32 + Copy,
    __args: piecewise_construct_t,
    __args_2: *mut tuple_1_2<*mut i32>,
    __args_3: *mut tuple_1<*const i32>,
) -> PairI32ValueTypeI32 {
    __try_key_extraction_impl_closure_piecewise_construct_t_i32_move_i32(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}

pub unsafe fn __try_key_extraction_i32_ref(
    __with_key: impl Fn(*const i32, *mut i32, *mut u32) -> PairI32ValueTypeU32 + Copy,
    __without_key: impl Fn(*mut i32, *mut u32) -> PairI32ValueTypeU32 + Copy,
    __args: *mut i32,
    __args_2: *mut u32,
) -> PairI32ValueTypeU32 {
    __try_key_extraction_impl_closure_with_arg2_u32_ref(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
    )
}

pub unsafe fn __try_key_extraction_i32_pair_move(
    __with_key: impl Fn(*const i32, *mut pair<i32, MoveOnlyType<i32>>) -> pair<TreeIteratorI32MoveOnlyType, bool> + Copy,
    __without_key: impl Fn(*mut pair<i32, MoveOnlyType<i32>>) -> pair<TreeIteratorI32MoveOnlyType, bool> + Copy,
    __args: *mut pair<i32, MoveOnlyType<i32>>,
) -> pair<TreeIteratorI32MoveOnlyType, bool> {
    __try_key_extraction_impl_with_key_i32_move(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_i32_pair_move_2(
    __with_key: impl Fn(*const i32, *mut pair<i32, *mut Block>) -> PairI32ValueTypeBlock + Copy,
    __without_key: impl Fn(pair<i32, *mut Block>) -> PairI32ValueTypeBlock + Copy,
    __args: *mut pair<i32, *mut Block>,
) -> PairI32ValueTypeBlock {
    __try_key_extraction_impl_with_key_i32_move_3(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_i32_pair_move_3(
    __with_key: impl Fn(*const i32, *mut pair<i32, Constant>) -> PairI32ValueTypeConstant + Copy,
    __without_key: impl Fn(*mut pair<i32, Constant>) -> PairI32ValueTypeConstant + Copy,
    __args: *mut pair<i32, Constant>,
) -> PairI32ValueTypeConstant {
    __try_key_extraction_impl_with_key_i32_move_2(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_i32_closure(
    __with_key: impl Fn(*const i32, *const i32) + Copy,
    __without_key: impl Fn(i32) + Copy,
    __args: *const i32,
) {
    __try_key_extraction_impl_closure_i32(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args);
}

pub unsafe fn __try_key_extraction_i32_pair(
    __with_key: impl Fn(*const i32, *const pair<i32, i32>) + Copy,
    __without_key: impl Fn(pair<i32, i32>) + Copy,
    __args: *const pair<i32, i32>,
) {
    __try_key_extraction_impl_with_key_i32(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args);
}

pub unsafe fn __try_key_extraction_i64(
    __with_key: impl Fn(*const i64, *const i64) -> PairI64TreeIterator + Copy,
    __without_key: impl Fn(i64) -> PairI64TreeIterator + Copy,
    __args: *const i64,
) -> PairI64TreeIterator {
    __try_key_extraction_impl_closure_i64(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_isize(
    __with_key: impl Fn(*const isize, *const isize) -> PairIsizeTreeIterator + Copy,
    __without_key: impl Fn(isize) -> PairIsizeTreeIterator + Copy,
    __args: *const isize,
) -> PairIsizeTreeIterator {
    __try_key_extraction_impl_closure_isize(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_isize_move(
    __with_key: impl Fn(*const isize, *mut isize) -> PairIsizeTreeIterator + Copy,
    __without_key: impl Fn(isize) -> PairIsizeTreeIterator + Copy,
    __args: *mut isize,
) -> PairIsizeTreeIterator {
    __try_key_extraction_impl_closure_isize_move(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_rune_range(
    __with_key: impl Fn(*const RuneRange, *const RuneRange) -> PairRuneRangeTreeIterator + Copy,
    __without_key: impl Fn(RuneRange) -> PairRuneRangeTreeIterator + Copy,
    __args: *const RuneRange,
) -> PairRuneRangeTreeIterator {
    __try_key_extraction_impl_closure_rune_range(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_rune_range_move(
    __with_key: impl Fn(*const RuneRange, *mut RuneRange) -> PairRuneRangeTreeIterator + Copy,
    __without_key: impl Fn(RuneRange) -> PairRuneRangeTreeIterator + Copy,
    __args: *mut RuneRange,
) -> PairRuneRangeTreeIterator {
    __try_key_extraction_impl_closure_rune_range_move(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_i16(
    __with_key: impl Fn(*const i16, *const i16) -> PairI16TreeIterator + Copy,
    __without_key: impl Fn(i16) -> PairI16TreeIterator + Copy,
    __args: *const i16,
) -> PairI16TreeIterator {
    __try_key_extraction_impl_closure_i16(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_i8(
    __with_key: impl Fn(*const i8, *const i8) -> PairI8TreeIterator + Copy,
    __without_key: impl Fn(i8) -> PairI8TreeIterator + Copy,
    __args: *const i8,
) -> PairI8TreeIterator {
    __try_key_extraction_impl_closure_i8(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_emplace_unique_closure_closure(
    __with_key: HashTableEmplaceUniqueClosureMutrtcvoid,
    __without_key: impl Fn(*mut *const i8, *mut *mut rt::c_void) -> PairStringHashValueType + Copy,
    __args: *mut *const i8,
    __args_2: *mut *mut rt::c_void,
) -> PairStringHashValueType {
    __try_key_extraction_impl_str(__priority_tag_0 { _empty: 0 }, __with_key, __without_key, __args, __args_2)
}

pub unsafe fn __try_key_extraction_emplace_unique_closure_i8(
    __with_key: HashTableEmplaceUniqueClosureStringHashValueTypeI8,
    __without_key: impl Fn(*mut pair<*mut i8, bool>) -> pair<__hash_iterator<*mut HashNodeBoolString>, bool> + Copy,
    __args: *mut pair<*mut i8, bool>,
) -> pair<__hash_iterator<*mut HashNodeBoolString>, bool> {
    __try_key_extraction_impl_i8(__priority_tag_0 { _empty: 0 }, __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_piecewise_construct_t_string_tuple(
    __with_key: impl Fn(
        *const string,
        *const piecewise_construct_t,
        *mut tuple_1<*const string>,
        *mut tuple_0,
    ) -> PairStringValueTypeCapturedOperation
    + Copy,
    __without_key: impl Fn(
        *const piecewise_construct_t,
        *mut tuple_1<*const string>,
        *mut tuple_0,
    ) -> PairStringValueTypeCapturedOperation
    + Copy,
    __args: *const piecewise_construct_t,
    __args_2: *mut tuple_1<*const string>,
    __args_3: *mut tuple_0,
) -> PairStringValueTypeCapturedOperation {
    __try_key_extraction_impl_closure_piecewise_construct_t_string_tuple(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}

pub unsafe fn __try_key_extraction_piecewise_construct_t_string_move_4(
    __with_key: impl Fn(
        *const string,
        *const piecewise_construct_t,
        *mut tuple_1_2<*mut string>,
        *mut tuple_0,
    ) -> PairStringValueTypeGcHistogram
    + Copy,
    __without_key: impl Fn(
        *const piecewise_construct_t,
        *mut tuple_1_2<*mut string>,
        *mut tuple_0,
    ) -> PairStringValueTypeGcHistogram
    + Copy,
    __args: *const piecewise_construct_t,
    __args_2: *mut tuple_1_2<*mut string>,
    __args_3: *mut tuple_0,
) -> PairStringValueTypeGcHistogram {
    __try_key_extraction_impl_closure_piecewise_construct_t_string_move_3(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}

pub unsafe fn __try_key_extraction_piecewise_construct_t_string_move_3(
    __with_key: impl Fn(
        *const string,
        *const piecewise_construct_t,
        *mut tuple_1_2<*mut string>,
        *mut tuple_0,
    ) -> PairStringValueTypeI32Vector
    + Copy,
    __without_key: impl Fn(
        *const piecewise_construct_t,
        *mut tuple_1_2<*mut string>,
        *mut tuple_0,
    ) -> PairStringValueTypeI32Vector
    + Copy,
    __args: *const piecewise_construct_t,
    __args_2: *mut tuple_1_2<*mut string>,
    __args_3: *mut tuple_0,
) -> PairStringValueTypeI32Vector {
    __try_key_extraction_impl_closure_piecewise_construct_t_string_move_2(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}

pub unsafe fn __try_key_extraction_piecewise_construct_t_string_move(
    __with_key: impl Fn(
        *const string,
        *const piecewise_construct_t,
        *mut tuple_1_2<*mut string>,
        *mut tuple_0,
    ) -> PairStringValueTypeI32
    + Copy,
    __without_key: impl Fn(
        *const piecewise_construct_t,
        *mut tuple_1_2<*mut string>,
        *mut tuple_0,
    ) -> PairStringValueTypeI32
    + Copy,
    __args: *const piecewise_construct_t,
    __args_2: *mut tuple_1_2<*mut string>,
    __args_3: *mut tuple_0,
) -> PairStringValueTypeI32 {
    __try_key_extraction_impl_closure_piecewise_construct_t_string_move(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}

pub unsafe fn __try_key_extraction_piecewise_construct_t_string_move_2(
    __with_key: impl Fn(
        *const string,
        *const piecewise_construct_t,
        *mut tuple_1_2<*mut string>,
        *mut tuple_0,
    ) -> PairStringValueTypeJsonValue
    + Copy,
    __without_key: impl Fn(
        *const piecewise_construct_t,
        *mut tuple_1_2<*mut string>,
        *mut tuple_0,
    ) -> PairStringValueTypeJsonValue
    + Copy,
    __args: *const piecewise_construct_t,
    __args_2: *mut tuple_1_2<*mut string>,
    __args_3: *mut tuple_0,
) -> PairStringValueTypeJsonValue {
    __try_key_extraction_impl_closure_piecewise_construct_t_string_move_4(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}

pub unsafe fn __try_key_extraction_string(
    __with_key: impl Fn(*const string, *const string, *mut ExportSnapshot) -> PairStringValueTypeExportSnapshot + Copy,
    __without_key: impl Fn(*const string, *mut ExportSnapshot) -> PairStringValueTypeExportSnapshot + Copy,
    __args: *const string,
    __args_2: *mut ExportSnapshot,
) -> PairStringValueTypeExportSnapshot {
    __try_key_extraction_impl_closure_with_arg2_export_snapshot(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
    )
}

pub unsafe fn __try_key_extraction_string_pair(
    __with_key: impl Fn(*const string, *mut pair<string, i32>) -> PairStringValueTypeI32 + Copy,
    __without_key: impl Fn(*mut pair<string, i32>) -> PairStringValueTypeI32 + Copy,
    __args: *mut pair<string, i32>,
) -> PairStringValueTypeI32 {
    __try_key_extraction_impl_with_key_string(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_string_pair_2(
    __with_key: impl Fn(*const string, *mut pair<string, CapturedOperation>) -> PairStringValueTypeCapturedOperation + Copy,
    __without_key: impl Fn(*mut pair<string, CapturedOperation>) -> PairStringValueTypeCapturedOperation + Copy,
    __args: *mut pair<string, CapturedOperation>,
) -> PairStringValueTypeCapturedOperation {
    __try_key_extraction_impl_with_key_string_2(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_string_pair_3(
    __with_key: impl Fn(*const string, *mut pair<string, CanonicalTypeIndex>) -> PairStringValueTypeCanonicalTypeIndex
    + Copy,
    __without_key: impl Fn(*mut pair<string, CanonicalTypeIndex>) -> PairStringValueTypeCanonicalTypeIndex + Copy,
    __args: *mut pair<string, CanonicalTypeIndex>,
) -> PairStringValueTypeCanonicalTypeIndex {
    __try_key_extraction_impl_with_key_string_3(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_string_ref(
    __with_key: impl Fn(*const string, *mut string, *mut Global<v8_script::Module>) -> pair<TreeIteratorModule, bool> + Copy,
    __without_key: impl Fn(*mut string, *mut Global<v8_script::Module>) -> pair<TreeIteratorModule, bool> + Copy,
    __args: *mut string,
    __args_2: *mut Global<v8_script::Module>,
) -> pair<TreeIteratorModule, bool> {
    __try_key_extraction_impl_closure_with_arg2_module(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
    )
}

pub unsafe fn __try_key_extraction_u8(
    __with_key: impl Fn(*const u8, *const u8) -> PairU8TreeIterator + Copy,
    __without_key: impl Fn(u8) -> PairU8TreeIterator + Copy,
    __args: *const u8,
) -> PairU8TreeIterator {
    __try_key_extraction_impl_closure_u8(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_piecewise_construct_t_u32(
    __with_key: impl Fn(
        *const u32,
        piecewise_construct_t,
        *mut tuple_1_2<*mut u32>,
        tuple_0,
    ) -> PairU32ValueTypeCompilationPriority
    + Copy,
    __without_key: impl Fn(piecewise_construct_t, tuple_1_2<*mut u32>, tuple_0) -> PairU32ValueTypeCompilationPriority
    + Copy,
    __args: piecewise_construct_t,
    __args_2: *mut tuple_1_2<*mut u32>,
    __args_3: tuple_0,
) -> PairU32ValueTypeCompilationPriority {
    __try_key_extraction_impl_closure_piecewise_construct_t_u32(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}

pub unsafe fn __try_key_extraction_u64(
    __with_key: impl Fn(*const u64, *const u64) -> PairU64TreeIterator + Copy,
    __without_key: impl Fn(u64) -> PairU64TreeIterator + Copy,
    __args: *const u64,
) -> PairU64TreeIterator {
    __try_key_extraction_impl_closure_u64(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_emplace_unique_closure_usize(
    __with_key: HashTableEmplaceUniqueClosureUsizeHashValueTypeString,
    __without_key: impl Fn(*mut pair<usize, string>) -> pair<__hash_iterator<*mut HashNodeStringBasicStringUsize>, bool>
    + Copy,
    __args: *mut pair<usize, string>,
) -> pair<__hash_iterator<*mut HashNodeStringBasicStringUsize>, bool> {
    __try_key_extraction_impl_with_key_closure_usize(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_piecewise_construct_t_usize_tuple(
    __with_key: impl Fn(*const usize, piecewise_construct_t, *mut tuple_1<*const usize>, tuple_0) -> PairUsizeValueTypeBool
    + Copy,
    __without_key: impl Fn(piecewise_construct_t, tuple_1<*const usize>, tuple_0) -> PairUsizeValueTypeBool + Copy,
    __args: piecewise_construct_t,
    __args_2: *mut tuple_1<*const usize>,
    __args_3: tuple_0,
) -> PairUsizeValueTypeBool {
    __try_key_extraction_impl_closure_piecewise_construct_t_usize_tuple(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}

pub unsafe fn __try_key_extraction_piecewise_construct_t_usize_move(
    __with_key: impl Fn(*const usize, piecewise_construct_t, *mut tuple_1_2<*mut usize>, tuple_0) -> PairUsizeValueTypeBool
    + Copy,
    __without_key: impl Fn(piecewise_construct_t, tuple_1_2<*mut usize>, tuple_0) -> PairUsizeValueTypeBool + Copy,
    __args: piecewise_construct_t,
    __args_2: *mut tuple_1_2<*mut usize>,
    __args_3: tuple_0,
) -> PairUsizeValueTypeBool {
    __try_key_extraction_impl_closure_piecewise_construct_t_usize_move(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}

pub unsafe fn __try_key_extraction_usize_pair(
    __with_key: impl Fn(*const usize, *mut pair<usize, MoveOnlyType<usize>>) -> pair<TreeIteratorUsizeMoveOnlyType, bool>
    + Copy,
    __without_key: impl Fn(*mut pair<usize, MoveOnlyType<usize>>) -> pair<TreeIteratorUsizeMoveOnlyType, bool> + Copy,
    __args: *mut pair<usize, MoveOnlyType<usize>>,
) -> pair<TreeIteratorUsizeMoveOnlyType, bool> {
    __try_key_extraction_impl_with_key_usize(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_usize_ref(
    __with_key: impl Fn(*const usize, *mut usize, *mut MoveOnlyType<usize>) -> pair<TreeIteratorUsizeMoveOnlyType, bool>
    + Copy,
    __without_key: impl Fn(usize, *mut MoveOnlyType<usize>) -> pair<TreeIteratorUsizeMoveOnlyType, bool> + Copy,
    __args: *mut usize,
    __args_2: *mut MoveOnlyType<usize>,
) -> pair<TreeIteratorUsizeMoveOnlyType, bool> {
    __try_key_extraction_impl_closure_with_arg2_usize(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
    )
}

pub unsafe fn __try_key_extraction_usize(
    __with_key: impl Fn(*const usize, *const usize) + Copy,
    __without_key: impl Fn(usize) + Copy,
    __args: *const usize,
) {
    __try_key_extraction_impl_closure_usize(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args);
}

pub unsafe fn __try_key_extraction_u16(
    __with_key: impl Fn(*const u16, *const u16) -> PairU16TreeIterator + Copy,
    __without_key: impl Fn(u16) -> PairU16TreeIterator + Copy,
    __args: *const u16,
) -> PairU16TreeIterator {
    __try_key_extraction_impl_closure_u16(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_piecewise_construct_t_use_counter_feature(
    __with_key: impl Fn(
        *const UseCounterFeature,
        piecewise_construct_t,
        *mut tuple_1<*const UseCounterFeature>,
        tuple_0,
    ) -> PairUseCounterFeatureValueType
    + Copy,
    __without_key: impl Fn(
        piecewise_construct_t,
        tuple_1<*const UseCounterFeature>,
        tuple_0,
    ) -> PairUseCounterFeatureValueType
    + Copy,
    __args: piecewise_construct_t,
    __args_2: *mut tuple_1<*const UseCounterFeature>,
    __args_3: tuple_0,
) -> PairUseCounterFeatureValueType {
    __try_key_extraction_impl_closure_piecewise_construct_t_use_counter_feature(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}

pub unsafe fn __try_key_extraction_address_region(
    __with_key: impl Fn(*const AddressRegion, *const AddressRegion) + Copy,
    __without_key: impl Fn(AddressRegion) + Copy,
    __args: *const AddressRegion,
) {
    __try_key_extraction_impl_closure_address_region(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args);
}

pub unsafe fn __try_key_extraction_piecewise_construct_t_machine_representation_2(
    __with_key: impl Fn(
        *const MachineRepresentation,
        *const piecewise_construct_t,
        *mut tuple_1<*const MachineRepresentation>,
        *mut tuple_0,
    ) -> PairMachineRepresentationValueTypeAllocatedOperand
    + Copy,
    __without_key: impl Fn(
        *const piecewise_construct_t,
        *mut tuple_1<*const MachineRepresentation>,
        *mut tuple_0,
    ) -> PairMachineRepresentationValueTypeAllocatedOperand
    + Copy,
    __args: *const piecewise_construct_t,
    __args_2: *mut tuple_1<*const MachineRepresentation>,
    __args_3: *mut tuple_0,
) -> PairMachineRepresentationValueTypeAllocatedOperand {
    __try_key_extraction_impl_closure_piecewise_construct_t_machine_representation(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}

pub unsafe fn __try_key_extraction_piecewise_construct_t_machine_representation(
    __with_key: impl Fn(
        *const MachineRepresentation,
        *const piecewise_construct_t,
        *mut tuple_1<*const MachineRepresentation>,
        *mut tuple_0,
    ) -> PairMachineRepresentationValueTypeConstantOperand
    + Copy,
    __without_key: impl Fn(
        *const piecewise_construct_t,
        *mut tuple_1<*const MachineRepresentation>,
        *mut tuple_0,
    ) -> PairMachineRepresentationValueTypeConstantOperand
    + Copy,
    __args: *const piecewise_construct_t,
    __args_2: *mut tuple_1<*const MachineRepresentation>,
    __args_3: *mut tuple_0,
) -> PairMachineRepresentationValueTypeConstantOperand {
    __try_key_extraction_impl_closure_piecewise_construct_t_machine_representation_2(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}

pub unsafe fn __try_key_extraction_machine_representation_ref_allocated_operand(
    __with_key: impl Fn(
        *const MachineRepresentation,
        *mut MachineRepresentation,
        *mut vector<AllocatedOperand, allocator<AllocatedOperand>>,
    ) -> PairMachineRepresentationValueTypeAllocatedOperand
    + Copy,
    __without_key: impl Fn(
        *mut MachineRepresentation,
        *mut vector<AllocatedOperand, allocator<AllocatedOperand>>,
    ) -> PairMachineRepresentationValueTypeAllocatedOperand
    + Copy,
    __args: *mut MachineRepresentation,
    __args_2: *mut vector<AllocatedOperand, allocator<AllocatedOperand>>,
) -> PairMachineRepresentationValueTypeAllocatedOperand {
    __try_key_extraction_impl_closure_with_arg2_allocated_operand(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
    )
}

pub unsafe fn __try_key_extraction_machine_representation_ref_constant_operand(
    __with_key: impl Fn(
        *const MachineRepresentation,
        *mut MachineRepresentation,
        *mut vector<ConstantOperand, allocator<ConstantOperand>>,
    ) -> PairMachineRepresentationValueTypeConstantOperand
    + Copy,
    __without_key: impl Fn(
        *mut MachineRepresentation,
        *mut vector<ConstantOperand, allocator<ConstantOperand>>,
    ) -> PairMachineRepresentationValueTypeConstantOperand
    + Copy,
    __args: *mut MachineRepresentation,
    __args_2: *mut vector<ConstantOperand, allocator<ConstantOperand>>,
) -> PairMachineRepresentationValueTypeConstantOperand {
    __try_key_extraction_impl_closure_with_arg2_constant_operand(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
    )
}

pub unsafe fn __try_key_extraction_machine_representation(
    __with_key: impl Fn(
        *const MachineRepresentation,
        *mut MachineRepresentation,
        *const i32,
    ) -> PairMachineRepresentationValueTypeI32
    + Copy,
    __without_key: impl Fn(MachineRepresentation, i32) -> PairMachineRepresentationValueTypeI32 + Copy,
    __args: *mut MachineRepresentation,
    __args_2: *const i32,
) -> PairMachineRepresentationValueTypeI32 {
    __try_key_extraction_impl_closure_with_arg2_i32(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
    )
}

pub unsafe fn __try_key_extraction_machine_representation_pair(
    __with_key: impl Fn(*const MachineRepresentation, *const pair<MachineRepresentation, i32>) + Copy,
    __without_key: impl Fn(pair<MachineRepresentation, i32>) + Copy,
    __args: *const pair<MachineRepresentation, i32>,
) {
    __try_key_extraction_impl_with_key_machine_representation(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
    );
}

pub unsafe fn __try_key_extraction_normal_page(
    __with_key: impl Fn(*const *mut NormalPage, *mut *mut NormalPage) -> PairNormalPageTreeIterator + Copy,
    __without_key: impl Fn(*mut NormalPage) -> PairNormalPageTreeIterator + Copy,
    __args: *mut *mut NormalPage,
) -> PairNormalPageTreeIterator {
    __try_key_extraction_impl_closure_normal_page(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_position_table_entry(
    __with_key: impl Fn(*const PositionTableEntry, *const PositionTableEntry) + Copy,
    __without_key: impl Fn(PositionTableEntry) + Copy,
    __args: *const PositionTableEntry,
) {
    __try_key_extraction_impl_closure_position_table_entry(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
    );
}

pub unsafe fn __try_key_extraction_smi(
    __with_key: impl Fn(*const TaggedSmi, *mut TaggedSmi) -> PairSmiTreeIterator + Copy,
    __without_key: impl Fn(TaggedSmi) -> PairSmiTreeIterator + Copy,
    __args: *mut TaggedSmi,
) -> PairSmiTreeIterator {
    __try_key_extraction_impl_closure_smi(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_instruction_operand(
    __with_key: impl Fn(
        *const InstructionOperand,
        *mut pair<InstructionOperand, MachineRepresentation>,
    ) -> PairInstructionOperandValueTypeMachineRepresentation
    + Copy,
    __without_key: impl Fn(
        pair<InstructionOperand, MachineRepresentation>,
    ) -> PairInstructionOperandValueTypeMachineRepresentation
    + Copy,
    __args: *mut pair<InstructionOperand, MachineRepresentation>,
) -> PairInstructionOperandValueTypeMachineRepresentation {
    __try_key_extraction_impl_with_key_instruction_operand(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
    )
}

pub unsafe fn __try_key_extraction_piecewise_construct_t_interpreter_state_key(
    __with_key: impl Fn(
        *const InterpreterStateKey,
        piecewise_construct_t,
        *mut tuple_1_2<*mut InterpreterStateKey>,
        tuple_0,
    ) -> PairInterpreterStateKey
    + Copy,
    __without_key: impl Fn(piecewise_construct_t, tuple_1_2<*mut InterpreterStateKey>, tuple_0) -> PairInterpreterStateKey
    + Copy,
    __args: piecewise_construct_t,
    __args_2: *mut tuple_1_2<*mut InterpreterStateKey>,
    __args_3: tuple_0,
) -> PairInterpreterStateKey {
    __try_key_extraction_impl_closure_piecewise_construct_t_interpreter_state_key(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}

pub unsafe fn __try_key_extraction_op_index(
    __with_key: impl Fn(*const OpIndex, *const OpIndex) + Copy,
    __without_key: impl Fn(OpIndex) + Copy,
    __args: *const OpIndex,
) {
    __try_key_extraction_impl_closure_op_index(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args);
}

pub unsafe fn __try_key_extraction_node(
    __with_key: impl Fn(*const *mut Node, *const *mut Node) -> PairNodeTreeIterator_2 + Copy,
    __without_key: impl Fn(*mut Node) -> PairNodeTreeIterator_2 + Copy,
    __args: *const *mut Node,
) -> PairNodeTreeIterator_2 {
    __try_key_extraction_impl_closure_node(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_piecewise_construct_t_shuffle_key(
    __with_key: impl Fn(
        *const ShuffleKey,
        piecewise_construct_t,
        *mut tuple_1_2<*mut ShuffleKey>,
        tuple_0,
    ) -> pair<TreeIteratorI8, bool>
    + Copy,
    __without_key: impl Fn(piecewise_construct_t, tuple_1_2<*mut ShuffleKey>, tuple_0) -> pair<TreeIteratorI8, bool> + Copy,
    __args: piecewise_construct_t,
    __args_2: *mut tuple_1_2<*mut ShuffleKey>,
    __args_3: tuple_0,
) -> pair<TreeIteratorI8, bool> {
    __try_key_extraction_impl_closure_piecewise_construct_t_shuffle_key(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}

pub unsafe fn __try_key_extraction_shuffle_key(
    __with_key: impl Fn(*const ShuffleKey, *const pair<ShuffleKey, array<i8, 16>>) + Copy,
    __without_key: impl Fn(*const pair<ShuffleKey, array<i8, 16>>) + Copy,
    __args: *const pair<ShuffleKey, array<i8, 16>>,
) {
    __try_key_extraction_impl_with_key_shuffle_key(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args);
}

pub unsafe fn __try_key_extraction_void_move(
    __with_key: impl Fn(*const *mut rt::c_void, *mut *mut rt::c_void) -> PairVoidTreeIterator + Copy,
    __without_key: impl Fn(*mut rt::c_void) -> PairVoidTreeIterator + Copy,
    __args: *mut *mut rt::c_void,
) -> PairVoidTreeIterator {
    __try_key_extraction_impl_closure_void_move(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_void(
    __with_key: impl Fn(*const *mut rt::c_void, *const *mut rt::c_void) + Copy,
    __without_key: impl Fn(*mut rt::c_void) + Copy,
    __args: *const *mut rt::c_void,
) {
    __try_key_extraction_impl_closure_void(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args);
}
