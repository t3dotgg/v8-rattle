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
// From third_party/fuzztest/src/fuzztest/internal/domains/aggregate_of_impl.h

use std::marker::PhantomData;
use crate::experimental::fuzztests::modules_fuzztest::{
    DefaultExportKind, DriverActionKind, DriverActionSpec, EdgeKind, EdgeSpec, ModuleGraphSpec, OpKind,
    SourceModuleSpec, StmtSpec, ThenExportSpec, ThenSettleKind, WrapperKind,
};
use crate::lib::absl::random::bit_gen_ref::BitGenRef;
use crate::lib::absl::random::distributions::uniform_bit_gen_ref;
use crate::lib::array::{array, get_value};
use crate::lib::json::value::Value;
use crate::lib::list::{ListElementOfImplCorpusType, __list_node, list};
use crate::lib::memory::allocator;
use crate::lib::optional::{
    NULLOPT, OptionalCopyableAny, OptionalCopyableAnyTuple, OptionalCopyableAnyTupleCopyableAny,
    OptionalCopyableAnyTupleCopyableAnyCopyableAny, OptionalCopyableAnyTupleCopyableAnyCopyableAny_2,
    OptionalCopyableAnyTupleTuple, OptionalDestructBaseTrue, OptionalElementOfImplCorpusTypeList,
    OptionalElementOfImplCorpusTypeListElementOfImplCorpusType, OptionalElementOfImplCorpusTypeListU8,
    OptionalElementOfImplCorpusTypeTuple, OptionalElementOfImplCorpusTypeTupleBool,
    OptionalElementOfImplCorpusTypeTupleCopyableAny, OptionalElementOfImplCorpusTypeTupleCopyableAnyTuple,
    OptionalElementOfImplCorpusTypeTupleCopyableAny_2, OptionalElementOfImplCorpusTypeTupleCopyableAny_3,
    OptionalElementOfImplCorpusTypeTupleElementOfImplCorpusType,
    OptionalElementOfImplCorpusTypeTupleElementOfImplCorpusType_2, OptionalElementOfImplCorpusTypeTupleU8,
    OptionalElementOfImplCorpusTypeTupleU8ElementOfImplCorpusType, OptionalElementOfImplCorpusTypeVariantI32,
    OptionalElementOfImplCorpusTypeVariantTuple, OptionalElementOfImplCorpusTypeVariant_4, OptionalI32Tuple,
    OptionalI32TupleBool, OptionalI32TupleU8, OptionalI32Vector, OptionalI32VectorDictionaryEntry,
    OptionalMoveBaseCopyableAnyTupleTuple, OptionalMoveBaseElementOfImplCorpusTypeVariantVariant,
    OptionalMoveBaseStringDictionaryEntry, OptionalStorageBaseCopyableAnyTuple,
    OptionalStorageBaseCopyableAnyTupleCopyableAny, OptionalStorageBaseElementOfImplCorpusTypeTupleU8,
    OptionalStorageBaseElementOfImplCorpusTypeVariantI32, OptionalStorageBaseElementOfImplCorpusTypeVariantVariant_2,
    OptionalStorageBaseU8Array, OptionalStorageBaseU8List, OptionalStorageBaseVariantTuple, OptionalStringBasicString,
    OptionalStringTupleCopyableAny, OptionalStringTupleI8, OptionalTupleList, OptionalU8List, OptionalU8ListTuple,
    OptionalU8Tuple, OptionalU8TupleList, OptionalU8TupleList_2, OptionalU8TupleTuple, OptionalVariantTuple,
    __optional_destruct_base, __optional_storage_base, optional, optional_2, optional_3,
};
use crate::lib::set::SetI32AllocatorI32;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::tuple::{
    TupleAggregateOfImpl, TupleArray, TupleCopyableAnyOptional, TupleCopyableAnyTuple,
    TupleCopyableAnyTupleCopyableAny, TupleEdgeSpecSequenceContainerOfImpl,
    TupleElementOfImplCorpusTypeCopyableAnyTuple, TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
    TupleElementOfImplCorpusTypeElementOfImplCorpusType,
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8, TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2,
    TupleElementOfImplCorpusTypeOptionalOptionalBool, TupleElementOfImplCorpusTypeOptionalOptionalCopyableAnyOptional,
    TupleElementOfImplCorpusTypeOptionalOptionalCopyableAnyTuple,
    TupleElementOfImplCorpusTypeOptionalOptionalElementOfImplCorpusType,
    TupleElementOfImplCorpusTypeOptionalOptionalElementOfImplCorpusTypeOptional,
    TupleElementOfImplCorpusTypeOptionalOptionalU8, TupleElementOfImplCorpusTypeOptionalTuple,
    TupleElementOfImplCorpusTypeVariantList, TupleI32ArbitraryImplBool, TupleI32ArbitraryImplI32,
    TupleI32ArbitraryImplI32ArbitraryImpl, TupleI32I32, TupleI32I32U8, TupleI32I32U8Allocator, TupleI32I32_2,
    TupleI32OptionalBool, TupleI32OptionalI32, TupleI32OptionalI32Optional, TupleI32Vector, TupleInRangeImpl,
    TupleList, TupleListList, TupleOptional, TupleOptionalOptional, TupleOptionalOptional_2, TuplePatternNodeU16,
    TuplePatternNodeU8, TupleSequenceContainerOfImpl, TupleSimd128AggregateOfImpl, TupleSimd128ArraySimd128,
    TupleSimd128DomainDomain, TupleSimd128DomainDomainDomain, TupleThenSettleKind, TupleTuple, TupleU8List,
    TupleU8ListTuple, TupleU8ListTupleU8, TupleU8ListU8, TupleU8Optional, TupleVector, TupleWasmOpcodeBoolSimd128,
    TupleWasmOpcodeElementOfImplBool, TupleWasmOpcodeElementOfImplFuzzBinopOp, TupleWasmOpcodeElementOfImplSimd128,
    TupleWasmOpcodeElementOfImplWasmOpcode, TupleWasmOpcodeElementOfImplWasmOpcodeElementOfImpl,
    TupleWasmOpcodeFuzzBinopOpFuzzBinopOp, TupleWasmOpcodeSimd128Simd128, TupleWasmOpcodeWasmOpcodeSimd128,
    TupleWrapperKind, apply_6, apply_init_closure, apply_move_2, apply_move_4, apply_move_tuple_ref, get_copy_0_2,
    get_copy_0_3, get_copy_0_6, get_copy_0_8, get_copy_0_9, get_copy_0_tuple, get_copy_0_tuple_2, get_copy_1_2,
    get_copy_1_3, get_copy_1_7, get_copy_1_8, get_copy_1_9, get_copy_1_tuple, get_copy_1_tuple_2, get_copy_2,
    get_copy_2_2, get_copy_2_3, get_copy_2_tuple, get_copy_3, get_copy_3_2, get_copy_4, get_copy_aggregate_of_impl,
    get_copy_arbitrary_impl_0, get_copy_arbitrary_impl_1, get_copy_in_range_impl, get_copy_list_0, get_copy_list_1,
    get_copy_list_tuple, get_copy_sequence_container_of_impl_0, get_copy_sequence_container_of_impl_1, get_copy_tuple,
    get_copy_tuple_5, get_copy_tuple_6, get_copy_tuple_tuple, get_copy_u8, get_copy_vector, get_mut, get_mut_0,
    get_mut_0_10, get_mut_0_11, get_mut_0_13, get_mut_0_2, get_mut_0_3, get_mut_0_4, get_mut_0_6, get_mut_0_7,
    get_mut_0_8, get_mut_0_9, get_mut_0_tuple, get_mut_0_tuple_2, get_mut_0_tuple_3, get_mut_1, get_mut_1_10,
    get_mut_1_11, get_mut_1_12, get_mut_1_2, get_mut_1_3, get_mut_1_4, get_mut_1_6, get_mut_1_7, get_mut_1_8,
    get_mut_1_9, get_mut_1_tuple, get_mut_1_tuple_2, get_mut_1_tuple_3, get_mut_2, get_mut_2_2, get_mut_2_3,
    get_mut_2_4, get_mut_2_6, get_mut_2_tuple, get_mut_2_tuple_2, get_mut_3, get_mut_3_3, get_mut_3_tuple,
    get_mut_3_tuple_2, get_mut_4_3, get_mut_5, get_mut_6, get_mut_7, get_mut_aggregate_of_impl, get_mut_in_range_impl,
    get_mut_optional_0, get_mut_optional_0_2, get_mut_optional_1, get_mut_optional_1_2, get_mut_optional_tuple,
    get_mut_sequence_container_of_impl_0, get_mut_sequence_container_of_impl_1, get_mut_tuple_optional,
    get_mut_tuple_ref, get_mut_tuple_ref_2, get_mut_u8_in_range_impl, tuple, tuple_1, tuple_16, tuple_1_2, tuple_1_3,
    tuple_1_4, tuple_2, tuple_4,
};
use crate::lib::type_traits::integral_constant;
use crate::lib::utility::{in_place_t, pair};
use crate::lib::variant::{
    CopyAssignmentElementOfImplCorpusTypeTuple, UnionElementOfImplCorpusTypeI32, VariantVariant, __traits_2, variant_2,
    variant_3,
};
use crate::lib::vector::vector;
use crate::src::common::simd128::Simd128;
use crate::src::copies::lib::vector::VectorBool;
use crate::src::utils::boxed_float::Float32;
use crate::src::wasm::value_type::ValueType;
use crate::src::wasm::wasm_opcodes::WasmOpcode;
use crate::test_::unittests::copies::lib::tuple::{
    TupleConstructorOfClosureOneOfImpl, TupleCopyableAny, TupleCopyableAnyCopyableAny,
    TupleElementOfImplCorpusTypeCopyableAny, TupleElementOfImplCorpusTypeOptionalOptionalCopyableAny,
    TupleElementOfImplCorpusTypeTuple, TupleElementOfImplCorpusTypeU8, TupleElementOfImplCorpusTypeVariant,
    TupleElementOfImplCorpusTypeVariantVariant, TupleI32Set, TupleI32SetAssociativeContainerOfImpl, TupleI32VectorI32,
    TupleI32VectorSequenceContainerOfImpl, TupleModule, TupleModuleGraphSpec, TupleSimd128Domain,
    TupleStringArbitraryImplValue, TupleStringBasicStringCopyableAny, TupleStringBasicStringI8,
    TupleStringBasicStringString, TupleSubTypeSequenceContainerOfImpl, TupleU32ArbitraryImpl, TupleU8ArbitraryImpl,
    TupleU8ElementOfImplCorpusType, TupleU8Tuple, TupleValueTypeElementOfImpl, TupleVariant, TupleWasmOpcode,
    TupleWasmOpcodeElementOfImplFloat32, apply_edge_spec, apply_wasm_opcode_element_of_impl,
    apply_wasm_opcode_element_of_impl_2, get_copy_bool_0_element_of_impl_corpus_type,
    get_copy_bool_1_element_of_impl_corpus_type, get_copy_bool_arbitrary_impl_0, get_copy_bool_arbitrary_impl_1,
    get_copy_bool_element_of_impl_0, get_copy_bool_element_of_impl_1, get_copy_copyable_any_copyable_any_0,
    get_copy_copyable_any_copyable_any_1, get_copy_copyable_any_element_of_impl_corpus_type_0,
    get_copy_copyable_any_element_of_impl_corpus_type_1, get_copy_copyable_any_string_0,
    get_copy_copyable_any_string_1, get_copy_edge_kind_0, get_copy_edge_kind_1,
    get_copy_element_of_impl_corpus_type_0_u8, get_copy_element_of_impl_corpus_type_0_variant,
    get_copy_element_of_impl_corpus_type_1_u8, get_copy_element_of_impl_corpus_type_1_variant,
    get_copy_float32_domain_0, get_copy_float32_domain_1, get_copy_fn_map_impl, get_copy_i32_i32_vector_0,
    get_copy_i32_i32_vector_1, get_copy_i32_in_range_impl_0, get_copy_i32_in_range_impl_1, get_copy_i32_set_0,
    get_copy_i32_set_1, get_copy_simd128_0, get_copy_simd128_1, get_copy_tuple_list, get_copy_tuple_variant,
    get_copy_u8_0, get_copy_u8_1, get_copy_u8_in_range_impl_0, get_copy_u8_in_range_impl_1, get_copy_value_0,
    get_copy_value_1, get_copy_value_type, get_mut_bool_arbitrary_impl_0, get_mut_bool_arbitrary_impl_1,
    get_mut_bool_optional_0, get_mut_bool_optional_1, get_mut_copyable_any_optional_0, get_mut_copyable_any_optional_1,
    get_mut_float32_domain_0, get_mut_float32_domain_1, get_mut_fn, get_mut_i32_in_range_impl_0,
    get_mut_i32_in_range_impl_1, get_mut_simd128_0, get_mut_simd128_1, get_mut_string_arbitrary_impl,
    get_mut_u8_in_range_impl_0, get_mut_u8_in_range_impl_1, get_mut_u8_optional_0, get_mut_u8_optional_1,
    get_mut_u8_optional_10, get_mut_u8_optional_11, get_mut_u8_optional_12, get_mut_u8_optional_13,
    get_mut_u8_optional_14, get_mut_u8_optional_15, get_mut_u8_optional_2, get_mut_u8_optional_3,
    get_mut_u8_optional_4, get_mut_u8_optional_5, get_mut_u8_optional_6, get_mut_u8_optional_7, get_mut_u8_optional_8,
    get_mut_u8_optional_9, get_mut_value_0, get_mut_value_1, get_mut_value_type,
};
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImplWasmOpcode;
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::one_of_impl::{
    OneOfImplConstructorOfClosure, OneOfImplI32,
};
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::type_support::{
    get_type_name_if_user_defined_array_type, get_type_name_if_user_defined_driver_action_spec,
    get_type_name_if_user_defined_edge_spec, get_type_name_if_user_defined_field_type,
    get_type_name_if_user_defined_function_type, get_type_name_if_user_defined_i32_array,
    get_type_name_if_user_defined_i32_set, get_type_name_if_user_defined_i32_tuple,
    get_type_name_if_user_defined_i32_tuple_2, get_type_name_if_user_defined_i32_tuple_3,
    get_type_name_if_user_defined_i32_vector, get_type_name_if_user_defined_module,
    get_type_name_if_user_defined_module_graph_spec, get_type_name_if_user_defined_module_graph_spec_tuple,
    get_type_name_if_user_defined_module_vector, get_type_name_if_user_defined_num_type,
    get_type_name_if_user_defined_recursion_group, get_type_name_if_user_defined_simd128,
    get_type_name_if_user_defined_simd128_2, get_type_name_if_user_defined_simd128_3,
    get_type_name_if_user_defined_simd128_tuple, get_type_name_if_user_defined_source_module_spec,
    get_type_name_if_user_defined_stmt_spec, get_type_name_if_user_defined_string_pair,
    get_type_name_if_user_defined_string_tuple, get_type_name_if_user_defined_string_tuple_2,
    get_type_name_if_user_defined_string_tuple_3, get_type_name_if_user_defined_struct_type,
    get_type_name_if_user_defined_then_export_spec, get_type_name_if_user_defined_u8,
    get_type_name_if_user_defined_wasm_opcode, get_type_name_if_user_defined_wasm_opcode_2,
    get_type_name_if_user_defined_wasm_opcode_3, get_type_name_if_user_defined_wasm_opcode_4,
    get_type_name_if_user_defined_wasm_opcode_5, get_type_name_if_user_defined_wasm_opcode_6,
};
use crate::test_::unittests::wasm::float32_cross_compiler_determinism_fuzztest::{
    ArbitraryFloat32Closure, ArbitraryFloat32Closure_2,
};
use crate::test_::unittests::wasm::simd_cross_compiler_determinism_fuzztest::{
    ArbitrarySimdClosure, ArbitrarySimdClosure_2, FuzzBinopOp, FuzzExtMulPairwiseTree,
};
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::{
    ArrayType, FieldType, FunctionType, Module, NumType, RecursionGroup, StructType, SubType, ValType,
};
use crate::third_party::abseil_cpp::absl::status::internal::statusor_internal::{
    OperatorBase, OperatorBaseCopyableAnyTuple, OperatorBaseElementOfImplCorpusTypeVariantI32, StatusOrData,
    StatusOrData_2,
};
use crate::third_party::abseil_cpp::absl::status::status::{Status, ok_status};
use crate::third_party::abseil_cpp::absl::status::statusor::{
    StatusOr, StatusOrCopyableAnyTuple, StatusOrElementOfImplCorpusTypeTupleCopyableAny,
    StatusOrElementOfImplCorpusTypeTupleElementOfImplCorpusType, StatusOrElementOfImplCorpusTypeVariantI32,
};
use crate::third_party::fuzztest::src::common::fuzztest_status_macros::fuzztest_return_if_not_ok;
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    AggregateOfImplConstructorOfClosure, AggregateOfImplDriverActionKind, AggregateOfImplDriverActionSpec,
    AggregateOfImplFieldType, AggregateOfImplFloat32, AggregateOfImplFn, AggregateOfImplFromValueClosure,
    AggregateOfImplFromValueClosure0_2, AggregateOfImplFromValueClosure1, AggregateOfImplFromValueClosureBool,
    AggregateOfImplFromValueClosureEdgeKind, AggregateOfImplFromValueClosureFloat32,
    AggregateOfImplFromValueClosureNoFuzzExtMulPairwiseTree, AggregateOfImplFromValueClosureNoSimd128Array,
    AggregateOfImplFromValueClosureNoSimd128Domain, AggregateOfImplFromValueClosureNoWasmOpcode,
    AggregateOfImplFromValueClosureSimd128Simd128, AggregateOfImplFromValueClosureSimd128Usize,
    AggregateOfImplFromValueClosureSourceModuleSpecVector, AggregateOfImplFromValueClosureThenSettleKind,
    AggregateOfImplFromValueClosureU8, AggregateOfImplFromValueClosureValue, AggregateOfImplFromValueClosureWasmOpcode,
    AggregateOfImplFromValueClosureWasmOpcodeElementOfImpl, AggregateOfImplFromValueClosureYes,
    AggregateOfImplGetValueClosure, AggregateOfImplGetValueClosure4,
    AggregateOfImplGetValueClosureConstructorOfClosure, AggregateOfImplGetValueClosureFieldType,
    AggregateOfImplGetValueClosureFloat32, AggregateOfImplGetValueClosureI32, AggregateOfImplGetValueClosureModule,
    AggregateOfImplGetValueClosureOpKind, AggregateOfImplGetValueClosureRecursionGroup,
    AggregateOfImplGetValueClosureSimd128, AggregateOfImplGetValueClosureU8, AggregateOfImplGetValueClosureWasmOpcode,
    AggregateOfImplI32, AggregateOfImplI32ArbitraryImpl, AggregateOfImplI32InRangeImplSimd128,
    AggregateOfImplI32InRangeImplWasmOpcode, AggregateOfImplI32Set, AggregateOfImplI32Vector,
    AggregateOfImplInitClosure2, AggregateOfImplInitClosureBoolI32, AggregateOfImplInitClosureBoolSimd128,
    AggregateOfImplInitClosureBoolWasmOpcode, AggregateOfImplInitClosureConstructorOfClosure,
    AggregateOfImplInitClosureFloat32, AggregateOfImplInitClosureFuzzBinopOp,
    AggregateOfImplInitClosureI32ArbitraryImpl, AggregateOfImplInitClosureI32Set, AggregateOfImplInitClosureI32Tuple,
    AggregateOfImplInitClosureI32Vector, AggregateOfImplInitClosureSimd128, AggregateOfImplInitClosureSimd128Domain,
    AggregateOfImplInitClosureSourceModuleSpec, AggregateOfImplInitClosureThenSettleKind, AggregateOfImplInitClosureU8,
    AggregateOfImplInitClosureU8ArbitraryImpl, AggregateOfImplInitClosureValue, AggregateOfImplInitClosureVoid,
    AggregateOfImplInitClosureWasmOpcode, AggregateOfImplInitClosure_2, AggregateOfImplInitClosure_4,
    AggregateOfImplInitWithTraversalCtxClosure, AggregateOfImplInitWithTraversalCtxClosureBool,
    AggregateOfImplInitWithTraversalCtxClosureI32, AggregateOfImplInitWithTraversalCtxClosureNo,
    AggregateOfImplInitWithTraversalCtxClosureSimd128, AggregateOfImplInitWithTraversalCtxClosureSourceModuleSpec,
    AggregateOfImplInitWithTraversalCtxClosureWasmOpcode, AggregateOfImplInitWithTraversalCtxClosure_2,
    AggregateOfImplModule, AggregateOfImplModuleGraphSpec, AggregateOfImplMutateClosure,
    AggregateOfImplMutateClosureConstructorOfClosure, AggregateOfImplMutateClosureFuzzBinopOp,
    AggregateOfImplMutateClosureI32, AggregateOfImplMutateClosureSimd128Domain,
    AggregateOfImplMutateClosureThenSettleKind, AggregateOfImplMutateClosureU8, AggregateOfImplMutateClosureWasmOpcode,
    AggregateOfImplOpKind, AggregateOfImplRecursionGroup, AggregateOfImplSimd128,
    AggregateOfImplSimd128DomainFuzzBinopOp, AggregateOfImplSimd128DomainSimd128,
    AggregateOfImplSimd128DomainSimd128Domain, AggregateOfImplStringStringBasicString,
    AggregateOfImplStringStringSequenceContainerOfImpl, AggregateOfImplStringValue, AggregateOfImplSubType,
    AggregateOfImplU16, AggregateOfImplU8, AggregateOfImplU8ArbitraryImpl, AggregateOfImplU8Domain,
    AggregateOfImplU8SequenceContainerOfImplBool, AggregateOfImplU8SequenceContainerOfImplI32, AggregateOfImplValType,
    AggregateOfImplValidateCorpusValueClosure, AggregateOfImplValidateCorpusValueClosure4,
    AggregateOfImplValidateCorpusValueClosureConstructorOfClosure, AggregateOfImplValidateCorpusValueClosureFieldType,
    AggregateOfImplValidateCorpusValueClosureFloat32, AggregateOfImplValidateCorpusValueClosureI32,
    AggregateOfImplValidateCorpusValueClosureModule, AggregateOfImplValidateCorpusValueClosureOpKind,
    AggregateOfImplValidateCorpusValueClosureRecursionGroup, AggregateOfImplValidateCorpusValueClosureSimd128,
    AggregateOfImplValidateCorpusValueClosureU8, AggregateOfImplValidateCorpusValueClosureWasmOpcode,
    AggregateOfImplWasmOpcode, AggregateOfImplYes, AggregateOfImpl_2, RequireCustomCorpusType,
    UpdateMemoryDictionaryClosure, UpdateMemoryDictionaryClosureFuzzBinopOp, UpdateMemoryDictionaryClosureI32,
    UpdateMemoryDictionaryClosureSimd128, UpdateMemoryDictionaryClosureSimd128Domain,
    UpdateMemoryDictionaryClosureThenSettleKind, UpdateMemoryDictionaryClosureU8,
    UpdateMemoryDictionaryClosureWasmOpcode,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::arbitrary_impl::{
    ArbitraryImpl, ArbitraryImplBool, ArbitraryImplString,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl::{
    AssociativeContainerOfImpl, ContainerOfImplBaseConstructorOfClosure, ContainerOfImplBaseDriverActionSpec,
    ContainerOfImplBaseEdgeSpec, ContainerOfImplBaseFieldType, ContainerOfImplBaseI32, ContainerOfImplBaseI8Allocator,
    ContainerOfImplBaseI8CharTraits, ContainerOfImplBaseModule, ContainerOfImplBaseOpKind,
    ContainerOfImplBaseRecursionGroup, ContainerOfImplBaseSubType, ContainerOfImplBaseSyntheticModuleKind,
    ContainerOfImplBaseU8, ContainerOfImplBaseU8InRangeImpl, SequenceContainerOfImplBaseConstructorOfClosure,
    SequenceContainerOfImplBaseDriverActionSpec, SequenceContainerOfImplBaseEdgeSpec, SequenceContainerOfImplBaseI32,
    SequenceContainerOfImplBaseI8Allocator, SequenceContainerOfImplBaseI8CharTraits, SequenceContainerOfImplBaseOpKind,
    SequenceContainerOfImplBaseSubType, SequenceContainerOfImplBaseSyntheticModuleKind, SequenceContainerOfImplBaseU8,
    SequenceContainerOfImplBaseU8InRangeImpl, SequenceContainerOfImplConstructorOfClosureSubType,
    SequenceContainerOfImplConstructorOfClosureValType, SequenceContainerOfImplDriverActionSpec,
    SequenceContainerOfImplEdgeSpec, SequenceContainerOfImplFieldType, SequenceContainerOfImplI32,
    SequenceContainerOfImplI8InRangeImpl, SequenceContainerOfImplModule, SequenceContainerOfImplRecursionGroup,
    SequenceContainerOfImplSourceModuleSpec, SequenceContainerOfImplStmtSpec,
    SequenceContainerOfImplSyntheticModuleKind, SequenceContainerOfImplU8,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain::Domain;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_base::{
    DomainBase, DomainBaseI32Array, DomainBaseI32SetTuple, DomainBaseI32Tuple, DomainBaseI32VectorTuple,
    DomainBaseSimd128_2, DomainBaseStmtSpecAggregateOfImpl, DomainBaseStringPair, DomainBaseStringTupleVoid,
    DomainBaseThenExportSpec, DomainBaseU8AggregateOfImpl,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_type_erasure::TypedDomainConcept;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::{
    ElementOfImpl, ElementOfImplCorpusType,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::filter_impl::FilterImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_range_impl::InRangeImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::map_impl::{
    MapImplBoolArbitraryImpl, MapImplValue, ReversibleMapImplArbitraryFloat32Closure,
    ReversibleMapImplArbitrarySimdClosure,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::mutation_metadata::MutationMetadata;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::serialization_helpers::{
    parse_with_domain_tuple, parse_with_domain_tuple_2, parse_with_domain_tuple_wasm_opcode,
    serialize_with_domain_tuple,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::traversal_context::{
    InitTraversalContext, InitTraversalContextFuzzBinopOpFilterImpl, InitTraversalContextWasmOpcode,
};
use crate::third_party::fuzztest::src::fuzztest::internal::meta::{
    apply_index, apply_index_12, apply_index_12_2, apply_index_12_3, apply_index_16, apply_index_16_2, apply_index_1_2,
    apply_index_2, apply_index_3_2, apply_index_3_3, apply_index_4_2, apply_index_4_3, apply_index_5, apply_index_5_2,
    apply_index_9, apply_index_9_2, apply_index_9_3, apply_index_update_memory_dictionary_closure_1,
    apply_index_update_memory_dictionary_closure_1_2, apply_index_update_memory_dictionary_closure_1_3,
    apply_index_update_memory_dictionary_closure_1_4, apply_index_update_memory_dictionary_closure_2,
    apply_index_update_memory_dictionary_closure_2_2, apply_index_update_memory_dictionary_closure_2_3,
    apply_index_update_memory_dictionary_closure_2_4, apply_index_update_memory_dictionary_closure_2_5,
    apply_index_update_memory_dictionary_closure_2_6, apply_index_update_memory_dictionary_closure_2_7,
    apply_index_validate_corpus_value_closure_1, apply_index_validate_corpus_value_closure_1_2,
    apply_index_validate_corpus_value_closure_1_3, apply_index_validate_corpus_value_closure_1_4,
    apply_index_validate_corpus_value_closure_1_5, apply_index_validate_corpus_value_closure_1_6,
    apply_index_validate_corpus_value_closure_1_7, apply_index_validate_corpus_value_closure_1_8,
    apply_index_validate_corpus_value_closure_1_9, apply_index_validate_corpus_value_closure_2,
    apply_index_validate_corpus_value_closure_2_10, apply_index_validate_corpus_value_closure_2_11,
    apply_index_validate_corpus_value_closure_2_2, apply_index_validate_corpus_value_closure_2_3,
    apply_index_validate_corpus_value_closure_2_4, apply_index_validate_corpus_value_closure_2_5,
    apply_index_validate_corpus_value_closure_2_6, apply_index_validate_corpus_value_closure_2_7,
    apply_index_validate_corpus_value_closure_2_8, apply_index_validate_corpus_value_closure_2_9,
    bind_aggregate_value_10, bind_aggregate_value_11, bind_aggregate_value_12, bind_aggregate_value_13,
    bind_aggregate_value_14, bind_aggregate_value_15, bind_aggregate_value_18, bind_aggregate_value_19,
    bind_aggregate_value_2, bind_aggregate_value_20, bind_aggregate_value_21, bind_aggregate_value_22,
    bind_aggregate_value_23, bind_aggregate_value_24, bind_aggregate_value_3, bind_aggregate_value_4,
    bind_aggregate_value_5, bind_aggregate_value_9, bind_aggregate_value_array_type,
    bind_aggregate_value_driver_action_spec, bind_aggregate_value_edge_spec, bind_aggregate_value_field_type,
    bind_aggregate_value_module_graph_spec, bind_aggregate_value_module_graph_spec_2, bind_aggregate_value_num_type,
    bind_aggregate_value_recursion_group, bind_aggregate_value_simd128, bind_aggregate_value_simd128_2,
    bind_aggregate_value_source_module_spec, bind_aggregate_value_stmt_spec, bind_aggregate_value_string,
    bind_aggregate_value_then_export_spec, bind_aggregate_value_wasm_opcode, switch,
};
use crate::third_party::fuzztest::src::fuzztest::internal::serialization::IRObject;
use crate::third_party::fuzztest::src::fuzztest::internal::status::prefix;
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::{
    BUF_SIZE_VALUE_MASK_U8_2, ContainerDictionary, DictionaryEntry, TablesOfRecentCompares,
};
use crate::third_party::fuzztest::src::fuzztest::internal::type_support::{
    AggregatePrinter, AggregatePrinterDriverActionSpec, AggregatePrinterModuleGraphSpec,
};
use rt::{Place as _, Ptr, Text as _};

impl AggregateOfImplI32ArbitraryImpl {
    #[inline]
    pub unsafe fn construct_copy_i32(&self, other: Ptr<Self>) {
        *self.p().cast::<DomainBaseI32Array>().m() = DomainBaseI32Array::new_copy_domain_base(other.cast());
        self.inner.construct_copy(other.inner.p());
    }

    #[inline]
    pub unsafe fn init_i32(&self, mut prng: BitGenRef) -> array<i32, 4> {
        let seed = DomainBaseI32Array::maybe_get_random_seed_bit_gen_ref_5(self, prng);
        if seed.to_bool_2() {
            return *seed.deref_mut();
        }
        apply_6::<
            AggregateOfImplInitClosureI32ArbitraryImpl,
            Ptr<TupleI32ArbitraryImplI32ArbitraryImpl>,
            Ptr<AggregateOfImplInitClosureI32ArbitraryImpl>,
            _,
            _,
            224,
            336,
        >(
            Ptr::to(&mut AggregateOfImplInitClosureI32ArbitraryImpl { prng: prng.p(), _of: PhantomData }), self.inner.p()
        )
    }

    #[inline]
    pub unsafe fn init_with_traversal_ctx_i32(
        &self,
        ret: Ptr<StatusOr<array<i32, 4>>>,
        mut prng: BitGenRef,
        ctx: Ptr<InitTraversalContext<Self>>,
    ) {
        fuzztest_return_if_not_ok!(ctx, ret);
        let seed = DomainBaseI32Array::maybe_get_random_seed_bit_gen_ref_5(self, prng);
        if seed.to_bool_2() {
            ret.construct_from_value_3(*seed.deref_move());
            return;
        }
        apply_index_4_2(
            ret,
            AggregateOfImplInitWithTraversalCtxClosure::<Self> { this_: self.p(), prng: prng.p(), ctx },
        );
    }

    #[inline]
    pub unsafe fn get_printer(&self) -> AggregatePrinter<Self, TupleI32ArbitraryImplI32ArbitraryImpl> {
        AggregatePrinter::<Self, TupleI32ArbitraryImplI32ArbitraryImpl> {
            domain: self.p(),
            inner: self.inner.p(),
            type_name: get_type_name_if_user_defined_i32_array(),
        }
    }

    #[inline]
    pub unsafe fn get_value_i32_array(&self, value: array<i32, 4>) -> array<i32, 4> { value }

    #[inline]
    pub unsafe fn from_value_i32_array(&self, value: array<i32, 4>) -> optional_3<array<i32, 4>> {
        optional_3::from_value_2(value)
    }

    /// Use the generic serializer when no custom corpus type is used, since it is
    /// more efficient. Eg a string value can be serialized as a string instead of
    /// as a sequence of char values.
    #[inline]
    pub unsafe fn parse_corpus_i32_array(&self, obj: Ptr<IRObject>) -> optional_3<array<i32, 4>> {
        obj.to_corpus_i32_array()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregateOfImplU8InRangeImplU8 {
    pub base: DomainBaseU8AggregateOfImpl,
    pub inner: tuple_16<InRangeImpl<u8>>,
}

rt::derives!(AggregateOfImplU8InRangeImplU8, base: DomainBaseU8AggregateOfImpl);

impl AggregateOfImplU8InRangeImplU8 {
    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        *self.p().cast::<DomainBaseU8AggregateOfImpl>().m() = DomainBaseU8AggregateOfImpl::new_move(other.cast());
        self.inner.construct_move(other.inner.p());
    }

    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) {
        *self.p().cast::<DomainBaseU8AggregateOfImpl>().m() =
            DomainBaseU8AggregateOfImpl::new_copy_domain_base(other.cast());
        self.inner.construct_copy(other.inner.p());
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.inner.destroy();
        DomainBaseU8AggregateOfImpl::destroy_2(self);
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        p1: in_place_t,
        inner: Ptr<InRangeImpl<u8>>,
        inner_2: Ptr<InRangeImpl<u8>>,
        inner_3: Ptr<InRangeImpl<u8>>,
        inner_4: Ptr<InRangeImpl<u8>>,
        inner_5: Ptr<InRangeImpl<u8>>,
        inner_6: Ptr<InRangeImpl<u8>>,
        inner_7: Ptr<InRangeImpl<u8>>,
        inner_8: Ptr<InRangeImpl<u8>>,
        inner_9: Ptr<InRangeImpl<u8>>,
        inner_10: Ptr<InRangeImpl<u8>>,
        inner_11: Ptr<InRangeImpl<u8>>,
        inner_12: Ptr<InRangeImpl<u8>>,
        inner_13: Ptr<InRangeImpl<u8>>,
        inner_14: Ptr<InRangeImpl<u8>>,
        inner_15: Ptr<InRangeImpl<u8>>,
        inner_16: Ptr<InRangeImpl<u8>>,
    ) {
        *self.p().cast::<DomainBaseU8AggregateOfImpl>().m() = DomainBaseU8AggregateOfImpl::new();
        self.inner.construct(
            inner, inner_2, inner_3, inner_4, inner_5, inner_6, inner_7, inner_8, inner_9, inner_10, inner_11,
            inner_12, inner_13, inner_14, inner_15, inner_16,
        );
    }

    #[inline]
    pub unsafe fn init(&self, mut prng: BitGenRef) -> array<u8, 16> {
        let seed = self.maybe_get_random_seed_bit_gen_ref_5(prng);
        if seed.to_bool_2() {
            return *seed.deref_mut();
        }
        apply_move_tuple_ref(Ptr::to(&mut AggregateOfImplInitClosureU8InRangeImpl { prng: prng.p() }), self.inner.p())
    }

    #[inline]
    pub unsafe fn init_with_traversal_ctx(
        &self,
        ret: Ptr<StatusOr<array<u8, 16>>>,
        mut prng: BitGenRef,
        ctx: Ptr<InitTraversalContext<Self>>,
    ) {
        fuzztest_return_if_not_ok!(ctx, ret);
        let seed = self.maybe_get_random_seed_bit_gen_ref_5(prng);
        if seed.to_bool_2() {
            ret.construct_from_value_3(*seed.deref_move());
            return;
        }
        apply_index_16_2(
            ret,
            AggregateOfImplInitWithTraversalCtxClosure::<Self> { this_: self.p(), prng: prng.p(), ctx },
        );
    }

    #[inline]
    pub unsafe fn mutate(
        &self,
        val: Ptr<array<u8, 16>>,
        mut prng: BitGenRef,
        metadata: Ptr<MutationMetadata>,
        mut only_shrink: bool,
    ) {
        let size = rt::room!(integral_constant<i32>);
        let mut bound = bind_aggregate_value_24(val, size);
        // Filter the tuple to only the mutable fields.
        // The const ones can't be mutated.
        // Eg in `std::pair<const int, int>` for maps.
        let offset = uniform_bit_gen_ref(prng.p(), 0, ACTUAL_SIZE_U8 as i32);
        switch::<16, _>(
            offset as usize,
            AggregateOfImplMutateClosure::<Self, tuple_16<Ptr<u8>>> {
                this_: self.p(),
                bound: bound.p(),
                prng: prng.p(),
                metadata,
                only_shrink: only_shrink.p(),
            },
        );
    }

    #[inline]
    pub unsafe fn update_memory_dictionary(
        &self,
        val: Ptr<array<u8, 16>>,
        mut cmp_tables: Ptr<TablesOfRecentCompares>,
    ) {
        // Copy codes from Mutate that does the mutable domain filtering things.
        let size = rt::room!(integral_constant<i32>);
        let mut bound = bind_aggregate_value_24(val, size);
        // Apply UpdateMemoryDictionary to every mutable domain.
        apply_index_16(UpdateMemoryDictionaryClosure::<Self, tuple_16<Ptr<u8>>> {
            this_: self.p(),
            bound: bound.p(),
            cmp_tables: cmp_tables.p(),
        });
    }

    #[inline]
    pub unsafe fn get_printer(&self) -> AggregatePrinter<Self, tuple_16<InRangeImpl<u8>>> {
        AggregatePrinter::<Self, tuple_16<InRangeImpl<u8>>> {
            domain: self.p(),
            inner: self.inner.p(),
            type_name: get_type_name_if_user_defined_u8(),
        }
    }

    #[inline]
    pub unsafe fn get_value(&self, value: array<u8, 16>) -> array<u8, 16> { value }

    #[inline]
    pub unsafe fn from_value(&self, value: array<u8, 16>) -> optional_3<array<u8, 16>> {
        optional_3::from_value_2(value)
    }

    #[inline]
    pub unsafe fn parse_corpus(&self, obj: Ptr<IRObject>) -> optional_3<array<u8, 16>> { obj.to_corpus_u8_array() }

    #[inline]
    pub unsafe fn serialize_corpus(&self, ret: Ptr<IRObject>, v: Ptr<array<u8, 16>>) {
        IRObject::from_corpus_2(ret, v);
    }

    #[inline]
    pub unsafe fn validate_corpus_value(&self, ret: Ptr<Status>, corpus_value: Ptr<array<u8, 16>>) {
        ok_status(ret);
        let _result = rt::guard(ret);
        apply_index_16(AggregateOfImplValidateCorpusValueClosure::<Self, array<u8, 16>> {
            result: ret,
            this_: self.p(),
            corpus_value,
        });
        core::mem::forget(_result);
    }
}

impl AggregateOfImplSimd128 {
    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        *self.p().cast::<DomainBaseSimd128_2>().m() = DomainBaseSimd128_2::new_move(other.cast());
        self.inner.construct_move(other.inner.p());
    }

    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) {
        *self.p().cast::<DomainBaseSimd128_2>().m() = DomainBaseSimd128_2::new_copy(other.cast());
        self.inner.construct_copy(other.inner.p());
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.inner.destroy();
        DomainBaseSimd128_2::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self, p1: in_place_t, inner: Ptr<Domain<Simd128>>, inner_2: Ptr<Domain<Simd128>>) {
        *self.p().cast::<DomainBaseSimd128_2>().m() = DomainBaseSimd128_2::new();
        self.inner.construct(inner, inner_2);
    }

    #[inline]
    pub unsafe fn update_memory_dictionary_simd128(
        &self,
        val: Ptr<TupleCopyableAnyCopyableAny>,
        mut cmp_tables: Ptr<TablesOfRecentCompares>,
    ) {
        // Copy codes from Mutate that does the mutable domain filtering things.
        let size = rt::room!(integral_constant<i32>);
        let mut bound = bind_aggregate_value_9(val, size);
        // Apply UpdateMemoryDictionary to every mutable domain.
        apply_index_update_memory_dictionary_closure_2(UpdateMemoryDictionaryClosure::<
            Self,
            tuple_2<Ptr<CopyableAny>, Ptr<CopyableAny>>,
        > {
            this_: self.p(),
            bound: bound.p(),
            cmp_tables: cmp_tables.p(),
        });
    }

    #[inline]
    pub unsafe fn get_printer(&self) -> AggregatePrinter<Self, TupleSimd128Domain> {
        AggregatePrinter::<Self, TupleSimd128Domain> {
            domain: self.p(),
            inner: self.inner.p(),
            type_name: get_type_name_if_user_defined_simd128(),
        }
    }

    #[inline]
    pub unsafe fn validate_corpus_value(&self, ret: Ptr<Status>, corpus_value: Ptr<TupleCopyableAnyCopyableAny>) {
        ok_status(ret);
        let _result = rt::guard(ret);
        apply_index_validate_corpus_value_closure_2(AggregateOfImplValidateCorpusValueClosure::<
            Self,
            TupleCopyableAnyCopyableAny,
        > {
            result: ret,
            this_: self.p(),
            corpus_value,
        });
        core::mem::forget(_result);
    }
}

impl AggregateOfImplStringValue {
    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        *self.p().cast::<DomainBaseStringPair>().m() = DomainBaseStringPair::new_move(other.cast());
        self.inner.construct_move(other.inner.p());
    }

    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) {
        *self.p().cast::<DomainBaseStringPair>().m() = DomainBaseStringPair::new_copy(other.cast());
        self.inner.construct_copy(other.inner.p());
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.inner.destroy();
        DomainBaseStringPair::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self, p1: in_place_t, inner: Ptr<ArbitraryImplString>, inner_2: Ptr<Domain<Value>>) {
        *self.p().cast::<DomainBaseStringPair>().m() = DomainBaseStringPair::new();
        self.inner.construct(inner, inner_2);
    }

    #[inline]
    pub unsafe fn update_memory_dictionary_string_pair(
        &self,
        val: Ptr<TupleStringBasicStringCopyableAny>,
        mut cmp_tables: Ptr<TablesOfRecentCompares>,
    ) {
        // Copy codes from Mutate that does the mutable domain filtering things.
        let size = rt::room!(integral_constant<i32>);
        let mut bound = bind_aggregate_value_12(val, size);
        // Apply UpdateMemoryDictionary to every mutable domain.
        apply_index_update_memory_dictionary_closure_2_7(UpdateMemoryDictionaryClosure::<
            Self,
            tuple_2<Ptr<string>, Ptr<CopyableAny>>,
        > {
            this_: self.p(),
            bound: bound.p(),
            cmp_tables: cmp_tables.p(),
        });
    }

    #[inline]
    pub unsafe fn get_printer(&self) -> AggregatePrinter<Self, TupleStringArbitraryImplValue> {
        AggregatePrinter::<Self, TupleStringArbitraryImplValue> {
            domain: self.p(),
            inner: self.inner.p(),
            type_name: get_type_name_if_user_defined_string_pair(),
        }
    }

    #[inline]
    pub unsafe fn validate_corpus_value(&self, ret: Ptr<Status>, corpus_value: Ptr<TupleStringBasicStringCopyableAny>) {
        ok_status(ret);
        let _result = rt::guard(ret);
        apply_index_validate_corpus_value_closure_2_8(AggregateOfImplValidateCorpusValueClosure::<
            Self,
            TupleStringBasicStringCopyableAny,
        > {
            result: ret,
            this_: self.p(),
            corpus_value,
        });
        core::mem::forget(_result);
    }
}

impl AggregateOfImplI32 {
    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        *self.p().cast::<DomainBaseI32Tuple>().m() = DomainBaseI32Tuple::new_move(other.cast());
        self.inner.construct_move(other.inner.p());
    }

    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) {
        *self.p().cast::<DomainBaseI32Tuple>().m() = DomainBaseI32Tuple::new_copy_domain_base_2(other.cast());
        self.inner.construct_copy(other.inner.p());
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.inner.destroy();
        DomainBaseI32Tuple::destroy_2(self);
    }

    #[inline]
    pub unsafe fn construct(&self, p1: in_place_t, inner: Ptr<InRangeImpl<i32>>) {
        *self.p().cast::<DomainBaseI32Tuple>().m() = DomainBaseI32Tuple::new();
        self.inner.construct(inner);
    }

    #[inline]
    pub unsafe fn update_memory_dictionary_i32(
        &self,
        val: Ptr<tuple_1_2>,
        mut cmp_tables: Ptr<TablesOfRecentCompares>,
    ) {
        // Copy codes from Mutate that does the mutable domain filtering things.
        let size = rt::room!(integral_constant<i32>);
        let mut bound = bind_aggregate_value_3(val, size);
        // Apply UpdateMemoryDictionary to every mutable domain.
        apply_index_update_memory_dictionary_closure_1(UpdateMemoryDictionaryClosure::<Self, tuple_1<Ptr<i32>>> {
            this_: self.p(),
            bound: bound.p(),
            cmp_tables: cmp_tables.p(),
        });
    }

    #[inline]
    pub unsafe fn get_printer(&self) -> AggregatePrinter<Self, TupleInRangeImpl<InRangeImpl<i32>>> {
        AggregatePrinter::<Self, TupleInRangeImpl<InRangeImpl<i32>>> {
            domain: self.p(),
            inner: self.inner.p(),
            type_name: get_type_name_if_user_defined_i32_tuple_3(),
        }
    }

    #[inline]
    pub unsafe fn get_value_i32(&self, value: tuple_1_2) -> tuple_1_2 { value }

    #[inline]
    pub unsafe fn from_value_i32(&self, value: tuple_1_2) -> OptionalI32Tuple { OptionalI32Tuple::from_value_4(value) }

    #[inline]
    pub unsafe fn parse_corpus_i32(&self, obj: Ptr<IRObject>) -> OptionalI32Tuple { obj.to_corpus_i32_tuple() }

    #[inline]
    pub unsafe fn validate_corpus_value(&self, ret: Ptr<Status>, corpus_value: Ptr<tuple_1_2>) {
        ok_status(ret);
        let _result = rt::guard(ret);
        apply_index_validate_corpus_value_closure_1(AggregateOfImplValidateCorpusValueClosure::<Self, tuple_1_2> {
            result: ret,
            this_: self.p(),
            corpus_value,
        });
        core::mem::forget(_result);
    }
}

impl AggregateOfImplI32Set {
    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        *self.p().cast::<DomainBaseI32SetTuple>().m() = DomainBaseI32SetTuple::new_move(other.cast());
        self.inner.construct_move(other.inner.p());
    }

    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) {
        *self.p().cast::<DomainBaseI32SetTuple>().m() = DomainBaseI32SetTuple::new_copy(other.cast());
        self.inner.construct_copy(other.inner.p());
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.inner.destroy();
        DomainBaseI32SetTuple::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        p1: in_place_t,
        inner: Ptr<AssociativeContainerOfImpl<SetI32AllocatorI32, InRangeImpl<i32>, i32>>,
        inner_2: Ptr<AssociativeContainerOfImpl<SetI32AllocatorI32, InRangeImpl<i32>, i32>>,
    ) {
        *self.p().cast::<DomainBaseI32SetTuple>().m() = DomainBaseI32SetTuple::new();
        self.inner.construct(inner, inner_2);
    }

    #[inline]
    pub unsafe fn get_printer(&self) -> AggregatePrinter<Self, TupleI32SetAssociativeContainerOfImpl> {
        AggregatePrinter::<Self, TupleI32SetAssociativeContainerOfImpl> {
            domain: self.p(),
            inner: self.inner.p(),
            type_name: get_type_name_if_user_defined_i32_set(),
        }
    }

    #[inline]
    pub unsafe fn validate_corpus_value(
        &self,
        ret: Ptr<Status>,
        corpus_value: Ptr<TupleListList<list<i32, allocator<i32>>>>,
    ) {
        ok_status(ret);
        let _result = rt::guard(ret);
        apply_index_validate_corpus_value_closure_2_5(AggregateOfImplValidateCorpusValueClosureI32 {
            result: ret,
            this_: self.p(),
            corpus_value,
        });
        core::mem::forget(_result);
    }
}

impl AggregateOfImplStringStringBasicString {
    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) {
        *self.p().cast::<DomainBaseStringTupleVoid>().m() = DomainBaseStringTupleVoid::new_copy(other.cast());
        self.inner.construct_copy(other.inner.p());
    }

    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        *self.p().cast::<DomainBaseStringTupleVoid>().m() = DomainBaseStringTupleVoid::new_move(other.cast());
        self.inner.construct_move(other.inner.p());
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.inner.destroy();
        DomainBaseStringTupleVoid::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self, p1: in_place_t, inner: Ptr<ArbitraryImplString>) {
        *self.p().cast::<DomainBaseStringTupleVoid>().m() = DomainBaseStringTupleVoid::new();
        self.inner.construct(inner);
    }

    #[inline]
    pub unsafe fn update_memory_dictionary_string(
        &self,
        val: Ptr<TupleStringBasicStringI8>,
        mut cmp_tables: Ptr<TablesOfRecentCompares>,
    ) {
        // Copy codes from Mutate that does the mutable domain filtering things.
        let size = rt::room!(integral_constant<i32>);
        let mut bound = bind_aggregate_value_2(val, size);
        // Apply UpdateMemoryDictionary to every mutable domain.
        apply_index_update_memory_dictionary_closure_1_2(UpdateMemoryDictionaryClosure::<Self, tuple_1<Ptr<string>>> {
            this_: self.p(),
            bound: bound.p(),
            cmp_tables: cmp_tables.p(),
        });
    }

    #[inline]
    pub unsafe fn get_value_string(&self, ret: Ptr<TupleStringBasicStringI8>, value: Ptr<TupleStringBasicStringI8>) {
        *ret.m() = TupleStringBasicStringI8::new_copy(value);
    }

    #[inline]
    pub unsafe fn from_value_string(&self, ret: Ptr<OptionalStringTupleI8>, value: Ptr<TupleStringBasicStringI8>) {
        *ret.m() = OptionalStringTupleI8::from_value_2(value);
    }

    #[inline]
    pub unsafe fn parse_corpus_string(&self, ret: Ptr<OptionalStringTupleI8>, obj: Ptr<IRObject>) {
        obj.to_corpus_tuple::<_, 1, TupleOptional<OptionalStringBasicString>>(ret);
    }

    #[inline]
    pub unsafe fn validate_corpus_value(&self, ret: Ptr<Status>, corpus_value: Ptr<TupleStringBasicStringI8>) {
        ok_status(ret);
        let _result = rt::guard(ret);
        apply_index_validate_corpus_value_closure_1_2(AggregateOfImplValidateCorpusValueClosure::<
            Self,
            TupleStringBasicStringI8,
        > {
            result: ret,
            this_: self.p(),
            corpus_value,
        });
        core::mem::forget(_result);
    }
}

impl AggregateOfImplFn {
    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) {
        *self.p().cast::<DomainBase<Self, TupleStringBasicStringI8, TupleTuple<TupleCopyableAny>>>().m() =
            DomainBase::new_copy(other.cast());
        self.inner.construct_copy(other.inner.p());
    }

    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        *self.p().cast::<DomainBase<Self, TupleStringBasicStringI8, TupleTuple<TupleCopyableAny>>>().m() =
            DomainBase::new_move(other.cast());
        self.inner.construct_move(other.inner.p());
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.inner.destroy();
        <DomainBase<Self, TupleStringBasicStringI8, TupleTuple<TupleCopyableAny>>>::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self, p1: in_place_t, inner: Ptr<MapImplValue>) {
        *self.p().cast::<DomainBase<Self, TupleStringBasicStringI8, TupleTuple<TupleCopyableAny>>>().m() =
            DomainBase::new();
        self.inner.construct(inner);
    }

    #[inline]
    pub unsafe fn validate_corpus_value(&self, ret: Ptr<Status>, corpus_value: Ptr<TupleTuple<TupleCopyableAny>>) {
        ok_status(ret);
        let _result = rt::guard(ret);
        apply_index_validate_corpus_value_closure_1_4(AggregateOfImplValidateCorpusValueClosure::<
            Self,
            TupleTuple<TupleCopyableAny>,
        > {
            result: ret,
            this_: self.p(),
            corpus_value,
        });
        core::mem::forget(_result);
    }
}

impl AggregateOfImplI32Vector {
    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        *self.p().cast::<DomainBaseI32VectorTuple>().m() = DomainBaseI32VectorTuple::new_move(other.cast());
        self.inner.construct_move(other.inner.p());
    }

    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) {
        *self.p().cast::<DomainBaseI32VectorTuple>().m() = DomainBaseI32VectorTuple::new_copy(other.cast());
        self.inner.construct_copy(other.inner.p());
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.inner.destroy();
        DomainBaseI32VectorTuple::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        p1: in_place_t,
        inner: Ptr<SequenceContainerOfImplI32>,
        inner_2: Ptr<InRangeImpl<i32>>,
    ) {
        *self.p().cast::<DomainBaseI32VectorTuple>().m() = DomainBaseI32VectorTuple::new();
        self.inner.construct(inner, inner_2);
    }

    #[inline]
    pub unsafe fn update_memory_dictionary_i32(
        &self,
        val: Ptr<TupleI32VectorI32>,
        mut cmp_tables: Ptr<TablesOfRecentCompares>,
    ) {
        // Copy codes from Mutate that does the mutable domain filtering things.
        let size = rt::room!(integral_constant<i32>);
        let mut bound = bind_aggregate_value_14(val, size);
        // Apply UpdateMemoryDictionary to every mutable domain.
        apply_index_update_memory_dictionary_closure_2_2(UpdateMemoryDictionaryClosure::<Self, TupleI32Vector> {
            this_: self.p(),
            bound: bound.p(),
            cmp_tables: cmp_tables.p(),
        });
    }

    #[inline]
    pub unsafe fn get_printer(&self) -> AggregatePrinter<Self, TupleI32VectorSequenceContainerOfImpl> {
        AggregatePrinter::<Self, TupleI32VectorSequenceContainerOfImpl> {
            domain: self.p(),
            inner: self.inner.p(),
            type_name: get_type_name_if_user_defined_i32_vector(),
        }
    }

    #[inline]
    pub unsafe fn validate_corpus_value(&self, ret: Ptr<Status>, corpus_value: Ptr<TupleI32VectorI32>) {
        ok_status(ret);
        let _result = rt::guard(ret);
        apply_index_validate_corpus_value_closure_2_2(AggregateOfImplValidateCorpusValueClosure::<
            Self,
            TupleI32VectorI32,
        > {
            result: ret,
            this_: self.p(),
            corpus_value,
        });
        core::mem::forget(_result);
    }
}

impl AggregateOfImplModuleGraphSpec {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.inner.destroy();
        <DomainBase<Self, TupleModuleGraphSpec, TupleU8Tuple>>::destroy(self);
    }

    #[inline]
    pub unsafe fn init_module_graph_spec(&self, ret: Ptr<TupleU8Tuple>, mut prng: BitGenRef) {
        {
            rt::object!(OptionalU8TupleTuple, mut seed => <DomainBase<Self, TupleModuleGraphSpec, TupleU8Tuple>>::maybe_get_random_seed(self, seed.p(), prng));
            if seed.to_bool_2() {
                ret.construct_copy(seed.deref_mut_2());
                return;
            }
        }
        apply_move_2::<_, _, _, AggregateOfImplDriverActionSpec>(
            ret,
            Ptr::to(&mut AggregateOfImplInitClosure_4::<
                TupleModuleGraphSpec,
                { RequireCustomCorpusType::No as i32 },
                AggregateOfImplDriverActionSpec,
            > {
                prng: prng.p(),
                _of: PhantomData,
            }),
            self.inner.p(),
        );
    }

    #[inline]
    pub unsafe fn update_memory_dictionary_module_graph_spec(
        &self,
        val: Ptr<TupleU8Tuple>,
        mut cmp_tables: Ptr<TablesOfRecentCompares>,
    ) {
        // Copy codes from Mutate that does the mutable domain filtering things.
        let size = rt::room!(integral_constant<i32>);
        let mut bound = bind_aggregate_value_4(val, size);
        // Apply UpdateMemoryDictionary to every mutable domain.
        apply_index_update_memory_dictionary_closure_1_4(UpdateMemoryDictionaryClosure::<
            Self,
            tuple_1<Ptr<TupleU8ListTupleU8>>,
        > {
            this_: self.p(),
            bound: bound.p(),
            cmp_tables: cmp_tables.p(),
        });
    }

    #[inline]
    pub unsafe fn get_printer(&self) -> AggregatePrinter<Self, TupleAggregateOfImpl<AggregateOfImplDriverActionSpec>> {
        AggregatePrinter::<Self, TupleAggregateOfImpl<AggregateOfImplDriverActionSpec>> {
            domain: self.p(),
            inner: self.inner.p(),
            type_name: get_type_name_if_user_defined_module_graph_spec_tuple(),
        }
    }

    #[inline]
    pub unsafe fn validate_corpus_value(&self, ret: Ptr<Status>, corpus_value: Ptr<TupleU8Tuple>) {
        ok_status(ret);
        let _result = rt::guard(ret);
        apply_index_validate_corpus_value_closure_1_8(
            AggregateOfImplValidateCorpusValueClosure::<Self, TupleU8Tuple> {
                result: ret,
                this_: self.p(),
                corpus_value,
            },
        );
        core::mem::forget(_result);
    }
}

impl AggregateOfImplWasmOpcode {
    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) {
        *self.p().cast::<DomainBase<Self, TupleWasmOpcode, TupleElementOfImplCorpusTypeCopyableAny>>().m() =
            DomainBase::new_copy(other.cast());
        self.inner.construct_copy(other.inner.p());
    }

    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        *self.p().cast::<DomainBase<Self, TupleWasmOpcode, TupleElementOfImplCorpusTypeCopyableAny>>().m() =
            DomainBase::new_move(other.cast());
        self.inner.construct_move(other.inner.p());
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.inner.destroy();
        <DomainBase<Self, TupleWasmOpcode, TupleElementOfImplCorpusTypeCopyableAny>>::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self, p1: in_place_t, inner: Ptr<ElementOfImplWasmOpcode>, inner_2: Ptr<Domain<Float32>>) {
        *self.p().cast::<DomainBase<Self, TupleWasmOpcode, TupleElementOfImplCorpusTypeCopyableAny>>().m() =
            DomainBase::new();
        self.inner.construct(inner, inner_2);
    }

    #[inline]
    pub unsafe fn update_memory_dictionary_wasm_opcode(
        &self,
        val: Ptr<TupleElementOfImplCorpusTypeCopyableAny>,
        mut cmp_tables: Ptr<TablesOfRecentCompares>,
    ) {
        // Copy codes from Mutate that does the mutable domain filtering things.
        let size = rt::room!(integral_constant<i32>);
        let mut bound = bind_aggregate_value_10(val, size);
        // Apply UpdateMemoryDictionary to every mutable domain.
        apply_index_update_memory_dictionary_closure_2_6(UpdateMemoryDictionaryClosure::<
            Self,
            tuple_2<Ptr<usize>, Ptr<CopyableAny>>,
        > {
            this_: self.p(),
            bound: bound.p(),
            cmp_tables: cmp_tables.p(),
        });
    }

    #[inline]
    pub unsafe fn get_printer(&self) -> AggregatePrinter<Self, TupleWasmOpcodeElementOfImplFloat32> {
        AggregatePrinter::<Self, TupleWasmOpcodeElementOfImplFloat32> {
            domain: self.p(),
            inner: self.inner.p(),
            type_name: get_type_name_if_user_defined_wasm_opcode_3(),
        }
    }

    #[inline]
    pub unsafe fn validate_corpus_value(
        &self,
        ret: Ptr<Status>,
        corpus_value: Ptr<TupleElementOfImplCorpusTypeCopyableAny>,
    ) {
        ok_status(ret);
        let _result = rt::guard(ret);
        apply_index_validate_corpus_value_closure_2_7(AggregateOfImplValidateCorpusValueClosure::<
            Self,
            TupleElementOfImplCorpusTypeCopyableAny,
        > {
            result: ret,
            this_: self.p(),
            corpus_value,
        });
        core::mem::forget(_result);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregateOfImplWasmOpcodeElementOfImplSimd128 {
    pub base: DomainBase<
        AggregateOfImplWasmOpcodeElementOfImplSimd128,
        TupleWasmOpcodeSimd128Simd128,
        TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2,
    >,
    pub inner: TupleWasmOpcodeElementOfImplSimd128,
}

rt::derives!(AggregateOfImplWasmOpcodeElementOfImplSimd128, base: DomainBase<AggregateOfImplWasmOpcodeElementOfImplSimd128, TupleWasmOpcodeSimd128Simd128, TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2>);

impl AggregateOfImplWasmOpcodeElementOfImplSimd128 {
    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) {
        *self.p().cast::<DomainBase<Self, TupleWasmOpcodeSimd128Simd128, TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2>>().m() = DomainBase::new_copy(other.cast());
        self.inner.construct_copy(other.inner.p());
    }

    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        *self.p().cast::<DomainBase<Self, TupleWasmOpcodeSimd128Simd128, TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2>>().m() = DomainBase::new_move(other.cast());
        self.inner.construct_move(other.inner.p());
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.inner.destroy_wasm_opcode();
        <DomainBase<Self, TupleWasmOpcodeSimd128Simd128, TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2>>::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        p1: in_place_t,
        inner: Ptr<ElementOfImplWasmOpcode>,
        inner_2: Ptr<ElementOfImplWasmOpcode>,
        inner_3: Ptr<ElementOfImplWasmOpcode>,
        inner_4: Ptr<AggregateOfImplSimd128DomainSimd128Domain>,
        inner_5: Ptr<AggregateOfImplU8InRangeImplU8>,
        inner_6: Ptr<AggregateOfImplU8InRangeImplU8>,
        inner_7: Ptr<AggregateOfImplU8InRangeImplU8>,
        inner_8: Ptr<AggregateOfImplU8InRangeImplU8>,
        inner_9: Ptr<AggregateOfImplU8InRangeImplU8>,
        inner_10: Ptr<AggregateOfImplU8InRangeImplU8>,
        inner_11: Ptr<InRangeImpl<i32>>,
        inner_12: Ptr<ArbitraryImplBool>,
    ) {
        *self.p().cast::<DomainBase<Self, TupleWasmOpcodeSimd128Simd128, TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2>>().m() = DomainBase::new();
        self.inner.construct_with_12_values(
            inner, inner_2, inner_3, inner_4, inner_5, inner_6, inner_7, inner_8, inner_9, inner_10, inner_11, inner_12,
        );
    }

    #[inline]
    pub unsafe fn init(&self, ret: Ptr<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2>, mut prng: BitGenRef) {
        {
            rt::object!(
                OptionalElementOfImplCorpusTypeTupleCopyableAnyTuple,
                seed = self.maybe_get_random_seed_wasm_opcode_tuple(prng)
            );
            if seed.to_bool_2() {
                ret.construct_copy((*seed).deref_mut_2());
                return;
            }
        }
        apply_wasm_opcode_element_of_impl(
            ret,
            Ptr::to(&mut AggregateOfImplInitClosureSimd128Array { prng: prng.p() }),
            self.inner.p(),
        );
    }

    #[inline]
    pub unsafe fn init_with_traversal_ctx(
        &self,
        ret: Ptr<StatusOr<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2>>,
        mut prng: BitGenRef,
        ctx: Ptr<InitTraversalContext<Self>>,
    ) {
        fuzztest_return_if_not_ok!(ctx, ret);
        {
            rt::object!(
                OptionalElementOfImplCorpusTypeTupleCopyableAnyTuple,
                seed = self.maybe_get_random_seed_wasm_opcode_tuple(prng)
            );
            if seed.to_bool_2() {
                ret.construct_from_value_2((*seed).deref_move_2());
                return;
            }
        }
        apply_index_12_2(
            ret,
            AggregateOfImplInitWithTraversalCtxClosure::<Self> { this_: self.p(), prng: prng.p(), ctx },
        );
    }

    #[inline]
    pub unsafe fn mutate(
        &self,
        val: Ptr<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2>,
        mut prng: BitGenRef,
        metadata: Ptr<MutationMetadata>,
        mut only_shrink: bool,
    ) {
        let size = rt::room!(integral_constant<i32>);
        let mut bound = bind_aggregate_value_23(val, size);
        // Filter the tuple to only the mutable fields.
        // The const ones can't be mutated.
        // Eg in `std::pair<const int, int>` for maps.
        let offset = uniform_bit_gen_ref(prng.p(), 0, ACTUAL_SIZE_SIMD128 as i32);
        switch::<12, _>(
            offset as usize,
            AggregateOfImplMutateClosure::<Self, TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8> {
                this_: self.p(),
                bound: bound.p(),
                prng: prng.p(),
                metadata,
                only_shrink: only_shrink.p(),
            },
        );
    }

    #[inline]
    pub unsafe fn update_memory_dictionary(
        &self,
        val: Ptr<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2>,
        mut cmp_tables: Ptr<TablesOfRecentCompares>,
    ) {
        // Copy codes from Mutate that does the mutable domain filtering things.
        let size = rt::room!(integral_constant<i32>);
        let mut bound = bind_aggregate_value_23(val, size);
        // Apply UpdateMemoryDictionary to every mutable domain.
        apply_index_12(UpdateMemoryDictionaryClosure::<Self, TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8> {
            this_: self.p(),
            bound: bound.p(),
            cmp_tables: cmp_tables.p(),
        });
    }

    #[inline]
    pub unsafe fn get_printer(&self) -> AggregatePrinter<Self, TupleWasmOpcodeElementOfImplSimd128> {
        AggregatePrinter::<Self, TupleWasmOpcodeElementOfImplSimd128> {
            domain: self.p(),
            inner: self.inner.p(),
            type_name: get_type_name_if_user_defined_wasm_opcode_5(),
        }
    }

    #[inline]
    pub unsafe fn get_value(
        &self,
        value: Ptr<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2>,
    ) -> TupleWasmOpcodeSimd128Simd128 {
        apply_index_12_3(AggregateOfImplGetValueClosure::<
            Self,
            TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2,
        > {
            this_: self.p(),
            value,
        })
    }

    #[inline]
    pub unsafe fn from_value(
        &self,
        ret: Ptr<OptionalElementOfImplCorpusTypeTupleCopyableAnyTuple>,
        value: Ptr<TupleWasmOpcodeSimd128Simd128>,
    ) {
        apply_index_12_2(
            ret,
            AggregateOfImplFromValueClosure::<TupleWasmOpcodeSimd128Simd128, Self> { value, this_: self.p() },
        );
    }

    #[inline]
    pub unsafe fn parse_corpus(
        &self,
        ret: Ptr<OptionalElementOfImplCorpusTypeTupleCopyableAnyTuple>,
        obj: Ptr<IRObject>,
    ) {
        parse_with_domain_tuple_wasm_opcode(ret, self.inner.p(), obj, 0);
    }

    #[inline]
    pub unsafe fn serialize_corpus(
        &self,
        ret: Ptr<IRObject>,
        v: Ptr<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2>,
    ) {
        serialize_with_domain_tuple::<_, _, 12>(ret, self.inner.p(), v);
    }

    #[inline]
    pub unsafe fn validate_corpus_value(
        &self,
        ret: Ptr<Status>,
        corpus_value: Ptr<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2>,
    ) {
        ok_status(ret);
        let _result = rt::guard(ret);
        apply_index_12(AggregateOfImplValidateCorpusValueClosure::<
            Self,
            TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2,
        > {
            result: ret,
            this_: self.p(),
            corpus_value,
        });
        core::mem::forget(_result);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregateOfImplWasmOpcodeElementOfImplWasmOpcode {
    pub base: DomainBase<
        AggregateOfImplWasmOpcodeElementOfImplWasmOpcode,
        TupleWasmOpcodeWasmOpcodeSimd128,
        TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
    >,
    pub inner: TupleWasmOpcodeElementOfImplWasmOpcodeElementOfImpl,
}

rt::derives!(AggregateOfImplWasmOpcodeElementOfImplWasmOpcode, base: DomainBase<AggregateOfImplWasmOpcodeElementOfImplWasmOpcode, TupleWasmOpcodeWasmOpcodeSimd128, TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny>);

impl AggregateOfImplWasmOpcodeElementOfImplWasmOpcode {
    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        *self
            .p()
            .cast::<DomainBase<
                Self,
                TupleWasmOpcodeWasmOpcodeSimd128,
                TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
            >>()
            .m() = DomainBase::new_move(other.cast());
        self.inner.construct_move(other.inner.p());
    }

    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) {
        *self
            .p()
            .cast::<DomainBase<
                Self,
                TupleWasmOpcodeWasmOpcodeSimd128,
                TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
            >>()
            .m() = DomainBase::new_copy(other.cast());
        self.inner.construct_copy(other.inner.p());
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.inner.destroy_wasm_opcode();
        <DomainBase<
            Self,
            TupleWasmOpcodeWasmOpcodeSimd128,
            TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
        >>::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        p1: in_place_t,
        inner: Ptr<ElementOfImplWasmOpcode>,
        inner_2: Ptr<ElementOfImplWasmOpcode>,
        inner_3: Ptr<ElementOfImplWasmOpcode>,
        inner_4: Ptr<ElementOfImplWasmOpcode>,
        inner_5: Ptr<AggregateOfImplSimd128>,
        inner_6: Ptr<OneOfImplI32>,
        inner_7: Ptr<InRangeImpl<u8>>,
        inner_8: Ptr<InRangeImpl<i32>>,
        inner_9: Ptr<ArbitraryImplBool>,
    ) {
        *self
            .p()
            .cast::<DomainBase<
                Self,
                TupleWasmOpcodeWasmOpcodeSimd128,
                TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
            >>()
            .m() = DomainBase::new();
        self.inner
            .construct_with_9_values(inner, inner_2, inner_3, inner_4, inner_5, inner_6, inner_7, inner_8, inner_9);
    }

    #[inline]
    pub unsafe fn init(
        &self,
        ret: Ptr<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny>,
        mut prng: BitGenRef,
    ) {
        {
            rt::object!(OptionalElementOfImplCorpusTypeTupleElementOfImplCorpusType, mut seed = self.maybe_get_random_seed_bit_gen_ref_4(prng));
            if seed.to_bool_2() {
                *ret.m() = TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny::new_copy(seed.deref_mut_2());
                return;
            }
        }
        apply_wasm_opcode_element_of_impl_2(
            ret,
            Ptr::to(&mut AggregateOfImplInitClosureWasmOpcodeElementOfImpl { prng: prng.p() }),
            self.inner.p(),
        );
    }

    #[inline]
    pub unsafe fn init_with_traversal_ctx(
        &self,
        ret: Ptr<StatusOr<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny>>,
        mut prng: BitGenRef,
        ctx: Ptr<InitTraversalContext<Self>>,
    ) {
        fuzztest_return_if_not_ok!(ctx, ret);
        {
            rt::object!(OptionalElementOfImplCorpusTypeTupleElementOfImplCorpusType, mut seed = self.maybe_get_random_seed_bit_gen_ref_4(prng));
            if seed.to_bool_2() {
                ret.construct_from_value_2(seed.deref_move_2());
                return;
            }
        }
        apply_index_9_2(
            ret,
            AggregateOfImplInitWithTraversalCtxClosure::<Self> { this_: self.p(), prng: prng.p(), ctx },
        );
    }

    #[inline]
    pub unsafe fn mutate(
        &self,
        val: Ptr<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny>,
        mut prng: BitGenRef,
        metadata: Ptr<MutationMetadata>,
        mut only_shrink: bool,
    ) {
        let size = rt::room!(integral_constant<i32>);
        let mut bound = bind_aggregate_value_22(val, size);
        // Filter the tuple to only the mutable fields.
        // The const ones can't be mutated.
        // Eg in `std::pair<const int, int>` for maps.
        let offset = uniform_bit_gen_ref(prng.p(), 0, ACTUAL_SIZE_WASM_OPCODE as i32);
        switch::<9, _>(
            offset as usize,
            AggregateOfImplMutateClosure::<Self, TupleElementOfImplCorpusTypeElementOfImplCorpusType> {
                this_: self.p(),
                bound: bound.p(),
                prng: prng.p(),
                metadata,
                only_shrink: only_shrink.p(),
            },
        );
    }

    #[inline]
    pub unsafe fn update_memory_dictionary(
        &self,
        val: Ptr<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny>,
        mut cmp_tables: Ptr<TablesOfRecentCompares>,
    ) {
        // Copy codes from Mutate that does the mutable domain filtering things.
        let size = rt::room!(integral_constant<i32>);
        let mut bound = bind_aggregate_value_22(val, size);
        // Apply UpdateMemoryDictionary to every mutable domain.
        apply_index_9(UpdateMemoryDictionaryClosure::<Self, TupleElementOfImplCorpusTypeElementOfImplCorpusType> {
            this_: self.p(),
            bound: bound.p(),
            cmp_tables: cmp_tables.p(),
        });
    }

    #[inline]
    pub unsafe fn get_printer(&self) -> AggregatePrinter<Self, TupleWasmOpcodeElementOfImplWasmOpcodeElementOfImpl> {
        AggregatePrinter::<Self, TupleWasmOpcodeElementOfImplWasmOpcodeElementOfImpl> {
            domain: self.p(),
            inner: self.inner.p(),
            type_name: get_type_name_if_user_defined_wasm_opcode_6(),
        }
    }

    #[inline]
    pub unsafe fn get_value(
        &self,
        value: Ptr<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny>,
    ) -> TupleWasmOpcodeWasmOpcodeSimd128 {
        apply_index_9_3(AggregateOfImplGetValueClosure::<
            Self,
            TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
        > {
            this_: self.p(),
            value,
        })
    }

    #[inline]
    pub unsafe fn from_value(
        &self,
        ret: Ptr<OptionalElementOfImplCorpusTypeTupleElementOfImplCorpusType>,
        value: Ptr<TupleWasmOpcodeWasmOpcodeSimd128>,
    ) {
        apply_index_9_2(
            ret,
            AggregateOfImplFromValueClosure::<TupleWasmOpcodeWasmOpcodeSimd128, Self> { value, this_: self.p() },
        );
    }

    #[inline]
    pub unsafe fn parse_corpus(
        &self,
        ret: Ptr<OptionalElementOfImplCorpusTypeTupleElementOfImplCorpusType>,
        obj: Ptr<IRObject>,
    ) {
        parse_with_domain_tuple::<_, _, 9, _, _, _>(ret, self.inner.p(), obj, 0);
    }

    #[inline]
    pub unsafe fn serialize_corpus(
        &self,
        ret: Ptr<IRObject>,
        v: Ptr<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny>,
    ) {
        serialize_with_domain_tuple::<_, _, 9>(ret, self.inner.p(), v);
    }

    #[inline]
    pub unsafe fn validate_corpus_value(
        &self,
        ret: Ptr<Status>,
        corpus_value: Ptr<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny>,
    ) {
        ok_status(ret);
        let _result = rt::guard(ret);
        apply_index_9(AggregateOfImplValidateCorpusValueClosure::<
            Self,
            TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
        > {
            result: ret,
            this_: self.p(),
            corpus_value,
        });
        core::mem::forget(_result);
    }
}

impl AggregateOfImplDriverActionKind {
    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        *self.p().cast::<DomainBase<Self, DriverActionSpec, TupleElementOfImplCorpusTypeU8>>().m() =
            DomainBase::new_move(other.cast());
        self.inner.construct_move(other.inner.p());
    }

    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) {
        *self.p().cast::<DomainBase<Self, DriverActionSpec, TupleElementOfImplCorpusTypeU8>>().m() =
            DomainBase::new_copy_domain_base_2(other.cast());
        self.inner.construct_copy(other.inner.p());
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.inner.destroy();
        <DomainBase<Self, DriverActionSpec, TupleElementOfImplCorpusTypeU8>>::destroy_2(self);
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        p1: in_place_t,
        inner: Ptr<ElementOfImpl<DriverActionKind>>,
        inner_2: Ptr<ArbitraryImpl<u8>>,
    ) {
        *self.p().cast::<DomainBase<Self, DriverActionSpec, TupleElementOfImplCorpusTypeU8>>().m() = DomainBase::new();
        self.inner.construct(inner, inner_2);
    }

    #[inline]
    pub unsafe fn update_memory_dictionary_driver_action_spec(
        &self,
        val: Ptr<TupleElementOfImplCorpusTypeU8>,
        mut cmp_tables: Ptr<TablesOfRecentCompares>,
    ) {
        // Copy codes from Mutate that does the mutable domain filtering things.
        let size = rt::room!(integral_constant<i32>);
        let mut bound = bind_aggregate_value_11(val, size);
        // Apply UpdateMemoryDictionary to every mutable domain.
        apply_index_update_memory_dictionary_closure_2_5(UpdateMemoryDictionaryClosure::<
            Self,
            tuple_2<Ptr<usize>, Ptr<u8>>,
        > {
            this_: self.p(),
            bound: bound.p(),
            cmp_tables: cmp_tables.p(),
        });
    }

    #[inline]
    pub unsafe fn get_printer(&self) -> AggregatePrinterDriverActionSpec {
        AggregatePrinterDriverActionSpec {
            domain: self.p(),
            inner: self.inner.p(),
            type_name: get_type_name_if_user_defined_driver_action_spec(),
        }
    }

    #[inline]
    pub unsafe fn validate_corpus_value(&self, ret: Ptr<Status>, corpus_value: Ptr<TupleElementOfImplCorpusTypeU8>) {
        ok_status(ret);
        let _result = rt::guard(ret);
        apply_index_validate_corpus_value_closure_2_6(AggregateOfImplValidateCorpusValueClosure::<
            Self,
            TupleElementOfImplCorpusTypeU8,
        > {
            result: ret,
            this_: self.p(),
            corpus_value,
        });
        core::mem::forget(_result);
    }
}

impl AggregateOfImplU8 {
    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        *self.p().cast::<DomainBase<Self, EdgeSpec, TupleU8ElementOfImplCorpusType>>().m() =
            DomainBase::new_move(other.cast());
        self.inner.construct_move(other.inner.p());
    }

    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) {
        *self.p().cast::<DomainBase<Self, EdgeSpec, TupleU8ElementOfImplCorpusType>>().m() =
            DomainBase::new_copy_domain_base_2(other.cast());
        self.inner.construct_copy(other.inner.p());
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.inner.destroy();
        <DomainBase<Self, EdgeSpec, TupleU8ElementOfImplCorpusType>>::destroy_2(self);
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        p1: in_place_t,
        inner: Ptr<ArbitraryImpl<u8>>,
        inner_2: Ptr<ElementOfImpl<EdgeKind>>,
    ) {
        *self.p().cast::<DomainBase<Self, EdgeSpec, TupleU8ElementOfImplCorpusType>>().m() = DomainBase::new();
        self.inner.construct(inner, inner_2);
    }

    #[inline]
    pub unsafe fn update_memory_dictionary_edge_spec(
        &self,
        val: Ptr<TupleU8ElementOfImplCorpusType>,
        mut cmp_tables: Ptr<TablesOfRecentCompares>,
    ) {
        // Copy codes from Mutate that does the mutable domain filtering things.
        let size = rt::room!(integral_constant<i32>);
        let mut bound = bind_aggregate_value_15(val, size);
        // Apply UpdateMemoryDictionary to every mutable domain.
        apply_index_update_memory_dictionary_closure_2_3(UpdateMemoryDictionaryClosure::<
            Self,
            tuple_2<Ptr<u8>, Ptr<usize>>,
        > {
            this_: self.p(),
            bound: bound.p(),
            cmp_tables: cmp_tables.p(),
        });
    }

    #[inline]
    pub unsafe fn get_printer(&self) -> AggregatePrinter<Self, TupleU8ArbitraryImpl> {
        AggregatePrinter::<Self, TupleU8ArbitraryImpl> {
            domain: self.p(),
            inner: self.inner.p(),
            type_name: get_type_name_if_user_defined_edge_spec(),
        }
    }

    #[inline]
    pub unsafe fn validate_corpus_value(&self, ret: Ptr<Status>, corpus_value: Ptr<TupleU8ElementOfImplCorpusType>) {
        ok_status(ret);
        let _result = rt::guard(ret);
        apply_index_validate_corpus_value_closure_2_3(AggregateOfImplValidateCorpusValueClosure::<
            Self,
            TupleU8ElementOfImplCorpusType,
        > {
            result: ret,
            this_: self.p(),
            corpus_value,
        });
        core::mem::forget(_result);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregateOfImplU8InRangeImplSourceModuleSpec {
    pub base: DomainBase<AggregateOfImplU8InRangeImplSourceModuleSpec, SourceModuleSpec, TupleU8ListU8>,
    pub inner: TupleEdgeSpecSequenceContainerOfImpl,
}

rt::derives!(AggregateOfImplU8InRangeImplSourceModuleSpec, base: DomainBase<AggregateOfImplU8InRangeImplSourceModuleSpec, SourceModuleSpec, TupleU8ListU8>);

impl AggregateOfImplU8InRangeImplSourceModuleSpec {
    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) {
        *self.p().cast::<DomainBase<Self, SourceModuleSpec, TupleU8ListU8>>().m() = DomainBase::new_copy(other.cast());
        self.inner.construct_copy(other.inner.p());
    }

    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        *self.p().cast::<DomainBase<Self, SourceModuleSpec, TupleU8ListU8>>().m() = DomainBase::new_move(other.cast());
        self.inner.construct_move(other.inner.p());
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.inner.destroy_edge_spec();
        <DomainBase<Self, SourceModuleSpec, TupleU8ListU8>>::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        p1: in_place_t,
        inner: Ptr<SequenceContainerOfImplEdgeSpec>,
        inner_2: Ptr<ElementOfImpl<DefaultExportKind>>,
        inner_3: Ptr<InRangeImpl<u8>>,
        inner_4: Ptr<AggregateOfImplU8ArbitraryImpl>,
        inner_5: Ptr<SequenceContainerOfImplStmtSpec>,
    ) {
        *self.p().cast::<DomainBase<Self, SourceModuleSpec, TupleU8ListU8>>().m() = DomainBase::new();
        self.inner.construct(inner, inner_2, inner_3, inner_4, inner_5);
    }

    #[inline]
    pub unsafe fn init(&self, ret: Ptr<TupleU8ListU8>, mut prng: BitGenRef) {
        {
            rt::object!(OptionalU8TupleList_2, mut seed = self.maybe_get_random_seed(prng));
            if seed.to_bool_2() {
                ret.construct_copy(seed.deref_mut_2());
                return;
            }
        }
        apply_edge_spec(ret, Ptr::to(&mut AggregateOfImplInitClosureThenExportSpec { prng: prng.p() }), self.inner.p());
    }

    #[inline]
    pub unsafe fn init_with_traversal_ctx(
        &self,
        ret: Ptr<StatusOr<TupleU8ListU8>>,
        mut prng: BitGenRef,
        ctx: Ptr<InitTraversalContext<Self>>,
    ) {
        fuzztest_return_if_not_ok!(ctx, ret);
        {
            rt::object!(OptionalU8TupleList_2, mut seed = self.maybe_get_random_seed(prng));
            if seed.to_bool_2() {
                ret.construct_from_value_2(seed.deref_move_2());
                return;
            }
        }
        apply_index_5_2(
            ret,
            AggregateOfImplInitWithTraversalCtxClosure::<Self> { this_: self.p(), prng: prng.p(), ctx },
        );
    }

    #[inline]
    pub unsafe fn mutate(
        &self,
        val: Ptr<TupleU8ListU8>,
        mut prng: BitGenRef,
        metadata: Ptr<MutationMetadata>,
        mut only_shrink: bool,
    ) {
        let size = rt::room!(integral_constant<i32>);
        let mut bound = bind_aggregate_value_21(val, size);
        // Filter the tuple to only the mutable fields.
        // The const ones can't be mutated.
        // Eg in `std::pair<const int, int>` for maps.
        let offset = uniform_bit_gen_ref(prng.p(), 0, ACTUAL_SIZE_THEN_EXPORT_SPEC as i32);
        switch::<5, _>(
            offset as usize,
            AggregateOfImplMutateClosure::<Self, TupleU8List> {
                this_: self.p(),
                bound: bound.p(),
                prng: prng.p(),
                metadata,
                only_shrink: only_shrink.p(),
            },
        );
    }

    #[inline]
    pub unsafe fn update_memory_dictionary(
        &self,
        val: Ptr<TupleU8ListU8>,
        mut cmp_tables: Ptr<TablesOfRecentCompares>,
    ) {
        // Copy codes from Mutate that does the mutable domain filtering things.
        let size = rt::room!(integral_constant<i32>);
        let mut bound = bind_aggregate_value_21(val, size);
        // Apply UpdateMemoryDictionary to every mutable domain.
        apply_index_5(UpdateMemoryDictionaryClosure::<Self, TupleU8List> {
            this_: self.p(),
            bound: bound.p(),
            cmp_tables: cmp_tables.p(),
        });
    }

    #[inline]
    pub unsafe fn get_printer(&self) -> AggregatePrinter<Self, TupleEdgeSpecSequenceContainerOfImpl> {
        AggregatePrinter::<Self, TupleEdgeSpecSequenceContainerOfImpl> {
            domain: self.p(),
            inner: self.inner.p(),
            type_name: get_type_name_if_user_defined_source_module_spec(),
        }
    }

    #[inline]
    pub unsafe fn get_value(&self, ret: Ptr<SourceModuleSpec>, value: Ptr<TupleU8ListU8>) {
        apply_index_5_2(ret, AggregateOfImplGetValueClosure::<Self, TupleU8ListU8> { this_: self.p(), value });
    }

    #[inline]
    pub unsafe fn from_value(&self, ret: Ptr<OptionalU8TupleList_2>, value: Ptr<SourceModuleSpec>) {
        apply_index_5_2(ret, AggregateOfImplFromValueClosure::<SourceModuleSpec, Self> { value, this_: self.p() });
    }

    #[inline]
    pub unsafe fn parse_corpus(&self, ret: Ptr<OptionalU8TupleList_2>, obj: Ptr<IRObject>) {
        parse_with_domain_tuple::<_, _, 5, _, _, _>(ret, self.inner.p(), obj, 0);
    }

    #[inline]
    pub unsafe fn serialize_corpus(&self, ret: Ptr<IRObject>, v: Ptr<TupleU8ListU8>) {
        serialize_with_domain_tuple::<_, _, 5>(ret, self.inner.p(), v);
    }

    #[inline]
    pub unsafe fn validate_corpus_value(&self, ret: Ptr<Status>, corpus_value: Ptr<TupleU8ListU8>) {
        ok_status(ret);
        let _result = rt::guard(ret);
        apply_index_5(AggregateOfImplValidateCorpusValueClosure::<Self, TupleU8ListU8> {
            result: ret,
            this_: self.p(),
            corpus_value,
        });
        core::mem::forget(_result);
    }
}

impl AggregateOfImplU8ArbitraryImpl {
    #[inline]
    pub unsafe fn destroy_then_export_spec(&self) {
        self.inner.destroy();
        DomainBaseThenExportSpec::destroy_2(self);
    }

    #[inline]
    pub unsafe fn init_then_export_spec(
        &self,
        mut prng: BitGenRef,
    ) -> tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8> {
        let seed = DomainBaseThenExportSpec::maybe_get_random_seed_bit_gen_ref(self, prng);
        if seed.to_bool() {
            return *seed.deref_mut_2();
        }
        apply_init_closure::<_, _, _, _, _, _, _, 160>(
            Ptr::to(&mut AggregateOfImplInitClosureThenSettleKind { prng: prng.p(), _of: PhantomData }),
            self.inner.p(),
        )
    }

    #[inline]
    pub unsafe fn init_with_traversal_ctx_then_export_spec(
        &self,
        ret: Ptr<StatusOr<tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>>>,
        mut prng: BitGenRef,
        ctx: Ptr<InitTraversalContext<Self>>,
    ) {
        fuzztest_return_if_not_ok!(ctx, ret);
        let seed = DomainBaseThenExportSpec::maybe_get_random_seed_bit_gen_ref(self, prng);
        if seed.to_bool() {
            ret.construct_from_value_4(seed.deref_move());
            return;
        }
        apply_index_3_2(
            ret,
            AggregateOfImplInitWithTraversalCtxClosure::<Self> { this_: self.p(), prng: prng.p(), ctx },
        );
    }

    #[inline]
    pub unsafe fn get_printer(&self) -> AggregatePrinter<Self, TupleThenSettleKind> {
        AggregatePrinter::<Self, TupleThenSettleKind> {
            domain: self.p(),
            inner: self.inner.p(),
            type_name: get_type_name_if_user_defined_then_export_spec(),
        }
    }

    #[inline]
    pub unsafe fn from_value_then_export_spec(
        &self,
        value: Ptr<ThenExportSpec>,
    ) -> OptionalElementOfImplCorpusTypeTupleElementOfImplCorpusType_2 {
        apply_index_3_3(AggregateOfImplFromValueClosure::<ThenExportSpec, Self> { value, this_: self.p() })
    }

    #[inline]
    pub unsafe fn parse_corpus_then_export_spec(
        &self,
        obj: Ptr<IRObject>,
    ) -> OptionalElementOfImplCorpusTypeTupleElementOfImplCorpusType_2 {
        parse_with_domain_tuple_2::<_, _, 3>(self.inner.p(), obj, 0)
    }
}

impl AggregateOfImplYes {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.inner.destroy();
        <DomainBase<Self, ArrayType, TupleElementOfImplCorpusTypeTuple>>::destroy_2(self);
    }

    #[inline]
    pub unsafe fn init_with_traversal_ctx_yes(
        &self,
        ret: Ptr<StatusOr<TupleElementOfImplCorpusTypeTuple>>,
        mut prng: BitGenRef,
        ctx: Ptr<InitTraversalContext<Self>>,
    ) {
        fuzztest_return_if_not_ok!(ctx, ret);
        let seed = <DomainBase<Self, ArrayType, TupleElementOfImplCorpusTypeTuple>>::maybe_get_random_seed_bit_gen_ref(
            self, prng,
        );
        if seed.to_bool_3() {
            ret.construct_from_value_4(seed.deref_move_3());
            return;
        }
        apply_index_1_2::<_, _, (), (), ()>(
            ret,
            AggregateOfImplInitWithTraversalCtxClosure::<Self> { this_: self.p(), prng: prng.p(), ctx },
        );
    }

    #[inline]
    pub unsafe fn update_memory_dictionary_array_type(
        &self,
        val: Ptr<TupleElementOfImplCorpusTypeTuple>,
        mut cmp_tables: Ptr<TablesOfRecentCompares>,
    ) {
        // Copy codes from Mutate that does the mutable domain filtering things.
        let size = rt::room!(integral_constant<i32>);
        let mut bound = bind_aggregate_value_5(val, size);
        // Apply UpdateMemoryDictionary to every mutable domain.
        apply_index_update_memory_dictionary_closure_1_3(UpdateMemoryDictionaryClosure::<
            Self,
            tuple_1<Ptr<TupleElementOfImplCorpusTypeVariantVariant>>,
        > {
            this_: self.p(),
            bound: bound.p(),
            cmp_tables: cmp_tables.p(),
        });
    }

    #[inline]
    pub unsafe fn get_printer(
        &self,
    ) -> AggregatePrinter<Self, TupleAggregateOfImpl<AggregateOfImplConstructorOfClosure>> {
        AggregatePrinter::<Self, TupleAggregateOfImpl<AggregateOfImplConstructorOfClosure>> {
            domain: self.p(),
            inner: self.inner.p(),
            type_name: get_type_name_if_user_defined_array_type(),
        }
    }

    #[inline]
    pub unsafe fn validate_corpus_value(&self, ret: Ptr<Status>, corpus_value: Ptr<TupleElementOfImplCorpusTypeTuple>) {
        ok_status(ret);
        let _result = rt::guard(ret);
        apply_index_validate_corpus_value_closure_1_6(AggregateOfImplValidateCorpusValueClosure::<
            Self,
            TupleElementOfImplCorpusTypeTuple,
        > {
            result: ret,
            this_: self.p(),
            corpus_value,
        });
        core::mem::forget(_result);
    }
}

impl AggregateOfImplConstructorOfClosure {
    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        *self.p().cast::<DomainBase<Self, FieldType, TupleElementOfImplCorpusTypeVariantVariant>>().m() =
            DomainBase::new_move(other.cast());
        self.inner.construct_move(other.inner.p());
    }

    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) {
        *self.p().cast::<DomainBase<Self, FieldType, TupleElementOfImplCorpusTypeVariantVariant>>().m() =
            DomainBase::new_copy(other.cast());
        self.inner.construct_copy(other.inner.p());
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.inner.destroy();
        <DomainBase<Self, FieldType, TupleElementOfImplCorpusTypeVariantVariant>>::destroy_2(self);
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        p1: in_place_t,
        inner: Ptr<OneOfImplConstructorOfClosure>,
        inner_2: Ptr<ArbitraryImplBool>,
    ) {
        *self.p().cast::<DomainBase<Self, FieldType, TupleElementOfImplCorpusTypeVariantVariant>>().m() =
            DomainBase::new();
        self.inner.construct(inner, inner_2);
    }

    #[inline]
    pub unsafe fn init_with_traversal_ctx_field_type(
        &self,
        ret: Ptr<StatusOr<TupleElementOfImplCorpusTypeVariantVariant>>,
        mut prng: BitGenRef,
        ctx: Ptr<InitTraversalContext<Self>>,
    ) {
        fuzztest_return_if_not_ok!(ctx, ret);
        let seed = <DomainBase<Self, FieldType, TupleElementOfImplCorpusTypeVariantVariant>>::maybe_get_random_seed_bit_gen_ref(self, prng);
        if seed.to_bool_3() {
            ret.construct_from_value_4(seed.deref_move_3());
            return;
        }
        apply_index_2::<
            AggregateOfImplInitWithTraversalCtxClosure<Self>,
            StatusOr<TupleElementOfImplCorpusTypeVariantVariant>,
            (),
            (),
            (),
        >(ret, AggregateOfImplInitWithTraversalCtxClosure::<Self> { this_: self.p(), prng: prng.p(), ctx });
    }

    #[inline]
    pub unsafe fn get_printer(&self) -> AggregatePrinter<Self, TupleConstructorOfClosureOneOfImpl> {
        AggregatePrinter::<Self, TupleConstructorOfClosureOneOfImpl> {
            domain: self.p(),
            inner: self.inner.p(),
            type_name: get_type_name_if_user_defined_field_type(),
        }
    }

    #[inline]
    pub unsafe fn validate_corpus_value(
        &self,
        ret: Ptr<Status>,
        corpus_value: Ptr<TupleElementOfImplCorpusTypeVariantVariant>,
    ) {
        ok_status(ret);
        let _result = rt::guard(ret);
        apply_index_validate_corpus_value_closure_2_10(AggregateOfImplValidateCorpusValueClosure::<
            Self,
            TupleElementOfImplCorpusTypeVariantVariant,
        > {
            result: ret,
            this_: self.p(),
            corpus_value,
        });
        core::mem::forget(_result);
    }
}

impl AggregateOfImpl_2 {
    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        *self.p().cast::<DomainBase<Self, NumType, tuple_1_3>>().m() = DomainBase::new_move(other.cast());
        self.m().inner = TupleValueTypeElementOfImpl::new_move(other.inner.p());
    }

    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) {
        *self.p().cast::<DomainBase<Self, NumType, tuple_1_3>>().m() = DomainBase::new_copy_domain_base_2(other.cast());
        self.m().inner = TupleValueTypeElementOfImpl::new_copy(other.inner.p());
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.inner.destroy();
        <DomainBase<Self, NumType, tuple_1_3>>::destroy_2(self);
    }

    #[inline]
    pub unsafe fn construct(&self, p1: in_place_t, inner: Ptr<ElementOfImpl<ValueType>>) {
        *self.p().cast::<DomainBase<Self, NumType, tuple_1_3>>().m() = DomainBase::new();
        self.m().inner = TupleValueTypeElementOfImpl::new(inner);
    }

    #[inline]
    pub unsafe fn get_printer(&self) -> AggregatePrinter<Self, TupleValueTypeElementOfImpl> {
        AggregatePrinter::<Self, TupleValueTypeElementOfImpl> {
            domain: self.p(),
            inner: self.inner.p(),
            type_name: get_type_name_if_user_defined_num_type(),
        }
    }

    #[inline]
    pub unsafe fn validate_corpus_value(&self, ret: Ptr<Status>, corpus_value: Ptr<tuple_1_3>) {
        ok_status(ret);
        let _result = rt::guard(ret);
        apply_index_validate_corpus_value_closure_1_3(AggregateOfImplValidateCorpusValueClosure::<Self, tuple_1_3> {
            result: ret,
            this_: self.p(),
            corpus_value,
        });
        core::mem::forget(_result);
    }
}

impl AggregateOfImplSubType {
    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) {
        *self.p().cast::<DomainBase<Self, RecursionGroup, TupleVariant>>().m() = DomainBase::new_copy(other.cast());
        self.inner.construct_copy(other.inner.p());
    }

    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        *self.p().cast::<DomainBase<Self, RecursionGroup, TupleVariant>>().m() = DomainBase::new_move(other.cast());
        self.inner.construct_move(other.inner.p());
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.inner.destroy();
        <DomainBase<Self, RecursionGroup, TupleVariant>>::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        p1: in_place_t,
        inner: Ptr<SequenceContainerOfImplConstructorOfClosureSubType>,
        inner_2: Ptr<ElementOfImpl<bool, VectorBool>>,
    ) {
        *self.p().cast::<DomainBase<Self, RecursionGroup, TupleVariant>>().m() = DomainBase::new();
        self.inner.construct(inner, inner_2);
    }

    #[inline]
    pub unsafe fn init_recursion_group(&self, ret: Ptr<TupleVariant>, mut prng: BitGenRef) {
        {
            rt::object!(OptionalTupleList, mut seed => <DomainBase<Self, RecursionGroup, TupleVariant>>::maybe_get_random_seed(self, seed.p(), prng));
            if seed.to_bool() {
                ret.construct_copy(seed.deref_mut());
                return;
            }
        }
        apply_move_4::<_, _, _, SequenceContainerOfImplConstructorOfClosureSubType, ElementOfImpl<bool, VectorBool>>(
            ret,
            Ptr::to(&mut AggregateOfImplInitClosureConstructorOfClosure { prng: prng.p(), _of: PhantomData }),
            self.inner.p(),
        );
    }

    #[inline]
    pub unsafe fn get_printer(&self) -> AggregatePrinter<Self, TupleSubTypeSequenceContainerOfImpl> {
        AggregatePrinter::<Self, TupleSubTypeSequenceContainerOfImpl> {
            domain: self.p(),
            inner: self.inner.p(),
            type_name: get_type_name_if_user_defined_recursion_group(),
        }
    }

    #[inline]
    pub unsafe fn validate_corpus_value(&self, ret: Ptr<Status>, corpus_value: Ptr<TupleVariant>) {
        ok_status(ret);
        let _result = rt::guard(ret);
        apply_index_validate_corpus_value_closure_2_11(
            AggregateOfImplValidateCorpusValueClosure::<Self, TupleVariant> {
                result: ret,
                this_: self.p(),
                corpus_value,
            },
        );
        core::mem::forget(_result);
    }
}

impl AggregateOfImplOpKind {
    #[inline]
    pub unsafe fn init_stmt_spec(
        &self,
        mut prng: BitGenRef,
    ) -> tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType, u8> {
        let seed = DomainBaseStmtSpecAggregateOfImpl::maybe_get_random_seed_bit_gen_ref(self, prng);
        if seed.to_bool() {
            return *seed.deref_mut_2();
        }
        apply_6::<
            AggregateOfImplInitClosureU8ArbitraryImpl,
            Ptr<TupleWrapperKind>,
            Ptr<AggregateOfImplInitClosureU8ArbitraryImpl>,
            _,
            _,
            160,
            240,
        >(
            Ptr::to(&mut AggregateOfImplInitClosureU8ArbitraryImpl { prng: prng.p(), _of: PhantomData }), self.inner.p()
        )
    }

    #[inline]
    pub unsafe fn init_with_traversal_ctx_stmt_spec(
        &self,
        ret: Ptr<StatusOrElementOfImplCorpusTypeTupleElementOfImplCorpusType>,
        mut prng: BitGenRef,
        ctx: Ptr<InitTraversalContext<Self>>,
    ) {
        fuzztest_return_if_not_ok!(ctx, ret);
        let seed = DomainBaseStmtSpecAggregateOfImpl::maybe_get_random_seed_bit_gen_ref(self, prng);
        if seed.to_bool() {
            ret.construct_from_value_4(seed.deref_move());
            return;
        }
        apply_index_4_2(
            ret,
            AggregateOfImplInitWithTraversalCtxClosure::<Self> { this_: self.p(), prng: prng.p(), ctx },
        );
    }

    #[inline]
    pub unsafe fn get_printer(&self) -> AggregatePrinter<Self, TupleWrapperKind> {
        AggregatePrinter::<Self, TupleWrapperKind> {
            domain: self.p(),
            inner: self.inner.p(),
            type_name: get_type_name_if_user_defined_stmt_spec(),
        }
    }

    #[inline]
    pub unsafe fn from_value_stmt_spec(
        &self,
        value: Ptr<StmtSpec>,
    ) -> OptionalElementOfImplCorpusTypeTupleU8ElementOfImplCorpusType {
        apply_index_4_3(AggregateOfImplFromValueClosure::<StmtSpec, Self> { value, this_: self.p() })
    }

    #[inline]
    pub unsafe fn parse_corpus_stmt_spec(
        &self,
        obj: Ptr<IRObject>,
    ) -> OptionalElementOfImplCorpusTypeTupleU8ElementOfImplCorpusType {
        parse_with_domain_tuple_2::<_, _, 4>(self.inner.p(), obj, 0)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregateOfImplInitClosureSimd128Array {
    pub prng: Ptr<BitGenRef>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregateOfImplInitClosureWasmOpcodeElementOfImpl {
    pub prng: Ptr<BitGenRef>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregateOfImplInitClosureU8InRangeImpl {
    pub prng: Ptr<BitGenRef>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregateOfImplInitClosureThenExportSpec {
    pub prng: Ptr<BitGenRef>,
}

impl AggregateOfImplInitClosureI32ArbitraryImpl {
    #[inline]
    pub unsafe fn call(
        &self,
        inner: Ptr<ArbitraryImpl<i32>>,
        inner_2: Ptr<ArbitraryImpl<i32>>,
        inner_3: Ptr<ArbitraryImpl<i32>>,
        inner_4: Ptr<ArbitraryImpl<i32>>,
    ) -> array<i32, 4> {
        array::<i32, 4> {
            __elems: [
                inner.init(*self.prng),
                inner_2.init(*self.prng),
                inner_3.init(*self.prng),
                inner_4.init(*self.prng),
            ],
        }
    }
}

impl AggregateOfImplInitClosureU8InRangeImpl {
    #[inline]
    pub unsafe fn call(
        &self,
        inner: Ptr<InRangeImpl<u8>>,
        inner_2: Ptr<InRangeImpl<u8>>,
        inner_3: Ptr<InRangeImpl<u8>>,
        inner_4: Ptr<InRangeImpl<u8>>,
        inner_5: Ptr<InRangeImpl<u8>>,
        inner_6: Ptr<InRangeImpl<u8>>,
        inner_7: Ptr<InRangeImpl<u8>>,
        inner_8: Ptr<InRangeImpl<u8>>,
        inner_9: Ptr<InRangeImpl<u8>>,
        inner_10: Ptr<InRangeImpl<u8>>,
        inner_11: Ptr<InRangeImpl<u8>>,
        inner_12: Ptr<InRangeImpl<u8>>,
        inner_13: Ptr<InRangeImpl<u8>>,
        inner_14: Ptr<InRangeImpl<u8>>,
        inner_15: Ptr<InRangeImpl<u8>>,
        inner_16: Ptr<InRangeImpl<u8>>,
    ) -> array<u8, 16> {
        array::<u8, 16> {
            __elems: [
                inner.init(*self.prng),
                inner_2.init(*self.prng),
                inner_3.init(*self.prng),
                inner_4.init(*self.prng),
                inner_5.init(*self.prng),
                inner_6.init(*self.prng),
                inner_7.init(*self.prng),
                inner_8.init(*self.prng),
                inner_9.init(*self.prng),
                inner_10.init(*self.prng),
                inner_11.init(*self.prng),
                inner_12.init(*self.prng),
                inner_13.init(*self.prng),
                inner_14.init(*self.prng),
                inner_15.init(*self.prng),
                inner_16.init(*self.prng),
            ],
        }
    }
}

impl AggregateOfImplInitClosure2 {
    #[inline]
    pub unsafe fn call(
        &self,
        ret: Ptr<TupleCopyableAnyCopyableAny>,
        inner: Ptr<Domain<Simd128>>,
        inner_2: Ptr<Domain<Simd128>>,
    ) {
        *ret.m() = {
            rt::object!(CopyableAny, t = inner.init_2::<ReversibleMapImplArbitrarySimdClosure>(*self.prng));
            rt::object!(CopyableAny, t_2 = inner_2.init_2::<ReversibleMapImplArbitrarySimdClosure>(*self.prng));
            TupleCopyableAnyCopyableAny::new(t, t_2)
        };
    }
}

impl AggregateOfImplInitClosureSimd128 {
    #[inline]
    pub unsafe fn call(
        &self,
        ret: Ptr<tuple<CopyableAny, CopyableAny, CopyableAny>>,
        inner: Ptr<Domain<Simd128>>,
        inner_2: Ptr<Domain<Simd128>>,
        inner_3: Ptr<Domain<Simd128>>,
    ) {
        *ret.m() = {
            rt::object!(CopyableAny, t = inner.init_2::<ReversibleMapImplArbitrarySimdClosure>(*self.prng));
            rt::object!(CopyableAny, t_2 = inner_2.init_2::<ReversibleMapImplArbitrarySimdClosure>(*self.prng));
            rt::object!(CopyableAny, t_3 = inner_3.init_2::<ReversibleMapImplArbitrarySimdClosure>(*self.prng));
            tuple::with_3_values_0_move(t, t_2, t_3)
        };
    }
}

impl AggregateOfImplInitClosureSimd128Domain {
    #[inline]
    pub unsafe fn call(
        &self,
        ret: Ptr<tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>>,
        inner: Ptr<Domain<Simd128>>,
        inner_2: Ptr<Domain<Simd128>>,
        inner_3: Ptr<Domain<Simd128>>,
        inner_4: Ptr<Domain<Simd128>>,
    ) {
        *ret.m() = {
            rt::object!(CopyableAny, t = inner.init_2::<ReversibleMapImplArbitrarySimdClosure>(*self.prng));
            rt::object!(CopyableAny, t_2 = inner_2.init_2::<ReversibleMapImplArbitrarySimdClosure>(*self.prng));
            rt::object!(CopyableAny, t_3 = inner_3.init_2::<ReversibleMapImplArbitrarySimdClosure>(*self.prng));
            rt::object!(CopyableAny, t_4 = inner_4.init_2::<ReversibleMapImplArbitrarySimdClosure>(*self.prng));
            tuple_4::<CopyableAny, CopyableAny, CopyableAny, CopyableAny>::with_4_values_0_copyable_any(
                t, t_2, t_3, t_4,
            )
        };
    }
}

impl AggregateOfImplInitClosureValue {
    #[inline]
    pub unsafe fn call(
        &self,
        ret: Ptr<TupleStringBasicStringCopyableAny>,
        inner: Ptr<ArbitraryImplString>,
        inner_2: Ptr<Domain<Value>>,
    ) {
        *ret.m() = {
            rt::object!(string, t => SequenceContainerOfImplBaseI8CharTraits::init(&*inner, t, *self.prng));
            rt::object!(CopyableAny, t_2 = inner_2.init(*self.prng));
            TupleStringBasicStringCopyableAny::new(t, t_2)
        };
    }
}

impl AggregateOfImplInitClosureBoolI32 {
    #[inline]
    pub unsafe fn call(
        &self,
        ret: Ptr<TupleI32I32U8Allocator>,
        inner: Ptr<ArbitraryImpl<i32>>,
        inner_2: Ptr<ArbitraryImpl<i32>>,
        inner_3: Ptr<SequenceContainerOfImplU8>,
        inner_4: Ptr<ArbitraryImplBool>,
    ) {
        *ret.m() = {
            let a = inner.init(*self.prng);
            let a_2 = inner_2.init(*self.prng);
            rt::object!(vector<u8, allocator<u8>>, t => SequenceContainerOfImplBaseU8::init(&*inner_3, t, *self.prng));
            TupleI32I32U8Allocator::with_4_values_0_i32(a, a_2, t, Ptr::to(&mut inner_4.init(*self.prng)))
        };
    }
}

impl AggregateOfImplInitClosureI32Tuple {
    #[inline]
    pub unsafe fn call(
        &self,
        ret: Ptr<TupleI32I32U8>,
        inner: Ptr<ArbitraryImpl<i32>>,
        inner_2: Ptr<ArbitraryImpl<i32>>,
        inner_3: Ptr<SequenceContainerOfImplU8>,
    ) {
        *ret.m() = {
            let a = inner.init(*self.prng);
            let a_2 = inner_2.init(*self.prng);
            rt::object!(vector<u8, allocator<u8>>, t => SequenceContainerOfImplBaseU8::init(&*inner_3, t, *self.prng));
            TupleI32I32U8::with_3_values_0_i32(a, a_2, t)
        };
    }
}

impl AggregateOfImplInitClosure_4<tuple_1_2, { RequireCustomCorpusType::No as i32 }, InRangeImpl<i32>> {
    #[inline]
    pub unsafe fn call(&self, inner: Ptr<InRangeImpl<i32>>) -> tuple_1_2 { tuple_1_2::new_2(inner.init(*self.prng)) }
}

impl AggregateOfImplInitClosureBoolSimd128 {
    #[inline]
    pub unsafe fn call(
        &self,
        ret: Ptr<TupleCopyableAnyTupleCopyableAny>,
        inner: Ptr<AggregateOfImplSimd128DomainSimd128Domain>,
        inner_2: Ptr<Domain<FuzzExtMulPairwiseTree>>,
        inner_3: Ptr<InRangeImpl<i32>>,
        inner_4: Ptr<ArbitraryImplBool>,
    ) {
        *ret.m() = {
            rt::object!(tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>, t = inner.init::<0, 0>(*self.prng));
            rt::object!(CopyableAny, t_2 = inner_2.init(*self.prng));
            TupleCopyableAnyTupleCopyableAny::with_4_values_0_copyable_any(
                t,
                t_2,
                Ptr::to(&mut inner_3.init(*self.prng)),
                Ptr::to(&mut inner_4.init(*self.prng)),
            )
        };
    }
}

impl AggregateOfImplInitClosureI32Set {
    #[inline]
    pub unsafe fn call(
        &self,
        ret: Ptr<TupleListList<list<i32, allocator<i32>>>>,
        inner: Ptr<AssociativeContainerOfImpl<SetI32AllocatorI32, InRangeImpl<i32>, i32>>,
        inner_2: Ptr<AssociativeContainerOfImpl<SetI32AllocatorI32, InRangeImpl<i32>, i32>>,
    ) {
        rt::object!(list<i32, allocator<i32>>, t = inner.init(*self.prng));
        rt::object!(list<i32, allocator<i32>>, t_2 = inner_2.init(*self.prng));
        ret.construct(t, t_2);
    }
}

impl
    AggregateOfImplInitClosure_2<
        TupleStringBasicStringString,
        { RequireCustomCorpusType::No as i32 },
        SequenceContainerOfImplI8InRangeImpl,
        SequenceContainerOfImplI8InRangeImpl,
    >
{
    #[inline]
    pub unsafe fn call(
        &self,
        ret: Ptr<TupleStringBasicStringString>,
        inner: Ptr<SequenceContainerOfImplI8InRangeImpl>,
        inner_2: Ptr<SequenceContainerOfImplI8InRangeImpl>,
    ) {
        *ret.m() = {
            rt::object!(string, t => SequenceContainerOfImplBaseI8Allocator::init(&*inner, t, *self.prng));
            rt::object!(string, t_2 => SequenceContainerOfImplBaseI8Allocator::init(&*inner_2, t_2, *self.prng));
            TupleStringBasicStringString::new(t, t_2)
        };
    }
}

impl
    AggregateOfImplInitClosure_4<TupleStringBasicStringI8, { RequireCustomCorpusType::No as i32 }, ArbitraryImplString>
{
    #[inline]
    pub unsafe fn call(&self, ret: Ptr<TupleStringBasicStringI8>, inner: Ptr<ArbitraryImplString>) {
        *ret.m() = {
            rt::object!(string, t => SequenceContainerOfImplBaseI8CharTraits::init(&*inner, t, *self.prng));
            TupleStringBasicStringI8::new(t)
        };
    }
}

impl AggregateOfImplInitClosure_4<TupleStringBasicStringI8, { RequireCustomCorpusType::No as i32 }, MapImplValue> {
    #[inline]
    pub unsafe fn call(&self, ret: Ptr<TupleTuple<TupleCopyableAny>>, inner: Ptr<MapImplValue>) {
        *ret.m() = {
            rt::object!(TupleCopyableAny, t = inner.init_3(*self.prng));
            TupleTuple::<TupleCopyableAny>::new(t)
        };
    }
}

impl AggregateOfImplInitClosureI32Vector {
    #[inline]
    pub unsafe fn call(
        &self,
        ret: Ptr<TupleI32VectorI32>,
        inner: Ptr<SequenceContainerOfImplI32>,
        inner_2: Ptr<InRangeImpl<i32>>,
    ) {
        *ret.m() = {
            rt::object!(vector<i32, allocator<i32>>, t => SequenceContainerOfImplBaseI32::init(&*inner, t, *self.prng));
            TupleI32VectorI32::new(t, Ptr::to(&mut inner_2.init(*self.prng)))
        };
    }
}

impl
    AggregateOfImplInitClosure_4<
        TupleModuleGraphSpec,
        { RequireCustomCorpusType::No as i32 },
        AggregateOfImplDriverActionSpec,
    >
{
    #[inline]
    pub unsafe fn call(&self, ret: Ptr<TupleU8Tuple>, inner: Ptr<AggregateOfImplDriverActionSpec>) {
        rt::object!(TupleU8ListTupleU8, t = inner.init_bit_gen_ref(*self.prng));
        ret.construct(t);
    }
}

impl AggregateOfImplInitClosureBoolWasmOpcode {
    #[inline]
    pub unsafe fn call(
        &self,
        ret: Ptr<TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny>,
        inner: Ptr<ElementOfImplWasmOpcode>,
        inner_2: Ptr<AggregateOfImplSimd128DomainSimd128>,
        inner_3: Ptr<InRangeImpl<i32>>,
        inner_4: Ptr<ArbitraryImplBool>,
    ) {
        *ret.m() = {
            let a = inner.init(*self.prng);
            rt::object!(tuple<CopyableAny, CopyableAny, CopyableAny>, t = inner_2.init(*self.prng));
            TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny::with_4_values_0_copyable_any_tuple(
                a,
                t,
                Ptr::to(&mut inner_3.init(*self.prng)),
                Ptr::to(&mut inner_4.init(*self.prng)),
            )
        };
    }
}

impl AggregateOfImplInitClosureWasmOpcode {
    #[inline]
    pub unsafe fn call(
        &self,
        ret: Ptr<tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny>>,
        inner: Ptr<ElementOfImplWasmOpcode>,
        inner_2: Ptr<Domain<Float32>>,
        inner_3: Ptr<Domain<Float32>>,
    ) {
        *ret.m() = {
            let a = inner.init(*self.prng);
            rt::object!(CopyableAny, t = inner_2.init_2::<ReversibleMapImplArbitraryFloat32Closure>(*self.prng));
            rt::object!(CopyableAny, t_2 = inner_3.init_2::<ReversibleMapImplArbitraryFloat32Closure>(*self.prng));
            tuple::<ElementOfImplCorpusType, CopyableAny, CopyableAny>::with_3_values_0_copyable_any(a, t, t_2)
        };
    }
}

impl AggregateOfImplInitClosureFloat32 {
    #[inline]
    pub unsafe fn call(
        &self,
        ret: Ptr<TupleElementOfImplCorpusTypeCopyableAny>,
        inner: Ptr<ElementOfImplWasmOpcode>,
        inner_2: Ptr<Domain<Float32>>,
    ) {
        *ret.m() = {
            let a = inner.init(*self.prng);
            rt::object!(CopyableAny, t = inner_2.init_2::<ReversibleMapImplArbitraryFloat32Closure>(*self.prng));
            TupleElementOfImplCorpusTypeCopyableAny::new(a, t)
        };
    }
}

impl AggregateOfImplInitClosureFuzzBinopOp {
    #[inline]
    pub unsafe fn call(
        &self,
        ret: Ptr<tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, CopyableAny, CopyableAny>>,
        inner: Ptr<ElementOfImplWasmOpcode>,
        inner_2: Ptr<ElementOfImplWasmOpcode>,
        inner_3: Ptr<Domain<Simd128>>,
        inner_4: Ptr<FilterImpl<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>>,
    ) {
        *ret.m() = {
            let a = inner.init(*self.prng);
            let a_2 = inner_2.init(*self.prng);
            rt::object!(CopyableAny, t = inner_3.init_2::<ReversibleMapImplArbitrarySimdClosure>(*self.prng));
            rt::object!(
                CopyableAny,
                t_2 = inner_4.init::<unsafe fn(
                    *mut vector<FuzzBinopOp, allocator<FuzzBinopOp>>,
                    *mut TypedDomainConcept<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>,
                    BitGenRef,
                ), unsafe fn(
                    *mut vector<FuzzBinopOp, allocator<FuzzBinopOp>>,
                    *const TypedDomainConcept<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>,
                    *const CopyableAny,
                )>(*self.prng)
            );
            tuple_4::<ElementOfImplCorpusType, ElementOfImplCorpusType, CopyableAny, CopyableAny>::with_4_values_0_element_of_impl_corpus_type(a, a_2, t, t_2)
        };
    }
}

impl AggregateOfImplInitClosureSimd128Array {
    #[inline]
    pub unsafe fn call(
        &self,
        ret: Ptr<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2>,
        inner: Ptr<ElementOfImplWasmOpcode>,
        inner_2: Ptr<ElementOfImplWasmOpcode>,
        inner_3: Ptr<ElementOfImplWasmOpcode>,
        inner_4: Ptr<AggregateOfImplSimd128DomainSimd128Domain>,
        inner_5: Ptr<AggregateOfImplU8InRangeImplU8>,
        inner_6: Ptr<AggregateOfImplU8InRangeImplU8>,
        inner_7: Ptr<AggregateOfImplU8InRangeImplU8>,
        inner_8: Ptr<AggregateOfImplU8InRangeImplU8>,
        inner_9: Ptr<AggregateOfImplU8InRangeImplU8>,
        inner_10: Ptr<AggregateOfImplU8InRangeImplU8>,
        inner_11: Ptr<InRangeImpl<i32>>,
        inner_12: Ptr<ArbitraryImplBool>,
    ) {
        rt::temp!(t, tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>);
        ret.construct_with_12_values::<_, Ptr<array<u8, 16>>, Ptr<i32>, Ptr<bool>>(
            inner.init(*self.prng),
            inner_2.init(*self.prng),
            inner_3.init(*self.prng),
            {
                inner_4.init::<0, 0>(t.p(), *self.prng);
                t.live()
            },
            Ptr::to(&mut inner_5.init(*self.prng)),
            Ptr::to(&mut inner_6.init(*self.prng)),
            Ptr::to(&mut inner_7.init(*self.prng)),
            Ptr::to(&mut inner_8.init(*self.prng)),
            Ptr::to(&mut inner_9.init(*self.prng)),
            Ptr::to(&mut inner_10.init(*self.prng)),
            Ptr::to(&mut inner_11.init(*self.prng)),
            Ptr::to(&mut inner_12.init(*self.prng)),
        );
    }
}

impl AggregateOfImplInitClosureWasmOpcodeElementOfImpl {
    #[inline]
    pub unsafe fn call(
        &self,
        ret: Ptr<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny>,
        inner: Ptr<ElementOfImplWasmOpcode>,
        inner_2: Ptr<ElementOfImplWasmOpcode>,
        inner_3: Ptr<ElementOfImplWasmOpcode>,
        inner_4: Ptr<ElementOfImplWasmOpcode>,
        inner_5: Ptr<AggregateOfImplSimd128>,
        inner_6: Ptr<OneOfImplI32>,
        inner_7: Ptr<InRangeImpl<u8>>,
        inner_8: Ptr<InRangeImpl<i32>>,
        inner_9: Ptr<ArbitraryImplBool>,
    ) {
        *ret.m() = {
            rt::temp!(t, TupleCopyableAnyCopyableAny);
            TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny::new_element_of_impl_corpus_type(
                inner.init(*self.prng),
                inner_2.init(*self.prng),
                inner_3.init(*self.prng),
                inner_4.init(*self.prng),
                {
                    inner_5.init(t.p(), *self.prng);
                    t.live()
                },
                Ptr::to(&mut inner_6.init(*self.prng)),
                Ptr::to(&mut inner_7.init(*self.prng)),
                Ptr::to(&mut inner_8.init(*self.prng)),
                Ptr::to(&mut inner_9.init(*self.prng)),
            )
        };
    }
}

impl AggregateOfImplInitClosureU8 {
    #[inline]
    pub unsafe fn call(
        &self,
        inner: Ptr<ElementOfImpl<DriverActionKind>>,
        inner_2: Ptr<ArbitraryImpl<u8>>,
    ) -> TupleElementOfImplCorpusTypeU8 {
        TupleElementOfImplCorpusTypeU8::new(inner.init(*self.prng), inner_2.init_2(*self.prng))
    }
}

impl AggregateOfImplInitClosureVoid {
    #[inline]
    pub unsafe fn call(
        &self,
        inner: Ptr<ArbitraryImpl<u8>>,
        inner_2: Ptr<ElementOfImpl<EdgeKind>>,
    ) -> TupleU8ElementOfImplCorpusType {
        TupleU8ElementOfImplCorpusType::new(inner.init_2(*self.prng), inner_2.init(*self.prng))
    }
}

impl AggregateOfImplInitClosureSourceModuleSpec {
    #[inline]
    pub unsafe fn call(
        &self,
        ret: Ptr<TupleU8ListTupleU8>,
        inner: Ptr<SequenceContainerOfImplSourceModuleSpec>,
        inner_2: Ptr<SequenceContainerOfImplSyntheticModuleKind>,
        inner_3: Ptr<SequenceContainerOfImplDriverActionSpec>,
    ) {
        rt::object!(list<TupleU8ListU8, allocator<TupleU8ListU8>>, t => SequenceContainerOfImplBaseU8InRangeImpl::init(&*inner, t, *self.prng));
        rt::object!(list<ElementOfImplCorpusType, allocator<usize>>, t_2 => SequenceContainerOfImplBaseSyntheticModuleKind::init(&*inner_2, t_2, *self.prng));
        rt::object!(list<TupleElementOfImplCorpusTypeU8, allocator<TupleElementOfImplCorpusTypeU8>>, t_3 => SequenceContainerOfImplBaseDriverActionSpec::init(&*inner_3, t_3, *self.prng));
        ret.construct_with_3_values::<list<TupleU8ListU8, allocator<TupleU8ListU8>>, _, _>(t, t_2, t_3);
    }
}

impl AggregateOfImplInitClosureThenExportSpec {
    #[inline]
    pub unsafe fn call(
        &self,
        ret: Ptr<TupleU8ListU8>,
        inner: Ptr<SequenceContainerOfImplEdgeSpec>,
        inner_2: Ptr<ElementOfImpl<DefaultExportKind>>,
        inner_3: Ptr<InRangeImpl<u8>>,
        inner_4: Ptr<AggregateOfImplU8ArbitraryImpl>,
        inner_5: Ptr<SequenceContainerOfImplStmtSpec>,
    ) {
        rt::object!(list<TupleU8ElementOfImplCorpusType, allocator<TupleU8ElementOfImplCorpusType>>, t => SequenceContainerOfImplBaseEdgeSpec::init(&*inner, t, *self.prng));
        rt::temp!(t_2, ListElementOfImplCorpusType);
        ret.construct(
            t,
            Ptr::to(&mut inner_2.init(*self.prng)),
            Ptr::to(&mut inner_3.init(*self.prng)),
            Ptr::to(&mut inner_4.init_then_export_spec(*self.prng)),
            {
                SequenceContainerOfImplBaseOpKind::init(&*inner_5, t_2.p(), *self.prng);
                t_2.live()
            },
        );
    }
}

impl AggregateOfImplInitClosureU8ArbitraryImpl {
    #[inline]
    pub unsafe fn call(
        &self,
        inner: Ptr<ElementOfImpl<WrapperKind>>,
        inner_2: Ptr<ElementOfImpl<OpKind>>,
        inner_3: Ptr<ElementOfImpl<OpKind>>,
        inner_4: Ptr<ArbitraryImpl<u8>>,
    ) -> tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType, u8> {
        tuple_4::with_4_values_0(
            inner.init(*self.prng),
            inner_2.init(*self.prng),
            inner_3.init(*self.prng),
            inner_4.init_2(*self.prng),
        )
    }
}

impl AggregateOfImplInitClosureThenSettleKind {
    #[inline]
    pub unsafe fn call(
        &self,
        inner: Ptr<ElementOfImpl<ThenSettleKind>>,
        inner_2: Ptr<ElementOfImpl<OpKind>>,
        inner_3: Ptr<ArbitraryImpl<u8>>,
    ) -> tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8> {
        tuple::with_3_values_0(inner.init(*self.prng), inner_2.init(*self.prng), inner_3.init_2(*self.prng))
    }
}

impl
    AggregateOfImplInitClosure_4<
        ArrayType,
        { RequireCustomCorpusType::Yes as i32 },
        AggregateOfImplConstructorOfClosure,
    >
{
    #[inline]
    pub unsafe fn call(&self, inner: Ptr<AggregateOfImplConstructorOfClosure>) -> TupleElementOfImplCorpusTypeTuple {
        TupleElementOfImplCorpusTypeTuple::new(Ptr::to(&mut inner.init_bit_gen_ref(*self.prng)))
    }
}

impl
    AggregateOfImplInitClosure_2<
        FieldType,
        { RequireCustomCorpusType::Yes as i32 },
        OneOfImplConstructorOfClosure,
        ArbitraryImplBool,
    >
{
    #[inline]
    pub unsafe fn call(
        &self,
        inner: Ptr<OneOfImplConstructorOfClosure>,
        inner_2: Ptr<ArbitraryImplBool>,
    ) -> TupleElementOfImplCorpusTypeVariantVariant {
        TupleElementOfImplCorpusTypeVariantVariant::new(Ptr::to(&mut inner.init(*self.prng)), inner_2.init(*self.prng))
    }
}

impl
    AggregateOfImplInitClosure_2<
        FunctionType,
        { RequireCustomCorpusType::Yes as i32 },
        SequenceContainerOfImplConstructorOfClosureValType,
        SequenceContainerOfImplConstructorOfClosureValType,
    >
{
    #[inline]
    pub unsafe fn call(
        &self,
        ret: Ptr<
            TupleListList<list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>>,
        >,
        inner: Ptr<SequenceContainerOfImplConstructorOfClosureValType>,
        inner_2: Ptr<SequenceContainerOfImplConstructorOfClosureValType>,
    ) {
        rt::object!(list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>, t => SequenceContainerOfImplBaseConstructorOfClosure::init(&*inner, t, *self.prng));
        rt::object!(list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>, t_2 => SequenceContainerOfImplBaseConstructorOfClosure::init(&*inner_2, t_2, *self.prng));
        ret.construct(t, t_2);
    }
}

impl AggregateOfImplInitClosure_4<NumType, { RequireCustomCorpusType::Yes as i32 }, ElementOfImpl<ValueType>> {
    #[inline]
    pub unsafe fn call(&self, inner: Ptr<ElementOfImpl<ValueType>>) -> tuple_1_3 {
        tuple_1_3::from_move(inner.init_2(*self.prng))
    }
}

impl AggregateOfImplInitClosureConstructorOfClosure {
    #[inline]
    pub unsafe fn call(
        &self,
        ret: Ptr<TupleVariant>,
        inner: Ptr<SequenceContainerOfImplConstructorOfClosureSubType>,
        inner_2: Ptr<ElementOfImpl<bool, VectorBool>>,
    ) {
        rt::object!(list<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>, t => SequenceContainerOfImplBaseSubType::init(&*inner, t, *self.prng));
        ret.construct(t, Ptr::to(&mut inner_2.init(*self.prng)));
    }
}

impl AggregateOfImplInitWithTraversalCtxClosure<AggregateOfImplI32ArbitraryImpl> {
    #[inline]
    pub unsafe fn call_with_4_args(
        &self,
        ret: Ptr<StatusOr<array<i32, 4>>>,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
        is_4: integral_constant<usize>,
    ) {
        let mut results = TupleI32OptionalI32Optional::new();
        rt::object!(Status, mut status = ok_status());
        let init_one = AggregateOfImplInitWithTraversalCtxClosure_2::<
            AggregateOfImplI32ArbitraryImpl,
            TupleI32OptionalI32Optional,
        > {
            this_: self.this_,
            prng: self.prng,
            ctx: self.ctx,
            status: status.p(),
            results: results.p(),
        };
        if !(init_one.call::<i32, StatusOrData<i32>, ArbitraryImpl<i32>, 0, 0, i32, vector<i32, allocator<i32>>, vector<i32, allocator<i32>>, _, 0>(is) && (init_one.call_2::<i32>(is_2) && (init_one.call_5::<224, i32>(is_3) && init_one.call_3::<StatusOrData<i32>, 336, vector<i32, allocator<i32>>>(is_4)))) {
            ret.construct_from_status(status.p());
            return;
        }
        ret.construct_from_value_3(array::<i32, 4> {
            __elems: [
                *(*get_mut_0_tuple(results.p())).deref_move(),
                *(*get_mut_1_tuple(results.p())).deref_move(),
                *(*get_mut_2_tuple(results.p())).deref_move(),
                *(*get_mut_3_tuple(results.p())).deref_move(),
            ],
        });
    }
}

impl AggregateOfImplInitWithTraversalCtxClosure<AggregateOfImplU8InRangeImplU8> {
    #[inline]
    pub unsafe fn call_with_16_args(
        &self,
        ret: Ptr<StatusOr<array<u8, 16>>>,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
        is_4: integral_constant<usize>,
        is_5: integral_constant<usize>,
        is_6: integral_constant<usize>,
        is_7: integral_constant<usize>,
        is_8: integral_constant<usize>,
        is_9: integral_constant<usize>,
        is_10: integral_constant<usize>,
        is_11: integral_constant<usize>,
        is_12: integral_constant<usize>,
        is_13: integral_constant<usize>,
        is_14: integral_constant<usize>,
        is_15: integral_constant<usize>,
        is_16: integral_constant<usize>,
    ) {
        let mut results = tuple_16::<optional_2<u8>>::new();
        rt::object!(Status, mut status = ok_status());
        let init_one =
            AggregateOfImplInitWithTraversalCtxClosure_2::<AggregateOfImplU8InRangeImplU8, tuple_16<optional_2<u8>>> {
                this_: self.this_,
                prng: self.prng,
                ctx: self.ctx,
                status: status.p(),
                results: results.p(),
            };
        if !(init_one.call::<0>(is)
            && (init_one.call::<1>(is_2)
                && (init_one.call::<2>(is_3)
                    && (init_one.call::<3>(is_4)
                        && (init_one.call::<4>(is_5)
                            && (init_one.call::<5>(is_6)
                                && (init_one.call::<6>(is_7)
                                    && (init_one.call::<7>(is_8)
                                        && (init_one.call::<8>(is_9)
                                            && (init_one.call::<9>(is_10)
                                                && (init_one.call::<10>(is_11)
                                                    && (init_one.call::<11>(is_12)
                                                        && (init_one.call::<12>(is_13)
                                                            && (init_one.call::<13>(is_14)
                                                                && (init_one.call::<14>(is_15)
                                                                    && init_one.call::<15>(is_16))))))))))))))))
        {
            ret.construct_from_status(status.p());
            return;
        }
        ret.construct_from_value_3(array::<u8, 16> {
            __elems: [
                *(*get_mut_u8_optional_0(results.p())).deref_move(),
                *(*get_mut_u8_optional_1(results.p())).deref_move(),
                *(*get_mut_u8_optional_2(results.p())).deref_move(),
                *(*get_mut_u8_optional_3(results.p())).deref_move(),
                *(*get_mut_u8_optional_4(results.p())).deref_move(),
                *(*get_mut_u8_optional_5(results.p())).deref_move(),
                *(*get_mut_u8_optional_6(results.p())).deref_move(),
                *(*get_mut_u8_optional_7(results.p())).deref_move(),
                *(*get_mut_u8_optional_8(results.p())).deref_move(),
                *(*get_mut_u8_optional_9(results.p())).deref_move(),
                *(*get_mut_u8_optional_10(results.p())).deref_move(),
                *(*get_mut_u8_optional_11(results.p())).deref_move(),
                *(*get_mut_u8_optional_12(results.p())).deref_move(),
                *(*get_mut_u8_optional_13(results.p())).deref_move(),
                *(*get_mut_u8_optional_14(results.p())).deref_move(),
                *(*get_mut_u8_optional_15(results.p())).deref_move(),
            ],
        });
    }
}

impl AggregateOfImplInitWithTraversalCtxClosure<AggregateOfImplSimd128> {
    #[inline]
    pub unsafe fn call_with_2_args_simd128(
        &self,
        ret: Ptr<StatusOr<TupleCopyableAnyCopyableAny>>,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
    ) {
        rt::scoped!(TupleOptionalOptional<OptionalCopyableAny, OptionalCopyableAny>, results = TupleOptionalOptional::<OptionalCopyableAny, OptionalCopyableAny>::new());
        rt::object!(Status, mut status = ok_status());
        let init_one = AggregateOfImplInitWithTraversalCtxClosure_2::<
            AggregateOfImplSimd128,
            TupleOptionalOptional<OptionalCopyableAny, OptionalCopyableAny>,
        > {
            this_: self.this_,
            prng: self.prng,
            ctx: self.ctx,
            status: status.p(),
            results: results.p(),
        };
        if !(init_one.call_3::<0, OptionalCopyableAny>(is) && init_one.call_3::<1, OptionalCopyableAny>(is_2)) {
            ret.construct_from_status(status.p());
            return;
        }
        ret.construct_from_value_2(Ptr::to(
            &mut rt::scoped(TupleCopyableAnyCopyableAny::new(
                (*get_mut_optional_0(results.p())).deref_move(),
                (*get_mut_optional_1(results.p())).deref_move(),
            ))
            .0,
        ));
    }
}

impl AggregateOfImplInitWithTraversalCtxClosure<AggregateOfImplSimd128DomainSimd128> {
    #[inline]
    pub unsafe fn call_with_3_args(
        &self,
        ret: Ptr<StatusOr<tuple<CopyableAny, CopyableAny, CopyableAny>>>,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
    ) {
        rt::scoped!(tuple<OptionalCopyableAny, OptionalCopyableAny, OptionalCopyableAny>, results = tuple::<OptionalCopyableAny, OptionalCopyableAny, OptionalCopyableAny>::new());
        rt::object!(Status, mut status = ok_status());
        let init_one = AggregateOfImplInitWithTraversalCtxClosureSimd128 {
            this_: self.this_,
            prng: self.prng,
            ctx: self.ctx,
            status: status.p(),
            results: results.p(),
        };
        if !(init_one.call(is)
            && (init_one.call_simd128_domain_simd128(is_2) && init_one.call_simd128_domain_simd128_2(is_3)))
        {
            ret.construct_from_status(status.p());
            return;
        }
        ret.construct_from_value(Ptr::to(
            &mut rt::scoped(tuple::with_3_values_0_move(
                (*get_mut_0_3(results.p())).deref_move(),
                (*get_mut_1_3(results.p())).deref_move(),
                (*get_mut_2_3::<_, _, _, 48>(results.p())).deref_move(),
            ))
            .0,
        ));
    }
}

impl AggregateOfImplInitWithTraversalCtxClosure<AggregateOfImplSimd128DomainSimd128Domain> {
    #[inline]
    pub unsafe fn call_with_4_args(
        &self,
        ret: Ptr<StatusOrCopyableAnyTuple>,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
        is_4: integral_constant<usize>,
    ) {
        rt::scoped!(tuple_4<OptionalCopyableAny, OptionalCopyableAny, OptionalCopyableAny, OptionalCopyableAny>, results = tuple_4::<OptionalCopyableAny, OptionalCopyableAny, OptionalCopyableAny, OptionalCopyableAny>::new());
        rt::object!(Status, mut status = ok_status());
        let init_one = AggregateOfImplInitWithTraversalCtxClosureNo {
            this_: self.this_,
            prng: self.prng,
            ctx: self.ctx,
            status: status.p(),
            results: results.p(),
        };
        if !(init_one.call_4::<Simd128, 0, 0, 0>(is)
            && (init_one.call_simd128_domain_usize(is_2)
                && (init_one.call_simd128_domain_usize_2(is_3) && init_one.call_simd128_domain_usize_3(is_4))))
        {
            ret.construct_from_status(status.p());
            return;
        }
        ret.construct_from_value_2(Ptr::to(
            &mut rt::scoped(
                tuple_4::<CopyableAny, CopyableAny, CopyableAny, CopyableAny>::with_4_values_0_copyable_any(
                    (*get_mut_0_tuple_3(results.p())).deref_move(),
                    (*get_mut_1_tuple_3(results.p())).deref_move(),
                    (*get_mut_2::<2, _, _, _, _, OptionalCopyableAny, 48>(results.p())).deref_move(),
                    (*get_mut_2::<3, _, _, _, _, OptionalCopyableAny, 72>(results.p())).deref_move(),
                ),
            )
            .0,
        ));
    }
}

impl AggregateOfImplInitWithTraversalCtxClosure<AggregateOfImplStringValue> {
    #[inline]
    pub unsafe fn call_with_2_args_string_pair(
        &self,
        ret: Ptr<StatusOr<TupleStringBasicStringCopyableAny>>,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
    ) {
        rt::scoped!(TupleOptionalOptional<OptionalStringBasicString, OptionalCopyableAny>, results = TupleOptionalOptional::<OptionalStringBasicString, OptionalCopyableAny>::new());
        rt::object!(Status, mut status = ok_status());
        let init_one = AggregateOfImplInitWithTraversalCtxClosure_2::<
            AggregateOfImplStringValue,
            TupleOptionalOptional<OptionalStringBasicString, OptionalCopyableAny>,
        > {
            this_: self.this_,
            prng: self.prng,
            ctx: self.ctx,
            status: status.p(),
            results: results.p(),
        };
        if !(init_one.call::<string, 0, string, ArbitraryImpl<i8>, ContainerDictionary<string>, optional<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>, (), OptionalCopyableAny>(is) && init_one.call_3::<1, OptionalStringBasicString>(is_2)) {
            ret.construct_from_status(status.p());
            return;
        }
        ret.construct_from_value_2(Ptr::to(
            &mut rt::scoped(TupleStringBasicStringCopyableAny::new(
                (*get_mut_optional_0(results.p())).deref_move(),
                (*get_mut_optional_1(results.p())).deref_move(),
            ))
            .0,
        ));
    }
}

impl AggregateOfImplInitWithTraversalCtxClosure<AggregateOfImplU8SequenceContainerOfImplBool> {
    #[inline]
    pub unsafe fn call_with_4_args(
        &self,
        ret: Ptr<StatusOr<TupleI32I32U8Allocator>>,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
        is_4: integral_constant<usize>,
    ) {
        rt::scoped!(TupleI32OptionalBool, results = TupleI32OptionalBool::new());
        rt::object!(Status, mut status = ok_status());
        let init_one = AggregateOfImplInitWithTraversalCtxClosure_2::<
            AggregateOfImplU8SequenceContainerOfImplBool,
            TupleI32OptionalBool,
        > {
            this_: self.this_,
            prng: self.prng,
            ctx: self.ctx,
            status: status.p(),
            results: results.p(),
        };
        if !(init_one.call::<i32, StatusOrData<i32>, ArbitraryImpl<i32>, 0, 0, i32, vector<i32, allocator<i32>>, vector<i32, allocator<i32>>, _, 0>(is) && (init_one.call_2::<i32>(is_2) && (init_one.call_i32(is_3) && init_one.call_3::<StatusOrData_2<bool>, 584, VectorBool>(is_4)))) {
            ret.construct_from_status(status.p());
            return;
        }
        ret.construct_from_value_2(Ptr::to(
            &mut rt::scoped(TupleI32I32U8Allocator::with_4_values_0_i32(
                *(*get_mut_0_tuple(results.p())).deref_move(),
                *(*get_mut_1_tuple(results.p())).deref_move(),
                (*get_mut_2_tuple(results.p())).deref_move(),
                (*get_mut_3_tuple(results.p())).deref_move(),
            ))
            .0,
        ));
    }
}

impl AggregateOfImplInitWithTraversalCtxClosure<AggregateOfImplU8SequenceContainerOfImplI32> {
    #[inline]
    pub unsafe fn call_with_3_args(
        &self,
        ret: Ptr<StatusOr<TupleI32I32U8>>,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
    ) {
        rt::scoped!(TupleI32OptionalI32, results = TupleI32OptionalI32::new());
        rt::object!(Status, mut status = ok_status());
        let init_one = AggregateOfImplInitWithTraversalCtxClosure_2::<
            AggregateOfImplU8SequenceContainerOfImplI32,
            TupleI32OptionalI32,
        > {
            this_: self.this_,
            prng: self.prng,
            ctx: self.ctx,
            status: status.p(),
            results: results.p(),
        };
        if !(init_one.call::<i32, InitTraversalContext<ArbitraryImpl<i32>>>(is)
            && (init_one.call_2::<i32>(is_2) && init_one.call_u8_vector(is_3)))
        {
            ret.construct_from_status(status.p());
            return;
        }
        ret.construct_from_value(Ptr::to(
            &mut rt::scoped(TupleI32I32U8::with_3_values_0_i32(
                *(*get_mut_0(results.p())).deref_move(),
                *(*get_mut_1(results.p())).deref_move(),
                (*get_mut_2_2(results.p())).deref_move(),
            ))
            .0,
        ));
    }
}

impl AggregateOfImplInitWithTraversalCtxClosure<AggregateOfImplI32InRangeImplSimd128> {
    #[inline]
    pub unsafe fn call_with_4_args(
        &self,
        ret: Ptr<StatusOr<TupleCopyableAnyTupleCopyableAny>>,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
        is_4: integral_constant<usize>,
    ) {
        rt::scoped!(TupleCopyableAnyOptional, results = TupleCopyableAnyOptional::new_copyable_any());
        rt::object!(Status, mut status = ok_status());
        let init_one = AggregateOfImplInitWithTraversalCtxClosure_2::<
            AggregateOfImplI32InRangeImplSimd128,
            TupleCopyableAnyOptional,
        > {
            this_: self.this_,
            prng: self.prng,
            ctx: self.ctx,
            status: status.p(),
            results: results.p(),
        };
        if !(init_one.call_fuzz_ext_mul_pairwise_tree(is) && (init_one.call_4::<FuzzExtMulPairwiseTree, 1, 0, 0>(is_2) && (init_one.call::<i32, StatusOrData<i32>, InRangeImpl<i32>, 2, 96, i32, vector<i32, allocator<i32>>, vector<i32, allocator<i32>>, _, 96>(is_3) && init_one.call::<bool, StatusOrData_2<bool>, ArbitraryImplBool, 3, 232, bool, VectorBool, VectorBool, _, 104>(is_4)))) {
            ret.construct_from_status(status.p());
            return;
        }
        ret.construct_from_value_2(Ptr::to(
            &mut rt::scoped(TupleCopyableAnyTupleCopyableAny::with_4_values_0_copyable_any(
                (*get_mut_0_tuple_3(results.p())).deref_move_2(),
                (*get_mut_1_tuple_3(results.p())).deref_move(),
                (*get_mut_2::<2, _, _, _, _, optional_2<i32>, 96>(results.p())).deref_move(),
                (*get_mut_2::<3, _, _, _, _, optional_2<bool>, 104>(results.p())).deref_move(),
            ))
            .0,
        ));
    }
}

impl AggregateOfImplInitWithTraversalCtxClosure<AggregateOfImplStringStringSequenceContainerOfImpl> {
    #[inline]
    pub unsafe fn call_with_2_args_string_tuple(
        &self,
        ret: Ptr<StatusOr<TupleStringBasicStringString>>,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
    ) {
        rt::scoped!(TupleOptionalOptional<OptionalStringBasicString, OptionalStringBasicString>, results = TupleOptionalOptional::<OptionalStringBasicString, OptionalStringBasicString>::new());
        rt::object!(Status, mut status = ok_status());
        let init_one = AggregateOfImplInitWithTraversalCtxClosure_2::<
            AggregateOfImplStringStringSequenceContainerOfImpl,
            TupleOptionalOptional<OptionalStringBasicString, OptionalStringBasicString>,
        > {
            this_: self.this_,
            prng: self.prng,
            ctx: self.ctx,
            status: status.p(),
            results: results.p(),
        };
        if !(init_one.call::<string, 0, string, InRangeImpl<i8>, ContainerDictionary<string>, optional<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>, (), OptionalStringBasicString>(is) && init_one.call::<string, 1, string, InRangeImpl<i8>, ContainerDictionary<string>, optional<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>, (), OptionalStringBasicString>(is_2)) {
            ret.construct_from_status(status.p());
            return;
        }
        ret.construct_from_value_2(Ptr::to(
            &mut rt::scoped(TupleStringBasicStringString::new(
                (*get_mut_optional_0(results.p())).deref_move(),
                (*get_mut_optional_1(results.p())).deref_move(),
            ))
            .0,
        ));
    }
}

impl AggregateOfImplInitWithTraversalCtxClosure<AggregateOfImplI32Vector> {
    #[inline]
    pub unsafe fn call_with_2_args_i32(
        &self,
        ret: Ptr<StatusOr<TupleI32VectorI32>>,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
    ) {
        rt::scoped!(TupleOptionalOptional_2<OptionalI32Vector, optional_2<i32>>, results = TupleOptionalOptional_2::<OptionalI32Vector, optional_2<i32>>::new());
        rt::object!(Status, mut status = ok_status());
        let init_one = AggregateOfImplInitWithTraversalCtxClosureI32 {
            this_: self.this_,
            prng: self.prng,
            ctx: self.ctx,
            status: status.p(),
            results: results.p(),
        };
        if !(init_one.call::<vector<i32, allocator<i32>>, 0, vector<i32, allocator<i32>>, InRangeImpl<i32>, ContainerDictionary<vector<i32, allocator<i32>>>, OptionalI32VectorDictionaryEntry, (), optional_2<i32>>(is) && init_one.call_2::<i32, StatusOrData<i32>, InRangeImpl<i32>, 1, i32, vector<i32, allocator<i32>>, vector<i32, allocator<i32>>, _, OptionalI32Vector, optional_2<i32>>(is_2)) {
            ret.construct_from_status(status.p());
            return;
        }
        ret.construct_from_value_2(Ptr::to(
            &mut rt::scoped(TupleI32VectorI32::new(
                (*get_mut_optional_0_2(results.p())).deref_move(),
                (*get_mut_optional_1_2(results.p())).deref_move(),
            ))
            .0,
        ));
    }
}

impl AggregateOfImplInitWithTraversalCtxClosure<AggregateOfImplI32InRangeImplWasmOpcode> {
    #[inline]
    pub unsafe fn call_with_4_args(
        &self,
        ret: Ptr<StatusOr<TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny>>,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
        is_4: integral_constant<usize>,
    ) {
        rt::scoped!(
            TupleElementOfImplCorpusTypeOptionalOptionalBool,
            results = TupleElementOfImplCorpusTypeOptionalOptionalBool::new()
        );
        rt::object!(Status, mut status = ok_status());
        let init_one = AggregateOfImplInitWithTraversalCtxClosure_2::<
            AggregateOfImplI32InRangeImplWasmOpcode,
            TupleElementOfImplCorpusTypeOptionalOptionalBool,
        > {
            this_: self.this_,
            prng: self.prng,
            ctx: self.ctx,
            status: status.p(),
            results: results.p(),
        };
        if !(init_one.call::<ElementOfImplCorpusType, StatusOrData<usize>, ElementOfImplWasmOpcode, 0, 0, WasmOpcode, vector<usize, allocator<usize>>, vector<u32, allocator<u32>>, InitTraversalContextWasmOpcode, 0>(is) && (init_one.call_simd128_array(is_2) && (init_one.call::<i32, StatusOrData<i32>, InRangeImpl<i32>, 2, 160, i32, vector<i32, allocator<i32>>, vector<i32, allocator<i32>>, _, 72>(is_3) && init_one.call::<bool, StatusOrData_2<bool>, ArbitraryImplBool, 3, 296, bool, VectorBool, VectorBool, _, 80>(is_4)))) {
            ret.construct_from_status(status.p());
            return;
        }
        ret.construct_from_value_2(Ptr::to(
            &mut rt::scoped(
                TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny::with_4_values_0_copyable_any_tuple(
                    *(*get_mut_0_tuple_3(results.p())).deref_move(),
                    (*get_mut_1_tuple_3(results.p())).deref_move(),
                    (*get_mut_2::<2, _, _, _, _, optional_2<i32>, 72>(results.p())).deref_move(),
                    (*get_mut_2::<3, _, _, _, _, optional_2<bool>, 80>(results.p())).deref_move(),
                ),
            )
            .0,
        ));
    }
}

impl AggregateOfImplInitWithTraversalCtxClosure<AggregateOfImplFloat32> {
    #[inline]
    pub unsafe fn call_with_3_args(
        &self,
        ret: Ptr<StatusOr<tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny>>>,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
    ) {
        rt::scoped!(
            tuple<optional_2<usize>, OptionalCopyableAny, OptionalCopyableAny>,
            results = tuple::<optional_2<usize>, OptionalCopyableAny, OptionalCopyableAny>::new()
        );
        rt::object!(Status, mut status = ok_status());
        let init_one = AggregateOfImplInitWithTraversalCtxClosureWasmOpcode {
            this_: self.this_,
            prng: self.prng,
            ctx: self.ctx,
            status: status.p(),
            results: results.p(),
        };
        if !(init_one.call::<WasmOpcode, InitTraversalContextWasmOpcode>(is)
            && (init_one.call_float32(is_2) && init_one.call_float32_2(is_3)))
        {
            ret.construct_from_status(status.p());
            return;
        }
        ret.construct_from_value(Ptr::to(
            &mut rt::scoped(tuple::<ElementOfImplCorpusType, CopyableAny, CopyableAny>::with_3_values_0_copyable_any(
                *(*get_mut_0(results.p())).deref_move(),
                (*get_mut_1(results.p())).deref_move(),
                (*get_mut_2_2(results.p())).deref_move(),
            ))
            .0,
        ));
    }
}

impl AggregateOfImplInitWithTraversalCtxClosure<AggregateOfImplWasmOpcode> {
    #[inline]
    pub unsafe fn call_with_2_args_wasm_opcode(
        &self,
        ret: Ptr<StatusOr<TupleElementOfImplCorpusTypeCopyableAny>>,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
    ) {
        rt::scoped!(
            TupleElementOfImplCorpusTypeOptionalOptionalCopyableAny,
            results = TupleElementOfImplCorpusTypeOptionalOptionalCopyableAny::new()
        );
        rt::object!(Status, mut status = ok_status());
        let init_one = AggregateOfImplInitWithTraversalCtxClosure_2::<
            AggregateOfImplWasmOpcode,
            TupleElementOfImplCorpusTypeOptionalOptionalCopyableAny,
        > {
            this_: self.this_,
            prng: self.prng,
            ctx: self.ctx,
            status: status.p(),
            results: results.p(),
        };
        if !(init_one.call_2::<ElementOfImplCorpusType, StatusOrData<usize>, ElementOfImplWasmOpcode, 0, WasmOpcode, vector<usize, allocator<usize>>, vector<u32, allocator<u32>>, InitTraversalContextWasmOpcode, optional_2<usize>, OptionalCopyableAny>(is) && init_one.call_3::<1, optional_2<usize>>(is_2)) {
            ret.construct_from_status(status.p());
            return;
        }
        ret.construct_from_value_2(Ptr::to(
            &mut rt::scoped(TupleElementOfImplCorpusTypeCopyableAny::new(
                *(*get_mut_copyable_any_optional_0(results.p())).deref_move(),
                (*get_mut_copyable_any_optional_1(results.p())).deref_move(),
            ))
            .0,
        ));
    }
}

impl AggregateOfImplInitWithTraversalCtxClosure<AggregateOfImplSimd128DomainFuzzBinopOp> {
    #[inline]
    pub unsafe fn call_with_4_args(
        &self,
        ret: Ptr<StatusOrElementOfImplCorpusTypeTupleCopyableAny>,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
        is_4: integral_constant<usize>,
    ) {
        rt::scoped!(
            TupleElementOfImplCorpusTypeOptionalOptionalCopyableAnyOptional,
            results = TupleElementOfImplCorpusTypeOptionalOptionalCopyableAnyOptional::new()
        );
        rt::object!(Status, mut status = ok_status());
        let init_one = AggregateOfImplInitWithTraversalCtxClosure_2::<
            AggregateOfImplSimd128DomainFuzzBinopOp,
            TupleElementOfImplCorpusTypeOptionalOptionalCopyableAnyOptional,
        > {
            this_: self.this_,
            prng: self.prng,
            ctx: self.ctx,
            status: status.p(),
            results: results.p(),
        };
        if !(init_one.call::<ElementOfImplCorpusType, StatusOrData<usize>, ElementOfImplWasmOpcode, 0, 0, WasmOpcode, vector<usize, allocator<usize>>, vector<u32, allocator<u32>>, InitTraversalContextWasmOpcode, 0>(is) && (init_one.call::<ElementOfImplCorpusType, StatusOrData<usize>, ElementOfImplWasmOpcode, 1, 0, WasmOpcode, vector<usize, allocator<usize>>, vector<u32, allocator<u32>>, InitTraversalContextWasmOpcode, 0>(is_2) && (init_one.call_4::<Simd128, 2, 160, 32>(is_3) && init_one.call_wasm_opcode(is_4)))) {
            ret.construct_from_status(status.p());
            return;
        }
        ret.construct_from_value_2(Ptr::to(&mut rt::scoped(tuple_4::<ElementOfImplCorpusType, ElementOfImplCorpusType, CopyableAny, CopyableAny>::with_4_values_0_element_of_impl_corpus_type(*(*get_mut_0_tuple_3(results.p())).deref_move(), *(*get_mut_1_tuple_3(results.p())).deref_move(), (*get_mut_2::<2, _, _, _, _, OptionalCopyableAny, 32>(results.p())).deref_move(), (*get_mut_2::<3, _, _, _, _, OptionalCopyableAny, 56>(results.p())).deref_move())).0));
    }
}

impl AggregateOfImplInitWithTraversalCtxClosure<AggregateOfImplWasmOpcodeElementOfImplSimd128> {
    #[inline]
    pub unsafe fn call_with_12_args(
        &self,
        ret: Ptr<StatusOr<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2>>,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
        is_4: integral_constant<usize>,
        is_5: integral_constant<usize>,
        is_6: integral_constant<usize>,
        is_7: integral_constant<usize>,
        is_8: integral_constant<usize>,
        is_9: integral_constant<usize>,
        is_10: integral_constant<usize>,
        is_11: integral_constant<usize>,
        is_12: integral_constant<usize>,
    ) {
        rt::object!(results = TupleElementOfImplCorpusTypeOptionalOptionalCopyableAnyTuple::construct());
        rt::object!(Status, mut status = ok_status());
        let init_one = AggregateOfImplInitWithTraversalCtxClosure_2::<
            AggregateOfImplWasmOpcodeElementOfImplSimd128,
            TupleElementOfImplCorpusTypeOptionalOptionalCopyableAnyTuple,
        > {
            this_: self.this_,
            prng: self.prng,
            ctx: self.ctx,
            status: status.p(),
            results,
        };
        if !(init_one.call_2::<ElementOfImplCorpusType, StatusOrData<usize>, ElementOfImplWasmOpcode, 0, 0, WasmOpcode, vector<usize, allocator<usize>>, vector<u32, allocator<u32>>, InitTraversalContextWasmOpcode, 0>(is) && (init_one.call_2::<ElementOfImplCorpusType, StatusOrData<usize>, ElementOfImplWasmOpcode, 1, 0, WasmOpcode, vector<usize, allocator<usize>>, vector<u32, allocator<u32>>, InitTraversalContextWasmOpcode, 0>(is_2) && (init_one.call_2::<ElementOfImplCorpusType, StatusOrData<usize>, ElementOfImplWasmOpcode, 2, 160, WasmOpcode, vector<usize, allocator<usize>>, vector<u32, allocator<u32>>, InitTraversalContextWasmOpcode, 32>(is_3) && (init_one.call_usize_usize(is_4) && (init_one.call::<328, 4, 120>(is_5) && (init_one.call::<2560, 5, 137>(is_6) && (init_one.call::<4792, 6, 154>(is_7) && (init_one.call::<7024, 7, 171>(is_8) && (init_one.call::<9256, 8, 188>(is_9) && (init_one.call::<11488, 9, 205>(is_10) && (init_one.call_2::<i32, StatusOrData<i32>, InRangeImpl<i32>, 10, 13720, i32, vector<i32, allocator<i32>>, vector<i32, allocator<i32>>, _, 224>(is_11) && init_one.call_2::<bool, StatusOrData_2<bool>, ArbitraryImplBool, 11, 13856, bool, VectorBool, VectorBool, _, 232>(is_12)))))))))))) {
            ret.construct_from_status(status.p());
            return;
        }
        rt::object!(
            TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2,
            t = TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2::construct_with_12_values::<
                ElementOfImplCorpusType,
                Ptr<array<u8, 16>>,
                Ptr<i32>,
                Ptr<bool>,
            >(
                *(*get_mut_0_7(results)).deref_move(),
                *(*get_mut_1_6(results)).deref_move(),
                *(*get_mut::<2, _, _, _, _, _, optional_2<usize>, 32>(results)).deref_move(),
                (*get_mut::<3, _, _, _, _, _, OptionalCopyableAnyTupleCopyableAnyCopyableAny, 48>(results))
                    .deref_move_2(),
                (*get_mut::<4, _, _, _, _, _, optional_3<array<u8, 16>>, 120>(results)).deref_move(),
                (*get_mut::<5, _, _, _, _, _, optional_3<array<u8, 16>>, 137>(results)).deref_move(),
                (*get_mut::<6, _, _, _, _, _, optional_3<array<u8, 16>>, 154>(results)).deref_move(),
                (*get_mut::<7, _, _, _, _, _, optional_3<array<u8, 16>>, 171>(results)).deref_move(),
                (*get_mut::<8, _, _, _, _, _, optional_3<array<u8, 16>>, 188>(results)).deref_move(),
                (*get_mut::<9, _, _, _, _, _, optional_3<array<u8, 16>>, 205>(results)).deref_move(),
                (*get_mut::<10, _, _, _, _, _, optional_2<i32>, 224>(results)).deref_move(),
                (*get_mut::<11, _, _, _, _, _, optional_2<bool>, 232>(results)).deref_move()
            )
        );
        ret.construct_from_value_2(t);
    }
}

impl AggregateOfImplInitWithTraversalCtxClosure<AggregateOfImplWasmOpcodeElementOfImplWasmOpcode> {
    #[inline]
    pub unsafe fn call_with_9_args(
        &self,
        ret: Ptr<StatusOr<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny>>,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
        is_4: integral_constant<usize>,
        is_5: integral_constant<usize>,
        is_6: integral_constant<usize>,
        is_7: integral_constant<usize>,
        is_8: integral_constant<usize>,
        is_9: integral_constant<usize>,
    ) {
        rt::object!(results = TupleElementOfImplCorpusTypeOptionalOptionalElementOfImplCorpusTypeOptional::construct());
        rt::object!(Status, mut status = ok_status());
        let init_one = AggregateOfImplInitWithTraversalCtxClosure_2::<
            AggregateOfImplWasmOpcodeElementOfImplWasmOpcode,
            TupleElementOfImplCorpusTypeOptionalOptionalElementOfImplCorpusTypeOptional,
        > {
            this_: self.this_,
            prng: self.prng,
            ctx: self.ctx,
            status: status.p(),
            results,
        };
        if !(init_one.call::<ElementOfImplCorpusType, StatusOrData<usize>, ElementOfImplWasmOpcode, 0, 0, WasmOpcode, vector<usize, allocator<usize>>, vector<u32, allocator<u32>>, InitTraversalContextWasmOpcode, 0>(is) && (init_one.call::<ElementOfImplCorpusType, StatusOrData<usize>, ElementOfImplWasmOpcode, 1, 0, WasmOpcode, vector<usize, allocator<usize>>, vector<u32, allocator<u32>>, InitTraversalContextWasmOpcode, 0>(is_2) && (init_one.call::<ElementOfImplCorpusType, StatusOrData<usize>, ElementOfImplWasmOpcode, 2, 160, WasmOpcode, vector<usize, allocator<usize>>, vector<u32, allocator<u32>>, InitTraversalContextWasmOpcode, 32>(is_3) && (init_one.call::<ElementOfImplCorpusType, StatusOrData<usize>, ElementOfImplWasmOpcode, 3, 240, WasmOpcode, vector<usize, allocator<usize>>, vector<u32, allocator<u32>>, InitTraversalContextWasmOpcode, 48>(is_4) && (init_one.call_usize_wasm_opcode(is_5) && (init_one.call_usize_wasm_opcode_2(is_6) && (init_one.call::<u8, StatusOrData_2<u8>, InRangeImpl<u8>, 6, 640, u8, vector<u8, allocator<u8>>, vector<u8, allocator<u8>>, _, 128>(is_7) && (init_one.call::<i32, StatusOrData<i32>, InRangeImpl<i32>, 7, 776, i32, vector<i32, allocator<i32>>, vector<i32, allocator<i32>>, _, 132>(is_8) && init_one.call::<bool, StatusOrData_2<bool>, ArbitraryImplBool, 8, 912, bool, VectorBool, VectorBool, _, 140>(is_9))))))))) {
            ret.construct_from_status(status.p());
            return;
        }
        ret.construct_from_value_2(Ptr::to(
            &mut rt::scoped(
                TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny::new_element_of_impl_corpus_type(
                    *(*get_mut_0_11(results)).deref_move(),
                    *(*get_mut_1_12(results)).deref_move(),
                    *(*get_mut_5::<2, _, _, _, _, _, _, optional_2<usize>, 32>(results)).deref_move(),
                    *(*get_mut_5::<3, _, _, _, _, _, _, optional_2<usize>, 48>(results)).deref_move(),
                    (*get_mut_5::<4, _, _, _, _, _, _, OptionalCopyableAnyTupleCopyableAny, 64>(results)).deref_move(),
                    (*get_mut_5::<5, _, _, _, _, _, _, OptionalElementOfImplCorpusTypeVariantI32, 104>(results))
                        .deref_move(),
                    (*get_mut_5::<6, _, _, _, _, _, _, optional_2<u8>, 128>(results)).deref_move(),
                    (*get_mut_5::<7, _, _, _, _, _, _, optional_2<i32>, 132>(results)).deref_move(),
                    (*get_mut_5::<8, _, _, _, _, _, _, optional_2<bool>, 140>(results)).deref_move(),
                ),
            )
            .0,
        ));
    }
}

impl AggregateOfImplInitWithTraversalCtxClosure<AggregateOfImplDriverActionSpec> {
    #[inline]
    pub unsafe fn call_with_3_args(
        &self,
        ret: Ptr<StatusOr<TupleU8ListTupleU8>>,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
    ) {
        rt::scoped!(tuple<OptionalU8ListTuple, OptionalElementOfImplCorpusTypeList, OptionalElementOfImplCorpusTypeListU8>, results = tuple::<OptionalU8ListTuple, OptionalElementOfImplCorpusTypeList, OptionalElementOfImplCorpusTypeListU8>::new());
        rt::object!(Status, mut status = ok_status());
        let init_one = AggregateOfImplInitWithTraversalCtxClosureSourceModuleSpec {
            this_: self.this_,
            prng: self.prng,
            ctx: self.ctx,
            status: status.p(),
            results: results.p(),
        };
        if !(init_one.call(is) && (init_one.call_driver_action_spec(is_2) && init_one.call_driver_action_spec_2(is_3)))
        {
            ret.construct_from_status(status.p());
            return;
        }
        rt::object!(
            TupleU8ListTupleU8,
            t = TupleU8ListTupleU8::construct_with_3_values::<
                list<TupleU8ListU8, allocator<TupleU8ListU8>>,
                Ptr<list<TupleU8ListU8, allocator<TupleU8ListU8>>>,
                Ptr<list<ElementOfImplCorpusType, allocator<usize>>>,
            >(
                (*get_mut_0_3(results.p())).deref_move(),
                (*get_mut_1_3(results.p())).deref_move(),
                (*get_mut_2_3::<_, _, _, 64>(results.p())).deref_move()
            )
        );
        ret.construct_from_value_2(t);
    }
}

impl AggregateOfImplInitWithTraversalCtxClosure<AggregateOfImplU8InRangeImplSourceModuleSpec> {
    #[inline]
    pub unsafe fn call_with_5_args(
        &self,
        ret: Ptr<StatusOr<TupleU8ListU8>>,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
        is_4: integral_constant<usize>,
        is_5: integral_constant<usize>,
    ) {
        rt::scoped!(TupleU8Optional, results = TupleU8Optional::new());
        rt::object!(Status, mut status = ok_status());
        let init_one = AggregateOfImplInitWithTraversalCtxClosure_2::<
            AggregateOfImplU8InRangeImplSourceModuleSpec,
            TupleU8Optional,
        > {
            this_: self.this_,
            prng: self.prng,
            ctx: self.ctx,
            status: status.p(),
            results: results.p(),
        };
        if !(init_one.call::<TupleU8ElementOfImplCorpusType, EdgeSpec, AggregateOfImplU8, 0, 0, 0>(is) && (init_one.call_2::<ElementOfImplCorpusType, StatusOrData<usize>, ElementOfImpl<DefaultExportKind>, 1, 0, DefaultExportKind, 0>(is_2) && (init_one.call_2::<u8, StatusOrData_2<u8>, InRangeImpl<u8>, 2, 464, u8, 48>(is_3) && (init_one.call_edge_spec(is_4) && init_one.call::<tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType, u8>, StmtSpec, AggregateOfImplOpKind, 4, 928, 88>(is_5))))) {
            ret.construct_from_status(status.p());
            return;
        }
        rt::object!(
            t =
                TupleU8ListU8::construct(
                    (*get_mut_0_13(results.p())).deref_move(),
                    (*get_mut_1_8(results.p())).deref_move(),
                    (*get_mut_tuple_ref::<2, _, _, _, _, _, optional_2<u8>, 48>(results.p())).deref_move(),
                    (*get_mut_tuple_ref::<
                        3,
                        _,
                        _,
                        _,
                        _,
                        _,
                        OptionalElementOfImplCorpusTypeTupleElementOfImplCorpusType_2,
                        56,
                    >(results.p()))
                    .deref_move(),
                    (*get_mut_tuple_ref::<
                        4,
                        _,
                        _,
                        _,
                        _,
                        _,
                        OptionalElementOfImplCorpusTypeListElementOfImplCorpusType,
                        88,
                    >(results.p()))
                    .deref_move()
                )
        );
        ret.construct_from_value_2(t);
    }
}

impl AggregateOfImplInitWithTraversalCtxClosure<AggregateOfImplOpKind> {
    #[inline]
    pub unsafe fn call_with_4_args(
        &self,
        ret: Ptr<StatusOrElementOfImplCorpusTypeTupleElementOfImplCorpusType>,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
        is_4: integral_constant<usize>,
    ) {
        let mut results = TupleElementOfImplCorpusTypeOptionalOptionalU8::new();
        rt::object!(Status, mut status = ok_status());
        let init_one = AggregateOfImplInitWithTraversalCtxClosure_2::<
            AggregateOfImplOpKind,
            TupleElementOfImplCorpusTypeOptionalOptionalU8,
        > {
            this_: self.this_,
            prng: self.prng,
            ctx: self.ctx,
            status: status.p(),
            results: results.p(),
        };
        if !(init_one.call::<ElementOfImplCorpusType, StatusOrData<usize>, ElementOfImpl<WrapperKind>, 0, 0, WrapperKind, vector<usize, allocator<usize>>, vector<WrapperKind, allocator<WrapperKind>>, _, 0>(is) && (init_one.call_2::<OpKind>(is_2) && (init_one.call_5::<160, OpKind>(is_3) && init_one.call_3::<StatusOrData_2<u8>, 240, vector<u8, allocator<u8>>>(is_4)))) {
            ret.construct_from_status(status.p());
            return;
        }
        ret.construct_from_value_4(Ptr::to(&mut tuple_4::with_4_values_0(
            *(*get_mut_0_tuple(results.p())).deref_move(),
            *(*get_mut_1_tuple(results.p())).deref_move(),
            *(*get_mut_2_tuple(results.p())).deref_move(),
            *(*get_mut_3_tuple(results.p())).deref_move(),
        )));
    }
}

impl AggregateOfImplInitWithTraversalCtxClosure<AggregateOfImplU8ArbitraryImpl> {
    #[inline]
    pub unsafe fn call_with_3_args(
        &self,
        ret: Ptr<StatusOr<tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>>>,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
    ) {
        let mut results = TupleElementOfImplCorpusTypeOptionalOptionalElementOfImplCorpusType::new();
        rt::object!(Status, mut status = ok_status());
        let init_one = AggregateOfImplInitWithTraversalCtxClosure_2::<
            AggregateOfImplU8ArbitraryImpl,
            TupleElementOfImplCorpusTypeOptionalOptionalElementOfImplCorpusType,
        > {
            this_: self.this_,
            prng: self.prng,
            ctx: self.ctx,
            status: status.p(),
            results: results.p(),
        };
        if !(init_one.call::<ThenSettleKind, InitTraversalContext<ElementOfImpl<ThenSettleKind>>>(is)
            && (init_one.call_2::<OpKind>(is_2) && init_one.call_u8_arbitrary_impl(is_3)))
        {
            ret.construct_from_status(status.p());
            return;
        }
        ret.construct_from_value_4(Ptr::to(&mut tuple::with_3_values_0(
            *(*get_mut_0(results.p())).deref_move(),
            *(*get_mut_1(results.p())).deref_move(),
            *(*get_mut_2_2(results.p())).deref_move(),
        )));
    }
}

impl AggregateOfImplInitWithTraversalCtxClosure<AggregateOfImplYes> {
    #[inline]
    pub unsafe fn call_with_arg_array_type(
        &self,
        ret: Ptr<StatusOr<TupleElementOfImplCorpusTypeTuple>>,
        is: integral_constant<usize>,
    ) {
        let mut results = TupleOptional::<OptionalElementOfImplCorpusTypeVariant_4>::new_2();
        rt::object!(Status, mut status = ok_status());
        let init_one = AggregateOfImplInitWithTraversalCtxClosure_2::<
            AggregateOfImplYes,
            TupleOptional<OptionalElementOfImplCorpusTypeVariant_4>,
        > {
            this_: self.this_,
            prng: self.prng,
            ctx: self.ctx,
            status: status.p(),
            results: results.p(),
        };
        if !init_one.call(is) {
            ret.construct_from_status(status.p());
            return;
        }
        ret.construct_from_value_4(Ptr::to(&mut TupleElementOfImplCorpusTypeTuple::new(
            (*get_mut_tuple_optional(results.p())).deref_move_3(),
        )));
    }
}

impl AggregateOfImplInitWithTraversalCtxClosure<AggregateOfImplConstructorOfClosure> {
    #[inline]
    pub unsafe fn call_with_2_args_field_type(
        &self,
        ret: Ptr<StatusOr<TupleElementOfImplCorpusTypeVariantVariant>>,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
    ) {
        let mut results = TupleElementOfImplCorpusTypeOptionalTuple::new();
        rt::object!(Status, mut status = ok_status());
        let init_one = AggregateOfImplInitWithTraversalCtxClosure_2::<
            AggregateOfImplConstructorOfClosure,
            TupleElementOfImplCorpusTypeOptionalTuple,
        > {
            this_: self.this_,
            prng: self.prng,
            ctx: self.ctx,
            status: status.p(),
            results: results.p(),
        };
        if !(init_one.call_4::<variant_2<8, CopyAssignmentElementOfImplCorpusTypeTuple>, 0, ValType, OptionalMoveBaseElementOfImplCorpusTypeVariantVariant, optional_2<bool>>(is) && init_one.call_2::<bool, StatusOrData_2<bool>, ArbitraryImplBool, 1, bool, VectorBool, VectorBool, _, optional<variant_2<8, CopyAssignmentElementOfImplCorpusTypeTuple>, OptionalMoveBaseElementOfImplCorpusTypeVariantVariant>, optional_2<bool>>(is_2)) {
            ret.construct_from_status(status.p());
            return;
        }
        ret.construct_from_value_4(Ptr::to(&mut TupleElementOfImplCorpusTypeVariantVariant::new(
            (*get_mut_bool_optional_0(results.p())).deref_move_3(),
            *(*get_mut_bool_optional_1(results.p())).deref_move(),
        )));
    }
}

impl AggregateOfImplInitWithTraversalCtxClosure<AggregateOfImplSubType> {
    #[inline]
    pub unsafe fn call_with_2_args_recursion_group(
        &self,
        ret: Ptr<StatusOr<TupleVariant>>,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
    ) {
        rt::scoped!(TupleOptionalOptional_2<OptionalVariantTuple, optional_2<usize>>, results = TupleOptionalOptional_2::<OptionalVariantTuple, optional_2<usize>>::new());
        rt::object!(Status, mut status = ok_status());
        let init_one = AggregateOfImplInitWithTraversalCtxClosureBool {
            this_: self.this_,
            prng: self.prng,
            ctx: self.ctx,
            status: status.p(),
            results: results.p(),
        };
        if !(init_one.call::<list<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>, 0, vector<SubType, allocator<SubType>>, MapImplBoolArbitraryImpl, bool, optional_2<bool>, (), optional_2<usize>>(is) && init_one.call_2::<ElementOfImplCorpusType, StatusOrData<usize>, ElementOfImpl<bool, VectorBool>, 1, bool, vector<usize, allocator<usize>>, VectorBool, _, OptionalVariantTuple, optional_2<usize>>(is_2)) {
            ret.construct_from_status(status.p());
            return;
        }
        rt::object!(
            t = TupleVariant::construct(
                (*get_mut_optional_0_2(results.p())).deref_move(),
                (*get_mut_optional_1_2(results.p())).deref_move()
            )
        );
        ret.construct_from_value_2(t);
    }
}

impl AggregateOfImplInitWithTraversalCtxClosureSimd128 {
    #[inline]
    pub unsafe fn call(&self, i: integral_constant<usize>) -> bool {
        rt::object!(StatusOr<CopyableAny>, mut res = get_mut_0(self.this_.inner.p()).init_with_traversal_ctx::<ReversibleMapImplArbitrarySimdClosure>(*self.prng, Ptr::to(&mut rt::scoped(InitTraversalContext::<Domain<Simd128>>::new(self.ctx)).0)));
        if !res.ok() {
            {
                rt::temp!(t, Status);
                self.status.assign_move({
                    res.status_move(t.p());
                    t.live()
                });
            }
            return false;
        }
        get_mut_0_3(self.results).emplace_with_arg::<CopyableAny, CopyableAny, ()>(
            (*res.p().cast::<OperatorBase<CopyableAny>>()).deref_move(),
        );
        true
    }

    #[inline]
    pub unsafe fn call_simd128_domain_simd128(&self, i: integral_constant<usize>) -> bool {
        rt::object!(StatusOr<CopyableAny>, mut res = get_mut_1(self.this_.inner.p()).init_with_traversal_ctx::<ReversibleMapImplArbitrarySimdClosure>(*self.prng, Ptr::to(&mut rt::scoped(InitTraversalContext::<Domain<Simd128>>::new(self.ctx)).0)));
        if !res.ok() {
            {
                rt::temp!(t, Status);
                self.status.assign_move({
                    res.status_move(t.p());
                    t.live()
                });
            }
            return false;
        }
        get_mut_1_3(self.results).emplace_with_arg::<CopyableAny, CopyableAny, ()>(
            (*res.p().cast::<OperatorBase<CopyableAny>>()).deref_move(),
        );
        true
    }

    #[inline]
    pub unsafe fn call_simd128_domain_simd128_2(&self, i: integral_constant<usize>) -> bool {
        rt::object!(StatusOr<CopyableAny>, mut res = get_mut_2_2(self.this_.inner.p()).init_with_traversal_ctx::<ReversibleMapImplArbitrarySimdClosure>(*self.prng, Ptr::to(&mut rt::scoped(InitTraversalContext::<Domain<Simd128>>::new(self.ctx)).0)));
        if !res.ok() {
            {
                rt::temp!(t, Status);
                self.status.assign_move({
                    res.status_move(t.p());
                    t.live()
                });
            }
            return false;
        }
        get_mut_2_3::<_, _, _, 48>(self.results).emplace_with_arg::<CopyableAny, CopyableAny, ()>(
            (*res.p().cast::<OperatorBase<CopyableAny>>()).deref_move(),
        );
        true
    }
}

impl AggregateOfImplInitWithTraversalCtxClosureNo {
    #[inline]
    pub unsafe fn call_simd128_domain_usize(&self, i: integral_constant<usize>) -> bool {
        rt::object!(StatusOr<CopyableAny>, mut res = get_mut_1_tuple(self.this_.inner.p()).init_with_traversal_ctx::<ReversibleMapImplArbitrarySimdClosure>(*self.prng, Ptr::to(&mut rt::scoped(InitTraversalContext::<Domain<Simd128>>::new(self.ctx)).0)));
        if !res.ok() {
            {
                rt::temp!(t, Status);
                self.status.assign_move({
                    res.status_move(t.p());
                    t.live()
                });
            }
            return false;
        }
        get_mut_1_tuple_3(self.results).emplace_with_arg::<CopyableAny, CopyableAny, ()>(
            (*res.p().cast::<OperatorBase<CopyableAny>>()).deref_move(),
        );
        true
    }

    #[inline]
    pub unsafe fn call_simd128_domain_usize_2(&self, i: integral_constant<usize>) -> bool {
        rt::object!(StatusOr<CopyableAny>, mut res = get_mut_2_tuple(self.this_.inner.p()).init_with_traversal_ctx::<ReversibleMapImplArbitrarySimdClosure>(*self.prng, Ptr::to(&mut rt::scoped(InitTraversalContext::<Domain<Simd128>>::new(self.ctx)).0)));
        if !res.ok() {
            {
                rt::temp!(t, Status);
                self.status.assign_move({
                    res.status_move(t.p());
                    t.live()
                });
            }
            return false;
        }
        get_mut_2::<2, _, _, _, _, OptionalCopyableAny, 48>(self.results)
            .emplace_with_arg::<CopyableAny, CopyableAny, ()>(
                (*res.p().cast::<OperatorBase<CopyableAny>>()).deref_move(),
            );
        true
    }

    #[inline]
    pub unsafe fn call_simd128_domain_usize_3(&self, i: integral_constant<usize>) -> bool {
        rt::object!(StatusOr<CopyableAny>, mut res = get_mut_3_tuple(self.this_.inner.p()).init_with_traversal_ctx::<ReversibleMapImplArbitrarySimdClosure>(*self.prng, Ptr::to(&mut rt::scoped(InitTraversalContext::<Domain<Simd128>>::new(self.ctx)).0)));
        if !res.ok() {
            {
                rt::temp!(t, Status);
                self.status.assign_move({
                    res.status_move(t.p());
                    t.live()
                });
            }
            return false;
        }
        get_mut_2::<3, _, _, _, _, OptionalCopyableAny, 72>(self.results)
            .emplace_with_arg::<CopyableAny, CopyableAny, ()>(
                (*res.p().cast::<OperatorBase<CopyableAny>>()).deref_move(),
            );
        true
    }
}

impl AggregateOfImplInitWithTraversalCtxClosure_2<AggregateOfImplU8SequenceContainerOfImplBool, TupleI32OptionalBool> {
    #[inline]
    pub unsafe fn call_i32(&self, i: integral_constant<usize>) -> bool {
        rt::object!(StatusOr<vector<u8, allocator<u8>>>, mut res => SequenceContainerOfImplBaseU8::init_with_traversal_ctx::<StatusOrData_2<u8>>(&*get_mut_2::<2, _, _, _, _, SequenceContainerOfImplU8, 224>(self.this_.inner.p()), res.p(), *self.prng, Ptr::to(&mut rt::scoped(InitTraversalContext::<SequenceContainerOfImplU8>::new(self.ctx)).0)));
        if !res.ok() {
            {
                rt::temp!(t, Status);
                self.status.assign_move({
                    res.status_move(t.p());
                    t.live()
                });
            }
            return false;
        }
        get_mut_2_tuple(self.results).emplace_with_arg::<vector<u8, allocator<u8>>, vector<u8, allocator<u8>>, ()>(
            (*res.p().cast::<OperatorBase<vector<u8, allocator<u8>>>>()).deref_move(),
        );
        true
    }
}

impl AggregateOfImplInitWithTraversalCtxClosure_2<AggregateOfImplU8SequenceContainerOfImplI32, TupleI32OptionalI32> {
    #[inline]
    pub unsafe fn call_u8_vector(&self, i: integral_constant<usize>) -> bool {
        rt::object!(StatusOr<vector<u8, allocator<u8>>>, mut res => SequenceContainerOfImplBaseU8::init_with_traversal_ctx::<StatusOrData_2<u8>>(&*get_mut_2_3::<_, _, _, 224>(self.this_.inner.p()), res.p(), *self.prng, Ptr::to(&mut rt::scoped(InitTraversalContext::<SequenceContainerOfImplU8>::new(self.ctx)).0)));
        if !res.ok() {
            {
                rt::temp!(t, Status);
                self.status.assign_move({
                    res.status_move(t.p());
                    t.live()
                });
            }
            return false;
        }
        get_mut_2_2(self.results).emplace_with_arg::<vector<u8, allocator<u8>>, vector<u8, allocator<u8>>, ()>(
            (*res.p().cast::<OperatorBase<vector<u8, allocator<u8>>>>()).deref_move(),
        );
        true
    }
}

impl AggregateOfImplInitWithTraversalCtxClosure_2<AggregateOfImplI32InRangeImplSimd128, TupleCopyableAnyOptional> {
    #[inline]
    pub unsafe fn call_fuzz_ext_mul_pairwise_tree(&self, i: integral_constant<usize>) -> bool {
        rt::object!(StatusOrCopyableAnyTuple, mut res = get_mut_0_tuple_3(self.this_.inner.p()).init_with_traversal_ctx(*self.prng, Ptr::to(&mut rt::scoped(InitTraversalContext::<AggregateOfImplSimd128DomainSimd128Domain>::new(self.ctx)).0)));
        if !res.ok() {
            {
                rt::temp!(t, Status);
                self.status.assign_move({
                    res.status_move(t.p());
                    t.live()
                });
            }
            return false;
        }
        get_mut_0_tuple_3(self.results).emplace_with_arg_4::<tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>, tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>>((*res.p().cast::<OperatorBaseCopyableAnyTuple>()).deref_move());
        true
    }
}

impl AggregateOfImplInitWithTraversalCtxClosure_2<AggregateOfImplFn, TupleOptional<OptionalCopyableAnyTuple>> {
    #[inline]
    pub unsafe fn call_fn(&self, i: integral_constant<usize>) -> bool {
        rt::object!(StatusOr<TupleCopyableAny>, mut res => <DomainBase<MapImplValue, string, TupleCopyableAny>>::init_with_traversal_ctx_bit_gen_ref(&*get_mut_fn(self.this_.inner.p()), res.p(), *self.prng, Ptr::to(&mut rt::scoped(InitTraversalContext::<MapImplValue>::new(self.ctx)).0)));
        if !res.ok() {
            {
                rt::temp!(t, Status);
                self.status.assign_move({
                    res.status_move(t.p());
                    t.live()
                });
            }
            return false;
        }
        get_mut_optional_tuple(self.results).emplace_with_arg::<TupleCopyableAny, TupleCopyableAny, ()>(
            (*res.p().cast::<OperatorBase<TupleCopyableAny>>()).deref_move(),
        );
        true
    }
}

impl AggregateOfImplInitWithTraversalCtxClosure_2<AggregateOfImplModuleGraphSpec, TupleOptional<OptionalU8TupleList>> {
    #[inline]
    pub unsafe fn call_module_graph_spec(&self, i: integral_constant<usize>) -> bool {
        rt::object!(StatusOr<TupleU8ListTupleU8>, mut res = get_mut_aggregate_of_impl(self.this_.inner.p()).init_with_traversal_ctx_bit_gen_ref(*self.prng, Ptr::to(&mut rt::scoped(InitTraversalContext::<AggregateOfImplDriverActionSpec>::new(self.ctx)).0)));
        if !res.ok() {
            {
                rt::temp!(t, Status);
                self.status.assign_move({
                    res.status_move(t.p());
                    t.live()
                });
            }
            return false;
        }
        get_mut_tuple_optional(self.results).emplace_with_arg_4::<TupleU8ListTupleU8, TupleU8ListTupleU8>(
            (*res.p().cast::<OperatorBase<TupleU8ListTupleU8>>()).deref_move(),
        );
        true
    }
}

impl
    AggregateOfImplInitWithTraversalCtxClosure_2<
        AggregateOfImplI32InRangeImplWasmOpcode,
        TupleElementOfImplCorpusTypeOptionalOptionalBool,
    >
{
    #[inline]
    pub unsafe fn call_simd128_array(&self, i: integral_constant<usize>) -> bool {
        rt::object!(StatusOr<tuple<CopyableAny, CopyableAny, CopyableAny>>, mut res = get_mut_1_tuple_3(self.this_.inner.p()).init_with_traversal_ctx(*self.prng, Ptr::to(&mut rt::scoped(InitTraversalContext::<AggregateOfImplSimd128DomainSimd128>::new(self.ctx)).0)));
        if !res.ok() {
            {
                rt::temp!(t, Status);
                self.status.assign_move({
                    res.status_move(t.p());
                    t.live()
                });
            }
            return false;
        }
        get_mut_1_tuple_3(self.results).emplace_with_arg::<tuple<CopyableAny, CopyableAny, CopyableAny>, tuple<CopyableAny, CopyableAny, CopyableAny>, ()>((*res.p().cast::<OperatorBase<tuple<CopyableAny, CopyableAny, CopyableAny>>>()).deref_move());
        true
    }
}

impl AggregateOfImplInitWithTraversalCtxClosureWasmOpcode {
    #[inline]
    pub unsafe fn call_float32(&self, i: integral_constant<usize>) -> bool {
        rt::object!(StatusOr<CopyableAny>, mut res = get_mut_1_3(self.this_.inner.p()).init_with_traversal_ctx::<ReversibleMapImplArbitraryFloat32Closure>(*self.prng, Ptr::to(&mut rt::scoped(InitTraversalContext::<Domain<Float32>>::new(self.ctx)).0)));
        if !res.ok() {
            {
                rt::temp!(t, Status);
                self.status.assign_move({
                    res.status_move(t.p());
                    t.live()
                });
            }
            return false;
        }
        get_mut_1(self.results).emplace_with_arg::<CopyableAny, CopyableAny, ()>(
            (*res.p().cast::<OperatorBase<CopyableAny>>()).deref_move(),
        );
        true
    }

    #[inline]
    pub unsafe fn call_float32_2(&self, i: integral_constant<usize>) -> bool {
        rt::object!(StatusOr<CopyableAny>, mut res = get_mut_2_3::<_, _, _, 88>(self.this_.inner.p()).init_with_traversal_ctx::<ReversibleMapImplArbitraryFloat32Closure>(*self.prng, Ptr::to(&mut rt::scoped(InitTraversalContext::<Domain<Float32>>::new(self.ctx)).0)));
        if !res.ok() {
            {
                rt::temp!(t, Status);
                self.status.assign_move({
                    res.status_move(t.p());
                    t.live()
                });
            }
            return false;
        }
        get_mut_2_2(self.results).emplace_with_arg::<CopyableAny, CopyableAny, ()>(
            (*res.p().cast::<OperatorBase<CopyableAny>>()).deref_move(),
        );
        true
    }
}

impl
    AggregateOfImplInitWithTraversalCtxClosure_2<
        AggregateOfImplSimd128DomainFuzzBinopOp,
        TupleElementOfImplCorpusTypeOptionalOptionalCopyableAnyOptional,
    >
{
    #[inline]
    pub unsafe fn call_wasm_opcode(&self, i: integral_constant<usize>) -> bool {
        rt::object!(StatusOr<CopyableAny>, mut res = get_mut_2::<3, _, _, _, _, FilterImpl<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>, 168>(self.this_.inner.p()).init_with_traversal_ctx::<unsafe fn(*mut vector<FuzzBinopOp, allocator<FuzzBinopOp>>, *mut TypedDomainConcept<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>, BitGenRef), unsafe fn(*mut vector<FuzzBinopOp, allocator<FuzzBinopOp>>, *const TypedDomainConcept<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>, *const CopyableAny)>(*self.prng, Ptr::to(&mut rt::scoped(InitTraversalContextFuzzBinopOpFilterImpl::new(self.ctx)).0)));
        if !res.ok() {
            {
                rt::temp!(t, Status);
                self.status.assign_move({
                    res.status_move(t.p());
                    t.live()
                });
            }
            return false;
        }
        get_mut_2::<3, _, _, _, _, OptionalCopyableAny, 56>(self.results)
            .emplace_with_arg::<CopyableAny, CopyableAny, ()>(
                (*res.p().cast::<OperatorBase<CopyableAny>>()).deref_move(),
            );
        true
    }
}

impl
    AggregateOfImplInitWithTraversalCtxClosure_2<
        AggregateOfImplWasmOpcodeElementOfImplSimd128,
        TupleElementOfImplCorpusTypeOptionalOptionalCopyableAnyTuple,
    >
{
    #[inline]
    pub unsafe fn call_usize_usize(&self, i: integral_constant<usize>) -> bool {
        rt::object!(StatusOrCopyableAnyTuple, mut res = get_mut::<3, _, _, _, _, _, AggregateOfImplSimd128DomainSimd128Domain, 240>(self.this_.inner.p()).init_with_traversal_ctx(*self.prng, Ptr::to(&mut rt::scoped(InitTraversalContext::<AggregateOfImplSimd128DomainSimd128Domain>::new(self.ctx)).0)));
        if !res.ok() {
            {
                rt::temp!(t, Status);
                self.status.assign_move({
                    res.status_move(t.p());
                    t.live()
                });
            }
            return false;
        }
        get_mut::<3, _, _, _, _, _, OptionalCopyableAnyTupleCopyableAnyCopyableAny, 48>(self.results).emplace_with_arg_4::<tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>, tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>>((*res.p().cast::<OperatorBaseCopyableAnyTuple>()).deref_move());
        true
    }
}

impl
    AggregateOfImplInitWithTraversalCtxClosure_2<
        AggregateOfImplWasmOpcodeElementOfImplWasmOpcode,
        TupleElementOfImplCorpusTypeOptionalOptionalElementOfImplCorpusTypeOptional,
    >
{
    #[inline]
    pub unsafe fn call_usize_wasm_opcode(&self, i: integral_constant<usize>) -> bool {
        rt::object!(StatusOr<TupleCopyableAnyCopyableAny>, mut res = get_mut_5::<4, _, _, _, _, _, _, AggregateOfImplSimd128, 320>(self.this_.inner.p()).init_with_traversal_ctx(*self.prng, Ptr::to(&mut rt::scoped(InitTraversalContext::<AggregateOfImplSimd128>::new(self.ctx)).0)));
        if !res.ok() {
            {
                rt::temp!(t, Status);
                self.status.assign_move({
                    res.status_move(t.p());
                    t.live()
                });
            }
            return false;
        }
        get_mut_5::<4, _, _, _, _, _, _, OptionalCopyableAnyTupleCopyableAny, 64>(self.results)
            .emplace_with_arg::<TupleCopyableAnyCopyableAny, TupleCopyableAnyCopyableAny, ()>(
            (*res.p().cast::<OperatorBase<TupleCopyableAnyCopyableAny>>()).deref_move(),
        );
        true
    }

    #[inline]
    pub unsafe fn call_usize_wasm_opcode_2(&self, i: integral_constant<usize>) -> bool {
        rt::object!(StatusOrElementOfImplCorpusTypeVariantI32, mut res = get_mut_5::<5, _, _, _, _, _, _, OneOfImplI32, 392>(self.this_.inner.p()).init_with_traversal_ctx(*self.prng, Ptr::to(&mut rt::scoped(InitTraversalContext::<OneOfImplI32>::new(self.ctx)).0)));
        if !res.ok() {
            {
                rt::temp!(t, Status);
                self.status.assign_move({
                    res.status_move(t.p());
                    t.live()
                });
            }
            return false;
        }
        get_mut_5::<5, _, _, _, _, _, _, OptionalElementOfImplCorpusTypeVariantI32, 104>(self.results)
            .emplace::<variant_3<__traits_2<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>, _>(
                (*res.p().cast::<OperatorBaseElementOfImplCorpusTypeVariantI32>()).deref_move(),
            );
        true
    }
}

impl AggregateOfImplInitWithTraversalCtxClosureSourceModuleSpec {
    #[inline]
    pub unsafe fn call(&self, i: integral_constant<usize>) -> bool {
        rt::object!(StatusOr<list<TupleU8ListU8, allocator<TupleU8ListU8>>>, mut res => SequenceContainerOfImplBaseU8InRangeImpl::init_with_traversal_ctx_source_module_spec(&*get_mut_0_3(self.this_.inner.p()), res.p(), *self.prng, Ptr::to(&mut rt::scoped(InitTraversalContext::<SequenceContainerOfImplSourceModuleSpec>::new(self.ctx)).0)));
        if !res.ok() {
            {
                rt::temp!(t, Status);
                self.status.assign_move({
                    res.status_move(t.p());
                    t.live()
                });
            }
            return false;
        }
        get_mut_0_3(self.results).emplace_with_arg::<list<TupleU8ListU8, allocator<TupleU8ListU8>>, list<TupleU8ListU8, allocator<TupleU8ListU8>>, ()>((*res.p().cast::<OperatorBase<list<TupleU8ListU8, allocator<TupleU8ListU8>>>>()).deref_move());
        true
    }

    #[inline]
    pub unsafe fn call_driver_action_spec(&self, i: integral_constant<usize>) -> bool {
        rt::object!(StatusOr<list<ElementOfImplCorpusType, allocator<usize>>>, mut res => SequenceContainerOfImplBaseSyntheticModuleKind::init_with_traversal_ctx::<StatusOrData<usize>>(&*get_mut_1_3(self.this_.inner.p()), res.p(), *self.prng, Ptr::to(&mut rt::scoped(InitTraversalContext::<SequenceContainerOfImplSyntheticModuleKind>::new(self.ctx)).0)));
        if !res.ok() {
            {
                rt::temp!(t, Status);
                self.status.assign_move({
                    res.status_move(t.p());
                    t.live()
                });
            }
            return false;
        }
        get_mut_1_3(self.results).emplace_with_arg::<list<ElementOfImplCorpusType, allocator<usize>>, list<ElementOfImplCorpusType, allocator<usize>>, allocator<__list_node<usize>>>((*res.p().cast::<OperatorBase<list<ElementOfImplCorpusType, allocator<usize>>>>()).deref_move());
        true
    }

    #[inline]
    pub unsafe fn call_driver_action_spec_2(&self, i: integral_constant<usize>) -> bool {
        rt::object!(StatusOr<list<TupleElementOfImplCorpusTypeU8, allocator<TupleElementOfImplCorpusTypeU8>>>, mut res => SequenceContainerOfImplBaseDriverActionSpec::init_with_traversal_ctx_bit_gen_ref(&*get_mut_2_3::<_, _, _, 1880>(self.this_.inner.p()), res.p(), *self.prng, Ptr::to(&mut rt::scoped(InitTraversalContext::<SequenceContainerOfImplDriverActionSpec>::new(self.ctx)).0)));
        if !res.ok() {
            {
                rt::temp!(t, Status);
                self.status.assign_move({
                    res.status_move(t.p());
                    t.live()
                });
            }
            return false;
        }
        get_mut_2_3::<_, _, _, 64>(self.results).emplace_with_arg::<list<
            TupleElementOfImplCorpusTypeU8,
            allocator<TupleElementOfImplCorpusTypeU8>,
        >, list<
            TupleElementOfImplCorpusTypeU8,
            allocator<TupleElementOfImplCorpusTypeU8>,
        >, ()>(
            (*res
                .p()
                .cast::<OperatorBase<list<TupleElementOfImplCorpusTypeU8, allocator<TupleElementOfImplCorpusTypeU8>>>>(
                ))
            .deref_move(),
        );
        true
    }
}

impl AggregateOfImplInitWithTraversalCtxClosure_2<AggregateOfImplU8InRangeImplSourceModuleSpec, TupleU8Optional> {
    #[inline]
    pub unsafe fn call_edge_spec(&self, i: integral_constant<usize>) -> bool {
        rt::object!(StatusOr<tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>>, mut res = get_mut_tuple_ref::<3, _, _, _, _, _, AggregateOfImplU8ArbitraryImpl, 600>(self.this_.inner.p()).init_with_traversal_ctx_then_export_spec(*self.prng, Ptr::to(&mut rt::scoped(InitTraversalContext::<AggregateOfImplU8ArbitraryImpl>::new(self.ctx)).0)));
        if !res.ok() {
            {
                rt::temp!(t, Status);
                self.status.assign_move({
                    res.status_move(t.p());
                    t.live()
                });
            }
            return false;
        }
        get_mut_tuple_ref::<3, _, _, _, _, _, OptionalElementOfImplCorpusTypeTupleElementOfImplCorpusType_2, 56>(
            self.results,
        )
        .emplace_with_arg::<tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>, _>(
            (*res.p().cast::<OperatorBase<tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>>>()).deref_move(),
        );
        true
    }
}

impl
    AggregateOfImplInitWithTraversalCtxClosure_2<
        AggregateOfImplU8ArbitraryImpl,
        TupleElementOfImplCorpusTypeOptionalOptionalElementOfImplCorpusType,
    >
{
    #[inline]
    pub unsafe fn call_u8_arbitrary_impl(&self, i: integral_constant<usize>) -> bool {
        rt::object!(StatusOr<u8, StatusOrData_2<u8>>, mut res = get_mut_2_3::<_, _, _, 160>(self.this_.inner.p()).init_with_traversal_ctx::<StatusOrData_2<u8>>(*self.prng, Ptr::to(&mut rt::scoped(InitTraversalContext::<ArbitraryImpl<u8>>::new(self.ctx)).0)));
        if !res.ok() {
            {
                rt::temp!(t, Status);
                self.status.assign_move({
                    res.status_move(t.p());
                    t.live()
                });
            }
            return false;
        }
        get_mut_2_2(self.results).emplace::<u8>((*res.p().cast::<OperatorBase<u8>>()).deref_move_2());
        true
    }
}

impl
    AggregateOfImplInitWithTraversalCtxClosure_2<
        AggregateOfImplYes,
        TupleOptional<OptionalElementOfImplCorpusTypeVariant_4>,
    >
{
    #[inline]
    pub unsafe fn call(&self, i: integral_constant<usize>) -> bool {
        rt::object!(StatusOr<TupleElementOfImplCorpusTypeVariantVariant>, mut res = get_mut_aggregate_of_impl(self.this_.inner.p()).init_with_traversal_ctx_field_type(*self.prng, Ptr::to(&mut rt::scoped(InitTraversalContext::<AggregateOfImplConstructorOfClosure>::new(self.ctx)).0)));
        if !res.ok() {
            {
                rt::temp!(t, Status);
                self.status.assign_move({
                    res.status_move(t.p());
                    t.live()
                });
            }
            return false;
        }
        get_mut_tuple_optional(self.results)
            .emplace_2((*res.p().cast::<OperatorBase<TupleElementOfImplCorpusTypeVariantVariant>>()).deref_move());
        true
    }
}

pub const ACTUAL_SIZE_SIMD128: usize = 12;

pub const ACTUAL_SIZE_U8: usize = 16;

pub const ACTUAL_SIZE: usize = 1;

pub const ACTUAL_SIZE_2: usize = 2;

pub const ACTUAL_SIZE_3: usize = 3;

pub const ACTUAL_SIZE_4: usize = 4;

pub const ACTUAL_SIZE_THEN_EXPORT_SPEC: usize = 5;

pub const ACTUAL_SIZE_WASM_OPCODE: usize = 9;

impl AggregateOfImplMutateClosureI32 {
    #[inline]
    pub unsafe fn call_i32_arbitrary_impl(&self, i: integral_constant<usize>) {
        get_mut_2::<2, _, _, _, _, ArbitraryImpl<i32>, 224>(self.this_.inner.p()).mutate(
            get_mut_2_tuple_2(self.bound),
            *self.prng,
            self.metadata,
            *self.only_shrink,
        );
    }
}

impl AggregateOfImplMutateClosure<AggregateOfImplU8InRangeImplU8, tuple_16<Ptr<u8>>> {
    #[inline]
    pub unsafe fn call_u8_in_range_impl(&self, i: integral_constant<usize>) {
        get_mut_u8_in_range_impl_0(self.this_.inner.p()).mutate(
            get_mut_0_8(self.bound),
            *self.prng,
            self.metadata,
            *self.only_shrink,
        );
    }

    #[inline]
    pub unsafe fn call_u8_in_range_impl_2(&self, i: integral_constant<usize>) {
        get_mut_u8_in_range_impl_1(self.this_.inner.p()).mutate(
            get_mut_1_7(self.bound),
            *self.prng,
            self.metadata,
            *self.only_shrink,
        );
    }
}

impl AggregateOfImplMutateClosureSimd128Domain {
    #[inline]
    pub unsafe fn call(&self, i: integral_constant<usize>) {
        get_mut_0_tuple(self.this_.inner.p()).mutate_2::<ReversibleMapImplArbitrarySimdClosure, ()>(
            get_mut_0_tuple_2(self.bound),
            *self.prng,
            self.metadata,
            *self.only_shrink,
        );
    }

    #[inline]
    pub unsafe fn call_simd128_domain(&self, i: integral_constant<usize>) {
        get_mut_1_tuple(self.this_.inner.p()).mutate_2::<ReversibleMapImplArbitrarySimdClosure, ()>(
            get_mut_1_tuple_2(self.bound),
            *self.prng,
            self.metadata,
            *self.only_shrink,
        );
    }

    #[inline]
    pub unsafe fn call_simd128_domain_2(&self, i: integral_constant<usize>) {
        get_mut_2_tuple(self.this_.inner.p()).mutate_2::<ReversibleMapImplArbitrarySimdClosure, ()>(
            get_mut_2_tuple_2(self.bound),
            *self.prng,
            self.metadata,
            *self.only_shrink,
        );
    }

    #[inline]
    pub unsafe fn call_simd128_domain_3(&self, i: integral_constant<usize>) {
        get_mut_3_tuple(self.this_.inner.p()).mutate_2::<ReversibleMapImplArbitrarySimdClosure, ()>(
            get_mut_3_tuple_2(self.bound),
            *self.prng,
            self.metadata,
            *self.only_shrink,
        );
    }
}

impl AggregateOfImplMutateClosure<AggregateOfImplU8SequenceContainerOfImplBool, TupleI32I32> {
    #[inline]
    pub unsafe fn call_bool_i32(&self, i: integral_constant<usize>) {
        ContainerOfImplBaseU8::mutate::<
            { ContainerOfImplBaseU8::CONTAINER_HAS_MEMORY_DICT },
            { BUF_SIZE_VALUE_MASK_U8_2 },
        >(
            &*get_mut_2::<2, _, _, _, _, SequenceContainerOfImplU8, 224>(self.this_.inner.p()),
            get_mut_2_tuple_2(self.bound),
            *self.prng,
            self.metadata,
            *self.only_shrink,
        );
    }
}

impl AggregateOfImplMutateClosure<AggregateOfImplU8SequenceContainerOfImplI32, TupleI32I32_2> {
    #[inline]
    pub unsafe fn call_i32_tuple(&self, i: integral_constant<usize>) {
        get_mut_0_3(self.this_.inner.p()).mutate(get_mut_0_4(self.bound), *self.prng, self.metadata, *self.only_shrink);
    }

    #[inline]
    pub unsafe fn call_i32_tuple_2(&self, i: integral_constant<usize>) {
        get_mut_1_3(self.this_.inner.p()).mutate(get_mut_1_4(self.bound), *self.prng, self.metadata, *self.only_shrink);
    }
}

impl AggregateOfImplMutateClosure<AggregateOfImplI32, tuple_1<Ptr<i32>>> {
    #[inline]
    pub unsafe fn call_usize(&self, i: integral_constant<usize>) {
        get_mut_in_range_impl(self.this_.inner.p()).mutate(
            get_mut_tuple_ref_2(self.bound),
            *self.prng,
            self.metadata,
            *self.only_shrink,
        );
    }
}

impl AggregateOfImplMutateClosure<AggregateOfImplI32InRangeImplSimd128, TupleCopyableAnyTuple> {
    #[inline]
    pub unsafe fn call_bool_simd128(&self, i: integral_constant<usize>) {
        get_mut_0_tuple_3(self.this_.inner.p()).mutate::<CopyableAny, CopyableAny, CopyableAny, CopyableAny>(
            get_mut_0_tuple_2(self.bound),
            *self.prng,
            self.metadata,
            *self.only_shrink,
        );
    }

    #[inline]
    pub unsafe fn call_bool_simd128_2(&self, i: integral_constant<usize>) {
        get_mut_1_tuple_3(self.this_.inner.p()).mutate(
            get_mut_1_tuple_2(self.bound),
            *self.prng,
            self.metadata,
            *self.only_shrink,
        );
    }
}

impl AggregateOfImplMutateClosure<AggregateOfImplFn, tuple_1<Ptr<TupleCopyableAny>>> {
    #[inline]
    pub unsafe fn call_value(&self, i: integral_constant<usize>) {
        get_mut_fn(self.this_.inner.p()).mutate(
            get_mut_tuple_ref_2(self.bound),
            *self.prng,
            self.metadata,
            *self.only_shrink,
        );
    }
}

impl AggregateOfImplMutateClosure<AggregateOfImplI32Vector, TupleI32Vector> {
    #[inline]
    pub unsafe fn call_i32_vector(&self, i: integral_constant<usize>) {
        get_mut_i32_in_range_impl_1(self.this_.inner.p()).mutate(
            get_mut_1_2(self.bound),
            *self.prng,
            self.metadata,
            *self.only_shrink,
        );
    }
}

impl AggregateOfImplMutateClosure<AggregateOfImplModuleGraphSpec, tuple_1<Ptr<TupleU8ListTupleU8>>> {
    #[inline]
    pub unsafe fn call_yes(&self, i: integral_constant<usize>) {
        get_mut_aggregate_of_impl(self.this_.inner.p()).mutate(
            get_mut_tuple_ref_2(self.bound),
            *self.prng,
            self.metadata,
            *self.only_shrink,
        );
    }
}

impl
    AggregateOfImplMutateClosure<AggregateOfImplI32InRangeImplWasmOpcode, TupleElementOfImplCorpusTypeCopyableAnyTuple>
{
    #[inline]
    pub unsafe fn call_bool_wasm_opcode(&self, i: integral_constant<usize>) {
        get_mut_1_tuple_3(self.this_.inner.p()).mutate(
            get_mut_1_tuple_2(self.bound),
            *self.prng,
            self.metadata,
            *self.only_shrink,
        );
    }
}

impl AggregateOfImplMutateClosureWasmOpcode {
    #[inline]
    pub unsafe fn call_wasm_opcode(&self, i: integral_constant<usize>) {
        get_mut_0_3(self.this_.inner.p()).mutate(get_mut_0_4(self.bound), *self.prng, self.metadata, *self.only_shrink);
    }
}

impl AggregateOfImplMutateClosure<AggregateOfImplWasmOpcode, tuple_2<Ptr<usize>, Ptr<CopyableAny>>> {
    #[inline]
    pub unsafe fn call_float32(&self, i: integral_constant<usize>) {
        get_mut_float32_domain_0(self.this_.inner.p()).mutate(
            get_mut_0_2(self.bound),
            *self.prng,
            self.metadata,
            *self.only_shrink,
        );
    }
}

impl AggregateOfImplMutateClosureFuzzBinopOp {
    #[inline]
    pub unsafe fn call(&self, i: integral_constant<usize>) {
        get_mut_1_tuple_3(self.this_.inner.p()).mutate(
            get_mut_1_tuple_2(self.bound),
            *self.prng,
            self.metadata,
            *self.only_shrink,
        );
    }

    #[inline]
    pub unsafe fn call_fuzz_binop_op(&self, i: integral_constant<usize>) {
        get_mut_2::<2, _, _, _, _, Domain<Simd128>, 160>(self.this_.inner.p())
            .mutate_2::<ReversibleMapImplArbitrarySimdClosure, ()>(
                get_mut_2_tuple_2(self.bound),
                *self.prng,
                self.metadata,
                *self.only_shrink,
            );
    }

    #[inline]
    pub unsafe fn call_fuzz_binop_op_2(&self, i: integral_constant<usize>) {
        get_mut_2::<3, _, _, _, _, FilterImpl<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>, 168>(self.this_.inner.p())
            .mutate(get_mut_3_tuple_2(self.bound), *self.prng, self.metadata, *self.only_shrink);
    }
}

impl
    AggregateOfImplMutateClosure<
        AggregateOfImplWasmOpcodeElementOfImplSimd128,
        TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8,
    >
{
    #[inline]
    pub unsafe fn call_simd128_array(&self, i: integral_constant<usize>) {
        get_mut::<10, _, _, _, _, _, InRangeImpl<i32>, 13720>(self.this_.inner.p()).mutate(
            get_mut_3::<10, _, _, i32, 80>(self.bound),
            *self.prng,
            self.metadata,
            *self.only_shrink,
        );
    }

    #[inline]
    pub unsafe fn call_simd128_array_2(&self, i: integral_constant<usize>) {
        get_mut::<11, _, _, _, _, _, ArbitraryImplBool, 13856>(self.this_.inner.p()).mutate(
            get_mut_3::<11, _, _, bool, 88>(self.bound),
            *self.prng,
            self.metadata,
            *self.only_shrink,
        );
    }

    #[inline]
    pub unsafe fn call_simd128_array_3(&self, i: integral_constant<usize>) {
        get_mut::<3, _, _, _, _, _, AggregateOfImplSimd128DomainSimd128Domain, 240>(self.this_.inner.p())
            .mutate::<CopyableAny, CopyableAny, CopyableAny, CopyableAny>(
                get_mut_3::<3, _, _, tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>, 24>(self.bound),
                *self.prng,
                self.metadata,
                *self.only_shrink,
            );
    }
}

impl
    AggregateOfImplMutateClosure<
        AggregateOfImplWasmOpcodeElementOfImplWasmOpcode,
        TupleElementOfImplCorpusTypeElementOfImplCorpusType,
    >
{
    #[inline]
    pub unsafe fn call_wasm_opcode_element_of_impl(&self, i: integral_constant<usize>) {
        get_mut_5::<4, _, _, _, _, _, _, AggregateOfImplSimd128, 320>(self.this_.inner.p())
            .mutate::<CopyableAny, CopyableAny>(
                get_mut_6::<4, _, _, _, TupleCopyableAnyCopyableAny, 32>(self.bound),
                *self.prng,
                self.metadata,
                *self.only_shrink,
            );
    }

    #[inline]
    pub unsafe fn call_wasm_opcode_element_of_impl_2(&self, i: integral_constant<usize>) {
        get_mut_5::<5, _, _, _, _, _, _, OneOfImplI32, 392>(self.this_.inner.p()).mutate(
            get_mut_6::<
                5,
                _,
                _,
                _,
                variant_3<__traits_2<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>,
                40,
            >(self.bound),
            *self.prng,
            self.metadata,
            *self.only_shrink,
        );
    }

    #[inline]
    pub unsafe fn call_wasm_opcode_element_of_impl_3(&self, i: integral_constant<usize>) {
        get_mut_5::<8, _, _, _, _, _, _, ArbitraryImplBool, 912>(self.this_.inner.p()).mutate(
            get_mut_6::<8, _, _, _, bool, 64>(self.bound),
            *self.prng,
            self.metadata,
            *self.only_shrink,
        );
    }
}

impl AggregateOfImplMutateClosure<AggregateOfImplDriverActionSpec, TupleU8ListTuple> {
    #[inline]
    pub unsafe fn call_source_module_spec(&self, i: integral_constant<usize>) {
        ContainerOfImplBaseU8InRangeImpl::mutate::<(), (), ()>(
            &*get_mut_0_3(self.this_.inner.p()),
            get_mut_0_4(self.bound),
            *self.prng,
            self.metadata,
            *self.only_shrink,
        );
    }

    #[inline]
    pub unsafe fn call_source_module_spec_2(&self, i: integral_constant<usize>) {
        ContainerOfImplBaseSyntheticModuleKind::mutate::<allocator<__list_node<usize>>, (), ()>(
            &*get_mut_1_3(self.this_.inner.p()),
            get_mut_1_4(self.bound),
            *self.prng,
            self.metadata,
            *self.only_shrink,
        );
    }
}

impl AggregateOfImplMutateClosure<AggregateOfImplU8InRangeImplSourceModuleSpec, TupleU8List> {
    #[inline]
    pub unsafe fn call_then_export_spec(&self, i: integral_constant<usize>) {
        get_mut_1_8(self.this_.inner.p()).mutate(
            get_mut_1_11(self.bound),
            *self.prng,
            self.metadata,
            *self.only_shrink,
        );
    }

    #[inline]
    pub unsafe fn call_then_export_spec_2(&self, i: integral_constant<usize>) {
        get_mut_tuple_ref::<2, _, _, _, _, _, InRangeImpl<u8>, 464>(self.this_.inner.p()).mutate(
            get_mut_2_6(self.bound),
            *self.prng,
            self.metadata,
            *self.only_shrink,
        );
    }

    #[inline]
    pub unsafe fn call_then_export_spec_3(&self, i: integral_constant<usize>) {
        get_mut_tuple_ref::<3, _, _, _, _, _, AggregateOfImplU8ArbitraryImpl, 600>(self.this_.inner.p()).mutate(
            get_mut_3_3(self.bound),
            *self.prng,
            self.metadata,
            *self.only_shrink,
        );
    }
}

impl AggregateOfImplMutateClosureU8 {
    #[inline]
    pub unsafe fn call_u8_arbitrary_impl(&self, i: integral_constant<usize>) {
        get_mut_0_tuple_3(self.this_.inner.p()).mutate(
            get_mut_0_tuple_2(self.bound),
            *self.prng,
            self.metadata,
            *self.only_shrink,
        );
    }

    #[inline]
    pub unsafe fn call_u8_arbitrary_impl_2(&self, i: integral_constant<usize>) {
        get_mut_1_tuple_3(self.this_.inner.p()).mutate(
            get_mut_1_tuple_2(self.bound),
            *self.prng,
            self.metadata,
            *self.only_shrink,
        );
    }

    #[inline]
    pub unsafe fn call_u8_arbitrary_impl_3(&self, i: integral_constant<usize>) {
        get_mut_2::<2, _, _, _, _, ElementOfImpl<OpKind>, 160>(self.this_.inner.p()).mutate(
            get_mut_2_tuple_2(self.bound),
            *self.prng,
            self.metadata,
            *self.only_shrink,
        );
    }
}

impl AggregateOfImplMutateClosureThenSettleKind {
    #[inline]
    pub unsafe fn call(&self, i: integral_constant<usize>) {
        get_mut_0_3(self.this_.inner.p()).mutate(get_mut_0_4(self.bound), *self.prng, self.metadata, *self.only_shrink);
    }

    #[inline]
    pub unsafe fn call_then_settle_kind(&self, i: integral_constant<usize>) {
        get_mut_1_3(self.this_.inner.p()).mutate(get_mut_1_4(self.bound), *self.prng, self.metadata, *self.only_shrink);
    }

    #[inline]
    pub unsafe fn call_then_settle_kind_2(&self, i: integral_constant<usize>) {
        get_mut_2_3::<_, _, _, 160>(self.this_.inner.p()).mutate(
            get_mut_2_4(self.bound),
            *self.prng,
            self.metadata,
            *self.only_shrink,
        );
    }
}

impl AggregateOfImplMutateClosure<AggregateOfImplYes, tuple_1<Ptr<TupleElementOfImplCorpusTypeVariantVariant>>> {
    #[inline]
    pub unsafe fn call_constructor_of_closure_one_of_impl(&self, i: integral_constant<usize>) {
        get_mut_aggregate_of_impl(self.this_.inner.p())
            .mutate::<variant_2<8, CopyAssignmentElementOfImplCorpusTypeTuple>, bool>(
                get_mut_tuple_ref_2(self.bound),
                *self.prng,
                self.metadata,
                *self.only_shrink,
            );
    }
}

impl AggregateOfImplMutateClosureConstructorOfClosure {
    #[inline]
    pub unsafe fn call_constructor_of_closure(&self, i: integral_constant<usize>) {
        get_mut_bool_arbitrary_impl_0(self.this_.inner.p()).mutate(
            get_mut_0_2(self.bound),
            *self.prng,
            self.metadata,
            *self.only_shrink,
        );
    }

    #[inline]
    pub unsafe fn call_constructor_of_closure_2(&self, i: integral_constant<usize>) {
        get_mut_bool_arbitrary_impl_1(self.this_.inner.p()).mutate(
            get_mut_1_2(self.bound),
            *self.prng,
            self.metadata,
            *self.only_shrink,
        );
    }
}

impl AggregateOfImplMutateClosure<AggregateOfImpl_2, tuple_1<Ptr<usize>>> {
    #[inline]
    pub unsafe fn call_num_type(&self, i: integral_constant<usize>) {
        get_mut_value_type(self.this_.inner.p()).mutate(
            get_mut_tuple_ref_2(self.bound),
            *self.prng,
            self.metadata,
            *self.only_shrink,
        );
    }
}

impl AggregateOfImplStringStringSequenceContainerOfImpl {
    #[inline]
    pub unsafe fn update_memory_dictionary_string_tuple(
        &self,
        val: Ptr<TupleStringBasicStringString>,
        mut cmp_tables: Ptr<TablesOfRecentCompares>,
    ) {
        // Copy codes from Mutate that does the mutable domain filtering things.
        let size = rt::room!(integral_constant<i32>);
        let mut bound = bind_aggregate_value_13(val, size);
        // Apply UpdateMemoryDictionary to every mutable domain.
        apply_index_update_memory_dictionary_closure_2_4(UpdateMemoryDictionaryClosure::<
            Self,
            tuple_2<Ptr<string>, Ptr<string>>,
        > {
            this_: self.p(),
            bound: bound.p(),
            cmp_tables: cmp_tables.p(),
        });
    }

    #[inline]
    pub unsafe fn get_printer(
        &self,
    ) -> AggregatePrinter<Self, TupleSequenceContainerOfImpl<SequenceContainerOfImplI8InRangeImpl>> {
        AggregatePrinter::<Self, TupleSequenceContainerOfImpl<SequenceContainerOfImplI8InRangeImpl>> {
            domain: self.p(),
            inner: self.inner.p(),
            type_name: get_type_name_if_user_defined_string_tuple(),
        }
    }

    #[inline]
    pub unsafe fn validate_corpus_value(&self, ret: Ptr<Status>, corpus_value: Ptr<TupleStringBasicStringString>) {
        ok_status(ret);
        let _result = rt::guard(ret);
        apply_index_validate_corpus_value_closure_2_4(AggregateOfImplValidateCorpusValueClosure::<
            Self,
            TupleStringBasicStringString,
        > {
            result: ret,
            this_: self.p(),
            corpus_value,
        });
        core::mem::forget(_result);
    }
}

impl AggregateOfImplDriverActionSpec {
    #[inline]
    pub unsafe fn update_memory_dictionary_module_graph_spec(
        &self,
        val: Ptr<TupleU8ListTupleU8>,
        mut cmp_tables: Ptr<TablesOfRecentCompares>,
    ) {
        // Copy codes from Mutate that does the mutable domain filtering things.
        let size = rt::room!(integral_constant<i32>);
        let mut bound = bind_aggregate_value_18(val, size);
        // Apply UpdateMemoryDictionary to every mutable domain.
        apply_index(UpdateMemoryDictionaryClosure::<Self, TupleU8ListTuple> {
            this_: self.p(),
            bound: bound.p(),
            cmp_tables: cmp_tables.p(),
        });
    }

    #[inline]
    pub unsafe fn get_printer(&self) -> AggregatePrinterModuleGraphSpec {
        AggregatePrinterModuleGraphSpec {
            domain: self.p(),
            inner: self.inner.p(),
            type_name: get_type_name_if_user_defined_module_graph_spec(),
        }
    }
}

impl UpdateMemoryDictionaryClosureI32 {
    #[inline]
    pub unsafe fn call_with_4_args(
        &self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
        i_4: integral_constant<usize>,
    ) {
        get_mut_0_tuple_3(self.this_.inner.p())
            .update_memory_dictionary(get_mut_0_tuple_2(self.bound), *self.cmp_tables);
        get_mut_1_tuple_3(self.this_.inner.p())
            .update_memory_dictionary(get_mut_1_tuple_2(self.bound), *self.cmp_tables);
        get_mut_2::<2, _, _, _, _, ArbitraryImpl<i32>, 224>(self.this_.inner.p())
            .update_memory_dictionary(get_mut_2_tuple_2(self.bound), *self.cmp_tables);
        get_mut_2::<3, _, _, _, _, ArbitraryImpl<i32>, 336>(self.this_.inner.p())
            .update_memory_dictionary(get_mut_3_tuple_2(self.bound), *self.cmp_tables);
    }
}

impl UpdateMemoryDictionaryClosure<AggregateOfImplU8InRangeImplU8, tuple_16<Ptr<u8>>> {
    #[inline]
    pub unsafe fn call_with_16_args(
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
        i_10: integral_constant<usize>,
        i_11: integral_constant<usize>,
        i_12: integral_constant<usize>,
        i_13: integral_constant<usize>,
        i_14: integral_constant<usize>,
        i_15: integral_constant<usize>,
        i_16: integral_constant<usize>,
    ) {
        get_mut_u8_in_range_impl_0(self.this_.inner.p())
            .update_memory_dictionary::<u8, _, _>(get_mut_0_8(self.bound), *self.cmp_tables);
        get_mut_u8_in_range_impl_1(self.this_.inner.p())
            .update_memory_dictionary::<u8, _, _>(get_mut_1_7(self.bound), *self.cmp_tables);
        get_mut_u8_in_range_impl::<2, 272>(self.this_.inner.p())
            .update_memory_dictionary::<u8, _, _>(get_mut_7::<2, 16>(self.bound), *self.cmp_tables);
        get_mut_u8_in_range_impl::<3, 408>(self.this_.inner.p())
            .update_memory_dictionary::<u8, _, _>(get_mut_7::<3, 24>(self.bound), *self.cmp_tables);
        get_mut_u8_in_range_impl::<4, 544>(self.this_.inner.p())
            .update_memory_dictionary::<u8, _, _>(get_mut_7::<4, 32>(self.bound), *self.cmp_tables);
        get_mut_u8_in_range_impl::<5, 680>(self.this_.inner.p())
            .update_memory_dictionary::<u8, _, _>(get_mut_7::<5, 40>(self.bound), *self.cmp_tables);
        get_mut_u8_in_range_impl::<6, 816>(self.this_.inner.p())
            .update_memory_dictionary::<u8, _, _>(get_mut_7::<6, 48>(self.bound), *self.cmp_tables);
        get_mut_u8_in_range_impl::<7, 952>(self.this_.inner.p())
            .update_memory_dictionary::<u8, _, _>(get_mut_7::<7, 56>(self.bound), *self.cmp_tables);
        get_mut_u8_in_range_impl::<8, 1088>(self.this_.inner.p())
            .update_memory_dictionary::<u8, _, _>(get_mut_7::<8, 64>(self.bound), *self.cmp_tables);
        get_mut_u8_in_range_impl::<9, 1224>(self.this_.inner.p())
            .update_memory_dictionary::<u8, _, _>(get_mut_7::<9, 72>(self.bound), *self.cmp_tables);
        get_mut_u8_in_range_impl::<10, 1360>(self.this_.inner.p())
            .update_memory_dictionary::<u8, _, _>(get_mut_7::<10, 80>(self.bound), *self.cmp_tables);
        get_mut_u8_in_range_impl::<11, 1496>(self.this_.inner.p())
            .update_memory_dictionary::<u8, _, _>(get_mut_7::<11, 88>(self.bound), *self.cmp_tables);
        get_mut_u8_in_range_impl::<12, 1632>(self.this_.inner.p())
            .update_memory_dictionary::<u8, _, _>(get_mut_7::<12, 96>(self.bound), *self.cmp_tables);
        get_mut_u8_in_range_impl::<13, 1768>(self.this_.inner.p())
            .update_memory_dictionary::<u8, _, _>(get_mut_7::<13, 104>(self.bound), *self.cmp_tables);
        get_mut_u8_in_range_impl::<14, 1904>(self.this_.inner.p())
            .update_memory_dictionary::<u8, _, _>(get_mut_7::<14, 112>(self.bound), *self.cmp_tables);
        get_mut_u8_in_range_impl::<15, 2040>(self.this_.inner.p())
            .update_memory_dictionary::<u8, _, _>(get_mut_7::<15, 120>(self.bound), *self.cmp_tables);
    }
}

impl UpdateMemoryDictionaryClosure<AggregateOfImplSimd128, tuple_2<Ptr<CopyableAny>, Ptr<CopyableAny>>> {
    #[inline]
    pub unsafe fn call_with_2_args_simd128(&self, i: integral_constant<usize>, i_2: integral_constant<usize>) {
        get_mut_simd128_0(self.this_.inner.p()).update_memory_dictionary::<ArbitrarySimdClosure, ArbitrarySimdClosure_2, AggregateOfImplI32ArbitraryImpl, TupleArray<array<i32, 4>>, TupleAggregateOfImpl<AggregateOfImplI32ArbitraryImpl>>(get_mut_0_2(self.bound), *self.cmp_tables);
        get_mut_simd128_1(self.this_.inner.p()).update_memory_dictionary::<ArbitrarySimdClosure, ArbitrarySimdClosure_2, AggregateOfImplI32ArbitraryImpl, TupleArray<array<i32, 4>>, TupleAggregateOfImpl<AggregateOfImplI32ArbitraryImpl>>(get_mut_1_2(self.bound), *self.cmp_tables);
    }
}

impl UpdateMemoryDictionaryClosureSimd128 {
    #[inline]
    pub unsafe fn call_with_3_args(
        &self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) {
        get_mut_0(self.this_.inner.p()).update_memory_dictionary::<ArbitrarySimdClosure, ArbitrarySimdClosure_2, AggregateOfImplI32ArbitraryImpl, TupleArray<array<i32, 4>>, TupleAggregateOfImpl<AggregateOfImplI32ArbitraryImpl>>(get_mut_0_4(self.bound), *self.cmp_tables);
        get_mut_1(self.this_.inner.p()).update_memory_dictionary::<ArbitrarySimdClosure, ArbitrarySimdClosure_2, AggregateOfImplI32ArbitraryImpl, TupleArray<array<i32, 4>>, TupleAggregateOfImpl<AggregateOfImplI32ArbitraryImpl>>(get_mut_1_4(self.bound), *self.cmp_tables);
        get_mut_2_2(self.this_.inner.p()).update_memory_dictionary::<ArbitrarySimdClosure, ArbitrarySimdClosure_2, AggregateOfImplI32ArbitraryImpl, TupleArray<array<i32, 4>>, TupleAggregateOfImpl<AggregateOfImplI32ArbitraryImpl>>(get_mut_2_4(self.bound), *self.cmp_tables);
    }
}

impl UpdateMemoryDictionaryClosureSimd128Domain {
    #[inline]
    pub unsafe fn call_with_4_args(
        &self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
        i_4: integral_constant<usize>,
    ) {
        get_mut_0_tuple(self.this_.inner.p()).update_memory_dictionary::<ArbitrarySimdClosure, ArbitrarySimdClosure_2, AggregateOfImplI32ArbitraryImpl, TupleArray<array<i32, 4>>, TupleAggregateOfImpl<AggregateOfImplI32ArbitraryImpl>>(get_mut_0_tuple_2(self.bound), *self.cmp_tables);
        get_mut_1_tuple(self.this_.inner.p()).update_memory_dictionary::<ArbitrarySimdClosure, ArbitrarySimdClosure_2, AggregateOfImplI32ArbitraryImpl, TupleArray<array<i32, 4>>, TupleAggregateOfImpl<AggregateOfImplI32ArbitraryImpl>>(get_mut_1_tuple_2(self.bound), *self.cmp_tables);
        get_mut_2_tuple(self.this_.inner.p()).update_memory_dictionary::<ArbitrarySimdClosure, ArbitrarySimdClosure_2, AggregateOfImplI32ArbitraryImpl, TupleArray<array<i32, 4>>, TupleAggregateOfImpl<AggregateOfImplI32ArbitraryImpl>>(get_mut_2_tuple_2(self.bound), *self.cmp_tables);
        get_mut_3_tuple(self.this_.inner.p()).update_memory_dictionary::<ArbitrarySimdClosure, ArbitrarySimdClosure_2, AggregateOfImplI32ArbitraryImpl, TupleArray<array<i32, 4>>, TupleAggregateOfImpl<AggregateOfImplI32ArbitraryImpl>>(get_mut_3_tuple_2(self.bound), *self.cmp_tables);
    }
}

impl UpdateMemoryDictionaryClosure<AggregateOfImplStringValue, tuple_2<Ptr<string>, Ptr<CopyableAny>>> {
    #[inline]
    pub unsafe fn call_with_2_args_string_pair(&self, i: integral_constant<usize>, i_2: integral_constant<usize>) {
        ContainerOfImplBaseI8CharTraits::update_memory_dictionary(
            &*get_mut_value_0(self.this_.inner.p()),
            get_mut_0_2(self.bound),
            *self.cmp_tables,
        );
        get_mut_value_1(self.this_.inner.p()).update_memory_dictionary_2(get_mut_1_2(self.bound), *self.cmp_tables);
    }
}

impl UpdateMemoryDictionaryClosure<AggregateOfImplU8SequenceContainerOfImplBool, TupleI32I32> {
    #[inline]
    pub unsafe fn call_with_4_args(
        &self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
        i_4: integral_constant<usize>,
    ) {
        get_mut_0_tuple_3(self.this_.inner.p())
            .update_memory_dictionary(get_mut_0_tuple_2(self.bound), *self.cmp_tables);
        get_mut_1_tuple_3(self.this_.inner.p())
            .update_memory_dictionary(get_mut_1_tuple_2(self.bound), *self.cmp_tables);
        ContainerOfImplBaseU8::update_memory_dictionary(
            &*get_mut_2::<2, _, _, _, _, SequenceContainerOfImplU8, 224>(self.this_.inner.p()),
            get_mut_2_tuple_2(self.bound),
            *self.cmp_tables,
        );
    }
}

impl UpdateMemoryDictionaryClosure<AggregateOfImplU8SequenceContainerOfImplI32, TupleI32I32_2> {
    #[inline]
    pub unsafe fn call_with_3_args(
        &self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) {
        get_mut_0_3(self.this_.inner.p()).update_memory_dictionary(get_mut_0_4(self.bound), *self.cmp_tables);
        get_mut_1_3(self.this_.inner.p()).update_memory_dictionary(get_mut_1_4(self.bound), *self.cmp_tables);
        ContainerOfImplBaseU8::update_memory_dictionary(
            &*get_mut_2_3::<_, _, _, 224>(self.this_.inner.p()),
            get_mut_2_4(self.bound),
            *self.cmp_tables,
        );
    }
}

impl UpdateMemoryDictionaryClosure<AggregateOfImplI32, tuple_1<Ptr<i32>>> {
    #[inline]
    pub unsafe fn call_with_arg(&self, i: integral_constant<usize>) {
        get_mut_in_range_impl(self.this_.inner.p())
            .update_memory_dictionary::<u32, _, _>(get_mut_tuple_ref_2(self.bound), *self.cmp_tables);
    }
}

impl UpdateMemoryDictionaryClosure<AggregateOfImplI32InRangeImplSimd128, TupleCopyableAnyTuple> {
    #[inline]
    pub unsafe fn call_with_4_args(
        &self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
        i_4: integral_constant<usize>,
    ) {
        get_mut_0_tuple_3(self.this_.inner.p())
            .update_memory_dictionary::<CopyableAny, CopyableAny, CopyableAny, CopyableAny>(
                get_mut_0_tuple_2(self.bound),
                *self.cmp_tables,
            );
        get_mut_1_tuple_3(self.this_.inner.p())
            .update_memory_dictionary_2(get_mut_1_tuple_2(self.bound), *self.cmp_tables);
        get_mut_2::<2, _, _, _, _, InRangeImpl<i32>, 96>(self.this_.inner.p())
            .update_memory_dictionary::<u32, _, _>(get_mut_2_tuple_2(self.bound), *self.cmp_tables);
    }
}

impl
    UpdateMemoryDictionaryClosure<AggregateOfImplStringStringSequenceContainerOfImpl, tuple_2<Ptr<string>, Ptr<string>>>
{
    #[inline]
    pub unsafe fn call_with_2_args_string_tuple(&self, i: integral_constant<usize>, i_2: integral_constant<usize>) {
        ContainerOfImplBaseI8Allocator::update_memory_dictionary(
            &*get_mut_sequence_container_of_impl_0(self.this_.inner.p()),
            get_mut_0_2(self.bound),
            *self.cmp_tables,
        );
        ContainerOfImplBaseI8Allocator::update_memory_dictionary(
            &*get_mut_sequence_container_of_impl_1(self.this_.inner.p()),
            get_mut_1_2(self.bound),
            *self.cmp_tables,
        );
    }
}

impl UpdateMemoryDictionaryClosure<AggregateOfImplStringStringBasicString, tuple_1<Ptr<string>>> {
    #[inline]
    pub unsafe fn call_with_arg(&self, i: integral_constant<usize>) {
        ContainerOfImplBaseI8CharTraits::update_memory_dictionary(
            &*get_mut_string_arbitrary_impl(self.this_.inner.p()),
            get_mut_tuple_ref_2(self.bound),
            *self.cmp_tables,
        );
    }
}

impl UpdateMemoryDictionaryClosure<AggregateOfImplI32Vector, TupleI32Vector> {
    #[inline]
    pub unsafe fn call_with_2_args_i32(&self, i: integral_constant<usize>, i_2: integral_constant<usize>) {
        ContainerOfImplBaseI32::update_memory_dictionary(
            &*get_mut_i32_in_range_impl_0(self.this_.inner.p()),
            get_mut_0_2(self.bound),
            *self.cmp_tables,
        );
        get_mut_i32_in_range_impl_1(self.this_.inner.p())
            .update_memory_dictionary::<u32, _, _>(get_mut_1_2(self.bound), *self.cmp_tables);
    }
}

impl UpdateMemoryDictionaryClosure<AggregateOfImplModuleGraphSpec, tuple_1<Ptr<TupleU8ListTupleU8>>> {
    #[inline]
    pub unsafe fn call_with_arg(&self, i: integral_constant<usize>) {
        get_mut_aggregate_of_impl(self.this_.inner.p())
            .update_memory_dictionary_module_graph_spec(get_mut_tuple_ref_2(self.bound), *self.cmp_tables);
    }
}

impl
    UpdateMemoryDictionaryClosure<AggregateOfImplI32InRangeImplWasmOpcode, TupleElementOfImplCorpusTypeCopyableAnyTuple>
{
    #[inline]
    pub unsafe fn call_with_4_args(
        &self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
        i_4: integral_constant<usize>,
    ) {
        get_mut_1_tuple_3(self.this_.inner.p())
            .update_memory_dictionary(get_mut_1_tuple_2(self.bound), *self.cmp_tables);
        get_mut_2::<2, _, _, _, _, InRangeImpl<i32>, 160>(self.this_.inner.p())
            .update_memory_dictionary::<u32, _, _>(get_mut_2_tuple_2(self.bound), *self.cmp_tables);
    }
}

impl UpdateMemoryDictionaryClosureWasmOpcode {
    #[inline]
    pub unsafe fn call_with_3_args(
        &self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) {
        get_mut_1_3(self.this_.inner.p()).update_memory_dictionary::<ArbitraryFloat32Closure, ArbitraryFloat32Closure_2, ArbitraryImpl<u32>, tuple_1_4, TupleU32ArbitraryImpl>(get_mut_1_4(self.bound), *self.cmp_tables);
        get_mut_2_3::<_, _, _, 88>(self.this_.inner.p()).update_memory_dictionary::<ArbitraryFloat32Closure, ArbitraryFloat32Closure_2, ArbitraryImpl<u32>, tuple_1_4, TupleU32ArbitraryImpl>(get_mut_2_4(self.bound), *self.cmp_tables);
    }
}

impl UpdateMemoryDictionaryClosure<AggregateOfImplWasmOpcode, tuple_2<Ptr<usize>, Ptr<CopyableAny>>> {
    #[inline]
    pub unsafe fn call_with_2_args_wasm_opcode(&self, i: integral_constant<usize>, i_2: integral_constant<usize>) {
        get_mut_float32_domain_1(self.this_.inner.p()).update_memory_dictionary::<ArbitraryFloat32Closure, ArbitraryFloat32Closure_2, ArbitraryImpl<u32>, tuple_1_4, TupleU32ArbitraryImpl>(get_mut_1_2(self.bound), *self.cmp_tables);
    }
}

impl UpdateMemoryDictionaryClosureFuzzBinopOp {
    #[inline]
    pub unsafe fn call_with_4_args(
        &self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
        i_4: integral_constant<usize>,
    ) {
        get_mut_2::<2, _, _, _, _, Domain<Simd128>, 160>(self.this_.inner.p()).update_memory_dictionary::<ArbitrarySimdClosure, ArbitrarySimdClosure_2, AggregateOfImplI32ArbitraryImpl, TupleArray<array<i32, 4>>, TupleAggregateOfImpl<AggregateOfImplI32ArbitraryImpl>>(get_mut_2_tuple_2(self.bound), *self.cmp_tables);
    }
}

impl
    UpdateMemoryDictionaryClosure<
        AggregateOfImplWasmOpcodeElementOfImplSimd128,
        TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8,
    >
{
    #[inline]
    pub unsafe fn call_with_12_args(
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
        i_10: integral_constant<usize>,
        i_11: integral_constant<usize>,
        i_12: integral_constant<usize>,
    ) {
        get_mut::<3, _, _, _, _, _, AggregateOfImplSimd128DomainSimd128Domain, 240>(self.this_.inner.p())
            .update_memory_dictionary::<CopyableAny, CopyableAny, CopyableAny, CopyableAny>(
                get_mut_3::<3, _, _, tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>, 24>(self.bound),
                *self.cmp_tables,
            );
        get_mut::<4, _, _, _, _, _, AggregateOfImplU8InRangeImplU8, 328>(self.this_.inner.p())
            .update_memory_dictionary(get_mut_3::<4, _, _, array<u8, 16>, 32>(self.bound), *self.cmp_tables);
        get_mut::<5, _, _, _, _, _, AggregateOfImplU8InRangeImplU8, 2560>(self.this_.inner.p())
            .update_memory_dictionary(get_mut_3::<5, _, _, array<u8, 16>, 40>(self.bound), *self.cmp_tables);
        get_mut::<6, _, _, _, _, _, AggregateOfImplU8InRangeImplU8, 4792>(self.this_.inner.p())
            .update_memory_dictionary(get_mut_3::<6, _, _, array<u8, 16>, 48>(self.bound), *self.cmp_tables);
        get_mut::<7, _, _, _, _, _, AggregateOfImplU8InRangeImplU8, 7024>(self.this_.inner.p())
            .update_memory_dictionary(get_mut_3::<7, _, _, array<u8, 16>, 56>(self.bound), *self.cmp_tables);
        get_mut::<8, _, _, _, _, _, AggregateOfImplU8InRangeImplU8, 9256>(self.this_.inner.p())
            .update_memory_dictionary(get_mut_3::<8, _, _, array<u8, 16>, 64>(self.bound), *self.cmp_tables);
        get_mut::<9, _, _, _, _, _, AggregateOfImplU8InRangeImplU8, 11488>(self.this_.inner.p())
            .update_memory_dictionary(get_mut_3::<9, _, _, array<u8, 16>, 72>(self.bound), *self.cmp_tables);
        get_mut::<10, _, _, _, _, _, InRangeImpl<i32>, 13720>(self.this_.inner.p())
            .update_memory_dictionary::<u32, _, _>(get_mut_3::<10, _, _, i32, 80>(self.bound), *self.cmp_tables);
    }
}

impl
    UpdateMemoryDictionaryClosure<
        AggregateOfImplWasmOpcodeElementOfImplWasmOpcode,
        TupleElementOfImplCorpusTypeElementOfImplCorpusType,
    >
{
    #[inline]
    pub unsafe fn call_with_9_args(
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
        get_mut_5::<4, _, _, _, _, _, _, AggregateOfImplSimd128, 320>(self.this_.inner.p())
            .update_memory_dictionary_simd128(
                get_mut_6::<4, _, _, _, TupleCopyableAnyCopyableAny, 32>(self.bound),
                *self.cmp_tables,
            );
        get_mut_5::<6, _, _, _, _, _, _, InRangeImpl<u8>, 640>(self.this_.inner.p())
            .update_memory_dictionary::<u8, _, _>(get_mut_6::<6, _, _, _, u8, 48>(self.bound), *self.cmp_tables);
        get_mut_5::<7, _, _, _, _, _, _, InRangeImpl<i32>, 776>(self.this_.inner.p())
            .update_memory_dictionary::<u32, _, _>(get_mut_6::<7, _, _, _, i32, 56>(self.bound), *self.cmp_tables);
    }
}

impl UpdateMemoryDictionaryClosure<AggregateOfImplU8InRangeImplSourceModuleSpec, TupleU8List> {
    #[inline]
    pub unsafe fn call_with_5_args(
        &self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
        i_4: integral_constant<usize>,
        i_5: integral_constant<usize>,
    ) {
        get_mut_tuple_ref::<2, _, _, _, _, _, InRangeImpl<u8>, 464>(self.this_.inner.p())
            .update_memory_dictionary::<u8, _, _>(get_mut_2_6(self.bound), *self.cmp_tables);
        get_mut_tuple_ref::<3, _, _, _, _, _, AggregateOfImplU8ArbitraryImpl, 600>(self.this_.inner.p())
            .update_memory_dictionary(get_mut_3_3(self.bound), *self.cmp_tables);
    }
}

impl UpdateMemoryDictionaryClosureU8 {
    #[inline]
    pub unsafe fn call_with_4_args(
        &self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
        i_4: integral_constant<usize>,
    ) {
        get_mut_2::<3, _, _, _, _, ArbitraryImpl<u8>, 240>(self.this_.inner.p())
            .update_memory_dictionary(get_mut_3_tuple_2(self.bound), *self.cmp_tables);
    }
}

impl UpdateMemoryDictionaryClosureThenSettleKind {
    #[inline]
    pub unsafe fn call_with_3_args(
        &self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) {
        get_mut_2_3::<_, _, _, 160>(self.this_.inner.p())
            .update_memory_dictionary(get_mut_2_4(self.bound), *self.cmp_tables);
    }
}

impl UpdateMemoryDictionaryClosure<AggregateOfImplYes, tuple_1<Ptr<TupleElementOfImplCorpusTypeVariantVariant>>> {
    #[inline]
    pub unsafe fn call_with_arg(&self, i: integral_constant<usize>) {
        get_mut_aggregate_of_impl(self.this_.inner.p())
            .update_memory_dictionary::<variant_2<8, CopyAssignmentElementOfImplCorpusTypeTuple>, bool>(
                get_mut_tuple_ref_2(self.bound),
                *self.cmp_tables,
            );
    }
}

impl AggregateOfImplSimd128DomainSimd128 {
    #[inline]
    pub unsafe fn get_printer(&self) -> AggregatePrinter<Self, TupleSimd128DomainDomain> {
        AggregatePrinter::<Self, TupleSimd128DomainDomain> {
            domain: self.p(),
            inner: self.inner.p(),
            type_name: get_type_name_if_user_defined_simd128_2(),
        }
    }
}

impl AggregateOfImplSimd128DomainSimd128Domain {
    #[inline]
    pub unsafe fn get_printer(&self) -> AggregatePrinter<Self, TupleSimd128DomainDomainDomain> {
        AggregatePrinter::<Self, TupleSimd128DomainDomainDomain> {
            domain: self.p(),
            inner: self.inner.p(),
            type_name: get_type_name_if_user_defined_simd128_3(),
        }
    }
}

impl AggregateOfImplU8SequenceContainerOfImplBool {
    #[inline]
    pub unsafe fn get_printer(&self) -> AggregatePrinter<Self, TupleI32ArbitraryImplBool> {
        AggregatePrinter::<Self, TupleI32ArbitraryImplBool> {
            domain: self.p(),
            inner: self.inner.p(),
            type_name: get_type_name_if_user_defined_i32_tuple(),
        }
    }

    #[inline]
    pub unsafe fn get_value_i32_tuple(&self, ret: Ptr<TupleI32I32U8Allocator>, value: Ptr<TupleI32I32U8Allocator>) {
        *ret.m() = TupleI32I32U8Allocator::new_copy(value);
    }

    #[inline]
    pub unsafe fn from_value_i32_tuple(&self, ret: Ptr<OptionalI32TupleBool>, value: Ptr<TupleI32I32U8Allocator>) {
        *ret.m() = OptionalI32TupleBool::from_value_2(value);
    }

    #[inline]
    pub unsafe fn parse_corpus_i32_tuple(&self, ret: Ptr<OptionalI32TupleBool>, obj: Ptr<IRObject>) {
        obj.to_corpus_tuple::<_, 4, _>(ret);
    }
}

impl AggregateOfImplU8SequenceContainerOfImplI32 {
    #[inline]
    pub unsafe fn get_printer(&self) -> AggregatePrinter<Self, TupleI32ArbitraryImplI32> {
        AggregatePrinter::<Self, TupleI32ArbitraryImplI32> {
            domain: self.p(),
            inner: self.inner.p(),
            type_name: get_type_name_if_user_defined_i32_tuple_2(),
        }
    }

    #[inline]
    pub unsafe fn get_value_i32(&self, ret: Ptr<TupleI32I32U8>, value: Ptr<TupleI32I32U8>) {
        *ret.m() = TupleI32I32U8::new_copy(value);
    }

    #[inline]
    pub unsafe fn from_value_i32(&self, ret: Ptr<OptionalI32TupleU8>, value: Ptr<TupleI32I32U8>) {
        *ret.m() = OptionalI32TupleU8::from_value_3(value);
    }

    #[inline]
    pub unsafe fn parse_corpus_i32(&self, ret: Ptr<OptionalI32TupleU8>, obj: Ptr<IRObject>) {
        obj.to_corpus_tuple::<_, 3, _>(ret);
    }

    #[inline]
    pub unsafe fn serialize_corpus_i32(&self, ret: Ptr<IRObject>, v: Ptr<TupleI32I32U8>) {
        IRObject::from_corpus_2(ret, v);
    }
}

impl AggregateOfImplI32InRangeImplSimd128 {
    #[inline]
    pub unsafe fn get_printer(&self) -> AggregatePrinter<Self, TupleSimd128AggregateOfImpl> {
        AggregatePrinter::<Self, TupleSimd128AggregateOfImpl> {
            domain: self.p(),
            inner: self.inner.p(),
            type_name: get_type_name_if_user_defined_simd128_tuple(),
        }
    }
}

impl AggregateOfImplU8Domain {
    #[inline]
    pub unsafe fn get_printer(&self) -> AggregatePrinter<Self, TuplePatternNodeU8> {
        AggregatePrinter::<Self, TuplePatternNodeU8> {
            domain: self.p(),
            inner: self.inner.p(),
            type_name: get_type_name_if_user_defined_string_tuple_2(),
        }
    }
}

impl AggregateOfImplU16 {
    #[inline]
    pub unsafe fn get_printer(&self) -> AggregatePrinter<Self, TuplePatternNodeU16> {
        AggregatePrinter::<Self, TuplePatternNodeU16> {
            domain: self.p(),
            inner: self.inner.p(),
            type_name: get_type_name_if_user_defined_string_tuple_3(),
        }
    }
}

impl AggregateOfImplModule {
    #[inline]
    pub unsafe fn get_printer(&self) -> AggregatePrinter<Self, TupleVector<SequenceContainerOfImplModule>> {
        AggregatePrinter::<Self, TupleVector<SequenceContainerOfImplModule>> {
            domain: self.p(),
            inner: self.inner.p(),
            type_name: get_type_name_if_user_defined_module_vector(),
        }
    }

    #[inline]
    pub unsafe fn validate_corpus_value(
        &self,
        ret: Ptr<Status>,
        corpus_value: Ptr<TupleList<list<CopyableAny, allocator<CopyableAny>>>>,
    ) {
        ok_status(ret);
        let _result = rt::guard(ret);
        apply_index_validate_corpus_value_closure_1_5(AggregateOfImplValidateCorpusValueClosureModule {
            result: ret,
            this_: self.p(),
            corpus_value,
        });
        core::mem::forget(_result);
    }
}

impl AggregateOfImplI32InRangeImplWasmOpcode {
    #[inline]
    pub unsafe fn get_printer(&self) -> AggregatePrinter<Self, TupleWasmOpcodeElementOfImplBool> {
        AggregatePrinter::<Self, TupleWasmOpcodeElementOfImplBool> {
            domain: self.p(),
            inner: self.inner.p(),
            type_name: get_type_name_if_user_defined_wasm_opcode(),
        }
    }
}

impl AggregateOfImplFloat32 {
    #[inline]
    pub unsafe fn get_printer(&self) -> AggregatePrinter<Self, TupleWasmOpcodeElementOfImplWasmOpcode> {
        AggregatePrinter::<Self, TupleWasmOpcodeElementOfImplWasmOpcode> {
            domain: self.p(),
            inner: self.inner.p(),
            type_name: get_type_name_if_user_defined_wasm_opcode_2(),
        }
    }
}

impl AggregateOfImplSimd128DomainFuzzBinopOp {
    #[inline]
    pub unsafe fn get_printer(&self) -> AggregatePrinter<Self, TupleWasmOpcodeElementOfImplFuzzBinopOp> {
        AggregatePrinter::<Self, TupleWasmOpcodeElementOfImplFuzzBinopOp> {
            domain: self.p(),
            inner: self.inner.p(),
            type_name: get_type_name_if_user_defined_wasm_opcode_4(),
        }
    }

    #[inline]
    pub unsafe fn get_value_wasm_opcode(
        &self,
        ret: Ptr<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>,
        value: Ptr<tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, CopyableAny, CopyableAny>>,
    ) {
        apply_index_4_2(ret, AggregateOfImplGetValueClosureWasmOpcode { this_: self.p(), value });
    }
}

impl AggregateOfImplValType {
    #[inline]
    pub unsafe fn get_printer(
        &self,
    ) -> AggregatePrinter<Self, TupleSequenceContainerOfImpl<SequenceContainerOfImplConstructorOfClosureValType>> {
        AggregatePrinter::<Self, TupleSequenceContainerOfImpl<SequenceContainerOfImplConstructorOfClosureValType>> {
            domain: self.p(),
            inner: self.inner.p(),
            type_name: get_type_name_if_user_defined_function_type(),
        }
    }

    #[inline]
    pub unsafe fn validate_corpus_value(
        &self,
        ret: Ptr<Status>,
        corpus_value: Ptr<
            TupleListList<list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>>,
        >,
    ) {
        ok_status(ret);
        let _result = rt::guard(ret);
        apply_index_validate_corpus_value_closure_2_9(AggregateOfImplValidateCorpusValueClosureConstructorOfClosure {
            result: ret,
            this_: self.p(),
            corpus_value,
        });
        core::mem::forget(_result);
    }
}

impl AggregateOfImplRecursionGroup {
    #[inline]
    pub unsafe fn get_printer(&self) -> AggregatePrinter<Self, TupleVector<SequenceContainerOfImplRecursionGroup>> {
        AggregatePrinter::<Self, TupleVector<SequenceContainerOfImplRecursionGroup>> {
            domain: self.p(),
            inner: self.inner.p(),
            type_name: get_type_name_if_user_defined_module(),
        }
    }

    #[inline]
    pub unsafe fn validate_corpus_value(
        &self,
        ret: Ptr<Status>,
        corpus_value: Ptr<TupleList<list<VariantVariant, allocator<VariantVariant>>>>,
    ) {
        ok_status(ret);
        let _result = rt::guard(ret);
        apply_index_validate_corpus_value_closure_1_9(AggregateOfImplValidateCorpusValueClosureRecursionGroup {
            result: ret,
            this_: self.p(),
            corpus_value,
        });
        core::mem::forget(_result);
    }
}

impl AggregateOfImplFieldType {
    #[inline]
    pub unsafe fn get_printer(&self) -> AggregatePrinter<Self, TupleVector<SequenceContainerOfImplFieldType>> {
        AggregatePrinter::<Self, TupleVector<SequenceContainerOfImplFieldType>> {
            domain: self.p(),
            inner: self.inner.p(),
            type_name: get_type_name_if_user_defined_struct_type(),
        }
    }

    #[inline]
    pub unsafe fn validate_corpus_value(
        &self,
        ret: Ptr<Status>,
        corpus_value: Ptr<
            TupleList<
                list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>,
            >,
        >,
    ) {
        ok_status(ret);
        let _result = rt::guard(ret);
        apply_index_validate_corpus_value_closure_1_7(AggregateOfImplValidateCorpusValueClosureFieldType {
            result: ret,
            this_: self.p(),
            corpus_value,
        });
        core::mem::forget(_result);
    }
}

impl AggregateOfImplGetValueClosure<AggregateOfImplSimd128, TupleCopyableAnyCopyableAny> {
    #[inline]
    pub unsafe fn call(&self, i: integral_constant<usize>, i_2: integral_constant<usize>) -> array<Simd128, 2> {
        array::<Simd128, 2> {
            __elems: [
                get_copy_simd128_0(self.this_.inner.p()).get_value::<ReversibleMapImplArbitrarySimdClosure>(
                    get_copy_copyable_any_copyable_any_0(self.value),
                ),
                get_copy_simd128_1(self.this_.inner.p()).get_value::<ReversibleMapImplArbitrarySimdClosure>(
                    get_copy_copyable_any_copyable_any_1(self.value),
                ),
            ],
        }
    }
}

impl AggregateOfImplGetValueClosureSimd128 {
    #[inline]
    pub unsafe fn call(
        &self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) -> array<Simd128, 3> {
        array::<Simd128, 3> {
            __elems: [
                get_copy_0_tuple(self.this_.inner.p())
                    .get_value::<ReversibleMapImplArbitrarySimdClosure>(get_copy_0_tuple(self.value)),
                get_copy_1_tuple(self.this_.inner.p())
                    .get_value::<ReversibleMapImplArbitrarySimdClosure>(get_copy_1_tuple(self.value)),
                get_copy_2_2(self.this_.inner.p())
                    .get_value::<ReversibleMapImplArbitrarySimdClosure>(get_copy_2_2(self.value)),
            ],
        }
    }
}

impl AggregateOfImplGetValueClosure4 {
    #[inline]
    pub unsafe fn call(
        &self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
        i_4: integral_constant<usize>,
    ) -> array<Simd128, 4> {
        array::<Simd128, 4> {
            __elems: [
                get_copy_0_2(self.this_.inner.p())
                    .get_value::<ReversibleMapImplArbitrarySimdClosure>(get_copy_0_2(self.value)),
                get_copy_1_2(self.this_.inner.p())
                    .get_value::<ReversibleMapImplArbitrarySimdClosure>(get_copy_1_2(self.value)),
                get_copy_2_tuple(self.this_.inner.p())
                    .get_value::<ReversibleMapImplArbitrarySimdClosure>(get_copy_2_tuple(self.value)),
                get_copy_3_2(self.this_.inner.p())
                    .get_value::<ReversibleMapImplArbitrarySimdClosure>(get_copy_3_2(self.value)),
            ],
        }
    }
}

impl AggregateOfImplGetValueClosure<AggregateOfImplStringValue, TupleStringBasicStringCopyableAny> {
    #[inline]
    pub unsafe fn call(
        &self,
        ret: Ptr<pair<string, Value>>,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
    ) {
        rt::object!(string, t => ContainerOfImplBaseI8CharTraits::get_value(&*get_copy_value_0(self.this_.inner.p()), t, get_copy_copyable_any_string_0(self.value)));
        rt::object!(
            Value,
            t_2 = get_copy_value_1(self.this_.inner.p())
                .get_value_copyable_any(get_copy_copyable_any_string_1(self.value))
        );
        ret.construct_with_u1(t, t_2);
    }
}

impl AggregateOfImplGetValueClosure<AggregateOfImplI32InRangeImplSimd128, TupleCopyableAnyTupleCopyableAny> {
    #[inline]
    pub unsafe fn call(
        &self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
        i_4: integral_constant<usize>,
    ) -> TupleSimd128ArraySimd128 {
        TupleSimd128ArraySimd128::with_4_values_0_fuzz_ext_mul_pairwise_tree(
            Ptr::to(&mut get_copy_0_3(self.this_.inner.p()).get_value(get_copy_0_3(self.value))),
            Ptr::to(&mut get_copy_1_3(self.this_.inner.p()).get_value_copyable_any_2(get_copy_1_3(self.value))),
            get_copy_2::<2, _, _, _, _, InRangeImpl<i32>, 96>(self.this_.inner.p()).get_value(*get_copy_2::<
                2,
                _,
                _,
                _,
                _,
                i32,
                80,
            >(
                self.value
            )),
            get_copy_2::<3, _, _, _, _, ArbitraryImplBool, 232>(self.this_.inner.p()).get_value(*get_copy_2::<
                3,
                _,
                _,
                _,
                _,
                bool,
                84,
            >(
                self.value
            )),
        )
    }
}

impl AggregateOfImplGetValueClosureI32 {
    #[inline]
    pub unsafe fn call(&self, ret: Ptr<TupleI32Set>, i: integral_constant<usize>, i_2: integral_constant<usize>) {
        rt::object!(
            SetI32AllocatorI32,
            t = get_copy_i32_set_0(self.this_.inner.p()).get_value(get_copy_list_0(self.value))
        );
        rt::object!(
            SetI32AllocatorI32,
            t_2 = get_copy_i32_set_1(self.this_.inner.p()).get_value(get_copy_list_1(self.value))
        );
        ret.construct(t, t_2);
    }
}

impl AggregateOfImplGetValueClosure<AggregateOfImplFn, TupleTuple<TupleCopyableAny>> {
    #[inline]
    pub unsafe fn call(&self, ret: Ptr<TupleStringBasicStringI8>, i: integral_constant<usize>) {
        *ret.m() = {
            rt::object!(
                string,
                t = get_copy_fn_map_impl(self.this_.inner.p()).get_value_2::<()>(get_copy_tuple_tuple(self.value))
            );
            TupleStringBasicStringI8::new(t)
        };
    }
}

impl AggregateOfImplGetValueClosureModule {
    #[inline]
    pub unsafe fn call(&self, ret: Ptr<TupleModule>, i: integral_constant<usize>) {
        *ret.m() = {
            rt::object!(vector<Module, allocator<Module>>, t => ContainerOfImplBaseModule::get_value(&*get_copy_vector(self.this_.inner.p()), t, get_copy_list_tuple(self.value)));
            TupleModule::new(t)
        };
    }
}

impl AggregateOfImplGetValueClosure<AggregateOfImplModuleGraphSpec, TupleU8Tuple> {
    #[inline]
    pub unsafe fn call(&self, ret: Ptr<TupleModuleGraphSpec>, i: integral_constant<usize>) {
        *ret.m() = {
            rt::object!(
                ModuleGraphSpec,
                t = get_copy_aggregate_of_impl(self.this_.inner.p()).get_value_tuple(get_copy_tuple_list(self.value))
            );
            TupleModuleGraphSpec::new(t)
        };
    }
}

impl
    AggregateOfImplGetValueClosure<
        AggregateOfImplI32InRangeImplWasmOpcode,
        TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
    >
{
    #[inline]
    pub unsafe fn call(
        &self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
        i_4: integral_constant<usize>,
    ) -> TupleWasmOpcodeBoolSimd128 {
        TupleWasmOpcodeBoolSimd128::with_4_values_0_simd128(
            get_copy_0_3(self.this_.inner.p()).get_value(*get_copy_0_2(self.value)),
            Ptr::to(&mut get_copy_1_3(self.this_.inner.p()).get_value(get_copy_1_2(self.value))),
            get_copy_2::<2, _, _, _, _, InRangeImpl<i32>, 160>(self.this_.inner.p())
                .get_value(*get_copy_2_tuple(self.value)),
            get_copy_2::<3, _, _, _, _, ArbitraryImplBool, 296>(self.this_.inner.p())
                .get_value(*get_copy_3_2(self.value)),
        )
    }
}

impl AggregateOfImplGetValueClosureFloat32 {
    #[inline]
    pub unsafe fn call(
        &self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) -> tuple<WasmOpcode, Float32, Float32> {
        tuple::with_3_values_0(
            get_copy_0_tuple_2(self.this_.inner.p()).get_value(*get_copy_0_tuple(self.value)),
            get_copy_1_tuple_2(self.this_.inner.p())
                .get_value::<ReversibleMapImplArbitraryFloat32Closure>(get_copy_1_tuple(self.value)),
            get_copy_2_3::<_, _, _, 88>(self.this_.inner.p())
                .get_value::<ReversibleMapImplArbitraryFloat32Closure>(get_copy_2_2(self.value)),
        )
    }
}

impl AggregateOfImplGetValueClosure<AggregateOfImplWasmOpcode, TupleElementOfImplCorpusTypeCopyableAny> {
    #[inline]
    pub unsafe fn call(&self, i: integral_constant<usize>, i_2: integral_constant<usize>) -> TupleWasmOpcode {
        TupleWasmOpcode::new(
            get_copy_float32_domain_0(self.this_.inner.p())
                .get_value(*get_copy_copyable_any_element_of_impl_corpus_type_0(self.value)),
            get_copy_float32_domain_1(self.this_.inner.p()).get_value::<ReversibleMapImplArbitraryFloat32Closure>(
                get_copy_copyable_any_element_of_impl_corpus_type_1(self.value),
            ),
        )
    }
}

impl AggregateOfImplGetValueClosureWasmOpcode {
    #[inline]
    pub unsafe fn call(
        &self,
        ret: Ptr<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp>,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
        i_4: integral_constant<usize>,
    ) {
        *ret.m() = {
            rt::temp!(t, vector<FuzzBinopOp, allocator<FuzzBinopOp>>);
            TupleWasmOpcodeFuzzBinopOpFuzzBinopOp::with_4_values_0_wasm_opcode(
                get_copy_0_3(self.this_.inner.p()).get_value(*get_copy_0_2(self.value)),
                get_copy_1_3(self.this_.inner.p()).get_value(*get_copy_1_2(self.value)),
                get_copy_2::<2, _, _, _, _, Domain<Simd128>, 160>(self.this_.inner.p())
                    .get_value::<ReversibleMapImplArbitrarySimdClosure>(get_copy_2_tuple(self.value)),
                {
                    get_copy_2::<3, _, _, _, _, FilterImpl<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>, 168>(
                        self.this_.inner.p(),
                    )
                    .get_value(t.p(), get_copy_3_2(self.value));
                    t.live()
                },
            )
        };
    }
}

impl
    AggregateOfImplGetValueClosure<
        AggregateOfImplWasmOpcodeElementOfImplSimd128,
        TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2,
    >
{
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
        i_10: integral_constant<usize>,
        i_11: integral_constant<usize>,
        i_12: integral_constant<usize>,
    ) -> TupleWasmOpcodeSimd128Simd128 {
        let mut t = rt::room!(array<Simd128, 4>);
        rt::local!(
            TupleWasmOpcodeSimd128Simd128,
            v = TupleWasmOpcodeSimd128Simd128::construct_with_12_values::<WasmOpcode, array<u8, 16>, i32, bool>(
                get_copy_0_8(self.this_.inner.p()).get_value(*get_copy_0_8(self.value)),
                get_copy_1_8(self.this_.inner.p()).get_value(*get_copy_1_8(self.value)),
                get_copy_3::<2, _, _, _, _, _, ElementOfImplWasmOpcode, 160>(self.this_.inner.p())
                    .get_value(*get_copy_3::<2, _, _, _, _, _, ElementOfImplCorpusType, 16>(self.value)),
                {
                    t = get_copy_3::<3, _, _, _, _, _, AggregateOfImplSimd128DomainSimd128Domain, 240>(
                        self.this_.inner.p(),
                    )
                    .get_value(get_copy_3::<
                        3,
                        _,
                        _,
                        _,
                        _,
                        _,
                        tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>,
                        24,
                    >(self.value));
                    t.p()
                },
                get_copy_3::<4, _, _, _, _, _, AggregateOfImplU8InRangeImplU8, 328>(self.this_.inner.p())
                    .get_value(*get_copy_3::<4, _, _, _, _, _, array<u8, 16>, 88>(self.value)),
                get_copy_3::<5, _, _, _, _, _, AggregateOfImplU8InRangeImplU8, 2560>(self.this_.inner.p())
                    .get_value(*get_copy_3::<5, _, _, _, _, _, array<u8, 16>, 104>(self.value)),
                get_copy_3::<6, _, _, _, _, _, AggregateOfImplU8InRangeImplU8, 4792>(self.this_.inner.p())
                    .get_value(*get_copy_3::<6, _, _, _, _, _, array<u8, 16>, 120>(self.value)),
                get_copy_3::<7, _, _, _, _, _, AggregateOfImplU8InRangeImplU8, 7024>(self.this_.inner.p())
                    .get_value(*get_copy_3::<7, _, _, _, _, _, array<u8, 16>, 136>(self.value)),
                get_copy_3::<8, _, _, _, _, _, AggregateOfImplU8InRangeImplU8, 9256>(self.this_.inner.p())
                    .get_value(*get_copy_3::<8, _, _, _, _, _, array<u8, 16>, 152>(self.value)),
                get_copy_3::<9, _, _, _, _, _, AggregateOfImplU8InRangeImplU8, 11488>(self.this_.inner.p())
                    .get_value(*get_copy_3::<9, _, _, _, _, _, array<u8, 16>, 168>(self.value)),
                get_copy_3::<10, _, _, _, _, _, InRangeImpl<i32>, 13720>(self.this_.inner.p())
                    .get_value(*get_copy_3::<10, _, _, _, _, _, i32, 184>(self.value)),
                get_copy_3::<11, _, _, _, _, _, ArbitraryImplBool, 13856>(self.this_.inner.p())
                    .get_value(*get_copy_3::<11, _, _, _, _, _, bool, 188>(self.value))
            )
        );
        *v
    }
}

impl
    AggregateOfImplGetValueClosure<
        AggregateOfImplWasmOpcodeElementOfImplWasmOpcode,
        TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
    >
{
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
    ) -> TupleWasmOpcodeWasmOpcodeSimd128 {
        TupleWasmOpcodeWasmOpcodeSimd128::new::<Ptr<array<Simd128, 2>>>(
            get_copy_0_9(self.this_.inner.p()).get_value(*get_copy_0_9(self.value)),
            get_copy_1_9(self.this_.inner.p()).get_value(*get_copy_1_9(self.value)),
            get_copy_4::<2, _, _, _, _, _, _, ElementOfImplWasmOpcode, 160>(self.this_.inner.p())
                .get_value(*get_copy_4::<2, _, _, _, _, _, _, ElementOfImplCorpusType, 16>(self.value)),
            get_copy_4::<3, _, _, _, _, _, _, ElementOfImplWasmOpcode, 240>(self.this_.inner.p())
                .get_value(*get_copy_4::<3, _, _, _, _, _, _, ElementOfImplCorpusType, 24>(self.value)),
            Ptr::to(
                &mut get_copy_4::<4, _, _, _, _, _, _, AggregateOfImplSimd128, 320>(self.this_.inner.p())
                    .get_value_2(get_copy_4::<4, _, _, _, _, _, _, TupleCopyableAnyCopyableAny, 32>(self.value)),
            ),
            get_copy_4::<5, _, _, _, _, _, _, OneOfImplI32, 392>(self.this_.inner.p()).get_value(get_copy_4::<
                5,
                _,
                _,
                _,
                _,
                _,
                _,
                variant_3<__traits_2<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>,
                64,
            >(
                self.value
            )),
            get_copy_4::<6, _, _, _, _, _, _, InRangeImpl<u8>, 640>(self.this_.inner.p()).get_value(*get_copy_4::<
                6,
                _,
                _,
                _,
                _,
                _,
                _,
                u8,
                80,
            >(
                self.value
            )),
            get_copy_4::<7, _, _, _, _, _, _, InRangeImpl<i32>, 776>(self.this_.inner.p()).get_value(*get_copy_4::<
                7,
                _,
                _,
                _,
                _,
                _,
                _,
                i32,
                84,
            >(
                self.value
            )),
            get_copy_4::<8, _, _, _, _, _, _, ArbitraryImplBool, 912>(self.this_.inner.p()).get_value(*get_copy_4::<
                8,
                _,
                _,
                _,
                _,
                _,
                _,
                bool,
                88,
            >(
                self.value
            )),
        )
    }
}

impl AggregateOfImplGetValueClosure<AggregateOfImplDriverActionKind, TupleElementOfImplCorpusTypeU8> {
    #[inline]
    pub unsafe fn call(&self, i: integral_constant<usize>, i_2: integral_constant<usize>) -> DriverActionSpec {
        DriverActionSpec {
            kind: get_copy_arbitrary_impl_0(self.this_.inner.p()).get_value(*get_copy_u8_0(self.value)),
            target: get_copy_arbitrary_impl_1(self.this_.inner.p()).get_value(*get_copy_u8_1(self.value)),
        }
    }
}

impl AggregateOfImplGetValueClosure<AggregateOfImplU8, TupleU8ElementOfImplCorpusType> {
    #[inline]
    pub unsafe fn call(&self, i: integral_constant<usize>, i_2: integral_constant<usize>) -> EdgeSpec {
        EdgeSpec {
            target: get_copy_edge_kind_0(self.this_.inner.p())
                .get_value(*get_copy_element_of_impl_corpus_type_0_u8(self.value)),
            kind: get_copy_edge_kind_1(self.this_.inner.p())
                .get_value(*get_copy_element_of_impl_corpus_type_1_u8(self.value)),
        }
    }
}

impl AggregateOfImplGetValueClosure<AggregateOfImplDriverActionSpec, TupleU8ListTupleU8> {
    #[inline]
    pub unsafe fn call(
        &self,
        ret: Ptr<ModuleGraphSpec>,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) {
        ContainerOfImplBaseU8InRangeImpl::get_value(
            &*get_copy_0_tuple_2(self.this_.inner.p()),
            ret.source_modules.p(),
            get_copy_0_tuple_2(self.value),
        );
        ContainerOfImplBaseSyntheticModuleKind::get_value(
            &*get_copy_1_tuple_2(self.this_.inner.p()),
            ret.synthetic_modules.p(),
            get_copy_1_tuple_2(self.value),
        );
        ContainerOfImplBaseDriverActionSpec::get_value(
            &*get_copy_2_3::<_, _, _, 1880>(self.this_.inner.p()),
            ret.actions.p(),
            get_copy_2_3::<_, _, _, 48>(self.value),
        );
    }
}

impl AggregateOfImplGetValueClosure<AggregateOfImplU8InRangeImplSourceModuleSpec, TupleU8ListU8> {
    #[inline]
    pub unsafe fn call(
        &self,
        ret: Ptr<SourceModuleSpec>,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
        i_4: integral_constant<usize>,
        i_5: integral_constant<usize>,
    ) {
        ContainerOfImplBaseEdgeSpec::get_value(
            &*get_copy_0_6(self.this_.inner.p()),
            ret.edges.p(),
            get_copy_0_6(self.value),
        );
        ret.m().default_export = get_copy_1_7(self.this_.inner.p()).get_value(*get_copy_1_7(self.value));
        ret.m().extra_export_flags = get_copy_tuple::<2, _, _, _, _, _, InRangeImpl<u8>, 464>(self.this_.inner.p())
            .get_value(*get_copy_tuple::<2, _, _, _, _, _, u8, 32>(self.value));
        ret.m().then_export =
            get_copy_tuple::<3, _, _, _, _, _, AggregateOfImplU8ArbitraryImpl, 600>(self.this_.inner.p()).get_value(
                get_copy_tuple::<3, _, _, _, _, _, tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>, 40>(
                    self.value,
                ),
            );
        ContainerOfImplBaseOpKind::get_value(
            &*get_copy_tuple::<4, _, _, _, _, _, SequenceContainerOfImplStmtSpec, 928>(self.this_.inner.p()),
            ret.statements.p(),
            get_copy_tuple::<4, _, _, _, _, _, ListElementOfImplCorpusType, 64>(self.value),
        );
    }
}

impl AggregateOfImplGetValueClosureOpKind {
    #[inline]
    pub unsafe fn call(
        &self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
        i_4: integral_constant<usize>,
    ) -> StmtSpec {
        StmtSpec {
            wrapper: get_copy_0_3(self.this_.inner.p()).get_value(*get_copy_0_2(self.value)),
            primary_op: get_copy_1_3(self.this_.inner.p()).get_value(*get_copy_1_2(self.value)),
            secondary_op: get_copy_2::<2, _, _, _, _, ElementOfImpl<OpKind>, 160>(self.this_.inner.p())
                .get_value(*get_copy_2_tuple(self.value)),
            target: get_copy_2::<3, _, _, _, _, ArbitraryImpl<u8>, 240>(self.this_.inner.p())
                .get_value(*get_copy_3_2(self.value)),
        }
    }
}

impl AggregateOfImplGetValueClosureU8 {
    #[inline]
    pub unsafe fn call(
        &self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) -> ThenExportSpec {
        ThenExportSpec {
            settle: get_copy_0_tuple_2(self.this_.inner.p()).get_value(*get_copy_0_tuple(self.value)),
            side_effect: get_copy_1_tuple_2(self.this_.inner.p()).get_value(*get_copy_1_tuple(self.value)),
            target: get_copy_2_3::<_, _, _, 160>(self.this_.inner.p()).get_value(*get_copy_2_2(self.value)),
        }
    }
}

impl AggregateOfImplGetValueClosure<AggregateOfImplYes, TupleElementOfImplCorpusTypeTuple> {
    #[inline]
    pub unsafe fn call(&self, i: integral_constant<usize>) -> ArrayType {
        ArrayType {
            field_type: get_copy_aggregate_of_impl(self.this_.inner.p())
                .get_value_2(get_copy_tuple_variant(self.value)),
        }
    }
}

impl AggregateOfImplGetValueClosure<AggregateOfImplConstructorOfClosure, TupleElementOfImplCorpusTypeVariantVariant> {
    #[inline]
    pub unsafe fn call(&self, i: integral_constant<usize>, i_2: integral_constant<usize>) -> FieldType {
        FieldType {
            val_type: get_copy_bool_arbitrary_impl_0(self.this_.inner.p())
                .get_value(get_copy_bool_0_element_of_impl_corpus_type(self.value)),
            mutability: get_copy_bool_arbitrary_impl_1(self.this_.inner.p())
                .get_value(*get_copy_bool_1_element_of_impl_corpus_type(self.value)),
        }
    }
}

impl AggregateOfImplGetValueClosureConstructorOfClosure {
    #[inline]
    pub unsafe fn call(&self, ret: Ptr<FunctionType>, i: integral_constant<usize>, i_2: integral_constant<usize>) {
        ContainerOfImplBaseConstructorOfClosure::get_value(
            &*get_copy_sequence_container_of_impl_0(self.this_.inner.p()),
            ret.params.p(),
            get_copy_list_0(self.value),
        );
        ContainerOfImplBaseConstructorOfClosure::get_value(
            &*get_copy_sequence_container_of_impl_1(self.this_.inner.p()),
            ret.returns.p(),
            get_copy_list_1(self.value),
        );
    }
}

impl AggregateOfImplGetValueClosureRecursionGroup {
    #[inline]
    pub unsafe fn call(&self, ret: Ptr<Module>, i: integral_constant<usize>) {
        ContainerOfImplBaseRecursionGroup::get_value(
            &*get_copy_vector(self.this_.inner.p()),
            ret.rec_groups.p(),
            get_copy_list_tuple(self.value),
        );
    }
}

impl AggregateOfImplGetValueClosure<AggregateOfImpl_2, tuple_1_3> {
    #[inline]
    pub unsafe fn call(&self, i: integral_constant<usize>) -> NumType {
        NumType { type_: get_copy_value_type(self.this_.inner.p()).get_value(*get_copy_tuple_5(self.value)) }
    }
}

impl AggregateOfImplGetValueClosure<AggregateOfImplSubType, TupleVariant> {
    #[inline]
    pub unsafe fn call(&self, ret: Ptr<RecursionGroup>, i: integral_constant<usize>, i_2: integral_constant<usize>) {
        ContainerOfImplBaseSubType::get_value(
            &*get_copy_bool_element_of_impl_0(self.this_.inner.p()),
            ret.types.p(),
            get_copy_element_of_impl_corpus_type_0_variant(self.value),
        );
        ret.m().single_type = get_copy_bool_element_of_impl_1(self.this_.inner.p())
            .get_value(*get_copy_element_of_impl_corpus_type_1_variant(self.value));
    }
}

impl AggregateOfImplGetValueClosureFieldType {
    #[inline]
    pub unsafe fn call(&self, ret: Ptr<StructType>, i: integral_constant<usize>) {
        ContainerOfImplBaseFieldType::get_value(
            &*get_copy_vector(self.this_.inner.p()),
            ret.field_types.p(),
            get_copy_list_tuple(self.value),
        );
    }
}

impl AggregateOfImplFromValueClosure<array<Simd128, 2>, AggregateOfImplSimd128> {
    #[inline]
    pub unsafe fn call(
        &self,
        ret: Ptr<OptionalCopyableAnyTupleCopyableAny>,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
    ) {
        let mut bound =
            bind_aggregate_value_simd128(self.value, integral_constant::<i32> { _empty: 0, _of: PhantomData });
        let a = AggregateOfImplFromValueClosureSimd128Simd128 { _empty: 0, _of: PhantomData };
        rt::object!(
            OptionalCopyableAny,
            t = get_copy_simd128_0(self.this_.inner.p())
                .from_value::<ReversibleMapImplArbitrarySimdClosure>(get_mut_0_2(bound.p()))
        );
        rt::object!(
            OptionalCopyableAny,
            t_2 = get_copy_simd128_1(self.this_.inner.p())
                .from_value::<ReversibleMapImplArbitrarySimdClosure>(get_mut_1_2(bound.p()))
        );
        a.call(ret, t, t_2);
    }
}

impl AggregateOfImplFromValueClosure<array<Simd128, 3>, AggregateOfImplSimd128DomainSimd128> {
    #[inline]
    pub unsafe fn call(
        &self,
        ret: Ptr<OptionalCopyableAnyTupleCopyableAnyCopyableAny_2>,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) {
        let mut bound =
            bind_aggregate_value_simd128_2(self.value, integral_constant::<i32> { _empty: 0, _of: PhantomData });
        let a = AggregateOfImplFromValueClosureSimd128Usize { _empty: 0, _of: PhantomData };
        rt::object!(
            OptionalCopyableAny,
            t = get_copy_0_tuple(self.this_.inner.p())
                .from_value::<ReversibleMapImplArbitrarySimdClosure>(get_mut_0_4(bound.p()))
        );
        rt::object!(
            OptionalCopyableAny,
            t_2 = get_copy_1_tuple(self.this_.inner.p())
                .from_value::<ReversibleMapImplArbitrarySimdClosure>(get_mut_1_4(bound.p()))
        );
        rt::object!(
            OptionalCopyableAny,
            t_3 = get_copy_2_2(self.this_.inner.p())
                .from_value::<ReversibleMapImplArbitrarySimdClosure>(get_mut_2_4(bound.p()))
        );
        a.call_simd128(ret, t, t_2, t_3);
    }
}

impl AggregateOfImplFromValueClosure<array<Simd128, 4>, AggregateOfImplSimd128DomainSimd128Domain> {
    #[inline]
    pub unsafe fn call(
        &self,
        ret: Ptr<OptionalCopyableAnyTupleCopyableAnyCopyableAny>,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
        i_4: integral_constant<usize>,
    ) {
        let mut bound = bind_aggregate_value_20(self.value, integral_constant::<i32> { _empty: 0, _of: PhantomData });
        let a = AggregateOfImplFromValueClosureNoSimd128Domain { _empty: 0, _of: PhantomData };
        rt::object!(
            OptionalCopyableAny,
            t = get_copy_0_2(self.this_.inner.p())
                .from_value::<ReversibleMapImplArbitrarySimdClosure>(get_mut_0_tuple_2(bound.p()))
        );
        rt::object!(
            OptionalCopyableAny,
            t_2 = get_copy_1_2(self.this_.inner.p())
                .from_value::<ReversibleMapImplArbitrarySimdClosure>(get_mut_1_tuple_2(bound.p()))
        );
        rt::object!(
            OptionalCopyableAny,
            t_3 = get_copy_2_tuple(self.this_.inner.p())
                .from_value::<ReversibleMapImplArbitrarySimdClosure>(get_mut_2_tuple_2(bound.p()))
        );
        rt::object!(
            OptionalCopyableAny,
            t_4 = get_copy_3_2(self.this_.inner.p())
                .from_value::<ReversibleMapImplArbitrarySimdClosure>(get_mut_3_tuple_2(bound.p()))
        );
        a.call(ret, t, t_2, t_3, t_4);
    }
}

impl AggregateOfImplFromValueClosure<pair<string, Value>, AggregateOfImplStringValue> {
    #[inline]
    pub unsafe fn call(
        &self,
        ret: Ptr<OptionalStringTupleCopyableAny>,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
    ) {
        let mut bound =
            bind_aggregate_value_string(self.value, integral_constant::<i32> { _empty: 0, _of: PhantomData });
        let a = AggregateOfImplFromValueClosureValue { _empty: 0, _of: PhantomData };
        rt::object!(OptionalStringBasicString, t => ContainerOfImplBaseI8CharTraits::from_value(&*get_copy_value_0(self.this_.inner.p()), t, get_mut_0_2(bound.p())));
        rt::object!(
            OptionalCopyableAny,
            t_2 = get_copy_value_1(self.this_.inner.p()).from_value_2::<unsafe fn(
                *mut Value,
                *mut TypedDomainConcept<Value>,
                BitGenRef,
            ), unsafe fn(
                *mut Value,
                *const TypedDomainConcept<Value>,
                *const CopyableAny,
            )>(get_mut_1_2(bound.p()))
        );
        a.call(ret, t, t_2);
    }
}

impl AggregateOfImplFromValueClosure<TupleSimd128ArraySimd128, AggregateOfImplI32InRangeImplSimd128> {
    #[inline]
    pub unsafe fn call(
        &self,
        ret: Ptr<OptionalCopyableAnyTupleTuple>,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
        i_4: integral_constant<usize>,
    ) {
        let mut bound = bind_aggregate_value_19(self.value, integral_constant::<i32> { _empty: 0, _of: PhantomData });
        let a = AggregateOfImplFromValueClosureNoFuzzExtMulPairwiseTree { _empty: 0, _of: PhantomData };
        rt::object!(
            OptionalCopyableAnyTupleCopyableAnyCopyableAny,
            t = get_copy_0_3(self.this_.inner.p()).from_value(get_mut_0_tuple_2(bound.p()))
        );
        rt::object!(
            OptionalCopyableAny,
            t_2 = get_copy_1_3(self.this_.inner.p()).from_value_2::<unsafe fn(
                *mut TypedDomainConcept<FuzzExtMulPairwiseTree>,
                BitGenRef,
            ) -> FuzzExtMulPairwiseTree, unsafe fn(
                *const TypedDomainConcept<FuzzExtMulPairwiseTree>,
                *const CopyableAny,
            ) -> FuzzExtMulPairwiseTree>(get_mut_1_tuple_2(
                bound.p()
            ))
        );
        a.call(
            ret,
            t,
            t_2,
            get_copy_2::<2, _, _, _, _, InRangeImpl<i32>, 96>(self.this_.inner.p())
                .from_value(*get_mut_2_tuple_2(bound.p())),
            get_copy_2::<3, _, _, _, _, ArbitraryImplBool, 232>(self.this_.inner.p())
                .from_value(*get_mut_3_tuple_2(bound.p())),
        );
    }
}

impl AggregateOfImplFromValueClosure<TupleStringBasicStringI8, AggregateOfImplFn> {
    #[inline]
    pub unsafe fn call(
        &self,
        ret: Ptr<optional<TupleTuple<TupleCopyableAny>, OptionalMoveBaseCopyableAnyTupleTuple>>,
        i: integral_constant<usize>,
    ) {
        let mut bound = bind_aggregate_value_2(self.value, integral_constant::<i32> { _empty: 0, _of: PhantomData });
        let a = AggregateOfImplFromValueClosure0_2::<
            TupleStringBasicStringI8,
            { RequireCustomCorpusType::No as i32 },
            MapImplValue,
        > {
            _empty: 0,
            _of: PhantomData,
        };
        rt::object!(
            OptionalCopyableAnyTuple,
            t = get_copy_fn_map_impl(self.this_.inner.p()).from_value_2(get_mut_tuple_ref_2(bound.p()))
        );
        a.call_copyable_any(ret, t);
    }
}

impl AggregateOfImplFromValueClosure<TupleModuleGraphSpec, AggregateOfImplModuleGraphSpec> {
    #[inline]
    pub unsafe fn call(&self, ret: Ptr<OptionalU8TupleTuple>, i: integral_constant<usize>) {
        let mut bound = bind_aggregate_value_module_graph_spec(
            self.value,
            integral_constant::<i32> { _empty: 0, _of: PhantomData },
        );
        let a = AggregateOfImplFromValueClosure0_2::<
            TupleModuleGraphSpec,
            { RequireCustomCorpusType::No as i32 },
            AggregateOfImplDriverActionSpec,
        > {
            _empty: 0,
            _of: PhantomData,
        };
        rt::object!(
            OptionalU8TupleList,
            t = get_copy_aggregate_of_impl(self.this_.inner.p()).from_value(get_mut_tuple_ref_2(bound.p()))
        );
        a.call(ret, t);
    }
}

impl AggregateOfImplFromValueClosure<TupleWasmOpcodeBoolSimd128, AggregateOfImplI32InRangeImplWasmOpcode> {
    #[inline]
    pub unsafe fn call(
        &self,
        ret: Ptr<OptionalElementOfImplCorpusTypeTupleBool>,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
        i_4: integral_constant<usize>,
    ) {
        let mut bound = bind_aggregate_value_19(self.value, integral_constant::<i32> { _empty: 0, _of: PhantomData });
        let a = AggregateOfImplFromValueClosureNoSimd128Array { _empty: 0, _of: PhantomData };
        let a_2 = get_copy_0_3(self.this_.inner.p()).from_value(*get_mut_0_tuple_2(bound.p()));
        rt::object!(
            OptionalCopyableAnyTupleCopyableAnyCopyableAny_2,
            t = get_copy_1_3(self.this_.inner.p()).from_value(get_mut_1_tuple_2(bound.p()))
        );
        a.call(
            ret,
            a_2,
            t,
            get_copy_2::<2, _, _, _, _, InRangeImpl<i32>, 160>(self.this_.inner.p())
                .from_value(*get_mut_2_tuple_2(bound.p())),
            get_copy_2::<3, _, _, _, _, ArbitraryImplBool, 296>(self.this_.inner.p())
                .from_value(*get_mut_3_tuple_2(bound.p())),
        );
    }
}

impl AggregateOfImplFromValueClosureWasmOpcode {
    #[inline]
    pub unsafe fn call(
        &self,
        ret: Ptr<OptionalElementOfImplCorpusTypeTupleCopyableAny>,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) {
        let mut bound = bind_aggregate_value_18(self.value, integral_constant::<i32> { _empty: 0, _of: PhantomData });
        let a = AggregateOfImplFromValueClosureWasmOpcodeElementOfImpl { _empty: 0, _of: PhantomData };
        let a_2 = get_copy_0_tuple_2(self.this_.inner.p()).from_value(*get_mut_0_4(bound.p()));
        rt::object!(
            OptionalCopyableAny,
            t = get_copy_1_tuple_2(self.this_.inner.p())
                .from_value::<ReversibleMapImplArbitraryFloat32Closure>(get_mut_1_4(bound.p()))
        );
        rt::object!(
            OptionalCopyableAny,
            t_2 = get_copy_2_3::<_, _, _, 88>(self.this_.inner.p())
                .from_value::<ReversibleMapImplArbitraryFloat32Closure>(get_mut_2_4(bound.p()))
        );
        a.call_wasm_opcode(ret, a_2, t, t_2);
    }
}

impl AggregateOfImplFromValueClosure<TupleWasmOpcode, AggregateOfImplWasmOpcode> {
    #[inline]
    pub unsafe fn call(
        &self,
        ret: Ptr<OptionalElementOfImplCorpusTypeTupleCopyableAny_2>,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
    ) {
        let mut bound =
            bind_aggregate_value_wasm_opcode(self.value, integral_constant::<i32> { _empty: 0, _of: PhantomData });
        let a = AggregateOfImplFromValueClosureFloat32 { _empty: 0, _of: PhantomData };
        let a_2 = get_copy_float32_domain_0(self.this_.inner.p()).from_value(*get_mut_0_2(bound.p()));
        rt::object!(
            OptionalCopyableAny,
            t = get_copy_float32_domain_1(self.this_.inner.p())
                .from_value::<ReversibleMapImplArbitraryFloat32Closure>(get_mut_1_2(bound.p()))
        );
        a.call_usize(ret, a_2, t);
    }
}

impl AggregateOfImplFromValueClosure<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp, AggregateOfImplSimd128DomainFuzzBinopOp> {
    #[inline]
    pub unsafe fn call(
        &self,
        ret: Ptr<OptionalElementOfImplCorpusTypeTupleCopyableAny_3>,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
        i_4: integral_constant<usize>,
    ) {
        let mut bound = bind_aggregate_value_19(self.value, integral_constant::<i32> { _empty: 0, _of: PhantomData });
        rt::temp!(t, OptionalCopyableAny);
        rt::temp!(t_2, OptionalCopyableAny);
        AggregateOfImplFromValueClosureNoWasmOpcode { _empty: 0, _of: PhantomData }.call(
            ret,
            get_copy_0_3(self.this_.inner.p()).from_value(*get_mut_0_tuple_2(bound.p())),
            get_copy_1_3(self.this_.inner.p()).from_value(*get_mut_1_tuple_2(bound.p())),
            {
                get_copy_2::<2, _, _, _, _, Domain<Simd128>, 160>(self.this_.inner.p())
                    .from_value::<ReversibleMapImplArbitrarySimdClosure>(t.p(), get_mut_2_tuple_2(bound.p()));
                t.live()
            },
            {
                get_copy_2::<3, _, _, _, _, FilterImpl<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>, 168>(
                    self.this_.inner.p(),
                )
                .from_value::<unsafe fn(
                    *mut vector<FuzzBinopOp, allocator<FuzzBinopOp>>,
                    *mut TypedDomainConcept<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>,
                    BitGenRef,
                ), unsafe fn(
                    *mut vector<FuzzBinopOp, allocator<FuzzBinopOp>>,
                    *const TypedDomainConcept<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>,
                    *const CopyableAny,
                )>(t_2.p(), get_mut_3_tuple_2(bound.p()));
                t_2.live()
            },
        );
    }
}

impl AggregateOfImplFromValueClosure<TupleWasmOpcodeSimd128Simd128, AggregateOfImplWasmOpcodeElementOfImplSimd128> {
    #[inline]
    pub unsafe fn call(
        &self,
        ret: Ptr<OptionalElementOfImplCorpusTypeTupleCopyableAnyTuple>,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
        i_4: integral_constant<usize>,
        i_5: integral_constant<usize>,
        i_6: integral_constant<usize>,
        i_7: integral_constant<usize>,
        i_8: integral_constant<usize>,
        i_9: integral_constant<usize>,
        i_10: integral_constant<usize>,
        i_11: integral_constant<usize>,
        i_12: integral_constant<usize>,
    ) {
        let mut bound = bind_aggregate_value_23(self.value, integral_constant::<i32> { _empty: 0, _of: PhantomData });
        rt::temp!(t, OptionalCopyableAnyTupleCopyableAnyCopyableAny);
        AggregateOfImplFromValueClosureUsizeUsize { _empty: 0 }.call(
            ret,
            get_copy_0_8(self.this_.inner.p()).from_value(*get_mut_0_10(bound.p())),
            get_copy_1_8(self.this_.inner.p()).from_value(*get_mut_1_10(bound.p())),
            get_copy_3::<2, _, _, _, _, _, ElementOfImplWasmOpcode, 160>(self.this_.inner.p())
                .from_value(*get_mut_3::<2, _, _, WasmOpcode, 16>(bound.p())),
            {
                get_copy_3::<3, _, _, _, _, _, AggregateOfImplSimd128DomainSimd128Domain, 240>(self.this_.inner.p())
                    .from_value(t.p(), get_mut_3::<3, _, _, array<Simd128, 4>, 24>(bound.p()));
                t.live()
            },
            get_copy_3::<4, _, _, _, _, _, AggregateOfImplU8InRangeImplU8, 328>(self.this_.inner.p())
                .from_value(*get_mut_3::<4, _, _, array<u8, 16>, 32>(bound.p())),
            get_copy_3::<5, _, _, _, _, _, AggregateOfImplU8InRangeImplU8, 2560>(self.this_.inner.p())
                .from_value(*get_mut_3::<5, _, _, array<u8, 16>, 40>(bound.p())),
            get_copy_3::<6, _, _, _, _, _, AggregateOfImplU8InRangeImplU8, 4792>(self.this_.inner.p())
                .from_value(*get_mut_3::<6, _, _, array<u8, 16>, 48>(bound.p())),
            get_copy_3::<7, _, _, _, _, _, AggregateOfImplU8InRangeImplU8, 7024>(self.this_.inner.p())
                .from_value(*get_mut_3::<7, _, _, array<u8, 16>, 56>(bound.p())),
            get_copy_3::<8, _, _, _, _, _, AggregateOfImplU8InRangeImplU8, 9256>(self.this_.inner.p())
                .from_value(*get_mut_3::<8, _, _, array<u8, 16>, 64>(bound.p())),
            get_copy_3::<9, _, _, _, _, _, AggregateOfImplU8InRangeImplU8, 11488>(self.this_.inner.p())
                .from_value(*get_mut_3::<9, _, _, array<u8, 16>, 72>(bound.p())),
            get_copy_3::<10, _, _, _, _, _, InRangeImpl<i32>, 13720>(self.this_.inner.p()).from_value(*get_mut_3::<
                10,
                _,
                _,
                i32,
                80,
            >(
                bound.p()
            )),
            get_copy_3::<11, _, _, _, _, _, ArbitraryImplBool, 13856>(self.this_.inner.p()).from_value(*get_mut_3::<
                11,
                _,
                _,
                bool,
                88,
            >(
                bound.p()
            )),
        );
    }
}

impl
    AggregateOfImplFromValueClosure<TupleWasmOpcodeWasmOpcodeSimd128, AggregateOfImplWasmOpcodeElementOfImplWasmOpcode>
{
    #[inline]
    pub unsafe fn call(
        &self,
        ret: Ptr<OptionalElementOfImplCorpusTypeTupleElementOfImplCorpusType>,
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
        let mut bound = bind_aggregate_value_22(self.value, integral_constant::<i32> { _empty: 0, _of: PhantomData });
        rt::temp!(t, OptionalCopyableAnyTupleCopyableAny);
        AggregateOfImplFromValueClosureUsizeWasmOpcode { _empty: 0 }.call(
            ret,
            get_copy_0_9(self.this_.inner.p()).from_value(*get_mut_0_9(bound.p())),
            get_copy_1_9(self.this_.inner.p()).from_value(*get_mut_1_9(bound.p())),
            get_copy_4::<2, _, _, _, _, _, _, ElementOfImplWasmOpcode, 160>(self.this_.inner.p())
                .from_value(*get_mut_6::<2, _, _, _, WasmOpcode, 16>(bound.p())),
            get_copy_4::<3, _, _, _, _, _, _, ElementOfImplWasmOpcode, 240>(self.this_.inner.p())
                .from_value(*get_mut_6::<3, _, _, _, WasmOpcode, 24>(bound.p())),
            {
                get_copy_4::<4, _, _, _, _, _, _, AggregateOfImplSimd128, 320>(self.this_.inner.p())
                    .from_value::<(), ()>(t.p(), get_mut_6::<4, _, _, _, array<Simd128, 2>, 32>(bound.p()));
                t.live()
            },
            get_copy_4::<5, _, _, _, _, _, _, OneOfImplI32, 392>(self.this_.inner.p()).from_value(get_mut_6::<
                5,
                _,
                _,
                _,
                i32,
                40,
            >(
                bound.p()
            )),
            get_copy_4::<6, _, _, _, _, _, _, InRangeImpl<u8>, 640>(self.this_.inner.p()).from_value(*get_mut_6::<
                6,
                _,
                _,
                _,
                u8,
                48,
            >(
                bound.p()
            )),
            get_copy_4::<7, _, _, _, _, _, _, InRangeImpl<i32>, 776>(self.this_.inner.p()).from_value(*get_mut_6::<
                7,
                _,
                _,
                _,
                i32,
                56,
            >(
                bound.p()
            )),
            get_copy_4::<8, _, _, _, _, _, _, ArbitraryImplBool, 912>(self.this_.inner.p()).from_value(*get_mut_6::<
                8,
                _,
                _,
                _,
                bool,
                64,
            >(
                bound.p()
            )),
        );
    }
}

impl AggregateOfImplFromValueClosure<DriverActionSpec, AggregateOfImplDriverActionKind> {
    #[inline]
    pub unsafe fn call(
        &self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
    ) -> OptionalElementOfImplCorpusTypeTupleU8 {
        let mut bound = bind_aggregate_value_driver_action_spec(
            self.value,
            integral_constant::<i32> { _empty: 0, _of: PhantomData },
        );
        AggregateOfImplFromValueClosureU8 { _empty: 0, _of: PhantomData }
            .call_optional::<_, _, TupleElementOfImplCorpusTypeU8>(
                get_copy_arbitrary_impl_0(self.this_.inner.p()).from_value(*get_mut_0_2(bound.p())),
                get_copy_arbitrary_impl_1(self.this_.inner.p()).from_value(*get_mut_1_2(bound.p())),
            )
    }
}

impl AggregateOfImplFromValueClosure<EdgeSpec, AggregateOfImplU8> {
    #[inline]
    pub unsafe fn call(&self, i: integral_constant<usize>, i_2: integral_constant<usize>) -> OptionalU8Tuple {
        let mut bound =
            bind_aggregate_value_edge_spec(self.value, integral_constant::<i32> { _empty: 0, _of: PhantomData });
        AggregateOfImplFromValueClosureEdgeKind { _empty: 0, _of: PhantomData }
            .call_optional::<_, _, TupleU8ElementOfImplCorpusType>(
                get_copy_edge_kind_0(self.this_.inner.p()).from_value(*get_mut_0_2(bound.p())),
                get_copy_edge_kind_1(self.this_.inner.p()).from_value(*get_mut_1_2(bound.p())),
            )
    }
}

impl AggregateOfImplFromValueClosure<ModuleGraphSpec, AggregateOfImplDriverActionSpec> {
    #[inline]
    pub unsafe fn call(
        &self,
        ret: Ptr<OptionalU8TupleList>,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) {
        let mut bound = bind_aggregate_value_module_graph_spec_2(
            self.value,
            integral_constant::<i32> { _empty: 0, _of: PhantomData },
        );
        let a = AggregateOfImplFromValueClosureSourceModuleSpecVector { _empty: 0, _of: PhantomData };
        rt::object!(OptionalU8ListTuple, t => ContainerOfImplBaseU8InRangeImpl::from_value(&*get_copy_0_tuple_2(self.this_.inner.p()), t, get_mut_0_4(bound.p())));
        rt::object!(OptionalElementOfImplCorpusTypeList, t_2 => ContainerOfImplBaseSyntheticModuleKind::from_value(&*get_copy_1_tuple_2(self.this_.inner.p()), t_2, get_mut_1_4(bound.p())));
        rt::object!(OptionalElementOfImplCorpusTypeListU8, t_3 => ContainerOfImplBaseDriverActionSpec::from_value(&*get_copy_2_3::<_, _, _, 1880>(self.this_.inner.p()), t_3, get_mut_2_4(bound.p())));
        a.call(ret, t, t_2, t_3);
    }
}

impl AggregateOfImplFromValueClosure<SourceModuleSpec, AggregateOfImplU8InRangeImplSourceModuleSpec> {
    #[inline]
    pub unsafe fn call(
        &self,
        ret: Ptr<OptionalU8TupleList_2>,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
        i_4: integral_constant<usize>,
        i_5: integral_constant<usize>,
    ) {
        let mut bound = bind_aggregate_value_source_module_spec(
            self.value,
            integral_constant::<i32> { _empty: 0, _of: PhantomData },
        );
        let a = AggregateOfImplFromValueClosureSourceModuleSpec { _empty: 0 };
        rt::object!(OptionalU8List, t => ContainerOfImplBaseEdgeSpec::from_value(&*get_copy_0_6(self.this_.inner.p()), t, get_mut_0_6(bound.p())));
        rt::temp!(t_2, OptionalElementOfImplCorpusTypeListElementOfImplCorpusType);
        a.call(
            ret,
            t,
            get_copy_1_7(self.this_.inner.p()).from_value(*get_mut_1_11(bound.p())),
            get_copy_tuple::<2, _, _, _, _, _, InRangeImpl<u8>, 464>(self.this_.inner.p())
                .from_value(*get_mut_2_6(bound.p())),
            get_copy_tuple::<3, _, _, _, _, _, AggregateOfImplU8ArbitraryImpl, 600>(self.this_.inner.p())
                .from_value_then_export_spec(get_mut_3_3(bound.p())),
            {
                ContainerOfImplBaseOpKind::from_value(
                    &*get_copy_tuple::<4, _, _, _, _, _, SequenceContainerOfImplStmtSpec, 928>(self.this_.inner.p()),
                    t_2.p(),
                    get_mut_4_3(bound.p()),
                );
                t_2.live()
            },
        );
    }
}

impl AggregateOfImplFromValueClosure<StmtSpec, AggregateOfImplOpKind> {
    #[inline]
    pub unsafe fn call(
        &self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
        i_4: integral_constant<usize>,
    ) -> OptionalElementOfImplCorpusTypeTupleU8ElementOfImplCorpusType {
        let mut bound =
            bind_aggregate_value_stmt_spec(self.value, integral_constant::<i32> { _empty: 0, _of: PhantomData });
        AggregateOfImplFromValueClosureYes { _empty: 0, _of: PhantomData }.call(
            get_copy_0_3(self.this_.inner.p()).from_value(*get_mut_0_tuple_2(bound.p())),
            get_copy_1_3(self.this_.inner.p()).from_value(*get_mut_1_tuple_2(bound.p())),
            get_copy_2::<2, _, _, _, _, ElementOfImpl<OpKind>, 160>(self.this_.inner.p())
                .from_value(*get_mut_2_tuple_2(bound.p())),
            get_copy_2::<3, _, _, _, _, ArbitraryImpl<u8>, 240>(self.this_.inner.p())
                .from_value(*get_mut_3_tuple_2(bound.p())),
        )
    }
}

impl AggregateOfImplFromValueClosure<ThenExportSpec, AggregateOfImplU8ArbitraryImpl> {
    #[inline]
    pub unsafe fn call(
        &self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) -> OptionalElementOfImplCorpusTypeTupleElementOfImplCorpusType_2 {
        let mut bound =
            bind_aggregate_value_then_export_spec(self.value, integral_constant::<i32> { _empty: 0, _of: PhantomData });
        AggregateOfImplFromValueClosureThenSettleKind { _empty: 0, _of: PhantomData }.call_then_export_spec(
            get_copy_0_tuple_2(self.this_.inner.p()).from_value(*get_mut_0_4(bound.p())),
            get_copy_1_tuple_2(self.this_.inner.p()).from_value(*get_mut_1_4(bound.p())),
            get_copy_2_3::<_, _, _, 160>(self.this_.inner.p()).from_value(*get_mut_2_4(bound.p())),
        )
    }
}

impl AggregateOfImplFromValueClosure<ArrayType, AggregateOfImplYes> {
    #[inline]
    pub unsafe fn call(&self, i: integral_constant<usize>) -> OptionalElementOfImplCorpusTypeVariantTuple {
        let mut bound =
            bind_aggregate_value_array_type(self.value, integral_constant::<i32> { _empty: 0, _of: PhantomData });
        AggregateOfImplFromValueClosure0_2::<
            ArrayType,
            { RequireCustomCorpusType::Yes as i32 },
            AggregateOfImplConstructorOfClosure,
        > {
            _empty: 0,
            _of: PhantomData,
        }
        .call_element_of_impl_corpus_type_tuple(
            get_copy_aggregate_of_impl(self.this_.inner.p()).from_value_2(get_mut_tuple_ref_2(bound.p())),
        )
    }
}

impl AggregateOfImplFromValueClosure<FieldType, AggregateOfImplConstructorOfClosure> {
    #[inline]
    pub unsafe fn call(
        &self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
    ) -> OptionalElementOfImplCorpusTypeVariant_4 {
        let mut bound =
            bind_aggregate_value_field_type(self.value, integral_constant::<i32> { _empty: 0, _of: PhantomData });
        AggregateOfImplFromValueClosure1::<
            FieldType,
            { RequireCustomCorpusType::Yes as i32 },
            OneOfImplConstructorOfClosure,
            ArbitraryImplBool,
        > {
            _empty: 0,
            _of: PhantomData,
        }
        .call(
            get_copy_bool_arbitrary_impl_0(self.this_.inner.p()).from_value(get_mut_0_2(bound.p())),
            get_copy_bool_arbitrary_impl_1(self.this_.inner.p()).from_value(*get_mut_1_2(bound.p())),
        )
    }
}

impl AggregateOfImplFromValueClosure<NumType, AggregateOfImpl_2> {
    #[inline]
    pub unsafe fn call(&self, i: integral_constant<usize>) -> OptionalElementOfImplCorpusTypeTuple {
        let mut bound =
            bind_aggregate_value_num_type(self.value, integral_constant::<i32> { _empty: 0, _of: PhantomData });
        AggregateOfImplFromValueClosure0_2::<NumType, { RequireCustomCorpusType::Yes as i32 }, ElementOfImpl<ValueType>> { _empty: 0, _of: PhantomData }.call_element_of_impl_corpus_type_optional(get_copy_value_type(self.this_.inner.p()).from_value_2(get_mut_tuple_ref_2(bound.p())))
    }
}

impl AggregateOfImplFromValueClosure<RecursionGroup, AggregateOfImplSubType> {
    #[inline]
    pub unsafe fn call(&self, ret: Ptr<OptionalTupleList>, i: integral_constant<usize>, i_2: integral_constant<usize>) {
        let mut bound =
            bind_aggregate_value_recursion_group(self.value, integral_constant::<i32> { _empty: 0, _of: PhantomData });
        let a = AggregateOfImplFromValueClosureBool { _empty: 0, _of: PhantomData };
        rt::object!(OptionalVariantTuple, t => ContainerOfImplBaseSubType::from_value(&*get_copy_bool_element_of_impl_0(self.this_.inner.p()), t, get_mut_0_2(bound.p())));
        a.call(ret, t, get_copy_bool_element_of_impl_1(self.this_.inner.p()).from_value(*get_mut_1_2(bound.p())));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregateOfImplFromValueClosureUsizeUsize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregateOfImplFromValueClosureUsizeWasmOpcode {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregateOfImplFromValueClosureSourceModuleSpec {
    pub _empty: u8,
}

impl AggregateOfImplFromValueClosureSimd128Usize {
    #[inline]
    pub unsafe fn call_simd128(
        &self,
        ret: Ptr<OptionalCopyableAnyTupleCopyableAnyCopyableAny_2>,
        optional_values: Ptr<OptionalCopyableAny>,
        optional_values_2: Ptr<OptionalCopyableAny>,
        optional_values_3: Ptr<OptionalCopyableAny>,
    ) {
        if optional_values
            .cast::<__optional_storage_base<CopyableAny, __optional_destruct_base<CopyableAny>>>()
            .has_value()
            && (optional_values_2
                .cast::<__optional_storage_base<CopyableAny, __optional_destruct_base<CopyableAny>>>()
                .has_value()
                && optional_values_3
                    .cast::<__optional_storage_base<CopyableAny, __optional_destruct_base<CopyableAny>>>()
                    .has_value())
        {
            *ret.m() = {
                OptionalCopyableAnyTupleCopyableAnyCopyableAny_2::from_value(Ptr::to(
                    &mut rt::scoped(tuple::with_3_values_0_move(
                        (*optional_values).deref_move(),
                        (*optional_values_2).deref_move(),
                        (*optional_values_3).deref_move(),
                    ))
                    .0,
                ))
            };
        } else {
            *ret.m() = OptionalCopyableAnyTupleCopyableAnyCopyableAny_2::from_nullopt_t(NULLOPT);
        }
    }
}

impl AggregateOfImplFromValueClosureNoSimd128Domain {
    #[inline]
    pub unsafe fn call(
        &self,
        ret: Ptr<OptionalCopyableAnyTupleCopyableAnyCopyableAny>,
        optional_values: Ptr<OptionalCopyableAny>,
        optional_values_2: Ptr<OptionalCopyableAny>,
        optional_values_3: Ptr<OptionalCopyableAny>,
        optional_values_4: Ptr<OptionalCopyableAny>,
    ) {
        if optional_values
            .cast::<__optional_storage_base<CopyableAny, __optional_destruct_base<CopyableAny>>>()
            .has_value()
            && (optional_values_2
                .cast::<__optional_storage_base<CopyableAny, __optional_destruct_base<CopyableAny>>>()
                .has_value()
                && (optional_values_3
                    .cast::<__optional_storage_base<CopyableAny, __optional_destruct_base<CopyableAny>>>()
                    .has_value()
                    && optional_values_4
                        .cast::<__optional_storage_base<CopyableAny, __optional_destruct_base<CopyableAny>>>()
                        .has_value()))
        {
            *ret.m() = {
                OptionalCopyableAnyTupleCopyableAnyCopyableAny::from_value_tuple(Ptr::to(
                    &mut rt::scoped(
                        tuple_4::<CopyableAny, CopyableAny, CopyableAny, CopyableAny>::with_4_values_0_copyable_any(
                            (*optional_values).deref_move(),
                            (*optional_values_2).deref_move(),
                            (*optional_values_3).deref_move(),
                            (*optional_values_4).deref_move(),
                        ),
                    )
                    .0,
                ))
            };
        } else {
            *ret.m() = OptionalCopyableAnyTupleCopyableAnyCopyableAny::from_nullopt_t(NULLOPT);
        }
    }
}

impl AggregateOfImplFromValueClosureNoFuzzExtMulPairwiseTree {
    #[inline]
    pub unsafe fn call(
        &self,
        ret: Ptr<OptionalCopyableAnyTupleTuple>,
        optional_values: Ptr<OptionalCopyableAnyTupleCopyableAnyCopyableAny>,
        optional_values_2: Ptr<OptionalCopyableAny>,
        optional_values_3: optional_2<i32>,
        optional_values_4: optional_2<bool>,
    ) {
        if optional_values.cast::<OptionalStorageBaseCopyableAnyTupleCopyableAny>().has_value()
            && (optional_values_2
                .cast::<__optional_storage_base<CopyableAny, __optional_destruct_base<CopyableAny>>>()
                .has_value()
                && (optional_values_3.has_value() && optional_values_4.has_value()))
        {
            *ret.m() = {
                OptionalCopyableAnyTupleTuple::from_value_tuple(Ptr::to(
                    &mut rt::scoped(TupleCopyableAnyTupleCopyableAny::with_4_values_0_copyable_any(
                        (*optional_values).deref_move_2(),
                        (*optional_values_2).deref_move(),
                        optional_values_3.deref_move(),
                        optional_values_4.deref_move(),
                    ))
                    .0,
                ))
            };
        } else {
            *ret.m() = OptionalCopyableAnyTupleTuple::from_nullopt_t(NULLOPT);
        }
    }
}

impl
    AggregateOfImplFromValueClosure0_2<TupleStringBasicStringI8, { RequireCustomCorpusType::No as i32 }, MapImplValue>
{
    #[inline]
    pub unsafe fn call_copyable_any(
        &self,
        ret: Ptr<optional<TupleTuple<TupleCopyableAny>, OptionalMoveBaseCopyableAnyTupleTuple>>,
        optional_values: Ptr<OptionalCopyableAnyTuple>,
    ) {
        if optional_values
            .cast::<__optional_storage_base<TupleCopyableAny, __optional_destruct_base<TupleCopyableAny>>>()
            .has_value()
        {
            *ret.m() = {
                optional::<TupleTuple<TupleCopyableAny>, OptionalMoveBaseCopyableAnyTupleTuple>::from_value_copyable_any_tuple_tuple(Ptr::to(&mut rt::scoped(TupleTuple::<TupleCopyableAny>::new((*optional_values).deref_move())).0))
            };
        } else {
            *ret.m() = optional::from_nullopt_t(NULLOPT);
        }
    }
}

impl AggregateOfImplFromValueClosureNoSimd128Array {
    #[inline]
    pub unsafe fn call(
        &self,
        ret: Ptr<OptionalElementOfImplCorpusTypeTupleBool>,
        optional_values: optional_2<usize>,
        optional_values_2: Ptr<OptionalCopyableAnyTupleCopyableAnyCopyableAny_2>,
        optional_values_3: optional_2<i32>,
        optional_values_4: optional_2<bool>,
    ) {
        if optional_values.has_value()
            && (optional_values_2.cast::<OptionalStorageBaseCopyableAnyTuple>().has_value()
                && (optional_values_3.has_value() && optional_values_4.has_value()))
        {
            *ret.m() = {
                OptionalElementOfImplCorpusTypeTupleBool::from_value_tuple(Ptr::to(
                    &mut rt::scoped(
                        TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny::with_4_values_0_copyable_any_tuple(
                            *optional_values.deref_move(),
                            (*optional_values_2).deref_move(),
                            optional_values_3.deref_move(),
                            optional_values_4.deref_move(),
                        ),
                    )
                    .0,
                ))
            };
        } else {
            *ret.m() = OptionalElementOfImplCorpusTypeTupleBool::from_nullopt_t(NULLOPT);
        }
    }
}

impl AggregateOfImplFromValueClosureWasmOpcodeElementOfImpl {
    #[inline]
    pub unsafe fn call_wasm_opcode(
        &self,
        ret: Ptr<OptionalElementOfImplCorpusTypeTupleCopyableAny>,
        optional_values: optional_2<usize>,
        optional_values_2: Ptr<OptionalCopyableAny>,
        optional_values_3: Ptr<OptionalCopyableAny>,
    ) {
        if optional_values.has_value()
            && (optional_values_2
                .cast::<__optional_storage_base<CopyableAny, __optional_destruct_base<CopyableAny>>>()
                .has_value()
                && optional_values_3
                    .cast::<__optional_storage_base<CopyableAny, __optional_destruct_base<CopyableAny>>>()
                    .has_value())
        {
            *ret.m() = {
                OptionalElementOfImplCorpusTypeTupleCopyableAny::from_value(Ptr::to(
                    &mut rt::scoped(
                        tuple::<ElementOfImplCorpusType, CopyableAny, CopyableAny>::with_3_values_0_copyable_any(
                            *optional_values.deref_move(),
                            (*optional_values_2).deref_move(),
                            (*optional_values_3).deref_move(),
                        ),
                    )
                    .0,
                ))
            };
        } else {
            *ret.m() = OptionalElementOfImplCorpusTypeTupleCopyableAny::from_nullopt_t(NULLOPT);
        }
    }
}

impl AggregateOfImplFromValueClosureFloat32 {
    #[inline]
    pub unsafe fn call_usize(
        &self,
        ret: Ptr<OptionalElementOfImplCorpusTypeTupleCopyableAny_2>,
        optional_values: optional_2<usize>,
        optional_values_2: Ptr<OptionalCopyableAny>,
    ) {
        if optional_values.has_value()
            && optional_values_2
                .cast::<__optional_storage_base<CopyableAny, __optional_destruct_base<CopyableAny>>>()
                .has_value()
        {
            *ret.m() = {
                OptionalElementOfImplCorpusTypeTupleCopyableAny_2::from_value_element_of_impl_corpus_type(Ptr::to(
                    &mut rt::scoped(TupleElementOfImplCorpusTypeCopyableAny::new(
                        *optional_values.deref_move(),
                        (*optional_values_2).deref_move(),
                    ))
                    .0,
                ))
            };
        } else {
            *ret.m() = OptionalElementOfImplCorpusTypeTupleCopyableAny_2::from_nullopt_t(NULLOPT);
        }
    }
}

impl AggregateOfImplFromValueClosureNoWasmOpcode {
    #[inline]
    pub unsafe fn call(
        &self,
        ret: Ptr<OptionalElementOfImplCorpusTypeTupleCopyableAny_3>,
        optional_values: optional_2<usize>,
        optional_values_2: optional_2<usize>,
        optional_values_3: Ptr<OptionalCopyableAny>,
        optional_values_4: Ptr<OptionalCopyableAny>,
    ) {
        if optional_values.has_value()
            && (optional_values_2.has_value()
                && (optional_values_3
                    .cast::<__optional_storage_base<CopyableAny, __optional_destruct_base<CopyableAny>>>()
                    .has_value()
                    && optional_values_4
                        .cast::<__optional_storage_base<CopyableAny, __optional_destruct_base<CopyableAny>>>()
                        .has_value()))
        {
            *ret.m() = {
                OptionalElementOfImplCorpusTypeTupleCopyableAny_3::from_value_tuple(Ptr::to(
                    &mut rt::scoped(tuple_4::<
                        ElementOfImplCorpusType,
                        ElementOfImplCorpusType,
                        CopyableAny,
                        CopyableAny,
                    >::with_4_values_0_element_of_impl_corpus_type(
                        *optional_values.deref_move(),
                        *optional_values_2.deref_move(),
                        (*optional_values_3).deref_move(),
                        (*optional_values_4).deref_move(),
                    ))
                    .0,
                ))
            };
        } else {
            *ret.m() = OptionalElementOfImplCorpusTypeTupleCopyableAny_3::from_nullopt_t(NULLOPT);
        }
    }
}

impl AggregateOfImplFromValueClosureUsizeUsize {
    #[inline]
    pub unsafe fn call(
        &self,
        ret: Ptr<OptionalElementOfImplCorpusTypeTupleCopyableAnyTuple>,
        optional_values: optional_2<usize>,
        optional_values_2: optional_2<usize>,
        optional_values_3: optional_2<usize>,
        optional_values_4: Ptr<OptionalCopyableAnyTupleCopyableAnyCopyableAny>,
        mut optional_values_5: optional_3<array<u8, 16>>,
        mut optional_values_6: optional_3<array<u8, 16>>,
        mut optional_values_7: optional_3<array<u8, 16>>,
        mut optional_values_8: optional_3<array<u8, 16>>,
        mut optional_values_9: optional_3<array<u8, 16>>,
        mut optional_values_10: optional_3<array<u8, 16>>,
        optional_values_11: optional_2<i32>,
        optional_values_12: optional_2<bool>,
    ) {
        if optional_values.has_value()
            && (optional_values_2.has_value()
                && (optional_values_3.has_value()
                    && (optional_values_4.cast::<OptionalStorageBaseCopyableAnyTupleCopyableAny>().has_value()
                        && (optional_values_5.p().cast::<OptionalStorageBaseU8Array>().has_value_2()
                            && (optional_values_6.p().cast::<OptionalStorageBaseU8Array>().has_value_2()
                                && (optional_values_7.p().cast::<OptionalStorageBaseU8Array>().has_value_2()
                                    && (optional_values_8.p().cast::<OptionalStorageBaseU8Array>().has_value_2()
                                        && (optional_values_9
                                            .p()
                                            .cast::<OptionalStorageBaseU8Array>()
                                            .has_value_2()
                                            && (optional_values_10
                                                .p()
                                                .cast::<OptionalStorageBaseU8Array>()
                                                .has_value_2()
                                                && (optional_values_11.has_value()
                                                    && optional_values_12.has_value()))))))))))
        {
            rt::object!(
                TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2,
                t = TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2::construct_with_12_values::<
                    ElementOfImplCorpusType,
                    Ptr<array<u8, 16>>,
                    Ptr<i32>,
                    Ptr<bool>,
                >(
                    *optional_values.deref_move(),
                    *optional_values_2.deref_move(),
                    *optional_values_3.deref_move(),
                    (*optional_values_4).deref_move_2(),
                    optional_values_5.deref_move(),
                    optional_values_6.deref_move(),
                    optional_values_7.deref_move(),
                    optional_values_8.deref_move(),
                    optional_values_9.deref_move(),
                    optional_values_10.deref_move(),
                    optional_values_11.deref_move(),
                    optional_values_12.deref_move()
                )
            );
            ret.construct_from_value(t);
        } else {
            ret.construct_from_nullopt_t(NULLOPT);
        }
    }
}

impl AggregateOfImplFromValueClosureUsizeWasmOpcode {
    #[inline]
    pub unsafe fn call(
        &self,
        ret: Ptr<OptionalElementOfImplCorpusTypeTupleElementOfImplCorpusType>,
        optional_values: optional_2<usize>,
        optional_values_2: optional_2<usize>,
        optional_values_3: optional_2<usize>,
        optional_values_4: optional_2<usize>,
        optional_values_5: Ptr<OptionalCopyableAnyTupleCopyableAny>,
        mut optional_values_6: OptionalElementOfImplCorpusTypeVariantI32,
        optional_values_7: optional_2<u8>,
        optional_values_8: optional_2<i32>,
        optional_values_9: optional_2<bool>,
    ) {
        if optional_values.has_value()
            && (optional_values_2.has_value()
                && (optional_values_3.has_value()
                    && (optional_values_4.has_value()
                        && (optional_values_5
                            .cast::<__optional_storage_base<
                                TupleCopyableAnyCopyableAny,
                                __optional_destruct_base<TupleCopyableAnyCopyableAny>,
                            >>()
                            .has_value()
                            && (optional_values_6
                                .p()
                                .cast::<OptionalStorageBaseElementOfImplCorpusTypeVariantI32>()
                                .has_value_2()
                                && (optional_values_7.has_value()
                                    && (optional_values_8.has_value() && optional_values_9.has_value())))))))
        {
            *ret.m() = {
                OptionalElementOfImplCorpusTypeTupleElementOfImplCorpusType::from_value_element_of_impl_corpus_type(Ptr::to(&mut rt::scoped(TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny::new_element_of_impl_corpus_type(*optional_values.deref_move(), *optional_values_2.deref_move(), *optional_values_3.deref_move(), *optional_values_4.deref_move(), (*optional_values_5).deref_move(), optional_values_6.deref_move(), optional_values_7.deref_move(), optional_values_8.deref_move(), optional_values_9.deref_move())).0))
            };
        } else {
            *ret.m() = OptionalElementOfImplCorpusTypeTupleElementOfImplCorpusType::from_nullopt_t(NULLOPT);
        }
    }
}

impl AggregateOfImplFromValueClosureSourceModuleSpec {
    #[inline]
    pub unsafe fn call(
        &self,
        ret: Ptr<OptionalU8TupleList_2>,
        optional_values: Ptr<OptionalU8List>,
        optional_values_2: optional_2<usize>,
        optional_values_3: optional_2<u8>,
        mut optional_values_4: OptionalElementOfImplCorpusTypeTupleElementOfImplCorpusType_2,
        optional_values_5: Ptr<OptionalElementOfImplCorpusTypeListElementOfImplCorpusType>,
    ) {
        if optional_values.cast::<OptionalStorageBaseU8List>().has_value()
            && (optional_values_2.has_value()
                && (optional_values_3.has_value()
                    && (optional_values_4
                        .p()
                        .cast::<OptionalStorageBaseElementOfImplCorpusTypeTupleU8>()
                        .has_value_2()
                        && optional_values_5
                            .cast::<__optional_storage_base<
                                ListElementOfImplCorpusType,
                                __optional_destruct_base<ListElementOfImplCorpusType>,
                            >>()
                            .has_value())))
        {
            rt::object!(
                t = TupleU8ListU8::construct(
                    (*optional_values).deref_move(),
                    optional_values_2.deref_move(),
                    optional_values_3.deref_move(),
                    optional_values_4.deref_move(),
                    (*optional_values_5).deref_move()
                )
            );
            ret.construct_from_value(t);
        } else {
            *ret.m() = OptionalU8TupleList_2::from_nullopt_t(NULLOPT);
        }
    }
}

impl AggregateOfImplFromValueClosureYes {
    #[inline]
    pub unsafe fn call(
        &self,
        optional_values: optional_2<usize>,
        optional_values_2: optional_2<usize>,
        optional_values_3: optional_2<usize>,
        optional_values_4: optional_2<u8>,
    ) -> OptionalElementOfImplCorpusTypeTupleU8ElementOfImplCorpusType {
        if optional_values.has_value()
            && (optional_values_2.has_value() && (optional_values_3.has_value() && optional_values_4.has_value()))
        {
            OptionalElementOfImplCorpusTypeTupleU8ElementOfImplCorpusType::from_value_2(Ptr::to(
                &mut tuple_4::with_4_values_0(
                    *optional_values.deref_move(),
                    *optional_values_2.deref_move(),
                    *optional_values_3.deref_move(),
                    *optional_values_4.deref_move(),
                ),
            ))
        } else {
            OptionalElementOfImplCorpusTypeTupleU8ElementOfImplCorpusType::from_nullopt_t(NULLOPT)
        }
    }
}

impl AggregateOfImplFromValueClosureThenSettleKind {
    #[inline]
    pub unsafe fn call_then_export_spec(
        &self,
        optional_values: optional_2<usize>,
        optional_values_2: optional_2<usize>,
        optional_values_3: optional_2<u8>,
    ) -> OptionalElementOfImplCorpusTypeTupleElementOfImplCorpusType_2 {
        if optional_values.has_value() && (optional_values_2.has_value() && optional_values_3.has_value()) {
            OptionalElementOfImplCorpusTypeTupleElementOfImplCorpusType_2::from_value_2(Ptr::to(
                &mut tuple::with_3_values_0(
                    *optional_values.deref_move(),
                    *optional_values_2.deref_move(),
                    *optional_values_3.deref_move(),
                ),
            ))
        } else {
            OptionalElementOfImplCorpusTypeTupleElementOfImplCorpusType_2::from_nullopt_t(NULLOPT)
        }
    }
}

impl
    AggregateOfImplFromValueClosure0_2<
        ArrayType,
        { RequireCustomCorpusType::Yes as i32 },
        AggregateOfImplConstructorOfClosure,
    >
{
    #[inline]
    pub unsafe fn call_element_of_impl_corpus_type_tuple(
        &self,
        mut optional_values: OptionalElementOfImplCorpusTypeVariant_4,
    ) -> OptionalElementOfImplCorpusTypeVariantTuple {
        if optional_values
            .p()
            .cast::<__optional_storage_base<
                TupleElementOfImplCorpusTypeVariantVariant,
                OptionalDestructBaseTrue<TupleElementOfImplCorpusTypeVariantVariant>,
            >>()
            .has_value_2()
        {
            OptionalElementOfImplCorpusTypeVariantTuple::from_value_2(Ptr::to(
                &mut TupleElementOfImplCorpusTypeTuple::new(optional_values.deref_move_3()),
            ))
        } else {
            OptionalElementOfImplCorpusTypeVariantTuple::from_nullopt_t(NULLOPT)
        }
    }
}

impl
    AggregateOfImplFromValueClosure1<
        FieldType,
        { RequireCustomCorpusType::Yes as i32 },
        OneOfImplConstructorOfClosure,
        ArbitraryImplBool,
    >
{
    #[inline]
    pub unsafe fn call(
        &self,
        mut optional_values: optional<
            variant_2<8, CopyAssignmentElementOfImplCorpusTypeTuple>,
            OptionalMoveBaseElementOfImplCorpusTypeVariantVariant,
        >,
        optional_values_2: optional_2<bool>,
    ) -> OptionalElementOfImplCorpusTypeVariant_4 {
        if optional_values.p().cast::<OptionalStorageBaseElementOfImplCorpusTypeVariantVariant_2>().has_value_2()
            && optional_values_2.has_value()
        {
            OptionalElementOfImplCorpusTypeVariant_4::from_value_2(Ptr::to(
                &mut TupleElementOfImplCorpusTypeVariantVariant::new(
                    optional_values.deref_move_3(),
                    *optional_values_2.deref_move(),
                ),
            ))
        } else {
            OptionalElementOfImplCorpusTypeVariant_4::from_nullopt_t(NULLOPT)
        }
    }
}

impl AggregateOfImplFromValueClosure0_2<NumType, { RequireCustomCorpusType::Yes as i32 }, ElementOfImpl<ValueType>> {
    #[inline]
    pub unsafe fn call_element_of_impl_corpus_type_optional(
        &self,
        optional_values: optional_2<usize>,
    ) -> OptionalElementOfImplCorpusTypeTuple {
        if optional_values.has_value() {
            OptionalElementOfImplCorpusTypeTuple::from_value(tuple_1_3::from_move(*optional_values.deref_move()))
        } else {
            OptionalElementOfImplCorpusTypeTuple::from_nullopt_t(NULLOPT)
        }
    }
}

impl AggregateOfImplFromValueClosureBool {
    #[inline]
    pub unsafe fn call(
        &self,
        ret: Ptr<OptionalTupleList>,
        optional_values: Ptr<OptionalVariantTuple>,
        optional_values_2: optional_2<usize>,
    ) {
        if optional_values.cast::<OptionalStorageBaseVariantTuple>().has_value() && optional_values_2.has_value() {
            rt::object!(t = TupleVariant::construct((*optional_values).deref_move(), optional_values_2.deref_move()));
            ret.construct_from_value(t);
        } else {
            *ret.m() = OptionalTupleList::from_nullopt_t(NULLOPT);
        }
    }
}

impl AggregateOfImplValidateCorpusValueClosure<AggregateOfImplI32ArbitraryImpl, array<i32, 4>> {
    #[inline]
    pub unsafe fn call_with_4_args(
        &self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
        i_4: integral_constant<usize>,
    ) {
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s = get_copy_0_3(self.this_.inner.p()).validate_corpus_value(get_value::<0, _, _>(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value in aggregate"));
                t.live()
            });
        }
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s = get_copy_1_3(self.this_.inner.p()).validate_corpus_value(get_value::<1, _, _>(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value in aggregate"));
                t.live()
            });
        }
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s = get_copy_2::<2, _, _, _, _, ArbitraryImpl<i32>, 224>(self.this_.inner.p()).validate_corpus_value(get_value::<2, _, _>(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value in aggregate"));
                t.live()
            });
        }
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s = get_copy_2::<3, _, _, _, _, ArbitraryImpl<i32>, 336>(self.this_.inner.p()).validate_corpus_value(get_value::<3, _, _>(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value in aggregate"));
                t.live()
            });
        }
    }
}

impl AggregateOfImplValidateCorpusValueClosure<AggregateOfImplU8InRangeImplU8, array<u8, 16>> {
    #[inline]
    pub unsafe fn call_with_16_args(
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
        i_10: integral_constant<usize>,
        i_11: integral_constant<usize>,
        i_12: integral_constant<usize>,
        i_13: integral_constant<usize>,
        i_14: integral_constant<usize>,
        i_15: integral_constant<usize>,
        i_16: integral_constant<usize>,
    ) {
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s = get_copy_u8_in_range_impl_0(self.this_.inner.p()).validate_corpus_value(get_value::<0, _, _>(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value in aggregate"));
                t.live()
            });
        }
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s = get_copy_u8_in_range_impl_1(self.this_.inner.p()).validate_corpus_value(get_value::<1, _, _>(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value in aggregate"));
                t.live()
            });
        }
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s = get_copy_u8::<2, 272>(self.this_.inner.p()).validate_corpus_value(get_value::<2, _, _>(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value in aggregate"));
                t.live()
            });
        }
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s = get_copy_u8::<3, 408>(self.this_.inner.p()).validate_corpus_value(get_value::<3, _, _>(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value in aggregate"));
                t.live()
            });
        }
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s = get_copy_u8::<4, 544>(self.this_.inner.p()).validate_corpus_value(get_value::<4, _, _>(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value in aggregate"));
                t.live()
            });
        }
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s = get_copy_u8::<5, 680>(self.this_.inner.p()).validate_corpus_value(get_value::<5, _, _>(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value in aggregate"));
                t.live()
            });
        }
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s = get_copy_u8::<6, 816>(self.this_.inner.p()).validate_corpus_value(get_value::<6, _, _>(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value in aggregate"));
                t.live()
            });
        }
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s = get_copy_u8::<7, 952>(self.this_.inner.p()).validate_corpus_value(get_value::<7, _, _>(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value in aggregate"));
                t.live()
            });
        }
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s = get_copy_u8::<8, 1088>(self.this_.inner.p()).validate_corpus_value(get_value::<8, _, _>(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value in aggregate"));
                t.live()
            });
        }
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s = get_copy_u8::<9, 1224>(self.this_.inner.p()).validate_corpus_value(get_value::<9, _, _>(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value in aggregate"));
                t.live()
            });
        }
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s = get_copy_u8::<10, 1360>(self.this_.inner.p()).validate_corpus_value(get_value::<10, _, _>(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value in aggregate"));
                t.live()
            });
        }
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s = get_copy_u8::<11, 1496>(self.this_.inner.p()).validate_corpus_value(get_value::<11, _, _>(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value in aggregate"));
                t.live()
            });
        }
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s = get_copy_u8::<12, 1632>(self.this_.inner.p()).validate_corpus_value(get_value::<12, _, _>(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value in aggregate"));
                t.live()
            });
        }
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s = get_copy_u8::<13, 1768>(self.this_.inner.p()).validate_corpus_value(get_value::<13, _, _>(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value in aggregate"));
                t.live()
            });
        }
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s = get_copy_u8::<14, 1904>(self.this_.inner.p()).validate_corpus_value(get_value::<14, _, _>(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value in aggregate"));
                t.live()
            });
        }
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s = get_copy_u8::<15, 2040>(self.this_.inner.p()).validate_corpus_value(get_value::<15, _, _>(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value in aggregate"));
                t.live()
            });
        }
    }
}

impl AggregateOfImplValidateCorpusValueClosure<AggregateOfImplSimd128, TupleCopyableAnyCopyableAny> {
    #[inline]
    pub unsafe fn call_with_2_args_simd128(&self, i: integral_constant<usize>, i_2: integral_constant<usize>) {
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s = get_copy_simd128_0(self.this_.inner.p()).validate_corpus_value::<ReversibleMapImplArbitrarySimdClosure>(get_copy_copyable_any_copyable_any_0(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value in aggregate"));
                t.live()
            });
        }
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s = get_copy_simd128_1(self.this_.inner.p()).validate_corpus_value::<ReversibleMapImplArbitrarySimdClosure>(get_copy_copyable_any_copyable_any_1(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value in aggregate"));
                t.live()
            });
        }
    }
}

impl AggregateOfImplValidateCorpusValueClosureSimd128 {
    #[inline]
    pub unsafe fn call_with_3_args(
        &self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) {
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s = get_copy_0_tuple(self.this_.inner.p()).validate_corpus_value::<ReversibleMapImplArbitrarySimdClosure>(get_copy_0_tuple(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value in aggregate"));
                t.live()
            });
        }
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s = get_copy_1_tuple(self.this_.inner.p()).validate_corpus_value::<ReversibleMapImplArbitrarySimdClosure>(get_copy_1_tuple(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value in aggregate"));
                t.live()
            });
        }
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s = get_copy_2_2(self.this_.inner.p()).validate_corpus_value::<ReversibleMapImplArbitrarySimdClosure>(get_copy_2_2(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value in aggregate"));
                t.live()
            });
        }
    }
}

impl AggregateOfImplValidateCorpusValueClosure4 {
    #[inline]
    pub unsafe fn call_with_4_args(
        &self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
        i_4: integral_constant<usize>,
    ) {
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s = get_copy_0_2(self.this_.inner.p()).validate_corpus_value::<ReversibleMapImplArbitrarySimdClosure>(get_copy_0_2(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value in aggregate"));
                t.live()
            });
        }
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s = get_copy_1_2(self.this_.inner.p()).validate_corpus_value::<ReversibleMapImplArbitrarySimdClosure>(get_copy_1_2(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value in aggregate"));
                t.live()
            });
        }
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s = get_copy_2_tuple(self.this_.inner.p()).validate_corpus_value::<ReversibleMapImplArbitrarySimdClosure>(get_copy_2_tuple(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value in aggregate"));
                t.live()
            });
        }
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s = get_copy_3_2(self.this_.inner.p()).validate_corpus_value::<ReversibleMapImplArbitrarySimdClosure>(get_copy_3_2(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value in aggregate"));
                t.live()
            });
        }
    }
}

impl AggregateOfImplValidateCorpusValueClosure<AggregateOfImplStringValue, TupleStringBasicStringCopyableAny> {
    #[inline]
    pub unsafe fn call_with_2_args_string(&self, i: integral_constant<usize>, i_2: integral_constant<usize>) {
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s => ContainerOfImplBaseI8CharTraits::validate_corpus_value(&*get_copy_value_0(self.this_.inner.p()), s.p(), get_copy_copyable_any_string_0(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value in aggregate"));
                t.live()
            });
        }
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s = get_copy_value_1(self.this_.inner.p()).validate_corpus_value_2(get_copy_copyable_any_string_1(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value in aggregate"));
                t.live()
            });
        }
    }
}

impl AggregateOfImplValidateCorpusValueClosure<AggregateOfImplU8SequenceContainerOfImplBool, TupleI32I32U8Allocator> {
    #[inline]
    pub unsafe fn call_with_4_args(
        &self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
        i_4: integral_constant<usize>,
    ) {
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s = get_copy_0_3(self.this_.inner.p()).validate_corpus_value(get_copy_0_2(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value in aggregate"));
                t.live()
            });
        }
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s = get_copy_1_3(self.this_.inner.p()).validate_corpus_value(get_copy_1_2(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value in aggregate"));
                t.live()
            });
        }
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s => ContainerOfImplBaseU8::validate_corpus_value(&*get_copy_2::<2, _, _, _, _, SequenceContainerOfImplU8, 224>(self.this_.inner.p()), s.p(), get_copy_2_tuple(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value in aggregate"));
                t.live()
            });
        }
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s = get_copy_2::<3, _, _, _, _, ArbitraryImplBool, 584>(self.this_.inner.p()).validate_corpus_value(get_copy_3_2(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value in aggregate"));
                t.live()
            });
        }
    }
}

impl AggregateOfImplValidateCorpusValueClosure<AggregateOfImplU8SequenceContainerOfImplI32, TupleI32I32U8> {
    #[inline]
    pub unsafe fn call_with_3_args(
        &self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) {
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s = get_copy_0_tuple_2(self.this_.inner.p()).validate_corpus_value(get_copy_0_tuple(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value in aggregate"));
                t.live()
            });
        }
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s = get_copy_1_tuple_2(self.this_.inner.p()).validate_corpus_value(get_copy_1_tuple(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value in aggregate"));
                t.live()
            });
        }
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s => ContainerOfImplBaseU8::validate_corpus_value(&*get_copy_2_3::<_, _, _, 224>(self.this_.inner.p()), s.p(), get_copy_2_2(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value in aggregate"));
                t.live()
            });
        }
    }
}

impl AggregateOfImplValidateCorpusValueClosure<AggregateOfImplI32, tuple_1_2> {
    #[inline]
    pub unsafe fn call_with_arg_i32(&self, i: integral_constant<usize>) {
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s = get_copy_in_range_impl(self.this_.inner.p()).validate_corpus_value(get_copy_tuple_6(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value in aggregate"));
                t.live()
            });
        }
    }
}

impl AggregateOfImplValidateCorpusValueClosure<AggregateOfImplI32InRangeImplSimd128, TupleCopyableAnyTupleCopyableAny> {
    #[inline]
    pub unsafe fn call_with_4_args(
        &self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
        i_4: integral_constant<usize>,
    ) {
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s = get_copy_0_3(self.this_.inner.p()).validate_corpus_value(get_copy_0_3(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value in aggregate"));
                t.live()
            });
        }
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s = get_copy_1_3(self.this_.inner.p()).validate_corpus_value_2(get_copy_1_3(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value in aggregate"));
                t.live()
            });
        }
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s = get_copy_2::<2, _, _, _, _, InRangeImpl<i32>, 96>(self.this_.inner.p()).validate_corpus_value(get_copy_2::<2, _, _, _, _, i32, 80>(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value in aggregate"));
                t.live()
            });
        }
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s = get_copy_2::<3, _, _, _, _, ArbitraryImplBool, 232>(self.this_.inner.p()).validate_corpus_value(get_copy_2::<3, _, _, _, _, bool, 84>(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value in aggregate"));
                t.live()
            });
        }
    }
}

impl AggregateOfImplValidateCorpusValueClosure<AggregateOfImplFn, TupleTuple<TupleCopyableAny>> {
    #[inline]
    pub unsafe fn call_with_arg_string(&self, i: integral_constant<usize>) {
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s = get_copy_fn_map_impl(self.this_.inner.p()).validate_corpus_value(get_copy_tuple_tuple(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value in aggregate"));
                t.live()
            });
        }
    }
}

impl AggregateOfImplValidateCorpusValueClosure<AggregateOfImplI32Vector, TupleI32VectorI32> {
    #[inline]
    pub unsafe fn call_with_2_args_i32(&self, i: integral_constant<usize>, i_2: integral_constant<usize>) {
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s => ContainerOfImplBaseI32::validate_corpus_value(&*get_copy_i32_in_range_impl_0(self.this_.inner.p()), s.p(), get_copy_i32_i32_vector_0(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value in aggregate"));
                t.live()
            });
        }
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s = get_copy_i32_in_range_impl_1(self.this_.inner.p()).validate_corpus_value(get_copy_i32_i32_vector_1(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value in aggregate"));
                t.live()
            });
        }
    }
}

impl AggregateOfImplValidateCorpusValueClosure<AggregateOfImplModuleGraphSpec, TupleU8Tuple> {
    #[inline]
    pub unsafe fn call_with_arg_module_graph_spec(&self, i: integral_constant<usize>) {
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s = get_copy_aggregate_of_impl(self.this_.inner.p()).validate_corpus_value(get_copy_tuple_list(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value in aggregate"));
                t.live()
            });
        }
    }
}

impl
    AggregateOfImplValidateCorpusValueClosure<
        AggregateOfImplI32InRangeImplWasmOpcode,
        TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
    >
{
    #[inline]
    pub unsafe fn call_with_4_args(
        &self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
        i_4: integral_constant<usize>,
    ) {
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s = get_copy_0_3(self.this_.inner.p()).validate_corpus_value(*get_copy_0_2(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value in aggregate"));
                t.live()
            });
        }
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s = get_copy_1_3(self.this_.inner.p()).validate_corpus_value(get_copy_1_2(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value in aggregate"));
                t.live()
            });
        }
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s = get_copy_2::<2, _, _, _, _, InRangeImpl<i32>, 160>(self.this_.inner.p()).validate_corpus_value(get_copy_2_tuple(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value in aggregate"));
                t.live()
            });
        }
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s = get_copy_2::<3, _, _, _, _, ArbitraryImplBool, 296>(self.this_.inner.p()).validate_corpus_value(get_copy_3_2(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value in aggregate"));
                t.live()
            });
        }
    }
}

impl AggregateOfImplValidateCorpusValueClosureFloat32 {
    #[inline]
    pub unsafe fn call_with_3_args(
        &self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) {
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s = get_copy_0_tuple_2(self.this_.inner.p()).validate_corpus_value(*get_copy_0_tuple(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value in aggregate"));
                t.live()
            });
        }
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s = get_copy_1_tuple_2(self.this_.inner.p()).validate_corpus_value::<ReversibleMapImplArbitraryFloat32Closure>(get_copy_1_tuple(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value in aggregate"));
                t.live()
            });
        }
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s = get_copy_2_3::<_, _, _, 88>(self.this_.inner.p()).validate_corpus_value::<ReversibleMapImplArbitraryFloat32Closure>(get_copy_2_2(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value in aggregate"));
                t.live()
            });
        }
    }
}

impl AggregateOfImplValidateCorpusValueClosure<AggregateOfImplWasmOpcode, TupleElementOfImplCorpusTypeCopyableAny> {
    #[inline]
    pub unsafe fn call_with_2_args_wasm_opcode(&self, i: integral_constant<usize>, i_2: integral_constant<usize>) {
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s = get_copy_float32_domain_0(self.this_.inner.p()).validate_corpus_value(*get_copy_copyable_any_element_of_impl_corpus_type_0(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value in aggregate"));
                t.live()
            });
        }
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s = get_copy_float32_domain_1(self.this_.inner.p()).validate_corpus_value::<ReversibleMapImplArbitraryFloat32Closure>(get_copy_copyable_any_element_of_impl_corpus_type_1(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value in aggregate"));
                t.live()
            });
        }
    }
}

impl AggregateOfImplValidateCorpusValueClosureWasmOpcode {
    #[inline]
    pub unsafe fn call_with_4_args(
        &self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
        i_4: integral_constant<usize>,
    ) {
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s = get_copy_0_3(self.this_.inner.p()).validate_corpus_value(*get_copy_0_2(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value in aggregate"));
                t.live()
            });
        }
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s = get_copy_1_3(self.this_.inner.p()).validate_corpus_value(*get_copy_1_2(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value in aggregate"));
                t.live()
            });
        }
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s = get_copy_2::<2, _, _, _, _, Domain<Simd128>, 160>(self.this_.inner.p()).validate_corpus_value::<ReversibleMapImplArbitrarySimdClosure>(get_copy_2_tuple(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value in aggregate"));
                t.live()
            });
        }
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s = get_copy_2::<3, _, _, _, _, FilterImpl<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>, 168>(self.this_.inner.p()).validate_corpus_value(get_copy_3_2(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value in aggregate"));
                t.live()
            });
        }
    }
}

impl
    AggregateOfImplValidateCorpusValueClosure<
        AggregateOfImplWasmOpcodeElementOfImplSimd128,
        TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2,
    >
{
    #[inline]
    pub unsafe fn call_with_12_args(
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
        i_10: integral_constant<usize>,
        i_11: integral_constant<usize>,
        i_12: integral_constant<usize>,
    ) {
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s = get_copy_0_8(self.this_.inner.p()).validate_corpus_value(*get_copy_0_8(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value in aggregate"));
                t.live()
            });
        }
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s = get_copy_1_8(self.this_.inner.p()).validate_corpus_value(*get_copy_1_8(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value in aggregate"));
                t.live()
            });
        }
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s = get_copy_3::<2, _, _, _, _, _, ElementOfImplWasmOpcode, 160>(self.this_.inner.p()).validate_corpus_value(*get_copy_3::<2, _, _, _, _, _, ElementOfImplCorpusType, 16>(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value in aggregate"));
                t.live()
            });
        }
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s = get_copy_3::<3, _, _, _, _, _, AggregateOfImplSimd128DomainSimd128Domain, 240>(self.this_.inner.p()).validate_corpus_value(get_copy_3::<3, _, _, _, _, _, tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>, 24>(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value in aggregate"));
                t.live()
            });
        }
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s = get_copy_3::<4, _, _, _, _, _, AggregateOfImplU8InRangeImplU8, 328>(self.this_.inner.p()).validate_corpus_value(get_copy_3::<4, _, _, _, _, _, array<u8, 16>, 88>(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value in aggregate"));
                t.live()
            });
        }
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s = get_copy_3::<5, _, _, _, _, _, AggregateOfImplU8InRangeImplU8, 2560>(self.this_.inner.p()).validate_corpus_value(get_copy_3::<5, _, _, _, _, _, array<u8, 16>, 104>(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value in aggregate"));
                t.live()
            });
        }
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s = get_copy_3::<6, _, _, _, _, _, AggregateOfImplU8InRangeImplU8, 4792>(self.this_.inner.p()).validate_corpus_value(get_copy_3::<6, _, _, _, _, _, array<u8, 16>, 120>(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value in aggregate"));
                t.live()
            });
        }
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s = get_copy_3::<7, _, _, _, _, _, AggregateOfImplU8InRangeImplU8, 7024>(self.this_.inner.p()).validate_corpus_value(get_copy_3::<7, _, _, _, _, _, array<u8, 16>, 136>(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value in aggregate"));
                t.live()
            });
        }
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s = get_copy_3::<8, _, _, _, _, _, AggregateOfImplU8InRangeImplU8, 9256>(self.this_.inner.p()).validate_corpus_value(get_copy_3::<8, _, _, _, _, _, array<u8, 16>, 152>(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value in aggregate"));
                t.live()
            });
        }
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s = get_copy_3::<9, _, _, _, _, _, AggregateOfImplU8InRangeImplU8, 11488>(self.this_.inner.p()).validate_corpus_value(get_copy_3::<9, _, _, _, _, _, array<u8, 16>, 168>(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value in aggregate"));
                t.live()
            });
        }
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s = get_copy_3::<10, _, _, _, _, _, InRangeImpl<i32>, 13720>(self.this_.inner.p()).validate_corpus_value(get_copy_3::<10, _, _, _, _, _, i32, 184>(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value in aggregate"));
                t.live()
            });
        }
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s = get_copy_3::<11, _, _, _, _, _, ArbitraryImplBool, 13856>(self.this_.inner.p()).validate_corpus_value(get_copy_3::<11, _, _, _, _, _, bool, 188>(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value in aggregate"));
                t.live()
            });
        }
    }
}

impl
    AggregateOfImplValidateCorpusValueClosure<
        AggregateOfImplWasmOpcodeElementOfImplWasmOpcode,
        TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
    >
{
    #[inline]
    pub unsafe fn call_with_9_args(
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
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s = get_copy_0_9(self.this_.inner.p()).validate_corpus_value(*get_copy_0_9(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value in aggregate"));
                t.live()
            });
        }
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s = get_copy_1_9(self.this_.inner.p()).validate_corpus_value(*get_copy_1_9(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value in aggregate"));
                t.live()
            });
        }
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s = get_copy_4::<2, _, _, _, _, _, _, ElementOfImplWasmOpcode, 160>(self.this_.inner.p()).validate_corpus_value(*get_copy_4::<2, _, _, _, _, _, _, ElementOfImplCorpusType, 16>(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value in aggregate"));
                t.live()
            });
        }
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s = get_copy_4::<3, _, _, _, _, _, _, ElementOfImplWasmOpcode, 240>(self.this_.inner.p()).validate_corpus_value(*get_copy_4::<3, _, _, _, _, _, _, ElementOfImplCorpusType, 24>(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value in aggregate"));
                t.live()
            });
        }
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s = get_copy_4::<4, _, _, _, _, _, _, AggregateOfImplSimd128, 320>(self.this_.inner.p()).validate_corpus_value(get_copy_4::<4, _, _, _, _, _, _, TupleCopyableAnyCopyableAny, 32>(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value in aggregate"));
                t.live()
            });
        }
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s = get_copy_4::<5, _, _, _, _, _, _, OneOfImplI32, 392>(self.this_.inner.p()).validate_corpus_value(get_copy_4::<5, _, _, _, _, _, _, variant_3<__traits_2<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>, 64>(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value in aggregate"));
                t.live()
            });
        }
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s = get_copy_4::<6, _, _, _, _, _, _, InRangeImpl<u8>, 640>(self.this_.inner.p()).validate_corpus_value(get_copy_4::<6, _, _, _, _, _, _, u8, 80>(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value in aggregate"));
                t.live()
            });
        }
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s = get_copy_4::<7, _, _, _, _, _, _, InRangeImpl<i32>, 776>(self.this_.inner.p()).validate_corpus_value(get_copy_4::<7, _, _, _, _, _, _, i32, 84>(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value in aggregate"));
                t.live()
            });
        }
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s = get_copy_4::<8, _, _, _, _, _, _, ArbitraryImplBool, 912>(self.this_.inner.p()).validate_corpus_value(get_copy_4::<8, _, _, _, _, _, _, bool, 88>(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value in aggregate"));
                t.live()
            });
        }
    }
}

impl AggregateOfImplValidateCorpusValueClosure<AggregateOfImplDriverActionKind, TupleElementOfImplCorpusTypeU8> {
    #[inline]
    pub unsafe fn call_with_2_args_driver_action_spec(
        &self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
    ) {
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s = get_copy_arbitrary_impl_0(self.this_.inner.p()).validate_corpus_value(*get_copy_u8_0(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value in aggregate"));
                t.live()
            });
        }
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s = get_copy_arbitrary_impl_1(self.this_.inner.p()).validate_corpus_value(get_copy_u8_1(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value in aggregate"));
                t.live()
            });
        }
    }
}

impl AggregateOfImplValidateCorpusValueClosure<AggregateOfImplU8, TupleU8ElementOfImplCorpusType> {
    #[inline]
    pub unsafe fn call_with_2_args_edge_spec(&self, i: integral_constant<usize>, i_2: integral_constant<usize>) {
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s = get_copy_edge_kind_0(self.this_.inner.p()).validate_corpus_value(get_copy_element_of_impl_corpus_type_0_u8(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value in aggregate"));
                t.live()
            });
        }
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s = get_copy_edge_kind_1(self.this_.inner.p()).validate_corpus_value(*get_copy_element_of_impl_corpus_type_1_u8(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value in aggregate"));
                t.live()
            });
        }
    }
}

impl AggregateOfImplValidateCorpusValueClosure<AggregateOfImplDriverActionSpec, TupleU8ListTupleU8> {
    #[inline]
    pub unsafe fn call_with_3_args(
        &self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) {
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s => ContainerOfImplBaseU8InRangeImpl::validate_corpus_value(&*get_copy_0_tuple_2(self.this_.inner.p()), s.p(), get_copy_0_tuple_2(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value in aggregate"));
                t.live()
            });
        }
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s => ContainerOfImplBaseSyntheticModuleKind::validate_corpus_value(&*get_copy_1_tuple_2(self.this_.inner.p()), s.p(), get_copy_1_tuple_2(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value in aggregate"));
                t.live()
            });
        }
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s => ContainerOfImplBaseDriverActionSpec::validate_corpus_value(&*get_copy_2_3::<_, _, _, 1880>(self.this_.inner.p()), s.p(), get_copy_2_3::<_, _, _, 48>(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value in aggregate"));
                t.live()
            });
        }
    }
}

impl AggregateOfImplValidateCorpusValueClosure<AggregateOfImplU8InRangeImplSourceModuleSpec, TupleU8ListU8> {
    #[inline]
    pub unsafe fn call_with_5_args(
        &self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
        i_4: integral_constant<usize>,
        i_5: integral_constant<usize>,
    ) {
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s => ContainerOfImplBaseEdgeSpec::validate_corpus_value(&*get_copy_0_6(self.this_.inner.p()), s.p(), get_copy_0_6(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value in aggregate"));
                t.live()
            });
        }
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s = get_copy_1_7(self.this_.inner.p()).validate_corpus_value(*get_copy_1_7(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value in aggregate"));
                t.live()
            });
        }
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s = get_copy_tuple::<2, _, _, _, _, _, InRangeImpl<u8>, 464>(self.this_.inner.p()).validate_corpus_value(get_copy_tuple::<2, _, _, _, _, _, u8, 32>(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value in aggregate"));
                t.live()
            });
        }
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s = get_copy_tuple::<3, _, _, _, _, _, AggregateOfImplU8ArbitraryImpl, 600>(self.this_.inner.p()).validate_corpus_value(get_copy_tuple::<3, _, _, _, _, _, tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>, 40>(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value in aggregate"));
                t.live()
            });
        }
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s => ContainerOfImplBaseOpKind::validate_corpus_value(&*get_copy_tuple::<4, _, _, _, _, _, SequenceContainerOfImplStmtSpec, 928>(self.this_.inner.p()), s.p(), get_copy_tuple::<4, _, _, _, _, _, ListElementOfImplCorpusType, 64>(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value in aggregate"));
                t.live()
            });
        }
    }
}

impl AggregateOfImplValidateCorpusValueClosureOpKind {
    #[inline]
    pub unsafe fn call_with_4_args(
        &self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
        i_4: integral_constant<usize>,
    ) {
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s = get_copy_0_3(self.this_.inner.p()).validate_corpus_value(*get_copy_0_2(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value in aggregate"));
                t.live()
            });
        }
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s = get_copy_1_3(self.this_.inner.p()).validate_corpus_value(*get_copy_1_2(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value in aggregate"));
                t.live()
            });
        }
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s = get_copy_2::<2, _, _, _, _, ElementOfImpl<OpKind>, 160>(self.this_.inner.p()).validate_corpus_value(*get_copy_2_tuple(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value in aggregate"));
                t.live()
            });
        }
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s = get_copy_2::<3, _, _, _, _, ArbitraryImpl<u8>, 240>(self.this_.inner.p()).validate_corpus_value(get_copy_3_2(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value in aggregate"));
                t.live()
            });
        }
    }
}

impl AggregateOfImplValidateCorpusValueClosureU8 {
    #[inline]
    pub unsafe fn call_with_3_args(
        &self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) {
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s = get_copy_0_tuple_2(self.this_.inner.p()).validate_corpus_value(*get_copy_0_tuple(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value in aggregate"));
                t.live()
            });
        }
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s = get_copy_1_tuple_2(self.this_.inner.p()).validate_corpus_value(*get_copy_1_tuple(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value in aggregate"));
                t.live()
            });
        }
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s = get_copy_2_3::<_, _, _, 160>(self.this_.inner.p()).validate_corpus_value(get_copy_2_2(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value in aggregate"));
                t.live()
            });
        }
    }
}

impl AggregateOfImplValidateCorpusValueClosure<AggregateOfImplYes, TupleElementOfImplCorpusTypeTuple> {
    #[inline]
    pub unsafe fn call_with_arg_array_type(&self, i: integral_constant<usize>) {
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s = get_copy_aggregate_of_impl(self.this_.inner.p()).validate_corpus_value(get_copy_tuple_variant(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value in aggregate"));
                t.live()
            });
        }
    }
}

impl
    AggregateOfImplValidateCorpusValueClosure<
        AggregateOfImplConstructorOfClosure,
        TupleElementOfImplCorpusTypeVariantVariant,
    >
{
    #[inline]
    pub unsafe fn call_with_2_args_field_type(&self, i: integral_constant<usize>, i_2: integral_constant<usize>) {
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s = get_copy_bool_arbitrary_impl_0(self.this_.inner.p()).validate_corpus_value(get_copy_bool_0_element_of_impl_corpus_type(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value in aggregate"));
                t.live()
            });
        }
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s = get_copy_bool_arbitrary_impl_1(self.this_.inner.p()).validate_corpus_value(get_copy_bool_1_element_of_impl_corpus_type(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value in aggregate"));
                t.live()
            });
        }
    }
}

impl AggregateOfImplValidateCorpusValueClosure<AggregateOfImpl_2, tuple_1_3> {
    #[inline]
    pub unsafe fn call_with_arg_num_type(&self, i: integral_constant<usize>) {
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s = get_copy_value_type(self.this_.inner.p()).validate_corpus_value(*get_copy_tuple_5(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value in aggregate"));
                t.live()
            });
        }
    }
}

impl AggregateOfImplValidateCorpusValueClosure<AggregateOfImplSubType, TupleVariant> {
    #[inline]
    pub unsafe fn call_with_2_args_recursion_group(&self, i: integral_constant<usize>, i_2: integral_constant<usize>) {
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s => ContainerOfImplBaseSubType::validate_corpus_value(&*get_copy_bool_element_of_impl_0(self.this_.inner.p()), s.p(), get_copy_element_of_impl_corpus_type_0_variant(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value in aggregate"));
                t.live()
            });
        }
        'at_once: {
            if !self.result.ok() {
                break 'at_once;
            }
            rt::object!(Status, mut s = get_copy_bool_element_of_impl_1(self.this_.inner.p()).validate_corpus_value(*get_copy_element_of_impl_corpus_type_1_variant(self.corpus_value)));
            rt::temp!(t, Status);
            self.result.assign_move({
                prefix(t.p(), s.p(), string_view::of(c"Invalid value in aggregate"));
                t.live()
            });
        }
    }
}

impl rt::Destroy for AggregateOfImplI32ArbitraryImpl {
    #[inline(always)]
    unsafe fn destroy(this: *mut AggregateOfImplI32ArbitraryImpl) { AggregateOfImplI32ArbitraryImpl::destroy_2(&*this) }
}

impl rt::Destroy for AggregateOfImplU8InRangeImplU8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut AggregateOfImplU8InRangeImplU8) { AggregateOfImplU8InRangeImplU8::destroy(&*this) }
}

impl rt::Destroy for AggregateOfImplSimd128 {
    #[inline(always)]
    unsafe fn destroy(this: *mut AggregateOfImplSimd128) { AggregateOfImplSimd128::destroy(&*this) }
}

impl rt::Destroy for AggregateOfImplSimd128DomainSimd128 {
    #[inline(always)]
    unsafe fn destroy(this: *mut AggregateOfImplSimd128DomainSimd128) {
        AggregateOfImplSimd128DomainSimd128::destroy(&*this)
    }
}

impl rt::Destroy for AggregateOfImplSimd128DomainSimd128Domain {
    #[inline(always)]
    unsafe fn destroy(this: *mut AggregateOfImplSimd128DomainSimd128Domain) {
        AggregateOfImplSimd128DomainSimd128Domain::destroy(&*this)
    }
}

impl rt::Destroy for AggregateOfImplStringValue {
    #[inline(always)]
    unsafe fn destroy(this: *mut AggregateOfImplStringValue) { AggregateOfImplStringValue::destroy(&*this) }
}

impl rt::Destroy for AggregateOfImplU8SequenceContainerOfImplBool {
    #[inline(always)]
    unsafe fn destroy(this: *mut AggregateOfImplU8SequenceContainerOfImplBool) {
        AggregateOfImplU8SequenceContainerOfImplBool::destroy(&*this)
    }
}

impl rt::Destroy for AggregateOfImplU8SequenceContainerOfImplI32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut AggregateOfImplU8SequenceContainerOfImplI32) {
        AggregateOfImplU8SequenceContainerOfImplI32::destroy(&*this)
    }
}

impl rt::Destroy for AggregateOfImplI32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut AggregateOfImplI32) { AggregateOfImplI32::destroy(&*this) }
}

impl rt::Destroy for AggregateOfImplI32InRangeImplSimd128 {
    #[inline(always)]
    unsafe fn destroy(this: *mut AggregateOfImplI32InRangeImplSimd128) {
        AggregateOfImplI32InRangeImplSimd128::destroy(&*this)
    }
}

impl rt::Destroy for AggregateOfImplI32Set {
    #[inline(always)]
    unsafe fn destroy(this: *mut AggregateOfImplI32Set) { AggregateOfImplI32Set::destroy(&*this) }
}

impl rt::Destroy for AggregateOfImplStringStringSequenceContainerOfImpl {
    #[inline(always)]
    unsafe fn destroy(this: *mut AggregateOfImplStringStringSequenceContainerOfImpl) {
        AggregateOfImplStringStringSequenceContainerOfImpl::destroy(&*this)
    }
}

impl rt::Destroy for AggregateOfImplU8Domain {
    #[inline(always)]
    unsafe fn destroy(this: *mut AggregateOfImplU8Domain) { AggregateOfImplU8Domain::destroy(&*this) }
}

impl rt::Destroy for AggregateOfImplU16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut AggregateOfImplU16) { AggregateOfImplU16::destroy(&*this) }
}

impl rt::Destroy for AggregateOfImplStringStringBasicString {
    #[inline(always)]
    unsafe fn destroy(this: *mut AggregateOfImplStringStringBasicString) {
        AggregateOfImplStringStringBasicString::destroy(&*this)
    }
}

impl rt::Destroy for AggregateOfImplFn {
    #[inline(always)]
    unsafe fn destroy(this: *mut AggregateOfImplFn) { AggregateOfImplFn::destroy(&*this) }
}

impl rt::Destroy for AggregateOfImplI32Vector {
    #[inline(always)]
    unsafe fn destroy(this: *mut AggregateOfImplI32Vector) { AggregateOfImplI32Vector::destroy(&*this) }
}

impl rt::Destroy for AggregateOfImplModule {
    #[inline(always)]
    unsafe fn destroy(this: *mut AggregateOfImplModule) { AggregateOfImplModule::destroy(&*this) }
}

impl rt::Destroy for AggregateOfImplModuleGraphSpec {
    #[inline(always)]
    unsafe fn destroy(this: *mut AggregateOfImplModuleGraphSpec) { AggregateOfImplModuleGraphSpec::destroy(&*this) }
}

impl rt::Destroy for AggregateOfImplI32InRangeImplWasmOpcode {
    #[inline(always)]
    unsafe fn destroy(this: *mut AggregateOfImplI32InRangeImplWasmOpcode) {
        AggregateOfImplI32InRangeImplWasmOpcode::destroy(&*this)
    }
}

impl rt::Destroy for AggregateOfImplFloat32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut AggregateOfImplFloat32) { AggregateOfImplFloat32::destroy(&*this) }
}

impl rt::Destroy for AggregateOfImplWasmOpcode {
    #[inline(always)]
    unsafe fn destroy(this: *mut AggregateOfImplWasmOpcode) { AggregateOfImplWasmOpcode::destroy(&*this) }
}

impl rt::Destroy for AggregateOfImplSimd128DomainFuzzBinopOp {
    #[inline(always)]
    unsafe fn destroy(this: *mut AggregateOfImplSimd128DomainFuzzBinopOp) {
        AggregateOfImplSimd128DomainFuzzBinopOp::destroy(&*this)
    }
}

impl rt::Destroy for AggregateOfImplWasmOpcodeElementOfImplSimd128 {
    #[inline(always)]
    unsafe fn destroy(this: *mut AggregateOfImplWasmOpcodeElementOfImplSimd128) {
        AggregateOfImplWasmOpcodeElementOfImplSimd128::destroy(&*this)
    }
}

impl rt::Destroy for AggregateOfImplWasmOpcodeElementOfImplWasmOpcode {
    #[inline(always)]
    unsafe fn destroy(this: *mut AggregateOfImplWasmOpcodeElementOfImplWasmOpcode) {
        AggregateOfImplWasmOpcodeElementOfImplWasmOpcode::destroy(&*this)
    }
}

impl rt::Destroy for AggregateOfImplDriverActionKind {
    #[inline(always)]
    unsafe fn destroy(this: *mut AggregateOfImplDriverActionKind) { AggregateOfImplDriverActionKind::destroy(&*this) }
}

impl rt::Destroy for AggregateOfImplU8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut AggregateOfImplU8) { AggregateOfImplU8::destroy(&*this) }
}

impl rt::Destroy for AggregateOfImplDriverActionSpec {
    #[inline(always)]
    unsafe fn destroy(this: *mut AggregateOfImplDriverActionSpec) { AggregateOfImplDriverActionSpec::destroy(&*this) }
}

impl rt::Destroy for AggregateOfImplU8InRangeImplSourceModuleSpec {
    #[inline(always)]
    unsafe fn destroy(this: *mut AggregateOfImplU8InRangeImplSourceModuleSpec) {
        AggregateOfImplU8InRangeImplSourceModuleSpec::destroy(&*this)
    }
}

impl rt::Destroy for AggregateOfImplOpKind {
    #[inline(always)]
    unsafe fn destroy(this: *mut AggregateOfImplOpKind) { AggregateOfImplOpKind::destroy_2(&*this) }
}

impl rt::Destroy for AggregateOfImplU8ArbitraryImpl {
    #[inline(always)]
    unsafe fn destroy(this: *mut AggregateOfImplU8ArbitraryImpl) {
        AggregateOfImplU8ArbitraryImpl::destroy_then_export_spec(&*this)
    }
}

impl rt::Destroy for AggregateOfImplYes {
    #[inline(always)]
    unsafe fn destroy(this: *mut AggregateOfImplYes) { AggregateOfImplYes::destroy(&*this) }
}

impl rt::Destroy for AggregateOfImplConstructorOfClosure {
    #[inline(always)]
    unsafe fn destroy(this: *mut AggregateOfImplConstructorOfClosure) {
        AggregateOfImplConstructorOfClosure::destroy(&*this)
    }
}

impl rt::Destroy for AggregateOfImplValType {
    #[inline(always)]
    unsafe fn destroy(this: *mut AggregateOfImplValType) { AggregateOfImplValType::destroy(&*this) }
}

impl rt::Destroy for AggregateOfImplRecursionGroup {
    #[inline(always)]
    unsafe fn destroy(this: *mut AggregateOfImplRecursionGroup) { AggregateOfImplRecursionGroup::destroy(&*this) }
}

impl rt::Destroy for AggregateOfImpl_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut AggregateOfImpl_2) { AggregateOfImpl_2::destroy(&*this) }
}

impl rt::Destroy for AggregateOfImplSubType {
    #[inline(always)]
    unsafe fn destroy(this: *mut AggregateOfImplSubType) { AggregateOfImplSubType::destroy(&*this) }
}

impl rt::Destroy for AggregateOfImplFieldType {
    #[inline(always)]
    unsafe fn destroy(this: *mut AggregateOfImplFieldType) { AggregateOfImplFieldType::destroy(&*this) }
}
