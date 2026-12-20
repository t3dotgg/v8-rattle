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

use crate::experimental::fuzztests::modules_fuzztest::{
    DefaultExportKind, DriverActionKind, DriverActionSpec, EdgeKind, EdgeSpec, ModuleGraphSpec, OpKind,
    SourceModuleSpec, StmtSpec, SyntheticModuleKind, ThenExportSpec, ThenSettleKind, WrapperKind,
};
use crate::lib::absl::random::bit_gen_ref::BitGenRef;
use crate::lib::absl::random::distributions::uniform_bit_gen_ref;
use crate::lib::absl::random::uniform_int_distribution::uniform_int_distribution;
use crate::lib::array::{array, get_a};
use crate::lib::json::value::Value;
use crate::lib::list::{ListElementOfImplCorpusType, list};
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
    OptionalI32TupleBool, OptionalI32TupleU8, OptionalMoveBaseCopyableAnyTupleTuple,
    OptionalMoveBaseElementOfImplCorpusTypeVariantVariant, OptionalMoveBaseStringDictionaryEntry, OptionalMoveBaseTrue,
    OptionalStorageBaseCopyableAnyTuple, OptionalStorageBaseCopyableAnyTupleCopyableAny,
    OptionalStorageBaseElementOfImplCorpusTypeTupleU8, OptionalStorageBaseElementOfImplCorpusTypeVariantI32,
    OptionalStorageBaseElementOfImplCorpusTypeVariantVariant_2, OptionalStorageBaseU8Array, OptionalStorageBaseU8List,
    OptionalStorageBaseVariantTuple, OptionalStringBasicString, OptionalStringTupleCopyableAny, OptionalStringTupleI8,
    OptionalTupleList, OptionalTupleVariantVariant, OptionalU8List, OptionalU8ListTuple, OptionalU8Tuple,
    OptionalU8TupleList, OptionalU8TupleList_2, OptionalU8TupleTuple, OptionalU8Vector, OptionalVariantTuple,
    __optional_copy_base, __optional_destruct_base, __optional_move_base, __optional_storage_base, optional,
    optional_2,
};
use crate::lib::set::SetI32Allocator;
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
    TupleElementOfImplCorpusTypeRefRefCopyableAny, TupleElementOfImplCorpusTypeRefRefElementOfImplCorpusType,
    TupleElementOfImplCorpusTypeVariantList, TupleI32ArbitraryImplBool, TupleI32ArbitraryImplI32,
    TupleI32ArbitraryImplI32ArbitraryImpl, TupleI32I32, TupleI32I32U8, TupleI32I32U8Allocator, TupleI32I32_2,
    TupleI32OptionalBool, TupleI32OptionalI32, TupleI32OptionalI32Optional, TupleI32Ref, TupleI32RefBool,
    TupleInRangeImpl, TupleList, TupleListList, TupleOptional, TupleOptionalOptional, TuplePatternNodeU16,
    TuplePatternNodeU8, TupleSequenceContainerOfImpl, TupleSimd128AggregateOfImpl, TupleSimd128ArraySimd128,
    TupleSimd128DomainDomain, TupleSimd128DomainDomainDomain, TupleThenSettleKind, TupleTuple, TupleU8List,
    TupleU8ListTuple, TupleU8ListTupleU8, TupleU8ListU8, TupleU8Optional, TupleU8RefRef, TupleU8RefTuple, TupleVector,
    TupleWasmOpcodeBoolSimd128, TupleWasmOpcodeElementOfImplBool, TupleWasmOpcodeElementOfImplFuzzBinopOp,
    TupleWasmOpcodeElementOfImplSimd128, TupleWasmOpcodeElementOfImplWasmOpcode,
    TupleWasmOpcodeElementOfImplWasmOpcodeElementOfImpl, TupleWasmOpcodeFuzzBinopOpFuzzBinopOp,
    TupleWasmOpcodeSimd128Simd128, TupleWasmOpcodeWasmOpcodeSimd128, TupleWrapperKind, apply_4, apply_init_closure,
    apply_init_closure_2, apply_move_3, apply_move_4, apply_move_7, apply_move_ref, get_copy_0_10, get_copy_0_3,
    get_copy_0_4, get_copy_0_7, get_copy_0_9, get_copy_0_tuple, get_copy_0_tuple_2, get_copy_1_10, get_copy_1_3,
    get_copy_1_4, get_copy_1_8, get_copy_1_9, get_copy_1_tuple, get_copy_1_tuple_2, get_copy_2, get_copy_2_2,
    get_copy_2_3, get_copy_2_tuple, get_copy_3, get_copy_3_2, get_copy_4, get_copy_aggregate_of_impl,
    get_copy_arbitrary_impl_0, get_copy_arbitrary_impl_1, get_copy_list_0, get_copy_list_1, get_copy_list_tuple,
    get_copy_sequence_container_of_impl_0, get_copy_sequence_container_of_impl_1, get_copy_tuple, get_copy_tuple_5,
    get_copy_u8, get_copy_vector, get_mut, get_mut_0, get_mut_0_10, get_mut_0_11, get_mut_0_12, get_mut_0_14,
    get_mut_0_2, get_mut_0_3, get_mut_0_4, get_mut_0_7, get_mut_0_8, get_mut_0_9, get_mut_0_tuple, get_mut_0_tuple_2,
    get_mut_0_tuple_3, get_mut_1, get_mut_1_10, get_mut_1_11, get_mut_1_12, get_mut_1_14, get_mut_1_2, get_mut_1_3,
    get_mut_1_4, get_mut_1_7, get_mut_1_8, get_mut_1_9, get_mut_1_tuple, get_mut_1_tuple_2, get_mut_1_tuple_3,
    get_mut_2, get_mut_2_2, get_mut_2_3, get_mut_2_5, get_mut_2_tuple, get_mut_2_tuple_2, get_mut_3_3, get_mut_3_tuple,
    get_mut_3_tuple_2, get_mut_4, get_mut_4_3, get_mut_5, get_mut_6, get_mut_7, get_mut_8, get_mut_aggregate_of_impl,
    get_mut_optional_0, get_mut_optional_1, get_mut_sequence_container_of_impl_0, get_mut_sequence_container_of_impl_1,
    get_mut_tuple_optional, get_mut_tuple_ref, get_mut_tuple_ref_2, get_mut_u8_in_range_impl, tuple, tuple_1, tuple_16,
    tuple_1_3, tuple_1_4, tuple_2_2, tuple_4,
};
use crate::lib::type_traits::integral_constant;
use crate::lib::utility::{in_place_t, pair};
use crate::lib::variant::{
    CopyAssignmentElementOfImplCorpusTypeTuple, UnionElementOfImplCorpusTypeI32, VariantVariant, __traits_2, variant_2,
    variant_3,
};
use crate::lib::vector::{VectorElementOfImplCorpusTypeVariantI32, vector};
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
    TupleStringBasicStringString, TupleSubTypeSequenceContainerOfImpl, TupleU8ArbitraryImpl,
    TupleU8ElementOfImplCorpusType, TupleU8Tuple, TupleValueTypeElementOfImpl, TupleVariant, TupleWasmOpcode,
    TupleWasmOpcodeElementOfImplFloat32, apply_constructor_of_closure, apply_edge_spec,
    apply_field_type_aggregate_of_impl, apply_wasm_opcode_element_of_impl, apply_wasm_opcode_element_of_impl_2,
    get_copy_bool_0_element_of_impl_corpus_type, get_copy_bool_1_element_of_impl_corpus_type,
    get_copy_bool_arbitrary_impl_0, get_copy_bool_arbitrary_impl_1, get_copy_bool_element_of_impl_0,
    get_copy_bool_element_of_impl_1, get_copy_copyable_any_copyable_any_0, get_copy_copyable_any_copyable_any_1,
    get_copy_copyable_any_element_of_impl_corpus_type_0, get_copy_copyable_any_element_of_impl_corpus_type_1,
    get_copy_copyable_any_string_0, get_copy_copyable_any_string_1, get_copy_edge_kind_0, get_copy_edge_kind_1,
    get_copy_element_of_impl_corpus_type_0_u8, get_copy_element_of_impl_corpus_type_0_variant,
    get_copy_element_of_impl_corpus_type_1_u8, get_copy_element_of_impl_corpus_type_1_variant,
    get_copy_float32_domain_0, get_copy_float32_domain_1, get_copy_i32_set_0, get_copy_i32_set_1, get_copy_simd128_0,
    get_copy_simd128_1, get_copy_tuple_variant, get_copy_u8_0, get_copy_u8_1, get_copy_u8_in_range_impl_0,
    get_copy_u8_in_range_impl_1, get_copy_value_0, get_copy_value_1, get_copy_value_type,
    get_mut_bool_arbitrary_impl_0, get_mut_bool_optional_0, get_mut_bool_optional_1, get_mut_copyable_any_optional_0,
    get_mut_copyable_any_optional_1, get_mut_simd128_0, get_mut_simd128_1, get_mut_string_arbitrary_impl,
    get_mut_u8_in_range_impl_0, get_mut_u8_in_range_impl_1, get_mut_u8_optional_0, get_mut_u8_optional_1,
    get_mut_u8_optional_10, get_mut_u8_optional_11, get_mut_u8_optional_12, get_mut_u8_optional_13,
    get_mut_u8_optional_14, get_mut_u8_optional_15, get_mut_u8_optional_2, get_mut_u8_optional_3,
    get_mut_u8_optional_4, get_mut_u8_optional_5, get_mut_u8_optional_6, get_mut_u8_optional_7, get_mut_u8_optional_8,
    get_mut_u8_optional_9,
};
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImplWasmOpcode;
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::internal::domains::one_of_impl::{
    OneOfImplConstructorOfClosure, OneOfImplI32, OneOfImplRecursionGroup,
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
use crate::test_::unittests::wasm::simd_cross_compiler_determinism_fuzztest::{
    ArbitrarySimdClosure, ArbitrarySimdClosure_2, FuzzBinopOp, FuzzExtMulPairwiseTree,
};
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::{
    ArrayType, FieldType, FunctionType, Module, NumType, RecursionGroup, StructType, SubType, ValType,
};
use crate::third_party::abseil_cpp::absl::status::internal::statusor_internal::{
    OperatorBase, OperatorBaseCopyableAnyTuple, StatusOrData, StatusOrDataElementOfImplCorpusTypeVariantI32,
    StatusOrData_2,
};
use crate::third_party::abseil_cpp::absl::status::status::{Status, ok_status};
use crate::third_party::abseil_cpp::absl::status::statusor::{
    StatusOr, StatusOrCopyableAnyTuple, StatusOrElementOfImplCorpusTypeTupleCopyableAny,
    StatusOrElementOfImplCorpusTypeTupleElementOfImplCorpusType,
};
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    AggregateOfImplConstructorOfClosure, AggregateOfImplDriverActionKind, AggregateOfImplDriverActionSpec,
    AggregateOfImplFieldType, AggregateOfImplFloat32, AggregateOfImplFn, AggregateOfImplFromValueClosure,
    AggregateOfImplFromValueClosure0, AggregateOfImplFromValueClosure1, AggregateOfImplFromValueClosureBool,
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
    AggregateOfImplInitClosure, AggregateOfImplInitClosure2, AggregateOfImplInitClosureBoolI32,
    AggregateOfImplInitClosureBoolSimd128, AggregateOfImplInitClosureBoolWasmOpcode,
    AggregateOfImplInitClosureConstructorOfClosure, AggregateOfImplInitClosureFloat32,
    AggregateOfImplInitClosureFuzzBinopOp, AggregateOfImplInitClosureI32ArbitraryImpl,
    AggregateOfImplInitClosureI32Set, AggregateOfImplInitClosureI32Tuple, AggregateOfImplInitClosureI32Vector,
    AggregateOfImplInitClosureSimd128, AggregateOfImplInitClosureSimd128Domain,
    AggregateOfImplInitClosureSourceModuleSpec, AggregateOfImplInitClosureThenSettleKind,
    AggregateOfImplInitClosureU8ArbitraryImpl, AggregateOfImplInitClosureValue, AggregateOfImplInitClosureWasmOpcode,
    AggregateOfImplInitClosure_2, AggregateOfImplInitWithTraversalCtxClosure,
    AggregateOfImplInitWithTraversalCtxClosureNo, AggregateOfImplInitWithTraversalCtxClosureSimd128,
    AggregateOfImplInitWithTraversalCtxClosureSourceModuleSpec, AggregateOfImplInitWithTraversalCtxClosureWasmOpcode,
    AggregateOfImplInitWithTraversalCtxClosure_2, AggregateOfImplModule, AggregateOfImplModuleGraphSpec,
    AggregateOfImplMutateClosure, AggregateOfImplMutateClosureWasmOpcode, AggregateOfImplOpKind,
    AggregateOfImplRecursionGroup, AggregateOfImplSimd128, AggregateOfImplSimd128DomainFuzzBinopOp,
    AggregateOfImplSimd128DomainSimd128, AggregateOfImplSimd128DomainSimd128Domain,
    AggregateOfImplStringStringBasicString, AggregateOfImplStringStringSequenceContainerOfImpl,
    AggregateOfImplStringValue, AggregateOfImplSubType, AggregateOfImplU16, AggregateOfImplU8,
    AggregateOfImplU8ArbitraryImpl, AggregateOfImplU8Domain, AggregateOfImplU8SequenceContainerOfImplBool,
    AggregateOfImplU8SequenceContainerOfImplI32, AggregateOfImplValType, AggregateOfImplValidateCorpusValueClosure,
    AggregateOfImplValidateCorpusValueClosureFloat32, AggregateOfImplValidateCorpusValueClosureOpKind,
    AggregateOfImplValidateCorpusValueClosureSimd128, AggregateOfImplValidateCorpusValueClosureU16,
    AggregateOfImplValidateCorpusValueClosureU8, AggregateOfImplValidateCorpusValueClosureU8Vector,
    AggregateOfImplValidateCorpusValueClosureWasmOpcode, AggregateOfImplWasmOpcode, AggregateOfImplYes,
    AggregateOfImpl_2, RequireCustomCorpusType, UpdateMemoryDictionaryClosure, UpdateMemoryDictionaryClosureSimd128,
    UpdateMemoryDictionaryClosureStringU16, UpdateMemoryDictionaryClosureStringU8,
    UpdateMemoryDictionaryClosureThenSettleKind, UpdateMemoryDictionaryClosureWasmOpcode,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::arbitrary_impl::{
    ArbitraryImpl, ArbitraryImplBool, ArbitraryImplString,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl::{
    AssociativeContainerOfImpl, ContainerOfImplBaseConstructorOfClosure, ContainerOfImplBaseDriverActionSpec,
    ContainerOfImplBaseEdgeSpec, ContainerOfImplBaseFieldType, ContainerOfImplBaseI32Allocator,
    ContainerOfImplBaseI8Allocator, ContainerOfImplBaseI8CharTraits, ContainerOfImplBaseModule,
    ContainerOfImplBaseOpKind, ContainerOfImplBaseRecursionGroup, ContainerOfImplBaseSubType,
    ContainerOfImplBaseSyntheticModuleKind, ContainerOfImplBaseU8, ContainerOfImplBaseU8InRangeImpl,
    SequenceContainerOfImplBaseConstructorOfClosure, SequenceContainerOfImplBaseDriverActionSpec,
    SequenceContainerOfImplBaseEdgeSpec, SequenceContainerOfImplBaseFieldType, SequenceContainerOfImplBaseI32,
    SequenceContainerOfImplBaseI8Allocator, SequenceContainerOfImplBaseI8CharTraits, SequenceContainerOfImplBaseOpKind,
    SequenceContainerOfImplBaseSubType, SequenceContainerOfImplBaseSyntheticModuleKind, SequenceContainerOfImplBaseU8,
    SequenceContainerOfImplBaseU8InRangeImpl, SequenceContainerOfImplConstructorOfClosureSubType,
    SequenceContainerOfImplConstructorOfClosureValType, SequenceContainerOfImplDriverActionSpec,
    SequenceContainerOfImplEdgeSpec, SequenceContainerOfImplFieldType, SequenceContainerOfImplI32,
    SequenceContainerOfImplI8ArbitraryImpl, SequenceContainerOfImplI8InRangeImpl, SequenceContainerOfImplModule,
    SequenceContainerOfImplRecursionGroup, SequenceContainerOfImplSourceModuleSpec, SequenceContainerOfImplStmtSpec,
    SequenceContainerOfImplSyntheticModuleKind, SequenceContainerOfImplU8,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain::Domain;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_base::{
    DomainBase, DomainBaseBoolArbitraryImpl, DomainBaseConstructorOfClosureOneOfImpl, DomainBaseI32ArbitraryImpl,
    DomainBaseI32Array, DomainBaseI32InRangeImpl, DomainBaseI32Tuple, DomainBaseI32TupleI32, DomainBaseI32TupleU8,
    DomainBaseSimd128Simd128, DomainBaseSimd128Simd128Domain, DomainBaseStmtSpecAggregateOfImpl, DomainBaseStructType,
    DomainBaseThenExportSpec, DomainBaseU8AggregateOfImpl, DomainBaseU8ArbitraryImpl, DomainBaseU8InRangeImpl,
    DomainBaseWasmOpcodeFloat32, DomainBaseWasmOpcodeWasmOpcode,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_type_erasure::TypedDomainConcept;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::{
    ElementOfImpl, ElementOfImplCorpusType,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::filter_impl::FilterImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_grammar_impl::ASTNode;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_range_impl::InRangeImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::map_impl::{
    MapImplNumTypeVariant, MapImplValue, ReversibleMapImplArbitraryFloat32Closure,
    ReversibleMapImplArbitrarySimdClosure,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::mutation_metadata::MutationMetadata;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::serialization_helpers::{
    parse_with_domain_tuple, parse_with_domain_tuple_edge_kind, parse_with_domain_tuple_float32,
    parse_with_domain_tuple_tuple, parse_with_domain_tuple_tuple_5, parse_with_domain_tuple_wasm_opcode,
    serialize_with_domain_tuple, serialize_with_domain_tuple_float32, serialize_with_domain_tuple_module,
    serialize_with_domain_tuple_value_type,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::traversal_context::{
    InitTraversalContext, InitTraversalContextWasmOpcode, TraversalContext,
};
use crate::third_party::fuzztest::src::fuzztest::internal::meta::{
    apply_index_12, apply_index_12_2, apply_index_12_3, apply_index_16, apply_index_16_2, apply_index_1_2,
    apply_index_2, apply_index_3, apply_index_3_2, apply_index_4_2, apply_index_4_3, apply_index_5, apply_index_5_2,
    apply_index_9, apply_index_9_2, apply_index_9_3, apply_index_from_value_closure_3, apply_index_get_value_closure_2,
    apply_index_init_with_traversal_ctx_closure_1, apply_index_init_with_traversal_ctx_closure_1_3,
    apply_index_init_with_traversal_ctx_closure_2_2, apply_index_init_with_traversal_ctx_closure_2_3,
    apply_index_update_memory_dictionary_closure_1, apply_index_update_memory_dictionary_closure_1_2,
    apply_index_update_memory_dictionary_closure_1_3, apply_index_update_memory_dictionary_closure_1_4,
    apply_index_update_memory_dictionary_closure_2_2, apply_index_update_memory_dictionary_closure_2_3,
    apply_index_update_memory_dictionary_closure_3, apply_index_update_memory_dictionary_closure_3_2,
    apply_index_update_memory_dictionary_closure_3_3, apply_index_update_memory_dictionary_closure_3_4,
    apply_index_update_memory_dictionary_closure_3_5, apply_index_update_memory_dictionary_closure_3_6,
    apply_index_validate_corpus_value_closure_1_3, apply_index_validate_corpus_value_closure_1_4,
    apply_index_validate_corpus_value_closure_1_5, apply_index_validate_corpus_value_closure_1_6,
    apply_index_validate_corpus_value_closure_1_7, apply_index_validate_corpus_value_closure_2_4,
    apply_index_validate_corpus_value_closure_2_5, apply_index_validate_corpus_value_closure_3,
    apply_index_validate_corpus_value_closure_3_2, apply_index_validate_corpus_value_closure_3_3,
    apply_index_validate_corpus_value_closure_3_4, apply_index_validate_corpus_value_closure_3_5,
    apply_index_validate_corpus_value_closure_3_6, apply_index_validate_corpus_value_closure_3_7,
    bind_aggregate_value_3, bind_aggregate_value_4, bind_aggregate_value_5, bind_aggregate_value_6,
    bind_aggregate_value_7, bind_aggregate_value_array, bind_aggregate_value_const,
    bind_aggregate_value_copyable_any_const_2, bind_aggregate_value_driver_action_spec, bind_aggregate_value_edge_spec,
    bind_aggregate_value_element_of_impl_corpus_type_4, bind_aggregate_value_element_of_impl_corpus_type_5,
    bind_aggregate_value_element_of_impl_corpus_type_variant_const, bind_aggregate_value_field_type,
    bind_aggregate_value_i32_const, bind_aggregate_value_module_graph_spec_2, bind_aggregate_value_recursion_group,
    bind_aggregate_value_simd128, bind_aggregate_value_simd128_2, bind_aggregate_value_source_module_spec,
    bind_aggregate_value_stmt_spec, bind_aggregate_value_string_const, bind_aggregate_value_string_pair,
    bind_aggregate_value_string_tuple_2, bind_aggregate_value_then_export_spec, bind_aggregate_value_u8_3,
    bind_aggregate_value_u8_const, bind_aggregate_value_u8_const_3, bind_aggregate_value_wasm_opcode, switch,
};
use crate::third_party::fuzztest::src::fuzztest::internal::serialization::IRObject;
use crate::third_party::fuzztest::src::fuzztest::internal::status::prefix;
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::{
    ContainerDictionary, DictionaryEntry, TablesOfRecentCompares,
};
use crate::third_party::fuzztest::src::fuzztest::internal::type_support::{
    AggregatePrinter, AggregatePrinterDriverActionSpec, AggregatePrinterModuleGraphSpec,
};

impl AggregateOfImplI32ArbitraryImpl {
    #[inline]
    pub unsafe fn construct_copy_i32_array(this: *mut Self, other: *const Self) {
        *(this as *mut DomainBaseI32Array) =
            DomainBaseI32Array::new_copy_domain_base_2(other as *const DomainBaseI32Array);
        TupleI32ArbitraryImplI32ArbitraryImpl::construct_copy(&raw mut (*this).inner, &raw const (*other).inner);
    }

    #[inline]
    pub unsafe fn init_i32(this: *mut Self, mut prng: BitGenRef) -> array<i32, 4> {
        let mut seed = DomainBaseI32Array::maybe_get_random_seed_bit_gen_ref_2::<optional<array<i32, 4>>>(
            this as *mut DomainBaseI32Array,
            prng,
        );
        if optional::<array<i32, 4>>::to_bool_2(&raw const seed) {
            return *optional::<array<i32, 4>>::deref_mut_2(&raw mut seed);
        }
        apply_4::<
            *mut AggregateOfImplInitClosureI32ArbitraryImpl,
            *mut TupleI32ArbitraryImplI32ArbitraryImpl,
            array<i32, 4>,
            AggregateOfImplInitClosureI32ArbitraryImpl,
            *mut TupleI32ArbitraryImplI32ArbitraryImpl,
            (),
            (),
            (),
            (),
            (),
            0,
            336,
        >(
            &mut AggregateOfImplInitClosureI32ArbitraryImpl { prng: &raw mut prng, _of: std::marker::PhantomData },
            &raw mut (*this).inner,
        )
    }

    #[inline]
    pub unsafe fn init_with_traversal_ctx_no(
        ret: *mut StatusOr<array<i32, 4>>,
        this: *mut Self,
        mut prng: BitGenRef,
        ctx: *mut InitTraversalContext<Self>,
    ) {
        {
            let mut status_value = rt::room!(Status);
            TraversalContext::<Self>::status(&raw mut status_value, ctx as *const TraversalContext<Self>);
            let _status_value = rt::guard(&raw mut status_value);
            if !Status::ok(&raw const status_value) {
                <StatusOr<array<i32, 4>>>::construct_from_status_status(ret, &raw const status_value);
                return;
            }
        }
        let mut seed = DomainBaseI32Array::maybe_get_random_seed_bit_gen_ref_2::<optional<array<i32, 4>>>(
            this as *mut DomainBaseI32Array,
            prng,
        );
        if optional::<array<i32, 4>>::to_bool_2(&raw const seed) {
            <StatusOr<array<i32, 4>>>::construct_from_u_3(ret, *optional::<array<i32, 4>>::deref_move_2(&raw mut seed));
            return;
        }
        apply_index_4_2::<StatusOr<array<i32, 4>>, AggregateOfImplInitWithTraversalCtxClosure_2<Self>>(
            ret,
            AggregateOfImplInitWithTraversalCtxClosure_2::<Self> { this_: this, prng: &raw mut prng, ctx },
        );
    }

    #[inline]
    pub unsafe fn get_printer(this: *const Self) -> AggregatePrinter<Self, TupleI32ArbitraryImplI32ArbitraryImpl> {
        AggregatePrinter::<Self, TupleI32ArbitraryImplI32ArbitraryImpl> {
            domain: this,
            inner: &raw const (*this).inner,
            type_name: get_type_name_if_user_defined_i32_array(),
        }
    }

    #[inline]
    pub unsafe fn get_value_i32_array(this: *const Self, value: array<i32, 4>) -> array<i32, 4> { value }

    #[inline]
    pub unsafe fn from_value_i32_array(this: *const Self, value: array<i32, 4>) -> optional<array<i32, 4>> {
        optional::<array<i32, 4>>::from_v_2(value)
    }

    /// Use the generic serializer when no custom corpus type is used, since it is
    /// more efficient. Eg a string value can be serialized as a string instead of
    /// as a sequence of char values.
    #[inline]
    pub unsafe fn parse_corpus_i32_array(this: *const Self, obj: *const IRObject) -> optional<array<i32, 4>> {
        IRObject::to_corpus_i32_array(obj)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregateOfImplU8InRangeImplU8 {
    pub base: DomainBaseU8AggregateOfImpl,
    pub inner: tuple_16<InRangeImpl<u8>>,
}

impl AggregateOfImplU8InRangeImplU8 {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        *(this as *mut DomainBaseU8AggregateOfImpl) =
            DomainBaseU8AggregateOfImpl::new_copy_domain_base_2(other as *const DomainBaseU8AggregateOfImpl);
        tuple_16::<InRangeImpl<u8>>::construct_copy(&raw mut (*this).inner, &raw const (*other).inner);
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        *(this as *mut DomainBaseU8AggregateOfImpl) =
            DomainBaseU8AggregateOfImpl::new_move(other as *mut DomainBaseU8AggregateOfImpl);
        tuple_16::<InRangeImpl<u8>>::construct_move(&raw mut (*this).inner, &raw mut (*other).inner);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        tuple_16::<InRangeImpl<u8>>::destroy(&raw mut (*this).inner);
        DomainBaseU8AggregateOfImpl::destroy(this as *mut DomainBaseU8AggregateOfImpl);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        p1: in_place_t,
        inner: *mut InRangeImpl<u8>,
        inner_2: *mut InRangeImpl<u8>,
        inner_3: *mut InRangeImpl<u8>,
        inner_4: *mut InRangeImpl<u8>,
        inner_5: *mut InRangeImpl<u8>,
        inner_6: *mut InRangeImpl<u8>,
        inner_7: *mut InRangeImpl<u8>,
        inner_8: *mut InRangeImpl<u8>,
        inner_9: *mut InRangeImpl<u8>,
        inner_10: *mut InRangeImpl<u8>,
        inner_11: *mut InRangeImpl<u8>,
        inner_12: *mut InRangeImpl<u8>,
        inner_13: *mut InRangeImpl<u8>,
        inner_14: *mut InRangeImpl<u8>,
        inner_15: *mut InRangeImpl<u8>,
        inner_16: *mut InRangeImpl<u8>,
    ) {
        *(this as *mut DomainBaseU8AggregateOfImpl) = DomainBaseU8AggregateOfImpl::new();
        tuple_16::<InRangeImpl<u8>>::construct(
            &raw mut (*this).inner,
            inner,
            inner_2,
            inner_3,
            inner_4,
            inner_5,
            inner_6,
            inner_7,
            inner_8,
            inner_9,
            inner_10,
            inner_11,
            inner_12,
            inner_13,
            inner_14,
            inner_15,
            inner_16,
        );
    }

    #[inline]
    pub unsafe fn init(this: *mut Self, mut prng: BitGenRef) -> array<u8, 16> {
        let mut seed = DomainBaseU8AggregateOfImpl::maybe_get_random_seed_bit_gen_ref_2::<optional<array<u8, 16>>>(
            this as *mut DomainBaseU8AggregateOfImpl,
            prng,
        );
        if optional::<array<u8, 16>>::to_bool_2(&raw const seed) {
            return *optional::<array<u8, 16>>::deref_mut_2(&raw mut seed);
        }
        apply_move_ref::<AggregateOfImplInitClosureU8InRangeImpl, InRangeImpl<u8>, array<u8, 16>>(
            &mut AggregateOfImplInitClosureU8InRangeImpl { prng: &raw mut prng },
            &raw mut (*this).inner,
        )
    }

    #[inline]
    pub unsafe fn init_with_traversal_ctx(
        ret: *mut StatusOr<array<u8, 16>>,
        this: *mut Self,
        mut prng: BitGenRef,
        ctx: *mut InitTraversalContext<Self>,
    ) {
        {
            let mut status_value = rt::room!(Status);
            TraversalContext::<Self>::status(&raw mut status_value, ctx as *const TraversalContext<Self>);
            let _status_value = rt::guard(&raw mut status_value);
            if !Status::ok(&raw const status_value) {
                <StatusOr<array<u8, 16>>>::construct_from_status_status(ret, &raw const status_value);
                return;
            }
        }
        let mut seed = DomainBaseU8AggregateOfImpl::maybe_get_random_seed_bit_gen_ref_2::<optional<array<u8, 16>>>(
            this as *mut DomainBaseU8AggregateOfImpl,
            prng,
        );
        if optional::<array<u8, 16>>::to_bool_2(&raw const seed) {
            <StatusOr<array<u8, 16>>>::construct_from_u_3(ret, *optional::<array<u8, 16>>::deref_move_2(&raw mut seed));
            return;
        }
        apply_index_16_2::<StatusOr<array<u8, 16>>, AggregateOfImplInitWithTraversalCtxClosure_2<Self>>(
            ret,
            AggregateOfImplInitWithTraversalCtxClosure_2::<Self> { this_: this, prng: &raw mut prng, ctx },
        );
    }

    #[inline]
    pub unsafe fn mutate(
        this: *mut Self,
        val: *mut array<u8, 16>,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        mut only_shrink: bool,
    ) {
        let size = rt::room!(integral_constant<i32>);
        let mut bound = bind_aggregate_value_7(val, size);
        // Filter the tuple to only the mutable fields.
        // The const ones can't be mutated.
        // Eg in `std::pair<const int, int>` for maps.
        let offset =
            uniform_bit_gen_ref::<i32, uniform_int_distribution<i32, u32>>(&raw mut prng, 0, ACTUAL_SIZE_U8 as i32);
        switch::<AggregateOfImplMutateClosure<Self, tuple_16<*mut u8>>, 16>(
            offset as usize,
            AggregateOfImplMutateClosure::<Self, tuple_16<*mut u8>> {
                this_: this,
                bound: &raw mut bound,
                prng: &raw mut prng,
                metadata,
                only_shrink: &raw mut only_shrink,
            },
        );
    }

    #[inline]
    pub unsafe fn update_memory_dictionary(
        this: *mut Self,
        val: *const array<u8, 16>,
        mut cmp_tables: *const TablesOfRecentCompares,
    ) {
        // Copy codes from Mutate that does the mutable domain filtering things.
        let size = rt::room!(integral_constant<i32>);
        let mut bound = bind_aggregate_value_const(val, size);
        // Apply UpdateMemoryDictionary to every mutable domain.
        apply_index_16::<UpdateMemoryDictionaryClosure<Self, tuple_16<*const u8>>>(UpdateMemoryDictionaryClosure::<
            Self,
            tuple_16<*const u8>,
        > {
            this_: this,
            bound: &raw mut bound,
            cmp_tables: &raw mut cmp_tables,
        });
    }

    #[inline]
    pub unsafe fn get_printer(this: *const Self) -> AggregatePrinter<Self, tuple_16<InRangeImpl<u8>>> {
        AggregatePrinter::<Self, tuple_16<InRangeImpl<u8>>> {
            domain: this,
            inner: &raw const (*this).inner,
            type_name: get_type_name_if_user_defined_u8(),
        }
    }

    #[inline]
    pub unsafe fn get_value(this: *const Self, value: array<u8, 16>) -> array<u8, 16> { value }

    #[inline]
    pub unsafe fn from_value(this: *const Self, value: array<u8, 16>) -> optional<array<u8, 16>> {
        optional::<array<u8, 16>>::from_v_2(value)
    }

    #[inline]
    pub unsafe fn parse_corpus(this: *const Self, obj: *const IRObject) -> optional<array<u8, 16>> {
        IRObject::to_corpus_u8_array(obj)
    }

    #[inline]
    pub unsafe fn serialize_corpus(ret: *mut IRObject, this: *const Self, v: *const array<u8, 16>) {
        IRObject::from_corpus_2::<array<u8, 16>>(ret, v);
    }

    #[inline]
    pub unsafe fn validate_corpus_value(ret: *mut Status, this: *const Self, corpus_value: *const array<u8, 16>) {
        ok_status(ret);
        let _result = rt::guard(ret);
        apply_index_16::<AggregateOfImplValidateCorpusValueClosure<Self, array<u8, 16>>>(
            AggregateOfImplValidateCorpusValueClosure::<Self, array<u8, 16>> { result: ret, this_: this, corpus_value },
        );
        core::mem::forget(_result);
    }
}

impl AggregateOfImplSimd128DomainSimd128 {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TupleSimd128DomainDomain::destroy_simd128(&raw mut (*this).inner);
        DomainBaseSimd128Simd128::destroy_copyable_any(this as *mut DomainBaseSimd128Simd128);
    }

    #[inline]
    pub unsafe fn init_simd128(
        ret: *mut tuple<CopyableAny, CopyableAny, CopyableAny>,
        this: *mut Self,
        mut prng: BitGenRef,
    ) {
        {
            let mut seed = rt::room!(OptionalCopyableAnyTupleCopyableAnyCopyableAny_2);
            DomainBaseSimd128Simd128::maybe_get_random_seed::<(), ()>(
                &raw mut seed,
                this as *mut DomainBaseSimd128Simd128,
                prng,
            );
            let _seed = rt::guard(&raw mut seed);
            if OptionalCopyableAnyTupleCopyableAnyCopyableAny_2::to_bool(&raw const seed) {
                *ret = tuple::<CopyableAny, CopyableAny, CopyableAny>::new_copy::<(), (), ()>(
                    OptionalCopyableAnyTupleCopyableAnyCopyableAny_2::deref_mut(&raw mut seed),
                );
                return;
            }
        }
        apply_move_7::<
            tuple<CopyableAny, CopyableAny, CopyableAny>,
            AggregateOfImplInitClosureSimd128,
            *mut TupleSimd128DomainDomain,
            *mut Domain<Simd128>,
            *mut Domain<Simd128>,
            Domain<Simd128>,
            Domain<Simd128>,
        >(
            ret,
            &mut AggregateOfImplInitClosureSimd128 { prng: &raw mut prng, _of: std::marker::PhantomData },
            &raw mut (*this).inner,
        );
    }

    #[inline]
    pub unsafe fn init_with_traversal_ctx_no(
        ret: *mut StatusOr<tuple<CopyableAny, CopyableAny, CopyableAny>>,
        this: *mut Self,
        mut prng: BitGenRef,
        ctx: *mut InitTraversalContext<Self>,
    ) {
        {
            let mut status_value = rt::room!(Status);
            TraversalContext::<Self>::status(&raw mut status_value, ctx as *const TraversalContext<Self>);
            let _status_value = rt::guard(&raw mut status_value);
            if !Status::ok(&raw const status_value) {
                <StatusOr<tuple<CopyableAny, CopyableAny, CopyableAny>>>::construct_from_status_status(
                    ret,
                    &raw const status_value,
                );
                return;
            }
        }
        {
            let mut seed = rt::room!(OptionalCopyableAnyTupleCopyableAnyCopyableAny_2);
            DomainBaseSimd128Simd128::maybe_get_random_seed::<(), ()>(
                &raw mut seed,
                this as *mut DomainBaseSimd128Simd128,
                prng,
            );
            let _seed = rt::guard(&raw mut seed);
            if OptionalCopyableAnyTupleCopyableAnyCopyableAny_2::to_bool(&raw const seed) {
                <StatusOr<tuple<CopyableAny, CopyableAny, CopyableAny>>>::construct_from_u(
                    ret,
                    OptionalCopyableAnyTupleCopyableAnyCopyableAny_2::deref_move(&raw mut seed),
                );
                return;
            }
        }
        apply_index_3::<
            StatusOr<tuple<CopyableAny, CopyableAny, CopyableAny>>,
            AggregateOfImplInitWithTraversalCtxClosure_2<Self>,
        >(ret, AggregateOfImplInitWithTraversalCtxClosure_2::<Self> { this_: this, prng: &raw mut prng, ctx });
    }

    #[inline]
    pub unsafe fn update_memory_dictionary(
        this: *mut Self,
        val: *const tuple<CopyableAny, CopyableAny, CopyableAny>,
        mut cmp_tables: *const TablesOfRecentCompares,
    ) {
        // Copy codes from Mutate that does the mutable domain filtering things.
        let size = rt::room!(integral_constant<i32>);
        let mut bound = bind_aggregate_value_3::<CopyableAny, CopyableAny, CopyableAny>(val, size);
        // Apply UpdateMemoryDictionary to every mutable domain.
        apply_index_update_memory_dictionary_closure_3(UpdateMemoryDictionaryClosureSimd128 {
            this_: this,
            bound: &raw mut bound,
            cmp_tables: &raw mut cmp_tables,
        });
    }

    #[inline]
    pub unsafe fn get_printer(this: *const Self) -> AggregatePrinter<Self, TupleSimd128DomainDomain> {
        AggregatePrinter::<Self, TupleSimd128DomainDomain> {
            domain: this,
            inner: &raw const (*this).inner,
            type_name: get_type_name_if_user_defined_simd128_2(),
        }
    }

    #[inline]
    pub unsafe fn validate_corpus_value(
        ret: *mut Status,
        this: *const Self,
        corpus_value: *const tuple<CopyableAny, CopyableAny, CopyableAny>,
    ) {
        ok_status(ret);
        let _result = rt::guard(ret);
        apply_index_validate_corpus_value_closure_3(AggregateOfImplValidateCorpusValueClosureSimd128 {
            result: ret,
            this_: this,
            corpus_value,
        });
        core::mem::forget(_result);
    }
}

impl AggregateOfImplSimd128DomainSimd128Domain {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TupleSimd128DomainDomainDomain::destroy_simd128_domain(&raw mut (*this).inner);
        DomainBaseSimd128Simd128Domain::destroy_4(this as *mut DomainBaseSimd128Simd128Domain);
    }

    #[inline]
    pub unsafe fn get_printer(this: *const Self) -> AggregatePrinter<Self, TupleSimd128DomainDomainDomain> {
        AggregatePrinter::<Self, TupleSimd128DomainDomainDomain> {
            domain: this,
            inner: &raw const (*this).inner,
            type_name: get_type_name_if_user_defined_simd128_3(),
        }
    }
}

impl AggregateOfImplU8SequenceContainerOfImplBool {
    #[inline]
    pub unsafe fn construct_copy_i32_tuple(this: *mut Self, other: *const Self) {
        *(this as *mut DomainBaseI32TupleI32) = DomainBaseI32TupleI32::new_copy(other as *const DomainBaseI32TupleI32);
        TupleI32ArbitraryImplBool::construct_copy_i32(&raw mut (*this).inner, &raw const (*other).inner);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TupleI32ArbitraryImplBool::destroy_4(&raw mut (*this).inner);
        DomainBaseI32TupleI32::destroy_i32(this as *mut DomainBaseI32TupleI32);
    }

    #[inline]
    pub unsafe fn get_printer(this: *const Self) -> AggregatePrinter<Self, TupleI32ArbitraryImplBool> {
        AggregatePrinter::<Self, TupleI32ArbitraryImplBool> {
            domain: this,
            inner: &raw const (*this).inner,
            type_name: get_type_name_if_user_defined_i32_tuple(),
        }
    }

    #[inline]
    pub unsafe fn get_value_i32_tuple(
        ret: *mut TupleI32I32U8Allocator,
        this: *const Self,
        value: *const TupleI32I32U8Allocator,
    ) {
        *ret = TupleI32I32U8Allocator::new_copy(value);
    }

    #[inline]
    pub unsafe fn from_value_i32_tuple(
        ret: *mut OptionalI32TupleBool,
        this: *const Self,
        value: *const TupleI32I32U8Allocator,
    ) {
        *ret = OptionalI32TupleBool::from_v_3(value);
    }

    #[inline]
    pub unsafe fn parse_corpus_i32_tuple(ret: *mut OptionalI32TupleBool, this: *const Self, obj: *const IRObject) {
        IRObject::to_corpus::<TupleI32I32U8Allocator, 4, TupleI32OptionalBool>(ret, obj);
    }
}

impl AggregateOfImplU8SequenceContainerOfImplI32 {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TupleI32ArbitraryImplI32::destroy_2(&raw mut (*this).inner);
        DomainBaseI32TupleU8::destroy_u8(this as *mut DomainBaseI32TupleU8);
    }

    #[inline]
    pub unsafe fn init_i32(ret: *mut TupleI32I32U8, this: *mut Self, mut prng: BitGenRef) {
        {
            let mut seed = rt::room!(OptionalI32TupleU8);
            DomainBaseI32TupleU8::maybe_get_random_seed_bit_gen_ref_5::<()>(
                &raw mut seed,
                this as *mut DomainBaseI32TupleU8,
                prng,
            );
            let _seed = rt::guard(&raw mut seed);
            if OptionalI32TupleU8::to_bool(&raw const seed) {
                *ret = TupleI32I32U8::new_copy_i32(OptionalI32TupleU8::deref_mut(&raw mut seed));
                return;
            }
        }
        apply_init_closure::<
            i32,
            i32,
            vector<u8, allocator<u8>>,
            AggregateOfImplInitClosureI32Tuple,
            ArbitraryImpl<i32>,
            ArbitraryImpl<i32>,
            SequenceContainerOfImplU8,
            224,
        >(
            ret,
            &mut AggregateOfImplInitClosureI32Tuple { prng: &raw mut prng, _of: std::marker::PhantomData },
            &raw mut (*this).inner,
        );
    }

    #[inline]
    pub unsafe fn update_memory_dictionary(
        this: *mut Self,
        val: *const TupleI32I32U8,
        mut cmp_tables: *const TablesOfRecentCompares,
    ) {
        // Copy codes from Mutate that does the mutable domain filtering things.
        let size = rt::room!(integral_constant<i32>);
        let mut bound = bind_aggregate_value_3::<i32, i32, vector<u8, allocator<u8>>>(val, size);
        // Apply UpdateMemoryDictionary to every mutable domain.
        apply_index_update_memory_dictionary_closure_3_2(UpdateMemoryDictionaryClosure::<Self, TupleI32I32_2> {
            this_: this,
            bound: &raw mut bound,
            cmp_tables: &raw mut cmp_tables,
        });
    }

    #[inline]
    pub unsafe fn get_printer(this: *const Self) -> AggregatePrinter<Self, TupleI32ArbitraryImplI32> {
        AggregatePrinter::<Self, TupleI32ArbitraryImplI32> {
            domain: this,
            inner: &raw const (*this).inner,
            type_name: get_type_name_if_user_defined_i32_tuple_2(),
        }
    }

    #[inline]
    pub unsafe fn get_value_i32(ret: *mut TupleI32I32U8, this: *const Self, value: *const TupleI32I32U8) {
        *ret = TupleI32I32U8::new_copy_i32(value);
    }

    #[inline]
    pub unsafe fn from_value_i32(ret: *mut OptionalI32TupleU8, this: *const Self, value: *const TupleI32I32U8) {
        *ret = OptionalI32TupleU8::from_v_i32(value);
    }

    #[inline]
    pub unsafe fn parse_corpus_i32(ret: *mut OptionalI32TupleU8, this: *const Self, obj: *const IRObject) {
        IRObject::to_corpus::<TupleI32I32U8, 3, TupleI32OptionalI32>(ret, obj);
    }

    #[inline]
    pub unsafe fn serialize_corpus_i32(ret: *mut IRObject, this: *const Self, v: *const TupleI32I32U8) {
        IRObject::from_corpus_2::<TupleI32I32U8>(ret, v);
    }

    #[inline]
    pub unsafe fn validate_corpus_value(ret: *mut Status, this: *const Self, corpus_value: *const TupleI32I32U8) {
        ok_status(ret);
        let _result = rt::guard(ret);
        apply_index_validate_corpus_value_closure_3_2(
            AggregateOfImplValidateCorpusValueClosure::<Self, TupleI32I32U8> { result: ret, this_: this, corpus_value },
        );
        core::mem::forget(_result);
    }
}

impl AggregateOfImplI32 {
    #[inline]
    pub unsafe fn construct_copy_i32(this: *mut Self, other: *const Self) {
        *(this as *mut DomainBaseI32Tuple) =
            DomainBaseI32Tuple::new_copy_domain_base_4(other as *const DomainBaseI32Tuple);
        TupleInRangeImpl::<InRangeImpl<i32>>::construct_copy(&raw mut (*this).inner, &raw const (*other).inner);
    }

    #[inline]
    pub unsafe fn init(this: *mut Self, mut prng: BitGenRef) -> tuple_1_3 {
        let mut seed = DomainBaseI32Tuple::maybe_get_random_seed_bit_gen_ref_11(this as *mut DomainBaseI32Tuple, prng);
        if seed.to_bool_2() {
            return *OptionalI32Tuple::deref_mut(&raw mut seed);
        }
        apply_move_3::<
            AggregateOfImplInitClosure<tuple_1_3, { RequireCustomCorpusType::No as i32 }, InRangeImpl<i32>>,
            *mut TupleInRangeImpl<InRangeImpl<i32>>,
            tuple_1_3,
            *mut InRangeImpl<i32>,
            InRangeImpl<i32>,
            i32,
        >(
            &mut AggregateOfImplInitClosure::<tuple_1_3, { RequireCustomCorpusType::No as i32 }, InRangeImpl<i32>> {
                prng: &raw mut prng,
                _of: std::marker::PhantomData,
            },
            &raw mut (*this).inner,
        )
    }

    #[inline]
    pub unsafe fn init_with_traversal_ctx(
        ret: *mut StatusOr<tuple_1_3>,
        this: *mut Self,
        mut prng: BitGenRef,
        ctx: *mut InitTraversalContext<Self>,
    ) {
        {
            let mut status_value = rt::room!(Status);
            TraversalContext::<Self>::status(&raw mut status_value, ctx as *const TraversalContext<Self>);
            let _status_value = rt::guard(&raw mut status_value);
            if !Status::ok(&raw const status_value) {
                <StatusOr<tuple_1_3>>::construct_from_status_status(ret, &raw const status_value);
                return;
            }
        }
        let mut seed = DomainBaseI32Tuple::maybe_get_random_seed_bit_gen_ref_11(this as *mut DomainBaseI32Tuple, prng);
        if seed.to_bool_2() {
            <StatusOr<tuple_1_3>>::construct_from_u_3(ret, *OptionalI32Tuple::deref_move_2(&raw mut seed));
            return;
        }
        apply_index_init_with_traversal_ctx_closure_1::<
            tuple_1_3,
            tuple_1_3,
            { RequireCustomCorpusType::No as i32 },
            InRangeImpl<i32>,
            TupleInRangeImpl<InRangeImpl<i32>>,
            i32,
            i32,
        >(ret, AggregateOfImplInitWithTraversalCtxClosure_2::<Self> { this_: this, prng: &raw mut prng, ctx });
    }

    #[inline]
    pub unsafe fn update_memory_dictionary_i32(
        this: *mut Self,
        val: *const tuple_1_3,
        mut cmp_tables: *const TablesOfRecentCompares,
    ) {
        // Copy codes from Mutate that does the mutable domain filtering things.
        let size = rt::room!(integral_constant<i32>);
        let mut bound = bind_aggregate_value_i32_const(val, size);
        // Apply UpdateMemoryDictionary to every mutable domain.
        apply_index_update_memory_dictionary_closure_1(UpdateMemoryDictionaryClosure::<Self, tuple_1<*const i32>> {
            this_: this,
            bound: &raw mut bound,
            cmp_tables: &raw mut cmp_tables,
        });
    }

    #[inline]
    pub unsafe fn get_printer(this: *const Self) -> AggregatePrinter<Self, TupleInRangeImpl<InRangeImpl<i32>>> {
        AggregatePrinter::<Self, TupleInRangeImpl<InRangeImpl<i32>>> {
            domain: this,
            inner: &raw const (*this).inner,
            type_name: get_type_name_if_user_defined_i32_tuple_3(),
        }
    }

    #[inline]
    pub unsafe fn get_value_i32(this: *const Self, value: tuple_1_3) -> tuple_1_3 { value }

    #[inline]
    pub unsafe fn from_value(this: *const Self, value: tuple_1_3) -> OptionalI32Tuple {
        OptionalI32Tuple::from_v_2(value)
    }

    #[inline]
    pub unsafe fn parse_corpus_i32(this: *const Self, obj: *const IRObject) -> OptionalI32Tuple {
        IRObject::to_corpus_i32_tuple(obj)
    }

    #[inline]
    pub unsafe fn validate_corpus_value_i32(ret: *mut Status, this: *const Self, corpus_value: *const tuple_1_3) {
        ok_status(ret);
        let _result = rt::guard(ret);
        apply_index_validate_corpus_value_closure_1_3(AggregateOfImplValidateCorpusValueClosure::<Self, tuple_1_3> {
            result: ret,
            this_: this,
            corpus_value,
        });
        core::mem::forget(_result);
    }
}

impl AggregateOfImplI32InRangeImplSimd128 {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TupleSimd128AggregateOfImpl::destroy_fuzz_ext_mul_pairwise_tree(&raw mut (*this).inner);
        <DomainBase<Self, TupleSimd128ArraySimd128, TupleCopyableAnyTupleCopyableAny>>::destroy_fuzz_ext_mul_pairwise_tree(this as *mut DomainBase<Self, TupleSimd128ArraySimd128, TupleCopyableAnyTupleCopyableAny>);
    }

    #[inline]
    pub unsafe fn get_printer(this: *const Self) -> AggregatePrinter<Self, TupleSimd128AggregateOfImpl> {
        AggregatePrinter::<Self, TupleSimd128AggregateOfImpl> {
            domain: this,
            inner: &raw const (*this).inner,
            type_name: get_type_name_if_user_defined_simd128_tuple(),
        }
    }
}

impl AggregateOfImplI32InRangeImplWasmOpcode {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TupleWasmOpcodeElementOfImplBool::destroy_simd128_array(&raw mut (*this).inner);
        <DomainBase<Self, TupleWasmOpcodeBoolSimd128, TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny>>::destroy_simd128(this as *mut DomainBase<Self, TupleWasmOpcodeBoolSimd128, TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny>);
    }

    #[inline]
    pub unsafe fn get_printer(this: *const Self) -> AggregatePrinter<Self, TupleWasmOpcodeElementOfImplBool> {
        AggregatePrinter::<Self, TupleWasmOpcodeElementOfImplBool> {
            domain: this,
            inner: &raw const (*this).inner,
            type_name: get_type_name_if_user_defined_wasm_opcode(),
        }
    }
}

impl AggregateOfImplFloat32 {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TupleWasmOpcodeElementOfImplWasmOpcode::destroy_float32(&raw mut (*this).inner);
        DomainBaseWasmOpcodeFloat32::destroy_float32(this as *mut DomainBaseWasmOpcodeFloat32);
    }

    #[inline]
    pub unsafe fn init_wasm_opcode(
        ret: *mut tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny>,
        this: *mut Self,
        mut prng: BitGenRef,
    ) {
        {
            let mut seed = rt::room!(OptionalElementOfImplCorpusTypeTupleCopyableAny);
            DomainBaseWasmOpcodeFloat32::maybe_get_random_seed_bit_gen_ref_5::<()>(
                &raw mut seed,
                this as *mut DomainBaseWasmOpcodeFloat32,
                prng,
            );
            let _seed = rt::guard(&raw mut seed);
            if OptionalElementOfImplCorpusTypeTupleCopyableAny::to_bool(&raw const seed) {
                *ret = tuple::<ElementOfImplCorpusType, CopyableAny, CopyableAny>::new_copy_element_of_impl_corpus_type(
                    OptionalElementOfImplCorpusTypeTupleCopyableAny::deref_mut(&raw mut seed),
                );
                return;
            }
        }
        apply_init_closure::<
            ElementOfImplCorpusType,
            CopyableAny,
            CopyableAny,
            AggregateOfImplInitClosureWasmOpcode,
            ElementOfImplWasmOpcode,
            Domain<Float32>,
            Domain<Float32>,
            88,
        >(
            ret,
            &mut AggregateOfImplInitClosureWasmOpcode { prng: &raw mut prng, _of: std::marker::PhantomData },
            &raw mut (*this).inner,
        );
    }

    #[inline]
    pub unsafe fn update_memory_dictionary(
        this: *mut Self,
        val: *const tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny>,
        mut cmp_tables: *const TablesOfRecentCompares,
    ) {
        // Copy codes from Mutate that does the mutable domain filtering things.
        let size = rt::room!(integral_constant<i32>);
        let mut bound = bind_aggregate_value_3::<ElementOfImplCorpusType, CopyableAny, CopyableAny>(val, size);
        // Apply UpdateMemoryDictionary to every mutable domain.
        apply_index_update_memory_dictionary_closure_3_3(UpdateMemoryDictionaryClosureWasmOpcode {
            this_: this,
            bound: &raw mut bound,
            cmp_tables: &raw mut cmp_tables,
        });
    }

    #[inline]
    pub unsafe fn get_printer(this: *const Self) -> AggregatePrinter<Self, TupleWasmOpcodeElementOfImplWasmOpcode> {
        AggregatePrinter::<Self, TupleWasmOpcodeElementOfImplWasmOpcode> {
            domain: this,
            inner: &raw const (*this).inner,
            type_name: get_type_name_if_user_defined_wasm_opcode_2(),
        }
    }

    #[inline]
    pub unsafe fn from_value_wasm_opcode(
        ret: *mut OptionalElementOfImplCorpusTypeTupleCopyableAny,
        this: *const Self,
        value: *const tuple<WasmOpcode, Float32, Float32>,
    ) {
        apply_index_from_value_closure_3(ret, AggregateOfImplFromValueClosureWasmOpcode { value, this_: this });
    }

    #[inline]
    pub unsafe fn parse_corpus_wasm_opcode(
        ret: *mut OptionalElementOfImplCorpusTypeTupleCopyableAny,
        this: *const Self,
        obj: *const IRObject,
    ) {
        parse_with_domain_tuple_float32(ret, &raw const (*this).inner, obj, 0);
    }

    #[inline]
    pub unsafe fn serialize_corpus_wasm_opcode(
        ret: *mut IRObject,
        this: *const Self,
        v: *const tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny>,
    ) {
        serialize_with_domain_tuple_float32(ret, &raw const (*this).inner, v);
    }

    #[inline]
    pub unsafe fn validate_corpus_value(
        ret: *mut Status,
        this: *const Self,
        corpus_value: *const tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny>,
    ) {
        ok_status(ret);
        let _result = rt::guard(ret);
        apply_index_validate_corpus_value_closure_3_3(AggregateOfImplValidateCorpusValueClosureFloat32 {
            result: ret,
            this_: this,
            corpus_value,
        });
        core::mem::forget(_result);
    }
}

impl AggregateOfImplSimd128DomainFuzzBinopOp {
    #[inline]
    pub unsafe fn construct_copy_wasm_opcode(this: *mut Self, other: *const Self) {
        *(this as *mut DomainBaseWasmOpcodeWasmOpcode) =
            DomainBaseWasmOpcodeWasmOpcode::new_copy(other as *const DomainBaseWasmOpcodeWasmOpcode);
        TupleWasmOpcodeElementOfImplFuzzBinopOp::construct_copy_wasm_opcode(
            &raw mut (*this).inner,
            &raw const (*other).inner,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TupleWasmOpcodeElementOfImplFuzzBinopOp::destroy_wasm_opcode_element_of_impl(&raw mut (*this).inner);
        DomainBaseWasmOpcodeWasmOpcode::destroy_wasm_opcode(this as *mut DomainBaseWasmOpcodeWasmOpcode);
    }

    #[inline]
    pub unsafe fn get_printer(this: *const Self) -> AggregatePrinter<Self, TupleWasmOpcodeElementOfImplFuzzBinopOp> {
        AggregatePrinter::<Self, TupleWasmOpcodeElementOfImplFuzzBinopOp> {
            domain: this,
            inner: &raw const (*this).inner,
            type_name: get_type_name_if_user_defined_wasm_opcode_4(),
        }
    }

    #[inline]
    pub unsafe fn get_value_wasm_opcode(
        ret: *mut TupleWasmOpcodeFuzzBinopOpFuzzBinopOp,
        this: *const Self,
        value: *const tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, CopyableAny, CopyableAny>,
    ) {
        apply_index_4_2::<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp, AggregateOfImplGetValueClosureWasmOpcode>(
            ret,
            AggregateOfImplGetValueClosureWasmOpcode { this_: this, value },
        );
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

impl AggregateOfImplWasmOpcodeElementOfImplSimd128 {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        *(this as *mut DomainBase<Self, TupleWasmOpcodeSimd128Simd128, TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2>) = <DomainBase<Self, TupleWasmOpcodeSimd128Simd128, TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2>>::new_copy_domain_base(other as *const DomainBase<Self, TupleWasmOpcodeSimd128Simd128, TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2>);
        TupleWasmOpcodeElementOfImplSimd128::construct_copy(&raw mut (*this).inner, &raw const (*other).inner);
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        *(this as *mut DomainBase<Self, TupleWasmOpcodeSimd128Simd128, TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2>) = <DomainBase<Self, TupleWasmOpcodeSimd128Simd128, TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2>>::new_move(other as *mut DomainBase<Self, TupleWasmOpcodeSimd128Simd128, TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2>);
        TupleWasmOpcodeElementOfImplSimd128::construct_move(&raw mut (*this).inner, &raw mut (*other).inner);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TupleWasmOpcodeElementOfImplSimd128::destroy_wasm_opcode(&raw mut (*this).inner);
        <DomainBase<Self, TupleWasmOpcodeSimd128Simd128, TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2>>::destroy_2(this as *mut DomainBase<Self, TupleWasmOpcodeSimd128Simd128, TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2>);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        p1: in_place_t,
        inner: *mut ElementOfImplWasmOpcode,
        inner_2: *mut ElementOfImplWasmOpcode,
        inner_3: *mut ElementOfImplWasmOpcode,
        inner_4: *mut AggregateOfImplSimd128DomainSimd128Domain,
        inner_5: *mut AggregateOfImplU8InRangeImplU8,
        inner_6: *mut AggregateOfImplU8InRangeImplU8,
        inner_7: *mut AggregateOfImplU8InRangeImplU8,
        inner_8: *mut AggregateOfImplU8InRangeImplU8,
        inner_9: *mut AggregateOfImplU8InRangeImplU8,
        inner_10: *mut AggregateOfImplU8InRangeImplU8,
        inner_11: *mut InRangeImpl<i32>,
        inner_12: *mut ArbitraryImplBool,
    ) {
        *(this as *mut DomainBase<Self, TupleWasmOpcodeSimd128Simd128, TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2>) = <DomainBase<Self, TupleWasmOpcodeSimd128Simd128, TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2>>::new();
        TupleWasmOpcodeElementOfImplSimd128::construct_with_12_u::<
            *mut ElementOfImplWasmOpcode,
            *mut AggregateOfImplU8InRangeImplU8,
            *mut InRangeImpl<i32>,
            *mut ArbitraryImplBool,
        >(
            &raw mut (*this).inner,
            inner,
            inner_2,
            inner_3,
            inner_4,
            inner_5,
            inner_6,
            inner_7,
            inner_8,
            inner_9,
            inner_10,
            inner_11,
            inner_12,
        );
    }

    #[inline]
    pub unsafe fn init(
        ret: *mut TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2,
        this: *mut Self,
        mut prng: BitGenRef,
    ) {
        {
            rt::object!(
                OptionalElementOfImplCorpusTypeTupleCopyableAnyTuple,
                seed = <DomainBase<
                    Self,
                    TupleWasmOpcodeSimd128Simd128,
                    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2,
                >>::maybe_get_random_seed_wasm_opcode_tuple(
                    this as *mut DomainBase<
                        Self,
                        TupleWasmOpcodeSimd128Simd128,
                        TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2,
                    >,
                    prng
                )
            );
            if OptionalElementOfImplCorpusTypeTupleCopyableAnyTuple::to_bool_2(seed) {
                TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2::construct_copy(
                    ret,
                    OptionalElementOfImplCorpusTypeTupleCopyableAnyTuple::deref_mut_2(seed),
                );
                return;
            }
        }
        apply_wasm_opcode_element_of_impl(
            ret,
            &mut AggregateOfImplInitClosureSimd128Array { prng: &raw mut prng },
            &raw mut (*this).inner,
        );
    }

    #[inline]
    pub unsafe fn init_with_traversal_ctx(
        ret: *mut StatusOr<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2>,
        this: *mut Self,
        mut prng: BitGenRef,
        ctx: *mut InitTraversalContext<Self>,
    ) {
        {
            let mut status_value = rt::room!(Status);
            TraversalContext::<Self>::status(&raw mut status_value, ctx as *const TraversalContext<Self>);
            let _status_value = rt::guard(&raw mut status_value);
            if !Status::ok(&raw const status_value) {
                <StatusOr<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2>>::construct_from_status_status(
                    ret,
                    &raw const status_value,
                );
                return;
            }
        }
        {
            rt::object!(
                OptionalElementOfImplCorpusTypeTupleCopyableAnyTuple,
                seed = <DomainBase<
                    Self,
                    TupleWasmOpcodeSimd128Simd128,
                    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2,
                >>::maybe_get_random_seed_wasm_opcode_tuple(
                    this as *mut DomainBase<
                        Self,
                        TupleWasmOpcodeSimd128Simd128,
                        TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2,
                    >,
                    prng
                )
            );
            if OptionalElementOfImplCorpusTypeTupleCopyableAnyTuple::to_bool_2(seed) {
                <StatusOr<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2>>::construct_from_u_2::<
                    *mut TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2,
                    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2,
                >(ret, OptionalElementOfImplCorpusTypeTupleCopyableAnyTuple::deref_move_2(seed));
                return;
            }
        }
        apply_index_12_2::<
            StatusOr<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2>,
            AggregateOfImplInitWithTraversalCtxClosure_2<Self>,
        >(ret, AggregateOfImplInitWithTraversalCtxClosure_2::<Self> { this_: this, prng: &raw mut prng, ctx });
    }

    #[inline]
    pub unsafe fn mutate(
        this: *mut Self,
        val: *mut TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        mut only_shrink: bool,
    ) {
        let size = rt::room!(integral_constant<i32>);
        let mut bound = bind_aggregate_value_element_of_impl_corpus_type_5(val, size);
        // Filter the tuple to only the mutable fields.
        // The const ones can't be mutated.
        // Eg in `std::pair<const int, int>` for maps.
        let offset = uniform_bit_gen_ref::<i32, uniform_int_distribution<i32, u32>>(
            &raw mut prng,
            0,
            ACTUAL_SIZE_SIMD128 as i32,
        );
        switch::<AggregateOfImplMutateClosure<Self, TupleElementOfImplCorpusTypeRefRefCopyableAny>, 12>(
            offset as usize,
            AggregateOfImplMutateClosure::<Self, TupleElementOfImplCorpusTypeRefRefCopyableAny> {
                this_: this,
                bound: &raw mut bound,
                prng: &raw mut prng,
                metadata,
                only_shrink: &raw mut only_shrink,
            },
        );
    }

    #[inline]
    pub unsafe fn update_memory_dictionary(
        this: *mut Self,
        val: *const TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2,
        mut cmp_tables: *const TablesOfRecentCompares,
    ) {
        // Copy codes from Mutate that does the mutable domain filtering things.
        let size = rt::room!(integral_constant<i32>);
        let mut bound = bind_aggregate_value_6::<
            ElementOfImplCorpusType,
            tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>,
        >(val, size);
        // Apply UpdateMemoryDictionary to every mutable domain.
        apply_index_12::<UpdateMemoryDictionaryClosure<Self, TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8>>(
            UpdateMemoryDictionaryClosure::<Self, TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8> {
                this_: this,
                bound: &raw mut bound,
                cmp_tables: &raw mut cmp_tables,
            },
        );
    }

    #[inline]
    pub unsafe fn get_printer(this: *const Self) -> AggregatePrinter<Self, TupleWasmOpcodeElementOfImplSimd128> {
        AggregatePrinter::<Self, TupleWasmOpcodeElementOfImplSimd128> {
            domain: this,
            inner: &raw const (*this).inner,
            type_name: get_type_name_if_user_defined_wasm_opcode_5(),
        }
    }

    #[inline]
    pub unsafe fn get_value(
        this: *const Self,
        value: *const TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2,
    ) -> TupleWasmOpcodeSimd128Simd128 {
        apply_index_12_3::<
            AggregateOfImplGetValueClosure<Self, TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2>,
            TupleWasmOpcodeSimd128Simd128,
        >(AggregateOfImplGetValueClosure::<Self, TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2> {
            this_: this,
            value,
        })
    }

    #[inline]
    pub unsafe fn from_value(
        ret: *mut OptionalElementOfImplCorpusTypeTupleCopyableAnyTuple,
        this: *const Self,
        value: *const TupleWasmOpcodeSimd128Simd128,
    ) {
        apply_index_12_2::<
            OptionalElementOfImplCorpusTypeTupleCopyableAnyTuple,
            AggregateOfImplFromValueClosure<TupleWasmOpcodeSimd128Simd128, Self>,
        >(ret, AggregateOfImplFromValueClosure::<TupleWasmOpcodeSimd128Simd128, Self> { value, this_: this });
    }

    #[inline]
    pub unsafe fn parse_corpus(
        ret: *mut OptionalElementOfImplCorpusTypeTupleCopyableAnyTuple,
        this: *const Self,
        obj: *const IRObject,
    ) {
        parse_with_domain_tuple_wasm_opcode(ret, &raw const (*this).inner, obj, 0);
    }

    #[inline]
    pub unsafe fn serialize_corpus(
        ret: *mut IRObject,
        this: *const Self,
        v: *const TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2,
    ) {
        serialize_with_domain_tuple::<
            TupleWasmOpcodeElementOfImplSimd128,
            TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2,
            12,
        >(ret, &raw const (*this).inner, v);
    }

    #[inline]
    pub unsafe fn validate_corpus_value(
        ret: *mut Status,
        this: *const Self,
        corpus_value: *const TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2,
    ) {
        ok_status(ret);
        let _result = rt::guard(ret);
        apply_index_12::<
            AggregateOfImplValidateCorpusValueClosure<Self, TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2>,
        >(AggregateOfImplValidateCorpusValueClosure::<
            Self,
            TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2,
        > {
            result: ret,
            this_: this,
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

impl AggregateOfImplWasmOpcodeElementOfImplWasmOpcode {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        *(this as *mut DomainBase<
            Self,
            TupleWasmOpcodeWasmOpcodeSimd128,
            TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
        >) = <DomainBase<
            Self,
            TupleWasmOpcodeWasmOpcodeSimd128,
            TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
        >>::new_copy(
            other
                as *const DomainBase<
                    Self,
                    TupleWasmOpcodeWasmOpcodeSimd128,
                    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
                >,
        );
        TupleWasmOpcodeElementOfImplWasmOpcodeElementOfImpl::construct_copy(
            &raw mut (*this).inner,
            &raw const (*other).inner,
        );
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        *(this as *mut DomainBase<
            Self,
            TupleWasmOpcodeWasmOpcodeSimd128,
            TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
        >) = <DomainBase<
            Self,
            TupleWasmOpcodeWasmOpcodeSimd128,
            TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
        >>::new_move(
            other
                as *mut DomainBase<
                    Self,
                    TupleWasmOpcodeWasmOpcodeSimd128,
                    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
                >,
        );
        TupleWasmOpcodeElementOfImplWasmOpcodeElementOfImpl::construct_move(
            &raw mut (*this).inner,
            &raw mut (*other).inner,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TupleWasmOpcodeElementOfImplWasmOpcodeElementOfImpl::destroy_wasm_opcode(&raw mut (*this).inner);
        <DomainBase<
            Self,
            TupleWasmOpcodeWasmOpcodeSimd128,
            TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
        >>::destroy_2(
            this as *mut DomainBase<
                Self,
                TupleWasmOpcodeWasmOpcodeSimd128,
                TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
            >,
        );
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        p1: in_place_t,
        inner: *mut ElementOfImplWasmOpcode,
        inner_2: *mut ElementOfImplWasmOpcode,
        inner_3: *mut ElementOfImplWasmOpcode,
        inner_4: *mut ElementOfImplWasmOpcode,
        inner_5: *mut AggregateOfImplSimd128,
        inner_6: *mut OneOfImplI32,
        inner_7: *mut InRangeImpl<u8>,
        inner_8: *mut InRangeImpl<i32>,
        inner_9: *mut ArbitraryImplBool,
    ) {
        *(this as *mut DomainBase<
            Self,
            TupleWasmOpcodeWasmOpcodeSimd128,
            TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
        >) = <DomainBase<
            Self,
            TupleWasmOpcodeWasmOpcodeSimd128,
            TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
        >>::new();
        TupleWasmOpcodeElementOfImplWasmOpcodeElementOfImpl::construct_with_9_u(
            &raw mut (*this).inner,
            inner,
            inner_2,
            inner_3,
            inner_4,
            inner_5,
            inner_6,
            inner_7,
            inner_8,
            inner_9,
        );
    }

    #[inline]
    pub unsafe fn init(
        ret: *mut TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
        this: *mut Self,
        mut prng: BitGenRef,
    ) {
        {
            let mut seed = rt::room!(OptionalElementOfImplCorpusTypeTupleElementOfImplCorpusType);
            <DomainBase<
                Self,
                TupleWasmOpcodeWasmOpcodeSimd128,
                TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
            >>::maybe_get_random_seed::<(), ()>(
                &raw mut seed,
                this as *mut DomainBase<
                    Self,
                    TupleWasmOpcodeWasmOpcodeSimd128,
                    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
                >,
                prng,
            );
            let _seed = rt::guard(&raw mut seed);
            if OptionalElementOfImplCorpusTypeTupleElementOfImplCorpusType::to_bool_2(&raw const seed) {
                *ret = TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny::new_copy(
                    OptionalElementOfImplCorpusTypeTupleElementOfImplCorpusType::deref_mut_2(&raw mut seed),
                );
                return;
            }
        }
        apply_wasm_opcode_element_of_impl_2(
            ret,
            &mut AggregateOfImplInitClosureWasmOpcodeElementOfImpl { prng: &raw mut prng },
            &raw mut (*this).inner,
        );
    }

    #[inline]
    pub unsafe fn init_with_traversal_ctx(
        ret: *mut StatusOr<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny>,
        this: *mut Self,
        mut prng: BitGenRef,
        ctx: *mut InitTraversalContext<Self>,
    ) {
        {
            let mut status_value = rt::room!(Status);
            TraversalContext::<Self>::status(&raw mut status_value, ctx as *const TraversalContext<Self>);
            let _status_value = rt::guard(&raw mut status_value);
            if !Status::ok(&raw const status_value) {
                <StatusOr<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny>>::construct_from_status_status(ret, &raw const status_value);
                return;
            }
        }
        {
            let mut seed = rt::room!(OptionalElementOfImplCorpusTypeTupleElementOfImplCorpusType);
            <DomainBase<
                Self,
                TupleWasmOpcodeWasmOpcodeSimd128,
                TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
            >>::maybe_get_random_seed::<(), ()>(
                &raw mut seed,
                this as *mut DomainBase<
                    Self,
                    TupleWasmOpcodeWasmOpcodeSimd128,
                    TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
                >,
                prng,
            );
            let _seed = rt::guard(&raw mut seed);
            if OptionalElementOfImplCorpusTypeTupleElementOfImplCorpusType::to_bool_2(&raw const seed) {
                <StatusOr<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny>>::construct_from_u(
                    ret,
                    OptionalElementOfImplCorpusTypeTupleElementOfImplCorpusType::deref_move_2(&raw mut seed),
                );
                return;
            }
        }
        apply_index_9_2::<
            StatusOr<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny>,
            AggregateOfImplInitWithTraversalCtxClosure_2<Self>,
        >(ret, AggregateOfImplInitWithTraversalCtxClosure_2::<Self> { this_: this, prng: &raw mut prng, ctx });
    }

    #[inline]
    pub unsafe fn mutate(
        this: *mut Self,
        val: *mut TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        mut only_shrink: bool,
    ) {
        let size = rt::room!(integral_constant<i32>);
        let mut bound = bind_aggregate_value_element_of_impl_corpus_type_4(val, size);
        // Filter the tuple to only the mutable fields.
        // The const ones can't be mutated.
        // Eg in `std::pair<const int, int>` for maps.
        let offset = uniform_bit_gen_ref::<i32, uniform_int_distribution<i32, u32>>(
            &raw mut prng,
            0,
            ACTUAL_SIZE_WASM_OPCODE as i32,
        );
        switch::<AggregateOfImplMutateClosure<Self, TupleElementOfImplCorpusTypeRefRefElementOfImplCorpusType>, 9>(
            offset as usize,
            AggregateOfImplMutateClosure::<Self, TupleElementOfImplCorpusTypeRefRefElementOfImplCorpusType> {
                this_: this,
                bound: &raw mut bound,
                prng: &raw mut prng,
                metadata,
                only_shrink: &raw mut only_shrink,
            },
        );
    }

    #[inline]
    pub unsafe fn update_memory_dictionary(
        this: *mut Self,
        val: *const TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
        mut cmp_tables: *const TablesOfRecentCompares,
    ) {
        // Copy codes from Mutate that does the mutable domain filtering things.
        let size = rt::room!(integral_constant<i32>);
        let mut bound = bind_aggregate_value_5::<
            ElementOfImplCorpusType,
            TupleCopyableAnyCopyableAny,
            variant_2<__traits_2<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>,
        >(val, size);
        // Apply UpdateMemoryDictionary to every mutable domain.
        apply_index_9::<UpdateMemoryDictionaryClosure<Self, TupleElementOfImplCorpusTypeElementOfImplCorpusType>>(
            UpdateMemoryDictionaryClosure::<Self, TupleElementOfImplCorpusTypeElementOfImplCorpusType> {
                this_: this,
                bound: &raw mut bound,
                cmp_tables: &raw mut cmp_tables,
            },
        );
    }

    #[inline]
    pub unsafe fn get_printer(
        this: *const Self,
    ) -> AggregatePrinter<Self, TupleWasmOpcodeElementOfImplWasmOpcodeElementOfImpl> {
        AggregatePrinter::<Self, TupleWasmOpcodeElementOfImplWasmOpcodeElementOfImpl> {
            domain: this,
            inner: &raw const (*this).inner,
            type_name: get_type_name_if_user_defined_wasm_opcode_6(),
        }
    }

    #[inline]
    pub unsafe fn get_value(
        this: *const Self,
        value: *const TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
    ) -> TupleWasmOpcodeWasmOpcodeSimd128 {
        apply_index_9_3::<
            AggregateOfImplGetValueClosure<Self, TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny>,
            TupleWasmOpcodeWasmOpcodeSimd128,
        >(AggregateOfImplGetValueClosure::<
            Self,
            TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
        > {
            this_: this,
            value,
        })
    }

    #[inline]
    pub unsafe fn from_value(
        ret: *mut OptionalElementOfImplCorpusTypeTupleElementOfImplCorpusType,
        this: *const Self,
        value: *const TupleWasmOpcodeWasmOpcodeSimd128,
    ) {
        apply_index_9_2::<
            OptionalElementOfImplCorpusTypeTupleElementOfImplCorpusType,
            AggregateOfImplFromValueClosure<TupleWasmOpcodeWasmOpcodeSimd128, Self>,
        >(ret, AggregateOfImplFromValueClosure::<TupleWasmOpcodeWasmOpcodeSimd128, Self> { value, this_: this });
    }

    #[inline]
    pub unsafe fn parse_corpus(
        ret: *mut OptionalElementOfImplCorpusTypeTupleElementOfImplCorpusType,
        this: *const Self,
        obj: *const IRObject,
    ) {
        parse_with_domain_tuple::<
            TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
            TupleWasmOpcodeElementOfImplWasmOpcodeElementOfImpl,
            9,
            (),
            (),
            (),
        >(ret, &raw const (*this).inner, obj, 0);
    }

    #[inline]
    pub unsafe fn serialize_corpus(
        ret: *mut IRObject,
        this: *const Self,
        v: *const TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
    ) {
        serialize_with_domain_tuple::<
            TupleWasmOpcodeElementOfImplWasmOpcodeElementOfImpl,
            TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
            9,
        >(ret, &raw const (*this).inner, v);
    }

    #[inline]
    pub unsafe fn validate_corpus_value(
        ret: *mut Status,
        this: *const Self,
        corpus_value: *const TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
    ) {
        ok_status(ret);
        let _result = rt::guard(ret);
        apply_index_9::<
            AggregateOfImplValidateCorpusValueClosure<
                Self,
                TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
            >,
        >(AggregateOfImplValidateCorpusValueClosure::<
            Self,
            TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
        > {
            result: ret,
            this_: this,
            corpus_value,
        });
        core::mem::forget(_result);
    }
}

impl AggregateOfImplDriverActionSpec {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        tuple::<
            SequenceContainerOfImplSourceModuleSpec,
            SequenceContainerOfImplSyntheticModuleKind,
            SequenceContainerOfImplDriverActionSpec,
        >::destroy_synthetic_module_kind(&raw mut (*this).inner);
        <DomainBase<Self, ModuleGraphSpec, TupleU8ListTupleU8>>::destroy_element_of_impl_corpus_type_list(
            this as *mut DomainBase<Self, ModuleGraphSpec, TupleU8ListTupleU8>,
        );
    }

    #[inline]
    pub unsafe fn update_memory_dictionary(
        this: *mut Self,
        val: *const TupleU8ListTupleU8,
        mut cmp_tables: *const TablesOfRecentCompares,
    ) {
        // Copy codes from Mutate that does the mutable domain filtering things.
        let size = rt::room!(integral_constant<i32>);
        let mut bound = bind_aggregate_value_3::<
            list<TupleU8ListU8, allocator<TupleU8ListU8>>,
            list<ElementOfImplCorpusType, allocator<usize>>,
            list<TupleElementOfImplCorpusTypeU8, allocator<TupleElementOfImplCorpusTypeU8>>,
        >(val, size);
        // Apply UpdateMemoryDictionary to every mutable domain.
        apply_index_2::<UpdateMemoryDictionaryClosure<Self, TupleU8ListTuple>>(UpdateMemoryDictionaryClosure::<
            Self,
            TupleU8ListTuple,
        > {
            this_: this,
            bound: &raw mut bound,
            cmp_tables: &raw mut cmp_tables,
        });
    }

    #[inline]
    pub unsafe fn get_printer(this: *const Self) -> AggregatePrinterModuleGraphSpec {
        AggregatePrinterModuleGraphSpec {
            domain: this,
            inner: &raw const (*this).inner,
            type_name: get_type_name_if_user_defined_module_graph_spec(),
        }
    }

    #[inline]
    pub unsafe fn validate_corpus_value(ret: *mut Status, this: *const Self, corpus_value: *const TupleU8ListTupleU8) {
        ok_status(ret);
        let _result = rt::guard(ret);
        apply_index_validate_corpus_value_closure_3_7(AggregateOfImplValidateCorpusValueClosure::<
            Self,
            TupleU8ListTupleU8,
        > {
            result: ret,
            this_: this,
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

impl AggregateOfImplU8InRangeImplSourceModuleSpec {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        *(this as *mut DomainBase<Self, SourceModuleSpec, TupleU8ListU8>) =
            <DomainBase<Self, SourceModuleSpec, TupleU8ListU8>>::new_copy_domain_base(
                other as *const DomainBase<Self, SourceModuleSpec, TupleU8ListU8>,
            );
        TupleEdgeSpecSequenceContainerOfImpl::construct_copy(&raw mut (*this).inner, &raw const (*other).inner);
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        *(this as *mut DomainBase<Self, SourceModuleSpec, TupleU8ListU8>) =
            <DomainBase<Self, SourceModuleSpec, TupleU8ListU8>>::new_move(
                other as *mut DomainBase<Self, SourceModuleSpec, TupleU8ListU8>,
            );
        TupleEdgeSpecSequenceContainerOfImpl::construct_move(&raw mut (*this).inner, &raw mut (*other).inner);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TupleEdgeSpecSequenceContainerOfImpl::destroy_edge_spec(&raw mut (*this).inner);
        <DomainBase<Self, SourceModuleSpec, TupleU8ListU8>>::destroy_2(
            this as *mut DomainBase<Self, SourceModuleSpec, TupleU8ListU8>,
        );
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        p1: in_place_t,
        inner: *mut SequenceContainerOfImplEdgeSpec,
        inner_2: *mut ElementOfImpl<DefaultExportKind>,
        inner_3: *mut InRangeImpl<u8>,
        inner_4: *mut AggregateOfImplU8ArbitraryImpl,
        inner_5: *mut SequenceContainerOfImplStmtSpec,
    ) {
        *(this as *mut DomainBase<Self, SourceModuleSpec, TupleU8ListU8>) =
            <DomainBase<Self, SourceModuleSpec, TupleU8ListU8>>::new();
        TupleEdgeSpecSequenceContainerOfImpl::construct(
            &raw mut (*this).inner,
            inner,
            inner_2,
            inner_3,
            inner_4,
            inner_5,
        );
    }

    #[inline]
    pub unsafe fn init(ret: *mut TupleU8ListU8, this: *mut Self, mut prng: BitGenRef) {
        {
            let mut seed = rt::room!(OptionalU8TupleList_2);
            <DomainBase<Self, SourceModuleSpec, TupleU8ListU8>>::maybe_get_random_seed_bit_gen_ref_8(
                &raw mut seed,
                this as *mut DomainBase<Self, SourceModuleSpec, TupleU8ListU8>,
                prng,
            );
            let _seed = rt::guard(&raw mut seed);
            if OptionalU8TupleList_2::to_bool_2(&raw const seed) {
                TupleU8ListU8::construct_copy(ret, OptionalU8TupleList_2::deref_mut_2(&raw mut seed));
                return;
            }
        }
        apply_edge_spec(
            ret,
            &mut AggregateOfImplInitClosureThenExportSpec { prng: &raw mut prng },
            &raw mut (*this).inner,
        );
    }

    #[inline]
    pub unsafe fn init_with_traversal_ctx(
        ret: *mut StatusOr<TupleU8ListU8>,
        this: *mut Self,
        mut prng: BitGenRef,
        ctx: *mut InitTraversalContext<Self>,
    ) {
        {
            let mut status_value = rt::room!(Status);
            TraversalContext::<Self>::status(&raw mut status_value, ctx as *const TraversalContext<Self>);
            let _status_value = rt::guard(&raw mut status_value);
            if !Status::ok(&raw const status_value) {
                <StatusOr<TupleU8ListU8>>::construct_from_status_status(ret, &raw const status_value);
                return;
            }
        }
        {
            let mut seed = rt::room!(OptionalU8TupleList_2);
            <DomainBase<Self, SourceModuleSpec, TupleU8ListU8>>::maybe_get_random_seed_bit_gen_ref_8(
                &raw mut seed,
                this as *mut DomainBase<Self, SourceModuleSpec, TupleU8ListU8>,
                prng,
            );
            let _seed = rt::guard(&raw mut seed);
            if OptionalU8TupleList_2::to_bool_2(&raw const seed) {
                <StatusOr<TupleU8ListU8>>::construct_from_u_2::<*mut TupleU8ListU8, TupleU8ListU8>(
                    ret,
                    OptionalU8TupleList_2::deref_move_2(&raw mut seed),
                );
                return;
            }
        }
        apply_index_5_2::<StatusOr<TupleU8ListU8>, AggregateOfImplInitWithTraversalCtxClosure_2<Self>>(
            ret,
            AggregateOfImplInitWithTraversalCtxClosure_2::<Self> { this_: this, prng: &raw mut prng, ctx },
        );
    }

    #[inline]
    pub unsafe fn mutate(
        this: *mut Self,
        val: *mut TupleU8ListU8,
        mut prng: BitGenRef,
        metadata: *const MutationMetadata,
        mut only_shrink: bool,
    ) {
        let size = rt::room!(integral_constant<i32>);
        let mut bound = bind_aggregate_value_u8_3(val, size);
        // Filter the tuple to only the mutable fields.
        // The const ones can't be mutated.
        // Eg in `std::pair<const int, int>` for maps.
        let offset = uniform_bit_gen_ref::<i32, uniform_int_distribution<i32, u32>>(
            &raw mut prng,
            0,
            ACTUAL_SIZE_THEN_EXPORT_SPEC as i32,
        );
        switch::<AggregateOfImplMutateClosure<Self, TupleU8RefRef>, 5>(
            offset as usize,
            AggregateOfImplMutateClosure::<Self, TupleU8RefRef> {
                this_: this,
                bound: &raw mut bound,
                prng: &raw mut prng,
                metadata,
                only_shrink: &raw mut only_shrink,
            },
        );
    }

    #[inline]
    pub unsafe fn update_memory_dictionary(
        this: *mut Self,
        val: *const TupleU8ListU8,
        mut cmp_tables: *const TablesOfRecentCompares,
    ) {
        // Copy codes from Mutate that does the mutable domain filtering things.
        let size = rt::room!(integral_constant<i32>);
        let mut bound = bind_aggregate_value_u8_const_3(val, size);
        // Apply UpdateMemoryDictionary to every mutable domain.
        apply_index_5::<UpdateMemoryDictionaryClosure<Self, TupleU8List>>(UpdateMemoryDictionaryClosure::<
            Self,
            TupleU8List,
        > {
            this_: this,
            bound: &raw mut bound,
            cmp_tables: &raw mut cmp_tables,
        });
    }

    #[inline]
    pub unsafe fn get_printer(this: *const Self) -> AggregatePrinter<Self, TupleEdgeSpecSequenceContainerOfImpl> {
        AggregatePrinter::<Self, TupleEdgeSpecSequenceContainerOfImpl> {
            domain: this,
            inner: &raw const (*this).inner,
            type_name: get_type_name_if_user_defined_source_module_spec(),
        }
    }

    #[inline]
    pub unsafe fn get_value(ret: *mut SourceModuleSpec, this: *const Self, value: *const TupleU8ListU8) {
        apply_index_5_2::<SourceModuleSpec, AggregateOfImplGetValueClosure<Self, TupleU8ListU8>>(
            ret,
            AggregateOfImplGetValueClosure::<Self, TupleU8ListU8> { this_: this, value },
        );
    }

    #[inline]
    pub unsafe fn from_value(ret: *mut OptionalU8TupleList_2, this: *const Self, value: *const SourceModuleSpec) {
        apply_index_5_2::<OptionalU8TupleList_2, AggregateOfImplFromValueClosure<SourceModuleSpec, Self>>(
            ret,
            AggregateOfImplFromValueClosure::<SourceModuleSpec, Self> { value, this_: this },
        );
    }

    #[inline]
    pub unsafe fn parse_corpus(ret: *mut OptionalU8TupleList_2, this: *const Self, obj: *const IRObject) {
        parse_with_domain_tuple::<TupleU8ListU8, TupleEdgeSpecSequenceContainerOfImpl, 5, (), (), ()>(
            ret,
            &raw const (*this).inner,
            obj,
            0,
        );
    }

    #[inline]
    pub unsafe fn serialize_corpus(ret: *mut IRObject, this: *const Self, v: *const TupleU8ListU8) {
        serialize_with_domain_tuple::<TupleEdgeSpecSequenceContainerOfImpl, TupleU8ListU8, 5>(
            ret,
            &raw const (*this).inner,
            v,
        );
    }

    #[inline]
    pub unsafe fn validate_corpus_value(ret: *mut Status, this: *const Self, corpus_value: *const TupleU8ListU8) {
        ok_status(ret);
        let _result = rt::guard(ret);
        apply_index_5::<AggregateOfImplValidateCorpusValueClosure<Self, TupleU8ListU8>>(
            AggregateOfImplValidateCorpusValueClosure::<Self, TupleU8ListU8> { result: ret, this_: this, corpus_value },
        );
        core::mem::forget(_result);
    }
}

impl AggregateOfImplU8ArbitraryImpl {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TupleThenSettleKind::destroy_2(&raw mut (*this).inner);
        DomainBaseThenExportSpec::destroy(this as *mut DomainBaseThenExportSpec);
    }

    #[inline]
    pub unsafe fn init_then_export_spec(
        this: *mut Self,
        mut prng: BitGenRef,
    ) -> tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8> {
        let mut seed =
            DomainBaseThenExportSpec::maybe_get_random_seed_bit_gen_ref_6(this as *mut DomainBaseThenExportSpec, prng);
        if OptionalElementOfImplCorpusTypeTupleElementOfImplCorpusType_2::to_bool(&raw const seed) {
            return *OptionalElementOfImplCorpusTypeTupleElementOfImplCorpusType_2::deref_mut_2(&raw mut seed);
        }
        apply_init_closure_2::<
            AggregateOfImplInitClosureThenSettleKind,
            ElementOfImpl<ThenSettleKind>,
            ElementOfImpl<OpKind>,
            ArbitraryImpl<u8>,
            ElementOfImplCorpusType,
            ElementOfImplCorpusType,
            u8,
            160,
        >(
            &mut AggregateOfImplInitClosureThenSettleKind { prng: &raw mut prng, _of: std::marker::PhantomData },
            &raw mut (*this).inner,
        )
    }

    #[inline]
    pub unsafe fn init_with_traversal_ctx_yes(
        ret: *mut StatusOr<tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>>,
        this: *mut Self,
        mut prng: BitGenRef,
        ctx: *mut InitTraversalContext<Self>,
    ) {
        {
            let mut status_value = rt::room!(Status);
            TraversalContext::<Self>::status(&raw mut status_value, ctx as *const TraversalContext<Self>);
            let _status_value = rt::guard(&raw mut status_value);
            if !Status::ok(&raw const status_value) {
                <StatusOr<tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>>>::construct_from_status_status(
                    ret,
                    &raw const status_value,
                );
                return;
            }
        }
        let mut seed =
            DomainBaseThenExportSpec::maybe_get_random_seed_bit_gen_ref_6(this as *mut DomainBaseThenExportSpec, prng);
        if OptionalElementOfImplCorpusTypeTupleElementOfImplCorpusType_2::to_bool(&raw const seed) {
            <StatusOr<tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>>>::construct_from_u_move(
                ret,
                OptionalElementOfImplCorpusTypeTupleElementOfImplCorpusType_2::deref_move(&raw mut seed),
            );
            return;
        }
        apply_index_3::<
            StatusOr<tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>>,
            AggregateOfImplInitWithTraversalCtxClosure_2<Self>,
        >(ret, AggregateOfImplInitWithTraversalCtxClosure_2::<Self> { this_: this, prng: &raw mut prng, ctx });
    }

    #[inline]
    pub unsafe fn update_memory_dictionary(
        this: *mut Self,
        val: *const tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>,
        mut cmp_tables: *const TablesOfRecentCompares,
    ) {
        // Copy codes from Mutate that does the mutable domain filtering things.
        let size = rt::room!(integral_constant<i32>);
        let mut bound = bind_aggregate_value_3::<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>(val, size);
        // Apply UpdateMemoryDictionary to every mutable domain.
        apply_index_update_memory_dictionary_closure_3_4(UpdateMemoryDictionaryClosureThenSettleKind {
            this_: this,
            bound: &raw mut bound,
            cmp_tables: &raw mut cmp_tables,
        });
    }

    #[inline]
    pub unsafe fn get_printer(this: *const Self) -> AggregatePrinter<Self, TupleThenSettleKind> {
        AggregatePrinter::<Self, TupleThenSettleKind> {
            domain: this,
            inner: &raw const (*this).inner,
            type_name: get_type_name_if_user_defined_then_export_spec(),
        }
    }

    #[inline]
    pub unsafe fn from_value_then_export_spec(
        this: *const Self,
        value: *const ThenExportSpec,
    ) -> OptionalElementOfImplCorpusTypeTupleElementOfImplCorpusType_2 {
        apply_index_3_2::<
            AggregateOfImplFromValueClosure<ThenExportSpec, Self>,
            OptionalElementOfImplCorpusTypeTupleElementOfImplCorpusType_2,
        >(AggregateOfImplFromValueClosure::<ThenExportSpec, Self> { value, this_: this })
    }

    #[inline]
    pub unsafe fn parse_corpus_then_export_spec(
        this: *const Self,
        obj: *const IRObject,
    ) -> OptionalElementOfImplCorpusTypeTupleElementOfImplCorpusType_2 {
        parse_with_domain_tuple_tuple::<
            TupleThenSettleKind,
            tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>,
            3,
            (),
            (),
            (),
            (),
            (),
        >(&raw const (*this).inner, obj, 0)
    }

    #[inline]
    pub unsafe fn validate_corpus_value(
        ret: *mut Status,
        this: *const Self,
        corpus_value: *const tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>,
    ) {
        ok_status(ret);
        let _result = rt::guard(ret);
        apply_index_validate_corpus_value_closure_3_4(AggregateOfImplValidateCorpusValueClosureU8 {
            result: ret,
            this_: this,
            corpus_value,
        });
        core::mem::forget(_result);
    }
}

impl AggregateOfImpl_2 {
    #[inline]
    pub unsafe fn construct_copy_num_type(this: *mut Self, other: *const Self) {
        *(this as *mut DomainBase<Self, NumType, tuple_1_4>) =
            <DomainBase<Self, NumType, tuple_1_4>>::new_copy_domain_base_4(
                other as *const DomainBase<Self, NumType, tuple_1_4>,
            );
        (*this).inner = TupleValueTypeElementOfImpl::new_copy(&raw const (*other).inner);
    }

    #[inline]
    pub unsafe fn construct_move_num_type(this: *mut Self, other: *mut Self) {
        *(this as *mut DomainBase<Self, NumType, tuple_1_4>) =
            <DomainBase<Self, NumType, tuple_1_4>>::new_move(other as *mut DomainBase<Self, NumType, tuple_1_4>);
        (*this).inner = TupleValueTypeElementOfImpl::new_move(&raw mut (*other).inner);
    }

    #[inline]
    pub unsafe fn construct_num_type(this: *mut Self, p1: in_place_t, inner: *mut ElementOfImpl<ValueType>) {
        *(this as *mut DomainBase<Self, NumType, tuple_1_4>) = <DomainBase<Self, NumType, tuple_1_4>>::new();
        (*this).inner = TupleValueTypeElementOfImpl::new(inner);
    }

    #[inline]
    pub unsafe fn init(this: *mut Self, mut prng: BitGenRef) -> tuple_1_4 {
        let mut seed = <DomainBase<Self, NumType, tuple_1_4>>::maybe_get_random_seed_bit_gen_ref_9::<
            ValueType,
            optional<usize>,
        >(this as *mut DomainBase<Self, NumType, tuple_1_4>, prng);
        if seed.to_bool_2() {
            return *OptionalElementOfImplCorpusTypeTuple::deref_mut(&raw mut seed);
        }
        apply_move_3::<
            AggregateOfImplInitClosure<NumType, { RequireCustomCorpusType::Yes as i32 }, ElementOfImpl<ValueType>>,
            *mut TupleValueTypeElementOfImpl,
            tuple_1_4,
            *mut ElementOfImpl<ValueType>,
            ElementOfImpl<ValueType>,
            ElementOfImplCorpusType,
        >(
            &mut AggregateOfImplInitClosure::<
                NumType,
                { RequireCustomCorpusType::Yes as i32 },
                ElementOfImpl<ValueType>,
            > {
                prng: &raw mut prng,
                _of: std::marker::PhantomData,
            },
            &raw mut (*this).inner,
        )
    }

    #[inline]
    pub unsafe fn init_with_traversal_ctx(
        ret: *mut StatusOr<tuple_1_4>,
        this: *mut Self,
        mut prng: BitGenRef,
        ctx: *mut InitTraversalContext<Self>,
    ) {
        {
            let mut status_value = rt::room!(Status);
            TraversalContext::<Self>::status(&raw mut status_value, ctx as *const TraversalContext<Self>);
            let _status_value = rt::guard(&raw mut status_value);
            if !Status::ok(&raw const status_value) {
                <StatusOr<tuple_1_4>>::construct_from_status_status(ret, &raw const status_value);
                return;
            }
        }
        let mut seed = <DomainBase<Self, NumType, tuple_1_4>>::maybe_get_random_seed_bit_gen_ref_9::<
            ValueType,
            optional<usize>,
        >(this as *mut DomainBase<Self, NumType, tuple_1_4>, prng);
        if seed.to_bool_2() {
            <StatusOr<tuple_1_4>>::construct_from_u_3(
                ret,
                *OptionalElementOfImplCorpusTypeTuple::deref_move_2(&raw mut seed),
            );
            return;
        }
        apply_index_init_with_traversal_ctx_closure_1::<
            tuple_1_4,
            NumType,
            { RequireCustomCorpusType::Yes as i32 },
            ElementOfImpl<ValueType>,
            TupleValueTypeElementOfImpl,
            ElementOfImplCorpusType,
            ValueType,
        >(ret, AggregateOfImplInitWithTraversalCtxClosure_2::<Self> { this_: this, prng: &raw mut prng, ctx });
    }

    #[inline]
    pub unsafe fn get_printer(this: *const Self) -> AggregatePrinter<Self, TupleValueTypeElementOfImpl> {
        AggregatePrinter::<Self, TupleValueTypeElementOfImpl> {
            domain: this,
            inner: &raw const (*this).inner,
            type_name: get_type_name_if_user_defined_num_type(),
        }
    }

    #[inline]
    pub unsafe fn serialize_corpus_num_type(ret: *mut IRObject, this: *const Self, v: *const tuple_1_4) {
        serialize_with_domain_tuple_value_type(ret, &raw const (*this).inner, v);
    }

    #[inline]
    pub unsafe fn validate_corpus_value_num_type(ret: *mut Status, this: *const Self, corpus_value: *const tuple_1_4) {
        ok_status(ret);
        let _result = rt::guard(ret);
        apply_index_validate_corpus_value_closure_1_4(AggregateOfImplValidateCorpusValueClosure::<Self, tuple_1_4> {
            result: ret,
            this_: this,
            corpus_value,
        });
        core::mem::forget(_result);
    }
}

impl AggregateOfImplFieldType {
    #[inline]
    pub unsafe fn destroy_struct_type(this: *mut Self) {
        TupleVector::<SequenceContainerOfImplFieldType>::destroy_field_type(&raw mut (*this).inner);
        DomainBaseStructType::destroy_element_of_impl_corpus_type_variant(this as *mut DomainBaseStructType);
    }

    #[inline]
    pub unsafe fn get_printer(
        this: *const Self,
    ) -> AggregatePrinter<Self, TupleVector<SequenceContainerOfImplFieldType>> {
        AggregatePrinter::<Self, TupleVector<SequenceContainerOfImplFieldType>> {
            domain: this,
            inner: &raw const (*this).inner,
            type_name: get_type_name_if_user_defined_struct_type(),
        }
    }

    #[inline]
    pub unsafe fn parse_corpus_struct_type(
        ret: *mut OptionalTupleVariantVariant,
        this: *const Self,
        obj: *const IRObject,
    ) {
        parse_with_domain_tuple_tuple_5::<
            TupleList<
                list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>,
            >,
            TupleVector<SequenceContainerOfImplFieldType>,
            list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>,
            SequenceContainerOfImplFieldType,
            vector<FieldType, allocator<FieldType>>,
            AggregateOfImplConstructorOfClosure,
            bool,
            optional<bool>,
        >(ret, &raw const (*this).inner, obj, 0);
    }
}

impl AggregateOfImplModuleGraphSpec {
    #[inline]
    pub unsafe fn init(ret: *mut TupleU8Tuple, this: *mut Self, mut prng: BitGenRef) {
        {
            let mut seed = rt::room!(OptionalU8TupleTuple);
            <DomainBase<Self, TupleModuleGraphSpec, TupleU8Tuple>>::maybe_get_random_seed_bit_gen_ref_8(
                &raw mut seed,
                this as *mut DomainBase<Self, TupleModuleGraphSpec, TupleU8Tuple>,
                prng,
            );
            let _seed = rt::guard(&raw mut seed);
            if OptionalU8TupleTuple::to_bool_2(&raw const seed) {
                TupleU8Tuple::construct_copy(ret, OptionalU8TupleTuple::deref_mut_2(&raw mut seed));
                return;
            }
        }
        apply_move_4::<
            TupleU8Tuple,
            AggregateOfImplInitClosure<
                TupleModuleGraphSpec,
                { RequireCustomCorpusType::No as i32 },
                AggregateOfImplDriverActionSpec,
            >,
            *mut TupleAggregateOfImpl<AggregateOfImplDriverActionSpec>,
            *mut AggregateOfImplDriverActionSpec,
            AggregateOfImplDriverActionSpec,
        >(
            ret,
            &mut AggregateOfImplInitClosure::<
                TupleModuleGraphSpec,
                { RequireCustomCorpusType::No as i32 },
                AggregateOfImplDriverActionSpec,
            > {
                prng: &raw mut prng,
                _of: std::marker::PhantomData,
            },
            &raw mut (*this).inner,
        );
    }

    #[inline]
    pub unsafe fn init_with_traversal_ctx(
        ret: *mut StatusOr<TupleU8Tuple>,
        this: *mut Self,
        mut prng: BitGenRef,
        ctx: *mut InitTraversalContext<Self>,
    ) {
        {
            let mut status_value = rt::room!(Status);
            TraversalContext::<Self>::status(&raw mut status_value, ctx as *const TraversalContext<Self>);
            let _status_value = rt::guard(&raw mut status_value);
            if !Status::ok(&raw const status_value) {
                <StatusOr<TupleU8Tuple>>::construct_from_status_status(ret, &raw const status_value);
                return;
            }
        }
        {
            let mut seed = rt::room!(OptionalU8TupleTuple);
            <DomainBase<Self, TupleModuleGraphSpec, TupleU8Tuple>>::maybe_get_random_seed_bit_gen_ref_8(
                &raw mut seed,
                this as *mut DomainBase<Self, TupleModuleGraphSpec, TupleU8Tuple>,
                prng,
            );
            let _seed = rt::guard(&raw mut seed);
            if OptionalU8TupleTuple::to_bool_2(&raw const seed) {
                <StatusOr<TupleU8Tuple>>::construct_from_u_2::<*mut TupleU8Tuple, TupleU8Tuple>(
                    ret,
                    OptionalU8TupleTuple::deref_move_2(&raw mut seed),
                );
                return;
            }
        }
        apply_index_1_2::<StatusOr<TupleU8Tuple>, AggregateOfImplInitWithTraversalCtxClosure_2<Self>, (), (), ()>(
            ret,
            AggregateOfImplInitWithTraversalCtxClosure_2::<Self> { this_: this, prng: &raw mut prng, ctx },
        );
    }

    #[inline]
    pub unsafe fn update_memory_dictionary_module_graph_spec(
        this: *mut Self,
        val: *const TupleU8Tuple,
        mut cmp_tables: *const TablesOfRecentCompares,
    ) {
        // Copy codes from Mutate that does the mutable domain filtering things.
        let size = rt::room!(integral_constant<i32>);
        let mut bound = bind_aggregate_value_u8_const(val, size);
        // Apply UpdateMemoryDictionary to every mutable domain.
        apply_index_update_memory_dictionary_closure_1_4(UpdateMemoryDictionaryClosure::<
            Self,
            tuple_1<*const TupleU8ListTupleU8>,
        > {
            this_: this,
            bound: &raw mut bound,
            cmp_tables: &raw mut cmp_tables,
        });
    }

    #[inline]
    pub unsafe fn get_printer(
        this: *const Self,
    ) -> AggregatePrinter<Self, TupleAggregateOfImpl<AggregateOfImplDriverActionSpec>> {
        AggregatePrinter::<Self, TupleAggregateOfImpl<AggregateOfImplDriverActionSpec>> {
            domain: this,
            inner: &raw const (*this).inner,
            type_name: get_type_name_if_user_defined_module_graph_spec_tuple(),
        }
    }

    #[inline]
    pub unsafe fn validate_corpus_value_module_graph_spec(
        ret: *mut Status,
        this: *const Self,
        corpus_value: *const TupleU8Tuple,
    ) {
        ok_status(ret);
        let _result = rt::guard(ret);
        apply_index_validate_corpus_value_closure_1_7(
            AggregateOfImplValidateCorpusValueClosure::<Self, TupleU8Tuple> { result: ret, this_: this, corpus_value },
        );
        core::mem::forget(_result);
    }
}

impl AggregateOfImplOpKind {
    #[inline]
    pub unsafe fn init_stmt_spec(
        this: *mut Self,
        mut prng: BitGenRef,
    ) -> tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType, u8> {
        let mut seed = DomainBaseStmtSpecAggregateOfImpl::maybe_get_random_seed_bit_gen_ref_6(
            this as *mut DomainBaseStmtSpecAggregateOfImpl,
            prng,
        );
        if OptionalElementOfImplCorpusTypeTupleU8ElementOfImplCorpusType::to_bool(&raw const seed) {
            return *OptionalElementOfImplCorpusTypeTupleU8ElementOfImplCorpusType::deref_mut_2(&raw mut seed);
        }
        apply_4::<
            *mut AggregateOfImplInitClosureU8ArbitraryImpl,
            *mut TupleWrapperKind,
            tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType, u8>,
            AggregateOfImplInitClosureU8ArbitraryImpl,
            *mut TupleWrapperKind,
            (),
            (),
            (),
            (),
            (),
            160,
            240,
        >(
            &mut AggregateOfImplInitClosureU8ArbitraryImpl { prng: &raw mut prng, _of: std::marker::PhantomData },
            &raw mut (*this).inner,
        )
    }

    #[inline]
    pub unsafe fn init_with_traversal_ctx_yes(
        ret: *mut StatusOrElementOfImplCorpusTypeTupleElementOfImplCorpusType,
        this: *mut Self,
        mut prng: BitGenRef,
        ctx: *mut InitTraversalContext<Self>,
    ) {
        {
            let mut status_value = rt::room!(Status);
            TraversalContext::<Self>::status(&raw mut status_value, ctx as *const TraversalContext<Self>);
            let _status_value = rt::guard(&raw mut status_value);
            if !Status::ok(&raw const status_value) {
                StatusOrElementOfImplCorpusTypeTupleElementOfImplCorpusType::construct_from_status_status(
                    ret,
                    &raw const status_value,
                );
                return;
            }
        }
        let mut seed = DomainBaseStmtSpecAggregateOfImpl::maybe_get_random_seed_bit_gen_ref_6(
            this as *mut DomainBaseStmtSpecAggregateOfImpl,
            prng,
        );
        if OptionalElementOfImplCorpusTypeTupleU8ElementOfImplCorpusType::to_bool(&raw const seed) {
            StatusOrElementOfImplCorpusTypeTupleElementOfImplCorpusType::construct_from_u_move(
                ret,
                OptionalElementOfImplCorpusTypeTupleU8ElementOfImplCorpusType::deref_move(&raw mut seed),
            );
            return;
        }
        apply_index_4_2::<
            StatusOrElementOfImplCorpusTypeTupleElementOfImplCorpusType,
            AggregateOfImplInitWithTraversalCtxClosure_2<Self>,
        >(ret, AggregateOfImplInitWithTraversalCtxClosure_2::<Self> { this_: this, prng: &raw mut prng, ctx });
    }

    #[inline]
    pub unsafe fn get_printer(this: *const Self) -> AggregatePrinter<Self, TupleWrapperKind> {
        AggregatePrinter::<Self, TupleWrapperKind> {
            domain: this,
            inner: &raw const (*this).inner,
            type_name: get_type_name_if_user_defined_stmt_spec(),
        }
    }

    #[inline]
    pub unsafe fn from_value_stmt_spec(
        this: *const Self,
        value: *const StmtSpec,
    ) -> OptionalElementOfImplCorpusTypeTupleU8ElementOfImplCorpusType {
        apply_index_4_3::<
            AggregateOfImplFromValueClosure<StmtSpec, Self>,
            OptionalElementOfImplCorpusTypeTupleU8ElementOfImplCorpusType,
        >(AggregateOfImplFromValueClosure::<StmtSpec, Self> { value, this_: this })
    }

    #[inline]
    pub unsafe fn parse_corpus_stmt_spec(
        this: *const Self,
        obj: *const IRObject,
    ) -> OptionalElementOfImplCorpusTypeTupleU8ElementOfImplCorpusType {
        parse_with_domain_tuple_tuple::<
            TupleWrapperKind,
            tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType, u8>,
            4,
            (),
            (),
            (),
            (),
            (),
        >(&raw const (*this).inner, obj, 0)
    }
}

impl AggregateOfImplYes {
    #[inline]
    pub unsafe fn init(this: *mut Self, mut prng: BitGenRef) -> TupleElementOfImplCorpusTypeTuple {
        let mut seed =
            <DomainBase<Self, ArrayType, TupleElementOfImplCorpusTypeTuple>>::maybe_get_random_seed_bit_gen_ref_7::<
                FieldType,
                OptionalElementOfImplCorpusTypeVariant_4,
            >(this as *mut DomainBase<Self, ArrayType, TupleElementOfImplCorpusTypeTuple>, prng);
        if OptionalElementOfImplCorpusTypeVariantTuple::to_bool_3(&raw const seed) {
            return *OptionalElementOfImplCorpusTypeVariantTuple::deref_mut_3(&raw mut seed);
        }
        apply_field_type_aggregate_of_impl(
            &mut AggregateOfImplInitClosure::<
                ArrayType,
                { RequireCustomCorpusType::Yes as i32 },
                AggregateOfImplConstructorOfClosure,
            > {
                prng: &raw mut prng,
                _of: std::marker::PhantomData,
            },
            &raw mut (*this).inner,
        )
    }

    #[inline]
    pub unsafe fn init_with_traversal_ctx(
        ret: *mut StatusOr<TupleElementOfImplCorpusTypeTuple>,
        this: *mut Self,
        mut prng: BitGenRef,
        ctx: *mut InitTraversalContext<Self>,
    ) {
        {
            let mut status_value = rt::room!(Status);
            TraversalContext::<Self>::status(&raw mut status_value, ctx as *const TraversalContext<Self>);
            let _status_value = rt::guard(&raw mut status_value);
            if !Status::ok(&raw const status_value) {
                <StatusOr<TupleElementOfImplCorpusTypeTuple>>::construct_from_status_status(
                    ret,
                    &raw const status_value,
                );
                return;
            }
        }
        let mut seed =
            <DomainBase<Self, ArrayType, TupleElementOfImplCorpusTypeTuple>>::maybe_get_random_seed_bit_gen_ref_7::<
                FieldType,
                OptionalElementOfImplCorpusTypeVariant_4,
            >(this as *mut DomainBase<Self, ArrayType, TupleElementOfImplCorpusTypeTuple>, prng);
        if OptionalElementOfImplCorpusTypeVariantTuple::to_bool_3(&raw const seed) {
            <StatusOr<TupleElementOfImplCorpusTypeTuple>>::construct_from_u_move(
                ret,
                OptionalElementOfImplCorpusTypeVariantTuple::deref_move_3(&raw mut seed),
            );
            return;
        }
        apply_index_init_with_traversal_ctx_closure_1_3(
            ret,
            AggregateOfImplInitWithTraversalCtxClosure_2::<Self> { this_: this, prng: &raw mut prng, ctx },
        );
    }

    #[inline]
    pub unsafe fn update_memory_dictionary_array_type(
        this: *mut Self,
        val: *const TupleElementOfImplCorpusTypeTuple,
        mut cmp_tables: *const TablesOfRecentCompares,
    ) {
        // Copy codes from Mutate that does the mutable domain filtering things.
        let size = rt::room!(integral_constant<i32>);
        let mut bound = bind_aggregate_value_element_of_impl_corpus_type_variant_const(val, size);
        // Apply UpdateMemoryDictionary to every mutable domain.
        apply_index_update_memory_dictionary_closure_1_3(UpdateMemoryDictionaryClosure::<
            Self,
            tuple_1<*const TupleElementOfImplCorpusTypeVariantVariant>,
        > {
            this_: this,
            bound: &raw mut bound,
            cmp_tables: &raw mut cmp_tables,
        });
    }

    #[inline]
    pub unsafe fn get_printer(
        this: *const Self,
    ) -> AggregatePrinter<Self, TupleAggregateOfImpl<AggregateOfImplConstructorOfClosure>> {
        AggregatePrinter::<Self, TupleAggregateOfImpl<AggregateOfImplConstructorOfClosure>> {
            domain: this,
            inner: &raw const (*this).inner,
            type_name: get_type_name_if_user_defined_array_type(),
        }
    }

    #[inline]
    pub unsafe fn validate_corpus_value_array_type(
        ret: *mut Status,
        this: *const Self,
        corpus_value: *const TupleElementOfImplCorpusTypeTuple,
    ) {
        ok_status(ret);
        let _result = rt::guard(ret);
        apply_index_validate_corpus_value_closure_1_6(AggregateOfImplValidateCorpusValueClosure::<
            Self,
            TupleElementOfImplCorpusTypeTuple,
        > {
            result: ret,
            this_: this,
            corpus_value,
        });
        core::mem::forget(_result);
    }
}

impl AggregateOfImplConstructorOfClosure {
    #[inline]
    pub unsafe fn init_field_type(this: *mut Self, mut prng: BitGenRef) -> TupleElementOfImplCorpusTypeVariantVariant {
        let mut seed = <DomainBase<Self, FieldType, TupleElementOfImplCorpusTypeVariantVariant>>::maybe_get_random_seed_bit_gen_ref_7::<(), ()>(this as *mut DomainBase<Self, FieldType, TupleElementOfImplCorpusTypeVariantVariant>, prng);
        if OptionalElementOfImplCorpusTypeVariant_4::to_bool_3(&raw const seed) {
            return *OptionalElementOfImplCorpusTypeVariant_4::deref_mut_3(&raw mut seed);
        }
        apply_constructor_of_closure(
            &mut AggregateOfImplInitClosure_2::<
                FieldType,
                { RequireCustomCorpusType::Yes as i32 },
                OneOfImplConstructorOfClosure,
                ArbitraryImplBool,
            > {
                prng: &raw mut prng,
                _of: std::marker::PhantomData,
            },
            &raw mut (*this).inner,
        )
    }

    #[inline]
    pub unsafe fn init_with_traversal_ctx_field_type(
        ret: *mut StatusOr<TupleElementOfImplCorpusTypeVariantVariant>,
        this: *mut Self,
        mut prng: BitGenRef,
        ctx: *mut InitTraversalContext<Self>,
    ) {
        {
            let mut status_value = rt::room!(Status);
            TraversalContext::<Self>::status(&raw mut status_value, ctx as *const TraversalContext<Self>);
            let _status_value = rt::guard(&raw mut status_value);
            if !Status::ok(&raw const status_value) {
                <StatusOr<TupleElementOfImplCorpusTypeVariantVariant>>::construct_from_status_status(
                    ret,
                    &raw const status_value,
                );
                return;
            }
        }
        let mut seed = <DomainBase<Self, FieldType, TupleElementOfImplCorpusTypeVariantVariant>>::maybe_get_random_seed_bit_gen_ref_7::<(), ()>(this as *mut DomainBase<Self, FieldType, TupleElementOfImplCorpusTypeVariantVariant>, prng);
        if OptionalElementOfImplCorpusTypeVariant_4::to_bool_3(&raw const seed) {
            <StatusOr<TupleElementOfImplCorpusTypeVariantVariant>>::construct_from_u_move(
                ret,
                OptionalElementOfImplCorpusTypeVariant_4::deref_move_3(&raw mut seed),
            );
            return;
        }
        apply_index_init_with_traversal_ctx_closure_2_3(
            ret,
            AggregateOfImplInitWithTraversalCtxClosure_2::<Self> { this_: this, prng: &raw mut prng, ctx },
        );
    }

    #[inline]
    pub unsafe fn get_printer(this: *const Self) -> AggregatePrinter<Self, TupleConstructorOfClosureOneOfImpl> {
        AggregatePrinter::<Self, TupleConstructorOfClosureOneOfImpl> {
            domain: this,
            inner: &raw const (*this).inner,
            type_name: get_type_name_if_user_defined_field_type(),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregateOfImplInitClosureSimd128Array {
    pub prng: *mut BitGenRef,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregateOfImplInitClosureWasmOpcodeElementOfImpl {
    pub prng: *mut BitGenRef,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregateOfImplInitClosureU8InRangeImpl {
    pub prng: *mut BitGenRef,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregateOfImplInitClosureThenExportSpec {
    pub prng: *mut BitGenRef,
}

impl AggregateOfImplInitClosureI32ArbitraryImpl {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        inner: *mut ArbitraryImpl<i32>,
        inner_2: *mut ArbitraryImpl<i32>,
        inner_3: *mut ArbitraryImpl<i32>,
        inner_4: *mut ArbitraryImpl<i32>,
    ) -> array<i32, 4> {
        array::<i32, 4> {
            __elems: [
                ArbitraryImpl::<i32>::init(inner, *(*this).prng),
                ArbitraryImpl::<i32>::init(inner_2, *(*this).prng),
                ArbitraryImpl::<i32>::init(inner_3, *(*this).prng),
                ArbitraryImpl::<i32>::init(inner_4, *(*this).prng),
            ],
        }
    }
}

impl AggregateOfImplInitClosureU8InRangeImpl {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        inner: *mut InRangeImpl<u8>,
        inner_2: *mut InRangeImpl<u8>,
        inner_3: *mut InRangeImpl<u8>,
        inner_4: *mut InRangeImpl<u8>,
        inner_5: *mut InRangeImpl<u8>,
        inner_6: *mut InRangeImpl<u8>,
        inner_7: *mut InRangeImpl<u8>,
        inner_8: *mut InRangeImpl<u8>,
        inner_9: *mut InRangeImpl<u8>,
        inner_10: *mut InRangeImpl<u8>,
        inner_11: *mut InRangeImpl<u8>,
        inner_12: *mut InRangeImpl<u8>,
        inner_13: *mut InRangeImpl<u8>,
        inner_14: *mut InRangeImpl<u8>,
        inner_15: *mut InRangeImpl<u8>,
        inner_16: *mut InRangeImpl<u8>,
    ) -> array<u8, 16> {
        array::<u8, 16> {
            __elems: [
                InRangeImpl::<u8>::init(inner, *(*this).prng),
                InRangeImpl::<u8>::init(inner_2, *(*this).prng),
                InRangeImpl::<u8>::init(inner_3, *(*this).prng),
                InRangeImpl::<u8>::init(inner_4, *(*this).prng),
                InRangeImpl::<u8>::init(inner_5, *(*this).prng),
                InRangeImpl::<u8>::init(inner_6, *(*this).prng),
                InRangeImpl::<u8>::init(inner_7, *(*this).prng),
                InRangeImpl::<u8>::init(inner_8, *(*this).prng),
                InRangeImpl::<u8>::init(inner_9, *(*this).prng),
                InRangeImpl::<u8>::init(inner_10, *(*this).prng),
                InRangeImpl::<u8>::init(inner_11, *(*this).prng),
                InRangeImpl::<u8>::init(inner_12, *(*this).prng),
                InRangeImpl::<u8>::init(inner_13, *(*this).prng),
                InRangeImpl::<u8>::init(inner_14, *(*this).prng),
                InRangeImpl::<u8>::init(inner_15, *(*this).prng),
                InRangeImpl::<u8>::init(inner_16, *(*this).prng),
            ],
        }
    }
}

impl AggregateOfImplInitClosure2 {
    #[inline]
    pub unsafe fn call_simd128(
        ret: *mut TupleCopyableAnyCopyableAny,
        this: *const Self,
        inner: *mut Domain<Simd128>,
        inner_2: *mut Domain<Simd128>,
    ) {
        *ret = {
            rt::temp!(t, CopyableAny);
            rt::temp!(t_2, CopyableAny);
            Domain::<Simd128>::init_2::<ReversibleMapImplArbitrarySimdClosure>(t.p(), inner, *(*this).prng);
            TupleCopyableAnyCopyableAny::new(t.live(), {
                Domain::<Simd128>::init_2::<ReversibleMapImplArbitrarySimdClosure>(t_2.p(), inner_2, *(*this).prng);
                t_2.live()
            })
        };
    }
}

impl AggregateOfImplInitClosureSimd128 {
    #[inline]
    pub unsafe fn call(
        ret: *mut tuple<CopyableAny, CopyableAny, CopyableAny>,
        this: *const Self,
        inner: *mut Domain<Simd128>,
        inner_2: *mut Domain<Simd128>,
        inner_3: *mut Domain<Simd128>,
    ) {
        *ret = {
            rt::temp!(t, CopyableAny);
            rt::temp!(t_2, CopyableAny);
            rt::temp!(t_3, CopyableAny);
            Domain::<Simd128>::init_2::<ReversibleMapImplArbitrarySimdClosure>(t.p(), inner, *(*this).prng);
            tuple::<CopyableAny, CopyableAny, CopyableAny>::with_3_u_copyable_any(
                t.live(),
                {
                    Domain::<Simd128>::init_2::<ReversibleMapImplArbitrarySimdClosure>(t_2.p(), inner_2, *(*this).prng);
                    t_2.live()
                },
                {
                    Domain::<Simd128>::init_2::<ReversibleMapImplArbitrarySimdClosure>(t_3.p(), inner_3, *(*this).prng);
                    t_3.live()
                },
            )
        };
    }
}

impl AggregateOfImplInitClosureSimd128Domain {
    #[inline]
    pub unsafe fn call(
        ret: *mut tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>,
        this: *const Self,
        inner: *mut Domain<Simd128>,
        inner_2: *mut Domain<Simd128>,
        inner_3: *mut Domain<Simd128>,
        inner_4: *mut Domain<Simd128>,
    ) {
        *ret = {
            rt::temp!(t, CopyableAny);
            rt::temp!(t_2, CopyableAny);
            rt::temp!(t_3, CopyableAny);
            rt::temp!(t_4, CopyableAny);
            Domain::<Simd128>::init_2::<ReversibleMapImplArbitrarySimdClosure>(t.p(), inner, *(*this).prng);
            tuple_4::<CopyableAny, CopyableAny, CopyableAny, CopyableAny>::with_4_u_move(
                t.live(),
                {
                    Domain::<Simd128>::init_2::<ReversibleMapImplArbitrarySimdClosure>(t_2.p(), inner_2, *(*this).prng);
                    t_2.live()
                },
                {
                    Domain::<Simd128>::init_2::<ReversibleMapImplArbitrarySimdClosure>(t_3.p(), inner_3, *(*this).prng);
                    t_3.live()
                },
                {
                    Domain::<Simd128>::init_2::<ReversibleMapImplArbitrarySimdClosure>(t_4.p(), inner_4, *(*this).prng);
                    t_4.live()
                },
            )
        };
    }
}

impl AggregateOfImplInitClosureValue {
    #[inline]
    pub unsafe fn call_string_arbitrary_impl(
        ret: *mut TupleStringBasicStringCopyableAny,
        this: *const Self,
        inner: *mut ArbitraryImplString,
        inner_2: *mut Domain<Value>,
    ) {
        *ret = {
            rt::temp!(t, string);
            rt::temp!(t_2, CopyableAny);
            SequenceContainerOfImplBaseI8CharTraits::init(
                t.p(),
                inner as *mut SequenceContainerOfImplBaseI8CharTraits,
                *(*this).prng,
            );
            TupleStringBasicStringCopyableAny::new(t.live(), {
                Domain::<Value>::init(t_2.p(), inner_2, *(*this).prng);
                t_2.live()
            })
        };
    }
}

impl AggregateOfImplInitClosureBoolI32 {
    #[inline]
    pub unsafe fn call(
        ret: *mut TupleI32I32U8Allocator,
        this: *const Self,
        inner: *mut ArbitraryImpl<i32>,
        inner_2: *mut ArbitraryImpl<i32>,
        inner_3: *mut SequenceContainerOfImplU8,
        inner_4: *mut ArbitraryImplBool,
    ) {
        *ret = {
            rt::temp!(t, vector<u8, allocator<u8>>);
            TupleI32I32U8Allocator::with_4_u_i32(
                ArbitraryImpl::<i32>::init(inner, *(*this).prng),
                ArbitraryImpl::<i32>::init(inner_2, *(*this).prng),
                {
                    SequenceContainerOfImplBaseU8::init_u8(
                        t.p(),
                        inner_3 as *mut SequenceContainerOfImplBaseU8,
                        *(*this).prng,
                    );
                    t.live()
                },
                &mut ArbitraryImplBool::init(inner_4, *(*this).prng),
            )
        };
    }
}

impl AggregateOfImplInitClosureI32Tuple {
    #[inline]
    pub unsafe fn call(
        ret: *mut TupleI32I32U8,
        this: *const Self,
        inner: *mut ArbitraryImpl<i32>,
        inner_2: *mut ArbitraryImpl<i32>,
        inner_3: *mut SequenceContainerOfImplU8,
    ) {
        *ret = {
            rt::temp!(t, vector<u8, allocator<u8>>);
            TupleI32I32U8::with_3_u_i32(
                ArbitraryImpl::<i32>::init(inner, *(*this).prng),
                ArbitraryImpl::<i32>::init(inner_2, *(*this).prng),
                {
                    SequenceContainerOfImplBaseU8::init_u8(
                        t.p(),
                        inner_3 as *mut SequenceContainerOfImplBaseU8,
                        *(*this).prng,
                    );
                    t.live()
                },
            )
        };
    }
}

impl AggregateOfImplInitClosureBoolSimd128 {
    #[inline]
    pub unsafe fn call(
        ret: *mut TupleCopyableAnyTupleCopyableAny,
        this: *const Self,
        inner: *mut AggregateOfImplSimd128DomainSimd128Domain,
        inner_2: *mut Domain<FuzzExtMulPairwiseTree>,
        inner_3: *mut InRangeImpl<i32>,
        inner_4: *mut ArbitraryImplBool,
    ) {
        *ret = {
            rt::temp!(t, tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>);
            rt::temp!(t_2, CopyableAny);
            AggregateOfImplSimd128DomainSimd128Domain::init::<0>(t.p(), inner, *(*this).prng);
            TupleCopyableAnyTupleCopyableAny::with_4_u_copyable_any(
                t.live(),
                {
                    Domain::<FuzzExtMulPairwiseTree>::init(t_2.p(), inner_2, *(*this).prng);
                    t_2.live()
                },
                &mut InRangeImpl::<i32>::init(inner_3, *(*this).prng),
                &mut ArbitraryImplBool::init(inner_4, *(*this).prng),
            )
        };
    }
}

impl AggregateOfImplInitClosureI32Set {
    #[inline]
    pub unsafe fn call_i32_set(
        ret: *mut TupleListList<list<i32, allocator<i32>>>,
        this: *const Self,
        inner: *mut AssociativeContainerOfImpl<SetI32Allocator, InRangeImpl<i32>, i32>,
        inner_2: *mut AssociativeContainerOfImpl<SetI32Allocator, InRangeImpl<i32>, i32>,
    ) {
        {
            rt::temp!(t, list<i32, allocator<i32>>);
            rt::temp!(t_2, list<i32, allocator<i32>>);
            AssociativeContainerOfImpl::<SetI32Allocator, InRangeImpl<i32>, i32>::init(t.p(), inner, *(*this).prng);
            TupleListList::<list<i32, allocator<i32>>>::construct(ret, t.live(), {
                AssociativeContainerOfImpl::<SetI32Allocator, InRangeImpl<i32>, i32>::init(
                    t_2.p(),
                    inner_2,
                    *(*this).prng,
                );
                t_2.live()
            });
        }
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
    pub unsafe fn call_string_sequence_container_of_impl(
        ret: *mut TupleStringBasicStringString,
        this: *const Self,
        inner: *mut SequenceContainerOfImplI8InRangeImpl,
        inner_2: *mut SequenceContainerOfImplI8InRangeImpl,
    ) {
        *ret = {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            SequenceContainerOfImplBaseI8Allocator::init(
                t.p(),
                inner as *mut SequenceContainerOfImplBaseI8Allocator,
                *(*this).prng,
            );
            TupleStringBasicStringString::new(t.live(), {
                SequenceContainerOfImplBaseI8Allocator::init(
                    t_2.p(),
                    inner_2 as *mut SequenceContainerOfImplBaseI8Allocator,
                    *(*this).prng,
                );
                t_2.live()
            })
        };
    }
}

impl AggregateOfImplInitClosure<TupleStringBasicStringI8, { RequireCustomCorpusType::No as i32 }, ArbitraryImplString> {
    #[inline]
    pub unsafe fn call_string(ret: *mut TupleStringBasicStringI8, this: *const Self, inner: *mut ArbitraryImplString) {
        *ret = {
            rt::temp!(t, string);
            SequenceContainerOfImplBaseI8CharTraits::init(
                t.p(),
                inner as *mut SequenceContainerOfImplBaseI8CharTraits,
                *(*this).prng,
            );
            TupleStringBasicStringI8::new(t.live())
        };
    }
}

impl AggregateOfImplInitClosure<TupleStringBasicStringI8, { RequireCustomCorpusType::No as i32 }, MapImplValue> {
    #[inline]
    pub unsafe fn call_fn(ret: *mut TupleTuple<TupleCopyableAny>, this: *const Self, inner: *mut MapImplValue) {
        *ret = {
            rt::temp!(t, TupleCopyableAny);
            MapImplValue::init_bit_gen_ref_3(t.p(), inner, *(*this).prng);
            TupleTuple::<TupleCopyableAny>::new(t.live())
        };
    }
}

impl AggregateOfImplInitClosureI32Vector {
    #[inline]
    pub unsafe fn call_i32_vector(
        ret: *mut TupleI32VectorI32,
        this: *const Self,
        inner: *mut SequenceContainerOfImplI32,
        inner_2: *mut InRangeImpl<i32>,
    ) {
        *ret = {
            rt::temp!(t, vector<i32, allocator<i32>>);
            SequenceContainerOfImplBaseI32::init(t.p(), inner as *mut SequenceContainerOfImplBaseI32, *(*this).prng);
            TupleI32VectorI32::new(t.live(), &mut InRangeImpl::<i32>::init(inner_2, *(*this).prng))
        };
    }
}

impl
    AggregateOfImplInitClosure<
        TupleModuleGraphSpec,
        { RequireCustomCorpusType::No as i32 },
        AggregateOfImplDriverActionSpec,
    >
{
    #[inline]
    pub unsafe fn call_module_graph_spec(
        ret: *mut TupleU8Tuple,
        this: *const Self,
        inner: *mut AggregateOfImplDriverActionSpec,
    ) {
        {
            rt::temp!(t, TupleU8ListTupleU8);
            AggregateOfImplDriverActionSpec::init::<1880>(t.p(), inner, *(*this).prng);
            TupleU8Tuple::construct(ret, t.live());
        }
    }
}

impl AggregateOfImplInitClosureBoolWasmOpcode {
    #[inline]
    pub unsafe fn call(
        ret: *mut TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny,
        this: *const Self,
        inner: *mut ElementOfImplWasmOpcode,
        inner_2: *mut AggregateOfImplSimd128DomainSimd128,
        inner_3: *mut InRangeImpl<i32>,
        inner_4: *mut ArbitraryImplBool,
    ) {
        *ret = {
            rt::temp!(t, tuple<CopyableAny, CopyableAny, CopyableAny>);
            TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny::with_4_u_copyable_any_tuple(
                ElementOfImplWasmOpcode::init(inner, *(*this).prng),
                {
                    AggregateOfImplSimd128DomainSimd128::init_simd128(t.p(), inner_2, *(*this).prng);
                    t.live()
                },
                &mut InRangeImpl::<i32>::init(inner_3, *(*this).prng),
                &mut ArbitraryImplBool::init(inner_4, *(*this).prng),
            )
        };
    }
}

impl AggregateOfImplInitClosureWasmOpcode {
    #[inline]
    pub unsafe fn call(
        ret: *mut tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny>,
        this: *const Self,
        inner: *mut ElementOfImplWasmOpcode,
        inner_2: *mut Domain<Float32>,
        inner_3: *mut Domain<Float32>,
    ) {
        *ret = {
            rt::temp!(t, CopyableAny);
            rt::temp!(t_2, CopyableAny);
            tuple::<ElementOfImplCorpusType, CopyableAny, CopyableAny>::with_3_u_copyable_any(
                ElementOfImplWasmOpcode::init(inner, *(*this).prng),
                {
                    Domain::<Float32>::init_2::<ReversibleMapImplArbitraryFloat32Closure>(
                        t.p(),
                        inner_2,
                        *(*this).prng,
                    );
                    t.live()
                },
                {
                    Domain::<Float32>::init_2::<ReversibleMapImplArbitraryFloat32Closure>(
                        t_2.p(),
                        inner_3,
                        *(*this).prng,
                    );
                    t_2.live()
                },
            )
        };
    }
}

impl AggregateOfImplInitClosureFloat32 {
    #[inline]
    pub unsafe fn call_wasm_opcode(
        ret: *mut TupleElementOfImplCorpusTypeCopyableAny,
        this: *const Self,
        inner: *mut ElementOfImplWasmOpcode,
        inner_2: *mut Domain<Float32>,
    ) {
        *ret = {
            rt::temp!(t, CopyableAny);
            TupleElementOfImplCorpusTypeCopyableAny::new(ElementOfImplWasmOpcode::init(inner, *(*this).prng), {
                Domain::<Float32>::init_2::<ReversibleMapImplArbitraryFloat32Closure>(t.p(), inner_2, *(*this).prng);
                t.live()
            })
        };
    }
}

impl AggregateOfImplInitClosureFuzzBinopOp {
    #[inline]
    pub unsafe fn call(
        ret: *mut tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, CopyableAny, CopyableAny>,
        this: *const Self,
        inner: *mut ElementOfImplWasmOpcode,
        inner_2: *mut ElementOfImplWasmOpcode,
        inner_3: *mut Domain<Simd128>,
        inner_4: *mut FilterImpl<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>,
    ) {
        *ret = {
            rt::temp!(t, CopyableAny);
            rt::temp!(t_2, CopyableAny);
            tuple_4::<ElementOfImplCorpusType, ElementOfImplCorpusType, CopyableAny, CopyableAny>::with_4_u_element_of_impl_corpus_type(ElementOfImplWasmOpcode::init(inner, *(*this).prng), ElementOfImplWasmOpcode::init(inner_2, *(*this).prng), {
                Domain::<Simd128>::init_2::<ReversibleMapImplArbitrarySimdClosure>(t.p(), inner_3, *(*this).prng);
                t.live()
            }, {
                FilterImpl::<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>::init::<unsafe fn(*mut vector<FuzzBinopOp, allocator<FuzzBinopOp>>, *mut TypedDomainConcept<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>, BitGenRef), unsafe fn(*mut vector<FuzzBinopOp, allocator<FuzzBinopOp>>, *const TypedDomainConcept<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>, *const CopyableAny)>(t_2.p(), inner_4, *(*this).prng);
                t_2.live()
            })
        };
    }
}

impl AggregateOfImplInitClosureSimd128Array {
    #[inline]
    pub unsafe fn call(
        ret: *mut TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2,
        this: *const Self,
        inner: *mut ElementOfImplWasmOpcode,
        inner_2: *mut ElementOfImplWasmOpcode,
        inner_3: *mut ElementOfImplWasmOpcode,
        inner_4: *mut AggregateOfImplSimd128DomainSimd128Domain,
        inner_5: *mut AggregateOfImplU8InRangeImplU8,
        inner_6: *mut AggregateOfImplU8InRangeImplU8,
        inner_7: *mut AggregateOfImplU8InRangeImplU8,
        inner_8: *mut AggregateOfImplU8InRangeImplU8,
        inner_9: *mut AggregateOfImplU8InRangeImplU8,
        inner_10: *mut AggregateOfImplU8InRangeImplU8,
        inner_11: *mut InRangeImpl<i32>,
        inner_12: *mut ArbitraryImplBool,
    ) {
        {
            rt::temp!(t, tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>);
            TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2::construct_with_12_u::<
                ElementOfImplCorpusType,
                *mut array<u8, 16>,
                *mut i32,
                *mut bool,
            >(
                ret,
                ElementOfImplWasmOpcode::init(inner, *(*this).prng),
                ElementOfImplWasmOpcode::init(inner_2, *(*this).prng),
                ElementOfImplWasmOpcode::init(inner_3, *(*this).prng),
                {
                    AggregateOfImplSimd128DomainSimd128Domain::init::<0>(t.p(), inner_4, *(*this).prng);
                    t.live()
                },
                &mut AggregateOfImplU8InRangeImplU8::init(inner_5, *(*this).prng),
                &mut AggregateOfImplU8InRangeImplU8::init(inner_6, *(*this).prng),
                &mut AggregateOfImplU8InRangeImplU8::init(inner_7, *(*this).prng),
                &mut AggregateOfImplU8InRangeImplU8::init(inner_8, *(*this).prng),
                &mut AggregateOfImplU8InRangeImplU8::init(inner_9, *(*this).prng),
                &mut AggregateOfImplU8InRangeImplU8::init(inner_10, *(*this).prng),
                &mut InRangeImpl::<i32>::init(inner_11, *(*this).prng),
                &mut ArbitraryImplBool::init(inner_12, *(*this).prng),
            );
        }
    }
}

impl AggregateOfImplInitClosureWasmOpcodeElementOfImpl {
    #[inline]
    pub unsafe fn call(
        ret: *mut TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny,
        this: *const Self,
        inner: *mut ElementOfImplWasmOpcode,
        inner_2: *mut ElementOfImplWasmOpcode,
        inner_3: *mut ElementOfImplWasmOpcode,
        inner_4: *mut ElementOfImplWasmOpcode,
        inner_5: *mut AggregateOfImplSimd128,
        inner_6: *mut OneOfImplI32,
        inner_7: *mut InRangeImpl<u8>,
        inner_8: *mut InRangeImpl<i32>,
        inner_9: *mut ArbitraryImplBool,
    ) {
        *ret = {
            rt::temp!(t, TupleCopyableAnyCopyableAny);
            TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny::new(
                ElementOfImplWasmOpcode::init(inner, *(*this).prng),
                ElementOfImplWasmOpcode::init(inner_2, *(*this).prng),
                ElementOfImplWasmOpcode::init(inner_3, *(*this).prng),
                ElementOfImplWasmOpcode::init(inner_4, *(*this).prng),
                {
                    AggregateOfImplSimd128::init(t.p(), inner_5, *(*this).prng);
                    t.live()
                },
                &mut OneOfImplI32::init(inner_6, *(*this).prng),
                &mut InRangeImpl::<u8>::init(inner_7, *(*this).prng),
                &mut InRangeImpl::<i32>::init(inner_8, *(*this).prng),
                &mut ArbitraryImplBool::init(inner_9, *(*this).prng),
            )
        };
    }
}

impl AggregateOfImplInitClosureSourceModuleSpec {
    #[inline]
    pub unsafe fn call(
        ret: *mut TupleU8ListTupleU8,
        this: *const Self,
        inner: *mut SequenceContainerOfImplSourceModuleSpec,
        inner_2: *mut SequenceContainerOfImplSyntheticModuleKind,
        inner_3: *mut SequenceContainerOfImplDriverActionSpec,
    ) {
        {
            rt::temp!(t, list<TupleU8ListU8, allocator<TupleU8ListU8>>);
            rt::temp!(t_2, list<ElementOfImplCorpusType, allocator<usize>>);
            rt::temp!(t_3, list<TupleElementOfImplCorpusTypeU8, allocator<TupleElementOfImplCorpusTypeU8>>);
            SequenceContainerOfImplBaseU8InRangeImpl::init_bit_gen_ref(
                t.p(),
                inner as *mut SequenceContainerOfImplBaseU8InRangeImpl,
                *(*this).prng,
            );
            TupleU8ListTupleU8::construct_with_3_u::<
                *mut list<TupleU8ListU8, allocator<TupleU8ListU8>>,
                *mut list<ElementOfImplCorpusType, allocator<usize>>,
                list<TupleU8ListU8, allocator<TupleU8ListU8>>,
            >(
                ret,
                t.live(),
                {
                    SequenceContainerOfImplBaseSyntheticModuleKind::init(
                        t_2.p(),
                        inner_2 as *mut SequenceContainerOfImplBaseSyntheticModuleKind,
                        *(*this).prng,
                    );
                    t_2.live()
                },
                {
                    SequenceContainerOfImplBaseDriverActionSpec::init(
                        t_3.p(),
                        inner_3 as *mut SequenceContainerOfImplBaseDriverActionSpec,
                        *(*this).prng,
                    );
                    t_3.live()
                },
            );
        }
    }
}

impl AggregateOfImplInitClosureThenExportSpec {
    #[inline]
    pub unsafe fn call(
        ret: *mut TupleU8ListU8,
        this: *const Self,
        inner: *mut SequenceContainerOfImplEdgeSpec,
        inner_2: *mut ElementOfImpl<DefaultExportKind>,
        inner_3: *mut InRangeImpl<u8>,
        inner_4: *mut AggregateOfImplU8ArbitraryImpl,
        inner_5: *mut SequenceContainerOfImplStmtSpec,
    ) {
        {
            rt::temp!(t, list<TupleU8ElementOfImplCorpusType, allocator<TupleU8ElementOfImplCorpusType>>);
            rt::temp!(t_2, ListElementOfImplCorpusType);
            SequenceContainerOfImplBaseEdgeSpec::init(
                t.p(),
                inner as *mut SequenceContainerOfImplBaseEdgeSpec,
                *(*this).prng,
            );
            TupleU8ListU8::construct(
                ret,
                t.live(),
                &mut <ElementOfImpl<DefaultExportKind>>::init(inner_2, *(*this).prng),
                &mut InRangeImpl::<u8>::init(inner_3, *(*this).prng),
                &mut AggregateOfImplU8ArbitraryImpl::init_then_export_spec(inner_4, *(*this).prng),
                {
                    SequenceContainerOfImplBaseOpKind::init(
                        t_2.p(),
                        inner_5 as *mut SequenceContainerOfImplBaseOpKind,
                        *(*this).prng,
                    );
                    t_2.live()
                },
            );
        }
    }
}

impl AggregateOfImplInitClosureU8ArbitraryImpl {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        inner: *mut ElementOfImpl<WrapperKind>,
        inner_2: *mut ElementOfImpl<OpKind>,
        inner_3: *mut ElementOfImpl<OpKind>,
        inner_4: *mut ArbitraryImpl<u8>,
    ) -> tuple_4<ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType, u8> {
        tuple_4::<ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType, u8>::with_4_u(
            <ElementOfImpl<WrapperKind>>::init(inner, *(*this).prng),
            <ElementOfImpl<OpKind>>::init(inner_2, *(*this).prng),
            <ElementOfImpl<OpKind>>::init(inner_3, *(*this).prng),
            ArbitraryImpl::<u8>::init(inner_4, *(*this).prng),
        )
    }
}

impl AggregateOfImplInitClosureThenSettleKind {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        inner: *mut ElementOfImpl<ThenSettleKind>,
        inner_2: *mut ElementOfImpl<OpKind>,
        inner_3: *mut ArbitraryImpl<u8>,
    ) -> tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8> {
        tuple::<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>::with_3_u(
            <ElementOfImpl<ThenSettleKind>>::init(inner, *(*this).prng),
            <ElementOfImpl<OpKind>>::init(inner_2, *(*this).prng),
            ArbitraryImpl::<u8>::init(inner_3, *(*this).prng),
        )
    }
}

impl
    AggregateOfImplInitClosure<ArrayType, { RequireCustomCorpusType::Yes as i32 }, AggregateOfImplConstructorOfClosure>
{
    #[inline]
    pub unsafe fn call_field_type_aggregate_of_impl(
        this: *const Self,
        inner: *mut AggregateOfImplConstructorOfClosure,
    ) -> TupleElementOfImplCorpusTypeTuple {
        TupleElementOfImplCorpusTypeTuple::new(&mut AggregateOfImplConstructorOfClosure::init_field_type(
            inner,
            *(*this).prng,
        ))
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
    pub unsafe fn call_constructor_of_closure(
        this: *const Self,
        inner: *mut OneOfImplConstructorOfClosure,
        inner_2: *mut ArbitraryImplBool,
    ) -> TupleElementOfImplCorpusTypeVariantVariant {
        TupleElementOfImplCorpusTypeVariantVariant::new(
            &mut OneOfImplConstructorOfClosure::init(inner, *(*this).prng),
            ArbitraryImplBool::init(inner_2, *(*this).prng),
        )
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
    pub unsafe fn call_val_type(
        ret: *mut TupleListList<
            list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>,
        >,
        this: *const Self,
        inner: *mut SequenceContainerOfImplConstructorOfClosureValType,
        inner_2: *mut SequenceContainerOfImplConstructorOfClosureValType,
    ) {
        {
            rt::temp!(t, list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>);
            rt::temp!(t_2, list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>);
            SequenceContainerOfImplBaseConstructorOfClosure::init(
                t.p(),
                inner as *mut SequenceContainerOfImplBaseConstructorOfClosure,
                *(*this).prng,
            );
            TupleListList::<list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>>::construct(ret, t.live(), {
                SequenceContainerOfImplBaseConstructorOfClosure::init(t_2.p(), inner_2 as *mut SequenceContainerOfImplBaseConstructorOfClosure, *(*this).prng);
                t_2.live()
            });
        }
    }
}

impl AggregateOfImplInitClosureConstructorOfClosure {
    #[inline]
    pub unsafe fn call_sub_type(
        ret: *mut TupleVariant,
        this: *const Self,
        inner: *mut SequenceContainerOfImplConstructorOfClosureSubType,
        inner_2: *mut ElementOfImpl<bool, VectorBool>,
    ) {
        {
            rt::temp!(t, list<TupleElementOfImplCorpusTypeVariantList, allocator<TupleElementOfImplCorpusTypeVariantList>>);
            SequenceContainerOfImplBaseSubType::init_bit_gen_ref(
                t.p(),
                inner as *mut SequenceContainerOfImplBaseSubType,
                *(*this).prng,
            );
            TupleVariant::construct(
                ret,
                t.live(),
                &mut ElementOfImpl::<bool, VectorBool>::init(inner_2, *(*this).prng),
            );
        }
    }
}

impl AggregateOfImplInitClosure<StructType, { RequireCustomCorpusType::Yes as i32 }, SequenceContainerOfImplFieldType> {
    #[inline]
    pub unsafe fn call_field_type_vector(
        ret: *mut TupleList<
            list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>,
        >,
        this: *const Self,
        inner: *mut SequenceContainerOfImplFieldType,
    ) {
        {
            rt::temp!(t, list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>);
            SequenceContainerOfImplBaseFieldType::init(
                t.p(),
                inner as *mut SequenceContainerOfImplBaseFieldType,
                *(*this).prng,
            );
            TupleList::<
                list<TupleElementOfImplCorpusTypeVariantVariant, allocator<TupleElementOfImplCorpusTypeVariantVariant>>,
            >::construct(ret, t.live());
        }
    }
}

impl AggregateOfImplWasmOpcode {
    #[inline]
    pub unsafe fn init_with_traversal_ctx_wasm_opcode(
        ret: *mut StatusOr<TupleElementOfImplCorpusTypeCopyableAny>,
        this: *mut Self,
        mut prng: BitGenRef,
        ctx: *mut InitTraversalContext<Self>,
    ) {
        {
            let mut status_value = rt::room!(Status);
            TraversalContext::<Self>::status(&raw mut status_value, ctx as *const TraversalContext<Self>);
            let _status_value = rt::guard(&raw mut status_value);
            if !Status::ok(&raw const status_value) {
                <StatusOr<TupleElementOfImplCorpusTypeCopyableAny>>::construct_from_status_status(
                    ret,
                    &raw const status_value,
                );
                return;
            }
        }
        {
            let mut seed = rt::room!(OptionalElementOfImplCorpusTypeTupleCopyableAny_2);
            <DomainBase<Self, TupleWasmOpcode, TupleElementOfImplCorpusTypeCopyableAny>>::maybe_get_random_seed::<(), ()>(
                &raw mut seed,
                this as *mut DomainBase<Self, TupleWasmOpcode, TupleElementOfImplCorpusTypeCopyableAny>,
                prng,
            );
            let _seed = rt::guard(&raw mut seed);
            if OptionalElementOfImplCorpusTypeTupleCopyableAny_2::to_bool(&raw const seed) {
                <StatusOr<TupleElementOfImplCorpusTypeCopyableAny>>::construct_from_u(
                    ret,
                    OptionalElementOfImplCorpusTypeTupleCopyableAny_2::deref_move(&raw mut seed),
                );
                return;
            }
        }
        apply_index_init_with_traversal_ctx_closure_2_2(
            ret,
            AggregateOfImplInitWithTraversalCtxClosure_2::<Self> { this_: this, prng: &raw mut prng, ctx },
        );
    }

    #[inline]
    pub unsafe fn get_printer(this: *const Self) -> AggregatePrinter<Self, TupleWasmOpcodeElementOfImplFloat32> {
        AggregatePrinter::<Self, TupleWasmOpcodeElementOfImplFloat32> {
            domain: this,
            inner: &raw const (*this).inner,
            type_name: get_type_name_if_user_defined_wasm_opcode_3(),
        }
    }
}

impl AggregateOfImplInitWithTraversalCtxClosure_2<AggregateOfImplI32ArbitraryImpl> {
    #[inline]
    pub unsafe fn call(
        ret: *mut StatusOr<array<i32, 4>>,
        this: *const Self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
        is_4: integral_constant<usize>,
    ) {
        let mut results = TupleI32OptionalI32Optional::new();
        let mut status = rt::room!(Status);
        ok_status(&raw mut status);
        let _status = rt::guard(&raw mut status);
        let init_one = AggregateOfImplInitWithTraversalCtxClosure::<
            AggregateOfImplI32ArbitraryImpl,
            TupleI32OptionalI32Optional,
        > {
            this_: (*this).this_,
            prng: (*this).prng,
            ctx: (*this).ctx,
            status: &raw mut status,
            results: &raw mut results,
        };
        if !(AggregateOfImplInitWithTraversalCtxClosure::<AggregateOfImplI32ArbitraryImpl, TupleI32OptionalI32Optional>::call::<i32, StatusOrData<i32>, DomainBaseI32ArbitraryImpl, InitTraversalContext<ArbitraryImpl<i32>>, ArbitraryImpl<i32>, 0, 0, optional<i32>, 0, ()>(&raw const init_one, is) && (AggregateOfImplInitWithTraversalCtxClosure::<AggregateOfImplI32ArbitraryImpl, TupleI32OptionalI32Optional>::call::<i32, StatusOrData<i32>, DomainBaseI32ArbitraryImpl, InitTraversalContext<ArbitraryImpl<i32>>, ArbitraryImpl<i32>, 1, 0, optional<i32>, 0, ()>(&raw const init_one, is_2) && (AggregateOfImplInitWithTraversalCtxClosure::<AggregateOfImplI32ArbitraryImpl, TupleI32OptionalI32Optional>::call::<i32, StatusOrData<i32>, DomainBaseI32ArbitraryImpl, InitTraversalContext<ArbitraryImpl<i32>>, ArbitraryImpl<i32>, 2, 0, optional<i32>, 0, ()>(&raw const init_one, is_3) && AggregateOfImplInitWithTraversalCtxClosure::<AggregateOfImplI32ArbitraryImpl, TupleI32OptionalI32Optional>::call::<i32, StatusOrData<i32>, DomainBaseI32ArbitraryImpl, InitTraversalContext<ArbitraryImpl<i32>>, ArbitraryImpl<i32>, 3, 336, optional<i32>, 0, ()>(&raw const init_one, is_4)))) {
            <StatusOr<array<i32, 4>>>::construct_from_status(ret, &raw mut status);
            return;
        }
        <StatusOr<array<i32, 4>>>::construct_from_u_3(
            ret,
            array::<i32, 4> {
                __elems: [
                    *optional::<i32>::deref_move(get_mut_0_tuple::<
                        optional<i32>,
                        optional<i32>,
                        optional<i32>,
                        optional<i32>,
                    >(&raw mut results)),
                    *optional::<i32>::deref_move(get_mut_1_tuple::<
                        optional<i32>,
                        optional<i32>,
                        optional<i32>,
                        optional<i32>,
                    >(&raw mut results)),
                    *optional::<i32>::deref_move(get_mut_2_tuple::<
                        optional<i32>,
                        optional<i32>,
                        optional<i32>,
                        optional<i32>,
                    >(&raw mut results)),
                    *optional::<i32>::deref_move(get_mut_3_tuple::<
                        optional<i32>,
                        optional<i32>,
                        optional<i32>,
                        optional<i32>,
                    >(&raw mut results)),
                ],
            },
        );
    }
}

impl AggregateOfImplInitWithTraversalCtxClosure_2<AggregateOfImplU8InRangeImplU8> {
    #[inline]
    pub unsafe fn call(
        ret: *mut StatusOr<array<u8, 16>>,
        this: *const Self,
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
        let mut results = tuple_16::<optional<u8>>::new();
        let mut status = rt::room!(Status);
        ok_status(&raw mut status);
        let _status = rt::guard(&raw mut status);
        let init_one =
            AggregateOfImplInitWithTraversalCtxClosure::<AggregateOfImplU8InRangeImplU8, tuple_16<optional<u8>>> {
                this_: (*this).this_,
                prng: (*this).prng,
                ctx: (*this).ctx,
                status: &raw mut status,
                results: &raw mut results,
            };
        if !(AggregateOfImplInitWithTraversalCtxClosure::<AggregateOfImplU8InRangeImplU8, tuple_16<optional<u8>>>::call::<0>(&raw const init_one, is) && (AggregateOfImplInitWithTraversalCtxClosure::<AggregateOfImplU8InRangeImplU8, tuple_16<optional<u8>>>::call::<1>(&raw const init_one, is_2) && (AggregateOfImplInitWithTraversalCtxClosure::<AggregateOfImplU8InRangeImplU8, tuple_16<optional<u8>>>::call::<2>(&raw const init_one, is_3) && (AggregateOfImplInitWithTraversalCtxClosure::<AggregateOfImplU8InRangeImplU8, tuple_16<optional<u8>>>::call::<3>(&raw const init_one, is_4) && (AggregateOfImplInitWithTraversalCtxClosure::<AggregateOfImplU8InRangeImplU8, tuple_16<optional<u8>>>::call::<4>(&raw const init_one, is_5) && (AggregateOfImplInitWithTraversalCtxClosure::<AggregateOfImplU8InRangeImplU8, tuple_16<optional<u8>>>::call::<5>(&raw const init_one, is_6) && (AggregateOfImplInitWithTraversalCtxClosure::<AggregateOfImplU8InRangeImplU8, tuple_16<optional<u8>>>::call::<6>(&raw const init_one, is_7) && (AggregateOfImplInitWithTraversalCtxClosure::<AggregateOfImplU8InRangeImplU8, tuple_16<optional<u8>>>::call::<7>(&raw const init_one, is_8) && (AggregateOfImplInitWithTraversalCtxClosure::<AggregateOfImplU8InRangeImplU8, tuple_16<optional<u8>>>::call::<8>(&raw const init_one, is_9) && (AggregateOfImplInitWithTraversalCtxClosure::<AggregateOfImplU8InRangeImplU8, tuple_16<optional<u8>>>::call::<9>(&raw const init_one, is_10) && (AggregateOfImplInitWithTraversalCtxClosure::<AggregateOfImplU8InRangeImplU8, tuple_16<optional<u8>>>::call::<10>(&raw const init_one, is_11) && (AggregateOfImplInitWithTraversalCtxClosure::<AggregateOfImplU8InRangeImplU8, tuple_16<optional<u8>>>::call::<11>(&raw const init_one, is_12) && (AggregateOfImplInitWithTraversalCtxClosure::<AggregateOfImplU8InRangeImplU8, tuple_16<optional<u8>>>::call::<12>(&raw const init_one, is_13) && (AggregateOfImplInitWithTraversalCtxClosure::<AggregateOfImplU8InRangeImplU8, tuple_16<optional<u8>>>::call::<13>(&raw const init_one, is_14) && (AggregateOfImplInitWithTraversalCtxClosure::<AggregateOfImplU8InRangeImplU8, tuple_16<optional<u8>>>::call::<14>(&raw const init_one, is_15) && AggregateOfImplInitWithTraversalCtxClosure::<AggregateOfImplU8InRangeImplU8, tuple_16<optional<u8>>>::call::<15>(&raw const init_one, is_16)))))))))))))))) {
            <StatusOr<array<u8, 16>>>::construct_from_status(ret, &raw mut status);
            return;
        }
        <StatusOr<array<u8, 16>>>::construct_from_u_3(
            ret,
            array::<u8, 16> {
                __elems: [
                    *optional::<u8>::deref_move(get_mut_u8_optional_0(&raw mut results)),
                    *optional::<u8>::deref_move(get_mut_u8_optional_1(&raw mut results)),
                    *optional::<u8>::deref_move(get_mut_u8_optional_2(&raw mut results)),
                    *optional::<u8>::deref_move(get_mut_u8_optional_3(&raw mut results)),
                    *optional::<u8>::deref_move(get_mut_u8_optional_4(&raw mut results)),
                    *optional::<u8>::deref_move(get_mut_u8_optional_5(&raw mut results)),
                    *optional::<u8>::deref_move(get_mut_u8_optional_6(&raw mut results)),
                    *optional::<u8>::deref_move(get_mut_u8_optional_7(&raw mut results)),
                    *optional::<u8>::deref_move(get_mut_u8_optional_8(&raw mut results)),
                    *optional::<u8>::deref_move(get_mut_u8_optional_9(&raw mut results)),
                    *optional::<u8>::deref_move(get_mut_u8_optional_10(&raw mut results)),
                    *optional::<u8>::deref_move(get_mut_u8_optional_11(&raw mut results)),
                    *optional::<u8>::deref_move(get_mut_u8_optional_12(&raw mut results)),
                    *optional::<u8>::deref_move(get_mut_u8_optional_13(&raw mut results)),
                    *optional::<u8>::deref_move(get_mut_u8_optional_14(&raw mut results)),
                    *optional::<u8>::deref_move(get_mut_u8_optional_15(&raw mut results)),
                ],
            },
        );
    }
}

impl AggregateOfImplInitWithTraversalCtxClosure_2<AggregateOfImplSimd128> {
    #[inline]
    pub unsafe fn call_simd128(
        ret: *mut StatusOr<TupleCopyableAnyCopyableAny>,
        this: *const Self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
    ) {
        rt::scoped!(TupleOptionalOptional<OptionalCopyableAny, OptionalCopyableAny>, results = TupleOptionalOptional::<OptionalCopyableAny, OptionalCopyableAny>::new());
        let mut status = rt::room!(Status);
        ok_status(&raw mut status);
        let _status = rt::guard(&raw mut status);
        let init_one = AggregateOfImplInitWithTraversalCtxClosure::<
            AggregateOfImplSimd128,
            TupleOptionalOptional<OptionalCopyableAny, OptionalCopyableAny>,
        > {
            this_: (*this).this_,
            prng: (*this).prng,
            ctx: (*this).ctx,
            status: &raw mut status,
            results: &raw mut results,
        };
        if !(AggregateOfImplInitWithTraversalCtxClosure::<
            AggregateOfImplSimd128,
            TupleOptionalOptional<OptionalCopyableAny, OptionalCopyableAny>,
        >::call_2::<0, OptionalCopyableAny>(&raw const init_one, is)
            && AggregateOfImplInitWithTraversalCtxClosure::<
                AggregateOfImplSimd128,
                TupleOptionalOptional<OptionalCopyableAny, OptionalCopyableAny>,
            >::call_2::<1, OptionalCopyableAny>(&raw const init_one, is_2))
        {
            <StatusOr<TupleCopyableAnyCopyableAny>>::construct_from_status(ret, &raw mut status);
            return;
        }
        <StatusOr<TupleCopyableAnyCopyableAny>>::construct_from_u(
            ret,
            &mut rt::scoped(TupleCopyableAnyCopyableAny::new(
                OptionalCopyableAny::deref_move(get_mut_optional_0::<CopyableAny, CopyableAny>(&raw mut results)),
                OptionalCopyableAny::deref_move(get_mut_optional_1::<CopyableAny, CopyableAny>(&raw mut results)),
            ))
            .0,
        );
    }
}

impl AggregateOfImplInitWithTraversalCtxClosure_2<AggregateOfImplSimd128DomainSimd128> {
    #[inline]
    pub unsafe fn call(
        ret: *mut StatusOr<tuple<CopyableAny, CopyableAny, CopyableAny>>,
        this: *const Self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
    ) {
        rt::scoped!(tuple<OptionalCopyableAny, OptionalCopyableAny, OptionalCopyableAny>, results = tuple::<OptionalCopyableAny, OptionalCopyableAny, OptionalCopyableAny>::new());
        let mut status = rt::room!(Status);
        ok_status(&raw mut status);
        let _status = rt::guard(&raw mut status);
        let init_one = AggregateOfImplInitWithTraversalCtxClosureSimd128 {
            this_: (*this).this_,
            prng: (*this).prng,
            ctx: (*this).ctx,
            status: &raw mut status,
            results: &raw mut results,
        };
        if !(AggregateOfImplInitWithTraversalCtxClosureSimd128::call_simd128_domain(&raw const init_one, is)
            && (AggregateOfImplInitWithTraversalCtxClosureSimd128::call_simd128_domain_2(&raw const init_one, is_2)
                && AggregateOfImplInitWithTraversalCtxClosureSimd128::call_simd128_domain_3(&raw const init_one, is_3)))
        {
            <StatusOr<tuple<CopyableAny, CopyableAny, CopyableAny>>>::construct_from_status(ret, &raw mut status);
            return;
        }
        <StatusOr<tuple<CopyableAny, CopyableAny, CopyableAny>>>::construct_from_u(
            ret,
            &mut rt::scoped(tuple::<CopyableAny, CopyableAny, CopyableAny>::with_3_u_copyable_any(
                OptionalCopyableAny::deref_move(get_mut_0_2::<
                    OptionalCopyableAny,
                    OptionalCopyableAny,
                    OptionalCopyableAny,
                >(&raw mut results)),
                OptionalCopyableAny::deref_move(get_mut_1_2::<
                    OptionalCopyableAny,
                    OptionalCopyableAny,
                    OptionalCopyableAny,
                >(&raw mut results)),
                OptionalCopyableAny::deref_move(get_mut_2::<
                    OptionalCopyableAny,
                    OptionalCopyableAny,
                    OptionalCopyableAny,
                    2,
                    48,
                >(&raw mut results)),
            ))
            .0,
        );
    }
}

impl AggregateOfImplInitWithTraversalCtxClosure_2<AggregateOfImplSimd128DomainSimd128Domain> {
    #[inline]
    pub unsafe fn call(
        ret: *mut StatusOrCopyableAnyTuple,
        this: *const Self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
        is_4: integral_constant<usize>,
    ) {
        rt::scoped!(tuple_4<OptionalCopyableAny, OptionalCopyableAny, OptionalCopyableAny, OptionalCopyableAny>, results = tuple_4::<OptionalCopyableAny, OptionalCopyableAny, OptionalCopyableAny, OptionalCopyableAny>::new());
        let mut status = rt::room!(Status);
        ok_status(&raw mut status);
        let _status = rt::guard(&raw mut status);
        let init_one = AggregateOfImplInitWithTraversalCtxClosureNo {
            this_: (*this).this_,
            prng: (*this).prng,
            ctx: (*this).ctx,
            status: &raw mut status,
            results: &raw mut results,
        };
        if !(AggregateOfImplInitWithTraversalCtxClosureNo::call_2::<Domain<Simd128>, 0, 0, 0, (), ()>(
            &raw const init_one,
            is,
        ) && (AggregateOfImplInitWithTraversalCtxClosureNo::call_2::<Domain<Simd128>, 1, 0, 0, (), ()>(
            &raw const init_one,
            is_2,
        ) && (AggregateOfImplInitWithTraversalCtxClosureNo::call_2::<Domain<Simd128>, 2, 0, 48, (), ()>(
            &raw const init_one,
            is_3,
        ) && AggregateOfImplInitWithTraversalCtxClosureNo::call_2::<Domain<Simd128>, 3, 0, 72, (), ()>(
            &raw const init_one,
            is_4,
        )))) {
            StatusOrCopyableAnyTuple::construct_from_status(ret, &raw mut status);
            return;
        }
        StatusOrCopyableAnyTuple::construct_from_u(
            ret,
            &mut rt::scoped(tuple_4::<CopyableAny, CopyableAny, CopyableAny, CopyableAny>::with_4_u_move(
                OptionalCopyableAny::deref_move(get_mut_0_tuple_2::<
                    OptionalCopyableAny,
                    OptionalCopyableAny,
                    OptionalCopyableAny,
                    OptionalCopyableAny,
                >(&raw mut results)),
                OptionalCopyableAny::deref_move(get_mut_1_tuple_2::<
                    OptionalCopyableAny,
                    OptionalCopyableAny,
                    OptionalCopyableAny,
                    OptionalCopyableAny,
                >(&raw mut results)),
                OptionalCopyableAny::deref_move(get_mut_tuple_ref::<
                    OptionalCopyableAny,
                    OptionalCopyableAny,
                    OptionalCopyableAny,
                    OptionalCopyableAny,
                    OptionalCopyableAny,
                    2,
                    48,
                >(&raw mut results)),
                OptionalCopyableAny::deref_move(get_mut_tuple_ref::<
                    OptionalCopyableAny,
                    OptionalCopyableAny,
                    OptionalCopyableAny,
                    OptionalCopyableAny,
                    OptionalCopyableAny,
                    3,
                    72,
                >(&raw mut results)),
            ))
            .0,
        );
    }
}

impl AggregateOfImplInitWithTraversalCtxClosure_2<AggregateOfImplStringValue> {
    #[inline]
    pub unsafe fn call_string(
        ret: *mut StatusOr<TupleStringBasicStringCopyableAny>,
        this: *const Self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
    ) {
        rt::scoped!(TupleOptionalOptional<OptionalStringBasicString, OptionalCopyableAny>, results = TupleOptionalOptional::<OptionalStringBasicString, OptionalCopyableAny>::new());
        let mut status = rt::room!(Status);
        ok_status(&raw mut status);
        let _status = rt::guard(&raw mut status);
        let init_one = AggregateOfImplInitWithTraversalCtxClosure::<
            AggregateOfImplStringValue,
            TupleOptionalOptional<OptionalStringBasicString, OptionalCopyableAny>,
        > {
            this_: (*this).this_,
            prng: (*this).prng,
            ctx: (*this).ctx,
            status: &raw mut status,
            results: &raw mut results,
        };
        if !(AggregateOfImplInitWithTraversalCtxClosure::<
            AggregateOfImplStringValue,
            TupleOptionalOptional<OptionalStringBasicString, OptionalCopyableAny>,
        >::call::<
            string,
            StatusOrData<string>,
            SequenceContainerOfImplBaseI8CharTraits,
            InitTraversalContext<SequenceContainerOfImplI8ArbitraryImpl>,
            ArbitraryImplString,
            0,
            OptionalStringBasicString,
            OptionalStringBasicString,
            OptionalCopyableAny,
            (),
        >(&raw const init_one, is)
            && AggregateOfImplInitWithTraversalCtxClosure::<
                AggregateOfImplStringValue,
                TupleOptionalOptional<OptionalStringBasicString, OptionalCopyableAny>,
            >::call_2::<1, OptionalStringBasicString>(&raw const init_one, is_2))
        {
            <StatusOr<TupleStringBasicStringCopyableAny>>::construct_from_status(ret, &raw mut status);
            return;
        }
        <StatusOr<TupleStringBasicStringCopyableAny>>::construct_from_u(
            ret,
            &mut rt::scoped(TupleStringBasicStringCopyableAny::new(
                OptionalStringBasicString::deref_move(get_mut_optional_0::<string, CopyableAny>(&raw mut results)),
                OptionalCopyableAny::deref_move(get_mut_optional_1::<string, CopyableAny>(&raw mut results)),
            ))
            .0,
        );
    }
}

impl AggregateOfImplInitWithTraversalCtxClosure_2<AggregateOfImplU8SequenceContainerOfImplBool> {
    #[inline]
    pub unsafe fn call(
        ret: *mut StatusOr<TupleI32I32U8Allocator>,
        this: *const Self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
        is_4: integral_constant<usize>,
    ) {
        rt::scoped!(TupleI32OptionalBool, results = TupleI32OptionalBool::new());
        let mut status = rt::room!(Status);
        ok_status(&raw mut status);
        let _status = rt::guard(&raw mut status);
        let init_one = AggregateOfImplInitWithTraversalCtxClosure::<
            AggregateOfImplU8SequenceContainerOfImplBool,
            TupleI32OptionalBool,
        > {
            this_: (*this).this_,
            prng: (*this).prng,
            ctx: (*this).ctx,
            status: &raw mut status,
            results: &raw mut results,
        };
        if !(AggregateOfImplInitWithTraversalCtxClosure::<
            AggregateOfImplU8SequenceContainerOfImplBool,
            TupleI32OptionalBool,
        >::call::<
            i32,
            StatusOrData<i32>,
            DomainBaseI32ArbitraryImpl,
            InitTraversalContext<ArbitraryImpl<i32>>,
            ArbitraryImpl<i32>,
            0,
            0,
            optional<i32>,
            0,
            (),
        >(&raw const init_one, is)
            && (AggregateOfImplInitWithTraversalCtxClosure::<
                AggregateOfImplU8SequenceContainerOfImplBool,
                TupleI32OptionalBool,
            >::call::<
                i32,
                StatusOrData<i32>,
                DomainBaseI32ArbitraryImpl,
                InitTraversalContext<ArbitraryImpl<i32>>,
                ArbitraryImpl<i32>,
                1,
                0,
                optional<i32>,
                0,
                (),
            >(&raw const init_one, is_2)
                && (AggregateOfImplInitWithTraversalCtxClosure::<
                    AggregateOfImplU8SequenceContainerOfImplBool,
                    TupleI32OptionalBool,
                >::call::<
                    vector<u8, allocator<u8>>,
                    StatusOrData<vector<u8, allocator<u8>>>,
                    SequenceContainerOfImplBaseU8,
                    InitTraversalContext<SequenceContainerOfImplU8>,
                    SequenceContainerOfImplU8,
                    2,
                    0,
                    OptionalU8Vector,
                    0,
                    StatusOrData_2<u8>,
                >(&raw const init_one, is_3)
                    && AggregateOfImplInitWithTraversalCtxClosure::<
                        AggregateOfImplU8SequenceContainerOfImplBool,
                        TupleI32OptionalBool,
                    >::call::<
                        bool,
                        StatusOrData_2<bool>,
                        DomainBaseBoolArbitraryImpl,
                        InitTraversalContext<ArbitraryImplBool>,
                        ArbitraryImplBool,
                        3,
                        584,
                        optional<bool>,
                        0,
                        (),
                    >(&raw const init_one, is_4))))
        {
            <StatusOr<TupleI32I32U8Allocator>>::construct_from_status(ret, &raw mut status);
            return;
        }
        <StatusOr<TupleI32I32U8Allocator>>::construct_from_u(
            ret,
            &mut rt::scoped(TupleI32I32U8Allocator::with_4_u_i32(
                *optional::<i32>::deref_move(get_mut_0_tuple::<
                    optional<i32>,
                    optional<i32>,
                    OptionalU8Vector,
                    optional<bool>,
                >(&raw mut results)),
                *optional::<i32>::deref_move(get_mut_1_tuple::<
                    optional<i32>,
                    optional<i32>,
                    OptionalU8Vector,
                    optional<bool>,
                >(&raw mut results)),
                OptionalU8Vector::deref_move(get_mut_2_tuple::<
                    optional<i32>,
                    optional<i32>,
                    OptionalU8Vector,
                    optional<bool>,
                >(&raw mut results)),
                optional::<bool>::deref_move(get_mut_3_tuple::<
                    optional<i32>,
                    optional<i32>,
                    OptionalU8Vector,
                    optional<bool>,
                >(&raw mut results)),
            ))
            .0,
        );
    }
}

impl AggregateOfImplInitWithTraversalCtxClosure_2<AggregateOfImplU8SequenceContainerOfImplI32> {
    #[inline]
    pub unsafe fn call(
        ret: *mut StatusOr<TupleI32I32U8>,
        this: *const Self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
    ) {
        rt::scoped!(TupleI32OptionalI32, results = TupleI32OptionalI32::new());
        let mut status = rt::room!(Status);
        ok_status(&raw mut status);
        let _status = rt::guard(&raw mut status);
        let init_one = AggregateOfImplInitWithTraversalCtxClosure::<
            AggregateOfImplU8SequenceContainerOfImplI32,
            TupleI32OptionalI32,
        > {
            this_: (*this).this_,
            prng: (*this).prng,
            ctx: (*this).ctx,
            status: &raw mut status,
            results: &raw mut results,
        };
        if !(AggregateOfImplInitWithTraversalCtxClosure::<
            AggregateOfImplU8SequenceContainerOfImplI32,
            TupleI32OptionalI32,
        >::call::<i32, InitTraversalContext<ArbitraryImpl<i32>>>(&raw const init_one, is)
            && (AggregateOfImplInitWithTraversalCtxClosure::<
                AggregateOfImplU8SequenceContainerOfImplI32,
                TupleI32OptionalI32,
            >::call_2::<i32>(&raw const init_one, is_2)
                && AggregateOfImplInitWithTraversalCtxClosure::<
                    AggregateOfImplU8SequenceContainerOfImplI32,
                    TupleI32OptionalI32,
                >::call_3::<
                    StatusOrData<vector<u8, allocator<u8>>>,
                    SequenceContainerOfImplBaseU8,
                    224,
                    StatusOrData_2<u8>,
                >(&raw const init_one, is_3)))
        {
            <StatusOr<TupleI32I32U8>>::construct_from_status(ret, &raw mut status);
            return;
        }
        <StatusOr<TupleI32I32U8>>::construct_from_u(
            ret,
            &mut rt::scoped(TupleI32I32U8::with_3_u_i32(
                *optional::<i32>::deref_move(get_mut_0::<optional<i32>, optional<i32>, OptionalU8Vector>(
                    &raw mut results,
                )),
                *optional::<i32>::deref_move(get_mut_1::<optional<i32>, optional<i32>, OptionalU8Vector>(
                    &raw mut results,
                )),
                OptionalU8Vector::deref_move(get_mut_2_2::<optional<i32>, optional<i32>, OptionalU8Vector>(
                    &raw mut results,
                )),
            ))
            .0,
        );
    }
}

impl AggregateOfImplInitWithTraversalCtxClosure_2<AggregateOfImplI32InRangeImplSimd128> {
    #[inline]
    pub unsafe fn call(
        ret: *mut StatusOr<TupleCopyableAnyTupleCopyableAny>,
        this: *const Self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
        is_4: integral_constant<usize>,
    ) {
        rt::scoped!(TupleCopyableAnyOptional, results = TupleCopyableAnyOptional::new_copyable_any());
        let mut status = rt::room!(Status);
        ok_status(&raw mut status);
        let _status = rt::guard(&raw mut status);
        let init_one = AggregateOfImplInitWithTraversalCtxClosure::<
            AggregateOfImplI32InRangeImplSimd128,
            TupleCopyableAnyOptional,
        > {
            this_: (*this).this_,
            prng: (*this).prng,
            ctx: (*this).ctx,
            status: &raw mut status,
            results: &raw mut results,
        };
        if !(AggregateOfImplInitWithTraversalCtxClosure::<AggregateOfImplI32InRangeImplSimd128, TupleCopyableAnyOptional>::call_simd128_array(&raw const init_one, is) && (AggregateOfImplInitWithTraversalCtxClosure::<AggregateOfImplI32InRangeImplSimd128, TupleCopyableAnyOptional>::call_2::<Domain<FuzzExtMulPairwiseTree>, 1, 0, 0, (), ()>(&raw const init_one, is_2) && (AggregateOfImplInitWithTraversalCtxClosure::<AggregateOfImplI32InRangeImplSimd128, TupleCopyableAnyOptional>::call::<i32, StatusOrData<i32>, DomainBaseI32InRangeImpl, InitTraversalContext<InRangeImpl<i32>>, InRangeImpl<i32>, 2, 0, optional<i32>, 96, ()>(&raw const init_one, is_3) && AggregateOfImplInitWithTraversalCtxClosure::<AggregateOfImplI32InRangeImplSimd128, TupleCopyableAnyOptional>::call::<bool, StatusOrData_2<bool>, DomainBaseBoolArbitraryImpl, InitTraversalContext<ArbitraryImplBool>, ArbitraryImplBool, 3, 0, optional<bool>, 104, ()>(&raw const init_one, is_4)))) {
            <StatusOr<TupleCopyableAnyTupleCopyableAny>>::construct_from_status(ret, &raw mut status);
            return;
        }
        <StatusOr<TupleCopyableAnyTupleCopyableAny>>::construct_from_u(
            ret,
            &mut rt::scoped(TupleCopyableAnyTupleCopyableAny::with_4_u_copyable_any(
                OptionalCopyableAnyTupleCopyableAnyCopyableAny::deref_move_2(get_mut_0_tuple_2::<
                    OptionalCopyableAnyTupleCopyableAnyCopyableAny,
                    OptionalCopyableAny,
                    optional<i32>,
                    optional<bool>,
                >(&raw mut results)),
                OptionalCopyableAny::deref_move(get_mut_1_tuple_2::<
                    OptionalCopyableAnyTupleCopyableAnyCopyableAny,
                    OptionalCopyableAny,
                    optional<i32>,
                    optional<bool>,
                >(&raw mut results)),
                optional::<i32>::deref_move(get_mut_tuple_ref::<
                    OptionalCopyableAnyTupleCopyableAnyCopyableAny,
                    OptionalCopyableAny,
                    optional<i32>,
                    optional<bool>,
                    optional<i32>,
                    2,
                    96,
                >(&raw mut results)),
                optional::<bool>::deref_move(get_mut_tuple_ref::<
                    OptionalCopyableAnyTupleCopyableAnyCopyableAny,
                    OptionalCopyableAny,
                    optional<i32>,
                    optional<bool>,
                    optional<bool>,
                    3,
                    104,
                >(&raw mut results)),
            ))
            .0,
        );
    }
}

impl AggregateOfImplInitWithTraversalCtxClosure_2<AggregateOfImplModuleGraphSpec> {
    #[inline]
    pub unsafe fn call(ret: *mut StatusOr<TupleU8Tuple>, this: *const Self, is: integral_constant<usize>) {
        rt::scoped!(TupleOptional<OptionalU8TupleList>, results = TupleOptional::<OptionalU8TupleList>::new_2());
        let mut status = rt::room!(Status);
        ok_status(&raw mut status);
        let _status = rt::guard(&raw mut status);
        let init_one = AggregateOfImplInitWithTraversalCtxClosure::<
            AggregateOfImplModuleGraphSpec,
            TupleOptional<OptionalU8TupleList>,
        > {
            this_: (*this).this_,
            prng: (*this).prng,
            ctx: (*this).ctx,
            status: &raw mut status,
            results: &raw mut results,
        };
        if !AggregateOfImplInitWithTraversalCtxClosure::<
            AggregateOfImplModuleGraphSpec,
            TupleOptional<OptionalU8TupleList>,
        >::call_module_graph_spec(&raw const init_one, is)
        {
            <StatusOr<TupleU8Tuple>>::construct_from_status(ret, &raw mut status);
            return;
        }
        {
            rt::temp!(t, TupleU8Tuple);
            TupleU8Tuple::construct(
                t.p(),
                OptionalU8TupleList::deref_move_2(get_mut_tuple_optional::<
                    TupleU8ListTupleU8,
                    __optional_move_base<TupleU8ListTupleU8, __optional_destruct_base<TupleU8ListTupleU8>>,
                >(&raw mut results)),
            );
            <StatusOr<TupleU8Tuple>>::construct_from_u_2::<*mut TupleU8Tuple, TupleU8Tuple>(ret, t.live());
        }
    }
}

impl AggregateOfImplInitWithTraversalCtxClosure_2<AggregateOfImplI32InRangeImplWasmOpcode> {
    #[inline]
    pub unsafe fn call(
        ret: *mut StatusOr<TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny>,
        this: *const Self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
        is_4: integral_constant<usize>,
    ) {
        rt::scoped!(
            TupleElementOfImplCorpusTypeOptionalOptionalBool,
            results = TupleElementOfImplCorpusTypeOptionalOptionalBool::new()
        );
        let mut status = rt::room!(Status);
        ok_status(&raw mut status);
        let _status = rt::guard(&raw mut status);
        let init_one = AggregateOfImplInitWithTraversalCtxClosure::<
            AggregateOfImplI32InRangeImplWasmOpcode,
            TupleElementOfImplCorpusTypeOptionalOptionalBool,
        > {
            this_: (*this).this_,
            prng: (*this).prng,
            ctx: (*this).ctx,
            status: &raw mut status,
            results: &raw mut results,
        };
        if !(AggregateOfImplInitWithTraversalCtxClosure::<
            AggregateOfImplI32InRangeImplWasmOpcode,
            TupleElementOfImplCorpusTypeOptionalOptionalBool,
        >::call::<
            ElementOfImplCorpusType,
            StatusOrData<usize>,
            DomainBase<ElementOfImplWasmOpcode, WasmOpcode, ElementOfImplCorpusType>,
            InitTraversalContextWasmOpcode,
            ElementOfImplWasmOpcode,
            0,
            0,
            optional<usize>,
            0,
            (),
        >(&raw const init_one, is)
            && (AggregateOfImplInitWithTraversalCtxClosure::<
                AggregateOfImplI32InRangeImplWasmOpcode,
                TupleElementOfImplCorpusTypeOptionalOptionalBool,
            >::call_wasm_opcode(&raw const init_one, is_2)
                && (AggregateOfImplInitWithTraversalCtxClosure::<
                    AggregateOfImplI32InRangeImplWasmOpcode,
                    TupleElementOfImplCorpusTypeOptionalOptionalBool,
                >::call::<
                    i32,
                    StatusOrData<i32>,
                    DomainBaseI32InRangeImpl,
                    InitTraversalContext<InRangeImpl<i32>>,
                    InRangeImpl<i32>,
                    2,
                    0,
                    optional<i32>,
                    0,
                    (),
                >(&raw const init_one, is_3)
                    && AggregateOfImplInitWithTraversalCtxClosure::<
                        AggregateOfImplI32InRangeImplWasmOpcode,
                        TupleElementOfImplCorpusTypeOptionalOptionalBool,
                    >::call::<
                        bool,
                        StatusOrData_2<bool>,
                        DomainBaseBoolArbitraryImpl,
                        InitTraversalContext<ArbitraryImplBool>,
                        ArbitraryImplBool,
                        3,
                        296,
                        optional<bool>,
                        0,
                        (),
                    >(&raw const init_one, is_4))))
        {
            <StatusOr<TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny>>::construct_from_status(
                ret,
                &raw mut status,
            );
            return;
        }
        <StatusOr<TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny>>::construct_from_u(
            ret,
            &mut rt::scoped(TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny::with_4_u_copyable_any_tuple(
                *optional::<usize>::deref_move(get_mut_0_tuple_2::<
                    optional<usize>,
                    OptionalCopyableAnyTupleCopyableAnyCopyableAny_2,
                    optional<i32>,
                    optional<bool>,
                >(&raw mut results)),
                OptionalCopyableAnyTupleCopyableAnyCopyableAny_2::deref_move(get_mut_1_tuple_2::<
                    optional<usize>,
                    OptionalCopyableAnyTupleCopyableAnyCopyableAny_2,
                    optional<i32>,
                    optional<bool>,
                >(&raw mut results)),
                optional::<i32>::deref_move(get_mut_tuple_ref::<
                    optional<usize>,
                    OptionalCopyableAnyTupleCopyableAnyCopyableAny_2,
                    optional<i32>,
                    optional<bool>,
                    optional<i32>,
                    2,
                    72,
                >(&raw mut results)),
                optional::<bool>::deref_move(get_mut_tuple_ref::<
                    optional<usize>,
                    OptionalCopyableAnyTupleCopyableAnyCopyableAny_2,
                    optional<i32>,
                    optional<bool>,
                    optional<bool>,
                    3,
                    80,
                >(&raw mut results)),
            ))
            .0,
        );
    }
}

impl AggregateOfImplInitWithTraversalCtxClosure_2<AggregateOfImplFloat32> {
    #[inline]
    pub unsafe fn call(
        ret: *mut StatusOr<tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny>>,
        this: *const Self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
    ) {
        rt::scoped!(
            tuple<optional<usize>, OptionalCopyableAny, OptionalCopyableAny>,
            results = tuple::<optional<usize>, OptionalCopyableAny, OptionalCopyableAny>::new()
        );
        let mut status = rt::room!(Status);
        ok_status(&raw mut status);
        let _status = rt::guard(&raw mut status);
        let init_one = AggregateOfImplInitWithTraversalCtxClosureWasmOpcode {
            this_: (*this).this_,
            prng: (*this).prng,
            ctx: (*this).ctx,
            status: &raw mut status,
            results: &raw mut results,
        };
        if !(AggregateOfImplInitWithTraversalCtxClosureWasmOpcode::call::<WasmOpcode, InitTraversalContextWasmOpcode>(
            &raw const init_one,
            is,
        ) && (AggregateOfImplInitWithTraversalCtxClosureWasmOpcode::call_float32(&raw const init_one, is_2)
            && AggregateOfImplInitWithTraversalCtxClosureWasmOpcode::call_float32_2(&raw const init_one, is_3)))
        {
            <StatusOr<tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny>>>::construct_from_status(
                ret,
                &raw mut status,
            );
            return;
        }
        <StatusOr<tuple<ElementOfImplCorpusType, CopyableAny, CopyableAny>>>::construct_from_u(
            ret,
            &mut rt::scoped(tuple::<ElementOfImplCorpusType, CopyableAny, CopyableAny>::with_3_u_copyable_any(
                *optional::<usize>::deref_move(get_mut_0::<optional<usize>, OptionalCopyableAny, OptionalCopyableAny>(
                    &raw mut results,
                )),
                OptionalCopyableAny::deref_move(
                    get_mut_1::<optional<usize>, OptionalCopyableAny, OptionalCopyableAny>(&raw mut results),
                ),
                OptionalCopyableAny::deref_move(
                    get_mut_2_2::<optional<usize>, OptionalCopyableAny, OptionalCopyableAny>(&raw mut results),
                ),
            ))
            .0,
        );
    }
}

impl AggregateOfImplInitWithTraversalCtxClosure_2<AggregateOfImplWasmOpcode> {
    #[inline]
    pub unsafe fn call_wasm_opcode(
        ret: *mut StatusOr<TupleElementOfImplCorpusTypeCopyableAny>,
        this: *const Self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
    ) {
        rt::scoped!(
            TupleElementOfImplCorpusTypeOptionalOptionalCopyableAny,
            results = TupleElementOfImplCorpusTypeOptionalOptionalCopyableAny::new()
        );
        let mut status = rt::room!(Status);
        ok_status(&raw mut status);
        let _status = rt::guard(&raw mut status);
        let init_one = AggregateOfImplInitWithTraversalCtxClosure::<
            AggregateOfImplWasmOpcode,
            TupleElementOfImplCorpusTypeOptionalOptionalCopyableAny,
        > {
            this_: (*this).this_,
            prng: (*this).prng,
            ctx: (*this).ctx,
            status: &raw mut status,
            results: &raw mut results,
        };
        if !(AggregateOfImplInitWithTraversalCtxClosure::<
            AggregateOfImplWasmOpcode,
            TupleElementOfImplCorpusTypeOptionalOptionalCopyableAny,
        >::call::<
            ElementOfImplCorpusType,
            StatusOrData<usize>,
            DomainBase<ElementOfImplWasmOpcode, WasmOpcode, ElementOfImplCorpusType>,
            InitTraversalContextWasmOpcode,
            ElementOfImplWasmOpcode,
            0,
            optional<usize>,
            optional<usize>,
            OptionalCopyableAny,
            (),
        >(&raw const init_one, is)
            && AggregateOfImplInitWithTraversalCtxClosure::<
                AggregateOfImplWasmOpcode,
                TupleElementOfImplCorpusTypeOptionalOptionalCopyableAny,
            >::call_2::<1, optional<usize>>(&raw const init_one, is_2))
        {
            <StatusOr<TupleElementOfImplCorpusTypeCopyableAny>>::construct_from_status(ret, &raw mut status);
            return;
        }
        <StatusOr<TupleElementOfImplCorpusTypeCopyableAny>>::construct_from_u(
            ret,
            &mut rt::scoped(TupleElementOfImplCorpusTypeCopyableAny::new(
                *optional::<usize>::deref_move(get_mut_copyable_any_optional_0(&raw mut results)),
                OptionalCopyableAny::deref_move(get_mut_copyable_any_optional_1(&raw mut results)),
            ))
            .0,
        );
    }
}

impl AggregateOfImplInitWithTraversalCtxClosure_2<AggregateOfImplSimd128DomainFuzzBinopOp> {
    #[inline]
    pub unsafe fn call(
        ret: *mut StatusOrElementOfImplCorpusTypeTupleCopyableAny,
        this: *const Self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
        is_4: integral_constant<usize>,
    ) {
        rt::scoped!(
            TupleElementOfImplCorpusTypeOptionalOptionalCopyableAnyOptional,
            results = TupleElementOfImplCorpusTypeOptionalOptionalCopyableAnyOptional::new()
        );
        let mut status = rt::room!(Status);
        ok_status(&raw mut status);
        let _status = rt::guard(&raw mut status);
        let init_one = AggregateOfImplInitWithTraversalCtxClosure::<
            AggregateOfImplSimd128DomainFuzzBinopOp,
            TupleElementOfImplCorpusTypeOptionalOptionalCopyableAnyOptional,
        > {
            this_: (*this).this_,
            prng: (*this).prng,
            ctx: (*this).ctx,
            status: &raw mut status,
            results: &raw mut results,
        };
        if !(AggregateOfImplInitWithTraversalCtxClosure::<
            AggregateOfImplSimd128DomainFuzzBinopOp,
            TupleElementOfImplCorpusTypeOptionalOptionalCopyableAnyOptional,
        >::call::<
            ElementOfImplCorpusType,
            StatusOrData<usize>,
            DomainBase<ElementOfImplWasmOpcode, WasmOpcode, ElementOfImplCorpusType>,
            InitTraversalContextWasmOpcode,
            ElementOfImplWasmOpcode,
            0,
            0,
            optional<usize>,
            0,
            (),
        >(&raw const init_one, is)
            && (AggregateOfImplInitWithTraversalCtxClosure::<
                AggregateOfImplSimd128DomainFuzzBinopOp,
                TupleElementOfImplCorpusTypeOptionalOptionalCopyableAnyOptional,
            >::call::<
                ElementOfImplCorpusType,
                StatusOrData<usize>,
                DomainBase<ElementOfImplWasmOpcode, WasmOpcode, ElementOfImplCorpusType>,
                InitTraversalContextWasmOpcode,
                ElementOfImplWasmOpcode,
                1,
                0,
                optional<usize>,
                0,
                (),
            >(&raw const init_one, is_2)
                && (AggregateOfImplInitWithTraversalCtxClosure::<
                    AggregateOfImplSimd128DomainFuzzBinopOp,
                    TupleElementOfImplCorpusTypeOptionalOptionalCopyableAnyOptional,
                >::call_2::<Domain<Simd128>, 2, 0, 32, (), ()>(&raw const init_one, is_3)
                    && AggregateOfImplInitWithTraversalCtxClosure::<
                        AggregateOfImplSimd128DomainFuzzBinopOp,
                        TupleElementOfImplCorpusTypeOptionalOptionalCopyableAnyOptional,
                    >::call_2::<
                        FilterImpl<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>,
                        3,
                        168,
                        56,
                        unsafe fn(
                            *mut vector<FuzzBinopOp, allocator<FuzzBinopOp>>,
                            *mut TypedDomainConcept<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>,
                            BitGenRef,
                        ),
                        unsafe fn(
                            *mut vector<FuzzBinopOp, allocator<FuzzBinopOp>>,
                            *const TypedDomainConcept<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>,
                            *const CopyableAny,
                        ),
                    >(&raw const init_one, is_4))))
        {
            StatusOrElementOfImplCorpusTypeTupleCopyableAny::construct_from_status(ret, &raw mut status);
            return;
        }
        StatusOrElementOfImplCorpusTypeTupleCopyableAny::construct_from_u(ret, &mut rt::scoped(tuple_4::<ElementOfImplCorpusType, ElementOfImplCorpusType, CopyableAny, CopyableAny>::with_4_u_element_of_impl_corpus_type(*optional::<usize>::deref_move(get_mut_0_tuple_2::<optional<usize>, optional<usize>, OptionalCopyableAny, OptionalCopyableAny>(&raw mut results)), *optional::<usize>::deref_move(get_mut_1_tuple_2::<optional<usize>, optional<usize>, OptionalCopyableAny, OptionalCopyableAny>(&raw mut results)), OptionalCopyableAny::deref_move(get_mut_tuple_ref::<optional<usize>, optional<usize>, OptionalCopyableAny, OptionalCopyableAny, OptionalCopyableAny, 2, 32>(&raw mut results)), OptionalCopyableAny::deref_move(get_mut_tuple_ref::<optional<usize>, optional<usize>, OptionalCopyableAny, OptionalCopyableAny, OptionalCopyableAny, 3, 56>(&raw mut results)))).0);
    }
}

impl AggregateOfImplInitWithTraversalCtxClosure_2<AggregateOfImplWasmOpcodeElementOfImplSimd128> {
    #[inline]
    pub unsafe fn call(
        ret: *mut StatusOr<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2>,
        this: *const Self,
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
        let mut status = rt::room!(Status);
        ok_status(&raw mut status);
        let _status = rt::guard(&raw mut status);
        let init_one = AggregateOfImplInitWithTraversalCtxClosure::<
            AggregateOfImplWasmOpcodeElementOfImplSimd128,
            TupleElementOfImplCorpusTypeOptionalOptionalCopyableAnyTuple,
        > {
            this_: (*this).this_,
            prng: (*this).prng,
            ctx: (*this).ctx,
            status: &raw mut status,
            results,
        };
        if !(AggregateOfImplInitWithTraversalCtxClosure::<
            AggregateOfImplWasmOpcodeElementOfImplSimd128,
            TupleElementOfImplCorpusTypeOptionalOptionalCopyableAnyTuple,
        >::call_2::<
            ElementOfImplCorpusType,
            StatusOrData<usize>,
            ElementOfImplWasmOpcode,
            WasmOpcode,
            vector<usize, allocator<usize>>,
            vector<u32, allocator<u32>>,
            InitTraversalContextWasmOpcode,
            0,
            0,
            0,
        >(&raw const init_one, is)
            && (AggregateOfImplInitWithTraversalCtxClosure::<
                AggregateOfImplWasmOpcodeElementOfImplSimd128,
                TupleElementOfImplCorpusTypeOptionalOptionalCopyableAnyTuple,
            >::call_2::<
                ElementOfImplCorpusType,
                StatusOrData<usize>,
                ElementOfImplWasmOpcode,
                WasmOpcode,
                vector<usize, allocator<usize>>,
                vector<u32, allocator<u32>>,
                InitTraversalContextWasmOpcode,
                1,
                0,
                0,
            >(&raw const init_one, is_2)
                && (AggregateOfImplInitWithTraversalCtxClosure::<
                    AggregateOfImplWasmOpcodeElementOfImplSimd128,
                    TupleElementOfImplCorpusTypeOptionalOptionalCopyableAnyTuple,
                >::call_2::<
                    ElementOfImplCorpusType,
                    StatusOrData<usize>,
                    ElementOfImplWasmOpcode,
                    WasmOpcode,
                    vector<usize, allocator<usize>>,
                    vector<u32, allocator<u32>>,
                    InitTraversalContextWasmOpcode,
                    2,
                    160,
                    32,
                >(&raw const init_one, is_3)
                    && (AggregateOfImplInitWithTraversalCtxClosure::<
                        AggregateOfImplWasmOpcodeElementOfImplSimd128,
                        TupleElementOfImplCorpusTypeOptionalOptionalCopyableAnyTuple,
                    >::call_usize_integral_constant(&raw const init_one, is_4)
                        && (AggregateOfImplInitWithTraversalCtxClosure::<
                            AggregateOfImplWasmOpcodeElementOfImplSimd128,
                            TupleElementOfImplCorpusTypeOptionalOptionalCopyableAnyTuple,
                        >::call::<4, 328, 120>(&raw const init_one, is_5)
                            && (AggregateOfImplInitWithTraversalCtxClosure::<
                                AggregateOfImplWasmOpcodeElementOfImplSimd128,
                                TupleElementOfImplCorpusTypeOptionalOptionalCopyableAnyTuple,
                            >::call::<5, 2560, 137>(&raw const init_one, is_6)
                                && (AggregateOfImplInitWithTraversalCtxClosure::<
                                    AggregateOfImplWasmOpcodeElementOfImplSimd128,
                                    TupleElementOfImplCorpusTypeOptionalOptionalCopyableAnyTuple,
                                >::call::<6, 4792, 154>(
                                    &raw const init_one, is_7
                                ) && (AggregateOfImplInitWithTraversalCtxClosure::<
                                    AggregateOfImplWasmOpcodeElementOfImplSimd128,
                                    TupleElementOfImplCorpusTypeOptionalOptionalCopyableAnyTuple,
                                >::call::<7, 7024, 171>(
                                    &raw const init_one, is_8
                                ) && (AggregateOfImplInitWithTraversalCtxClosure::<
                                    AggregateOfImplWasmOpcodeElementOfImplSimd128,
                                    TupleElementOfImplCorpusTypeOptionalOptionalCopyableAnyTuple,
                                >::call::<8, 9256, 188>(
                                    &raw const init_one, is_9
                                ) && (AggregateOfImplInitWithTraversalCtxClosure::<
                                    AggregateOfImplWasmOpcodeElementOfImplSimd128,
                                    TupleElementOfImplCorpusTypeOptionalOptionalCopyableAnyTuple,
                                >::call::<9, 11488, 205>(
                                    &raw const init_one, is_10
                                ) && (AggregateOfImplInitWithTraversalCtxClosure::<
                                    AggregateOfImplWasmOpcodeElementOfImplSimd128,
                                    TupleElementOfImplCorpusTypeOptionalOptionalCopyableAnyTuple,
                                >::call_2::<
                                    i32,
                                    StatusOrData<i32>,
                                    InRangeImpl<i32>,
                                    i32,
                                    vector<i32, allocator<i32>>,
                                    vector<i32, allocator<i32>>,
                                    InitTraversalContext<InRangeImpl<i32>>,
                                    10,
                                    13720,
                                    224,
                                >(
                                    &raw const init_one, is_11
                                ) && AggregateOfImplInitWithTraversalCtxClosure::<
                                    AggregateOfImplWasmOpcodeElementOfImplSimd128,
                                    TupleElementOfImplCorpusTypeOptionalOptionalCopyableAnyTuple,
                                >::call_2::<
                                    bool,
                                    StatusOrData_2<bool>,
                                    ArbitraryImplBool,
                                    bool,
                                    VectorBool,
                                    VectorBool,
                                    InitTraversalContext<ArbitraryImplBool>,
                                    11,
                                    13856,
                                    232,
                                >(
                                    &raw const init_one, is_12
                                ))))))))))))
        {
            <StatusOr<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2>>::construct_from_status(
                ret,
                &raw mut status,
            );
            return;
        }
        {
            rt::temp!(t, TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2);
            TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2::construct_with_12_u::<
                ElementOfImplCorpusType,
                *mut array<u8, 16>,
                *mut i32,
                *mut bool,
            >(
                t.p(),
                *optional::<usize>::deref_move(get_mut_0_7::<
                    optional<usize>,
                    OptionalCopyableAnyTupleCopyableAnyCopyableAny,
                    optional<array<u8, 16>>,
                    optional<i32>,
                    optional<bool>,
                >(results)),
                *optional::<usize>::deref_move(get_mut_1_7::<
                    optional<usize>,
                    OptionalCopyableAnyTupleCopyableAnyCopyableAny,
                    optional<array<u8, 16>>,
                    optional<i32>,
                    optional<bool>,
                >(results)),
                *optional::<usize>::deref_move(get_mut::<
                    optional<usize>,
                    OptionalCopyableAnyTupleCopyableAnyCopyableAny,
                    optional<array<u8, 16>>,
                    optional<i32>,
                    optional<bool>,
                    optional<usize>,
                    2,
                    32,
                >(results)),
                OptionalCopyableAnyTupleCopyableAnyCopyableAny::deref_move_2(get_mut::<
                    optional<usize>,
                    OptionalCopyableAnyTupleCopyableAnyCopyableAny,
                    optional<array<u8, 16>>,
                    optional<i32>,
                    optional<bool>,
                    OptionalCopyableAnyTupleCopyableAnyCopyableAny,
                    3,
                    48,
                >(results)),
                optional::<array<u8, 16>>::deref_move_2(get_mut::<
                    optional<usize>,
                    OptionalCopyableAnyTupleCopyableAnyCopyableAny,
                    optional<array<u8, 16>>,
                    optional<i32>,
                    optional<bool>,
                    optional<array<u8, 16>>,
                    4,
                    120,
                >(results)),
                optional::<array<u8, 16>>::deref_move_2(get_mut::<
                    optional<usize>,
                    OptionalCopyableAnyTupleCopyableAnyCopyableAny,
                    optional<array<u8, 16>>,
                    optional<i32>,
                    optional<bool>,
                    optional<array<u8, 16>>,
                    5,
                    137,
                >(results)),
                optional::<array<u8, 16>>::deref_move_2(get_mut::<
                    optional<usize>,
                    OptionalCopyableAnyTupleCopyableAnyCopyableAny,
                    optional<array<u8, 16>>,
                    optional<i32>,
                    optional<bool>,
                    optional<array<u8, 16>>,
                    6,
                    154,
                >(results)),
                optional::<array<u8, 16>>::deref_move_2(get_mut::<
                    optional<usize>,
                    OptionalCopyableAnyTupleCopyableAnyCopyableAny,
                    optional<array<u8, 16>>,
                    optional<i32>,
                    optional<bool>,
                    optional<array<u8, 16>>,
                    7,
                    171,
                >(results)),
                optional::<array<u8, 16>>::deref_move_2(get_mut::<
                    optional<usize>,
                    OptionalCopyableAnyTupleCopyableAnyCopyableAny,
                    optional<array<u8, 16>>,
                    optional<i32>,
                    optional<bool>,
                    optional<array<u8, 16>>,
                    8,
                    188,
                >(results)),
                optional::<array<u8, 16>>::deref_move_2(get_mut::<
                    optional<usize>,
                    OptionalCopyableAnyTupleCopyableAnyCopyableAny,
                    optional<array<u8, 16>>,
                    optional<i32>,
                    optional<bool>,
                    optional<array<u8, 16>>,
                    9,
                    205,
                >(results)),
                optional::<i32>::deref_move(get_mut::<
                    optional<usize>,
                    OptionalCopyableAnyTupleCopyableAnyCopyableAny,
                    optional<array<u8, 16>>,
                    optional<i32>,
                    optional<bool>,
                    optional<i32>,
                    10,
                    224,
                >(results)),
                optional::<bool>::deref_move(get_mut::<
                    optional<usize>,
                    OptionalCopyableAnyTupleCopyableAnyCopyableAny,
                    optional<array<u8, 16>>,
                    optional<i32>,
                    optional<bool>,
                    optional<bool>,
                    11,
                    232,
                >(results)),
            );
            <StatusOr<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2>>::construct_from_u_2::<
                *mut TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2,
                TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2,
            >(ret, t.live());
        }
    }
}

impl AggregateOfImplInitWithTraversalCtxClosure_2<AggregateOfImplWasmOpcodeElementOfImplWasmOpcode> {
    #[inline]
    pub unsafe fn call(
        ret: *mut StatusOr<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny>,
        this: *const Self,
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
        let mut status = rt::room!(Status);
        ok_status(&raw mut status);
        let _status = rt::guard(&raw mut status);
        let init_one = AggregateOfImplInitWithTraversalCtxClosure::<
            AggregateOfImplWasmOpcodeElementOfImplWasmOpcode,
            TupleElementOfImplCorpusTypeOptionalOptionalElementOfImplCorpusTypeOptional,
        > {
            this_: (*this).this_,
            prng: (*this).prng,
            ctx: (*this).ctx,
            status: &raw mut status,
            results,
        };
        if !(AggregateOfImplInitWithTraversalCtxClosure::<
            AggregateOfImplWasmOpcodeElementOfImplWasmOpcode,
            TupleElementOfImplCorpusTypeOptionalOptionalElementOfImplCorpusTypeOptional,
        >::call::<
            ElementOfImplCorpusType,
            StatusOrData<usize>,
            ElementOfImplWasmOpcode,
            WasmOpcode,
            vector<usize, allocator<usize>>,
            vector<u32, allocator<u32>>,
            InitTraversalContextWasmOpcode,
            0,
            0,
            0,
        >(&raw const init_one, is)
            && (AggregateOfImplInitWithTraversalCtxClosure::<
                AggregateOfImplWasmOpcodeElementOfImplWasmOpcode,
                TupleElementOfImplCorpusTypeOptionalOptionalElementOfImplCorpusTypeOptional,
            >::call::<
                ElementOfImplCorpusType,
                StatusOrData<usize>,
                ElementOfImplWasmOpcode,
                WasmOpcode,
                vector<usize, allocator<usize>>,
                vector<u32, allocator<u32>>,
                InitTraversalContextWasmOpcode,
                1,
                0,
                0,
            >(&raw const init_one, is_2)
                && (AggregateOfImplInitWithTraversalCtxClosure::<
                    AggregateOfImplWasmOpcodeElementOfImplWasmOpcode,
                    TupleElementOfImplCorpusTypeOptionalOptionalElementOfImplCorpusTypeOptional,
                >::call::<
                    ElementOfImplCorpusType,
                    StatusOrData<usize>,
                    ElementOfImplWasmOpcode,
                    WasmOpcode,
                    vector<usize, allocator<usize>>,
                    vector<u32, allocator<u32>>,
                    InitTraversalContextWasmOpcode,
                    2,
                    160,
                    32,
                >(&raw const init_one, is_3)
                    && (AggregateOfImplInitWithTraversalCtxClosure::<
                        AggregateOfImplWasmOpcodeElementOfImplWasmOpcode,
                        TupleElementOfImplCorpusTypeOptionalOptionalElementOfImplCorpusTypeOptional,
                    >::call::<
                        ElementOfImplCorpusType,
                        StatusOrData<usize>,
                        ElementOfImplWasmOpcode,
                        WasmOpcode,
                        vector<usize, allocator<usize>>,
                        vector<u32, allocator<u32>>,
                        InitTraversalContextWasmOpcode,
                        3,
                        240,
                        48,
                    >(&raw const init_one, is_4)
                        && (AggregateOfImplInitWithTraversalCtxClosure::<
                            AggregateOfImplWasmOpcodeElementOfImplWasmOpcode,
                            TupleElementOfImplCorpusTypeOptionalOptionalElementOfImplCorpusTypeOptional,
                        >::call_usize_integral_constant(&raw const init_one, is_5)
                            && (AggregateOfImplInitWithTraversalCtxClosure::<
                                AggregateOfImplWasmOpcodeElementOfImplWasmOpcode,
                                TupleElementOfImplCorpusTypeOptionalOptionalElementOfImplCorpusTypeOptional,
                            >::call::<
                                variant_2<__traits_2<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>,
                                StatusOrDataElementOfImplCorpusTypeVariantI32,
                                OneOfImplI32,
                                i32,
                                VectorElementOfImplCorpusTypeVariantI32,
                                vector<i32, allocator<i32>>,
                                InitTraversalContext<OneOfImplI32>,
                                5,
                                392,
                                104,
                            >(&raw const init_one, is_6)
                                && (AggregateOfImplInitWithTraversalCtxClosure::<
                                    AggregateOfImplWasmOpcodeElementOfImplWasmOpcode,
                                    TupleElementOfImplCorpusTypeOptionalOptionalElementOfImplCorpusTypeOptional,
                                >::call::<
                                    u8,
                                    StatusOrData_2<u8>,
                                    InRangeImpl<u8>,
                                    u8,
                                    vector<u8, allocator<u8>>,
                                    vector<u8, allocator<u8>>,
                                    InitTraversalContext<InRangeImpl<u8>>,
                                    6,
                                    640,
                                    128,
                                >(&raw const init_one, is_7)
                                    && (AggregateOfImplInitWithTraversalCtxClosure::<
                                        AggregateOfImplWasmOpcodeElementOfImplWasmOpcode,
                                        TupleElementOfImplCorpusTypeOptionalOptionalElementOfImplCorpusTypeOptional,
                                    >::call::<
                                        i32,
                                        StatusOrData<i32>,
                                        InRangeImpl<i32>,
                                        i32,
                                        vector<i32, allocator<i32>>,
                                        vector<i32, allocator<i32>>,
                                        InitTraversalContext<InRangeImpl<i32>>,
                                        7,
                                        776,
                                        132,
                                    >(&raw const init_one, is_8)
                                        && AggregateOfImplInitWithTraversalCtxClosure::<
                                            AggregateOfImplWasmOpcodeElementOfImplWasmOpcode,
                                            TupleElementOfImplCorpusTypeOptionalOptionalElementOfImplCorpusTypeOptional,
                                        >::call::<
                                            bool,
                                            StatusOrData_2<bool>,
                                            ArbitraryImplBool,
                                            bool,
                                            VectorBool,
                                            VectorBool,
                                            InitTraversalContext<ArbitraryImplBool>,
                                            8,
                                            912,
                                            140,
                                        >(&raw const init_one, is_9)))))))))
        {
            <StatusOr<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny>>::construct_from_status(
                ret,
                &raw mut status,
            );
            return;
        }
        <StatusOr<TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny>>::construct_from_u(
            ret,
            &mut rt::scoped(TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny::new(
                *optional::<usize>::deref_move(get_mut_0_12::<
                    optional<usize>,
                    OptionalCopyableAnyTupleCopyableAny,
                    OptionalElementOfImplCorpusTypeVariantI32,
                    optional<u8>,
                    optional<i32>,
                    optional<bool>,
                >(results)),
                *optional::<usize>::deref_move(get_mut_1_12::<
                    optional<usize>,
                    OptionalCopyableAnyTupleCopyableAny,
                    OptionalElementOfImplCorpusTypeVariantI32,
                    optional<u8>,
                    optional<i32>,
                    optional<bool>,
                >(results)),
                *optional::<usize>::deref_move(get_mut_4::<
                    optional<usize>,
                    OptionalCopyableAnyTupleCopyableAny,
                    OptionalElementOfImplCorpusTypeVariantI32,
                    optional<u8>,
                    optional<i32>,
                    optional<bool>,
                    optional<usize>,
                    2,
                    32,
                >(results)),
                *optional::<usize>::deref_move(get_mut_4::<
                    optional<usize>,
                    OptionalCopyableAnyTupleCopyableAny,
                    OptionalElementOfImplCorpusTypeVariantI32,
                    optional<u8>,
                    optional<i32>,
                    optional<bool>,
                    optional<usize>,
                    3,
                    48,
                >(results)),
                OptionalCopyableAnyTupleCopyableAny::deref_move(get_mut_4::<
                    optional<usize>,
                    OptionalCopyableAnyTupleCopyableAny,
                    OptionalElementOfImplCorpusTypeVariantI32,
                    optional<u8>,
                    optional<i32>,
                    optional<bool>,
                    OptionalCopyableAnyTupleCopyableAny,
                    4,
                    64,
                >(results)),
                OptionalElementOfImplCorpusTypeVariantI32::deref_move_2(get_mut_4::<
                    optional<usize>,
                    OptionalCopyableAnyTupleCopyableAny,
                    OptionalElementOfImplCorpusTypeVariantI32,
                    optional<u8>,
                    optional<i32>,
                    optional<bool>,
                    OptionalElementOfImplCorpusTypeVariantI32,
                    5,
                    104,
                >(results)),
                optional::<u8>::deref_move(get_mut_4::<
                    optional<usize>,
                    OptionalCopyableAnyTupleCopyableAny,
                    OptionalElementOfImplCorpusTypeVariantI32,
                    optional<u8>,
                    optional<i32>,
                    optional<bool>,
                    optional<u8>,
                    6,
                    128,
                >(results)),
                optional::<i32>::deref_move(get_mut_4::<
                    optional<usize>,
                    OptionalCopyableAnyTupleCopyableAny,
                    OptionalElementOfImplCorpusTypeVariantI32,
                    optional<u8>,
                    optional<i32>,
                    optional<bool>,
                    optional<i32>,
                    7,
                    132,
                >(results)),
                optional::<bool>::deref_move(get_mut_4::<
                    optional<usize>,
                    OptionalCopyableAnyTupleCopyableAny,
                    OptionalElementOfImplCorpusTypeVariantI32,
                    optional<u8>,
                    optional<i32>,
                    optional<bool>,
                    optional<bool>,
                    8,
                    140,
                >(results)),
            ))
            .0,
        );
    }
}

impl AggregateOfImplInitWithTraversalCtxClosure_2<AggregateOfImplDriverActionSpec> {
    #[inline]
    pub unsafe fn call(
        ret: *mut StatusOr<TupleU8ListTupleU8>,
        this: *const Self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
    ) {
        rt::scoped!(tuple<OptionalU8ListTuple, OptionalElementOfImplCorpusTypeList, OptionalElementOfImplCorpusTypeListU8>, results = tuple::<OptionalU8ListTuple, OptionalElementOfImplCorpusTypeList, OptionalElementOfImplCorpusTypeListU8>::new());
        let mut status = rt::room!(Status);
        ok_status(&raw mut status);
        let _status = rt::guard(&raw mut status);
        let init_one = AggregateOfImplInitWithTraversalCtxClosureSourceModuleSpec {
            this_: (*this).this_,
            prng: (*this).prng,
            ctx: (*this).ctx,
            status: &raw mut status,
            results: &raw mut results,
        };
        if !(AggregateOfImplInitWithTraversalCtxClosureSourceModuleSpec::call::<SequenceContainerOfImplBaseU8InRangeImpl>(
            &raw const init_one,
            is,
        ) && (AggregateOfImplInitWithTraversalCtxClosureSourceModuleSpec::call_synthetic_module_kind(
            &raw const init_one,
            is_2,
        ) && AggregateOfImplInitWithTraversalCtxClosureSourceModuleSpec::call_synthetic_module_kind_2(
            &raw const init_one,
            is_3,
        ))) {
            <StatusOr<TupleU8ListTupleU8>>::construct_from_status(ret, &raw mut status);
            return;
        }
        {
            rt::temp!(t, TupleU8ListTupleU8);
            TupleU8ListTupleU8::construct_with_3_u::<
                *mut list<TupleU8ListU8, allocator<TupleU8ListU8>>,
                *mut list<ElementOfImplCorpusType, allocator<usize>>,
                list<TupleU8ListU8, allocator<TupleU8ListU8>>,
            >(
                t.p(),
                OptionalU8ListTuple::deref_move(get_mut_0_2::<
                    OptionalU8ListTuple,
                    OptionalElementOfImplCorpusTypeList,
                    OptionalElementOfImplCorpusTypeListU8,
                >(&raw mut results)),
                OptionalElementOfImplCorpusTypeList::deref_move(get_mut_1_2::<
                    OptionalU8ListTuple,
                    OptionalElementOfImplCorpusTypeList,
                    OptionalElementOfImplCorpusTypeListU8,
                >(&raw mut results)),
                OptionalElementOfImplCorpusTypeListU8::deref_move(get_mut_2::<
                    OptionalU8ListTuple,
                    OptionalElementOfImplCorpusTypeList,
                    OptionalElementOfImplCorpusTypeListU8,
                    2,
                    64,
                >(&raw mut results)),
            );
            <StatusOr<TupleU8ListTupleU8>>::construct_from_u_2::<*mut TupleU8ListTupleU8, TupleU8ListTupleU8>(
                ret,
                t.live(),
            );
        }
    }
}

impl AggregateOfImplInitWithTraversalCtxClosure_2<AggregateOfImplU8InRangeImplSourceModuleSpec> {
    #[inline]
    pub unsafe fn call(
        ret: *mut StatusOr<TupleU8ListU8>,
        this: *const Self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
        is_4: integral_constant<usize>,
        is_5: integral_constant<usize>,
    ) {
        rt::scoped!(TupleU8Optional, results = TupleU8Optional::new());
        let mut status = rt::room!(Status);
        ok_status(&raw mut status);
        let _status = rt::guard(&raw mut status);
        let init_one = AggregateOfImplInitWithTraversalCtxClosure::<
            AggregateOfImplU8InRangeImplSourceModuleSpec,
            TupleU8Optional,
        > {
            this_: (*this).this_,
            prng: (*this).prng,
            ctx: (*this).ctx,
            status: &raw mut status,
            results: &raw mut results,
        };
        if !(AggregateOfImplInitWithTraversalCtxClosure::<AggregateOfImplU8InRangeImplSourceModuleSpec, TupleU8Optional>::call::<list<TupleU8ElementOfImplCorpusType, allocator<TupleU8ElementOfImplCorpusType>>, StatusOrData<list<TupleU8ElementOfImplCorpusType, allocator<TupleU8ElementOfImplCorpusType>>>, SequenceContainerOfImplBaseEdgeSpec, SequenceContainerOfImplEdgeSpec, 0, 0, OptionalU8List, 0>(&raw const init_one, is) && (AggregateOfImplInitWithTraversalCtxClosure::<AggregateOfImplU8InRangeImplSourceModuleSpec, TupleU8Optional>::call::<ElementOfImplCorpusType, StatusOrData<usize>, DomainBase<ElementOfImpl<DefaultExportKind>, DefaultExportKind, ElementOfImplCorpusType>, ElementOfImpl<DefaultExportKind>, 1, 0, optional<usize>, 0>(&raw const init_one, is_2) && (AggregateOfImplInitWithTraversalCtxClosure::<AggregateOfImplU8InRangeImplSourceModuleSpec, TupleU8Optional>::call::<u8, StatusOrData_2<u8>, DomainBaseU8InRangeImpl, InRangeImpl<u8>, 2, 464, optional<u8>, 48>(&raw const init_one, is_3) && (AggregateOfImplInitWithTraversalCtxClosure::<AggregateOfImplU8InRangeImplSourceModuleSpec, TupleU8Optional>::call_yes(&raw const init_one, is_4) && AggregateOfImplInitWithTraversalCtxClosure::<AggregateOfImplU8InRangeImplSourceModuleSpec, TupleU8Optional>::call::<ListElementOfImplCorpusType, StatusOrData<ListElementOfImplCorpusType>, SequenceContainerOfImplBaseOpKind, SequenceContainerOfImplStmtSpec, 4, 928, OptionalElementOfImplCorpusTypeListElementOfImplCorpusType, 88>(&raw const init_one, is_5))))) {
            <StatusOr<TupleU8ListU8>>::construct_from_status(ret, &raw mut status);
            return;
        }
        {
            rt::temp!(t, TupleU8ListU8);
            TupleU8ListU8::construct(
                t.p(),
                OptionalU8List::deref_move(get_mut_0_14::<
                    OptionalU8List,
                    optional<usize>,
                    optional<u8>,
                    OptionalElementOfImplCorpusTypeTupleElementOfImplCorpusType_2,
                    OptionalElementOfImplCorpusTypeListElementOfImplCorpusType,
                >(&raw mut results)),
                optional::<usize>::deref_move(get_mut_1_14::<
                    OptionalU8List,
                    optional<usize>,
                    optional<u8>,
                    OptionalElementOfImplCorpusTypeTupleElementOfImplCorpusType_2,
                    OptionalElementOfImplCorpusTypeListElementOfImplCorpusType,
                >(&raw mut results)),
                optional::<u8>::deref_move(get_mut_8::<
                    OptionalU8List,
                    optional<usize>,
                    optional<u8>,
                    OptionalElementOfImplCorpusTypeTupleElementOfImplCorpusType_2,
                    OptionalElementOfImplCorpusTypeListElementOfImplCorpusType,
                    optional<u8>,
                    2,
                    48,
                >(&raw mut results)),
                OptionalElementOfImplCorpusTypeTupleElementOfImplCorpusType_2::deref_move(get_mut_8::<
                    OptionalU8List,
                    optional<usize>,
                    optional<u8>,
                    OptionalElementOfImplCorpusTypeTupleElementOfImplCorpusType_2,
                    OptionalElementOfImplCorpusTypeListElementOfImplCorpusType,
                    OptionalElementOfImplCorpusTypeTupleElementOfImplCorpusType_2,
                    3,
                    56,
                >(
                    &raw mut results
                )),
                OptionalElementOfImplCorpusTypeListElementOfImplCorpusType::deref_move(get_mut_8::<
                    OptionalU8List,
                    optional<usize>,
                    optional<u8>,
                    OptionalElementOfImplCorpusTypeTupleElementOfImplCorpusType_2,
                    OptionalElementOfImplCorpusTypeListElementOfImplCorpusType,
                    OptionalElementOfImplCorpusTypeListElementOfImplCorpusType,
                    4,
                    88,
                >(
                    &raw mut results
                )),
            );
            <StatusOr<TupleU8ListU8>>::construct_from_u_2::<*mut TupleU8ListU8, TupleU8ListU8>(ret, t.live());
        }
    }
}

impl AggregateOfImplInitWithTraversalCtxClosure_2<AggregateOfImplOpKind> {
    #[inline]
    pub unsafe fn call(
        ret: *mut StatusOrElementOfImplCorpusTypeTupleElementOfImplCorpusType,
        this: *const Self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
        is_4: integral_constant<usize>,
    ) {
        let mut results = TupleElementOfImplCorpusTypeOptionalOptionalU8::new();
        let mut status = rt::room!(Status);
        ok_status(&raw mut status);
        let _status = rt::guard(&raw mut status);
        let init_one = AggregateOfImplInitWithTraversalCtxClosure::<
            AggregateOfImplOpKind,
            TupleElementOfImplCorpusTypeOptionalOptionalU8,
        > {
            this_: (*this).this_,
            prng: (*this).prng,
            ctx: (*this).ctx,
            status: &raw mut status,
            results: &raw mut results,
        };
        if !(AggregateOfImplInitWithTraversalCtxClosure::<
            AggregateOfImplOpKind,
            TupleElementOfImplCorpusTypeOptionalOptionalU8,
        >::call::<
            ElementOfImplCorpusType,
            StatusOrData<usize>,
            DomainBase<ElementOfImpl<WrapperKind>, WrapperKind, ElementOfImplCorpusType>,
            InitTraversalContext<ElementOfImpl<WrapperKind>>,
            ElementOfImpl<WrapperKind>,
            0,
            0,
            optional<usize>,
            0,
            (),
        >(&raw const init_one, is)
            && (AggregateOfImplInitWithTraversalCtxClosure::<
                AggregateOfImplOpKind,
                TupleElementOfImplCorpusTypeOptionalOptionalU8,
            >::call::<
                ElementOfImplCorpusType,
                StatusOrData<usize>,
                DomainBase<ElementOfImpl<OpKind>, OpKind, ElementOfImplCorpusType>,
                InitTraversalContext<ElementOfImpl<OpKind>>,
                ElementOfImpl<OpKind>,
                1,
                0,
                optional<usize>,
                0,
                (),
            >(&raw const init_one, is_2)
                && (AggregateOfImplInitWithTraversalCtxClosure::<
                    AggregateOfImplOpKind,
                    TupleElementOfImplCorpusTypeOptionalOptionalU8,
                >::call::<
                    ElementOfImplCorpusType,
                    StatusOrData<usize>,
                    DomainBase<ElementOfImpl<OpKind>, OpKind, ElementOfImplCorpusType>,
                    InitTraversalContext<ElementOfImpl<OpKind>>,
                    ElementOfImpl<OpKind>,
                    2,
                    160,
                    optional<usize>,
                    0,
                    (),
                >(&raw const init_one, is_3)
                    && AggregateOfImplInitWithTraversalCtxClosure::<
                        AggregateOfImplOpKind,
                        TupleElementOfImplCorpusTypeOptionalOptionalU8,
                    >::call::<
                        u8,
                        StatusOrData_2<u8>,
                        DomainBaseU8ArbitraryImpl,
                        InitTraversalContext<ArbitraryImpl<u8>>,
                        ArbitraryImpl<u8>,
                        3,
                        240,
                        optional<u8>,
                        0,
                        (),
                    >(&raw const init_one, is_4))))
        {
            StatusOrElementOfImplCorpusTypeTupleElementOfImplCorpusType::construct_from_status(ret, &raw mut status);
            return;
        }
        StatusOrElementOfImplCorpusTypeTupleElementOfImplCorpusType::construct_from_u_move(
            ret,
            &mut tuple_4::<ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType, u8>::with_4_u(
                *optional::<usize>::deref_move(get_mut_0_tuple::<
                    optional<usize>,
                    optional<usize>,
                    optional<usize>,
                    optional<u8>,
                >(&raw mut results)),
                *optional::<usize>::deref_move(get_mut_1_tuple::<
                    optional<usize>,
                    optional<usize>,
                    optional<usize>,
                    optional<u8>,
                >(&raw mut results)),
                *optional::<usize>::deref_move(get_mut_2_tuple::<
                    optional<usize>,
                    optional<usize>,
                    optional<usize>,
                    optional<u8>,
                >(&raw mut results)),
                *optional::<u8>::deref_move(get_mut_3_tuple::<
                    optional<usize>,
                    optional<usize>,
                    optional<usize>,
                    optional<u8>,
                >(&raw mut results)),
            ),
        );
    }
}

impl AggregateOfImplInitWithTraversalCtxClosure_2<AggregateOfImplU8ArbitraryImpl> {
    #[inline]
    pub unsafe fn call(
        ret: *mut StatusOr<tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>>,
        this: *const Self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
        is_3: integral_constant<usize>,
    ) {
        let mut results = TupleElementOfImplCorpusTypeOptionalOptionalElementOfImplCorpusType::new();
        let mut status = rt::room!(Status);
        ok_status(&raw mut status);
        let _status = rt::guard(&raw mut status);
        let init_one = AggregateOfImplInitWithTraversalCtxClosure::<
            AggregateOfImplU8ArbitraryImpl,
            TupleElementOfImplCorpusTypeOptionalOptionalElementOfImplCorpusType,
        > {
            this_: (*this).this_,
            prng: (*this).prng,
            ctx: (*this).ctx,
            status: &raw mut status,
            results: &raw mut results,
        };
        if !(AggregateOfImplInitWithTraversalCtxClosure::<
            AggregateOfImplU8ArbitraryImpl,
            TupleElementOfImplCorpusTypeOptionalOptionalElementOfImplCorpusType,
        >::call::<ThenSettleKind, InitTraversalContext<ElementOfImpl<ThenSettleKind>>>(
            &raw const init_one, is
        ) && (AggregateOfImplInitWithTraversalCtxClosure::<
            AggregateOfImplU8ArbitraryImpl,
            TupleElementOfImplCorpusTypeOptionalOptionalElementOfImplCorpusType,
        >::call_2::<OpKind>(&raw const init_one, is_2)
            && AggregateOfImplInitWithTraversalCtxClosure::<
                AggregateOfImplU8ArbitraryImpl,
                TupleElementOfImplCorpusTypeOptionalOptionalElementOfImplCorpusType,
            >::call_3::<StatusOrData_2<u8>, DomainBaseU8ArbitraryImpl, 160, ()>(
                &raw const init_one, is_3
            )))
        {
            <StatusOr<tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>>>::construct_from_status(
                ret,
                &raw mut status,
            );
            return;
        }
        <StatusOr<tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>>>::construct_from_u_move(
            ret,
            &mut tuple::<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>::with_3_u(
                *optional::<usize>::deref_move(get_mut_0::<optional<usize>, optional<usize>, optional<u8>>(
                    &raw mut results,
                )),
                *optional::<usize>::deref_move(get_mut_1::<optional<usize>, optional<usize>, optional<u8>>(
                    &raw mut results,
                )),
                *optional::<u8>::deref_move(get_mut_2_2::<optional<usize>, optional<usize>, optional<u8>>(
                    &raw mut results,
                )),
            ),
        );
    }
}

impl AggregateOfImplInitWithTraversalCtxClosure_2<AggregateOfImplYes> {
    #[inline]
    pub unsafe fn call(
        ret: *mut StatusOr<TupleElementOfImplCorpusTypeTuple>,
        this: *const Self,
        is: integral_constant<usize>,
    ) {
        let mut results = TupleOptional::<OptionalElementOfImplCorpusTypeVariant_4>::new_2();
        let mut status = rt::room!(Status);
        ok_status(&raw mut status);
        let _status = rt::guard(&raw mut status);
        let init_one = AggregateOfImplInitWithTraversalCtxClosure::<
            AggregateOfImplYes,
            TupleOptional<OptionalElementOfImplCorpusTypeVariant_4>,
        > {
            this_: (*this).this_,
            prng: (*this).prng,
            ctx: (*this).ctx,
            status: &raw mut status,
            results: &raw mut results,
        };
        if !AggregateOfImplInitWithTraversalCtxClosure::<
            AggregateOfImplYes,
            TupleOptional<OptionalElementOfImplCorpusTypeVariant_4>,
        >::call_field_type(&raw const init_one, is)
        {
            <StatusOr<TupleElementOfImplCorpusTypeTuple>>::construct_from_status(ret, &raw mut status);
            return;
        }
        <StatusOr<TupleElementOfImplCorpusTypeTuple>>::construct_from_u_move(
            ret,
            &mut TupleElementOfImplCorpusTypeTuple::new(OptionalElementOfImplCorpusTypeVariant_4::deref_move_3(
                get_mut_tuple_optional::<
                    TupleElementOfImplCorpusTypeVariantVariant,
                    OptionalMoveBaseTrue<
                        TupleElementOfImplCorpusTypeVariantVariant,
                        __optional_copy_base<TupleElementOfImplCorpusTypeVariantVariant>,
                    >,
                >(&raw mut results),
            )),
        );
    }
}

impl AggregateOfImplInitWithTraversalCtxClosure_2<AggregateOfImplConstructorOfClosure> {
    #[inline]
    pub unsafe fn call_field_type(
        ret: *mut StatusOr<TupleElementOfImplCorpusTypeVariantVariant>,
        this: *const Self,
        is: integral_constant<usize>,
        is_2: integral_constant<usize>,
    ) {
        let mut results = TupleElementOfImplCorpusTypeOptionalTuple::new();
        let mut status = rt::room!(Status);
        ok_status(&raw mut status);
        let _status = rt::guard(&raw mut status);
        let init_one = AggregateOfImplInitWithTraversalCtxClosure::<
            AggregateOfImplConstructorOfClosure,
            TupleElementOfImplCorpusTypeOptionalTuple,
        > {
            this_: (*this).this_,
            prng: (*this).prng,
            ctx: (*this).ctx,
            status: &raw mut status,
            results: &raw mut results,
        };
        if !(AggregateOfImplInitWithTraversalCtxClosure::<
            AggregateOfImplConstructorOfClosure,
            TupleElementOfImplCorpusTypeOptionalTuple,
        >::call_usize(&raw const init_one, is)
            && AggregateOfImplInitWithTraversalCtxClosure::<
                AggregateOfImplConstructorOfClosure,
                TupleElementOfImplCorpusTypeOptionalTuple,
            >::call::<
                bool,
                StatusOrData_2<bool>,
                DomainBaseBoolArbitraryImpl,
                InitTraversalContext<ArbitraryImplBool>,
                ArbitraryImplBool,
                1,
                optional<bool>,
                optional_2<
                    variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple>,
                    OptionalMoveBaseElementOfImplCorpusTypeVariantVariant,
                >,
                optional<bool>,
                (),
            >(&raw const init_one, is_2))
        {
            <StatusOr<TupleElementOfImplCorpusTypeVariantVariant>>::construct_from_status(ret, &raw mut status);
            return;
        }
        <StatusOr<TupleElementOfImplCorpusTypeVariantVariant>>::construct_from_u_move(
            ret,
            &mut TupleElementOfImplCorpusTypeVariantVariant::new(
                optional_2::<
                    variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple>,
                    OptionalMoveBaseElementOfImplCorpusTypeVariantVariant,
                >::deref_move_3(get_mut_bool_optional_0(&raw mut results)),
                *optional::<bool>::deref_move(get_mut_bool_optional_1(&raw mut results)),
            ),
        );
    }
}

impl AggregateOfImplInitWithTraversalCtxClosureSimd128 {
    #[inline]
    pub unsafe fn call_simd128_domain(this: *const Self, i: integral_constant<usize>) -> bool {
        let mut res = rt::room!(StatusOr<CopyableAny>);
        Domain::<Simd128>::init_with_traversal_ctx_2::<ReversibleMapImplArbitrarySimdClosure>(
            &raw mut res,
            get_mut_0::<Domain<Simd128>, Domain<Simd128>, Domain<Simd128>>(&raw mut (*(*this).this_).inner),
            *(*this).prng,
            &mut rt::scoped(InitTraversalContext::<Domain<Simd128>>::new::<AggregateOfImplSimd128DomainSimd128>(
                (*this).ctx,
            ))
            .0,
        );
        let _res = rt::guard(&raw mut res);
        if !<StatusOr<CopyableAny>>::ok(&raw const res) {
            {
                rt::temp!(t, Status);
                Status::assign_move((*this).status, {
                    <StatusOr<CopyableAny>>::status_move(t.p(), &raw mut res);
                    t.live()
                });
            }
            return false;
        }
        OptionalCopyableAny::emplace_move(
            get_mut_0_2::<OptionalCopyableAny, OptionalCopyableAny, OptionalCopyableAny>((*this).results),
            OperatorBase::<CopyableAny>::deref_move(&raw mut res as *mut OperatorBase<CopyableAny>),
        );
        true
    }

    #[inline]
    pub unsafe fn call_simd128_domain_2(this: *const Self, i: integral_constant<usize>) -> bool {
        let mut res = rt::room!(StatusOr<CopyableAny>);
        Domain::<Simd128>::init_with_traversal_ctx_2::<ReversibleMapImplArbitrarySimdClosure>(
            &raw mut res,
            get_mut_1::<Domain<Simd128>, Domain<Simd128>, Domain<Simd128>>(&raw mut (*(*this).this_).inner),
            *(*this).prng,
            &mut rt::scoped(InitTraversalContext::<Domain<Simd128>>::new::<AggregateOfImplSimd128DomainSimd128>(
                (*this).ctx,
            ))
            .0,
        );
        let _res = rt::guard(&raw mut res);
        if !<StatusOr<CopyableAny>>::ok(&raw const res) {
            {
                rt::temp!(t, Status);
                Status::assign_move((*this).status, {
                    <StatusOr<CopyableAny>>::status_move(t.p(), &raw mut res);
                    t.live()
                });
            }
            return false;
        }
        OptionalCopyableAny::emplace_move(
            get_mut_1_2::<OptionalCopyableAny, OptionalCopyableAny, OptionalCopyableAny>((*this).results),
            OperatorBase::<CopyableAny>::deref_move(&raw mut res as *mut OperatorBase<CopyableAny>),
        );
        true
    }

    #[inline]
    pub unsafe fn call_simd128_domain_3(this: *const Self, i: integral_constant<usize>) -> bool {
        let mut res = rt::room!(StatusOr<CopyableAny>);
        Domain::<Simd128>::init_with_traversal_ctx_2::<ReversibleMapImplArbitrarySimdClosure>(
            &raw mut res,
            get_mut_2_2::<Domain<Simd128>, Domain<Simd128>, Domain<Simd128>>(&raw mut (*(*this).this_).inner),
            *(*this).prng,
            &mut rt::scoped(InitTraversalContext::<Domain<Simd128>>::new::<AggregateOfImplSimd128DomainSimd128>(
                (*this).ctx,
            ))
            .0,
        );
        let _res = rt::guard(&raw mut res);
        if !<StatusOr<CopyableAny>>::ok(&raw const res) {
            {
                rt::temp!(t, Status);
                Status::assign_move((*this).status, {
                    <StatusOr<CopyableAny>>::status_move(t.p(), &raw mut res);
                    t.live()
                });
            }
            return false;
        }
        OptionalCopyableAny::emplace_move(
            get_mut_2::<OptionalCopyableAny, OptionalCopyableAny, OptionalCopyableAny, 2, 48>((*this).results),
            OperatorBase::<CopyableAny>::deref_move(&raw mut res as *mut OperatorBase<CopyableAny>),
        );
        true
    }
}

impl AggregateOfImplInitWithTraversalCtxClosure<AggregateOfImplI32InRangeImplSimd128, TupleCopyableAnyOptional> {
    #[inline]
    pub unsafe fn call_simd128_array(this: *const Self, i: integral_constant<usize>) -> bool {
        let mut res = rt::room!(StatusOrCopyableAnyTuple);
        AggregateOfImplSimd128DomainSimd128Domain::init_with_traversal_ctx(
            &raw mut res,
            get_mut_0_tuple_2::<
                AggregateOfImplSimd128DomainSimd128Domain,
                Domain<FuzzExtMulPairwiseTree>,
                InRangeImpl<i32>,
                ArbitraryImplBool,
            >(&raw mut (*(*this).this_).inner),
            *(*this).prng,
            &mut rt::scoped(InitTraversalContext::<AggregateOfImplSimd128DomainSimd128Domain>::new::<
                AggregateOfImplI32InRangeImplSimd128,
            >((*this).ctx))
            .0,
        );
        let _res = rt::guard(&raw mut res);
        if !StatusOrCopyableAnyTuple::ok(&raw const res) {
            {
                rt::temp!(t, Status);
                Status::assign_move((*this).status, {
                    StatusOrCopyableAnyTuple::status_move(t.p(), &raw mut res);
                    t.live()
                });
            }
            return false;
        }
        OptionalCopyableAnyTupleCopyableAnyCopyableAny::emplace_copyable_any(
            get_mut_0_tuple_2::<
                OptionalCopyableAnyTupleCopyableAnyCopyableAny,
                OptionalCopyableAny,
                optional<i32>,
                optional<bool>,
            >((*this).results),
            OperatorBaseCopyableAnyTuple::deref_move(&raw mut res as *mut OperatorBaseCopyableAnyTuple),
        );
        true
    }
}

impl AggregateOfImplInitWithTraversalCtxClosure<AggregateOfImplModuleGraphSpec, TupleOptional<OptionalU8TupleList>> {
    #[inline]
    pub unsafe fn call_module_graph_spec(this: *const Self, i: integral_constant<usize>) -> bool {
        let mut res = rt::room!(StatusOr<TupleU8ListTupleU8>);
        AggregateOfImplDriverActionSpec::init_with_traversal_ctx(
            &raw mut res,
            get_mut_aggregate_of_impl::<AggregateOfImplDriverActionSpec>(&raw mut (*(*this).this_).inner),
            *(*this).prng,
            &mut rt::scoped(InitTraversalContext::<AggregateOfImplDriverActionSpec>::new::<
                AggregateOfImplModuleGraphSpec,
            >((*this).ctx))
            .0,
        );
        let _res = rt::guard(&raw mut res);
        if !<StatusOr<TupleU8ListTupleU8>>::ok(&raw const res) {
            {
                rt::temp!(t, Status);
                Status::assign_move((*this).status, {
                    <StatusOr<TupleU8ListTupleU8>>::status_move(t.p(), &raw mut res);
                    t.live()
                });
            }
            return false;
        }
        OptionalU8TupleList::emplace_u8(
            get_mut_tuple_optional::<
                TupleU8ListTupleU8,
                __optional_move_base<TupleU8ListTupleU8, __optional_destruct_base<TupleU8ListTupleU8>>,
            >((*this).results),
            OperatorBase::<TupleU8ListTupleU8>::deref_move(&raw mut res as *mut OperatorBase<TupleU8ListTupleU8>),
        );
        true
    }
}

impl
    AggregateOfImplInitWithTraversalCtxClosure<
        AggregateOfImplI32InRangeImplWasmOpcode,
        TupleElementOfImplCorpusTypeOptionalOptionalBool,
    >
{
    #[inline]
    pub unsafe fn call_wasm_opcode(this: *const Self, i: integral_constant<usize>) -> bool {
        let mut res = rt::room!(StatusOr<tuple<CopyableAny, CopyableAny, CopyableAny>>);
        AggregateOfImplSimd128DomainSimd128::init_with_traversal_ctx_no(
            &raw mut res,
            get_mut_1_tuple_2::<
                ElementOfImplWasmOpcode,
                AggregateOfImplSimd128DomainSimd128,
                InRangeImpl<i32>,
                ArbitraryImplBool,
            >(&raw mut (*(*this).this_).inner),
            *(*this).prng,
            &mut rt::scoped(InitTraversalContext::<AggregateOfImplSimd128DomainSimd128>::new::<
                AggregateOfImplI32InRangeImplWasmOpcode,
            >((*this).ctx))
            .0,
        );
        let _res = rt::guard(&raw mut res);
        if !<StatusOr<tuple<CopyableAny, CopyableAny, CopyableAny>>>::ok(&raw const res) {
            {
                rt::temp!(t, Status);
                Status::assign_move((*this).status, {
                    <StatusOr<tuple<CopyableAny, CopyableAny, CopyableAny>>>::status_move(t.p(), &raw mut res);
                    t.live()
                });
            }
            return false;
        }
        OptionalCopyableAnyTupleCopyableAnyCopyableAny_2::emplace_copyable_any(
            get_mut_1_tuple_2::<
                optional<usize>,
                OptionalCopyableAnyTupleCopyableAnyCopyableAny_2,
                optional<i32>,
                optional<bool>,
            >((*this).results),
            OperatorBase::<tuple<CopyableAny, CopyableAny, CopyableAny>>::deref_move(
                &raw mut res as *mut OperatorBase<tuple<CopyableAny, CopyableAny, CopyableAny>>,
            ),
        );
        true
    }
}

impl AggregateOfImplInitWithTraversalCtxClosureWasmOpcode {
    #[inline]
    pub unsafe fn call_float32(this: *const Self, i: integral_constant<usize>) -> bool {
        let mut res = rt::room!(StatusOr<CopyableAny>);
        Domain::<Float32>::init_with_traversal_ctx_2::<ReversibleMapImplArbitraryFloat32Closure>(
            &raw mut res,
            get_mut_1_2::<ElementOfImplWasmOpcode, Domain<Float32>, Domain<Float32>>(&raw mut (*(*this).this_).inner),
            *(*this).prng,
            &mut rt::scoped(InitTraversalContext::<Domain<Float32>>::new::<AggregateOfImplFloat32>((*this).ctx)).0,
        );
        let _res = rt::guard(&raw mut res);
        if !<StatusOr<CopyableAny>>::ok(&raw const res) {
            {
                rt::temp!(t, Status);
                Status::assign_move((*this).status, {
                    <StatusOr<CopyableAny>>::status_move(t.p(), &raw mut res);
                    t.live()
                });
            }
            return false;
        }
        OptionalCopyableAny::emplace_move(
            get_mut_1::<optional<usize>, OptionalCopyableAny, OptionalCopyableAny>((*this).results),
            OperatorBase::<CopyableAny>::deref_move(&raw mut res as *mut OperatorBase<CopyableAny>),
        );
        true
    }

    #[inline]
    pub unsafe fn call_float32_2(this: *const Self, i: integral_constant<usize>) -> bool {
        let mut res = rt::room!(StatusOr<CopyableAny>);
        Domain::<Float32>::init_with_traversal_ctx_2::<ReversibleMapImplArbitraryFloat32Closure>(
            &raw mut res,
            get_mut_2::<ElementOfImplWasmOpcode, Domain<Float32>, Domain<Float32>, 2, 88>(
                &raw mut (*(*this).this_).inner,
            ),
            *(*this).prng,
            &mut rt::scoped(InitTraversalContext::<Domain<Float32>>::new::<AggregateOfImplFloat32>((*this).ctx)).0,
        );
        let _res = rt::guard(&raw mut res);
        if !<StatusOr<CopyableAny>>::ok(&raw const res) {
            {
                rt::temp!(t, Status);
                Status::assign_move((*this).status, {
                    <StatusOr<CopyableAny>>::status_move(t.p(), &raw mut res);
                    t.live()
                });
            }
            return false;
        }
        OptionalCopyableAny::emplace_move(
            get_mut_2_2::<optional<usize>, OptionalCopyableAny, OptionalCopyableAny>((*this).results),
            OperatorBase::<CopyableAny>::deref_move(&raw mut res as *mut OperatorBase<CopyableAny>),
        );
        true
    }
}

impl
    AggregateOfImplInitWithTraversalCtxClosure<
        AggregateOfImplWasmOpcodeElementOfImplSimd128,
        TupleElementOfImplCorpusTypeOptionalOptionalCopyableAnyTuple,
    >
{
    #[inline]
    pub unsafe fn call_usize_integral_constant(this: *const Self, i: integral_constant<usize>) -> bool {
        let mut res = rt::room!(StatusOrCopyableAnyTuple);
        AggregateOfImplSimd128DomainSimd128Domain::init_with_traversal_ctx(
            &raw mut res,
            get_mut::<
                ElementOfImplWasmOpcode,
                AggregateOfImplSimd128DomainSimd128Domain,
                AggregateOfImplU8InRangeImplU8,
                InRangeImpl<i32>,
                ArbitraryImplBool,
                AggregateOfImplSimd128DomainSimd128Domain,
                3,
                240,
            >(&raw mut (*(*this).this_).inner),
            *(*this).prng,
            &mut rt::scoped(InitTraversalContext::<AggregateOfImplSimd128DomainSimd128Domain>::new::<
                AggregateOfImplWasmOpcodeElementOfImplSimd128,
            >((*this).ctx))
            .0,
        );
        let _res = rt::guard(&raw mut res);
        if !StatusOrCopyableAnyTuple::ok(&raw const res) {
            {
                rt::temp!(t, Status);
                Status::assign_move((*this).status, {
                    StatusOrCopyableAnyTuple::status_move(t.p(), &raw mut res);
                    t.live()
                });
            }
            return false;
        }
        OptionalCopyableAnyTupleCopyableAnyCopyableAny::emplace_copyable_any(
            get_mut::<
                optional<usize>,
                OptionalCopyableAnyTupleCopyableAnyCopyableAny,
                optional<array<u8, 16>>,
                optional<i32>,
                optional<bool>,
                OptionalCopyableAnyTupleCopyableAnyCopyableAny,
                3,
                48,
            >((*this).results),
            OperatorBaseCopyableAnyTuple::deref_move(&raw mut res as *mut OperatorBaseCopyableAnyTuple),
        );
        true
    }
}

impl
    AggregateOfImplInitWithTraversalCtxClosure<
        AggregateOfImplWasmOpcodeElementOfImplWasmOpcode,
        TupleElementOfImplCorpusTypeOptionalOptionalElementOfImplCorpusTypeOptional,
    >
{
    #[inline]
    pub unsafe fn call_usize_integral_constant(this: *const Self, i: integral_constant<usize>) -> bool {
        let mut res = rt::room!(StatusOr<TupleCopyableAnyCopyableAny>);
        AggregateOfImplSimd128::init_with_traversal_ctx::<(), (), (), (), ()>(
            &raw mut res,
            get_mut_4::<
                ElementOfImplWasmOpcode,
                AggregateOfImplSimd128,
                OneOfImplI32,
                InRangeImpl<u8>,
                InRangeImpl<i32>,
                ArbitraryImplBool,
                AggregateOfImplSimd128,
                4,
                320,
            >(&raw mut (*(*this).this_).inner),
            *(*this).prng,
            &mut rt::scoped(InitTraversalContext::<AggregateOfImplSimd128>::new::<
                AggregateOfImplWasmOpcodeElementOfImplWasmOpcode,
            >((*this).ctx))
            .0,
        );
        let _res = rt::guard(&raw mut res);
        if !<StatusOr<TupleCopyableAnyCopyableAny>>::ok(&raw const res) {
            {
                rt::temp!(t, Status);
                Status::assign_move((*this).status, {
                    <StatusOr<TupleCopyableAnyCopyableAny>>::status_move(t.p(), &raw mut res);
                    t.live()
                });
            }
            return false;
        }
        OptionalCopyableAnyTupleCopyableAny::emplace_move(
            get_mut_4::<
                optional<usize>,
                OptionalCopyableAnyTupleCopyableAny,
                OptionalElementOfImplCorpusTypeVariantI32,
                optional<u8>,
                optional<i32>,
                optional<bool>,
                OptionalCopyableAnyTupleCopyableAny,
                4,
                64,
            >((*this).results),
            OperatorBase::<TupleCopyableAnyCopyableAny>::deref_move(
                &raw mut res as *mut OperatorBase<TupleCopyableAnyCopyableAny>,
            ),
        );
        true
    }
}

impl AggregateOfImplInitWithTraversalCtxClosureSourceModuleSpec {
    #[inline]
    pub unsafe fn call_synthetic_module_kind(this: *const Self, i: integral_constant<usize>) -> bool {
        let mut res = rt::room!(StatusOr<list<ElementOfImplCorpusType, allocator<usize>>>);
        SequenceContainerOfImplBaseSyntheticModuleKind::init_with_traversal_ctx_bit_gen_ref::<StatusOrData<usize>>(
            &raw mut res,
            get_mut_1_2::<
                SequenceContainerOfImplSourceModuleSpec,
                SequenceContainerOfImplSyntheticModuleKind,
                SequenceContainerOfImplDriverActionSpec,
            >(&raw mut (*(*this).this_).inner) as *mut SequenceContainerOfImplBaseSyntheticModuleKind,
            *(*this).prng,
            &mut rt::scoped(InitTraversalContext::<SequenceContainerOfImplSyntheticModuleKind>::new::<
                AggregateOfImplDriverActionSpec,
            >((*this).ctx))
            .0,
        );
        let _res = rt::guard(&raw mut res);
        if !<StatusOr<list<ElementOfImplCorpusType, allocator<usize>>>>::ok(&raw const res) {
            {
                rt::temp!(t, Status);
                Status::assign_move((*this).status, {
                    <StatusOr<list<ElementOfImplCorpusType, allocator<usize>>>>::status_move(t.p(), &raw mut res);
                    t.live()
                });
            }
            return false;
        }
        OptionalElementOfImplCorpusTypeList::emplace_list(
            get_mut_1_2::<
                OptionalU8ListTuple,
                OptionalElementOfImplCorpusTypeList,
                OptionalElementOfImplCorpusTypeListU8,
            >((*this).results),
            OperatorBase::<list<ElementOfImplCorpusType, allocator<usize>>>::deref_move(
                &raw mut res as *mut OperatorBase<list<ElementOfImplCorpusType, allocator<usize>>>,
            ),
        );
        true
    }

    #[inline]
    pub unsafe fn call_synthetic_module_kind_2(this: *const Self, i: integral_constant<usize>) -> bool {
        let mut res =
            rt::room!(StatusOr<list<TupleElementOfImplCorpusTypeU8, allocator<TupleElementOfImplCorpusTypeU8>>>);
        SequenceContainerOfImplBaseDriverActionSpec::init_with_traversal_ctx(
            &raw mut res,
            get_mut_2::<
                SequenceContainerOfImplSourceModuleSpec,
                SequenceContainerOfImplSyntheticModuleKind,
                SequenceContainerOfImplDriverActionSpec,
                2,
                1880,
            >(&raw mut (*(*this).this_).inner) as *mut SequenceContainerOfImplBaseDriverActionSpec,
            *(*this).prng,
            &mut rt::scoped(InitTraversalContext::<SequenceContainerOfImplDriverActionSpec>::new::<
                AggregateOfImplDriverActionSpec,
            >((*this).ctx))
            .0,
        );
        let _res = rt::guard(&raw mut res);
        if !<StatusOr<list<TupleElementOfImplCorpusTypeU8, allocator<TupleElementOfImplCorpusTypeU8>>>>::ok(
            &raw const res,
        ) {
            {
                rt::temp!(t, Status);
                Status::assign_move((*this).status, {
                    <StatusOr<list<TupleElementOfImplCorpusTypeU8, allocator<TupleElementOfImplCorpusTypeU8>>>>::status_move(t.p(), &raw mut res);
                    t.live()
                });
            }
            return false;
        }
        OptionalElementOfImplCorpusTypeListU8::emplace_list(
            get_mut_2::<
                OptionalU8ListTuple,
                OptionalElementOfImplCorpusTypeList,
                OptionalElementOfImplCorpusTypeListU8,
                2,
                64,
            >((*this).results),
            OperatorBase::<list<TupleElementOfImplCorpusTypeU8, allocator<TupleElementOfImplCorpusTypeU8>>>::deref_move(
                &raw mut res
                    as *mut OperatorBase<
                        list<TupleElementOfImplCorpusTypeU8, allocator<TupleElementOfImplCorpusTypeU8>>,
                    >,
            ),
        );
        true
    }
}

impl AggregateOfImplInitWithTraversalCtxClosure<AggregateOfImplU8InRangeImplSourceModuleSpec, TupleU8Optional> {
    #[inline]
    pub unsafe fn call_yes(this: *const Self, i: integral_constant<usize>) -> bool {
        let mut res = rt::room!(StatusOr<tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>>);
        AggregateOfImplU8ArbitraryImpl::init_with_traversal_ctx_yes(
            &raw mut res,
            get_mut_8::<
                SequenceContainerOfImplEdgeSpec,
                ElementOfImpl<DefaultExportKind>,
                InRangeImpl<u8>,
                AggregateOfImplU8ArbitraryImpl,
                SequenceContainerOfImplStmtSpec,
                AggregateOfImplU8ArbitraryImpl,
                3,
                600,
            >(&raw mut (*(*this).this_).inner),
            *(*this).prng,
            &mut rt::scoped(InitTraversalContext::<AggregateOfImplU8ArbitraryImpl>::new::<
                AggregateOfImplU8InRangeImplSourceModuleSpec,
            >((*this).ctx))
            .0,
        );
        let _res = rt::guard(&raw mut res);
        if !<StatusOr<tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>>>::ok(&raw const res) {
            {
                rt::temp!(t, Status);
                Status::assign_move((*this).status, {
                    <StatusOr<tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>>>::status_move(
                        t.p(),
                        &raw mut res,
                    );
                    t.live()
                });
            }
            return false;
        }
        OptionalElementOfImplCorpusTypeTupleElementOfImplCorpusType_2::emplace(
            get_mut_8::<
                OptionalU8List,
                optional<usize>,
                optional<u8>,
                OptionalElementOfImplCorpusTypeTupleElementOfImplCorpusType_2,
                OptionalElementOfImplCorpusTypeListElementOfImplCorpusType,
                OptionalElementOfImplCorpusTypeTupleElementOfImplCorpusType_2,
                3,
                56,
            >((*this).results),
            OperatorBase::<tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>>::deref_move(
                &raw mut res as *mut OperatorBase<tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>>,
            ),
        );
        true
    }
}

impl
    AggregateOfImplInitWithTraversalCtxClosure<
        AggregateOfImplYes,
        TupleOptional<OptionalElementOfImplCorpusTypeVariant_4>,
    >
{
    #[inline]
    pub unsafe fn call_field_type(this: *const Self, i: integral_constant<usize>) -> bool {
        let mut res = rt::room!(StatusOr<TupleElementOfImplCorpusTypeVariantVariant>);
        AggregateOfImplConstructorOfClosure::init_with_traversal_ctx_field_type(
            &raw mut res,
            get_mut_aggregate_of_impl::<AggregateOfImplConstructorOfClosure>(&raw mut (*(*this).this_).inner),
            *(*this).prng,
            &mut rt::scoped(InitTraversalContext::<AggregateOfImplConstructorOfClosure>::new::<AggregateOfImplYes>(
                (*this).ctx,
            ))
            .0,
        );
        let _res = rt::guard(&raw mut res);
        if !<StatusOr<TupleElementOfImplCorpusTypeVariantVariant>>::ok(&raw const res) {
            {
                rt::temp!(t, Status);
                Status::assign_move((*this).status, {
                    <StatusOr<TupleElementOfImplCorpusTypeVariantVariant>>::status_move(t.p(), &raw mut res);
                    t.live()
                });
            }
            return false;
        }
        OptionalElementOfImplCorpusTypeVariant_4::emplace_move(
            get_mut_tuple_optional::<
                TupleElementOfImplCorpusTypeVariantVariant,
                OptionalMoveBaseTrue<
                    TupleElementOfImplCorpusTypeVariantVariant,
                    __optional_copy_base<TupleElementOfImplCorpusTypeVariantVariant>,
                >,
            >((*this).results),
            OperatorBase::<TupleElementOfImplCorpusTypeVariantVariant>::deref_move(
                &raw mut res as *mut OperatorBase<TupleElementOfImplCorpusTypeVariantVariant>,
            ),
        );
        true
    }
}

impl
    AggregateOfImplInitWithTraversalCtxClosure<
        AggregateOfImplConstructorOfClosure,
        TupleElementOfImplCorpusTypeOptionalTuple,
    >
{
    #[inline]
    pub unsafe fn call_usize(this: *const Self, i: integral_constant<usize>) -> bool {
        let mut res = rt::room!(StatusOr<variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple>>);
        DomainBaseConstructorOfClosureOneOfImpl::init_with_traversal_ctx_4(
            &raw mut res,
            get_mut_bool_arbitrary_impl_0(&raw mut (*(*this).this_).inner)
                as *mut DomainBaseConstructorOfClosureOneOfImpl,
            *(*this).prng,
            &mut rt::scoped(InitTraversalContext::<OneOfImplConstructorOfClosure>::new::<
                AggregateOfImplConstructorOfClosure,
            >((*this).ctx))
            .0,
        );
        let _res = rt::guard(&raw mut res);
        if !<StatusOr<variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple>>>::ok(&raw const res) {
            {
                rt::temp!(t, Status);
                Status::assign_move((*this).status, {
                    <StatusOr<variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple>>>::status_move(
                        t.p(),
                        &raw mut res,
                    );
                    t.live()
                });
            }
            return false;
        }
        optional_2::<
            variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple>,
            OptionalMoveBaseElementOfImplCorpusTypeVariantVariant,
        >::emplace_move(
            get_mut_bool_optional_0((*this).results),
            OperatorBase::<variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple>>::deref_move(
                &raw mut res as *mut OperatorBase<variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple>>,
            ),
        );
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

impl AggregateOfImplMutateClosure<AggregateOfImplU8InRangeImplU8, tuple_16<*mut u8>> {
    #[inline]
    pub unsafe fn call_u8(this: *const Self, i: integral_constant<usize>) {
        InRangeImpl::<u8>::mutate(
            get_mut_u8_in_range_impl_0(&raw mut (*(*this).this_).inner),
            get_mut_0_10::<*mut u8>((*this).bound),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }

    #[inline]
    pub unsafe fn call_u8_2(this: *const Self, i: integral_constant<usize>) {
        InRangeImpl::<u8>::mutate(
            get_mut_u8_in_range_impl_1(&raw mut (*(*this).this_).inner),
            get_mut_1_9::<*mut u8>((*this).bound),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }
}

impl AggregateOfImplMutateClosure<AggregateOfImplU8SequenceContainerOfImplBool, TupleI32RefBool> {
    #[inline]
    pub unsafe fn call_bool(this: *const Self, i: integral_constant<usize>) {
        ContainerOfImplBaseU8::mutate_u8(
            get_mut_tuple_ref::<
                ArbitraryImpl<i32>,
                ArbitraryImpl<i32>,
                SequenceContainerOfImplU8,
                ArbitraryImplBool,
                SequenceContainerOfImplU8,
                2,
                224,
            >(&raw mut (*(*this).this_).inner) as *mut ContainerOfImplBaseU8,
            get_mut_2_tuple_2::<*mut i32, *mut i32, *mut vector<u8, allocator<u8>>, *mut bool>((*this).bound),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }
}

impl AggregateOfImplMutateClosure<AggregateOfImplU8SequenceContainerOfImplI32, TupleI32Ref> {
    #[inline]
    pub unsafe fn call_i32(this: *const Self, i: integral_constant<usize>) {
        ContainerOfImplBaseU8::mutate_u8(
            get_mut_2::<ArbitraryImpl<i32>, ArbitraryImpl<i32>, SequenceContainerOfImplU8, 2, 224>(
                &raw mut (*(*this).this_).inner,
            ) as *mut ContainerOfImplBaseU8,
            get_mut_2_3::<*mut i32, *mut i32, *mut vector<u8, allocator<u8>>>((*this).bound),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }
}

impl AggregateOfImplMutateClosureWasmOpcode {
    #[inline]
    pub unsafe fn call_wasm_opcode(this: *const Self, i: integral_constant<usize>) {
        Domain::<Float32>::mutate_2::<ReversibleMapImplArbitraryFloat32Closure>(
            get_mut_1_2::<ElementOfImplWasmOpcode, Domain<Float32>, Domain<Float32>>(&raw mut (*(*this).this_).inner),
            get_mut_1_4::<*mut ElementOfImplCorpusType, *mut CopyableAny, *mut CopyableAny>((*this).bound),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }

    #[inline]
    pub unsafe fn call_wasm_opcode_2(this: *const Self, i: integral_constant<usize>) {
        Domain::<Float32>::mutate_2::<ReversibleMapImplArbitraryFloat32Closure>(
            get_mut_2::<ElementOfImplWasmOpcode, Domain<Float32>, Domain<Float32>, 2, 88>(
                &raw mut (*(*this).this_).inner,
            ),
            get_mut_2_3::<*mut ElementOfImplCorpusType, *mut CopyableAny, *mut CopyableAny>((*this).bound),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }
}

impl
    AggregateOfImplMutateClosure<
        AggregateOfImplWasmOpcodeElementOfImplSimd128,
        TupleElementOfImplCorpusTypeRefRefCopyableAny,
    >
{
    #[inline]
    pub unsafe fn call_simd128(this: *const Self, i: integral_constant<usize>) {
        ElementOfImplWasmOpcode::mutate(
            get_mut_0_7::<
                ElementOfImplWasmOpcode,
                AggregateOfImplSimd128DomainSimd128Domain,
                AggregateOfImplU8InRangeImplU8,
                InRangeImpl<i32>,
                ArbitraryImplBool,
            >(&raw mut (*(*this).this_).inner),
            get_mut_0_9::<
                *mut ElementOfImplCorpusType,
                *mut tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>,
                *mut array<u8, 16>,
                *mut i32,
                *mut bool,
            >((*this).bound),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }

    #[inline]
    pub unsafe fn call_simd128_2(this: *const Self, i: integral_constant<usize>) {
        ElementOfImplWasmOpcode::mutate(
            get_mut_1_7::<
                ElementOfImplWasmOpcode,
                AggregateOfImplSimd128DomainSimd128Domain,
                AggregateOfImplU8InRangeImplU8,
                InRangeImpl<i32>,
                ArbitraryImplBool,
            >(&raw mut (*(*this).this_).inner),
            get_mut_1_8::<
                *mut ElementOfImplCorpusType,
                *mut tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>,
                *mut array<u8, 16>,
                *mut i32,
                *mut bool,
            >((*this).bound),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }
}

impl AggregateOfImplMutateClosure<AggregateOfImplDriverActionSpec, TupleU8RefTuple> {
    #[inline]
    pub unsafe fn call_source_module_spec(this: *const Self, i: integral_constant<usize>) {
        ContainerOfImplBaseU8InRangeImpl::mutate::<(), ()>(
            get_mut_0_2::<
                SequenceContainerOfImplSourceModuleSpec,
                SequenceContainerOfImplSyntheticModuleKind,
                SequenceContainerOfImplDriverActionSpec,
            >(&raw mut (*(*this).this_).inner) as *mut ContainerOfImplBaseU8InRangeImpl,
            get_mut_0_4::<
                *mut list<TupleU8ListU8, allocator<TupleU8ListU8>>,
                *mut list<ElementOfImplCorpusType, allocator<usize>>,
                *mut list<TupleElementOfImplCorpusTypeU8, allocator<TupleElementOfImplCorpusTypeU8>>,
            >((*this).bound),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }

    #[inline]
    pub unsafe fn call_source_module_spec_2(this: *const Self, i: integral_constant<usize>) {
        ContainerOfImplBaseSyntheticModuleKind::mutate::<(), ()>(
            get_mut_1_2::<
                SequenceContainerOfImplSourceModuleSpec,
                SequenceContainerOfImplSyntheticModuleKind,
                SequenceContainerOfImplDriverActionSpec,
            >(&raw mut (*(*this).this_).inner) as *mut ContainerOfImplBaseSyntheticModuleKind,
            get_mut_1_4::<
                *mut list<TupleU8ListU8, allocator<TupleU8ListU8>>,
                *mut list<ElementOfImplCorpusType, allocator<usize>>,
                *mut list<TupleElementOfImplCorpusTypeU8, allocator<TupleElementOfImplCorpusTypeU8>>,
            >((*this).bound),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }

    #[inline]
    pub unsafe fn call_source_module_spec_3(this: *const Self, i: integral_constant<usize>) {
        ContainerOfImplBaseDriverActionSpec::mutate::<ElementOfImplCorpusType, u8>(
            get_mut_2::<
                SequenceContainerOfImplSourceModuleSpec,
                SequenceContainerOfImplSyntheticModuleKind,
                SequenceContainerOfImplDriverActionSpec,
                2,
                1880,
            >(&raw mut (*(*this).this_).inner) as *mut ContainerOfImplBaseDriverActionSpec,
            get_mut_2_3::<
                *mut list<TupleU8ListU8, allocator<TupleU8ListU8>>,
                *mut list<ElementOfImplCorpusType, allocator<usize>>,
                *mut list<TupleElementOfImplCorpusTypeU8, allocator<TupleElementOfImplCorpusTypeU8>>,
            >((*this).bound),
            *(*this).prng,
            (*this).metadata,
            *(*this).only_shrink,
        );
    }
}

impl AggregateOfImplSimd128 {
    #[inline]
    pub unsafe fn update_memory_dictionary_simd128(
        this: *mut Self,
        val: *const TupleCopyableAnyCopyableAny,
        mut cmp_tables: *const TablesOfRecentCompares,
    ) {
        // Copy codes from Mutate that does the mutable domain filtering things.
        let size = rt::room!(integral_constant<i32>);
        let mut bound = bind_aggregate_value_copyable_any_const_2(val, size);
        // Apply UpdateMemoryDictionary to every mutable domain.
        apply_index_update_memory_dictionary_closure_2_2(UpdateMemoryDictionaryClosure::<
            Self,
            tuple_2_2<*const CopyableAny, *const CopyableAny>,
        > {
            this_: this,
            bound: &raw mut bound,
            cmp_tables: &raw mut cmp_tables,
        });
    }

    #[inline]
    pub unsafe fn get_printer(this: *const Self) -> AggregatePrinter<Self, TupleSimd128Domain> {
        AggregatePrinter::<Self, TupleSimd128Domain> {
            domain: this,
            inner: &raw const (*this).inner,
            type_name: get_type_name_if_user_defined_simd128(),
        }
    }
}

impl AggregateOfImplStringStringSequenceContainerOfImpl {
    #[inline]
    pub unsafe fn update_memory_dictionary_string(
        this: *mut Self,
        val: *const TupleStringBasicStringString,
        mut cmp_tables: *const TablesOfRecentCompares,
    ) {
        // Copy codes from Mutate that does the mutable domain filtering things.
        let size = rt::room!(integral_constant<i32>);
        let mut bound = bind_aggregate_value_string_tuple_2(val, size);
        // Apply UpdateMemoryDictionary to every mutable domain.
        apply_index_update_memory_dictionary_closure_2_3(UpdateMemoryDictionaryClosure::<
            Self,
            tuple_2_2<*const string, *const string>,
        > {
            this_: this,
            bound: &raw mut bound,
            cmp_tables: &raw mut cmp_tables,
        });
    }

    #[inline]
    pub unsafe fn get_printer(
        this: *const Self,
    ) -> AggregatePrinter<Self, TupleSequenceContainerOfImpl<SequenceContainerOfImplI8InRangeImpl>> {
        AggregatePrinter::<Self, TupleSequenceContainerOfImpl<SequenceContainerOfImplI8InRangeImpl>> {
            domain: this,
            inner: &raw const (*this).inner,
            type_name: get_type_name_if_user_defined_string_tuple(),
        }
    }
}

impl AggregateOfImplU8Domain {
    #[inline]
    pub unsafe fn update_memory_dictionary(
        this: *mut Self,
        val: *const tuple<ASTNode, CopyableAny, CopyableAny>,
        mut cmp_tables: *const TablesOfRecentCompares,
    ) {
        // Copy codes from Mutate that does the mutable domain filtering things.
        let size = rt::room!(integral_constant<i32>);
        let mut bound = bind_aggregate_value_3::<ASTNode, CopyableAny, CopyableAny>(val, size);
        // Apply UpdateMemoryDictionary to every mutable domain.
        apply_index_update_memory_dictionary_closure_3_5(UpdateMemoryDictionaryClosureStringU8 {
            this_: this,
            bound: &raw mut bound,
            cmp_tables: &raw mut cmp_tables,
        });
    }

    #[inline]
    pub unsafe fn get_printer(this: *const Self) -> AggregatePrinter<Self, TuplePatternNodeU8> {
        AggregatePrinter::<Self, TuplePatternNodeU8> {
            domain: this,
            inner: &raw const (*this).inner,
            type_name: get_type_name_if_user_defined_string_tuple_2(),
        }
    }

    #[inline]
    pub unsafe fn validate_corpus_value(
        ret: *mut Status,
        this: *const Self,
        corpus_value: *const tuple<ASTNode, CopyableAny, CopyableAny>,
    ) {
        ok_status(ret);
        let _result = rt::guard(ret);
        apply_index_validate_corpus_value_closure_3_5(AggregateOfImplValidateCorpusValueClosureU8Vector {
            result: ret,
            this_: this,
            corpus_value,
        });
        core::mem::forget(_result);
    }
}

impl AggregateOfImplU16 {
    #[inline]
    pub unsafe fn update_memory_dictionary(
        this: *mut Self,
        val: *const tuple<ASTNode, CopyableAny, CopyableAny>,
        mut cmp_tables: *const TablesOfRecentCompares,
    ) {
        // Copy codes from Mutate that does the mutable domain filtering things.
        let size = rt::room!(integral_constant<i32>);
        let mut bound = bind_aggregate_value_3::<ASTNode, CopyableAny, CopyableAny>(val, size);
        // Apply UpdateMemoryDictionary to every mutable domain.
        apply_index_update_memory_dictionary_closure_3_6(UpdateMemoryDictionaryClosureStringU16 {
            this_: this,
            bound: &raw mut bound,
            cmp_tables: &raw mut cmp_tables,
        });
    }

    #[inline]
    pub unsafe fn get_printer(this: *const Self) -> AggregatePrinter<Self, TuplePatternNodeU16> {
        AggregatePrinter::<Self, TuplePatternNodeU16> {
            domain: this,
            inner: &raw const (*this).inner,
            type_name: get_type_name_if_user_defined_string_tuple_3(),
        }
    }

    #[inline]
    pub unsafe fn validate_corpus_value(
        ret: *mut Status,
        this: *const Self,
        corpus_value: *const tuple<ASTNode, CopyableAny, CopyableAny>,
    ) {
        ok_status(ret);
        let _result = rt::guard(ret);
        apply_index_validate_corpus_value_closure_3_6(AggregateOfImplValidateCorpusValueClosureU16 {
            result: ret,
            this_: this,
            corpus_value,
        });
        core::mem::forget(_result);
    }
}

impl AggregateOfImplStringStringBasicString {
    #[inline]
    pub unsafe fn update_memory_dictionary_string(
        this: *mut Self,
        val: *const TupleStringBasicStringI8,
        mut cmp_tables: *const TablesOfRecentCompares,
    ) {
        // Copy codes from Mutate that does the mutable domain filtering things.
        let size = rt::room!(integral_constant<i32>);
        let mut bound = bind_aggregate_value_string_const(val, size);
        // Apply UpdateMemoryDictionary to every mutable domain.
        apply_index_update_memory_dictionary_closure_1_2(
            UpdateMemoryDictionaryClosure::<Self, tuple_1<*const string>> {
                this_: this,
                bound: &raw mut bound,
                cmp_tables: &raw mut cmp_tables,
            },
        );
    }

    #[inline]
    pub unsafe fn get_value_string(
        ret: *mut TupleStringBasicStringI8,
        this: *const Self,
        value: *const TupleStringBasicStringI8,
    ) {
        *ret = TupleStringBasicStringI8::new_copy(value);
    }

    #[inline]
    pub unsafe fn from_value(
        ret: *mut OptionalStringTupleI8,
        this: *const Self,
        value: *const TupleStringBasicStringI8,
    ) {
        *ret = OptionalStringTupleI8::from_v_3(value);
    }

    #[inline]
    pub unsafe fn parse_corpus_string(ret: *mut OptionalStringTupleI8, this: *const Self, obj: *const IRObject) {
        IRObject::to_corpus::<TupleStringBasicStringI8, 1, TupleOptional<OptionalStringBasicString>>(ret, obj);
    }
}

impl UpdateMemoryDictionaryClosure<AggregateOfImplU8InRangeImplU8, tuple_16<*const u8>> {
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
        i_10: integral_constant<usize>,
        i_11: integral_constant<usize>,
        i_12: integral_constant<usize>,
        i_13: integral_constant<usize>,
        i_14: integral_constant<usize>,
        i_15: integral_constant<usize>,
        i_16: integral_constant<usize>,
    ) {
        InRangeImpl::<u8>::update_memory_dictionary(
            get_mut_u8_in_range_impl_0(&raw mut (*(*this).this_).inner),
            get_mut_0_10::<*const u8>((*this).bound),
            *(*this).cmp_tables,
        );
        InRangeImpl::<u8>::update_memory_dictionary(
            get_mut_u8_in_range_impl_1(&raw mut (*(*this).this_).inner),
            get_mut_1_9::<*const u8>((*this).bound),
            *(*this).cmp_tables,
        );
        InRangeImpl::<u8>::update_memory_dictionary(
            get_mut_u8_in_range_impl::<2, 272>(&raw mut (*(*this).this_).inner),
            get_mut_7::<*const u8, 2, 16>((*this).bound),
            *(*this).cmp_tables,
        );
        InRangeImpl::<u8>::update_memory_dictionary(
            get_mut_u8_in_range_impl::<3, 408>(&raw mut (*(*this).this_).inner),
            get_mut_7::<*const u8, 3, 24>((*this).bound),
            *(*this).cmp_tables,
        );
        InRangeImpl::<u8>::update_memory_dictionary(
            get_mut_u8_in_range_impl::<4, 544>(&raw mut (*(*this).this_).inner),
            get_mut_7::<*const u8, 4, 32>((*this).bound),
            *(*this).cmp_tables,
        );
        InRangeImpl::<u8>::update_memory_dictionary(
            get_mut_u8_in_range_impl::<5, 680>(&raw mut (*(*this).this_).inner),
            get_mut_7::<*const u8, 5, 40>((*this).bound),
            *(*this).cmp_tables,
        );
        InRangeImpl::<u8>::update_memory_dictionary(
            get_mut_u8_in_range_impl::<6, 816>(&raw mut (*(*this).this_).inner),
            get_mut_7::<*const u8, 6, 48>((*this).bound),
            *(*this).cmp_tables,
        );
        InRangeImpl::<u8>::update_memory_dictionary(
            get_mut_u8_in_range_impl::<7, 952>(&raw mut (*(*this).this_).inner),
            get_mut_7::<*const u8, 7, 56>((*this).bound),
            *(*this).cmp_tables,
        );
        InRangeImpl::<u8>::update_memory_dictionary(
            get_mut_u8_in_range_impl::<8, 1088>(&raw mut (*(*this).this_).inner),
            get_mut_7::<*const u8, 8, 64>((*this).bound),
            *(*this).cmp_tables,
        );
        InRangeImpl::<u8>::update_memory_dictionary(
            get_mut_u8_in_range_impl::<9, 1224>(&raw mut (*(*this).this_).inner),
            get_mut_7::<*const u8, 9, 72>((*this).bound),
            *(*this).cmp_tables,
        );
        InRangeImpl::<u8>::update_memory_dictionary(
            get_mut_u8_in_range_impl::<10, 1360>(&raw mut (*(*this).this_).inner),
            get_mut_7::<*const u8, 10, 80>((*this).bound),
            *(*this).cmp_tables,
        );
        InRangeImpl::<u8>::update_memory_dictionary(
            get_mut_u8_in_range_impl::<11, 1496>(&raw mut (*(*this).this_).inner),
            get_mut_7::<*const u8, 11, 88>((*this).bound),
            *(*this).cmp_tables,
        );
        InRangeImpl::<u8>::update_memory_dictionary(
            get_mut_u8_in_range_impl::<12, 1632>(&raw mut (*(*this).this_).inner),
            get_mut_7::<*const u8, 12, 96>((*this).bound),
            *(*this).cmp_tables,
        );
        InRangeImpl::<u8>::update_memory_dictionary(
            get_mut_u8_in_range_impl::<13, 1768>(&raw mut (*(*this).this_).inner),
            get_mut_7::<*const u8, 13, 104>((*this).bound),
            *(*this).cmp_tables,
        );
        InRangeImpl::<u8>::update_memory_dictionary(
            get_mut_u8_in_range_impl::<14, 1904>(&raw mut (*(*this).this_).inner),
            get_mut_7::<*const u8, 14, 112>((*this).bound),
            *(*this).cmp_tables,
        );
        InRangeImpl::<u8>::update_memory_dictionary(
            get_mut_u8_in_range_impl::<15, 2040>(&raw mut (*(*this).this_).inner),
            get_mut_7::<*const u8, 15, 120>((*this).bound),
            *(*this).cmp_tables,
        );
    }
}

impl UpdateMemoryDictionaryClosure<AggregateOfImplSimd128, tuple_2_2<*const CopyableAny, *const CopyableAny>> {
    #[inline]
    pub unsafe fn call_simd128(this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>) {
        Domain::<Simd128>::update_memory_dictionary_2::<
            ArbitrarySimdClosure,
            ArbitrarySimdClosure_2,
            AggregateOfImplI32ArbitraryImpl,
            TupleArray<array<i32, 4>>,
            TupleAggregateOfImpl<AggregateOfImplI32ArbitraryImpl>,
        >(
            get_mut_simd128_0(&raw mut (*(*this).this_).inner),
            get_mut_0_3::<CopyableAny, CopyableAny>((*this).bound),
            *(*this).cmp_tables,
        );
        Domain::<Simd128>::update_memory_dictionary_2::<
            ArbitrarySimdClosure,
            ArbitrarySimdClosure_2,
            AggregateOfImplI32ArbitraryImpl,
            TupleArray<array<i32, 4>>,
            TupleAggregateOfImpl<AggregateOfImplI32ArbitraryImpl>,
        >(
            get_mut_simd128_1(&raw mut (*(*this).this_).inner),
            get_mut_1_3::<CopyableAny, CopyableAny>((*this).bound),
            *(*this).cmp_tables,
        );
    }
}

impl UpdateMemoryDictionaryClosureSimd128 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) {
        Domain::<Simd128>::update_memory_dictionary_2::<
            ArbitrarySimdClosure,
            ArbitrarySimdClosure_2,
            AggregateOfImplI32ArbitraryImpl,
            TupleArray<array<i32, 4>>,
            TupleAggregateOfImpl<AggregateOfImplI32ArbitraryImpl>,
        >(
            get_mut_0::<Domain<Simd128>, Domain<Simd128>, Domain<Simd128>>(&raw mut (*(*this).this_).inner),
            get_mut_0_4::<*const CopyableAny, *const CopyableAny, *const CopyableAny>((*this).bound),
            *(*this).cmp_tables,
        );
        Domain::<Simd128>::update_memory_dictionary_2::<
            ArbitrarySimdClosure,
            ArbitrarySimdClosure_2,
            AggregateOfImplI32ArbitraryImpl,
            TupleArray<array<i32, 4>>,
            TupleAggregateOfImpl<AggregateOfImplI32ArbitraryImpl>,
        >(
            get_mut_1::<Domain<Simd128>, Domain<Simd128>, Domain<Simd128>>(&raw mut (*(*this).this_).inner),
            get_mut_1_4::<*const CopyableAny, *const CopyableAny, *const CopyableAny>((*this).bound),
            *(*this).cmp_tables,
        );
        Domain::<Simd128>::update_memory_dictionary_2::<
            ArbitrarySimdClosure,
            ArbitrarySimdClosure_2,
            AggregateOfImplI32ArbitraryImpl,
            TupleArray<array<i32, 4>>,
            TupleAggregateOfImpl<AggregateOfImplI32ArbitraryImpl>,
        >(
            get_mut_2_2::<Domain<Simd128>, Domain<Simd128>, Domain<Simd128>>(&raw mut (*(*this).this_).inner),
            get_mut_2_3::<*const CopyableAny, *const CopyableAny, *const CopyableAny>((*this).bound),
            *(*this).cmp_tables,
        );
    }
}

impl UpdateMemoryDictionaryClosure<AggregateOfImplU8SequenceContainerOfImplBool, TupleI32I32> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
        i_4: integral_constant<usize>,
    ) {
        ArbitraryImpl::<i32>::update_memory_dictionary(
            get_mut_0_tuple_2::<ArbitraryImpl<i32>, ArbitraryImpl<i32>, SequenceContainerOfImplU8, ArbitraryImplBool>(
                &raw mut (*(*this).this_).inner,
            ),
            get_mut_0_tuple_3::<*const i32, *const i32, *const vector<u8, allocator<u8>>, *const bool>((*this).bound),
            *(*this).cmp_tables,
        );
        ArbitraryImpl::<i32>::update_memory_dictionary(
            get_mut_1_tuple_2::<ArbitraryImpl<i32>, ArbitraryImpl<i32>, SequenceContainerOfImplU8, ArbitraryImplBool>(
                &raw mut (*(*this).this_).inner,
            ),
            get_mut_1_tuple_3::<*const i32, *const i32, *const vector<u8, allocator<u8>>, *const bool>((*this).bound),
            *(*this).cmp_tables,
        );
        ContainerOfImplBaseU8::update_memory_dictionary(
            get_mut_tuple_ref::<
                ArbitraryImpl<i32>,
                ArbitraryImpl<i32>,
                SequenceContainerOfImplU8,
                ArbitraryImplBool,
                SequenceContainerOfImplU8,
                2,
                224,
            >(&raw mut (*(*this).this_).inner) as *mut ContainerOfImplBaseU8,
            get_mut_2_tuple_2::<*const i32, *const i32, *const vector<u8, allocator<u8>>, *const bool>((*this).bound),
            *(*this).cmp_tables,
        );
    }
}

impl UpdateMemoryDictionaryClosure<AggregateOfImplU8SequenceContainerOfImplI32, TupleI32I32_2> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) {
        ArbitraryImpl::<i32>::update_memory_dictionary(
            get_mut_0_2::<ArbitraryImpl<i32>, ArbitraryImpl<i32>, SequenceContainerOfImplU8>(
                &raw mut (*(*this).this_).inner,
            ),
            get_mut_0_4::<*const i32, *const i32, *const vector<u8, allocator<u8>>>((*this).bound),
            *(*this).cmp_tables,
        );
        ArbitraryImpl::<i32>::update_memory_dictionary(
            get_mut_1_2::<ArbitraryImpl<i32>, ArbitraryImpl<i32>, SequenceContainerOfImplU8>(
                &raw mut (*(*this).this_).inner,
            ),
            get_mut_1_4::<*const i32, *const i32, *const vector<u8, allocator<u8>>>((*this).bound),
            *(*this).cmp_tables,
        );
        ContainerOfImplBaseU8::update_memory_dictionary(
            get_mut_2::<ArbitraryImpl<i32>, ArbitraryImpl<i32>, SequenceContainerOfImplU8, 2, 224>(
                &raw mut (*(*this).this_).inner,
            ) as *mut ContainerOfImplBaseU8,
            get_mut_2_3::<*const i32, *const i32, *const vector<u8, allocator<u8>>>((*this).bound),
            *(*this).cmp_tables,
        );
    }
}

impl UpdateMemoryDictionaryClosure<AggregateOfImplI32InRangeImplSimd128, TupleCopyableAnyTuple> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
        i_4: integral_constant<usize>,
    ) {
        AggregateOfImplSimd128DomainSimd128Domain::update_memory_dictionary::<
            CopyableAny,
            CopyableAny,
            CopyableAny,
            CopyableAny,
            0,
        >(
            get_mut_0_tuple_2::<
                AggregateOfImplSimd128DomainSimd128Domain,
                Domain<FuzzExtMulPairwiseTree>,
                InRangeImpl<i32>,
                ArbitraryImplBool,
            >(&raw mut (*(*this).this_).inner),
            get_mut_0_tuple_3::<
                *const tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>,
                *const CopyableAny,
                *const i32,
                *const bool,
            >((*this).bound),
            *(*this).cmp_tables,
        );
        Domain::<FuzzExtMulPairwiseTree>::update_memory_dictionary(
            get_mut_1_tuple_2::<
                AggregateOfImplSimd128DomainSimd128Domain,
                Domain<FuzzExtMulPairwiseTree>,
                InRangeImpl<i32>,
                ArbitraryImplBool,
            >(&raw mut (*(*this).this_).inner),
            get_mut_1_tuple_3::<
                *const tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>,
                *const CopyableAny,
                *const i32,
                *const bool,
            >((*this).bound),
            *(*this).cmp_tables,
        );
        InRangeImpl::<i32>::update_memory_dictionary_2(
            get_mut_tuple_ref::<
                AggregateOfImplSimd128DomainSimd128Domain,
                Domain<FuzzExtMulPairwiseTree>,
                InRangeImpl<i32>,
                ArbitraryImplBool,
                InRangeImpl<i32>,
                2,
                96,
            >(&raw mut (*(*this).this_).inner),
            get_mut_2_tuple_2::<
                *const tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>,
                *const CopyableAny,
                *const i32,
                *const bool,
            >((*this).bound),
            *(*this).cmp_tables,
        );
    }
}

impl
    UpdateMemoryDictionaryClosure<
        AggregateOfImplStringStringSequenceContainerOfImpl,
        tuple_2_2<*const string, *const string>,
    >
{
    #[inline]
    pub unsafe fn call_string(this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>) {
        ContainerOfImplBaseI8Allocator::update_memory_dictionary(
            get_mut_sequence_container_of_impl_0::<
                string,
                InRangeImpl<i8>,
                string,
                ContainerDictionary<string>,
                optional_2<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>,
            >(&raw mut (*(*this).this_).inner) as *mut ContainerOfImplBaseI8Allocator,
            get_mut_0_3::<string, string>((*this).bound),
            *(*this).cmp_tables,
        );
        ContainerOfImplBaseI8Allocator::update_memory_dictionary(
            get_mut_sequence_container_of_impl_1::<
                string,
                InRangeImpl<i8>,
                string,
                ContainerDictionary<string>,
                optional_2<DictionaryEntry<string>, OptionalMoveBaseStringDictionaryEntry>,
            >(&raw mut (*(*this).this_).inner) as *mut ContainerOfImplBaseI8Allocator,
            get_mut_1_3::<string, string>((*this).bound),
            *(*this).cmp_tables,
        );
    }
}

impl UpdateMemoryDictionaryClosure<AggregateOfImplStringStringBasicString, tuple_1<*const string>> {
    #[inline]
    pub unsafe fn call_no(this: *const Self, i: integral_constant<usize>) {
        ContainerOfImplBaseI8CharTraits::update_memory_dictionary(
            get_mut_string_arbitrary_impl(&raw mut (*(*this).this_).inner) as *mut ContainerOfImplBaseI8CharTraits,
            get_mut_tuple_ref_2::<string>((*this).bound),
            *(*this).cmp_tables,
        );
    }
}

impl
    UpdateMemoryDictionaryClosure<AggregateOfImplI32InRangeImplWasmOpcode, TupleElementOfImplCorpusTypeCopyableAnyTuple>
{
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
        i_4: integral_constant<usize>,
    ) {
        AggregateOfImplSimd128DomainSimd128::update_memory_dictionary(
            get_mut_1_tuple_2::<
                ElementOfImplWasmOpcode,
                AggregateOfImplSimd128DomainSimd128,
                InRangeImpl<i32>,
                ArbitraryImplBool,
            >(&raw mut (*(*this).this_).inner),
            get_mut_1_tuple_3::<
                *const ElementOfImplCorpusType,
                *const tuple<CopyableAny, CopyableAny, CopyableAny>,
                *const i32,
                *const bool,
            >((*this).bound),
            *(*this).cmp_tables,
        );
        InRangeImpl::<i32>::update_memory_dictionary_2(
            get_mut_tuple_ref::<
                ElementOfImplWasmOpcode,
                AggregateOfImplSimd128DomainSimd128,
                InRangeImpl<i32>,
                ArbitraryImplBool,
                InRangeImpl<i32>,
                2,
                160,
            >(&raw mut (*(*this).this_).inner),
            get_mut_2_tuple_2::<
                *const ElementOfImplCorpusType,
                *const tuple<CopyableAny, CopyableAny, CopyableAny>,
                *const i32,
                *const bool,
            >((*this).bound),
            *(*this).cmp_tables,
        );
    }
}

impl
    UpdateMemoryDictionaryClosure<
        AggregateOfImplWasmOpcodeElementOfImplSimd128,
        TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8,
    >
{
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
        i_10: integral_constant<usize>,
        i_11: integral_constant<usize>,
        i_12: integral_constant<usize>,
    ) {
        AggregateOfImplSimd128DomainSimd128Domain::update_memory_dictionary::<
            CopyableAny,
            CopyableAny,
            CopyableAny,
            CopyableAny,
            0,
        >(
            get_mut::<
                ElementOfImplWasmOpcode,
                AggregateOfImplSimd128DomainSimd128Domain,
                AggregateOfImplU8InRangeImplU8,
                InRangeImpl<i32>,
                ArbitraryImplBool,
                AggregateOfImplSimd128DomainSimd128Domain,
                3,
                240,
            >(&raw mut (*(*this).this_).inner),
            get_mut_5::<
                *const ElementOfImplCorpusType,
                *const tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>,
                *const array<u8, 16>,
                *const i32,
                *const bool,
                *const tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>,
                3,
                24,
            >((*this).bound),
            *(*this).cmp_tables,
        );
        AggregateOfImplU8InRangeImplU8::update_memory_dictionary(
            get_mut::<
                ElementOfImplWasmOpcode,
                AggregateOfImplSimd128DomainSimd128Domain,
                AggregateOfImplU8InRangeImplU8,
                InRangeImpl<i32>,
                ArbitraryImplBool,
                AggregateOfImplU8InRangeImplU8,
                4,
                328,
            >(&raw mut (*(*this).this_).inner),
            get_mut_5::<
                *const ElementOfImplCorpusType,
                *const tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>,
                *const array<u8, 16>,
                *const i32,
                *const bool,
                *const array<u8, 16>,
                4,
                32,
            >((*this).bound),
            *(*this).cmp_tables,
        );
        AggregateOfImplU8InRangeImplU8::update_memory_dictionary(
            get_mut::<
                ElementOfImplWasmOpcode,
                AggregateOfImplSimd128DomainSimd128Domain,
                AggregateOfImplU8InRangeImplU8,
                InRangeImpl<i32>,
                ArbitraryImplBool,
                AggregateOfImplU8InRangeImplU8,
                5,
                2560,
            >(&raw mut (*(*this).this_).inner),
            get_mut_5::<
                *const ElementOfImplCorpusType,
                *const tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>,
                *const array<u8, 16>,
                *const i32,
                *const bool,
                *const array<u8, 16>,
                5,
                40,
            >((*this).bound),
            *(*this).cmp_tables,
        );
        AggregateOfImplU8InRangeImplU8::update_memory_dictionary(
            get_mut::<
                ElementOfImplWasmOpcode,
                AggregateOfImplSimd128DomainSimd128Domain,
                AggregateOfImplU8InRangeImplU8,
                InRangeImpl<i32>,
                ArbitraryImplBool,
                AggregateOfImplU8InRangeImplU8,
                6,
                4792,
            >(&raw mut (*(*this).this_).inner),
            get_mut_5::<
                *const ElementOfImplCorpusType,
                *const tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>,
                *const array<u8, 16>,
                *const i32,
                *const bool,
                *const array<u8, 16>,
                6,
                48,
            >((*this).bound),
            *(*this).cmp_tables,
        );
        AggregateOfImplU8InRangeImplU8::update_memory_dictionary(
            get_mut::<
                ElementOfImplWasmOpcode,
                AggregateOfImplSimd128DomainSimd128Domain,
                AggregateOfImplU8InRangeImplU8,
                InRangeImpl<i32>,
                ArbitraryImplBool,
                AggregateOfImplU8InRangeImplU8,
                7,
                7024,
            >(&raw mut (*(*this).this_).inner),
            get_mut_5::<
                *const ElementOfImplCorpusType,
                *const tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>,
                *const array<u8, 16>,
                *const i32,
                *const bool,
                *const array<u8, 16>,
                7,
                56,
            >((*this).bound),
            *(*this).cmp_tables,
        );
        AggregateOfImplU8InRangeImplU8::update_memory_dictionary(
            get_mut::<
                ElementOfImplWasmOpcode,
                AggregateOfImplSimd128DomainSimd128Domain,
                AggregateOfImplU8InRangeImplU8,
                InRangeImpl<i32>,
                ArbitraryImplBool,
                AggregateOfImplU8InRangeImplU8,
                8,
                9256,
            >(&raw mut (*(*this).this_).inner),
            get_mut_5::<
                *const ElementOfImplCorpusType,
                *const tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>,
                *const array<u8, 16>,
                *const i32,
                *const bool,
                *const array<u8, 16>,
                8,
                64,
            >((*this).bound),
            *(*this).cmp_tables,
        );
        AggregateOfImplU8InRangeImplU8::update_memory_dictionary(
            get_mut::<
                ElementOfImplWasmOpcode,
                AggregateOfImplSimd128DomainSimd128Domain,
                AggregateOfImplU8InRangeImplU8,
                InRangeImpl<i32>,
                ArbitraryImplBool,
                AggregateOfImplU8InRangeImplU8,
                9,
                11488,
            >(&raw mut (*(*this).this_).inner),
            get_mut_5::<
                *const ElementOfImplCorpusType,
                *const tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>,
                *const array<u8, 16>,
                *const i32,
                *const bool,
                *const array<u8, 16>,
                9,
                72,
            >((*this).bound),
            *(*this).cmp_tables,
        );
        InRangeImpl::<i32>::update_memory_dictionary_2(
            get_mut::<
                ElementOfImplWasmOpcode,
                AggregateOfImplSimd128DomainSimd128Domain,
                AggregateOfImplU8InRangeImplU8,
                InRangeImpl<i32>,
                ArbitraryImplBool,
                InRangeImpl<i32>,
                10,
                13720,
            >(&raw mut (*(*this).this_).inner),
            get_mut_5::<
                *const ElementOfImplCorpusType,
                *const tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>,
                *const array<u8, 16>,
                *const i32,
                *const bool,
                *const i32,
                10,
                80,
            >((*this).bound),
            *(*this).cmp_tables,
        );
    }
}

impl
    UpdateMemoryDictionaryClosure<
        AggregateOfImplWasmOpcodeElementOfImplWasmOpcode,
        TupleElementOfImplCorpusTypeElementOfImplCorpusType,
    >
{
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
        AggregateOfImplSimd128::update_memory_dictionary_simd128(
            get_mut_4::<
                ElementOfImplWasmOpcode,
                AggregateOfImplSimd128,
                OneOfImplI32,
                InRangeImpl<u8>,
                InRangeImpl<i32>,
                ArbitraryImplBool,
                AggregateOfImplSimd128,
                4,
                320,
            >(&raw mut (*(*this).this_).inner),
            get_mut_6::<
                *const ElementOfImplCorpusType,
                *const TupleCopyableAnyCopyableAny,
                *const variant_2<__traits_2<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>,
                *const u8,
                *const i32,
                *const bool,
                *const TupleCopyableAnyCopyableAny,
                4,
                32,
            >((*this).bound),
            *(*this).cmp_tables,
        );
        InRangeImpl::<u8>::update_memory_dictionary(
            get_mut_4::<
                ElementOfImplWasmOpcode,
                AggregateOfImplSimd128,
                OneOfImplI32,
                InRangeImpl<u8>,
                InRangeImpl<i32>,
                ArbitraryImplBool,
                InRangeImpl<u8>,
                6,
                640,
            >(&raw mut (*(*this).this_).inner),
            get_mut_6::<
                *const ElementOfImplCorpusType,
                *const TupleCopyableAnyCopyableAny,
                *const variant_2<__traits_2<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>,
                *const u8,
                *const i32,
                *const bool,
                *const u8,
                6,
                48,
            >((*this).bound),
            *(*this).cmp_tables,
        );
        InRangeImpl::<i32>::update_memory_dictionary_2(
            get_mut_4::<
                ElementOfImplWasmOpcode,
                AggregateOfImplSimd128,
                OneOfImplI32,
                InRangeImpl<u8>,
                InRangeImpl<i32>,
                ArbitraryImplBool,
                InRangeImpl<i32>,
                7,
                776,
            >(&raw mut (*(*this).this_).inner),
            get_mut_6::<
                *const ElementOfImplCorpusType,
                *const TupleCopyableAnyCopyableAny,
                *const variant_2<__traits_2<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>,
                *const u8,
                *const i32,
                *const bool,
                *const i32,
                7,
                56,
            >((*this).bound),
            *(*this).cmp_tables,
        );
    }
}

impl UpdateMemoryDictionaryClosure<AggregateOfImplU8InRangeImplSourceModuleSpec, TupleU8List> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
        i_4: integral_constant<usize>,
        i_5: integral_constant<usize>,
    ) {
        InRangeImpl::<u8>::update_memory_dictionary(
            get_mut_8::<
                SequenceContainerOfImplEdgeSpec,
                ElementOfImpl<DefaultExportKind>,
                InRangeImpl<u8>,
                AggregateOfImplU8ArbitraryImpl,
                SequenceContainerOfImplStmtSpec,
                InRangeImpl<u8>,
                2,
                464,
            >(&raw mut (*(*this).this_).inner),
            get_mut_2_5::<
                *const list<TupleU8ElementOfImplCorpusType, allocator<TupleU8ElementOfImplCorpusType>>,
                *const ElementOfImplCorpusType,
                *const u8,
                *const tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>,
                *const ListElementOfImplCorpusType,
            >((*this).bound),
            *(*this).cmp_tables,
        );
        AggregateOfImplU8ArbitraryImpl::update_memory_dictionary(
            get_mut_8::<
                SequenceContainerOfImplEdgeSpec,
                ElementOfImpl<DefaultExportKind>,
                InRangeImpl<u8>,
                AggregateOfImplU8ArbitraryImpl,
                SequenceContainerOfImplStmtSpec,
                AggregateOfImplU8ArbitraryImpl,
                3,
                600,
            >(&raw mut (*(*this).this_).inner),
            get_mut_3_3::<
                *const list<TupleU8ElementOfImplCorpusType, allocator<TupleU8ElementOfImplCorpusType>>,
                *const ElementOfImplCorpusType,
                *const u8,
                *const tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>,
                *const ListElementOfImplCorpusType,
            >((*this).bound),
            *(*this).cmp_tables,
        );
    }
}

impl UpdateMemoryDictionaryClosureThenSettleKind {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) {
        ArbitraryImpl::<u8>::update_memory_dictionary(
            get_mut_2::<ElementOfImpl<ThenSettleKind>, ElementOfImpl<OpKind>, ArbitraryImpl<u8>, 2, 160>(
                &raw mut (*(*this).this_).inner,
            ),
            get_mut_2_3::<*const ElementOfImplCorpusType, *const ElementOfImplCorpusType, *const u8>((*this).bound),
            *(*this).cmp_tables,
        );
    }
}

impl AggregateOfImplStringValue {
    #[inline]
    pub unsafe fn get_printer(this: *const Self) -> AggregatePrinter<Self, TupleStringArbitraryImplValue> {
        AggregatePrinter::<Self, TupleStringArbitraryImplValue> {
            domain: this,
            inner: &raw const (*this).inner,
            type_name: get_type_name_if_user_defined_string_pair(),
        }
    }
}

impl AggregateOfImplI32Set {
    #[inline]
    pub unsafe fn get_printer(this: *const Self) -> AggregatePrinter<Self, TupleI32SetAssociativeContainerOfImpl> {
        AggregatePrinter::<Self, TupleI32SetAssociativeContainerOfImpl> {
            domain: this,
            inner: &raw const (*this).inner,
            type_name: get_type_name_if_user_defined_i32_set(),
        }
    }
}

impl AggregateOfImplI32Vector {
    #[inline]
    pub unsafe fn get_printer(this: *const Self) -> AggregatePrinter<Self, TupleI32VectorSequenceContainerOfImpl> {
        AggregatePrinter::<Self, TupleI32VectorSequenceContainerOfImpl> {
            domain: this,
            inner: &raw const (*this).inner,
            type_name: get_type_name_if_user_defined_i32_vector(),
        }
    }
}

impl AggregateOfImplModule {
    #[inline]
    pub unsafe fn get_printer(this: *const Self) -> AggregatePrinter<Self, TupleVector<SequenceContainerOfImplModule>> {
        AggregatePrinter::<Self, TupleVector<SequenceContainerOfImplModule>> {
            domain: this,
            inner: &raw const (*this).inner,
            type_name: get_type_name_if_user_defined_module_vector(),
        }
    }

    #[inline]
    pub unsafe fn get_value_module(
        ret: *mut TupleModule,
        this: *const Self,
        value: *const TupleList<list<CopyableAny, allocator<CopyableAny>>>,
    ) {
        apply_index_get_value_closure_2(ret, AggregateOfImplGetValueClosureModule { this_: this, value });
    }

    #[inline]
    pub unsafe fn serialize_corpus_module(
        ret: *mut IRObject,
        this: *const Self,
        v: *const TupleList<list<CopyableAny, allocator<CopyableAny>>>,
    ) {
        serialize_with_domain_tuple_module(ret, &raw const (*this).inner, v);
    }
}

impl AggregateOfImplDriverActionKind {
    #[inline]
    pub unsafe fn get_printer(this: *const Self) -> AggregatePrinterDriverActionSpec {
        AggregatePrinterDriverActionSpec {
            domain: this,
            inner: &raw const (*this).inner,
            type_name: get_type_name_if_user_defined_driver_action_spec(),
        }
    }
}

impl AggregateOfImplU8 {
    #[inline]
    pub unsafe fn get_printer(this: *const Self) -> AggregatePrinter<Self, TupleU8ArbitraryImpl> {
        AggregatePrinter::<Self, TupleU8ArbitraryImpl> {
            domain: this,
            inner: &raw const (*this).inner,
            type_name: get_type_name_if_user_defined_edge_spec(),
        }
    }

    #[inline]
    pub unsafe fn parse_corpus_edge_spec(this: *const Self, obj: *const IRObject) -> OptionalU8Tuple {
        parse_with_domain_tuple_edge_kind(&raw const (*this).inner, obj, 0)
    }

    #[inline]
    pub unsafe fn validate_corpus_value_edge_spec(
        ret: *mut Status,
        this: *const Self,
        corpus_value: *const TupleU8ElementOfImplCorpusType,
    ) {
        ok_status(ret);
        let _result = rt::guard(ret);
        apply_index_validate_corpus_value_closure_2_4(AggregateOfImplValidateCorpusValueClosure::<
            Self,
            TupleU8ElementOfImplCorpusType,
        > {
            result: ret,
            this_: this,
            corpus_value,
        });
        core::mem::forget(_result);
    }
}

impl AggregateOfImplValType {
    #[inline]
    pub unsafe fn get_printer(
        this: *const Self,
    ) -> AggregatePrinter<Self, TupleSequenceContainerOfImpl<SequenceContainerOfImplConstructorOfClosureValType>> {
        AggregatePrinter::<Self, TupleSequenceContainerOfImpl<SequenceContainerOfImplConstructorOfClosureValType>> {
            domain: this,
            inner: &raw const (*this).inner,
            type_name: get_type_name_if_user_defined_function_type(),
        }
    }
}

impl AggregateOfImplRecursionGroup {
    #[inline]
    pub unsafe fn get_printer(
        this: *const Self,
    ) -> AggregatePrinter<Self, TupleVector<SequenceContainerOfImplRecursionGroup>> {
        AggregatePrinter::<Self, TupleVector<SequenceContainerOfImplRecursionGroup>> {
            domain: this,
            inner: &raw const (*this).inner,
            type_name: get_type_name_if_user_defined_module(),
        }
    }
}

impl AggregateOfImplSubType {
    #[inline]
    pub unsafe fn get_printer(this: *const Self) -> AggregatePrinter<Self, TupleSubTypeSequenceContainerOfImpl> {
        AggregatePrinter::<Self, TupleSubTypeSequenceContainerOfImpl> {
            domain: this,
            inner: &raw const (*this).inner,
            type_name: get_type_name_if_user_defined_recursion_group(),
        }
    }

    #[inline]
    pub unsafe fn validate_corpus_value_recursion_group(
        ret: *mut Status,
        this: *const Self,
        corpus_value: *const TupleVariant,
    ) {
        ok_status(ret);
        let _result = rt::guard(ret);
        apply_index_validate_corpus_value_closure_2_5(
            AggregateOfImplValidateCorpusValueClosure::<Self, TupleVariant> { result: ret, this_: this, corpus_value },
        );
        core::mem::forget(_result);
    }
}

impl AggregateOfImplGetValueClosure<AggregateOfImplSimd128, TupleCopyableAnyCopyableAny> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
    ) -> array<Simd128, 2> {
        array::<Simd128, 2> {
            __elems: [
                Domain::<Simd128>::get_value::<ReversibleMapImplArbitrarySimdClosure>(
                    get_copy_simd128_0(&raw const (*(*this).this_).inner),
                    get_copy_copyable_any_copyable_any_0((*this).value),
                ),
                Domain::<Simd128>::get_value::<ReversibleMapImplArbitrarySimdClosure>(
                    get_copy_simd128_1(&raw const (*(*this).this_).inner),
                    get_copy_copyable_any_copyable_any_1((*this).value),
                ),
            ],
        }
    }
}

impl AggregateOfImplGetValueClosureSimd128 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) -> array<Simd128, 3> {
        array::<Simd128, 3> {
            __elems: [
                Domain::<Simd128>::get_value::<ReversibleMapImplArbitrarySimdClosure>(
                    get_copy_0_tuple::<Domain<Simd128>, Domain<Simd128>, Domain<Simd128>>(
                        &raw const (*(*this).this_).inner,
                    ),
                    get_copy_0_tuple::<CopyableAny, CopyableAny, CopyableAny>((*this).value),
                ),
                Domain::<Simd128>::get_value::<ReversibleMapImplArbitrarySimdClosure>(
                    get_copy_1_tuple::<Domain<Simd128>, Domain<Simd128>, Domain<Simd128>>(
                        &raw const (*(*this).this_).inner,
                    ),
                    get_copy_1_tuple::<CopyableAny, CopyableAny, CopyableAny>((*this).value),
                ),
                Domain::<Simd128>::get_value::<ReversibleMapImplArbitrarySimdClosure>(
                    get_copy_2_2::<Domain<Simd128>, Domain<Simd128>, Domain<Simd128>>(
                        &raw const (*(*this).this_).inner,
                    ),
                    get_copy_2_2::<CopyableAny, CopyableAny, CopyableAny>((*this).value),
                ),
            ],
        }
    }
}

impl AggregateOfImplGetValueClosure4 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
        i_4: integral_constant<usize>,
    ) -> array<Simd128, 4> {
        array::<Simd128, 4> {
            __elems: [
                Domain::<Simd128>::get_value::<ReversibleMapImplArbitrarySimdClosure>(
                    get_copy_0_3::<Domain<Simd128>, Domain<Simd128>, Domain<Simd128>, Domain<Simd128>>(
                        &raw const (*(*this).this_).inner,
                    ),
                    get_copy_0_3::<CopyableAny, CopyableAny, CopyableAny, CopyableAny>((*this).value),
                ),
                Domain::<Simd128>::get_value::<ReversibleMapImplArbitrarySimdClosure>(
                    get_copy_1_3::<Domain<Simd128>, Domain<Simd128>, Domain<Simd128>, Domain<Simd128>>(
                        &raw const (*(*this).this_).inner,
                    ),
                    get_copy_1_3::<CopyableAny, CopyableAny, CopyableAny, CopyableAny>((*this).value),
                ),
                Domain::<Simd128>::get_value::<ReversibleMapImplArbitrarySimdClosure>(
                    get_copy_2_tuple::<Domain<Simd128>, Domain<Simd128>, Domain<Simd128>, Domain<Simd128>>(
                        &raw const (*(*this).this_).inner,
                    ),
                    get_copy_2_tuple::<CopyableAny, CopyableAny, CopyableAny, CopyableAny>((*this).value),
                ),
                Domain::<Simd128>::get_value::<ReversibleMapImplArbitrarySimdClosure>(
                    get_copy_3_2::<Domain<Simd128>, Domain<Simd128>, Domain<Simd128>, Domain<Simd128>>(
                        &raw const (*(*this).this_).inner,
                    ),
                    get_copy_3_2::<CopyableAny, CopyableAny, CopyableAny, CopyableAny>((*this).value),
                ),
            ],
        }
    }
}

impl AggregateOfImplGetValueClosure<AggregateOfImplStringValue, TupleStringBasicStringCopyableAny> {
    #[inline]
    pub unsafe fn call(
        ret: *mut pair<string, Value>,
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
    ) {
        {
            rt::temp!(t, string);
            rt::temp!(t_2, Value);
            ContainerOfImplBaseI8CharTraits::get_value(
                t.p(),
                get_copy_value_0(&raw const (*(*this).this_).inner) as *const ContainerOfImplBaseI8CharTraits,
                get_copy_copyable_any_string_0((*this).value),
            );
            pair::<string, Value>::construct_with_u1_string_basic_string(ret, t.live(), {
                Domain::<Value>::get_value_copyable_any(
                    t_2.p(),
                    get_copy_value_1(&raw const (*(*this).this_).inner),
                    get_copy_copyable_any_string_1((*this).value),
                );
                t_2.live()
            });
        }
    }
}

impl AggregateOfImplGetValueClosure<AggregateOfImplI32InRangeImplSimd128, TupleCopyableAnyTupleCopyableAny> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
        i_4: integral_constant<usize>,
    ) -> TupleSimd128ArraySimd128 {
        TupleSimd128ArraySimd128::with_4_u_fuzz_ext_mul_pairwise_tree(
            &mut AggregateOfImplSimd128DomainSimd128Domain::get_value(
                get_copy_0_4::<
                    AggregateOfImplSimd128DomainSimd128Domain,
                    Domain<FuzzExtMulPairwiseTree>,
                    InRangeImpl<i32>,
                    ArbitraryImplBool,
                >(&raw const (*(*this).this_).inner),
                get_copy_0_4::<tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>, CopyableAny, i32, bool>(
                    (*this).value,
                ),
            ),
            &mut Domain::<FuzzExtMulPairwiseTree>::get_value_copyable_any_2(
                get_copy_1_4::<
                    AggregateOfImplSimd128DomainSimd128Domain,
                    Domain<FuzzExtMulPairwiseTree>,
                    InRangeImpl<i32>,
                    ArbitraryImplBool,
                >(&raw const (*(*this).this_).inner),
                get_copy_1_4::<tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>, CopyableAny, i32, bool>(
                    (*this).value,
                ),
            ),
            DomainBaseI32InRangeImpl::get_value(
                get_copy_2::<
                    AggregateOfImplSimd128DomainSimd128Domain,
                    Domain<FuzzExtMulPairwiseTree>,
                    InRangeImpl<i32>,
                    ArbitraryImplBool,
                    InRangeImpl<i32>,
                    2,
                    96,
                >(&raw const (*(*this).this_).inner) as *const DomainBaseI32InRangeImpl,
                *get_copy_2::<
                    tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>,
                    CopyableAny,
                    i32,
                    bool,
                    i32,
                    2,
                    80,
                >((*this).value),
            ),
            DomainBaseBoolArbitraryImpl::get_value(
                get_copy_2::<
                    AggregateOfImplSimd128DomainSimd128Domain,
                    Domain<FuzzExtMulPairwiseTree>,
                    InRangeImpl<i32>,
                    ArbitraryImplBool,
                    ArbitraryImplBool,
                    3,
                    232,
                >(&raw const (*(*this).this_).inner) as *const DomainBaseBoolArbitraryImpl,
                *get_copy_2::<
                    tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>,
                    CopyableAny,
                    i32,
                    bool,
                    bool,
                    3,
                    84,
                >((*this).value),
            ),
        )
    }
}

impl AggregateOfImplGetValueClosureI32 {
    #[inline]
    pub unsafe fn call(
        ret: *mut TupleI32Set,
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
    ) {
        {
            rt::temp!(t, SetI32Allocator);
            rt::temp!(t_2, SetI32Allocator);
            ContainerOfImplBaseI32Allocator::get_value(
                t.p(),
                get_copy_i32_set_0(&raw const (*(*this).this_).inner) as *const ContainerOfImplBaseI32Allocator,
                get_copy_list_0::<i32>((*this).value),
            );
            TupleI32Set::construct(ret, t.live(), {
                ContainerOfImplBaseI32Allocator::get_value(
                    t_2.p(),
                    get_copy_i32_set_1(&raw const (*(*this).this_).inner) as *const ContainerOfImplBaseI32Allocator,
                    get_copy_list_1::<i32>((*this).value),
                );
                t_2.live()
            });
        }
    }
}

impl AggregateOfImplGetValueClosureModule {
    #[inline]
    pub unsafe fn call_module_vector(ret: *mut TupleModule, this: *const Self, i: integral_constant<usize>) {
        *ret = {
            rt::temp!(t, vector<Module, allocator<Module>>);
            ContainerOfImplBaseModule::get_value_list(
                t.p(),
                get_copy_vector::<Module, Domain<Module>, CopyableAny>(&raw const (*(*this).this_).inner)
                    as *const ContainerOfImplBaseModule,
                get_copy_list_tuple::<CopyableAny>((*this).value),
            );
            TupleModule::new(t.live())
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
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
        i_4: integral_constant<usize>,
    ) -> TupleWasmOpcodeBoolSimd128 {
        TupleWasmOpcodeBoolSimd128::with_4_u_simd128(
            ElementOfImplWasmOpcode::get_value(
                get_copy_0_4::<
                    ElementOfImplWasmOpcode,
                    AggregateOfImplSimd128DomainSimd128,
                    InRangeImpl<i32>,
                    ArbitraryImplBool,
                >(&raw const (*(*this).this_).inner),
                *get_copy_0_3::<ElementOfImplCorpusType, tuple<CopyableAny, CopyableAny, CopyableAny>, i32, bool>(
                    (*this).value,
                ),
            ),
            &mut AggregateOfImplSimd128DomainSimd128::get_value(
                get_copy_1_4::<
                    ElementOfImplWasmOpcode,
                    AggregateOfImplSimd128DomainSimd128,
                    InRangeImpl<i32>,
                    ArbitraryImplBool,
                >(&raw const (*(*this).this_).inner),
                get_copy_1_3::<ElementOfImplCorpusType, tuple<CopyableAny, CopyableAny, CopyableAny>, i32, bool>(
                    (*this).value,
                ),
            ),
            DomainBaseI32InRangeImpl::get_value(
                get_copy_2::<
                    ElementOfImplWasmOpcode,
                    AggregateOfImplSimd128DomainSimd128,
                    InRangeImpl<i32>,
                    ArbitraryImplBool,
                    InRangeImpl<i32>,
                    2,
                    160,
                >(&raw const (*(*this).this_).inner) as *const DomainBaseI32InRangeImpl,
                *get_copy_2_tuple::<ElementOfImplCorpusType, tuple<CopyableAny, CopyableAny, CopyableAny>, i32, bool>(
                    (*this).value,
                ),
            ),
            DomainBaseBoolArbitraryImpl::get_value(
                get_copy_2::<
                    ElementOfImplWasmOpcode,
                    AggregateOfImplSimd128DomainSimd128,
                    InRangeImpl<i32>,
                    ArbitraryImplBool,
                    ArbitraryImplBool,
                    3,
                    296,
                >(&raw const (*(*this).this_).inner) as *const DomainBaseBoolArbitraryImpl,
                *get_copy_3_2::<ElementOfImplCorpusType, tuple<CopyableAny, CopyableAny, CopyableAny>, i32, bool>(
                    (*this).value,
                ),
            ),
        )
    }
}

impl AggregateOfImplGetValueClosureFloat32 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) -> tuple<WasmOpcode, Float32, Float32> {
        tuple::<WasmOpcode, Float32, Float32>::with_3_u(
            ElementOfImplWasmOpcode::get_value(
                get_copy_0_tuple_2::<ElementOfImplWasmOpcode, Domain<Float32>, Domain<Float32>>(
                    &raw const (*(*this).this_).inner,
                ),
                *get_copy_0_tuple::<ElementOfImplCorpusType, CopyableAny, CopyableAny>((*this).value),
            ),
            Domain::<Float32>::get_value::<ReversibleMapImplArbitraryFloat32Closure>(
                get_copy_1_tuple_2::<ElementOfImplWasmOpcode, Domain<Float32>, Domain<Float32>>(
                    &raw const (*(*this).this_).inner,
                ),
                get_copy_1_tuple::<ElementOfImplCorpusType, CopyableAny, CopyableAny>((*this).value),
            ),
            Domain::<Float32>::get_value::<ReversibleMapImplArbitraryFloat32Closure>(
                get_copy_2_3::<ElementOfImplWasmOpcode, Domain<Float32>, Domain<Float32>, 88>(
                    &raw const (*(*this).this_).inner,
                ),
                get_copy_2_2::<ElementOfImplCorpusType, CopyableAny, CopyableAny>((*this).value),
            ),
        )
    }
}

impl AggregateOfImplGetValueClosure<AggregateOfImplWasmOpcode, TupleElementOfImplCorpusTypeCopyableAny> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
    ) -> TupleWasmOpcode {
        TupleWasmOpcode::new(
            ElementOfImplWasmOpcode::get_value(
                get_copy_float32_domain_0(&raw const (*(*this).this_).inner),
                *get_copy_copyable_any_element_of_impl_corpus_type_0((*this).value),
            ),
            Domain::<Float32>::get_value::<ReversibleMapImplArbitraryFloat32Closure>(
                get_copy_float32_domain_1(&raw const (*(*this).this_).inner),
                get_copy_copyable_any_element_of_impl_corpus_type_1((*this).value),
            ),
        )
    }
}

impl AggregateOfImplGetValueClosureWasmOpcode {
    #[inline]
    pub unsafe fn call(
        ret: *mut TupleWasmOpcodeFuzzBinopOpFuzzBinopOp,
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
        i_4: integral_constant<usize>,
    ) {
        *ret = {
            rt::temp!(t, vector<FuzzBinopOp, allocator<FuzzBinopOp>>);
            TupleWasmOpcodeFuzzBinopOpFuzzBinopOp::with_4_u_wasm_opcode(
                ElementOfImplWasmOpcode::get_value(
                    get_copy_0_4::<
                        ElementOfImplWasmOpcode,
                        ElementOfImplWasmOpcode,
                        Domain<Simd128>,
                        FilterImpl<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>,
                    >(&raw const (*(*this).this_).inner),
                    *get_copy_0_3::<ElementOfImplCorpusType, ElementOfImplCorpusType, CopyableAny, CopyableAny>(
                        (*this).value,
                    ),
                ),
                ElementOfImplWasmOpcode::get_value(
                    get_copy_1_4::<
                        ElementOfImplWasmOpcode,
                        ElementOfImplWasmOpcode,
                        Domain<Simd128>,
                        FilterImpl<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>,
                    >(&raw const (*(*this).this_).inner),
                    *get_copy_1_3::<ElementOfImplCorpusType, ElementOfImplCorpusType, CopyableAny, CopyableAny>(
                        (*this).value,
                    ),
                ),
                Domain::<Simd128>::get_value::<ReversibleMapImplArbitrarySimdClosure>(
                    get_copy_2::<
                        ElementOfImplWasmOpcode,
                        ElementOfImplWasmOpcode,
                        Domain<Simd128>,
                        FilterImpl<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>,
                        Domain<Simd128>,
                        2,
                        160,
                    >(&raw const (*(*this).this_).inner),
                    get_copy_2_tuple::<ElementOfImplCorpusType, ElementOfImplCorpusType, CopyableAny, CopyableAny>(
                        (*this).value,
                    ),
                ),
                {
                    FilterImpl::<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>::get_value(
                        t.p(),
                        get_copy_2::<
                            ElementOfImplWasmOpcode,
                            ElementOfImplWasmOpcode,
                            Domain<Simd128>,
                            FilterImpl<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>,
                            FilterImpl<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>,
                            3,
                            168,
                        >(&raw const (*(*this).this_).inner),
                        get_copy_3_2::<ElementOfImplCorpusType, ElementOfImplCorpusType, CopyableAny, CopyableAny>(
                            (*this).value,
                        ),
                    );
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
        i_10: integral_constant<usize>,
        i_11: integral_constant<usize>,
        i_12: integral_constant<usize>,
    ) -> TupleWasmOpcodeSimd128Simd128 {
        let mut t = rt::room!(array<Simd128, 4>);
        {
            rt::local!(
                TupleWasmOpcodeSimd128Simd128,
                v = TupleWasmOpcodeSimd128Simd128::construct_with_12_u::<WasmOpcode, array<u8, 16>, i32, bool>(
                    ElementOfImplWasmOpcode::get_value(
                        get_copy_0_9::<
                            ElementOfImplWasmOpcode,
                            AggregateOfImplSimd128DomainSimd128Domain,
                            AggregateOfImplU8InRangeImplU8,
                            InRangeImpl<i32>,
                            ArbitraryImplBool,
                        >(&raw const (*(*this).this_).inner),
                        *get_copy_0_9::<
                            ElementOfImplCorpusType,
                            tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>,
                            array<u8, 16>,
                            i32,
                            bool,
                        >((*this).value)
                    ),
                    ElementOfImplWasmOpcode::get_value(
                        get_copy_1_9::<
                            ElementOfImplWasmOpcode,
                            AggregateOfImplSimd128DomainSimd128Domain,
                            AggregateOfImplU8InRangeImplU8,
                            InRangeImpl<i32>,
                            ArbitraryImplBool,
                        >(&raw const (*(*this).this_).inner),
                        *get_copy_1_9::<
                            ElementOfImplCorpusType,
                            tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>,
                            array<u8, 16>,
                            i32,
                            bool,
                        >((*this).value)
                    ),
                    ElementOfImplWasmOpcode::get_value(
                        get_copy_3::<
                            ElementOfImplWasmOpcode,
                            AggregateOfImplSimd128DomainSimd128Domain,
                            AggregateOfImplU8InRangeImplU8,
                            InRangeImpl<i32>,
                            ArbitraryImplBool,
                            ElementOfImplWasmOpcode,
                            2,
                            160,
                        >(&raw const (*(*this).this_).inner),
                        *get_copy_3::<
                            ElementOfImplCorpusType,
                            tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>,
                            array<u8, 16>,
                            i32,
                            bool,
                            ElementOfImplCorpusType,
                            2,
                            16,
                        >((*this).value)
                    ),
                    {
                        t = AggregateOfImplSimd128DomainSimd128Domain::get_value(
                            get_copy_3::<
                                ElementOfImplWasmOpcode,
                                AggregateOfImplSimd128DomainSimd128Domain,
                                AggregateOfImplU8InRangeImplU8,
                                InRangeImpl<i32>,
                                ArbitraryImplBool,
                                AggregateOfImplSimd128DomainSimd128Domain,
                                3,
                                240,
                            >(&raw const (*(*this).this_).inner),
                            get_copy_3::<
                                ElementOfImplCorpusType,
                                tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>,
                                array<u8, 16>,
                                i32,
                                bool,
                                tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>,
                                3,
                                24,
                            >((*this).value),
                        );
                        &raw mut t
                    },
                    AggregateOfImplU8InRangeImplU8::get_value(
                        get_copy_3::<
                            ElementOfImplWasmOpcode,
                            AggregateOfImplSimd128DomainSimd128Domain,
                            AggregateOfImplU8InRangeImplU8,
                            InRangeImpl<i32>,
                            ArbitraryImplBool,
                            AggregateOfImplU8InRangeImplU8,
                            4,
                            328,
                        >(&raw const (*(*this).this_).inner),
                        *get_copy_3::<
                            ElementOfImplCorpusType,
                            tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>,
                            array<u8, 16>,
                            i32,
                            bool,
                            array<u8, 16>,
                            4,
                            88,
                        >((*this).value)
                    ),
                    AggregateOfImplU8InRangeImplU8::get_value(
                        get_copy_3::<
                            ElementOfImplWasmOpcode,
                            AggregateOfImplSimd128DomainSimd128Domain,
                            AggregateOfImplU8InRangeImplU8,
                            InRangeImpl<i32>,
                            ArbitraryImplBool,
                            AggregateOfImplU8InRangeImplU8,
                            5,
                            2560,
                        >(&raw const (*(*this).this_).inner),
                        *get_copy_3::<
                            ElementOfImplCorpusType,
                            tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>,
                            array<u8, 16>,
                            i32,
                            bool,
                            array<u8, 16>,
                            5,
                            104,
                        >((*this).value)
                    ),
                    AggregateOfImplU8InRangeImplU8::get_value(
                        get_copy_3::<
                            ElementOfImplWasmOpcode,
                            AggregateOfImplSimd128DomainSimd128Domain,
                            AggregateOfImplU8InRangeImplU8,
                            InRangeImpl<i32>,
                            ArbitraryImplBool,
                            AggregateOfImplU8InRangeImplU8,
                            6,
                            4792,
                        >(&raw const (*(*this).this_).inner),
                        *get_copy_3::<
                            ElementOfImplCorpusType,
                            tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>,
                            array<u8, 16>,
                            i32,
                            bool,
                            array<u8, 16>,
                            6,
                            120,
                        >((*this).value)
                    ),
                    AggregateOfImplU8InRangeImplU8::get_value(
                        get_copy_3::<
                            ElementOfImplWasmOpcode,
                            AggregateOfImplSimd128DomainSimd128Domain,
                            AggregateOfImplU8InRangeImplU8,
                            InRangeImpl<i32>,
                            ArbitraryImplBool,
                            AggregateOfImplU8InRangeImplU8,
                            7,
                            7024,
                        >(&raw const (*(*this).this_).inner),
                        *get_copy_3::<
                            ElementOfImplCorpusType,
                            tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>,
                            array<u8, 16>,
                            i32,
                            bool,
                            array<u8, 16>,
                            7,
                            136,
                        >((*this).value)
                    ),
                    AggregateOfImplU8InRangeImplU8::get_value(
                        get_copy_3::<
                            ElementOfImplWasmOpcode,
                            AggregateOfImplSimd128DomainSimd128Domain,
                            AggregateOfImplU8InRangeImplU8,
                            InRangeImpl<i32>,
                            ArbitraryImplBool,
                            AggregateOfImplU8InRangeImplU8,
                            8,
                            9256,
                        >(&raw const (*(*this).this_).inner),
                        *get_copy_3::<
                            ElementOfImplCorpusType,
                            tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>,
                            array<u8, 16>,
                            i32,
                            bool,
                            array<u8, 16>,
                            8,
                            152,
                        >((*this).value)
                    ),
                    AggregateOfImplU8InRangeImplU8::get_value(
                        get_copy_3::<
                            ElementOfImplWasmOpcode,
                            AggregateOfImplSimd128DomainSimd128Domain,
                            AggregateOfImplU8InRangeImplU8,
                            InRangeImpl<i32>,
                            ArbitraryImplBool,
                            AggregateOfImplU8InRangeImplU8,
                            9,
                            11488,
                        >(&raw const (*(*this).this_).inner),
                        *get_copy_3::<
                            ElementOfImplCorpusType,
                            tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>,
                            array<u8, 16>,
                            i32,
                            bool,
                            array<u8, 16>,
                            9,
                            168,
                        >((*this).value)
                    ),
                    DomainBaseI32InRangeImpl::get_value(
                        get_copy_3::<
                            ElementOfImplWasmOpcode,
                            AggregateOfImplSimd128DomainSimd128Domain,
                            AggregateOfImplU8InRangeImplU8,
                            InRangeImpl<i32>,
                            ArbitraryImplBool,
                            InRangeImpl<i32>,
                            10,
                            13720,
                        >(&raw const (*(*this).this_).inner) as *const DomainBaseI32InRangeImpl,
                        *get_copy_3::<
                            ElementOfImplCorpusType,
                            tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>,
                            array<u8, 16>,
                            i32,
                            bool,
                            i32,
                            10,
                            184,
                        >((*this).value)
                    ),
                    DomainBaseBoolArbitraryImpl::get_value(
                        get_copy_3::<
                            ElementOfImplWasmOpcode,
                            AggregateOfImplSimd128DomainSimd128Domain,
                            AggregateOfImplU8InRangeImplU8,
                            InRangeImpl<i32>,
                            ArbitraryImplBool,
                            ArbitraryImplBool,
                            11,
                            13856,
                        >(&raw const (*(*this).this_).inner)
                            as *const DomainBaseBoolArbitraryImpl,
                        *get_copy_3::<
                            ElementOfImplCorpusType,
                            tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>,
                            array<u8, 16>,
                            i32,
                            bool,
                            bool,
                            11,
                            188,
                        >((*this).value)
                    )
                )
            );
            *v
        }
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
    ) -> TupleWasmOpcodeWasmOpcodeSimd128 {
        TupleWasmOpcodeWasmOpcodeSimd128::new(
            ElementOfImplWasmOpcode::get_value(
                get_copy_0_10::<
                    ElementOfImplWasmOpcode,
                    AggregateOfImplSimd128,
                    OneOfImplI32,
                    InRangeImpl<u8>,
                    InRangeImpl<i32>,
                    ArbitraryImplBool,
                >(&raw const (*(*this).this_).inner),
                *get_copy_0_10::<
                    ElementOfImplCorpusType,
                    TupleCopyableAnyCopyableAny,
                    variant_2<__traits_2<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>,
                    u8,
                    i32,
                    bool,
                >((*this).value),
            ),
            ElementOfImplWasmOpcode::get_value(
                get_copy_1_10::<
                    ElementOfImplWasmOpcode,
                    AggregateOfImplSimd128,
                    OneOfImplI32,
                    InRangeImpl<u8>,
                    InRangeImpl<i32>,
                    ArbitraryImplBool,
                >(&raw const (*(*this).this_).inner),
                *get_copy_1_10::<
                    ElementOfImplCorpusType,
                    TupleCopyableAnyCopyableAny,
                    variant_2<__traits_2<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>,
                    u8,
                    i32,
                    bool,
                >((*this).value),
            ),
            ElementOfImplWasmOpcode::get_value(
                get_copy_4::<
                    ElementOfImplWasmOpcode,
                    AggregateOfImplSimd128,
                    OneOfImplI32,
                    InRangeImpl<u8>,
                    InRangeImpl<i32>,
                    ArbitraryImplBool,
                    ElementOfImplWasmOpcode,
                    2,
                    160,
                >(&raw const (*(*this).this_).inner),
                *get_copy_4::<
                    ElementOfImplCorpusType,
                    TupleCopyableAnyCopyableAny,
                    variant_2<__traits_2<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>,
                    u8,
                    i32,
                    bool,
                    ElementOfImplCorpusType,
                    2,
                    16,
                >((*this).value),
            ),
            ElementOfImplWasmOpcode::get_value(
                get_copy_4::<
                    ElementOfImplWasmOpcode,
                    AggregateOfImplSimd128,
                    OneOfImplI32,
                    InRangeImpl<u8>,
                    InRangeImpl<i32>,
                    ArbitraryImplBool,
                    ElementOfImplWasmOpcode,
                    3,
                    240,
                >(&raw const (*(*this).this_).inner),
                *get_copy_4::<
                    ElementOfImplCorpusType,
                    TupleCopyableAnyCopyableAny,
                    variant_2<__traits_2<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>,
                    u8,
                    i32,
                    bool,
                    ElementOfImplCorpusType,
                    3,
                    24,
                >((*this).value),
            ),
            &mut AggregateOfImplSimd128::get_value_2(
                get_copy_4::<
                    ElementOfImplWasmOpcode,
                    AggregateOfImplSimd128,
                    OneOfImplI32,
                    InRangeImpl<u8>,
                    InRangeImpl<i32>,
                    ArbitraryImplBool,
                    AggregateOfImplSimd128,
                    4,
                    320,
                >(&raw const (*(*this).this_).inner),
                get_copy_4::<
                    ElementOfImplCorpusType,
                    TupleCopyableAnyCopyableAny,
                    variant_2<__traits_2<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>,
                    u8,
                    i32,
                    bool,
                    TupleCopyableAnyCopyableAny,
                    4,
                    32,
                >((*this).value),
            ),
            OneOfImplI32::get_value(
                get_copy_4::<
                    ElementOfImplWasmOpcode,
                    AggregateOfImplSimd128,
                    OneOfImplI32,
                    InRangeImpl<u8>,
                    InRangeImpl<i32>,
                    ArbitraryImplBool,
                    OneOfImplI32,
                    5,
                    392,
                >(&raw const (*(*this).this_).inner),
                get_copy_4::<
                    ElementOfImplCorpusType,
                    TupleCopyableAnyCopyableAny,
                    variant_2<__traits_2<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>,
                    u8,
                    i32,
                    bool,
                    variant_2<__traits_2<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>,
                    5,
                    64,
                >((*this).value),
            ),
            DomainBaseU8InRangeImpl::get_value(
                get_copy_4::<
                    ElementOfImplWasmOpcode,
                    AggregateOfImplSimd128,
                    OneOfImplI32,
                    InRangeImpl<u8>,
                    InRangeImpl<i32>,
                    ArbitraryImplBool,
                    InRangeImpl<u8>,
                    6,
                    640,
                >(&raw const (*(*this).this_).inner) as *const DomainBaseU8InRangeImpl,
                *get_copy_4::<
                    ElementOfImplCorpusType,
                    TupleCopyableAnyCopyableAny,
                    variant_2<__traits_2<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>,
                    u8,
                    i32,
                    bool,
                    u8,
                    6,
                    80,
                >((*this).value),
            ),
            DomainBaseI32InRangeImpl::get_value(
                get_copy_4::<
                    ElementOfImplWasmOpcode,
                    AggregateOfImplSimd128,
                    OneOfImplI32,
                    InRangeImpl<u8>,
                    InRangeImpl<i32>,
                    ArbitraryImplBool,
                    InRangeImpl<i32>,
                    7,
                    776,
                >(&raw const (*(*this).this_).inner) as *const DomainBaseI32InRangeImpl,
                *get_copy_4::<
                    ElementOfImplCorpusType,
                    TupleCopyableAnyCopyableAny,
                    variant_2<__traits_2<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>,
                    u8,
                    i32,
                    bool,
                    i32,
                    7,
                    84,
                >((*this).value),
            ),
            DomainBaseBoolArbitraryImpl::get_value(
                get_copy_4::<
                    ElementOfImplWasmOpcode,
                    AggregateOfImplSimd128,
                    OneOfImplI32,
                    InRangeImpl<u8>,
                    InRangeImpl<i32>,
                    ArbitraryImplBool,
                    ArbitraryImplBool,
                    8,
                    912,
                >(&raw const (*(*this).this_).inner) as *const DomainBaseBoolArbitraryImpl,
                *get_copy_4::<
                    ElementOfImplCorpusType,
                    TupleCopyableAnyCopyableAny,
                    variant_2<__traits_2<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>,
                    u8,
                    i32,
                    bool,
                    bool,
                    8,
                    88,
                >((*this).value),
            ),
        )
    }
}

impl AggregateOfImplGetValueClosure<AggregateOfImplDriverActionKind, TupleElementOfImplCorpusTypeU8> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
    ) -> DriverActionSpec {
        DriverActionSpec {
            kind: <ElementOfImpl<DriverActionKind>>::get_value(
                get_copy_arbitrary_impl_0::<DriverActionKind, u8>(&raw const (*(*this).this_).inner),
                *get_copy_u8_0((*this).value),
            ),
            target: DomainBaseU8ArbitraryImpl::get_value(
                get_copy_arbitrary_impl_1::<DriverActionKind, u8>(&raw const (*(*this).this_).inner)
                    as *const DomainBaseU8ArbitraryImpl,
                *get_copy_u8_1((*this).value),
            ),
        }
    }
}

impl AggregateOfImplGetValueClosure<AggregateOfImplU8, TupleU8ElementOfImplCorpusType> {
    #[inline]
    pub unsafe fn call(this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>) -> EdgeSpec {
        EdgeSpec {
            target: DomainBaseU8ArbitraryImpl::get_value(
                get_copy_edge_kind_0(&raw const (*(*this).this_).inner) as *const DomainBaseU8ArbitraryImpl,
                *get_copy_element_of_impl_corpus_type_0_u8((*this).value),
            ),
            kind: <ElementOfImpl<EdgeKind>>::get_value(
                get_copy_edge_kind_1(&raw const (*(*this).this_).inner),
                *get_copy_element_of_impl_corpus_type_1_u8((*this).value),
            ),
        }
    }
}

impl AggregateOfImplGetValueClosure<AggregateOfImplDriverActionSpec, TupleU8ListTupleU8> {
    #[inline]
    pub unsafe fn call(
        ret: *mut ModuleGraphSpec,
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) {
        ContainerOfImplBaseU8InRangeImpl::get_value_list(
            &raw mut (*ret).source_modules,
            get_copy_0_tuple_2::<
                SequenceContainerOfImplSourceModuleSpec,
                SequenceContainerOfImplSyntheticModuleKind,
                SequenceContainerOfImplDriverActionSpec,
            >(&raw const (*(*this).this_).inner) as *const ContainerOfImplBaseU8InRangeImpl,
            get_copy_0_tuple_2::<
                list<TupleU8ListU8, allocator<TupleU8ListU8>>,
                list<ElementOfImplCorpusType, allocator<usize>>,
                list<TupleElementOfImplCorpusTypeU8, allocator<TupleElementOfImplCorpusTypeU8>>,
            >((*this).value),
        );
        ContainerOfImplBaseSyntheticModuleKind::get_value_synthetic_module_kind(
            &raw mut (*ret).synthetic_modules,
            get_copy_1_tuple_2::<
                SequenceContainerOfImplSourceModuleSpec,
                SequenceContainerOfImplSyntheticModuleKind,
                SequenceContainerOfImplDriverActionSpec,
            >(&raw const (*(*this).this_).inner) as *const ContainerOfImplBaseSyntheticModuleKind,
            get_copy_1_tuple_2::<
                list<TupleU8ListU8, allocator<TupleU8ListU8>>,
                list<ElementOfImplCorpusType, allocator<usize>>,
                list<TupleElementOfImplCorpusTypeU8, allocator<TupleElementOfImplCorpusTypeU8>>,
            >((*this).value),
        );
        ContainerOfImplBaseDriverActionSpec::get_value::<()>(
            &raw mut (*ret).actions,
            get_copy_2_3::<
                SequenceContainerOfImplSourceModuleSpec,
                SequenceContainerOfImplSyntheticModuleKind,
                SequenceContainerOfImplDriverActionSpec,
                1880,
            >(&raw const (*(*this).this_).inner) as *const ContainerOfImplBaseDriverActionSpec,
            get_copy_2_3::<
                list<TupleU8ListU8, allocator<TupleU8ListU8>>,
                list<ElementOfImplCorpusType, allocator<usize>>,
                list<TupleElementOfImplCorpusTypeU8, allocator<TupleElementOfImplCorpusTypeU8>>,
                48,
            >((*this).value),
        );
    }
}

impl AggregateOfImplGetValueClosure<AggregateOfImplU8InRangeImplSourceModuleSpec, TupleU8ListU8> {
    #[inline]
    pub unsafe fn call(
        ret: *mut SourceModuleSpec,
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
        i_4: integral_constant<usize>,
        i_5: integral_constant<usize>,
    ) {
        ContainerOfImplBaseEdgeSpec::get_value::<()>(
            &raw mut (*ret).edges,
            get_copy_0_7::<
                SequenceContainerOfImplEdgeSpec,
                ElementOfImpl<DefaultExportKind>,
                InRangeImpl<u8>,
                AggregateOfImplU8ArbitraryImpl,
                SequenceContainerOfImplStmtSpec,
            >(&raw const (*(*this).this_).inner) as *const ContainerOfImplBaseEdgeSpec,
            get_copy_0_7::<
                list<TupleU8ElementOfImplCorpusType, allocator<TupleU8ElementOfImplCorpusType>>,
                ElementOfImplCorpusType,
                u8,
                tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>,
                ListElementOfImplCorpusType,
            >((*this).value),
        );
        (*ret).default_export = <ElementOfImpl<DefaultExportKind>>::get_value(
            get_copy_1_8::<
                SequenceContainerOfImplEdgeSpec,
                ElementOfImpl<DefaultExportKind>,
                InRangeImpl<u8>,
                AggregateOfImplU8ArbitraryImpl,
                SequenceContainerOfImplStmtSpec,
            >(&raw const (*(*this).this_).inner),
            *get_copy_1_8::<
                list<TupleU8ElementOfImplCorpusType, allocator<TupleU8ElementOfImplCorpusType>>,
                ElementOfImplCorpusType,
                u8,
                tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>,
                ListElementOfImplCorpusType,
            >((*this).value),
        );
        (*ret).extra_export_flags = DomainBaseU8InRangeImpl::get_value(
            get_copy_tuple::<
                SequenceContainerOfImplEdgeSpec,
                ElementOfImpl<DefaultExportKind>,
                InRangeImpl<u8>,
                AggregateOfImplU8ArbitraryImpl,
                SequenceContainerOfImplStmtSpec,
                InRangeImpl<u8>,
                2,
                464,
            >(&raw const (*(*this).this_).inner) as *const DomainBaseU8InRangeImpl,
            *get_copy_tuple::<
                list<TupleU8ElementOfImplCorpusType, allocator<TupleU8ElementOfImplCorpusType>>,
                ElementOfImplCorpusType,
                u8,
                tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>,
                ListElementOfImplCorpusType,
                u8,
                2,
                32,
            >((*this).value),
        );
        (*ret).then_export = AggregateOfImplU8ArbitraryImpl::get_value(
            get_copy_tuple::<
                SequenceContainerOfImplEdgeSpec,
                ElementOfImpl<DefaultExportKind>,
                InRangeImpl<u8>,
                AggregateOfImplU8ArbitraryImpl,
                SequenceContainerOfImplStmtSpec,
                AggregateOfImplU8ArbitraryImpl,
                3,
                600,
            >(&raw const (*(*this).this_).inner),
            get_copy_tuple::<
                list<TupleU8ElementOfImplCorpusType, allocator<TupleU8ElementOfImplCorpusType>>,
                ElementOfImplCorpusType,
                u8,
                tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>,
                ListElementOfImplCorpusType,
                tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>,
                3,
                40,
            >((*this).value),
        );
        ContainerOfImplBaseOpKind::get_value::<()>(
            &raw mut (*ret).statements,
            get_copy_tuple::<
                SequenceContainerOfImplEdgeSpec,
                ElementOfImpl<DefaultExportKind>,
                InRangeImpl<u8>,
                AggregateOfImplU8ArbitraryImpl,
                SequenceContainerOfImplStmtSpec,
                SequenceContainerOfImplStmtSpec,
                4,
                928,
            >(&raw const (*(*this).this_).inner) as *const ContainerOfImplBaseOpKind,
            get_copy_tuple::<
                list<TupleU8ElementOfImplCorpusType, allocator<TupleU8ElementOfImplCorpusType>>,
                ElementOfImplCorpusType,
                u8,
                tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>,
                ListElementOfImplCorpusType,
                ListElementOfImplCorpusType,
                4,
                64,
            >((*this).value),
        );
    }
}

impl AggregateOfImplGetValueClosureOpKind {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
        i_4: integral_constant<usize>,
    ) -> StmtSpec {
        StmtSpec {
            wrapper: <ElementOfImpl<WrapperKind>>::get_value(
                get_copy_0_4::<
                    ElementOfImpl<WrapperKind>,
                    ElementOfImpl<OpKind>,
                    ElementOfImpl<OpKind>,
                    ArbitraryImpl<u8>,
                >(&raw const (*(*this).this_).inner),
                *get_copy_0_3::<ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType, u8>(
                    (*this).value,
                ),
            ),
            primary_op: <ElementOfImpl<OpKind>>::get_value(
                get_copy_1_4::<
                    ElementOfImpl<WrapperKind>,
                    ElementOfImpl<OpKind>,
                    ElementOfImpl<OpKind>,
                    ArbitraryImpl<u8>,
                >(&raw const (*(*this).this_).inner),
                *get_copy_1_3::<ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType, u8>(
                    (*this).value,
                ),
            ),
            secondary_op: <ElementOfImpl<OpKind>>::get_value(
                get_copy_2::<
                    ElementOfImpl<WrapperKind>,
                    ElementOfImpl<OpKind>,
                    ElementOfImpl<OpKind>,
                    ArbitraryImpl<u8>,
                    ElementOfImpl<OpKind>,
                    2,
                    160,
                >(&raw const (*(*this).this_).inner),
                *get_copy_2_tuple::<ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType, u8>(
                    (*this).value,
                ),
            ),
            target: DomainBaseU8ArbitraryImpl::get_value(
                get_copy_2::<
                    ElementOfImpl<WrapperKind>,
                    ElementOfImpl<OpKind>,
                    ElementOfImpl<OpKind>,
                    ArbitraryImpl<u8>,
                    ArbitraryImpl<u8>,
                    3,
                    240,
                >(&raw const (*(*this).this_).inner) as *const DomainBaseU8ArbitraryImpl,
                *get_copy_3_2::<ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType, u8>(
                    (*this).value,
                ),
            ),
        }
    }
}

impl AggregateOfImplGetValueClosureU8 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) -> ThenExportSpec {
        ThenExportSpec {
            settle: <ElementOfImpl<ThenSettleKind>>::get_value(
                get_copy_0_tuple_2::<ElementOfImpl<ThenSettleKind>, ElementOfImpl<OpKind>, ArbitraryImpl<u8>>(
                    &raw const (*(*this).this_).inner,
                ),
                *get_copy_0_tuple::<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>((*this).value),
            ),
            side_effect: <ElementOfImpl<OpKind>>::get_value(
                get_copy_1_tuple_2::<ElementOfImpl<ThenSettleKind>, ElementOfImpl<OpKind>, ArbitraryImpl<u8>>(
                    &raw const (*(*this).this_).inner,
                ),
                *get_copy_1_tuple::<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>((*this).value),
            ),
            target: DomainBaseU8ArbitraryImpl::get_value(
                get_copy_2_3::<ElementOfImpl<ThenSettleKind>, ElementOfImpl<OpKind>, ArbitraryImpl<u8>, 160>(
                    &raw const (*(*this).this_).inner,
                ) as *const DomainBaseU8ArbitraryImpl,
                *get_copy_2_2::<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>((*this).value),
            ),
        }
    }
}

impl AggregateOfImplGetValueClosure<AggregateOfImplYes, TupleElementOfImplCorpusTypeTuple> {
    #[inline]
    pub unsafe fn call_array_type(this: *const Self, i: integral_constant<usize>) -> ArrayType {
        ArrayType {
            field_type: AggregateOfImplConstructorOfClosure::get_value_2(
                get_copy_aggregate_of_impl::<AggregateOfImplConstructorOfClosure>(&raw const (*(*this).this_).inner),
                get_copy_tuple_variant((*this).value),
            ),
        }
    }
}

impl AggregateOfImplGetValueClosure<AggregateOfImplConstructorOfClosure, TupleElementOfImplCorpusTypeVariantVariant> {
    #[inline]
    pub unsafe fn call(this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>) -> FieldType {
        FieldType {
            val_type: OneOfImplConstructorOfClosure::get_value(
                get_copy_bool_arbitrary_impl_0(&raw const (*(*this).this_).inner),
                get_copy_bool_0_element_of_impl_corpus_type((*this).value),
            ),
            mutability: DomainBaseBoolArbitraryImpl::get_value(
                get_copy_bool_arbitrary_impl_1(&raw const (*(*this).this_).inner) as *const DomainBaseBoolArbitraryImpl,
                *get_copy_bool_1_element_of_impl_corpus_type((*this).value),
            ),
        }
    }
}

impl AggregateOfImplGetValueClosureConstructorOfClosure {
    #[inline]
    pub unsafe fn call(
        ret: *mut FunctionType,
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
    ) {
        ContainerOfImplBaseConstructorOfClosure::get_value_val_type(
            &raw mut (*ret).params,
            get_copy_sequence_container_of_impl_0::<
                vector<ValType, allocator<ValType>>,
                MapImplNumTypeVariant,
                list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>,
                bool,
                optional<bool>,
            >(&raw const (*(*this).this_).inner) as *const ContainerOfImplBaseConstructorOfClosure,
            get_copy_list_0::<TupleElementOfImplCorpusTypeVariant>((*this).value),
        );
        ContainerOfImplBaseConstructorOfClosure::get_value_val_type(
            &raw mut (*ret).returns,
            get_copy_sequence_container_of_impl_1::<
                vector<ValType, allocator<ValType>>,
                MapImplNumTypeVariant,
                list<TupleElementOfImplCorpusTypeVariant, allocator<TupleElementOfImplCorpusTypeVariant>>,
                bool,
                optional<bool>,
            >(&raw const (*(*this).this_).inner) as *const ContainerOfImplBaseConstructorOfClosure,
            get_copy_list_1::<TupleElementOfImplCorpusTypeVariant>((*this).value),
        );
    }
}

impl AggregateOfImplGetValueClosureRecursionGroup {
    #[inline]
    pub unsafe fn call_module(ret: *mut Module, this: *const Self, i: integral_constant<usize>) {
        ContainerOfImplBaseRecursionGroup::get_value_list(
            &raw mut (*ret).rec_groups,
            get_copy_vector::<RecursionGroup, OneOfImplRecursionGroup, VariantVariant>(
                &raw const (*(*this).this_).inner,
            ) as *const ContainerOfImplBaseRecursionGroup,
            get_copy_list_tuple::<VariantVariant>((*this).value),
        );
    }
}

impl AggregateOfImplGetValueClosure<AggregateOfImpl_2, tuple_1_4> {
    #[inline]
    pub unsafe fn call_num_type(this: *const Self, i: integral_constant<usize>) -> NumType {
        NumType {
            type_: <ElementOfImpl<ValueType>>::get_value(
                get_copy_value_type(&raw const (*(*this).this_).inner),
                *get_copy_tuple_5((*this).value),
            ),
        }
    }
}

impl AggregateOfImplGetValueClosure<AggregateOfImplSubType, TupleVariant> {
    #[inline]
    pub unsafe fn call(
        ret: *mut RecursionGroup,
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
    ) {
        ContainerOfImplBaseSubType::get_value_list(
            &raw mut (*ret).types,
            get_copy_bool_element_of_impl_0(&raw const (*(*this).this_).inner) as *const ContainerOfImplBaseSubType,
            get_copy_element_of_impl_corpus_type_0_variant((*this).value),
        );
        (*ret).single_type = ElementOfImpl::<bool, VectorBool>::get_value(
            get_copy_bool_element_of_impl_1(&raw const (*(*this).this_).inner),
            *get_copy_element_of_impl_corpus_type_1_variant((*this).value),
        );
    }
}

impl AggregateOfImplGetValueClosureFieldType {
    #[inline]
    pub unsafe fn call_struct_type(ret: *mut StructType, this: *const Self, i: integral_constant<usize>) {
        ContainerOfImplBaseFieldType::get_value_field_type(
            &raw mut (*ret).field_types,
            get_copy_vector::<FieldType, AggregateOfImplConstructorOfClosure, TupleElementOfImplCorpusTypeVariantVariant>(
                &raw const (*(*this).this_).inner,
            ) as *const ContainerOfImplBaseFieldType,
            get_copy_list_tuple::<TupleElementOfImplCorpusTypeVariantVariant>((*this).value),
        );
    }
}

impl AggregateOfImplFromValueClosure<array<Simd128, 2>, AggregateOfImplSimd128> {
    #[inline]
    pub unsafe fn call(
        ret: *mut OptionalCopyableAnyTupleCopyableAny,
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
    ) {
        let mut bound = bind_aggregate_value_simd128(
            (*this).value,
            integral_constant::<i32> { _empty: 0, _of: std::marker::PhantomData },
        );
        {
            rt::temp!(t, OptionalCopyableAny);
            rt::temp!(t_2, OptionalCopyableAny);
            AggregateOfImplFromValueClosureSimd128Simd128::call::<TupleCopyableAnyCopyableAny, CopyableAny>(
                ret,
                &AggregateOfImplFromValueClosureSimd128Simd128 { _empty: 0, _of: std::marker::PhantomData },
                {
                    Domain::<Simd128>::from_value::<ReversibleMapImplArbitrarySimdClosure>(
                        t.p(),
                        get_copy_simd128_0(&raw const (*(*this).this_).inner),
                        get_mut_0_3::<Simd128, Simd128>(&raw mut bound),
                    );
                    t.live()
                },
                {
                    Domain::<Simd128>::from_value::<ReversibleMapImplArbitrarySimdClosure>(
                        t_2.p(),
                        get_copy_simd128_1(&raw const (*(*this).this_).inner),
                        get_mut_1_3::<Simd128, Simd128>(&raw mut bound),
                    );
                    t_2.live()
                },
            );
        }
    }
}

impl AggregateOfImplFromValueClosure<array<Simd128, 3>, AggregateOfImplSimd128DomainSimd128> {
    #[inline]
    pub unsafe fn call(
        ret: *mut OptionalCopyableAnyTupleCopyableAnyCopyableAny_2,
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) {
        let mut bound = bind_aggregate_value_simd128_2(
            (*this).value,
            integral_constant::<i32> { _empty: 0, _of: std::marker::PhantomData },
        );
        {
            rt::temp!(t, OptionalCopyableAny);
            rt::temp!(t_2, OptionalCopyableAny);
            rt::temp!(t_3, OptionalCopyableAny);
            AggregateOfImplFromValueClosureSimd128Usize::call_simd128(
                ret,
                &AggregateOfImplFromValueClosureSimd128Usize { _empty: 0, _of: std::marker::PhantomData },
                {
                    Domain::<Simd128>::from_value::<ReversibleMapImplArbitrarySimdClosure>(
                        t.p(),
                        get_copy_0_tuple::<Domain<Simd128>, Domain<Simd128>, Domain<Simd128>>(
                            &raw const (*(*this).this_).inner,
                        ),
                        get_mut_0_4::<*const Simd128, *const Simd128, *const Simd128>(&raw mut bound),
                    );
                    t.live()
                },
                {
                    Domain::<Simd128>::from_value::<ReversibleMapImplArbitrarySimdClosure>(
                        t_2.p(),
                        get_copy_1_tuple::<Domain<Simd128>, Domain<Simd128>, Domain<Simd128>>(
                            &raw const (*(*this).this_).inner,
                        ),
                        get_mut_1_4::<*const Simd128, *const Simd128, *const Simd128>(&raw mut bound),
                    );
                    t_2.live()
                },
                {
                    Domain::<Simd128>::from_value::<ReversibleMapImplArbitrarySimdClosure>(
                        t_3.p(),
                        get_copy_2_2::<Domain<Simd128>, Domain<Simd128>, Domain<Simd128>>(
                            &raw const (*(*this).this_).inner,
                        ),
                        get_mut_2_3::<*const Simd128, *const Simd128, *const Simd128>(&raw mut bound),
                    );
                    t_3.live()
                },
            );
        }
    }
}

impl AggregateOfImplFromValueClosure<array<Simd128, 4>, AggregateOfImplSimd128DomainSimd128Domain> {
    #[inline]
    pub unsafe fn call(
        ret: *mut OptionalCopyableAnyTupleCopyableAnyCopyableAny,
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
        i_4: integral_constant<usize>,
    ) {
        let mut bound = bind_aggregate_value_array::<Simd128>(
            (*this).value,
            integral_constant::<i32> { _empty: 0, _of: std::marker::PhantomData },
        );
        {
            rt::temp!(t, OptionalCopyableAny);
            rt::temp!(t_2, OptionalCopyableAny);
            rt::temp!(t_3, OptionalCopyableAny);
            rt::temp!(t_4, OptionalCopyableAny);
            AggregateOfImplFromValueClosureNoSimd128Domain::call(
                ret,
                &AggregateOfImplFromValueClosureNoSimd128Domain { _empty: 0, _of: std::marker::PhantomData },
                {
                    Domain::<Simd128>::from_value::<ReversibleMapImplArbitrarySimdClosure>(
                        t.p(),
                        get_copy_0_3::<Domain<Simd128>, Domain<Simd128>, Domain<Simd128>, Domain<Simd128>>(
                            &raw const (*(*this).this_).inner,
                        ),
                        get_mut_0_tuple_3::<*const Simd128, *const Simd128, *const Simd128, *const Simd128>(
                            &raw mut bound,
                        ),
                    );
                    t.live()
                },
                {
                    Domain::<Simd128>::from_value::<ReversibleMapImplArbitrarySimdClosure>(
                        t_2.p(),
                        get_copy_1_3::<Domain<Simd128>, Domain<Simd128>, Domain<Simd128>, Domain<Simd128>>(
                            &raw const (*(*this).this_).inner,
                        ),
                        get_mut_1_tuple_3::<*const Simd128, *const Simd128, *const Simd128, *const Simd128>(
                            &raw mut bound,
                        ),
                    );
                    t_2.live()
                },
                {
                    Domain::<Simd128>::from_value::<ReversibleMapImplArbitrarySimdClosure>(
                        t_3.p(),
                        get_copy_2_tuple::<Domain<Simd128>, Domain<Simd128>, Domain<Simd128>, Domain<Simd128>>(
                            &raw const (*(*this).this_).inner,
                        ),
                        get_mut_2_tuple_2::<*const Simd128, *const Simd128, *const Simd128, *const Simd128>(
                            &raw mut bound,
                        ),
                    );
                    t_3.live()
                },
                {
                    Domain::<Simd128>::from_value::<ReversibleMapImplArbitrarySimdClosure>(
                        t_4.p(),
                        get_copy_3_2::<Domain<Simd128>, Domain<Simd128>, Domain<Simd128>, Domain<Simd128>>(
                            &raw const (*(*this).this_).inner,
                        ),
                        get_mut_3_tuple_2::<*const Simd128, *const Simd128, *const Simd128, *const Simd128>(
                            &raw mut bound,
                        ),
                    );
                    t_4.live()
                },
            );
        }
    }
}

impl AggregateOfImplFromValueClosure<pair<string, Value>, AggregateOfImplStringValue> {
    #[inline]
    pub unsafe fn call(
        ret: *mut OptionalStringTupleCopyableAny,
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
    ) {
        let mut bound = bind_aggregate_value_string_pair(
            (*this).value,
            integral_constant::<i32> { _empty: 0, _of: std::marker::PhantomData },
        );
        {
            rt::temp!(t, OptionalStringBasicString);
            rt::temp!(t_2, OptionalCopyableAny);
            AggregateOfImplFromValueClosureValue::call::<TupleStringBasicStringCopyableAny, string>(
                ret,
                &AggregateOfImplFromValueClosureValue { _empty: 0, _of: std::marker::PhantomData },
                {
                    ContainerOfImplBaseI8CharTraits::from_value(
                        t.p(),
                        get_copy_value_0(&raw const (*(*this).this_).inner) as *const ContainerOfImplBaseI8CharTraits,
                        get_mut_0_3::<string, Value>(&raw mut bound),
                    );
                    t.live()
                },
                {
                    Domain::<Value>::from_value_2::<
                        unsafe fn(*mut Value, *mut TypedDomainConcept<Value>, BitGenRef),
                        unsafe fn(*mut Value, *const TypedDomainConcept<Value>, *const CopyableAny),
                    >(
                        t_2.p(),
                        get_copy_value_1(&raw const (*(*this).this_).inner),
                        get_mut_1_3::<string, Value>(&raw mut bound),
                    );
                    t_2.live()
                },
            );
        }
    }
}

impl AggregateOfImplFromValueClosure<TupleSimd128ArraySimd128, AggregateOfImplI32InRangeImplSimd128> {
    #[inline]
    pub unsafe fn call(
        ret: *mut OptionalCopyableAnyTupleTuple,
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
        i_4: integral_constant<usize>,
    ) {
        let mut bound = bind_aggregate_value_4::<array<Simd128, 4>, FuzzExtMulPairwiseTree, i32, bool>(
            (*this).value,
            integral_constant::<i32> { _empty: 0, _of: std::marker::PhantomData },
        );
        {
            rt::temp!(t, OptionalCopyableAnyTupleCopyableAnyCopyableAny);
            rt::temp!(t_2, OptionalCopyableAny);
            AggregateOfImplFromValueClosureNoFuzzExtMulPairwiseTree::call(
                ret,
                &AggregateOfImplFromValueClosureNoFuzzExtMulPairwiseTree { _empty: 0, _of: std::marker::PhantomData },
                {
                    AggregateOfImplSimd128DomainSimd128Domain::from_value(
                        t.p(),
                        get_copy_0_4::<
                            AggregateOfImplSimd128DomainSimd128Domain,
                            Domain<FuzzExtMulPairwiseTree>,
                            InRangeImpl<i32>,
                            ArbitraryImplBool,
                        >(&raw const (*(*this).this_).inner),
                        get_mut_0_tuple_3::<
                            *const array<Simd128, 4>,
                            *const FuzzExtMulPairwiseTree,
                            *const i32,
                            *const bool,
                        >(&raw mut bound),
                    );
                    t.live()
                },
                {
                    Domain::<FuzzExtMulPairwiseTree>::from_value_2::<
                        unsafe fn(*mut TypedDomainConcept<FuzzExtMulPairwiseTree>, BitGenRef) -> FuzzExtMulPairwiseTree,
                        unsafe fn(
                            *const TypedDomainConcept<FuzzExtMulPairwiseTree>,
                            *const CopyableAny,
                        ) -> FuzzExtMulPairwiseTree,
                    >(
                        t_2.p(),
                        get_copy_1_4::<
                            AggregateOfImplSimd128DomainSimd128Domain,
                            Domain<FuzzExtMulPairwiseTree>,
                            InRangeImpl<i32>,
                            ArbitraryImplBool,
                        >(&raw const (*(*this).this_).inner),
                        get_mut_1_tuple_3::<
                            *const array<Simd128, 4>,
                            *const FuzzExtMulPairwiseTree,
                            *const i32,
                            *const bool,
                        >(&raw mut bound),
                    );
                    t_2.live()
                },
                DomainBaseI32InRangeImpl::from_value(
                    get_copy_2::<
                        AggregateOfImplSimd128DomainSimd128Domain,
                        Domain<FuzzExtMulPairwiseTree>,
                        InRangeImpl<i32>,
                        ArbitraryImplBool,
                        InRangeImpl<i32>,
                        2,
                        96,
                    >(&raw const (*(*this).this_).inner) as *const DomainBaseI32InRangeImpl,
                    *get_mut_2_tuple_2::<
                        *const array<Simd128, 4>,
                        *const FuzzExtMulPairwiseTree,
                        *const i32,
                        *const bool,
                    >(&raw mut bound),
                ),
                DomainBaseBoolArbitraryImpl::from_value(
                    get_copy_2::<
                        AggregateOfImplSimd128DomainSimd128Domain,
                        Domain<FuzzExtMulPairwiseTree>,
                        InRangeImpl<i32>,
                        ArbitraryImplBool,
                        ArbitraryImplBool,
                        3,
                        232,
                    >(&raw const (*(*this).this_).inner) as *const DomainBaseBoolArbitraryImpl,
                    *get_mut_3_tuple_2::<
                        *const array<Simd128, 4>,
                        *const FuzzExtMulPairwiseTree,
                        *const i32,
                        *const bool,
                    >(&raw mut bound),
                ),
            );
        }
    }
}

impl AggregateOfImplFromValueClosure<TupleWasmOpcodeBoolSimd128, AggregateOfImplI32InRangeImplWasmOpcode> {
    #[inline]
    pub unsafe fn call(
        ret: *mut OptionalElementOfImplCorpusTypeTupleBool,
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
        i_4: integral_constant<usize>,
    ) {
        let mut bound = bind_aggregate_value_4::<WasmOpcode, array<Simd128, 3>, i32, bool>(
            (*this).value,
            integral_constant::<i32> { _empty: 0, _of: std::marker::PhantomData },
        );
        {
            rt::temp!(t, OptionalCopyableAnyTupleCopyableAnyCopyableAny_2);
            AggregateOfImplFromValueClosureNoSimd128Array::call(
                ret,
                &AggregateOfImplFromValueClosureNoSimd128Array { _empty: 0, _of: std::marker::PhantomData },
                ElementOfImplWasmOpcode::from_value(
                    get_copy_0_4::<
                        ElementOfImplWasmOpcode,
                        AggregateOfImplSimd128DomainSimd128,
                        InRangeImpl<i32>,
                        ArbitraryImplBool,
                    >(&raw const (*(*this).this_).inner),
                    *get_mut_0_tuple_3::<*const WasmOpcode, *const array<Simd128, 3>, *const i32, *const bool>(
                        &raw mut bound,
                    ),
                ),
                {
                    AggregateOfImplSimd128DomainSimd128::from_value(
                        t.p(),
                        get_copy_1_4::<
                            ElementOfImplWasmOpcode,
                            AggregateOfImplSimd128DomainSimd128,
                            InRangeImpl<i32>,
                            ArbitraryImplBool,
                        >(&raw const (*(*this).this_).inner),
                        get_mut_1_tuple_3::<*const WasmOpcode, *const array<Simd128, 3>, *const i32, *const bool>(
                            &raw mut bound,
                        ),
                    );
                    t.live()
                },
                DomainBaseI32InRangeImpl::from_value(
                    get_copy_2::<
                        ElementOfImplWasmOpcode,
                        AggregateOfImplSimd128DomainSimd128,
                        InRangeImpl<i32>,
                        ArbitraryImplBool,
                        InRangeImpl<i32>,
                        2,
                        160,
                    >(&raw const (*(*this).this_).inner) as *const DomainBaseI32InRangeImpl,
                    *get_mut_2_tuple_2::<*const WasmOpcode, *const array<Simd128, 3>, *const i32, *const bool>(
                        &raw mut bound,
                    ),
                ),
                DomainBaseBoolArbitraryImpl::from_value(
                    get_copy_2::<
                        ElementOfImplWasmOpcode,
                        AggregateOfImplSimd128DomainSimd128,
                        InRangeImpl<i32>,
                        ArbitraryImplBool,
                        ArbitraryImplBool,
                        3,
                        296,
                    >(&raw const (*(*this).this_).inner) as *const DomainBaseBoolArbitraryImpl,
                    *get_mut_3_tuple_2::<*const WasmOpcode, *const array<Simd128, 3>, *const i32, *const bool>(
                        &raw mut bound,
                    ),
                ),
            );
        }
    }
}

impl AggregateOfImplFromValueClosureWasmOpcode {
    #[inline]
    pub unsafe fn call(
        ret: *mut OptionalElementOfImplCorpusTypeTupleCopyableAny,
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) {
        let mut bound = bind_aggregate_value_3::<WasmOpcode, Float32, Float32>(
            (*this).value,
            integral_constant::<i32> { _empty: 0, _of: std::marker::PhantomData },
        );
        {
            rt::temp!(t, OptionalCopyableAny);
            rt::temp!(t_2, OptionalCopyableAny);
            AggregateOfImplFromValueClosureWasmOpcodeElementOfImpl::call_wasm_opcode(
                ret,
                &AggregateOfImplFromValueClosureWasmOpcodeElementOfImpl { _empty: 0, _of: std::marker::PhantomData },
                ElementOfImplWasmOpcode::from_value(
                    get_copy_0_tuple_2::<ElementOfImplWasmOpcode, Domain<Float32>, Domain<Float32>>(
                        &raw const (*(*this).this_).inner,
                    ),
                    *get_mut_0_4::<*const WasmOpcode, *const Float32, *const Float32>(&raw mut bound),
                ),
                {
                    Domain::<Float32>::from_value::<ReversibleMapImplArbitraryFloat32Closure>(
                        t.p(),
                        get_copy_1_tuple_2::<ElementOfImplWasmOpcode, Domain<Float32>, Domain<Float32>>(
                            &raw const (*(*this).this_).inner,
                        ),
                        get_mut_1_4::<*const WasmOpcode, *const Float32, *const Float32>(&raw mut bound),
                    );
                    t.live()
                },
                {
                    Domain::<Float32>::from_value::<ReversibleMapImplArbitraryFloat32Closure>(
                        t_2.p(),
                        get_copy_2_3::<ElementOfImplWasmOpcode, Domain<Float32>, Domain<Float32>, 88>(
                            &raw const (*(*this).this_).inner,
                        ),
                        get_mut_2_3::<*const WasmOpcode, *const Float32, *const Float32>(&raw mut bound),
                    );
                    t_2.live()
                },
            );
        }
    }
}

impl AggregateOfImplFromValueClosure<TupleWasmOpcode, AggregateOfImplWasmOpcode> {
    #[inline]
    pub unsafe fn call(
        ret: *mut OptionalElementOfImplCorpusTypeTupleCopyableAny_2,
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
    ) {
        let mut bound = bind_aggregate_value_wasm_opcode(
            (*this).value,
            integral_constant::<i32> { _empty: 0, _of: std::marker::PhantomData },
        );
        {
            rt::temp!(t, OptionalCopyableAny);
            AggregateOfImplFromValueClosureFloat32::call_usize(
                ret,
                &AggregateOfImplFromValueClosureFloat32 { _empty: 0, _of: std::marker::PhantomData },
                ElementOfImplWasmOpcode::from_value(
                    get_copy_float32_domain_0(&raw const (*(*this).this_).inner),
                    *get_mut_0_3::<WasmOpcode, Float32>(&raw mut bound),
                ),
                {
                    Domain::<Float32>::from_value::<ReversibleMapImplArbitraryFloat32Closure>(
                        t.p(),
                        get_copy_float32_domain_1(&raw const (*(*this).this_).inner),
                        get_mut_1_3::<WasmOpcode, Float32>(&raw mut bound),
                    );
                    t.live()
                },
            );
        }
    }
}

impl AggregateOfImplFromValueClosure<TupleWasmOpcodeFuzzBinopOpFuzzBinopOp, AggregateOfImplSimd128DomainFuzzBinopOp> {
    #[inline]
    pub unsafe fn call(
        ret: *mut OptionalElementOfImplCorpusTypeTupleCopyableAny_3,
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
        i_4: integral_constant<usize>,
    ) {
        let mut bound =
            bind_aggregate_value_4::<WasmOpcode, WasmOpcode, Simd128, vector<FuzzBinopOp, allocator<FuzzBinopOp>>>(
                (*this).value,
                integral_constant::<i32> { _empty: 0, _of: std::marker::PhantomData },
            );
        {
            rt::temp!(t, OptionalCopyableAny);
            rt::temp!(t_2, OptionalCopyableAny);
            AggregateOfImplFromValueClosureNoWasmOpcode::call(
                ret,
                &AggregateOfImplFromValueClosureNoWasmOpcode { _empty: 0, _of: std::marker::PhantomData },
                ElementOfImplWasmOpcode::from_value(
                    get_copy_0_4::<
                        ElementOfImplWasmOpcode,
                        ElementOfImplWasmOpcode,
                        Domain<Simd128>,
                        FilterImpl<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>,
                    >(&raw const (*(*this).this_).inner),
                    *get_mut_0_tuple_3::<
                        *const WasmOpcode,
                        *const WasmOpcode,
                        *const Simd128,
                        *const vector<FuzzBinopOp, allocator<FuzzBinopOp>>,
                    >(&raw mut bound),
                ),
                ElementOfImplWasmOpcode::from_value(
                    get_copy_1_4::<
                        ElementOfImplWasmOpcode,
                        ElementOfImplWasmOpcode,
                        Domain<Simd128>,
                        FilterImpl<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>,
                    >(&raw const (*(*this).this_).inner),
                    *get_mut_1_tuple_3::<
                        *const WasmOpcode,
                        *const WasmOpcode,
                        *const Simd128,
                        *const vector<FuzzBinopOp, allocator<FuzzBinopOp>>,
                    >(&raw mut bound),
                ),
                {
                    Domain::<Simd128>::from_value::<ReversibleMapImplArbitrarySimdClosure>(
                        t.p(),
                        get_copy_2::<
                            ElementOfImplWasmOpcode,
                            ElementOfImplWasmOpcode,
                            Domain<Simd128>,
                            FilterImpl<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>,
                            Domain<Simd128>,
                            2,
                            160,
                        >(&raw const (*(*this).this_).inner),
                        get_mut_2_tuple_2::<
                            *const WasmOpcode,
                            *const WasmOpcode,
                            *const Simd128,
                            *const vector<FuzzBinopOp, allocator<FuzzBinopOp>>,
                        >(&raw mut bound),
                    );
                    t.live()
                },
                {
                    FilterImpl::<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>::from_value::<
                        unsafe fn(
                            *mut vector<FuzzBinopOp, allocator<FuzzBinopOp>>,
                            *mut TypedDomainConcept<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>,
                            BitGenRef,
                        ),
                        unsafe fn(
                            *mut vector<FuzzBinopOp, allocator<FuzzBinopOp>>,
                            *const TypedDomainConcept<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>,
                            *const CopyableAny,
                        ),
                    >(
                        t_2.p(),
                        get_copy_2::<
                            ElementOfImplWasmOpcode,
                            ElementOfImplWasmOpcode,
                            Domain<Simd128>,
                            FilterImpl<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>,
                            FilterImpl<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>,
                            3,
                            168,
                        >(&raw const (*(*this).this_).inner),
                        get_mut_3_tuple_2::<
                            *const WasmOpcode,
                            *const WasmOpcode,
                            *const Simd128,
                            *const vector<FuzzBinopOp, allocator<FuzzBinopOp>>,
                        >(&raw mut bound),
                    );
                    t_2.live()
                },
            );
        }
    }
}

impl AggregateOfImplFromValueClosure<TupleWasmOpcodeSimd128Simd128, AggregateOfImplWasmOpcodeElementOfImplSimd128> {
    #[inline]
    pub unsafe fn call(
        ret: *mut OptionalElementOfImplCorpusTypeTupleCopyableAnyTuple,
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
        i_10: integral_constant<usize>,
        i_11: integral_constant<usize>,
        i_12: integral_constant<usize>,
    ) {
        let mut bound = bind_aggregate_value_6::<WasmOpcode, array<Simd128, 4>>(
            (*this).value,
            integral_constant::<i32> { _empty: 0, _of: std::marker::PhantomData },
        );
        {
            rt::temp!(t, OptionalCopyableAnyTupleCopyableAnyCopyableAny);
            AggregateOfImplFromValueClosureUsizeUsize::call(
                ret,
                &AggregateOfImplFromValueClosureUsizeUsize { _empty: 0 },
                ElementOfImplWasmOpcode::from_value(
                    get_copy_0_9::<
                        ElementOfImplWasmOpcode,
                        AggregateOfImplSimd128DomainSimd128Domain,
                        AggregateOfImplU8InRangeImplU8,
                        InRangeImpl<i32>,
                        ArbitraryImplBool,
                    >(&raw const (*(*this).this_).inner),
                    *get_mut_0_9::<
                        *const WasmOpcode,
                        *const array<Simd128, 4>,
                        *const array<u8, 16>,
                        *const i32,
                        *const bool,
                    >(&raw mut bound),
                ),
                ElementOfImplWasmOpcode::from_value(
                    get_copy_1_9::<
                        ElementOfImplWasmOpcode,
                        AggregateOfImplSimd128DomainSimd128Domain,
                        AggregateOfImplU8InRangeImplU8,
                        InRangeImpl<i32>,
                        ArbitraryImplBool,
                    >(&raw const (*(*this).this_).inner),
                    *get_mut_1_8::<
                        *const WasmOpcode,
                        *const array<Simd128, 4>,
                        *const array<u8, 16>,
                        *const i32,
                        *const bool,
                    >(&raw mut bound),
                ),
                ElementOfImplWasmOpcode::from_value(
                    get_copy_3::<
                        ElementOfImplWasmOpcode,
                        AggregateOfImplSimd128DomainSimd128Domain,
                        AggregateOfImplU8InRangeImplU8,
                        InRangeImpl<i32>,
                        ArbitraryImplBool,
                        ElementOfImplWasmOpcode,
                        2,
                        160,
                    >(&raw const (*(*this).this_).inner),
                    *get_mut_5::<
                        *const WasmOpcode,
                        *const array<Simd128, 4>,
                        *const array<u8, 16>,
                        *const i32,
                        *const bool,
                        *const WasmOpcode,
                        2,
                        16,
                    >(&raw mut bound),
                ),
                {
                    AggregateOfImplSimd128DomainSimd128Domain::from_value(
                        t.p(),
                        get_copy_3::<
                            ElementOfImplWasmOpcode,
                            AggregateOfImplSimd128DomainSimd128Domain,
                            AggregateOfImplU8InRangeImplU8,
                            InRangeImpl<i32>,
                            ArbitraryImplBool,
                            AggregateOfImplSimd128DomainSimd128Domain,
                            3,
                            240,
                        >(&raw const (*(*this).this_).inner),
                        get_mut_5::<
                            *const WasmOpcode,
                            *const array<Simd128, 4>,
                            *const array<u8, 16>,
                            *const i32,
                            *const bool,
                            *const array<Simd128, 4>,
                            3,
                            24,
                        >(&raw mut bound),
                    );
                    t.live()
                },
                AggregateOfImplU8InRangeImplU8::from_value(
                    get_copy_3::<
                        ElementOfImplWasmOpcode,
                        AggregateOfImplSimd128DomainSimd128Domain,
                        AggregateOfImplU8InRangeImplU8,
                        InRangeImpl<i32>,
                        ArbitraryImplBool,
                        AggregateOfImplU8InRangeImplU8,
                        4,
                        328,
                    >(&raw const (*(*this).this_).inner),
                    *get_mut_5::<
                        *const WasmOpcode,
                        *const array<Simd128, 4>,
                        *const array<u8, 16>,
                        *const i32,
                        *const bool,
                        *const array<u8, 16>,
                        4,
                        32,
                    >(&raw mut bound),
                ),
                AggregateOfImplU8InRangeImplU8::from_value(
                    get_copy_3::<
                        ElementOfImplWasmOpcode,
                        AggregateOfImplSimd128DomainSimd128Domain,
                        AggregateOfImplU8InRangeImplU8,
                        InRangeImpl<i32>,
                        ArbitraryImplBool,
                        AggregateOfImplU8InRangeImplU8,
                        5,
                        2560,
                    >(&raw const (*(*this).this_).inner),
                    *get_mut_5::<
                        *const WasmOpcode,
                        *const array<Simd128, 4>,
                        *const array<u8, 16>,
                        *const i32,
                        *const bool,
                        *const array<u8, 16>,
                        5,
                        40,
                    >(&raw mut bound),
                ),
                AggregateOfImplU8InRangeImplU8::from_value(
                    get_copy_3::<
                        ElementOfImplWasmOpcode,
                        AggregateOfImplSimd128DomainSimd128Domain,
                        AggregateOfImplU8InRangeImplU8,
                        InRangeImpl<i32>,
                        ArbitraryImplBool,
                        AggregateOfImplU8InRangeImplU8,
                        6,
                        4792,
                    >(&raw const (*(*this).this_).inner),
                    *get_mut_5::<
                        *const WasmOpcode,
                        *const array<Simd128, 4>,
                        *const array<u8, 16>,
                        *const i32,
                        *const bool,
                        *const array<u8, 16>,
                        6,
                        48,
                    >(&raw mut bound),
                ),
                AggregateOfImplU8InRangeImplU8::from_value(
                    get_copy_3::<
                        ElementOfImplWasmOpcode,
                        AggregateOfImplSimd128DomainSimd128Domain,
                        AggregateOfImplU8InRangeImplU8,
                        InRangeImpl<i32>,
                        ArbitraryImplBool,
                        AggregateOfImplU8InRangeImplU8,
                        7,
                        7024,
                    >(&raw const (*(*this).this_).inner),
                    *get_mut_5::<
                        *const WasmOpcode,
                        *const array<Simd128, 4>,
                        *const array<u8, 16>,
                        *const i32,
                        *const bool,
                        *const array<u8, 16>,
                        7,
                        56,
                    >(&raw mut bound),
                ),
                AggregateOfImplU8InRangeImplU8::from_value(
                    get_copy_3::<
                        ElementOfImplWasmOpcode,
                        AggregateOfImplSimd128DomainSimd128Domain,
                        AggregateOfImplU8InRangeImplU8,
                        InRangeImpl<i32>,
                        ArbitraryImplBool,
                        AggregateOfImplU8InRangeImplU8,
                        8,
                        9256,
                    >(&raw const (*(*this).this_).inner),
                    *get_mut_5::<
                        *const WasmOpcode,
                        *const array<Simd128, 4>,
                        *const array<u8, 16>,
                        *const i32,
                        *const bool,
                        *const array<u8, 16>,
                        8,
                        64,
                    >(&raw mut bound),
                ),
                AggregateOfImplU8InRangeImplU8::from_value(
                    get_copy_3::<
                        ElementOfImplWasmOpcode,
                        AggregateOfImplSimd128DomainSimd128Domain,
                        AggregateOfImplU8InRangeImplU8,
                        InRangeImpl<i32>,
                        ArbitraryImplBool,
                        AggregateOfImplU8InRangeImplU8,
                        9,
                        11488,
                    >(&raw const (*(*this).this_).inner),
                    *get_mut_5::<
                        *const WasmOpcode,
                        *const array<Simd128, 4>,
                        *const array<u8, 16>,
                        *const i32,
                        *const bool,
                        *const array<u8, 16>,
                        9,
                        72,
                    >(&raw mut bound),
                ),
                DomainBaseI32InRangeImpl::from_value(
                    get_copy_3::<
                        ElementOfImplWasmOpcode,
                        AggregateOfImplSimd128DomainSimd128Domain,
                        AggregateOfImplU8InRangeImplU8,
                        InRangeImpl<i32>,
                        ArbitraryImplBool,
                        InRangeImpl<i32>,
                        10,
                        13720,
                    >(&raw const (*(*this).this_).inner) as *const DomainBaseI32InRangeImpl,
                    *get_mut_5::<
                        *const WasmOpcode,
                        *const array<Simd128, 4>,
                        *const array<u8, 16>,
                        *const i32,
                        *const bool,
                        *const i32,
                        10,
                        80,
                    >(&raw mut bound),
                ),
                DomainBaseBoolArbitraryImpl::from_value(
                    get_copy_3::<
                        ElementOfImplWasmOpcode,
                        AggregateOfImplSimd128DomainSimd128Domain,
                        AggregateOfImplU8InRangeImplU8,
                        InRangeImpl<i32>,
                        ArbitraryImplBool,
                        ArbitraryImplBool,
                        11,
                        13856,
                    >(&raw const (*(*this).this_).inner) as *const DomainBaseBoolArbitraryImpl,
                    *get_mut_5::<
                        *const WasmOpcode,
                        *const array<Simd128, 4>,
                        *const array<u8, 16>,
                        *const i32,
                        *const bool,
                        *const bool,
                        11,
                        88,
                    >(&raw mut bound),
                ),
            );
        }
    }
}

impl
    AggregateOfImplFromValueClosure<TupleWasmOpcodeWasmOpcodeSimd128, AggregateOfImplWasmOpcodeElementOfImplWasmOpcode>
{
    #[inline]
    pub unsafe fn call(
        ret: *mut OptionalElementOfImplCorpusTypeTupleElementOfImplCorpusType,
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
        let mut bound = bind_aggregate_value_5::<WasmOpcode, array<Simd128, 2>, i32>(
            (*this).value,
            integral_constant::<i32> { _empty: 0, _of: std::marker::PhantomData },
        );
        {
            rt::temp!(t, OptionalCopyableAnyTupleCopyableAny);
            AggregateOfImplFromValueClosureUsizeWasmOpcode::call(
                ret,
                &AggregateOfImplFromValueClosureUsizeWasmOpcode { _empty: 0 },
                ElementOfImplWasmOpcode::from_value(
                    get_copy_0_10::<
                        ElementOfImplWasmOpcode,
                        AggregateOfImplSimd128,
                        OneOfImplI32,
                        InRangeImpl<u8>,
                        InRangeImpl<i32>,
                        ArbitraryImplBool,
                    >(&raw const (*(*this).this_).inner),
                    *get_mut_0_11::<
                        *const WasmOpcode,
                        *const array<Simd128, 2>,
                        *const i32,
                        *const u8,
                        *const i32,
                        *const bool,
                    >(&raw mut bound),
                ),
                ElementOfImplWasmOpcode::from_value(
                    get_copy_1_10::<
                        ElementOfImplWasmOpcode,
                        AggregateOfImplSimd128,
                        OneOfImplI32,
                        InRangeImpl<u8>,
                        InRangeImpl<i32>,
                        ArbitraryImplBool,
                    >(&raw const (*(*this).this_).inner),
                    *get_mut_1_10::<
                        *const WasmOpcode,
                        *const array<Simd128, 2>,
                        *const i32,
                        *const u8,
                        *const i32,
                        *const bool,
                    >(&raw mut bound),
                ),
                ElementOfImplWasmOpcode::from_value(
                    get_copy_4::<
                        ElementOfImplWasmOpcode,
                        AggregateOfImplSimd128,
                        OneOfImplI32,
                        InRangeImpl<u8>,
                        InRangeImpl<i32>,
                        ArbitraryImplBool,
                        ElementOfImplWasmOpcode,
                        2,
                        160,
                    >(&raw const (*(*this).this_).inner),
                    *get_mut_6::<
                        *const WasmOpcode,
                        *const array<Simd128, 2>,
                        *const i32,
                        *const u8,
                        *const i32,
                        *const bool,
                        *const WasmOpcode,
                        2,
                        16,
                    >(&raw mut bound),
                ),
                ElementOfImplWasmOpcode::from_value(
                    get_copy_4::<
                        ElementOfImplWasmOpcode,
                        AggregateOfImplSimd128,
                        OneOfImplI32,
                        InRangeImpl<u8>,
                        InRangeImpl<i32>,
                        ArbitraryImplBool,
                        ElementOfImplWasmOpcode,
                        3,
                        240,
                    >(&raw const (*(*this).this_).inner),
                    *get_mut_6::<
                        *const WasmOpcode,
                        *const array<Simd128, 2>,
                        *const i32,
                        *const u8,
                        *const i32,
                        *const bool,
                        *const WasmOpcode,
                        3,
                        24,
                    >(&raw mut bound),
                ),
                {
                    AggregateOfImplSimd128::from_value::<(), ()>(
                        t.p(),
                        get_copy_4::<
                            ElementOfImplWasmOpcode,
                            AggregateOfImplSimd128,
                            OneOfImplI32,
                            InRangeImpl<u8>,
                            InRangeImpl<i32>,
                            ArbitraryImplBool,
                            AggregateOfImplSimd128,
                            4,
                            320,
                        >(&raw const (*(*this).this_).inner),
                        get_mut_6::<
                            *const WasmOpcode,
                            *const array<Simd128, 2>,
                            *const i32,
                            *const u8,
                            *const i32,
                            *const bool,
                            *const array<Simd128, 2>,
                            4,
                            32,
                        >(&raw mut bound),
                    );
                    t.live()
                },
                OneOfImplI32::from_value(
                    get_copy_4::<
                        ElementOfImplWasmOpcode,
                        AggregateOfImplSimd128,
                        OneOfImplI32,
                        InRangeImpl<u8>,
                        InRangeImpl<i32>,
                        ArbitraryImplBool,
                        OneOfImplI32,
                        5,
                        392,
                    >(&raw const (*(*this).this_).inner),
                    get_mut_6::<
                        *const WasmOpcode,
                        *const array<Simd128, 2>,
                        *const i32,
                        *const u8,
                        *const i32,
                        *const bool,
                        *const i32,
                        5,
                        40,
                    >(&raw mut bound),
                ),
                DomainBaseU8InRangeImpl::from_value(
                    get_copy_4::<
                        ElementOfImplWasmOpcode,
                        AggregateOfImplSimd128,
                        OneOfImplI32,
                        InRangeImpl<u8>,
                        InRangeImpl<i32>,
                        ArbitraryImplBool,
                        InRangeImpl<u8>,
                        6,
                        640,
                    >(&raw const (*(*this).this_).inner) as *const DomainBaseU8InRangeImpl,
                    *get_mut_6::<
                        *const WasmOpcode,
                        *const array<Simd128, 2>,
                        *const i32,
                        *const u8,
                        *const i32,
                        *const bool,
                        *const u8,
                        6,
                        48,
                    >(&raw mut bound),
                ),
                DomainBaseI32InRangeImpl::from_value(
                    get_copy_4::<
                        ElementOfImplWasmOpcode,
                        AggregateOfImplSimd128,
                        OneOfImplI32,
                        InRangeImpl<u8>,
                        InRangeImpl<i32>,
                        ArbitraryImplBool,
                        InRangeImpl<i32>,
                        7,
                        776,
                    >(&raw const (*(*this).this_).inner) as *const DomainBaseI32InRangeImpl,
                    *get_mut_6::<
                        *const WasmOpcode,
                        *const array<Simd128, 2>,
                        *const i32,
                        *const u8,
                        *const i32,
                        *const bool,
                        *const i32,
                        7,
                        56,
                    >(&raw mut bound),
                ),
                DomainBaseBoolArbitraryImpl::from_value(
                    get_copy_4::<
                        ElementOfImplWasmOpcode,
                        AggregateOfImplSimd128,
                        OneOfImplI32,
                        InRangeImpl<u8>,
                        InRangeImpl<i32>,
                        ArbitraryImplBool,
                        ArbitraryImplBool,
                        8,
                        912,
                    >(&raw const (*(*this).this_).inner) as *const DomainBaseBoolArbitraryImpl,
                    *get_mut_6::<
                        *const WasmOpcode,
                        *const array<Simd128, 2>,
                        *const i32,
                        *const u8,
                        *const i32,
                        *const bool,
                        *const bool,
                        8,
                        64,
                    >(&raw mut bound),
                ),
            );
        }
    }
}

impl AggregateOfImplFromValueClosure<DriverActionSpec, AggregateOfImplDriverActionKind> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
    ) -> OptionalElementOfImplCorpusTypeTupleU8 {
        let mut bound = bind_aggregate_value_driver_action_spec(
            (*this).value,
            integral_constant::<i32> { _empty: 0, _of: std::marker::PhantomData },
        );
        AggregateOfImplFromValueClosureU8::call_optional::<ElementOfImplCorpusType, u8, TupleElementOfImplCorpusTypeU8>(
            &AggregateOfImplFromValueClosureU8 { _empty: 0, _of: std::marker::PhantomData },
            <ElementOfImpl<DriverActionKind>>::from_value(
                get_copy_arbitrary_impl_0::<DriverActionKind, u8>(&raw const (*(*this).this_).inner),
                *get_mut_0_3::<DriverActionKind, u8>(&raw mut bound),
            ),
            DomainBaseU8ArbitraryImpl::from_value(
                get_copy_arbitrary_impl_1::<DriverActionKind, u8>(&raw const (*(*this).this_).inner)
                    as *const DomainBaseU8ArbitraryImpl,
                *get_mut_1_3::<DriverActionKind, u8>(&raw mut bound),
            ),
        )
    }
}

impl AggregateOfImplFromValueClosure<EdgeSpec, AggregateOfImplU8> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
    ) -> OptionalU8Tuple {
        let mut bound = bind_aggregate_value_edge_spec(
            (*this).value,
            integral_constant::<i32> { _empty: 0, _of: std::marker::PhantomData },
        );
        AggregateOfImplFromValueClosureEdgeKind::call_optional::<
            u8,
            ElementOfImplCorpusType,
            TupleU8ElementOfImplCorpusType,
        >(
            &AggregateOfImplFromValueClosureEdgeKind { _empty: 0, _of: std::marker::PhantomData },
            DomainBaseU8ArbitraryImpl::from_value(
                get_copy_edge_kind_0(&raw const (*(*this).this_).inner) as *const DomainBaseU8ArbitraryImpl,
                *get_mut_0_3::<u8, EdgeKind>(&raw mut bound),
            ),
            <ElementOfImpl<EdgeKind>>::from_value(
                get_copy_edge_kind_1(&raw const (*(*this).this_).inner),
                *get_mut_1_3::<u8, EdgeKind>(&raw mut bound),
            ),
        )
    }
}

impl AggregateOfImplFromValueClosure<ModuleGraphSpec, AggregateOfImplDriverActionSpec> {
    #[inline]
    pub unsafe fn call(
        ret: *mut OptionalU8TupleList,
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) {
        let mut bound = bind_aggregate_value_module_graph_spec_2(
            (*this).value,
            integral_constant::<i32> { _empty: 0, _of: std::marker::PhantomData },
        );
        {
            rt::temp!(t, OptionalU8ListTuple);
            rt::temp!(t_2, OptionalElementOfImplCorpusTypeList);
            rt::temp!(t_3, OptionalElementOfImplCorpusTypeListU8);
            AggregateOfImplFromValueClosureSourceModuleSpecVector::call::<
                list<TupleU8ListU8, allocator<TupleU8ListU8>>,
                list<ElementOfImplCorpusType, allocator<usize>>,
                list<TupleElementOfImplCorpusTypeU8, allocator<TupleElementOfImplCorpusTypeU8>>,
            >(
                ret,
                &AggregateOfImplFromValueClosureSourceModuleSpecVector { _empty: 0, _of: std::marker::PhantomData },
                {
                    ContainerOfImplBaseU8InRangeImpl::from_value_source_module_spec(
                        t.p(),
                        get_copy_0_tuple_2::<
                            SequenceContainerOfImplSourceModuleSpec,
                            SequenceContainerOfImplSyntheticModuleKind,
                            SequenceContainerOfImplDriverActionSpec,
                        >(&raw const (*(*this).this_).inner)
                            as *const ContainerOfImplBaseU8InRangeImpl,
                        get_mut_0_4::<
                            *const vector<SourceModuleSpec, allocator<SourceModuleSpec>>,
                            *const vector<SyntheticModuleKind, allocator<SyntheticModuleKind>>,
                            *const vector<DriverActionSpec, allocator<DriverActionSpec>>,
                        >(&raw mut bound),
                    );
                    t.live()
                },
                {
                    ContainerOfImplBaseSyntheticModuleKind::from_value_synthetic_module_kind(
                        t_2.p(),
                        get_copy_1_tuple_2::<
                            SequenceContainerOfImplSourceModuleSpec,
                            SequenceContainerOfImplSyntheticModuleKind,
                            SequenceContainerOfImplDriverActionSpec,
                        >(&raw const (*(*this).this_).inner)
                            as *const ContainerOfImplBaseSyntheticModuleKind,
                        get_mut_1_4::<
                            *const vector<SourceModuleSpec, allocator<SourceModuleSpec>>,
                            *const vector<SyntheticModuleKind, allocator<SyntheticModuleKind>>,
                            *const vector<DriverActionSpec, allocator<DriverActionSpec>>,
                        >(&raw mut bound),
                    );
                    t_2.live()
                },
                {
                    ContainerOfImplBaseDriverActionSpec::from_value(
                        t_3.p(),
                        get_copy_2_3::<
                            SequenceContainerOfImplSourceModuleSpec,
                            SequenceContainerOfImplSyntheticModuleKind,
                            SequenceContainerOfImplDriverActionSpec,
                            1880,
                        >(&raw const (*(*this).this_).inner)
                            as *const ContainerOfImplBaseDriverActionSpec,
                        get_mut_2_3::<
                            *const vector<SourceModuleSpec, allocator<SourceModuleSpec>>,
                            *const vector<SyntheticModuleKind, allocator<SyntheticModuleKind>>,
                            *const vector<DriverActionSpec, allocator<DriverActionSpec>>,
                        >(&raw mut bound),
                    );
                    t_3.live()
                },
            );
        }
    }
}

impl AggregateOfImplFromValueClosure<SourceModuleSpec, AggregateOfImplU8InRangeImplSourceModuleSpec> {
    #[inline]
    pub unsafe fn call(
        ret: *mut OptionalU8TupleList_2,
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
        i_4: integral_constant<usize>,
        i_5: integral_constant<usize>,
    ) {
        let mut bound = bind_aggregate_value_source_module_spec(
            (*this).value,
            integral_constant::<i32> { _empty: 0, _of: std::marker::PhantomData },
        );
        {
            rt::temp!(t, OptionalU8List);
            rt::temp!(t_2, OptionalElementOfImplCorpusTypeListElementOfImplCorpusType);
            AggregateOfImplFromValueClosureSourceModuleSpec::call(
                ret,
                &AggregateOfImplFromValueClosureSourceModuleSpec { _empty: 0 },
                {
                    ContainerOfImplBaseEdgeSpec::from_value(
                        t.p(),
                        get_copy_0_7::<
                            SequenceContainerOfImplEdgeSpec,
                            ElementOfImpl<DefaultExportKind>,
                            InRangeImpl<u8>,
                            AggregateOfImplU8ArbitraryImpl,
                            SequenceContainerOfImplStmtSpec,
                        >(&raw const (*(*this).this_).inner)
                            as *const ContainerOfImplBaseEdgeSpec,
                        get_mut_0_8::<
                            *const vector<EdgeSpec, allocator<EdgeSpec>>,
                            *const DefaultExportKind,
                            *const u8,
                            *const ThenExportSpec,
                            *const vector<StmtSpec, allocator<StmtSpec>>,
                        >(&raw mut bound),
                    );
                    t.live()
                },
                <ElementOfImpl<DefaultExportKind>>::from_value(
                    get_copy_1_8::<
                        SequenceContainerOfImplEdgeSpec,
                        ElementOfImpl<DefaultExportKind>,
                        InRangeImpl<u8>,
                        AggregateOfImplU8ArbitraryImpl,
                        SequenceContainerOfImplStmtSpec,
                    >(&raw const (*(*this).this_).inner),
                    *get_mut_1_11::<
                        *const vector<EdgeSpec, allocator<EdgeSpec>>,
                        *const DefaultExportKind,
                        *const u8,
                        *const ThenExportSpec,
                        *const vector<StmtSpec, allocator<StmtSpec>>,
                    >(&raw mut bound),
                ),
                DomainBaseU8InRangeImpl::from_value(
                    get_copy_tuple::<
                        SequenceContainerOfImplEdgeSpec,
                        ElementOfImpl<DefaultExportKind>,
                        InRangeImpl<u8>,
                        AggregateOfImplU8ArbitraryImpl,
                        SequenceContainerOfImplStmtSpec,
                        InRangeImpl<u8>,
                        2,
                        464,
                    >(&raw const (*(*this).this_).inner) as *const DomainBaseU8InRangeImpl,
                    *get_mut_2_5::<
                        *const vector<EdgeSpec, allocator<EdgeSpec>>,
                        *const DefaultExportKind,
                        *const u8,
                        *const ThenExportSpec,
                        *const vector<StmtSpec, allocator<StmtSpec>>,
                    >(&raw mut bound),
                ),
                AggregateOfImplU8ArbitraryImpl::from_value_then_export_spec(
                    get_copy_tuple::<
                        SequenceContainerOfImplEdgeSpec,
                        ElementOfImpl<DefaultExportKind>,
                        InRangeImpl<u8>,
                        AggregateOfImplU8ArbitraryImpl,
                        SequenceContainerOfImplStmtSpec,
                        AggregateOfImplU8ArbitraryImpl,
                        3,
                        600,
                    >(&raw const (*(*this).this_).inner),
                    get_mut_3_3::<
                        *const vector<EdgeSpec, allocator<EdgeSpec>>,
                        *const DefaultExportKind,
                        *const u8,
                        *const ThenExportSpec,
                        *const vector<StmtSpec, allocator<StmtSpec>>,
                    >(&raw mut bound),
                ),
                {
                    ContainerOfImplBaseOpKind::from_value_vector(
                        t_2.p(),
                        get_copy_tuple::<
                            SequenceContainerOfImplEdgeSpec,
                            ElementOfImpl<DefaultExportKind>,
                            InRangeImpl<u8>,
                            AggregateOfImplU8ArbitraryImpl,
                            SequenceContainerOfImplStmtSpec,
                            SequenceContainerOfImplStmtSpec,
                            4,
                            928,
                        >(&raw const (*(*this).this_).inner)
                            as *const ContainerOfImplBaseOpKind,
                        get_mut_4_3::<
                            *const vector<EdgeSpec, allocator<EdgeSpec>>,
                            *const DefaultExportKind,
                            *const u8,
                            *const ThenExportSpec,
                            *const vector<StmtSpec, allocator<StmtSpec>>,
                        >(&raw mut bound),
                    );
                    t_2.live()
                },
            );
        }
    }
}

impl AggregateOfImplFromValueClosure<StmtSpec, AggregateOfImplOpKind> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
        i_4: integral_constant<usize>,
    ) -> OptionalElementOfImplCorpusTypeTupleU8ElementOfImplCorpusType {
        let mut bound = bind_aggregate_value_stmt_spec(
            (*this).value,
            integral_constant::<i32> { _empty: 0, _of: std::marker::PhantomData },
        );
        AggregateOfImplFromValueClosureYes::call(
            &AggregateOfImplFromValueClosureYes { _empty: 0, _of: std::marker::PhantomData },
            <ElementOfImpl<WrapperKind>>::from_value(
                get_copy_0_4::<
                    ElementOfImpl<WrapperKind>,
                    ElementOfImpl<OpKind>,
                    ElementOfImpl<OpKind>,
                    ArbitraryImpl<u8>,
                >(&raw const (*(*this).this_).inner),
                *get_mut_0_tuple_3::<*const WrapperKind, *const OpKind, *const OpKind, *const u8>(&raw mut bound),
            ),
            <ElementOfImpl<OpKind>>::from_value(
                get_copy_1_4::<
                    ElementOfImpl<WrapperKind>,
                    ElementOfImpl<OpKind>,
                    ElementOfImpl<OpKind>,
                    ArbitraryImpl<u8>,
                >(&raw const (*(*this).this_).inner),
                *get_mut_1_tuple_3::<*const WrapperKind, *const OpKind, *const OpKind, *const u8>(&raw mut bound),
            ),
            <ElementOfImpl<OpKind>>::from_value(
                get_copy_2::<
                    ElementOfImpl<WrapperKind>,
                    ElementOfImpl<OpKind>,
                    ElementOfImpl<OpKind>,
                    ArbitraryImpl<u8>,
                    ElementOfImpl<OpKind>,
                    2,
                    160,
                >(&raw const (*(*this).this_).inner),
                *get_mut_2_tuple_2::<*const WrapperKind, *const OpKind, *const OpKind, *const u8>(&raw mut bound),
            ),
            DomainBaseU8ArbitraryImpl::from_value(
                get_copy_2::<
                    ElementOfImpl<WrapperKind>,
                    ElementOfImpl<OpKind>,
                    ElementOfImpl<OpKind>,
                    ArbitraryImpl<u8>,
                    ArbitraryImpl<u8>,
                    3,
                    240,
                >(&raw const (*(*this).this_).inner) as *const DomainBaseU8ArbitraryImpl,
                *get_mut_3_tuple_2::<*const WrapperKind, *const OpKind, *const OpKind, *const u8>(&raw mut bound),
            ),
        )
    }
}

impl AggregateOfImplFromValueClosure<ThenExportSpec, AggregateOfImplU8ArbitraryImpl> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) -> OptionalElementOfImplCorpusTypeTupleElementOfImplCorpusType_2 {
        let mut bound = bind_aggregate_value_then_export_spec(
            (*this).value,
            integral_constant::<i32> { _empty: 0, _of: std::marker::PhantomData },
        );
        AggregateOfImplFromValueClosureThenSettleKind::call_then_export_spec(
            &AggregateOfImplFromValueClosureThenSettleKind { _empty: 0, _of: std::marker::PhantomData },
            <ElementOfImpl<ThenSettleKind>>::from_value(
                get_copy_0_tuple_2::<ElementOfImpl<ThenSettleKind>, ElementOfImpl<OpKind>, ArbitraryImpl<u8>>(
                    &raw const (*(*this).this_).inner,
                ),
                *get_mut_0_4::<*const ThenSettleKind, *const OpKind, *const u8>(&raw mut bound),
            ),
            <ElementOfImpl<OpKind>>::from_value(
                get_copy_1_tuple_2::<ElementOfImpl<ThenSettleKind>, ElementOfImpl<OpKind>, ArbitraryImpl<u8>>(
                    &raw const (*(*this).this_).inner,
                ),
                *get_mut_1_4::<*const ThenSettleKind, *const OpKind, *const u8>(&raw mut bound),
            ),
            DomainBaseU8ArbitraryImpl::from_value(
                get_copy_2_3::<ElementOfImpl<ThenSettleKind>, ElementOfImpl<OpKind>, ArbitraryImpl<u8>, 160>(
                    &raw const (*(*this).this_).inner,
                ) as *const DomainBaseU8ArbitraryImpl,
                *get_mut_2_3::<*const ThenSettleKind, *const OpKind, *const u8>(&raw mut bound),
            ),
        )
    }
}

impl AggregateOfImplFromValueClosure<FieldType, AggregateOfImplConstructorOfClosure> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
    ) -> OptionalElementOfImplCorpusTypeVariant_4 {
        let mut bound = bind_aggregate_value_field_type(
            (*this).value,
            integral_constant::<i32> { _empty: 0, _of: std::marker::PhantomData },
        );
        AggregateOfImplFromValueClosure1::<
            FieldType,
            { RequireCustomCorpusType::Yes as i32 },
            OneOfImplConstructorOfClosure,
            ArbitraryImplBool,
        >::call(
            &AggregateOfImplFromValueClosure1::<
                FieldType,
                { RequireCustomCorpusType::Yes as i32 },
                OneOfImplConstructorOfClosure,
                ArbitraryImplBool,
            > {
                _empty: 0,
                _of: std::marker::PhantomData,
            },
            OneOfImplConstructorOfClosure::from_value(
                get_copy_bool_arbitrary_impl_0(&raw const (*(*this).this_).inner),
                get_mut_0_3::<ValType, bool>(&raw mut bound),
            ),
            DomainBaseBoolArbitraryImpl::from_value(
                get_copy_bool_arbitrary_impl_1(&raw const (*(*this).this_).inner) as *const DomainBaseBoolArbitraryImpl,
                *get_mut_1_3::<ValType, bool>(&raw mut bound),
            ),
        )
    }
}

impl AggregateOfImplFromValueClosure<RecursionGroup, AggregateOfImplSubType> {
    #[inline]
    pub unsafe fn call(
        ret: *mut OptionalTupleList,
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
    ) {
        let mut bound = bind_aggregate_value_recursion_group(
            (*this).value,
            integral_constant::<i32> { _empty: 0, _of: std::marker::PhantomData },
        );
        {
            rt::temp!(t, OptionalVariantTuple);
            AggregateOfImplFromValueClosureBool::call(
                ret,
                &AggregateOfImplFromValueClosureBool { _empty: 0, _of: std::marker::PhantomData },
                {
                    ContainerOfImplBaseSubType::from_value_sub_type(
                        t.p(),
                        get_copy_bool_element_of_impl_0(&raw const (*(*this).this_).inner)
                            as *const ContainerOfImplBaseSubType,
                        get_mut_0_3::<vector<SubType, allocator<SubType>>, bool>(&raw mut bound),
                    );
                    t.live()
                },
                ElementOfImpl::<bool, VectorBool>::from_value(
                    get_copy_bool_element_of_impl_1(&raw const (*(*this).this_).inner),
                    *get_mut_1_3::<vector<SubType, allocator<SubType>>, bool>(&raw mut bound),
                ),
            );
        }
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
        ret: *mut OptionalCopyableAnyTupleCopyableAnyCopyableAny_2,
        this: *const Self,
        optional_values: *mut OptionalCopyableAny,
        optional_values_2: *mut OptionalCopyableAny,
        optional_values_3: *mut OptionalCopyableAny,
    ) {
        if __optional_storage_base::<CopyableAny, __optional_destruct_base<CopyableAny>>::has_value(
            optional_values as *const __optional_storage_base<CopyableAny, __optional_destruct_base<CopyableAny>>,
        ) && (__optional_storage_base::<CopyableAny, __optional_destruct_base<CopyableAny>>::has_value(
            optional_values_2 as *const __optional_storage_base<CopyableAny, __optional_destruct_base<CopyableAny>>,
        ) && __optional_storage_base::<CopyableAny, __optional_destruct_base<CopyableAny>>::has_value(
            optional_values_3 as *const __optional_storage_base<CopyableAny, __optional_destruct_base<CopyableAny>>,
        )) {
            *ret = {
                OptionalCopyableAnyTupleCopyableAnyCopyableAny_2::from_v(
                    &mut rt::scoped(tuple::<CopyableAny, CopyableAny, CopyableAny>::with_3_u_copyable_any(
                        OptionalCopyableAny::deref_move(optional_values),
                        OptionalCopyableAny::deref_move(optional_values_2),
                        OptionalCopyableAny::deref_move(optional_values_3),
                    ))
                    .0,
                )
            };
        } else {
            *ret = OptionalCopyableAnyTupleCopyableAnyCopyableAny_2::from_nullopt_t(NULLOPT);
        }
    }
}

impl AggregateOfImplFromValueClosureNoSimd128Domain {
    #[inline]
    pub unsafe fn call(
        ret: *mut OptionalCopyableAnyTupleCopyableAnyCopyableAny,
        this: *const Self,
        optional_values: *mut OptionalCopyableAny,
        optional_values_2: *mut OptionalCopyableAny,
        optional_values_3: *mut OptionalCopyableAny,
        optional_values_4: *mut OptionalCopyableAny,
    ) {
        if __optional_storage_base::<CopyableAny, __optional_destruct_base<CopyableAny>>::has_value(
            optional_values as *const __optional_storage_base<CopyableAny, __optional_destruct_base<CopyableAny>>,
        ) && (__optional_storage_base::<CopyableAny, __optional_destruct_base<CopyableAny>>::has_value(
            optional_values_2 as *const __optional_storage_base<CopyableAny, __optional_destruct_base<CopyableAny>>,
        ) && (__optional_storage_base::<CopyableAny, __optional_destruct_base<CopyableAny>>::has_value(
            optional_values_3 as *const __optional_storage_base<CopyableAny, __optional_destruct_base<CopyableAny>>,
        ) && __optional_storage_base::<CopyableAny, __optional_destruct_base<CopyableAny>>::has_value(
            optional_values_4 as *const __optional_storage_base<CopyableAny, __optional_destruct_base<CopyableAny>>,
        ))) {
            *ret = {
                OptionalCopyableAnyTupleCopyableAnyCopyableAny::from_v(
                    &mut rt::scoped(tuple_4::<CopyableAny, CopyableAny, CopyableAny, CopyableAny>::with_4_u_move(
                        OptionalCopyableAny::deref_move(optional_values),
                        OptionalCopyableAny::deref_move(optional_values_2),
                        OptionalCopyableAny::deref_move(optional_values_3),
                        OptionalCopyableAny::deref_move(optional_values_4),
                    ))
                    .0,
                )
            };
        } else {
            *ret = OptionalCopyableAnyTupleCopyableAnyCopyableAny::from_nullopt_t(NULLOPT);
        }
    }
}

impl AggregateOfImplFromValueClosureNoFuzzExtMulPairwiseTree {
    #[inline]
    pub unsafe fn call(
        ret: *mut OptionalCopyableAnyTupleTuple,
        this: *const Self,
        optional_values: *mut OptionalCopyableAnyTupleCopyableAnyCopyableAny,
        optional_values_2: *mut OptionalCopyableAny,
        mut optional_values_3: optional<i32>,
        mut optional_values_4: optional<bool>,
    ) {
        if OptionalStorageBaseCopyableAnyTupleCopyableAny::has_value(
            optional_values as *const OptionalStorageBaseCopyableAnyTupleCopyableAny,
        ) && (__optional_storage_base::<CopyableAny, __optional_destruct_base<CopyableAny>>::has_value(
            optional_values_2 as *const __optional_storage_base<CopyableAny, __optional_destruct_base<CopyableAny>>,
        ) && (optional_values_3.base.base.base.base.base.has_value()
            && optional_values_4.base.base.base.base.base.has_value()))
        {
            *ret = {
                OptionalCopyableAnyTupleTuple::from_v(
                    &mut rt::scoped(TupleCopyableAnyTupleCopyableAny::with_4_u_copyable_any(
                        OptionalCopyableAnyTupleCopyableAnyCopyableAny::deref_move_2(optional_values),
                        OptionalCopyableAny::deref_move(optional_values_2),
                        optional::<i32>::deref_move(&raw mut optional_values_3),
                        optional::<bool>::deref_move(&raw mut optional_values_4),
                    ))
                    .0,
                )
            };
        } else {
            *ret = OptionalCopyableAnyTupleTuple::from_nullopt_t(NULLOPT);
        }
    }
}

impl AggregateOfImplFromValueClosure0<TupleStringBasicStringI8, { RequireCustomCorpusType::No as i32 }, MapImplValue> {
    #[inline]
    pub unsafe fn call(
        ret: *mut optional_2<TupleTuple<TupleCopyableAny>, OptionalMoveBaseCopyableAnyTupleTuple>,
        this: *const Self,
        optional_values: *mut OptionalCopyableAnyTuple,
    ) {
        if __optional_storage_base::<TupleCopyableAny, __optional_destruct_base<TupleCopyableAny>>::has_value(
            optional_values
                as *const __optional_storage_base<TupleCopyableAny, __optional_destruct_base<TupleCopyableAny>>,
        ) {
            *ret = {
                optional_2::<TupleTuple<TupleCopyableAny>, OptionalMoveBaseCopyableAnyTupleTuple>::from_v(
                    &mut rt::scoped(TupleTuple::<TupleCopyableAny>::new(OptionalCopyableAnyTuple::deref_move(
                        optional_values,
                    )))
                    .0,
                )
            };
        } else {
            *ret = optional_2::<TupleTuple<TupleCopyableAny>, OptionalMoveBaseCopyableAnyTupleTuple>::from_nullopt_t(
                NULLOPT,
            );
        }
    }
}

impl
    AggregateOfImplFromValueClosure0<
        TupleModuleGraphSpec,
        { RequireCustomCorpusType::No as i32 },
        AggregateOfImplDriverActionSpec,
    >
{
    #[inline]
    pub unsafe fn call(ret: *mut OptionalU8TupleTuple, this: *const Self, optional_values: *mut OptionalU8TupleList) {
        if __optional_storage_base::<TupleU8ListTupleU8, __optional_destruct_base<TupleU8ListTupleU8>>::has_value(
            optional_values
                as *const __optional_storage_base<TupleU8ListTupleU8, __optional_destruct_base<TupleU8ListTupleU8>>,
        ) {
            {
                rt::temp!(t, TupleU8Tuple);
                TupleU8Tuple::construct(t.p(), OptionalU8TupleList::deref_move_2(optional_values));
                OptionalU8TupleTuple::construct_from_v(ret, t.live());
            }
        } else {
            *ret = OptionalU8TupleTuple::from_nullopt_t(NULLOPT);
        }
    }
}

impl AggregateOfImplFromValueClosureNoSimd128Array {
    #[inline]
    pub unsafe fn call(
        ret: *mut OptionalElementOfImplCorpusTypeTupleBool,
        this: *const Self,
        mut optional_values: optional<usize>,
        optional_values_2: *mut OptionalCopyableAnyTupleCopyableAnyCopyableAny_2,
        mut optional_values_3: optional<i32>,
        mut optional_values_4: optional<bool>,
    ) {
        if optional_values.base.base.base.base.base.has_value()
            && (OptionalStorageBaseCopyableAnyTuple::has_value(
                optional_values_2 as *const OptionalStorageBaseCopyableAnyTuple,
            ) && (optional_values_3.base.base.base.base.base.has_value()
                && optional_values_4.base.base.base.base.base.has_value()))
        {
            *ret = {
                OptionalElementOfImplCorpusTypeTupleBool::from_v(
                    &mut rt::scoped(
                        TupleElementOfImplCorpusTypeCopyableAnyTupleCopyableAny::with_4_u_copyable_any_tuple(
                            *optional::<usize>::deref_move(&raw mut optional_values),
                            OptionalCopyableAnyTupleCopyableAnyCopyableAny_2::deref_move(optional_values_2),
                            optional::<i32>::deref_move(&raw mut optional_values_3),
                            optional::<bool>::deref_move(&raw mut optional_values_4),
                        ),
                    )
                    .0,
                )
            };
        } else {
            *ret = OptionalElementOfImplCorpusTypeTupleBool::from_nullopt_t(NULLOPT);
        }
    }
}

impl AggregateOfImplFromValueClosureWasmOpcodeElementOfImpl {
    #[inline]
    pub unsafe fn call_wasm_opcode(
        ret: *mut OptionalElementOfImplCorpusTypeTupleCopyableAny,
        this: *const Self,
        mut optional_values: optional<usize>,
        optional_values_2: *mut OptionalCopyableAny,
        optional_values_3: *mut OptionalCopyableAny,
    ) {
        if optional_values.base.base.base.base.base.has_value()
            && (__optional_storage_base::<CopyableAny, __optional_destruct_base<CopyableAny>>::has_value(
                optional_values_2 as *const __optional_storage_base<CopyableAny, __optional_destruct_base<CopyableAny>>,
            ) && __optional_storage_base::<CopyableAny, __optional_destruct_base<CopyableAny>>::has_value(
                optional_values_3 as *const __optional_storage_base<CopyableAny, __optional_destruct_base<CopyableAny>>,
            ))
        {
            *ret = {
                OptionalElementOfImplCorpusTypeTupleCopyableAny::from_v(
                    &mut rt::scoped(tuple::<ElementOfImplCorpusType, CopyableAny, CopyableAny>::with_3_u_copyable_any(
                        *optional::<usize>::deref_move(&raw mut optional_values),
                        OptionalCopyableAny::deref_move(optional_values_2),
                        OptionalCopyableAny::deref_move(optional_values_3),
                    ))
                    .0,
                )
            };
        } else {
            *ret = OptionalElementOfImplCorpusTypeTupleCopyableAny::from_nullopt_t(NULLOPT);
        }
    }
}

impl AggregateOfImplFromValueClosureFloat32 {
    #[inline]
    pub unsafe fn call_usize(
        ret: *mut OptionalElementOfImplCorpusTypeTupleCopyableAny_2,
        this: *const Self,
        mut optional_values: optional<usize>,
        optional_values_2: *mut OptionalCopyableAny,
    ) {
        if optional_values.base.base.base.base.base.has_value()
            && __optional_storage_base::<CopyableAny, __optional_destruct_base<CopyableAny>>::has_value(
                optional_values_2 as *const __optional_storage_base<CopyableAny, __optional_destruct_base<CopyableAny>>,
            )
        {
            *ret = {
                OptionalElementOfImplCorpusTypeTupleCopyableAny_2::from_v(
                    &mut rt::scoped(TupleElementOfImplCorpusTypeCopyableAny::new(
                        *optional::<usize>::deref_move(&raw mut optional_values),
                        OptionalCopyableAny::deref_move(optional_values_2),
                    ))
                    .0,
                )
            };
        } else {
            *ret = OptionalElementOfImplCorpusTypeTupleCopyableAny_2::from_nullopt_t(NULLOPT);
        }
    }
}

impl AggregateOfImplFromValueClosureNoWasmOpcode {
    #[inline]
    pub unsafe fn call(
        ret: *mut OptionalElementOfImplCorpusTypeTupleCopyableAny_3,
        this: *const Self,
        mut optional_values: optional<usize>,
        mut optional_values_2: optional<usize>,
        optional_values_3: *mut OptionalCopyableAny,
        optional_values_4: *mut OptionalCopyableAny,
    ) {
        if optional_values.base.base.base.base.base.has_value()
            && (optional_values_2.base.base.base.base.base.has_value()
                && (__optional_storage_base::<CopyableAny, __optional_destruct_base<CopyableAny>>::has_value(
                    optional_values_3
                        as *const __optional_storage_base<CopyableAny, __optional_destruct_base<CopyableAny>>,
                ) && __optional_storage_base::<CopyableAny, __optional_destruct_base<CopyableAny>>::has_value(
                    optional_values_4
                        as *const __optional_storage_base<CopyableAny, __optional_destruct_base<CopyableAny>>,
                )))
        {
            *ret = {
                OptionalElementOfImplCorpusTypeTupleCopyableAny_3::from_v(
                    &mut rt::scoped(tuple_4::<
                        ElementOfImplCorpusType,
                        ElementOfImplCorpusType,
                        CopyableAny,
                        CopyableAny,
                    >::with_4_u_element_of_impl_corpus_type(
                        *optional::<usize>::deref_move(&raw mut optional_values),
                        *optional::<usize>::deref_move(&raw mut optional_values_2),
                        OptionalCopyableAny::deref_move(optional_values_3),
                        OptionalCopyableAny::deref_move(optional_values_4),
                    ))
                    .0,
                )
            };
        } else {
            *ret = OptionalElementOfImplCorpusTypeTupleCopyableAny_3::from_nullopt_t(NULLOPT);
        }
    }
}

impl AggregateOfImplFromValueClosureUsizeUsize {
    #[inline]
    pub unsafe fn call(
        ret: *mut OptionalElementOfImplCorpusTypeTupleCopyableAnyTuple,
        this: *const Self,
        mut optional_values: optional<usize>,
        mut optional_values_2: optional<usize>,
        mut optional_values_3: optional<usize>,
        optional_values_4: *mut OptionalCopyableAnyTupleCopyableAnyCopyableAny,
        mut optional_values_5: optional<array<u8, 16>>,
        mut optional_values_6: optional<array<u8, 16>>,
        mut optional_values_7: optional<array<u8, 16>>,
        mut optional_values_8: optional<array<u8, 16>>,
        mut optional_values_9: optional<array<u8, 16>>,
        mut optional_values_10: optional<array<u8, 16>>,
        mut optional_values_11: optional<i32>,
        mut optional_values_12: optional<bool>,
    ) {
        if optional_values.base.base.base.base.base.has_value()
            && (optional_values_2.base.base.base.base.base.has_value()
                && (optional_values_3.base.base.base.base.base.has_value()
                    && (OptionalStorageBaseCopyableAnyTupleCopyableAny::has_value(
                        optional_values_4 as *const OptionalStorageBaseCopyableAnyTupleCopyableAny,
                    ) && (OptionalStorageBaseU8Array::has_value_2(
                        &raw mut optional_values_5 as *const OptionalStorageBaseU8Array,
                    ) && (OptionalStorageBaseU8Array::has_value_2(
                        &raw mut optional_values_6 as *const OptionalStorageBaseU8Array,
                    ) && (OptionalStorageBaseU8Array::has_value_2(
                        &raw mut optional_values_7 as *const OptionalStorageBaseU8Array,
                    ) && (OptionalStorageBaseU8Array::has_value_2(
                        &raw mut optional_values_8 as *const OptionalStorageBaseU8Array,
                    ) && (OptionalStorageBaseU8Array::has_value_2(
                        &raw mut optional_values_9 as *const OptionalStorageBaseU8Array,
                    ) && (OptionalStorageBaseU8Array::has_value_2(
                        &raw mut optional_values_10 as *const OptionalStorageBaseU8Array,
                    ) && (optional_values_11
                        .base
                        .base
                        .base
                        .base
                        .base
                        .has_value()
                        && optional_values_12.base.base.base.base.base.has_value()))))))))))
        {
            {
                rt::temp!(t, TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2);
                TupleElementOfImplCorpusTypeElementOfImplCorpusTypeU8_2::construct_with_12_u::<
                    ElementOfImplCorpusType,
                    *mut array<u8, 16>,
                    *mut i32,
                    *mut bool,
                >(
                    t.p(),
                    *optional::<usize>::deref_move(&raw mut optional_values),
                    *optional::<usize>::deref_move(&raw mut optional_values_2),
                    *optional::<usize>::deref_move(&raw mut optional_values_3),
                    OptionalCopyableAnyTupleCopyableAnyCopyableAny::deref_move_2(optional_values_4),
                    optional::<array<u8, 16>>::deref_move_2(&raw mut optional_values_5),
                    optional::<array<u8, 16>>::deref_move_2(&raw mut optional_values_6),
                    optional::<array<u8, 16>>::deref_move_2(&raw mut optional_values_7),
                    optional::<array<u8, 16>>::deref_move_2(&raw mut optional_values_8),
                    optional::<array<u8, 16>>::deref_move_2(&raw mut optional_values_9),
                    optional::<array<u8, 16>>::deref_move_2(&raw mut optional_values_10),
                    optional::<i32>::deref_move(&raw mut optional_values_11),
                    optional::<bool>::deref_move(&raw mut optional_values_12),
                );
                OptionalElementOfImplCorpusTypeTupleCopyableAnyTuple::construct_from_v(ret, t.live());
            }
        } else {
            OptionalElementOfImplCorpusTypeTupleCopyableAnyTuple::construct_from_nullopt_t(ret, NULLOPT);
        }
    }
}

impl AggregateOfImplFromValueClosureUsizeWasmOpcode {
    #[inline]
    pub unsafe fn call(
        ret: *mut OptionalElementOfImplCorpusTypeTupleElementOfImplCorpusType,
        this: *const Self,
        mut optional_values: optional<usize>,
        mut optional_values_2: optional<usize>,
        mut optional_values_3: optional<usize>,
        mut optional_values_4: optional<usize>,
        optional_values_5: *mut OptionalCopyableAnyTupleCopyableAny,
        mut optional_values_6: OptionalElementOfImplCorpusTypeVariantI32,
        mut optional_values_7: optional<u8>,
        mut optional_values_8: optional<i32>,
        mut optional_values_9: optional<bool>,
    ) {
        if optional_values.base.base.base.base.base.has_value()
            && (optional_values_2.base.base.base.base.base.has_value()
                && (optional_values_3.base.base.base.base.base.has_value()
                    && (optional_values_4.base.base.base.base.base.has_value()
                        && (__optional_storage_base::<
                            TupleCopyableAnyCopyableAny,
                            __optional_destruct_base<TupleCopyableAnyCopyableAny>,
                        >::has_value(
                            optional_values_5
                                as *const __optional_storage_base<
                                    TupleCopyableAnyCopyableAny,
                                    __optional_destruct_base<TupleCopyableAnyCopyableAny>,
                                >,
                        ) && (OptionalStorageBaseElementOfImplCorpusTypeVariantI32::has_value_2(
                            &raw mut optional_values_6 as *const OptionalStorageBaseElementOfImplCorpusTypeVariantI32,
                        ) && (optional_values_7.base.base.base.base.base.has_value()
                            && (optional_values_8.base.base.base.base.base.has_value()
                                && optional_values_9.base.base.base.base.base.has_value())))))))
        {
            *ret = {
                OptionalElementOfImplCorpusTypeTupleElementOfImplCorpusType::from_v(
                    &mut rt::scoped(TupleElementOfImplCorpusTypeElementOfImplCorpusTypeCopyableAny::new(
                        *optional::<usize>::deref_move(&raw mut optional_values),
                        *optional::<usize>::deref_move(&raw mut optional_values_2),
                        *optional::<usize>::deref_move(&raw mut optional_values_3),
                        *optional::<usize>::deref_move(&raw mut optional_values_4),
                        OptionalCopyableAnyTupleCopyableAny::deref_move(optional_values_5),
                        OptionalElementOfImplCorpusTypeVariantI32::deref_move_2(&raw mut optional_values_6),
                        optional::<u8>::deref_move(&raw mut optional_values_7),
                        optional::<i32>::deref_move(&raw mut optional_values_8),
                        optional::<bool>::deref_move(&raw mut optional_values_9),
                    ))
                    .0,
                )
            };
        } else {
            *ret = OptionalElementOfImplCorpusTypeTupleElementOfImplCorpusType::from_nullopt_t(NULLOPT);
        }
    }
}

impl AggregateOfImplFromValueClosureSourceModuleSpec {
    #[inline]
    pub unsafe fn call(
        ret: *mut OptionalU8TupleList_2,
        this: *const Self,
        optional_values: *mut OptionalU8List,
        mut optional_values_2: optional<usize>,
        mut optional_values_3: optional<u8>,
        mut optional_values_4: OptionalElementOfImplCorpusTypeTupleElementOfImplCorpusType_2,
        optional_values_5: *mut OptionalElementOfImplCorpusTypeListElementOfImplCorpusType,
    ) {
        if OptionalStorageBaseU8List::has_value(optional_values as *const OptionalStorageBaseU8List)
            && (optional_values_2.base.base.base.base.base.has_value()
                && (optional_values_3.base.base.base.base.base.has_value()
                    && (OptionalStorageBaseElementOfImplCorpusTypeTupleU8::has_value_2(
                        &raw mut optional_values_4 as *const OptionalStorageBaseElementOfImplCorpusTypeTupleU8,
                    ) && __optional_storage_base::<
                        ListElementOfImplCorpusType,
                        __optional_destruct_base<ListElementOfImplCorpusType>,
                    >::has_value(
                        optional_values_5
                            as *const __optional_storage_base<
                                ListElementOfImplCorpusType,
                                __optional_destruct_base<ListElementOfImplCorpusType>,
                            >,
                    ))))
        {
            {
                rt::temp!(t, TupleU8ListU8);
                TupleU8ListU8::construct(
                    t.p(),
                    OptionalU8List::deref_move(optional_values),
                    optional::<usize>::deref_move(&raw mut optional_values_2),
                    optional::<u8>::deref_move(&raw mut optional_values_3),
                    OptionalElementOfImplCorpusTypeTupleElementOfImplCorpusType_2::deref_move(
                        &raw mut optional_values_4,
                    ),
                    OptionalElementOfImplCorpusTypeListElementOfImplCorpusType::deref_move(optional_values_5),
                );
                OptionalU8TupleList_2::construct_from_v(ret, t.live());
            }
        } else {
            *ret = OptionalU8TupleList_2::from_nullopt_t(NULLOPT);
        }
    }
}

impl AggregateOfImplFromValueClosureYes {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        mut optional_values: optional<usize>,
        mut optional_values_2: optional<usize>,
        mut optional_values_3: optional<usize>,
        mut optional_values_4: optional<u8>,
    ) -> OptionalElementOfImplCorpusTypeTupleU8ElementOfImplCorpusType {
        if optional_values.base.base.base.base.base.has_value()
            && (optional_values_2.base.base.base.base.base.has_value()
                && (optional_values_3.base.base.base.base.base.has_value()
                    && optional_values_4.base.base.base.base.base.has_value()))
        {
            OptionalElementOfImplCorpusTypeTupleU8ElementOfImplCorpusType::from_v_3(&mut tuple_4::<
                ElementOfImplCorpusType,
                ElementOfImplCorpusType,
                ElementOfImplCorpusType,
                u8,
            >::with_4_u(
                *optional::<usize>::deref_move(&raw mut optional_values),
                *optional::<usize>::deref_move(&raw mut optional_values_2),
                *optional::<usize>::deref_move(&raw mut optional_values_3),
                *optional::<u8>::deref_move(&raw mut optional_values_4),
            ))
        } else {
            OptionalElementOfImplCorpusTypeTupleU8ElementOfImplCorpusType::from_nullopt_t(NULLOPT)
        }
    }
}

impl AggregateOfImplFromValueClosureThenSettleKind {
    #[inline]
    pub unsafe fn call_then_export_spec(
        this: *const Self,
        mut optional_values: optional<usize>,
        mut optional_values_2: optional<usize>,
        mut optional_values_3: optional<u8>,
    ) -> OptionalElementOfImplCorpusTypeTupleElementOfImplCorpusType_2 {
        if optional_values.base.base.base.base.base.has_value()
            && (optional_values_2.base.base.base.base.base.has_value()
                && optional_values_3.base.base.base.base.base.has_value())
        {
            OptionalElementOfImplCorpusTypeTupleElementOfImplCorpusType_2::from_v_3(&mut tuple::<
                ElementOfImplCorpusType,
                ElementOfImplCorpusType,
                u8,
            >::with_3_u(
                *optional::<usize>::deref_move(&raw mut optional_values),
                *optional::<usize>::deref_move(&raw mut optional_values_2),
                *optional::<u8>::deref_move(&raw mut optional_values_3),
            ))
        } else {
            OptionalElementOfImplCorpusTypeTupleElementOfImplCorpusType_2::from_nullopt_t(NULLOPT)
        }
    }
}

impl
    AggregateOfImplFromValueClosure0<
        ArrayType,
        { RequireCustomCorpusType::Yes as i32 },
        AggregateOfImplConstructorOfClosure,
    >
{
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        mut optional_values: OptionalElementOfImplCorpusTypeVariant_4,
    ) -> OptionalElementOfImplCorpusTypeVariantTuple {
        if __optional_storage_base::<
            TupleElementOfImplCorpusTypeVariantVariant,
            OptionalDestructBaseTrue<TupleElementOfImplCorpusTypeVariantVariant>,
        >::has_value_2(
            &raw mut optional_values
                as *const __optional_storage_base<
                    TupleElementOfImplCorpusTypeVariantVariant,
                    OptionalDestructBaseTrue<TupleElementOfImplCorpusTypeVariantVariant>,
                >,
        ) {
            OptionalElementOfImplCorpusTypeVariantTuple::from_v_3(&mut TupleElementOfImplCorpusTypeTuple::new(
                OptionalElementOfImplCorpusTypeVariant_4::deref_move_3(&raw mut optional_values),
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
        this: *const Self,
        mut optional_values: optional_2<
            variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple>,
            OptionalMoveBaseElementOfImplCorpusTypeVariantVariant,
        >,
        mut optional_values_2: optional<bool>,
    ) -> OptionalElementOfImplCorpusTypeVariant_4 {
        if OptionalStorageBaseElementOfImplCorpusTypeVariantVariant_2::has_value_2(
            &raw mut optional_values as *const OptionalStorageBaseElementOfImplCorpusTypeVariantVariant_2,
        ) && optional_values_2.base.base.base.base.base.has_value()
        {
            OptionalElementOfImplCorpusTypeVariant_4::from_v_3(&mut TupleElementOfImplCorpusTypeVariantVariant::new(
                optional_2::<
                    variant_3<8, CopyAssignmentElementOfImplCorpusTypeTuple>,
                    OptionalMoveBaseElementOfImplCorpusTypeVariantVariant,
                >::deref_move_3(&raw mut optional_values),
                *optional::<bool>::deref_move(&raw mut optional_values_2),
            ))
        } else {
            OptionalElementOfImplCorpusTypeVariant_4::from_nullopt_t(NULLOPT)
        }
    }
}

impl AggregateOfImplFromValueClosure0<NumType, { RequireCustomCorpusType::Yes as i32 }, ElementOfImpl<ValueType>> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        mut optional_values: optional<usize>,
    ) -> OptionalElementOfImplCorpusTypeTuple {
        if optional_values.base.base.base.base.base.has_value() {
            OptionalElementOfImplCorpusTypeTuple::from_v(tuple_1_4::from_move(*optional::<usize>::deref_move(
                &raw mut optional_values,
            )))
        } else {
            OptionalElementOfImplCorpusTypeTuple::from_nullopt_t(NULLOPT)
        }
    }
}

impl AggregateOfImplFromValueClosureBool {
    #[inline]
    pub unsafe fn call(
        ret: *mut OptionalTupleList,
        this: *const Self,
        optional_values: *mut OptionalVariantTuple,
        mut optional_values_2: optional<usize>,
    ) {
        if OptionalStorageBaseVariantTuple::has_value(optional_values as *const OptionalStorageBaseVariantTuple)
            && optional_values_2.base.base.base.base.base.has_value()
        {
            {
                rt::temp!(t, TupleVariant);
                TupleVariant::construct(
                    t.p(),
                    OptionalVariantTuple::deref_move(optional_values),
                    optional::<usize>::deref_move(&raw mut optional_values_2),
                );
                OptionalTupleList::construct_from_v(ret, t.live());
            }
        } else {
            *ret = OptionalTupleList::from_nullopt_t(NULLOPT);
        }
    }
}

impl AggregateOfImplFn {
    #[inline]
    pub unsafe fn validate_corpus_value_string(
        ret: *mut Status,
        this: *const Self,
        corpus_value: *const TupleTuple<TupleCopyableAny>,
    ) {
        ok_status(ret);
        let _result = rt::guard(ret);
        apply_index_validate_corpus_value_closure_1_5(AggregateOfImplValidateCorpusValueClosure::<
            Self,
            TupleTuple<TupleCopyableAny>,
        > {
            result: ret,
            this_: this,
            corpus_value,
        });
        core::mem::forget(_result);
    }
}

impl AggregateOfImplValidateCorpusValueClosure<AggregateOfImplI32ArbitraryImpl, array<i32, 4>> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
        i_4: integral_constant<usize>,
    ) {
        'at_once: {
            if !Status::ok((*this).result) {
                break 'at_once;
            }
            let mut s = rt::room!(Status);
            ArbitraryImpl::<i32>::validate_corpus_value(
                &raw mut s,
                get_copy_0_4::<ArbitraryImpl<i32>, ArbitraryImpl<i32>, ArbitraryImpl<i32>, ArbitraryImpl<i32>>(
                    &raw const (*(*this).this_).inner,
                ),
                get_a::<i32, 4, 0>((*this).corpus_value),
            );
            let _s = rt::guard(&raw mut s);
            {
                rt::temp!(t, Status);
                Status::assign_move((*this).result, {
                    prefix(t.p(), &raw const s, string_view::of(c"Invalid value in aggregate"));
                    t.live()
                });
            }
        }
        'at_once: {
            if !Status::ok((*this).result) {
                break 'at_once;
            }
            let mut s = rt::room!(Status);
            ArbitraryImpl::<i32>::validate_corpus_value(
                &raw mut s,
                get_copy_1_4::<ArbitraryImpl<i32>, ArbitraryImpl<i32>, ArbitraryImpl<i32>, ArbitraryImpl<i32>>(
                    &raw const (*(*this).this_).inner,
                ),
                get_a::<i32, 4, 1>((*this).corpus_value),
            );
            let _s = rt::guard(&raw mut s);
            {
                rt::temp!(t, Status);
                Status::assign_move((*this).result, {
                    prefix(t.p(), &raw const s, string_view::of(c"Invalid value in aggregate"));
                    t.live()
                });
            }
        }
        'at_once: {
            if !Status::ok((*this).result) {
                break 'at_once;
            }
            let mut s = rt::room!(Status);
            ArbitraryImpl::<i32>::validate_corpus_value(
                &raw mut s,
                get_copy_2::<
                    ArbitraryImpl<i32>,
                    ArbitraryImpl<i32>,
                    ArbitraryImpl<i32>,
                    ArbitraryImpl<i32>,
                    ArbitraryImpl<i32>,
                    2,
                    224,
                >(&raw const (*(*this).this_).inner),
                get_a::<i32, 4, 2>((*this).corpus_value),
            );
            let _s = rt::guard(&raw mut s);
            {
                rt::temp!(t, Status);
                Status::assign_move((*this).result, {
                    prefix(t.p(), &raw const s, string_view::of(c"Invalid value in aggregate"));
                    t.live()
                });
            }
        }
        'at_once: {
            if !Status::ok((*this).result) {
                break 'at_once;
            }
            let mut s = rt::room!(Status);
            ArbitraryImpl::<i32>::validate_corpus_value(
                &raw mut s,
                get_copy_2::<
                    ArbitraryImpl<i32>,
                    ArbitraryImpl<i32>,
                    ArbitraryImpl<i32>,
                    ArbitraryImpl<i32>,
                    ArbitraryImpl<i32>,
                    3,
                    336,
                >(&raw const (*(*this).this_).inner),
                get_a::<i32, 4, 3>((*this).corpus_value),
            );
            let _s = rt::guard(&raw mut s);
            {
                rt::temp!(t, Status);
                Status::assign_move((*this).result, {
                    prefix(t.p(), &raw const s, string_view::of(c"Invalid value in aggregate"));
                    t.live()
                });
            }
        }
    }
}

impl AggregateOfImplValidateCorpusValueClosure<AggregateOfImplU8InRangeImplU8, array<u8, 16>> {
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
        i_10: integral_constant<usize>,
        i_11: integral_constant<usize>,
        i_12: integral_constant<usize>,
        i_13: integral_constant<usize>,
        i_14: integral_constant<usize>,
        i_15: integral_constant<usize>,
        i_16: integral_constant<usize>,
    ) {
        'at_once: {
            if !Status::ok((*this).result) {
                break 'at_once;
            }
            let mut s = rt::room!(Status);
            InRangeImpl::<u8>::validate_corpus_value(
                &raw mut s,
                get_copy_u8_in_range_impl_0(&raw const (*(*this).this_).inner),
                get_a::<u8, 16, 0>((*this).corpus_value),
            );
            let _s = rt::guard(&raw mut s);
            {
                rt::temp!(t, Status);
                Status::assign_move((*this).result, {
                    prefix(t.p(), &raw const s, string_view::of(c"Invalid value in aggregate"));
                    t.live()
                });
            }
        }
        'at_once: {
            if !Status::ok((*this).result) {
                break 'at_once;
            }
            let mut s = rt::room!(Status);
            InRangeImpl::<u8>::validate_corpus_value(
                &raw mut s,
                get_copy_u8_in_range_impl_1(&raw const (*(*this).this_).inner),
                get_a::<u8, 16, 1>((*this).corpus_value),
            );
            let _s = rt::guard(&raw mut s);
            {
                rt::temp!(t, Status);
                Status::assign_move((*this).result, {
                    prefix(t.p(), &raw const s, string_view::of(c"Invalid value in aggregate"));
                    t.live()
                });
            }
        }
        'at_once: {
            if !Status::ok((*this).result) {
                break 'at_once;
            }
            let mut s = rt::room!(Status);
            InRangeImpl::<u8>::validate_corpus_value(
                &raw mut s,
                get_copy_u8::<2, 272>(&raw const (*(*this).this_).inner),
                get_a::<u8, 16, 2>((*this).corpus_value),
            );
            let _s = rt::guard(&raw mut s);
            {
                rt::temp!(t, Status);
                Status::assign_move((*this).result, {
                    prefix(t.p(), &raw const s, string_view::of(c"Invalid value in aggregate"));
                    t.live()
                });
            }
        }
        'at_once: {
            if !Status::ok((*this).result) {
                break 'at_once;
            }
            let mut s = rt::room!(Status);
            InRangeImpl::<u8>::validate_corpus_value(
                &raw mut s,
                get_copy_u8::<3, 408>(&raw const (*(*this).this_).inner),
                get_a::<u8, 16, 3>((*this).corpus_value),
            );
            let _s = rt::guard(&raw mut s);
            {
                rt::temp!(t, Status);
                Status::assign_move((*this).result, {
                    prefix(t.p(), &raw const s, string_view::of(c"Invalid value in aggregate"));
                    t.live()
                });
            }
        }
        'at_once: {
            if !Status::ok((*this).result) {
                break 'at_once;
            }
            let mut s = rt::room!(Status);
            InRangeImpl::<u8>::validate_corpus_value(
                &raw mut s,
                get_copy_u8::<4, 544>(&raw const (*(*this).this_).inner),
                get_a::<u8, 16, 4>((*this).corpus_value),
            );
            let _s = rt::guard(&raw mut s);
            {
                rt::temp!(t, Status);
                Status::assign_move((*this).result, {
                    prefix(t.p(), &raw const s, string_view::of(c"Invalid value in aggregate"));
                    t.live()
                });
            }
        }
        'at_once: {
            if !Status::ok((*this).result) {
                break 'at_once;
            }
            let mut s = rt::room!(Status);
            InRangeImpl::<u8>::validate_corpus_value(
                &raw mut s,
                get_copy_u8::<5, 680>(&raw const (*(*this).this_).inner),
                get_a::<u8, 16, 5>((*this).corpus_value),
            );
            let _s = rt::guard(&raw mut s);
            {
                rt::temp!(t, Status);
                Status::assign_move((*this).result, {
                    prefix(t.p(), &raw const s, string_view::of(c"Invalid value in aggregate"));
                    t.live()
                });
            }
        }
        'at_once: {
            if !Status::ok((*this).result) {
                break 'at_once;
            }
            let mut s = rt::room!(Status);
            InRangeImpl::<u8>::validate_corpus_value(
                &raw mut s,
                get_copy_u8::<6, 816>(&raw const (*(*this).this_).inner),
                get_a::<u8, 16, 6>((*this).corpus_value),
            );
            let _s = rt::guard(&raw mut s);
            {
                rt::temp!(t, Status);
                Status::assign_move((*this).result, {
                    prefix(t.p(), &raw const s, string_view::of(c"Invalid value in aggregate"));
                    t.live()
                });
            }
        }
        'at_once: {
            if !Status::ok((*this).result) {
                break 'at_once;
            }
            let mut s = rt::room!(Status);
            InRangeImpl::<u8>::validate_corpus_value(
                &raw mut s,
                get_copy_u8::<7, 952>(&raw const (*(*this).this_).inner),
                get_a::<u8, 16, 7>((*this).corpus_value),
            );
            let _s = rt::guard(&raw mut s);
            {
                rt::temp!(t, Status);
                Status::assign_move((*this).result, {
                    prefix(t.p(), &raw const s, string_view::of(c"Invalid value in aggregate"));
                    t.live()
                });
            }
        }
        'at_once: {
            if !Status::ok((*this).result) {
                break 'at_once;
            }
            let mut s = rt::room!(Status);
            InRangeImpl::<u8>::validate_corpus_value(
                &raw mut s,
                get_copy_u8::<8, 1088>(&raw const (*(*this).this_).inner),
                get_a::<u8, 16, 8>((*this).corpus_value),
            );
            let _s = rt::guard(&raw mut s);
            {
                rt::temp!(t, Status);
                Status::assign_move((*this).result, {
                    prefix(t.p(), &raw const s, string_view::of(c"Invalid value in aggregate"));
                    t.live()
                });
            }
        }
        'at_once: {
            if !Status::ok((*this).result) {
                break 'at_once;
            }
            let mut s = rt::room!(Status);
            InRangeImpl::<u8>::validate_corpus_value(
                &raw mut s,
                get_copy_u8::<9, 1224>(&raw const (*(*this).this_).inner),
                get_a::<u8, 16, 9>((*this).corpus_value),
            );
            let _s = rt::guard(&raw mut s);
            {
                rt::temp!(t, Status);
                Status::assign_move((*this).result, {
                    prefix(t.p(), &raw const s, string_view::of(c"Invalid value in aggregate"));
                    t.live()
                });
            }
        }
        'at_once: {
            if !Status::ok((*this).result) {
                break 'at_once;
            }
            let mut s = rt::room!(Status);
            InRangeImpl::<u8>::validate_corpus_value(
                &raw mut s,
                get_copy_u8::<10, 1360>(&raw const (*(*this).this_).inner),
                get_a::<u8, 16, 10>((*this).corpus_value),
            );
            let _s = rt::guard(&raw mut s);
            {
                rt::temp!(t, Status);
                Status::assign_move((*this).result, {
                    prefix(t.p(), &raw const s, string_view::of(c"Invalid value in aggregate"));
                    t.live()
                });
            }
        }
        'at_once: {
            if !Status::ok((*this).result) {
                break 'at_once;
            }
            let mut s = rt::room!(Status);
            InRangeImpl::<u8>::validate_corpus_value(
                &raw mut s,
                get_copy_u8::<11, 1496>(&raw const (*(*this).this_).inner),
                get_a::<u8, 16, 11>((*this).corpus_value),
            );
            let _s = rt::guard(&raw mut s);
            {
                rt::temp!(t, Status);
                Status::assign_move((*this).result, {
                    prefix(t.p(), &raw const s, string_view::of(c"Invalid value in aggregate"));
                    t.live()
                });
            }
        }
        'at_once: {
            if !Status::ok((*this).result) {
                break 'at_once;
            }
            let mut s = rt::room!(Status);
            InRangeImpl::<u8>::validate_corpus_value(
                &raw mut s,
                get_copy_u8::<12, 1632>(&raw const (*(*this).this_).inner),
                get_a::<u8, 16, 12>((*this).corpus_value),
            );
            let _s = rt::guard(&raw mut s);
            {
                rt::temp!(t, Status);
                Status::assign_move((*this).result, {
                    prefix(t.p(), &raw const s, string_view::of(c"Invalid value in aggregate"));
                    t.live()
                });
            }
        }
        'at_once: {
            if !Status::ok((*this).result) {
                break 'at_once;
            }
            let mut s = rt::room!(Status);
            InRangeImpl::<u8>::validate_corpus_value(
                &raw mut s,
                get_copy_u8::<13, 1768>(&raw const (*(*this).this_).inner),
                get_a::<u8, 16, 13>((*this).corpus_value),
            );
            let _s = rt::guard(&raw mut s);
            {
                rt::temp!(t, Status);
                Status::assign_move((*this).result, {
                    prefix(t.p(), &raw const s, string_view::of(c"Invalid value in aggregate"));
                    t.live()
                });
            }
        }
        'at_once: {
            if !Status::ok((*this).result) {
                break 'at_once;
            }
            let mut s = rt::room!(Status);
            InRangeImpl::<u8>::validate_corpus_value(
                &raw mut s,
                get_copy_u8::<14, 1904>(&raw const (*(*this).this_).inner),
                get_a::<u8, 16, 14>((*this).corpus_value),
            );
            let _s = rt::guard(&raw mut s);
            {
                rt::temp!(t, Status);
                Status::assign_move((*this).result, {
                    prefix(t.p(), &raw const s, string_view::of(c"Invalid value in aggregate"));
                    t.live()
                });
            }
        }
        'at_once: {
            if !Status::ok((*this).result) {
                break 'at_once;
            }
            let mut s = rt::room!(Status);
            InRangeImpl::<u8>::validate_corpus_value(
                &raw mut s,
                get_copy_u8::<15, 2040>(&raw const (*(*this).this_).inner),
                get_a::<u8, 16, 15>((*this).corpus_value),
            );
            let _s = rt::guard(&raw mut s);
            {
                rt::temp!(t, Status);
                Status::assign_move((*this).result, {
                    prefix(t.p(), &raw const s, string_view::of(c"Invalid value in aggregate"));
                    t.live()
                });
            }
        }
    }
}

impl AggregateOfImplValidateCorpusValueClosureSimd128 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) {
        'at_once: {
            if !Status::ok((*this).result) {
                break 'at_once;
            }
            let mut s = rt::room!(Status);
            Domain::<Simd128>::validate_corpus_value_2::<ReversibleMapImplArbitrarySimdClosure>(
                &raw mut s,
                get_copy_0_tuple::<Domain<Simd128>, Domain<Simd128>, Domain<Simd128>>(
                    &raw const (*(*this).this_).inner,
                ),
                get_copy_0_tuple::<CopyableAny, CopyableAny, CopyableAny>((*this).corpus_value),
            );
            let _s = rt::guard(&raw mut s);
            {
                rt::temp!(t, Status);
                Status::assign_move((*this).result, {
                    prefix(t.p(), &raw const s, string_view::of(c"Invalid value in aggregate"));
                    t.live()
                });
            }
        }
        'at_once: {
            if !Status::ok((*this).result) {
                break 'at_once;
            }
            let mut s = rt::room!(Status);
            Domain::<Simd128>::validate_corpus_value_2::<ReversibleMapImplArbitrarySimdClosure>(
                &raw mut s,
                get_copy_1_tuple::<Domain<Simd128>, Domain<Simd128>, Domain<Simd128>>(
                    &raw const (*(*this).this_).inner,
                ),
                get_copy_1_tuple::<CopyableAny, CopyableAny, CopyableAny>((*this).corpus_value),
            );
            let _s = rt::guard(&raw mut s);
            {
                rt::temp!(t, Status);
                Status::assign_move((*this).result, {
                    prefix(t.p(), &raw const s, string_view::of(c"Invalid value in aggregate"));
                    t.live()
                });
            }
        }
        'at_once: {
            if !Status::ok((*this).result) {
                break 'at_once;
            }
            let mut s = rt::room!(Status);
            Domain::<Simd128>::validate_corpus_value_2::<ReversibleMapImplArbitrarySimdClosure>(
                &raw mut s,
                get_copy_2_2::<Domain<Simd128>, Domain<Simd128>, Domain<Simd128>>(&raw const (*(*this).this_).inner),
                get_copy_2_2::<CopyableAny, CopyableAny, CopyableAny>((*this).corpus_value),
            );
            let _s = rt::guard(&raw mut s);
            {
                rt::temp!(t, Status);
                Status::assign_move((*this).result, {
                    prefix(t.p(), &raw const s, string_view::of(c"Invalid value in aggregate"));
                    t.live()
                });
            }
        }
    }
}

impl AggregateOfImplValidateCorpusValueClosure<AggregateOfImplU8SequenceContainerOfImplBool, TupleI32I32U8Allocator> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
        i_4: integral_constant<usize>,
    ) {
        'at_once: {
            if !Status::ok((*this).result) {
                break 'at_once;
            }
            let mut s = rt::room!(Status);
            ArbitraryImpl::<i32>::validate_corpus_value(
                &raw mut s,
                get_copy_0_4::<ArbitraryImpl<i32>, ArbitraryImpl<i32>, SequenceContainerOfImplU8, ArbitraryImplBool>(
                    &raw const (*(*this).this_).inner,
                ),
                get_copy_0_3::<i32, i32, vector<u8, allocator<u8>>, bool>((*this).corpus_value),
            );
            let _s = rt::guard(&raw mut s);
            {
                rt::temp!(t, Status);
                Status::assign_move((*this).result, {
                    prefix(t.p(), &raw const s, string_view::of(c"Invalid value in aggregate"));
                    t.live()
                });
            }
        }
        'at_once: {
            if !Status::ok((*this).result) {
                break 'at_once;
            }
            let mut s = rt::room!(Status);
            ArbitraryImpl::<i32>::validate_corpus_value(
                &raw mut s,
                get_copy_1_4::<ArbitraryImpl<i32>, ArbitraryImpl<i32>, SequenceContainerOfImplU8, ArbitraryImplBool>(
                    &raw const (*(*this).this_).inner,
                ),
                get_copy_1_3::<i32, i32, vector<u8, allocator<u8>>, bool>((*this).corpus_value),
            );
            let _s = rt::guard(&raw mut s);
            {
                rt::temp!(t, Status);
                Status::assign_move((*this).result, {
                    prefix(t.p(), &raw const s, string_view::of(c"Invalid value in aggregate"));
                    t.live()
                });
            }
        }
        'at_once: {
            if !Status::ok((*this).result) {
                break 'at_once;
            }
            let mut s = rt::room!(Status);
            ContainerOfImplBaseU8::validate_corpus_value::<u8>(
                &raw mut s,
                get_copy_2::<
                    ArbitraryImpl<i32>,
                    ArbitraryImpl<i32>,
                    SequenceContainerOfImplU8,
                    ArbitraryImplBool,
                    SequenceContainerOfImplU8,
                    2,
                    224,
                >(&raw const (*(*this).this_).inner) as *const ContainerOfImplBaseU8,
                get_copy_2_tuple::<i32, i32, vector<u8, allocator<u8>>, bool>((*this).corpus_value),
            );
            let _s = rt::guard(&raw mut s);
            {
                rt::temp!(t, Status);
                Status::assign_move((*this).result, {
                    prefix(t.p(), &raw const s, string_view::of(c"Invalid value in aggregate"));
                    t.live()
                });
            }
        }
        'at_once: {
            if !Status::ok((*this).result) {
                break 'at_once;
            }
            let mut s = rt::room!(Status);
            ArbitraryImplBool::validate_corpus_value(
                &raw mut s,
                get_copy_2::<
                    ArbitraryImpl<i32>,
                    ArbitraryImpl<i32>,
                    SequenceContainerOfImplU8,
                    ArbitraryImplBool,
                    ArbitraryImplBool,
                    3,
                    584,
                >(&raw const (*(*this).this_).inner),
                get_copy_3_2::<i32, i32, vector<u8, allocator<u8>>, bool>((*this).corpus_value),
            );
            let _s = rt::guard(&raw mut s);
            {
                rt::temp!(t, Status);
                Status::assign_move((*this).result, {
                    prefix(t.p(), &raw const s, string_view::of(c"Invalid value in aggregate"));
                    t.live()
                });
            }
        }
    }
}

impl AggregateOfImplValidateCorpusValueClosure<AggregateOfImplU8SequenceContainerOfImplI32, TupleI32I32U8> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) {
        'at_once: {
            if !Status::ok((*this).result) {
                break 'at_once;
            }
            let mut s = rt::room!(Status);
            ArbitraryImpl::<i32>::validate_corpus_value(
                &raw mut s,
                get_copy_0_tuple_2::<ArbitraryImpl<i32>, ArbitraryImpl<i32>, SequenceContainerOfImplU8>(
                    &raw const (*(*this).this_).inner,
                ),
                get_copy_0_tuple::<i32, i32, vector<u8, allocator<u8>>>((*this).corpus_value),
            );
            let _s = rt::guard(&raw mut s);
            {
                rt::temp!(t, Status);
                Status::assign_move((*this).result, {
                    prefix(t.p(), &raw const s, string_view::of(c"Invalid value in aggregate"));
                    t.live()
                });
            }
        }
        'at_once: {
            if !Status::ok((*this).result) {
                break 'at_once;
            }
            let mut s = rt::room!(Status);
            ArbitraryImpl::<i32>::validate_corpus_value(
                &raw mut s,
                get_copy_1_tuple_2::<ArbitraryImpl<i32>, ArbitraryImpl<i32>, SequenceContainerOfImplU8>(
                    &raw const (*(*this).this_).inner,
                ),
                get_copy_1_tuple::<i32, i32, vector<u8, allocator<u8>>>((*this).corpus_value),
            );
            let _s = rt::guard(&raw mut s);
            {
                rt::temp!(t, Status);
                Status::assign_move((*this).result, {
                    prefix(t.p(), &raw const s, string_view::of(c"Invalid value in aggregate"));
                    t.live()
                });
            }
        }
        'at_once: {
            if !Status::ok((*this).result) {
                break 'at_once;
            }
            let mut s = rt::room!(Status);
            ContainerOfImplBaseU8::validate_corpus_value::<u8>(
                &raw mut s,
                get_copy_2_3::<ArbitraryImpl<i32>, ArbitraryImpl<i32>, SequenceContainerOfImplU8, 224>(
                    &raw const (*(*this).this_).inner,
                ) as *const ContainerOfImplBaseU8,
                get_copy_2_2::<i32, i32, vector<u8, allocator<u8>>>((*this).corpus_value),
            );
            let _s = rt::guard(&raw mut s);
            {
                rt::temp!(t, Status);
                Status::assign_move((*this).result, {
                    prefix(t.p(), &raw const s, string_view::of(c"Invalid value in aggregate"));
                    t.live()
                });
            }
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
    pub unsafe fn call(
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
        i_4: integral_constant<usize>,
    ) {
        'at_once: {
            if !Status::ok((*this).result) {
                break 'at_once;
            }
            let mut s = rt::room!(Status);
            ElementOfImplWasmOpcode::validate_corpus_value(
                &raw mut s,
                get_copy_0_4::<
                    ElementOfImplWasmOpcode,
                    AggregateOfImplSimd128DomainSimd128,
                    InRangeImpl<i32>,
                    ArbitraryImplBool,
                >(&raw const (*(*this).this_).inner),
                *get_copy_0_3::<ElementOfImplCorpusType, tuple<CopyableAny, CopyableAny, CopyableAny>, i32, bool>(
                    (*this).corpus_value,
                ),
            );
            let _s = rt::guard(&raw mut s);
            {
                rt::temp!(t, Status);
                Status::assign_move((*this).result, {
                    prefix(t.p(), &raw const s, string_view::of(c"Invalid value in aggregate"));
                    t.live()
                });
            }
        }
        'at_once: {
            if !Status::ok((*this).result) {
                break 'at_once;
            }
            let mut s = rt::room!(Status);
            AggregateOfImplSimd128DomainSimd128::validate_corpus_value(
                &raw mut s,
                get_copy_1_4::<
                    ElementOfImplWasmOpcode,
                    AggregateOfImplSimd128DomainSimd128,
                    InRangeImpl<i32>,
                    ArbitraryImplBool,
                >(&raw const (*(*this).this_).inner),
                get_copy_1_3::<ElementOfImplCorpusType, tuple<CopyableAny, CopyableAny, CopyableAny>, i32, bool>(
                    (*this).corpus_value,
                ),
            );
            let _s = rt::guard(&raw mut s);
            {
                rt::temp!(t, Status);
                Status::assign_move((*this).result, {
                    prefix(t.p(), &raw const s, string_view::of(c"Invalid value in aggregate"));
                    t.live()
                });
            }
        }
        'at_once: {
            if !Status::ok((*this).result) {
                break 'at_once;
            }
            let mut s = rt::room!(Status);
            InRangeImpl::<i32>::validate_corpus_value(
                &raw mut s,
                get_copy_2::<
                    ElementOfImplWasmOpcode,
                    AggregateOfImplSimd128DomainSimd128,
                    InRangeImpl<i32>,
                    ArbitraryImplBool,
                    InRangeImpl<i32>,
                    2,
                    160,
                >(&raw const (*(*this).this_).inner),
                get_copy_2_tuple::<ElementOfImplCorpusType, tuple<CopyableAny, CopyableAny, CopyableAny>, i32, bool>(
                    (*this).corpus_value,
                ),
            );
            let _s = rt::guard(&raw mut s);
            {
                rt::temp!(t, Status);
                Status::assign_move((*this).result, {
                    prefix(t.p(), &raw const s, string_view::of(c"Invalid value in aggregate"));
                    t.live()
                });
            }
        }
        'at_once: {
            if !Status::ok((*this).result) {
                break 'at_once;
            }
            let mut s = rt::room!(Status);
            ArbitraryImplBool::validate_corpus_value(
                &raw mut s,
                get_copy_2::<
                    ElementOfImplWasmOpcode,
                    AggregateOfImplSimd128DomainSimd128,
                    InRangeImpl<i32>,
                    ArbitraryImplBool,
                    ArbitraryImplBool,
                    3,
                    296,
                >(&raw const (*(*this).this_).inner),
                get_copy_3_2::<ElementOfImplCorpusType, tuple<CopyableAny, CopyableAny, CopyableAny>, i32, bool>(
                    (*this).corpus_value,
                ),
            );
            let _s = rt::guard(&raw mut s);
            {
                rt::temp!(t, Status);
                Status::assign_move((*this).result, {
                    prefix(t.p(), &raw const s, string_view::of(c"Invalid value in aggregate"));
                    t.live()
                });
            }
        }
    }
}

impl AggregateOfImplValidateCorpusValueClosureFloat32 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) {
        'at_once: {
            if !Status::ok((*this).result) {
                break 'at_once;
            }
            let mut s = rt::room!(Status);
            ElementOfImplWasmOpcode::validate_corpus_value(
                &raw mut s,
                get_copy_0_tuple_2::<ElementOfImplWasmOpcode, Domain<Float32>, Domain<Float32>>(
                    &raw const (*(*this).this_).inner,
                ),
                *get_copy_0_tuple::<ElementOfImplCorpusType, CopyableAny, CopyableAny>((*this).corpus_value),
            );
            let _s = rt::guard(&raw mut s);
            {
                rt::temp!(t, Status);
                Status::assign_move((*this).result, {
                    prefix(t.p(), &raw const s, string_view::of(c"Invalid value in aggregate"));
                    t.live()
                });
            }
        }
        'at_once: {
            if !Status::ok((*this).result) {
                break 'at_once;
            }
            let mut s = rt::room!(Status);
            Domain::<Float32>::validate_corpus_value_2::<ReversibleMapImplArbitraryFloat32Closure>(
                &raw mut s,
                get_copy_1_tuple_2::<ElementOfImplWasmOpcode, Domain<Float32>, Domain<Float32>>(
                    &raw const (*(*this).this_).inner,
                ),
                get_copy_1_tuple::<ElementOfImplCorpusType, CopyableAny, CopyableAny>((*this).corpus_value),
            );
            let _s = rt::guard(&raw mut s);
            {
                rt::temp!(t, Status);
                Status::assign_move((*this).result, {
                    prefix(t.p(), &raw const s, string_view::of(c"Invalid value in aggregate"));
                    t.live()
                });
            }
        }
        'at_once: {
            if !Status::ok((*this).result) {
                break 'at_once;
            }
            let mut s = rt::room!(Status);
            Domain::<Float32>::validate_corpus_value_2::<ReversibleMapImplArbitraryFloat32Closure>(
                &raw mut s,
                get_copy_2_3::<ElementOfImplWasmOpcode, Domain<Float32>, Domain<Float32>, 88>(
                    &raw const (*(*this).this_).inner,
                ),
                get_copy_2_2::<ElementOfImplCorpusType, CopyableAny, CopyableAny>((*this).corpus_value),
            );
            let _s = rt::guard(&raw mut s);
            {
                rt::temp!(t, Status);
                Status::assign_move((*this).result, {
                    prefix(t.p(), &raw const s, string_view::of(c"Invalid value in aggregate"));
                    t.live()
                });
            }
        }
    }
}

impl AggregateOfImplValidateCorpusValueClosureWasmOpcode {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
        i_4: integral_constant<usize>,
    ) {
        'at_once: {
            if !Status::ok((*this).result) {
                break 'at_once;
            }
            let mut s = rt::room!(Status);
            ElementOfImplWasmOpcode::validate_corpus_value(
                &raw mut s,
                get_copy_0_4::<
                    ElementOfImplWasmOpcode,
                    ElementOfImplWasmOpcode,
                    Domain<Simd128>,
                    FilterImpl<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>,
                >(&raw const (*(*this).this_).inner),
                *get_copy_0_3::<ElementOfImplCorpusType, ElementOfImplCorpusType, CopyableAny, CopyableAny>(
                    (*this).corpus_value,
                ),
            );
            let _s = rt::guard(&raw mut s);
            {
                rt::temp!(t, Status);
                Status::assign_move((*this).result, {
                    prefix(t.p(), &raw const s, string_view::of(c"Invalid value in aggregate"));
                    t.live()
                });
            }
        }
        'at_once: {
            if !Status::ok((*this).result) {
                break 'at_once;
            }
            let mut s = rt::room!(Status);
            ElementOfImplWasmOpcode::validate_corpus_value(
                &raw mut s,
                get_copy_1_4::<
                    ElementOfImplWasmOpcode,
                    ElementOfImplWasmOpcode,
                    Domain<Simd128>,
                    FilterImpl<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>,
                >(&raw const (*(*this).this_).inner),
                *get_copy_1_3::<ElementOfImplCorpusType, ElementOfImplCorpusType, CopyableAny, CopyableAny>(
                    (*this).corpus_value,
                ),
            );
            let _s = rt::guard(&raw mut s);
            {
                rt::temp!(t, Status);
                Status::assign_move((*this).result, {
                    prefix(t.p(), &raw const s, string_view::of(c"Invalid value in aggregate"));
                    t.live()
                });
            }
        }
        'at_once: {
            if !Status::ok((*this).result) {
                break 'at_once;
            }
            let mut s = rt::room!(Status);
            Domain::<Simd128>::validate_corpus_value_2::<ReversibleMapImplArbitrarySimdClosure>(
                &raw mut s,
                get_copy_2::<
                    ElementOfImplWasmOpcode,
                    ElementOfImplWasmOpcode,
                    Domain<Simd128>,
                    FilterImpl<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>,
                    Domain<Simd128>,
                    2,
                    160,
                >(&raw const (*(*this).this_).inner),
                get_copy_2_tuple::<ElementOfImplCorpusType, ElementOfImplCorpusType, CopyableAny, CopyableAny>(
                    (*this).corpus_value,
                ),
            );
            let _s = rt::guard(&raw mut s);
            {
                rt::temp!(t, Status);
                Status::assign_move((*this).result, {
                    prefix(t.p(), &raw const s, string_view::of(c"Invalid value in aggregate"));
                    t.live()
                });
            }
        }
        'at_once: {
            if !Status::ok((*this).result) {
                break 'at_once;
            }
            let mut s = rt::room!(Status);
            FilterImpl::<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>::validate_corpus_value(
                &raw mut s,
                get_copy_2::<
                    ElementOfImplWasmOpcode,
                    ElementOfImplWasmOpcode,
                    Domain<Simd128>,
                    FilterImpl<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>,
                    FilterImpl<vector<FuzzBinopOp, allocator<FuzzBinopOp>>>,
                    3,
                    168,
                >(&raw const (*(*this).this_).inner),
                get_copy_3_2::<ElementOfImplCorpusType, ElementOfImplCorpusType, CopyableAny, CopyableAny>(
                    (*this).corpus_value,
                ),
            );
            let _s = rt::guard(&raw mut s);
            {
                rt::temp!(t, Status);
                Status::assign_move((*this).result, {
                    prefix(t.p(), &raw const s, string_view::of(c"Invalid value in aggregate"));
                    t.live()
                });
            }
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
        i_10: integral_constant<usize>,
        i_11: integral_constant<usize>,
        i_12: integral_constant<usize>,
    ) {
        'at_once: {
            if !Status::ok((*this).result) {
                break 'at_once;
            }
            let mut s = rt::room!(Status);
            ElementOfImplWasmOpcode::validate_corpus_value(
                &raw mut s,
                get_copy_0_9::<
                    ElementOfImplWasmOpcode,
                    AggregateOfImplSimd128DomainSimd128Domain,
                    AggregateOfImplU8InRangeImplU8,
                    InRangeImpl<i32>,
                    ArbitraryImplBool,
                >(&raw const (*(*this).this_).inner),
                *get_copy_0_9::<
                    ElementOfImplCorpusType,
                    tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>,
                    array<u8, 16>,
                    i32,
                    bool,
                >((*this).corpus_value),
            );
            let _s = rt::guard(&raw mut s);
            {
                rt::temp!(t, Status);
                Status::assign_move((*this).result, {
                    prefix(t.p(), &raw const s, string_view::of(c"Invalid value in aggregate"));
                    t.live()
                });
            }
        }
        'at_once: {
            if !Status::ok((*this).result) {
                break 'at_once;
            }
            let mut s = rt::room!(Status);
            ElementOfImplWasmOpcode::validate_corpus_value(
                &raw mut s,
                get_copy_1_9::<
                    ElementOfImplWasmOpcode,
                    AggregateOfImplSimd128DomainSimd128Domain,
                    AggregateOfImplU8InRangeImplU8,
                    InRangeImpl<i32>,
                    ArbitraryImplBool,
                >(&raw const (*(*this).this_).inner),
                *get_copy_1_9::<
                    ElementOfImplCorpusType,
                    tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>,
                    array<u8, 16>,
                    i32,
                    bool,
                >((*this).corpus_value),
            );
            let _s = rt::guard(&raw mut s);
            {
                rt::temp!(t, Status);
                Status::assign_move((*this).result, {
                    prefix(t.p(), &raw const s, string_view::of(c"Invalid value in aggregate"));
                    t.live()
                });
            }
        }
        'at_once: {
            if !Status::ok((*this).result) {
                break 'at_once;
            }
            let mut s = rt::room!(Status);
            ElementOfImplWasmOpcode::validate_corpus_value(
                &raw mut s,
                get_copy_3::<
                    ElementOfImplWasmOpcode,
                    AggregateOfImplSimd128DomainSimd128Domain,
                    AggregateOfImplU8InRangeImplU8,
                    InRangeImpl<i32>,
                    ArbitraryImplBool,
                    ElementOfImplWasmOpcode,
                    2,
                    160,
                >(&raw const (*(*this).this_).inner),
                *get_copy_3::<
                    ElementOfImplCorpusType,
                    tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>,
                    array<u8, 16>,
                    i32,
                    bool,
                    ElementOfImplCorpusType,
                    2,
                    16,
                >((*this).corpus_value),
            );
            let _s = rt::guard(&raw mut s);
            {
                rt::temp!(t, Status);
                Status::assign_move((*this).result, {
                    prefix(t.p(), &raw const s, string_view::of(c"Invalid value in aggregate"));
                    t.live()
                });
            }
        }
        'at_once: {
            if !Status::ok((*this).result) {
                break 'at_once;
            }
            let mut s = rt::room!(Status);
            AggregateOfImplSimd128DomainSimd128Domain::validate_corpus_value(
                &raw mut s,
                get_copy_3::<
                    ElementOfImplWasmOpcode,
                    AggregateOfImplSimd128DomainSimd128Domain,
                    AggregateOfImplU8InRangeImplU8,
                    InRangeImpl<i32>,
                    ArbitraryImplBool,
                    AggregateOfImplSimd128DomainSimd128Domain,
                    3,
                    240,
                >(&raw const (*(*this).this_).inner),
                get_copy_3::<
                    ElementOfImplCorpusType,
                    tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>,
                    array<u8, 16>,
                    i32,
                    bool,
                    tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>,
                    3,
                    24,
                >((*this).corpus_value),
            );
            let _s = rt::guard(&raw mut s);
            {
                rt::temp!(t, Status);
                Status::assign_move((*this).result, {
                    prefix(t.p(), &raw const s, string_view::of(c"Invalid value in aggregate"));
                    t.live()
                });
            }
        }
        'at_once: {
            if !Status::ok((*this).result) {
                break 'at_once;
            }
            let mut s = rt::room!(Status);
            AggregateOfImplU8InRangeImplU8::validate_corpus_value(
                &raw mut s,
                get_copy_3::<
                    ElementOfImplWasmOpcode,
                    AggregateOfImplSimd128DomainSimd128Domain,
                    AggregateOfImplU8InRangeImplU8,
                    InRangeImpl<i32>,
                    ArbitraryImplBool,
                    AggregateOfImplU8InRangeImplU8,
                    4,
                    328,
                >(&raw const (*(*this).this_).inner),
                get_copy_3::<
                    ElementOfImplCorpusType,
                    tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>,
                    array<u8, 16>,
                    i32,
                    bool,
                    array<u8, 16>,
                    4,
                    88,
                >((*this).corpus_value),
            );
            let _s = rt::guard(&raw mut s);
            {
                rt::temp!(t, Status);
                Status::assign_move((*this).result, {
                    prefix(t.p(), &raw const s, string_view::of(c"Invalid value in aggregate"));
                    t.live()
                });
            }
        }
        'at_once: {
            if !Status::ok((*this).result) {
                break 'at_once;
            }
            let mut s = rt::room!(Status);
            AggregateOfImplU8InRangeImplU8::validate_corpus_value(
                &raw mut s,
                get_copy_3::<
                    ElementOfImplWasmOpcode,
                    AggregateOfImplSimd128DomainSimd128Domain,
                    AggregateOfImplU8InRangeImplU8,
                    InRangeImpl<i32>,
                    ArbitraryImplBool,
                    AggregateOfImplU8InRangeImplU8,
                    5,
                    2560,
                >(&raw const (*(*this).this_).inner),
                get_copy_3::<
                    ElementOfImplCorpusType,
                    tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>,
                    array<u8, 16>,
                    i32,
                    bool,
                    array<u8, 16>,
                    5,
                    104,
                >((*this).corpus_value),
            );
            let _s = rt::guard(&raw mut s);
            {
                rt::temp!(t, Status);
                Status::assign_move((*this).result, {
                    prefix(t.p(), &raw const s, string_view::of(c"Invalid value in aggregate"));
                    t.live()
                });
            }
        }
        'at_once: {
            if !Status::ok((*this).result) {
                break 'at_once;
            }
            let mut s = rt::room!(Status);
            AggregateOfImplU8InRangeImplU8::validate_corpus_value(
                &raw mut s,
                get_copy_3::<
                    ElementOfImplWasmOpcode,
                    AggregateOfImplSimd128DomainSimd128Domain,
                    AggregateOfImplU8InRangeImplU8,
                    InRangeImpl<i32>,
                    ArbitraryImplBool,
                    AggregateOfImplU8InRangeImplU8,
                    6,
                    4792,
                >(&raw const (*(*this).this_).inner),
                get_copy_3::<
                    ElementOfImplCorpusType,
                    tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>,
                    array<u8, 16>,
                    i32,
                    bool,
                    array<u8, 16>,
                    6,
                    120,
                >((*this).corpus_value),
            );
            let _s = rt::guard(&raw mut s);
            {
                rt::temp!(t, Status);
                Status::assign_move((*this).result, {
                    prefix(t.p(), &raw const s, string_view::of(c"Invalid value in aggregate"));
                    t.live()
                });
            }
        }
        'at_once: {
            if !Status::ok((*this).result) {
                break 'at_once;
            }
            let mut s = rt::room!(Status);
            AggregateOfImplU8InRangeImplU8::validate_corpus_value(
                &raw mut s,
                get_copy_3::<
                    ElementOfImplWasmOpcode,
                    AggregateOfImplSimd128DomainSimd128Domain,
                    AggregateOfImplU8InRangeImplU8,
                    InRangeImpl<i32>,
                    ArbitraryImplBool,
                    AggregateOfImplU8InRangeImplU8,
                    7,
                    7024,
                >(&raw const (*(*this).this_).inner),
                get_copy_3::<
                    ElementOfImplCorpusType,
                    tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>,
                    array<u8, 16>,
                    i32,
                    bool,
                    array<u8, 16>,
                    7,
                    136,
                >((*this).corpus_value),
            );
            let _s = rt::guard(&raw mut s);
            {
                rt::temp!(t, Status);
                Status::assign_move((*this).result, {
                    prefix(t.p(), &raw const s, string_view::of(c"Invalid value in aggregate"));
                    t.live()
                });
            }
        }
        'at_once: {
            if !Status::ok((*this).result) {
                break 'at_once;
            }
            let mut s = rt::room!(Status);
            AggregateOfImplU8InRangeImplU8::validate_corpus_value(
                &raw mut s,
                get_copy_3::<
                    ElementOfImplWasmOpcode,
                    AggregateOfImplSimd128DomainSimd128Domain,
                    AggregateOfImplU8InRangeImplU8,
                    InRangeImpl<i32>,
                    ArbitraryImplBool,
                    AggregateOfImplU8InRangeImplU8,
                    8,
                    9256,
                >(&raw const (*(*this).this_).inner),
                get_copy_3::<
                    ElementOfImplCorpusType,
                    tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>,
                    array<u8, 16>,
                    i32,
                    bool,
                    array<u8, 16>,
                    8,
                    152,
                >((*this).corpus_value),
            );
            let _s = rt::guard(&raw mut s);
            {
                rt::temp!(t, Status);
                Status::assign_move((*this).result, {
                    prefix(t.p(), &raw const s, string_view::of(c"Invalid value in aggregate"));
                    t.live()
                });
            }
        }
        'at_once: {
            if !Status::ok((*this).result) {
                break 'at_once;
            }
            let mut s = rt::room!(Status);
            AggregateOfImplU8InRangeImplU8::validate_corpus_value(
                &raw mut s,
                get_copy_3::<
                    ElementOfImplWasmOpcode,
                    AggregateOfImplSimd128DomainSimd128Domain,
                    AggregateOfImplU8InRangeImplU8,
                    InRangeImpl<i32>,
                    ArbitraryImplBool,
                    AggregateOfImplU8InRangeImplU8,
                    9,
                    11488,
                >(&raw const (*(*this).this_).inner),
                get_copy_3::<
                    ElementOfImplCorpusType,
                    tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>,
                    array<u8, 16>,
                    i32,
                    bool,
                    array<u8, 16>,
                    9,
                    168,
                >((*this).corpus_value),
            );
            let _s = rt::guard(&raw mut s);
            {
                rt::temp!(t, Status);
                Status::assign_move((*this).result, {
                    prefix(t.p(), &raw const s, string_view::of(c"Invalid value in aggregate"));
                    t.live()
                });
            }
        }
        'at_once: {
            if !Status::ok((*this).result) {
                break 'at_once;
            }
            let mut s = rt::room!(Status);
            InRangeImpl::<i32>::validate_corpus_value(
                &raw mut s,
                get_copy_3::<
                    ElementOfImplWasmOpcode,
                    AggregateOfImplSimd128DomainSimd128Domain,
                    AggregateOfImplU8InRangeImplU8,
                    InRangeImpl<i32>,
                    ArbitraryImplBool,
                    InRangeImpl<i32>,
                    10,
                    13720,
                >(&raw const (*(*this).this_).inner),
                get_copy_3::<
                    ElementOfImplCorpusType,
                    tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>,
                    array<u8, 16>,
                    i32,
                    bool,
                    i32,
                    10,
                    184,
                >((*this).corpus_value),
            );
            let _s = rt::guard(&raw mut s);
            {
                rt::temp!(t, Status);
                Status::assign_move((*this).result, {
                    prefix(t.p(), &raw const s, string_view::of(c"Invalid value in aggregate"));
                    t.live()
                });
            }
        }
        'at_once: {
            if !Status::ok((*this).result) {
                break 'at_once;
            }
            let mut s = rt::room!(Status);
            ArbitraryImplBool::validate_corpus_value(
                &raw mut s,
                get_copy_3::<
                    ElementOfImplWasmOpcode,
                    AggregateOfImplSimd128DomainSimd128Domain,
                    AggregateOfImplU8InRangeImplU8,
                    InRangeImpl<i32>,
                    ArbitraryImplBool,
                    ArbitraryImplBool,
                    11,
                    13856,
                >(&raw const (*(*this).this_).inner),
                get_copy_3::<
                    ElementOfImplCorpusType,
                    tuple_4<CopyableAny, CopyableAny, CopyableAny, CopyableAny>,
                    array<u8, 16>,
                    i32,
                    bool,
                    bool,
                    11,
                    188,
                >((*this).corpus_value),
            );
            let _s = rt::guard(&raw mut s);
            {
                rt::temp!(t, Status);
                Status::assign_move((*this).result, {
                    prefix(t.p(), &raw const s, string_view::of(c"Invalid value in aggregate"));
                    t.live()
                });
            }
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
        'at_once: {
            if !Status::ok((*this).result) {
                break 'at_once;
            }
            let mut s = rt::room!(Status);
            ElementOfImplWasmOpcode::validate_corpus_value(
                &raw mut s,
                get_copy_0_10::<
                    ElementOfImplWasmOpcode,
                    AggregateOfImplSimd128,
                    OneOfImplI32,
                    InRangeImpl<u8>,
                    InRangeImpl<i32>,
                    ArbitraryImplBool,
                >(&raw const (*(*this).this_).inner),
                *get_copy_0_10::<
                    ElementOfImplCorpusType,
                    TupleCopyableAnyCopyableAny,
                    variant_2<__traits_2<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>,
                    u8,
                    i32,
                    bool,
                >((*this).corpus_value),
            );
            let _s = rt::guard(&raw mut s);
            {
                rt::temp!(t, Status);
                Status::assign_move((*this).result, {
                    prefix(t.p(), &raw const s, string_view::of(c"Invalid value in aggregate"));
                    t.live()
                });
            }
        }
        'at_once: {
            if !Status::ok((*this).result) {
                break 'at_once;
            }
            let mut s = rt::room!(Status);
            ElementOfImplWasmOpcode::validate_corpus_value(
                &raw mut s,
                get_copy_1_10::<
                    ElementOfImplWasmOpcode,
                    AggregateOfImplSimd128,
                    OneOfImplI32,
                    InRangeImpl<u8>,
                    InRangeImpl<i32>,
                    ArbitraryImplBool,
                >(&raw const (*(*this).this_).inner),
                *get_copy_1_10::<
                    ElementOfImplCorpusType,
                    TupleCopyableAnyCopyableAny,
                    variant_2<__traits_2<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>,
                    u8,
                    i32,
                    bool,
                >((*this).corpus_value),
            );
            let _s = rt::guard(&raw mut s);
            {
                rt::temp!(t, Status);
                Status::assign_move((*this).result, {
                    prefix(t.p(), &raw const s, string_view::of(c"Invalid value in aggregate"));
                    t.live()
                });
            }
        }
        'at_once: {
            if !Status::ok((*this).result) {
                break 'at_once;
            }
            let mut s = rt::room!(Status);
            ElementOfImplWasmOpcode::validate_corpus_value(
                &raw mut s,
                get_copy_4::<
                    ElementOfImplWasmOpcode,
                    AggregateOfImplSimd128,
                    OneOfImplI32,
                    InRangeImpl<u8>,
                    InRangeImpl<i32>,
                    ArbitraryImplBool,
                    ElementOfImplWasmOpcode,
                    2,
                    160,
                >(&raw const (*(*this).this_).inner),
                *get_copy_4::<
                    ElementOfImplCorpusType,
                    TupleCopyableAnyCopyableAny,
                    variant_2<__traits_2<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>,
                    u8,
                    i32,
                    bool,
                    ElementOfImplCorpusType,
                    2,
                    16,
                >((*this).corpus_value),
            );
            let _s = rt::guard(&raw mut s);
            {
                rt::temp!(t, Status);
                Status::assign_move((*this).result, {
                    prefix(t.p(), &raw const s, string_view::of(c"Invalid value in aggregate"));
                    t.live()
                });
            }
        }
        'at_once: {
            if !Status::ok((*this).result) {
                break 'at_once;
            }
            let mut s = rt::room!(Status);
            ElementOfImplWasmOpcode::validate_corpus_value(
                &raw mut s,
                get_copy_4::<
                    ElementOfImplWasmOpcode,
                    AggregateOfImplSimd128,
                    OneOfImplI32,
                    InRangeImpl<u8>,
                    InRangeImpl<i32>,
                    ArbitraryImplBool,
                    ElementOfImplWasmOpcode,
                    3,
                    240,
                >(&raw const (*(*this).this_).inner),
                *get_copy_4::<
                    ElementOfImplCorpusType,
                    TupleCopyableAnyCopyableAny,
                    variant_2<__traits_2<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>,
                    u8,
                    i32,
                    bool,
                    ElementOfImplCorpusType,
                    3,
                    24,
                >((*this).corpus_value),
            );
            let _s = rt::guard(&raw mut s);
            {
                rt::temp!(t, Status);
                Status::assign_move((*this).result, {
                    prefix(t.p(), &raw const s, string_view::of(c"Invalid value in aggregate"));
                    t.live()
                });
            }
        }
        'at_once: {
            if !Status::ok((*this).result) {
                break 'at_once;
            }
            let mut s = rt::room!(Status);
            AggregateOfImplSimd128::validate_corpus_value_tuple::<CopyableAny, CopyableAny>(
                &raw mut s,
                get_copy_4::<
                    ElementOfImplWasmOpcode,
                    AggregateOfImplSimd128,
                    OneOfImplI32,
                    InRangeImpl<u8>,
                    InRangeImpl<i32>,
                    ArbitraryImplBool,
                    AggregateOfImplSimd128,
                    4,
                    320,
                >(&raw const (*(*this).this_).inner),
                get_copy_4::<
                    ElementOfImplCorpusType,
                    TupleCopyableAnyCopyableAny,
                    variant_2<__traits_2<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>,
                    u8,
                    i32,
                    bool,
                    TupleCopyableAnyCopyableAny,
                    4,
                    32,
                >((*this).corpus_value),
            );
            let _s = rt::guard(&raw mut s);
            {
                rt::temp!(t, Status);
                Status::assign_move((*this).result, {
                    prefix(t.p(), &raw const s, string_view::of(c"Invalid value in aggregate"));
                    t.live()
                });
            }
        }
        'at_once: {
            if !Status::ok((*this).result) {
                break 'at_once;
            }
            let mut s = rt::room!(Status);
            OneOfImplI32::validate_corpus_value(
                &raw mut s,
                get_copy_4::<
                    ElementOfImplWasmOpcode,
                    AggregateOfImplSimd128,
                    OneOfImplI32,
                    InRangeImpl<u8>,
                    InRangeImpl<i32>,
                    ArbitraryImplBool,
                    OneOfImplI32,
                    5,
                    392,
                >(&raw const (*(*this).this_).inner),
                get_copy_4::<
                    ElementOfImplCorpusType,
                    TupleCopyableAnyCopyableAny,
                    variant_2<__traits_2<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>,
                    u8,
                    i32,
                    bool,
                    variant_2<__traits_2<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>,
                    5,
                    64,
                >((*this).corpus_value),
            );
            let _s = rt::guard(&raw mut s);
            {
                rt::temp!(t, Status);
                Status::assign_move((*this).result, {
                    prefix(t.p(), &raw const s, string_view::of(c"Invalid value in aggregate"));
                    t.live()
                });
            }
        }
        'at_once: {
            if !Status::ok((*this).result) {
                break 'at_once;
            }
            let mut s = rt::room!(Status);
            InRangeImpl::<u8>::validate_corpus_value(
                &raw mut s,
                get_copy_4::<
                    ElementOfImplWasmOpcode,
                    AggregateOfImplSimd128,
                    OneOfImplI32,
                    InRangeImpl<u8>,
                    InRangeImpl<i32>,
                    ArbitraryImplBool,
                    InRangeImpl<u8>,
                    6,
                    640,
                >(&raw const (*(*this).this_).inner),
                get_copy_4::<
                    ElementOfImplCorpusType,
                    TupleCopyableAnyCopyableAny,
                    variant_2<__traits_2<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>,
                    u8,
                    i32,
                    bool,
                    u8,
                    6,
                    80,
                >((*this).corpus_value),
            );
            let _s = rt::guard(&raw mut s);
            {
                rt::temp!(t, Status);
                Status::assign_move((*this).result, {
                    prefix(t.p(), &raw const s, string_view::of(c"Invalid value in aggregate"));
                    t.live()
                });
            }
        }
        'at_once: {
            if !Status::ok((*this).result) {
                break 'at_once;
            }
            let mut s = rt::room!(Status);
            InRangeImpl::<i32>::validate_corpus_value(
                &raw mut s,
                get_copy_4::<
                    ElementOfImplWasmOpcode,
                    AggregateOfImplSimd128,
                    OneOfImplI32,
                    InRangeImpl<u8>,
                    InRangeImpl<i32>,
                    ArbitraryImplBool,
                    InRangeImpl<i32>,
                    7,
                    776,
                >(&raw const (*(*this).this_).inner),
                get_copy_4::<
                    ElementOfImplCorpusType,
                    TupleCopyableAnyCopyableAny,
                    variant_2<__traits_2<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>,
                    u8,
                    i32,
                    bool,
                    i32,
                    7,
                    84,
                >((*this).corpus_value),
            );
            let _s = rt::guard(&raw mut s);
            {
                rt::temp!(t, Status);
                Status::assign_move((*this).result, {
                    prefix(t.p(), &raw const s, string_view::of(c"Invalid value in aggregate"));
                    t.live()
                });
            }
        }
        'at_once: {
            if !Status::ok((*this).result) {
                break 'at_once;
            }
            let mut s = rt::room!(Status);
            ArbitraryImplBool::validate_corpus_value(
                &raw mut s,
                get_copy_4::<
                    ElementOfImplWasmOpcode,
                    AggregateOfImplSimd128,
                    OneOfImplI32,
                    InRangeImpl<u8>,
                    InRangeImpl<i32>,
                    ArbitraryImplBool,
                    ArbitraryImplBool,
                    8,
                    912,
                >(&raw const (*(*this).this_).inner),
                get_copy_4::<
                    ElementOfImplCorpusType,
                    TupleCopyableAnyCopyableAny,
                    variant_2<__traits_2<ElementOfImplCorpusType, i32>, UnionElementOfImplCorpusTypeI32>,
                    u8,
                    i32,
                    bool,
                    bool,
                    8,
                    88,
                >((*this).corpus_value),
            );
            let _s = rt::guard(&raw mut s);
            {
                rt::temp!(t, Status);
                Status::assign_move((*this).result, {
                    prefix(t.p(), &raw const s, string_view::of(c"Invalid value in aggregate"));
                    t.live()
                });
            }
        }
    }
}

impl AggregateOfImplValidateCorpusValueClosure<AggregateOfImplU8, TupleU8ElementOfImplCorpusType> {
    #[inline]
    pub unsafe fn call_edge_spec(this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>) {
        'at_once: {
            if !Status::ok((*this).result) {
                break 'at_once;
            }
            let mut s = rt::room!(Status);
            ArbitraryImpl::<u8>::validate_corpus_value(
                &raw mut s,
                get_copy_edge_kind_0(&raw const (*(*this).this_).inner),
                get_copy_element_of_impl_corpus_type_0_u8((*this).corpus_value),
            );
            let _s = rt::guard(&raw mut s);
            {
                rt::temp!(t, Status);
                Status::assign_move((*this).result, {
                    prefix(t.p(), &raw const s, string_view::of(c"Invalid value in aggregate"));
                    t.live()
                });
            }
        }
        'at_once: {
            if !Status::ok((*this).result) {
                break 'at_once;
            }
            let mut s = rt::room!(Status);
            <ElementOfImpl<EdgeKind>>::validate_corpus_value(
                &raw mut s,
                get_copy_edge_kind_1(&raw const (*(*this).this_).inner),
                *get_copy_element_of_impl_corpus_type_1_u8((*this).corpus_value),
            );
            let _s = rt::guard(&raw mut s);
            {
                rt::temp!(t, Status);
                Status::assign_move((*this).result, {
                    prefix(t.p(), &raw const s, string_view::of(c"Invalid value in aggregate"));
                    t.live()
                });
            }
        }
    }
}

impl AggregateOfImplValidateCorpusValueClosure<AggregateOfImplDriverActionSpec, TupleU8ListTupleU8> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) {
        'at_once: {
            if !Status::ok((*this).result) {
                break 'at_once;
            }
            let mut s = rt::room!(Status);
            ContainerOfImplBaseU8InRangeImpl::validate_corpus_value(
                &raw mut s,
                get_copy_0_tuple_2::<
                    SequenceContainerOfImplSourceModuleSpec,
                    SequenceContainerOfImplSyntheticModuleKind,
                    SequenceContainerOfImplDriverActionSpec,
                >(&raw const (*(*this).this_).inner) as *const ContainerOfImplBaseU8InRangeImpl,
                get_copy_0_tuple_2::<
                    list<TupleU8ListU8, allocator<TupleU8ListU8>>,
                    list<ElementOfImplCorpusType, allocator<usize>>,
                    list<TupleElementOfImplCorpusTypeU8, allocator<TupleElementOfImplCorpusTypeU8>>,
                >((*this).corpus_value),
            );
            let _s = rt::guard(&raw mut s);
            {
                rt::temp!(t, Status);
                Status::assign_move((*this).result, {
                    prefix(t.p(), &raw const s, string_view::of(c"Invalid value in aggregate"));
                    t.live()
                });
            }
        }
        'at_once: {
            if !Status::ok((*this).result) {
                break 'at_once;
            }
            let mut s = rt::room!(Status);
            ContainerOfImplBaseSyntheticModuleKind::validate_corpus_value_synthetic_module_kind(
                &raw mut s,
                get_copy_1_tuple_2::<
                    SequenceContainerOfImplSourceModuleSpec,
                    SequenceContainerOfImplSyntheticModuleKind,
                    SequenceContainerOfImplDriverActionSpec,
                >(&raw const (*(*this).this_).inner) as *const ContainerOfImplBaseSyntheticModuleKind,
                get_copy_1_tuple_2::<
                    list<TupleU8ListU8, allocator<TupleU8ListU8>>,
                    list<ElementOfImplCorpusType, allocator<usize>>,
                    list<TupleElementOfImplCorpusTypeU8, allocator<TupleElementOfImplCorpusTypeU8>>,
                >((*this).corpus_value),
            );
            let _s = rt::guard(&raw mut s);
            {
                rt::temp!(t, Status);
                Status::assign_move((*this).result, {
                    prefix(t.p(), &raw const s, string_view::of(c"Invalid value in aggregate"));
                    t.live()
                });
            }
        }
        'at_once: {
            if !Status::ok((*this).result) {
                break 'at_once;
            }
            let mut s = rt::room!(Status);
            ContainerOfImplBaseDriverActionSpec::validate_corpus_value(
                &raw mut s,
                get_copy_2_3::<
                    SequenceContainerOfImplSourceModuleSpec,
                    SequenceContainerOfImplSyntheticModuleKind,
                    SequenceContainerOfImplDriverActionSpec,
                    1880,
                >(&raw const (*(*this).this_).inner) as *const ContainerOfImplBaseDriverActionSpec,
                get_copy_2_3::<
                    list<TupleU8ListU8, allocator<TupleU8ListU8>>,
                    list<ElementOfImplCorpusType, allocator<usize>>,
                    list<TupleElementOfImplCorpusTypeU8, allocator<TupleElementOfImplCorpusTypeU8>>,
                    48,
                >((*this).corpus_value),
            );
            let _s = rt::guard(&raw mut s);
            {
                rt::temp!(t, Status);
                Status::assign_move((*this).result, {
                    prefix(t.p(), &raw const s, string_view::of(c"Invalid value in aggregate"));
                    t.live()
                });
            }
        }
    }
}

impl AggregateOfImplValidateCorpusValueClosure<AggregateOfImplU8InRangeImplSourceModuleSpec, TupleU8ListU8> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
        i_4: integral_constant<usize>,
        i_5: integral_constant<usize>,
    ) {
        'at_once: {
            if !Status::ok((*this).result) {
                break 'at_once;
            }
            let mut s = rt::room!(Status);
            ContainerOfImplBaseEdgeSpec::validate_corpus_value(
                &raw mut s,
                get_copy_0_7::<
                    SequenceContainerOfImplEdgeSpec,
                    ElementOfImpl<DefaultExportKind>,
                    InRangeImpl<u8>,
                    AggregateOfImplU8ArbitraryImpl,
                    SequenceContainerOfImplStmtSpec,
                >(&raw const (*(*this).this_).inner) as *const ContainerOfImplBaseEdgeSpec,
                get_copy_0_7::<
                    list<TupleU8ElementOfImplCorpusType, allocator<TupleU8ElementOfImplCorpusType>>,
                    ElementOfImplCorpusType,
                    u8,
                    tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>,
                    ListElementOfImplCorpusType,
                >((*this).corpus_value),
            );
            let _s = rt::guard(&raw mut s);
            {
                rt::temp!(t, Status);
                Status::assign_move((*this).result, {
                    prefix(t.p(), &raw const s, string_view::of(c"Invalid value in aggregate"));
                    t.live()
                });
            }
        }
        'at_once: {
            if !Status::ok((*this).result) {
                break 'at_once;
            }
            let mut s = rt::room!(Status);
            <ElementOfImpl<DefaultExportKind>>::validate_corpus_value(
                &raw mut s,
                get_copy_1_8::<
                    SequenceContainerOfImplEdgeSpec,
                    ElementOfImpl<DefaultExportKind>,
                    InRangeImpl<u8>,
                    AggregateOfImplU8ArbitraryImpl,
                    SequenceContainerOfImplStmtSpec,
                >(&raw const (*(*this).this_).inner),
                *get_copy_1_8::<
                    list<TupleU8ElementOfImplCorpusType, allocator<TupleU8ElementOfImplCorpusType>>,
                    ElementOfImplCorpusType,
                    u8,
                    tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>,
                    ListElementOfImplCorpusType,
                >((*this).corpus_value),
            );
            let _s = rt::guard(&raw mut s);
            {
                rt::temp!(t, Status);
                Status::assign_move((*this).result, {
                    prefix(t.p(), &raw const s, string_view::of(c"Invalid value in aggregate"));
                    t.live()
                });
            }
        }
        'at_once: {
            if !Status::ok((*this).result) {
                break 'at_once;
            }
            let mut s = rt::room!(Status);
            InRangeImpl::<u8>::validate_corpus_value(
                &raw mut s,
                get_copy_tuple::<
                    SequenceContainerOfImplEdgeSpec,
                    ElementOfImpl<DefaultExportKind>,
                    InRangeImpl<u8>,
                    AggregateOfImplU8ArbitraryImpl,
                    SequenceContainerOfImplStmtSpec,
                    InRangeImpl<u8>,
                    2,
                    464,
                >(&raw const (*(*this).this_).inner),
                get_copy_tuple::<
                    list<TupleU8ElementOfImplCorpusType, allocator<TupleU8ElementOfImplCorpusType>>,
                    ElementOfImplCorpusType,
                    u8,
                    tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>,
                    ListElementOfImplCorpusType,
                    u8,
                    2,
                    32,
                >((*this).corpus_value),
            );
            let _s = rt::guard(&raw mut s);
            {
                rt::temp!(t, Status);
                Status::assign_move((*this).result, {
                    prefix(t.p(), &raw const s, string_view::of(c"Invalid value in aggregate"));
                    t.live()
                });
            }
        }
        'at_once: {
            if !Status::ok((*this).result) {
                break 'at_once;
            }
            let mut s = rt::room!(Status);
            AggregateOfImplU8ArbitraryImpl::validate_corpus_value(
                &raw mut s,
                get_copy_tuple::<
                    SequenceContainerOfImplEdgeSpec,
                    ElementOfImpl<DefaultExportKind>,
                    InRangeImpl<u8>,
                    AggregateOfImplU8ArbitraryImpl,
                    SequenceContainerOfImplStmtSpec,
                    AggregateOfImplU8ArbitraryImpl,
                    3,
                    600,
                >(&raw const (*(*this).this_).inner),
                get_copy_tuple::<
                    list<TupleU8ElementOfImplCorpusType, allocator<TupleU8ElementOfImplCorpusType>>,
                    ElementOfImplCorpusType,
                    u8,
                    tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>,
                    ListElementOfImplCorpusType,
                    tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>,
                    3,
                    40,
                >((*this).corpus_value),
            );
            let _s = rt::guard(&raw mut s);
            {
                rt::temp!(t, Status);
                Status::assign_move((*this).result, {
                    prefix(t.p(), &raw const s, string_view::of(c"Invalid value in aggregate"));
                    t.live()
                });
            }
        }
        'at_once: {
            if !Status::ok((*this).result) {
                break 'at_once;
            }
            let mut s = rt::room!(Status);
            ContainerOfImplBaseOpKind::validate_corpus_value(
                &raw mut s,
                get_copy_tuple::<
                    SequenceContainerOfImplEdgeSpec,
                    ElementOfImpl<DefaultExportKind>,
                    InRangeImpl<u8>,
                    AggregateOfImplU8ArbitraryImpl,
                    SequenceContainerOfImplStmtSpec,
                    SequenceContainerOfImplStmtSpec,
                    4,
                    928,
                >(&raw const (*(*this).this_).inner) as *const ContainerOfImplBaseOpKind,
                get_copy_tuple::<
                    list<TupleU8ElementOfImplCorpusType, allocator<TupleU8ElementOfImplCorpusType>>,
                    ElementOfImplCorpusType,
                    u8,
                    tuple<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>,
                    ListElementOfImplCorpusType,
                    ListElementOfImplCorpusType,
                    4,
                    64,
                >((*this).corpus_value),
            );
            let _s = rt::guard(&raw mut s);
            {
                rt::temp!(t, Status);
                Status::assign_move((*this).result, {
                    prefix(t.p(), &raw const s, string_view::of(c"Invalid value in aggregate"));
                    t.live()
                });
            }
        }
    }
}

impl AggregateOfImplValidateCorpusValueClosureOpKind {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
        i_4: integral_constant<usize>,
    ) {
        'at_once: {
            if !Status::ok((*this).result) {
                break 'at_once;
            }
            let mut s = rt::room!(Status);
            <ElementOfImpl<WrapperKind>>::validate_corpus_value(
                &raw mut s,
                get_copy_0_4::<
                    ElementOfImpl<WrapperKind>,
                    ElementOfImpl<OpKind>,
                    ElementOfImpl<OpKind>,
                    ArbitraryImpl<u8>,
                >(&raw const (*(*this).this_).inner),
                *get_copy_0_3::<ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType, u8>(
                    (*this).corpus_value,
                ),
            );
            let _s = rt::guard(&raw mut s);
            {
                rt::temp!(t, Status);
                Status::assign_move((*this).result, {
                    prefix(t.p(), &raw const s, string_view::of(c"Invalid value in aggregate"));
                    t.live()
                });
            }
        }
        'at_once: {
            if !Status::ok((*this).result) {
                break 'at_once;
            }
            let mut s = rt::room!(Status);
            <ElementOfImpl<OpKind>>::validate_corpus_value(
                &raw mut s,
                get_copy_1_4::<
                    ElementOfImpl<WrapperKind>,
                    ElementOfImpl<OpKind>,
                    ElementOfImpl<OpKind>,
                    ArbitraryImpl<u8>,
                >(&raw const (*(*this).this_).inner),
                *get_copy_1_3::<ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType, u8>(
                    (*this).corpus_value,
                ),
            );
            let _s = rt::guard(&raw mut s);
            {
                rt::temp!(t, Status);
                Status::assign_move((*this).result, {
                    prefix(t.p(), &raw const s, string_view::of(c"Invalid value in aggregate"));
                    t.live()
                });
            }
        }
        'at_once: {
            if !Status::ok((*this).result) {
                break 'at_once;
            }
            let mut s = rt::room!(Status);
            <ElementOfImpl<OpKind>>::validate_corpus_value(
                &raw mut s,
                get_copy_2::<
                    ElementOfImpl<WrapperKind>,
                    ElementOfImpl<OpKind>,
                    ElementOfImpl<OpKind>,
                    ArbitraryImpl<u8>,
                    ElementOfImpl<OpKind>,
                    2,
                    160,
                >(&raw const (*(*this).this_).inner),
                *get_copy_2_tuple::<ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType, u8>(
                    (*this).corpus_value,
                ),
            );
            let _s = rt::guard(&raw mut s);
            {
                rt::temp!(t, Status);
                Status::assign_move((*this).result, {
                    prefix(t.p(), &raw const s, string_view::of(c"Invalid value in aggregate"));
                    t.live()
                });
            }
        }
        'at_once: {
            if !Status::ok((*this).result) {
                break 'at_once;
            }
            let mut s = rt::room!(Status);
            ArbitraryImpl::<u8>::validate_corpus_value(
                &raw mut s,
                get_copy_2::<
                    ElementOfImpl<WrapperKind>,
                    ElementOfImpl<OpKind>,
                    ElementOfImpl<OpKind>,
                    ArbitraryImpl<u8>,
                    ArbitraryImpl<u8>,
                    3,
                    240,
                >(&raw const (*(*this).this_).inner),
                get_copy_3_2::<ElementOfImplCorpusType, ElementOfImplCorpusType, ElementOfImplCorpusType, u8>(
                    (*this).corpus_value,
                ),
            );
            let _s = rt::guard(&raw mut s);
            {
                rt::temp!(t, Status);
                Status::assign_move((*this).result, {
                    prefix(t.p(), &raw const s, string_view::of(c"Invalid value in aggregate"));
                    t.live()
                });
            }
        }
    }
}

impl AggregateOfImplValidateCorpusValueClosureU8 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) {
        'at_once: {
            if !Status::ok((*this).result) {
                break 'at_once;
            }
            let mut s = rt::room!(Status);
            <ElementOfImpl<ThenSettleKind>>::validate_corpus_value(
                &raw mut s,
                get_copy_0_tuple_2::<ElementOfImpl<ThenSettleKind>, ElementOfImpl<OpKind>, ArbitraryImpl<u8>>(
                    &raw const (*(*this).this_).inner,
                ),
                *get_copy_0_tuple::<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>((*this).corpus_value),
            );
            let _s = rt::guard(&raw mut s);
            {
                rt::temp!(t, Status);
                Status::assign_move((*this).result, {
                    prefix(t.p(), &raw const s, string_view::of(c"Invalid value in aggregate"));
                    t.live()
                });
            }
        }
        'at_once: {
            if !Status::ok((*this).result) {
                break 'at_once;
            }
            let mut s = rt::room!(Status);
            <ElementOfImpl<OpKind>>::validate_corpus_value(
                &raw mut s,
                get_copy_1_tuple_2::<ElementOfImpl<ThenSettleKind>, ElementOfImpl<OpKind>, ArbitraryImpl<u8>>(
                    &raw const (*(*this).this_).inner,
                ),
                *get_copy_1_tuple::<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>((*this).corpus_value),
            );
            let _s = rt::guard(&raw mut s);
            {
                rt::temp!(t, Status);
                Status::assign_move((*this).result, {
                    prefix(t.p(), &raw const s, string_view::of(c"Invalid value in aggregate"));
                    t.live()
                });
            }
        }
        'at_once: {
            if !Status::ok((*this).result) {
                break 'at_once;
            }
            let mut s = rt::room!(Status);
            ArbitraryImpl::<u8>::validate_corpus_value(
                &raw mut s,
                get_copy_2_3::<ElementOfImpl<ThenSettleKind>, ElementOfImpl<OpKind>, ArbitraryImpl<u8>, 160>(
                    &raw const (*(*this).this_).inner,
                ),
                get_copy_2_2::<ElementOfImplCorpusType, ElementOfImplCorpusType, u8>((*this).corpus_value),
            );
            let _s = rt::guard(&raw mut s);
            {
                rt::temp!(t, Status);
                Status::assign_move((*this).result, {
                    prefix(t.p(), &raw const s, string_view::of(c"Invalid value in aggregate"));
                    t.live()
                });
            }
        }
    }
}

impl AggregateOfImplValidateCorpusValueClosure<AggregateOfImpl_2, tuple_1_4> {
    #[inline]
    pub unsafe fn call_yes(this: *const Self, i: integral_constant<usize>) {
        'at_once: {
            if !Status::ok((*this).result) {
                break 'at_once;
            }
            let mut s = rt::room!(Status);
            <ElementOfImpl<ValueType>>::validate_corpus_value(
                &raw mut s,
                get_copy_value_type(&raw const (*(*this).this_).inner),
                *get_copy_tuple_5((*this).corpus_value),
            );
            let _s = rt::guard(&raw mut s);
            {
                rt::temp!(t, Status);
                Status::assign_move((*this).result, {
                    prefix(t.p(), &raw const s, string_view::of(c"Invalid value in aggregate"));
                    t.live()
                });
            }
        }
    }
}

impl AggregateOfImplValidateCorpusValueClosure<AggregateOfImplSubType, TupleVariant> {
    #[inline]
    pub unsafe fn call_recursion_group(this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>) {
        'at_once: {
            if !Status::ok((*this).result) {
                break 'at_once;
            }
            let mut s = rt::room!(Status);
            ContainerOfImplBaseSubType::validate_corpus_value(
                &raw mut s,
                get_copy_bool_element_of_impl_0(&raw const (*(*this).this_).inner) as *const ContainerOfImplBaseSubType,
                get_copy_element_of_impl_corpus_type_0_variant((*this).corpus_value),
            );
            let _s = rt::guard(&raw mut s);
            {
                rt::temp!(t, Status);
                Status::assign_move((*this).result, {
                    prefix(t.p(), &raw const s, string_view::of(c"Invalid value in aggregate"));
                    t.live()
                });
            }
        }
        'at_once: {
            if !Status::ok((*this).result) {
                break 'at_once;
            }
            let mut s = rt::room!(Status);
            ElementOfImpl::<bool, VectorBool>::validate_corpus_value(
                &raw mut s,
                get_copy_bool_element_of_impl_1(&raw const (*(*this).this_).inner),
                *get_copy_element_of_impl_corpus_type_1_variant((*this).corpus_value),
            );
            let _s = rt::guard(&raw mut s);
            {
                rt::temp!(t, Status);
                Status::assign_move((*this).result, {
                    prefix(t.p(), &raw const s, string_view::of(c"Invalid value in aggregate"));
                    t.live()
                });
            }
        }
    }
}

impl rt::Destroy for AggregateOfImplI32ArbitraryImpl {
    #[inline(always)]
    unsafe fn destroy(this: *mut AggregateOfImplI32ArbitraryImpl) { AggregateOfImplI32ArbitraryImpl::destroy(this) }
}

impl rt::Destroy for AggregateOfImplU8InRangeImplU8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut AggregateOfImplU8InRangeImplU8) { AggregateOfImplU8InRangeImplU8::destroy(this) }
}

impl rt::Destroy for AggregateOfImplSimd128 {
    #[inline(always)]
    unsafe fn destroy(this: *mut AggregateOfImplSimd128) { AggregateOfImplSimd128::destroy(this) }
}

impl rt::Destroy for AggregateOfImplSimd128DomainSimd128 {
    #[inline(always)]
    unsafe fn destroy(this: *mut AggregateOfImplSimd128DomainSimd128) {
        AggregateOfImplSimd128DomainSimd128::destroy(this)
    }
}

impl rt::Destroy for AggregateOfImplSimd128DomainSimd128Domain {
    #[inline(always)]
    unsafe fn destroy(this: *mut AggregateOfImplSimd128DomainSimd128Domain) {
        AggregateOfImplSimd128DomainSimd128Domain::destroy(this)
    }
}

impl rt::Destroy for AggregateOfImplStringValue {
    #[inline(always)]
    unsafe fn destroy(this: *mut AggregateOfImplStringValue) { AggregateOfImplStringValue::destroy(this) }
}

impl rt::Destroy for AggregateOfImplU8SequenceContainerOfImplBool {
    #[inline(always)]
    unsafe fn destroy(this: *mut AggregateOfImplU8SequenceContainerOfImplBool) {
        AggregateOfImplU8SequenceContainerOfImplBool::destroy(this)
    }
}

impl rt::Destroy for AggregateOfImplU8SequenceContainerOfImplI32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut AggregateOfImplU8SequenceContainerOfImplI32) {
        AggregateOfImplU8SequenceContainerOfImplI32::destroy(this)
    }
}

impl rt::Destroy for AggregateOfImplI32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut AggregateOfImplI32) { AggregateOfImplI32::destroy_2(this) }
}

impl rt::Destroy for AggregateOfImplI32InRangeImplSimd128 {
    #[inline(always)]
    unsafe fn destroy(this: *mut AggregateOfImplI32InRangeImplSimd128) {
        AggregateOfImplI32InRangeImplSimd128::destroy(this)
    }
}

impl rt::Destroy for AggregateOfImplI32Set {
    #[inline(always)]
    unsafe fn destroy(this: *mut AggregateOfImplI32Set) { AggregateOfImplI32Set::destroy(this) }
}

impl rt::Destroy for AggregateOfImplStringStringSequenceContainerOfImpl {
    #[inline(always)]
    unsafe fn destroy(this: *mut AggregateOfImplStringStringSequenceContainerOfImpl) {
        AggregateOfImplStringStringSequenceContainerOfImpl::destroy(this)
    }
}

impl rt::Destroy for AggregateOfImplU8Domain {
    #[inline(always)]
    unsafe fn destroy(this: *mut AggregateOfImplU8Domain) { AggregateOfImplU8Domain::destroy(this) }
}

impl rt::Destroy for AggregateOfImplU16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut AggregateOfImplU16) { AggregateOfImplU16::destroy(this) }
}

impl rt::Destroy for AggregateOfImplStringStringBasicString {
    #[inline(always)]
    unsafe fn destroy(this: *mut AggregateOfImplStringStringBasicString) {
        AggregateOfImplStringStringBasicString::destroy(this)
    }
}

impl rt::Destroy for AggregateOfImplFn {
    #[inline(always)]
    unsafe fn destroy(this: *mut AggregateOfImplFn) { AggregateOfImplFn::destroy(this) }
}

impl rt::Destroy for AggregateOfImplI32Vector {
    #[inline(always)]
    unsafe fn destroy(this: *mut AggregateOfImplI32Vector) { AggregateOfImplI32Vector::destroy(this) }
}

impl rt::Destroy for AggregateOfImplModule {
    #[inline(always)]
    unsafe fn destroy(this: *mut AggregateOfImplModule) { AggregateOfImplModule::destroy(this) }
}

impl rt::Destroy for AggregateOfImplModuleGraphSpec {
    #[inline(always)]
    unsafe fn destroy(this: *mut AggregateOfImplModuleGraphSpec) { AggregateOfImplModuleGraphSpec::destroy(this) }
}

impl rt::Destroy for AggregateOfImplI32InRangeImplWasmOpcode {
    #[inline(always)]
    unsafe fn destroy(this: *mut AggregateOfImplI32InRangeImplWasmOpcode) {
        AggregateOfImplI32InRangeImplWasmOpcode::destroy(this)
    }
}

impl rt::Destroy for AggregateOfImplFloat32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut AggregateOfImplFloat32) { AggregateOfImplFloat32::destroy(this) }
}

impl rt::Destroy for AggregateOfImplWasmOpcode {
    #[inline(always)]
    unsafe fn destroy(this: *mut AggregateOfImplWasmOpcode) { AggregateOfImplWasmOpcode::destroy(this) }
}

impl rt::Destroy for AggregateOfImplSimd128DomainFuzzBinopOp {
    #[inline(always)]
    unsafe fn destroy(this: *mut AggregateOfImplSimd128DomainFuzzBinopOp) {
        AggregateOfImplSimd128DomainFuzzBinopOp::destroy(this)
    }
}

impl rt::Destroy for AggregateOfImplWasmOpcodeElementOfImplSimd128 {
    #[inline(always)]
    unsafe fn destroy(this: *mut AggregateOfImplWasmOpcodeElementOfImplSimd128) {
        AggregateOfImplWasmOpcodeElementOfImplSimd128::destroy(this)
    }
}

impl rt::Destroy for AggregateOfImplWasmOpcodeElementOfImplWasmOpcode {
    #[inline(always)]
    unsafe fn destroy(this: *mut AggregateOfImplWasmOpcodeElementOfImplWasmOpcode) {
        AggregateOfImplWasmOpcodeElementOfImplWasmOpcode::destroy(this)
    }
}

impl rt::Destroy for AggregateOfImplDriverActionKind {
    #[inline(always)]
    unsafe fn destroy(this: *mut AggregateOfImplDriverActionKind) { AggregateOfImplDriverActionKind::destroy_2(this) }
}

impl rt::Destroy for AggregateOfImplU8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut AggregateOfImplU8) { AggregateOfImplU8::destroy_2(this) }
}

impl rt::Destroy for AggregateOfImplDriverActionSpec {
    #[inline(always)]
    unsafe fn destroy(this: *mut AggregateOfImplDriverActionSpec) { AggregateOfImplDriverActionSpec::destroy(this) }
}

impl rt::Destroy for AggregateOfImplU8InRangeImplSourceModuleSpec {
    #[inline(always)]
    unsafe fn destroy(this: *mut AggregateOfImplU8InRangeImplSourceModuleSpec) {
        AggregateOfImplU8InRangeImplSourceModuleSpec::destroy(this)
    }
}

impl rt::Destroy for AggregateOfImplOpKind {
    #[inline(always)]
    unsafe fn destroy(this: *mut AggregateOfImplOpKind) { AggregateOfImplOpKind::destroy(this) }
}

impl rt::Destroy for AggregateOfImplU8ArbitraryImpl {
    #[inline(always)]
    unsafe fn destroy(this: *mut AggregateOfImplU8ArbitraryImpl) { AggregateOfImplU8ArbitraryImpl::destroy(this) }
}

impl rt::Destroy for AggregateOfImplYes {
    #[inline(always)]
    unsafe fn destroy(this: *mut AggregateOfImplYes) { AggregateOfImplYes::destroy_2(this) }
}

impl rt::Destroy for AggregateOfImplConstructorOfClosure {
    #[inline(always)]
    unsafe fn destroy(this: *mut AggregateOfImplConstructorOfClosure) {
        AggregateOfImplConstructorOfClosure::destroy_2(this)
    }
}

impl rt::Destroy for AggregateOfImplValType {
    #[inline(always)]
    unsafe fn destroy(this: *mut AggregateOfImplValType) { AggregateOfImplValType::destroy(this) }
}

impl rt::Destroy for AggregateOfImplRecursionGroup {
    #[inline(always)]
    unsafe fn destroy(this: *mut AggregateOfImplRecursionGroup) { AggregateOfImplRecursionGroup::destroy(this) }
}

impl rt::Destroy for AggregateOfImpl_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut AggregateOfImpl_2) { AggregateOfImpl_2::destroy_2(this) }
}

impl rt::Destroy for AggregateOfImplSubType {
    #[inline(always)]
    unsafe fn destroy(this: *mut AggregateOfImplSubType) { AggregateOfImplSubType::destroy(this) }
}

impl rt::Destroy for AggregateOfImplFieldType {
    #[inline(always)]
    unsafe fn destroy(this: *mut AggregateOfImplFieldType) { AggregateOfImplFieldType::destroy_struct_type(this) }
}
