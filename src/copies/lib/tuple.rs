// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/tuple

use crate::include::v8_internal::CppHeapPointerTagRange;
use crate::lib::array::array;
use crate::lib::compare::{
    CmpUnspecifiedParam, SYNTH_THREE_WAY_STATIC, eq_strong_ordering_2, eq_weak_ordering, strong_ordering, weak_ordering,
};
use crate::lib::memory::{allocator, shared_ptr};
use crate::lib::optional::optional_2;
use crate::lib::ranges::transform_view;
use crate::lib::tree::{__tree_const_iterator, __tree_node};
use crate::lib::tuple::{
    TupleArray, TupleBoolLoopLabel, TupleBoolMoveObjectWord32,
    TupleBytecodeOperandNamesOperandBytecodeOperandNamesOperandCharacter,
    TupleBytecodeOperandNamesOperandBytecodeOperandNamesOperandTable, TupleBytecodeOperandNamesOperandCpOffsetTable,
    TupleBytecodeOperandNamesOperandIntegralConstant, TupleConstOrV, TupleI16I32U16_2, TupleI16I32U8, TupleI16U32Label,
    TupleI16U8, TupleI32, TupleI32I32Label_2, TupleI32I32U32, TupleI32IotaView, TupleI32NodeType, TupleImplBlock,
    TupleImplBytecodeOperandNamesOperand, TupleImplBytecodeOperandNamesOperandBytecodeOperandNamesOperandCharacter,
    TupleImplBytecodeOperandNamesOperandBytecodeOperandNamesOperandTable,
    TupleImplBytecodeOperandNamesOperandCpOffsetChar2, TupleImplBytecodeOperandNamesOperandCpOffsetMask,
    TupleImplBytecodeOperandNamesOperandCpOffsetTable, TupleImplBytecodeOperandNamesOperandOnEqualCharacter,
    TupleImplBytecodeOperandNamesOperandOnEqualCharacters, TupleImplBytecodeOperandNamesOperandOnFailure,
    TupleImplBytecodeOperandNamesOperandOnFailure_2, TupleImplBytecodeOperandNamesOperandOnFailure_3,
    TupleImplBytecodeOperandNamesOperandOnGreaterOrEqual, TupleImplBytecodeOperandNamesOperandOnInRange,
    TupleImplBytecodeOperandNamesOperandOnLessThan, TupleImplBytecodeOperandNamesOperandOnNotEqualCharacter,
    TupleImplBytecodeOperandNamesOperandOnNotEqualCharacters, TupleImplBytecodeOperandNamesOperandOnNotInRange,
    TupleImplI16I32U8, TupleImplI16U8, TupleImplLoopLabel, TupleImplRegisterSnapshotUsize, TupleImplU32, TupleImplU8,
    TupleImplUsize, TupleImplUsizeBytecodeOperandNamesOperand, TupleImplUsizeWord64, TupleImplWord32ConstOrVObject,
    TupleImplWord32ConstOrVWord32, TupleImplWord32SmallVectorWord32, TupleImplWord64ConstOrV, TupleInputMoveInputInput,
    TupleInputTaggedIndexTaggedI32, TupleInputTaggedIndexTaggedTaggedIndex, TupleLeafBlock, TupleLeafTrue,
    TupleLeafU8_1, TupleLeafValueType, TupleLeafWord32_0, TupleLeafWord64ConstOrV0, TupleLeafWord64ConstOrV1,
    TupleLoadOpKindRegisterRepresentation, TupleLoadOpKindWriteBarrierKind, TupleMaglevAssemblerCheckMapsWithMigration,
    TupleMaglevAssemblerMoveCheckMapsWithMigration, TupleMaglevAssemblerMoveRegisterRegister_2,
    TupleMaglevAssemblerRegisterRegister_2, TupleObjectWord32ConstOrV, TupleObjectWord32V, TupleObjectWord64ConstOrV,
    TupleOperationStateLiveness, TupleRegisterSnapshotRegisterRegister, TupleStructTypeCheckForNull, TupleU32,
    TupleU32Ref, TupleVV, TupleWasmCode, TupleWord64, __forward_args, __tuple_cat, __tuple_compare_equal,
    __tuple_compare_equal_assert_condition_1_assert_condition, __tuple_compare_equal_tuple, __tuple_impl_3,
    __tuple_leaf, forward_as_tuple_with_4_args, get_0_4, get_0_move, get_0_tuple, get_0_tuple_2, get_1_4, get_1_move,
    get_1_tuple, get_1_tuple_2, get_2_3, get_2_move, get_2_tuple, get_2_tuple_2, get_3, get_3_move, get_3_tuple,
    get_3_tuple_2, get_4, get_4_2, get_copy_0, get_copy_0_10, get_copy_0_2, get_copy_0_4, get_copy_0_5,
    get_copy_0_tuple, get_copy_1, get_copy_1_2, get_copy_1_4, get_copy_1_5, get_copy_1_move, get_copy_1_tuple,
    get_copy_2_2, get_copy_2_5, get_copy_2_6, get_copy_2_move, get_copy_2_tuple, get_copy_3_2, get_copy_3_3,
    get_copy_3_4, get_copy_3_tuple, get_copy_4_2, get_copy_4_tuple, get_copy_5,
    get_copy_bytecode_operand_names_operand_0,
    get_copy_bytecode_operand_names_operand_0_bytecode_operand_names_operand,
    get_copy_bytecode_operand_names_operand_0_bytecode_operand_names_operand_2,
    get_copy_bytecode_operand_names_operand_1,
    get_copy_bytecode_operand_names_operand_bytecode_operand_names_operand_2,
    get_copy_bytecode_operand_names_operand_bytecode_operand_names_operand_3,
    get_copy_bytecode_operand_names_operand_bytecode_operand_names_operand_4, get_copy_i32_0, get_copy_i32_1,
    get_copy_ptr_0, get_copy_ptr_1, get_mut_0, get_mut_0_2, get_mut_1, get_mut_1_2, get_mut_2_2, get_mut_tuple_ref_2,
    get_register_snapshot, tuple, tuple_0, tuple_1, tuple_1_2, tuple_1_3, tuple_1_4, tuple_2, tuple_3, tuple_4,
};
use crate::lib::type_traits::{__invoke_deref_closure, __type_list, integral_constant};
use crate::lib::utility::{
    PairWasmCodeVector, __integer_sequence, __integer_sequence_0, __integer_sequence_2, integer_sequence,
    integer_sequence_10, integer_sequence_2, integer_sequence_3, integer_sequence_4, integer_sequence_5,
    integer_sequence_7, pair,
};
use crate::lib::vector::vector;
use crate::src::base::iterator::{DerefClosure, DerefClosureBlock};
use crate::src::base::small_vector::SmallVector;
use crate::src::base::strong_alias::{LazyDeoptOnThrow, SharedFlag};
use crate::src::builtins::builtins_math_xsum::XsumResult;
use crate::src::codegen::label;
use crate::src::codegen::bailout_reason::AbortReason;
use crate::src::codegen::source_position::SourcePosition;
use crate::src::codegen::x64::register_x64;
use crate::src::codegen::x64::register_x64::XMMRegister;
use crate::src::common::globals::{
    AllocationAlignment, AllocationType, ConvertReceiverMode, CreateArgumentsType, MaybeAssignedFlag,
    NO_SOURCE_POSITION, TypedArrayAccessMode,
};
use crate::src::common::operation::Operation;
use crate::src::compiler::node;
use crate::src::compiler::backend::instruction::InstructionOperand;
use crate::src::compiler::common_operator::{DeoptimizeParameters, TrapId};
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::globals::StackCheckKind;
use crate::src::compiler::heap_refs::{
    HeapObjectRef, InternalizedStringRef, JSTypedArrayRef, MapRef, NameRef, NativeContextRef, OptionalMapRef,
    OptionalObjectRef, WeakHomomorphicFixedArrayRef, eq, eq_object_ref,
};
use crate::src::compiler::node::{Control, Effect};
use crate::src::compiler::simplified_operator::{
    ElementsTransition, ElementsTransitionWithMultipleSources, GrowFastElementsMode,
};
use crate::src::compiler::turboshaft::assembler::{
    AssemblerDataViewLoweringReducerVariableReducer, AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
    EmitProjectionReducer, Label, LabelBase_2, LoopLabel_2, ScopedVar,
};
use crate::src::compiler::turboshaft::dead_code_elimination_reducer::OperationStateLiveness;
use crate::src::compiler::turboshaft::deopt_data::FrameStateData;
use crate::src::compiler::turboshaft::graph::Block;
use crate::src::compiler::turboshaft::index::{Any, BlockIndex, ConstOrV, OpIndex, V, Word32, Word64};
use crate::src::compiler::turboshaft::operations::{
    ArgumentsLengthOpKind, AtomicWord32PairOpKind, BigIntBinopOpKind, BigIntComparisonOpKind, BigIntUnaryOpKind,
    ComparisonOpKind, ConstantOpKind, ConstantOpStorage, ConvertJSPrimitiveToUntaggedOpInputAssumptions,
    ConvertJSPrimitiveToUntaggedOpUntaggedKind, ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind, ConvertOpKind,
    DoubleArrayMinMaxOpKind, FindOrderedHashEntryOpKind, FloatBinopOpKind, FloatUnaryOpKind, FrameConstantOpKind,
    GenericBinopOpKind, GenericUnopOpKind, JSStackCheckOpKind, LoadOpKind, NewArrayOpKind, NumericKind,
    ObjectIsOpInputAssumptions, ObjectIsOpKind, OpEffects, OverflowCheckedBinopOpKind, OverflowCheckedUnaryOpKind,
    SameValueOpMode, ShiftOpKind, Simd128BinopOpKind, Simd128ExtractLaneOpKind, Simd128LoadPairDeinterleaveOpKind,
    Simd128ReduceOpKind, Simd128ReplaceLaneOpKind, Simd128ShiftOpKind, Simd128ShuffleOpKind, Simd128SplatOpKind,
    Simd128TernaryOpKind, Simd128TestOpKind, Simd128UnaryOpKind, Simd256BinopOpKind, Simd256ShiftOpKind,
    Simd256SplatOpKind, Simd256TernaryOpKind, Simd256UnaryOpKind, Simd256UnpackOpKind, StringAtOpKind,
    StringComparisonOpKind, StringToCaseIntlOpKind, StructSetOpKind, TSCallDescriptor,
    TruncateJSPrimitiveToUntaggedOpInputAssumptions, TruncateJSPrimitiveToUntaggedOpUntaggedKind,
    Word32PairBinopOpKind, Word64AddSub128BinopOpKind, Word64MulWideOpKind, WordBinopOpKind, WordUnaryOpKind,
};
use crate::src::compiler::turboshaft::representations::{
    FloatRepresentation, MemoryRepresentation, RegisterRepresentation, WordRepresentation,
};
use crate::src::compiler::turboshaft::sidetable::{FixedOpIndexSidetable, SparseOpIndexSideTable};
use crate::src::compiler::turboshaft::types::Type;
use crate::src::compiler::wasm_compiler_definitions::{CheckForNull, WasmTypeCheckConfig};
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::copies::lib::type_traits::{
    __invoke_fn_check_maps_with_migration_and_deopt, __invoke_fn_zone_label_ref_2, __invoke_fn_zone_label_ref_move,
    __invoke_get_argument_values_as_tuple_closure,
    __invoke_get_argument_values_as_tuple_closure_bytecode_operand_names_operand,
    __invoke_get_argument_values_as_tuple_closure_bytecode_operand_names_operand_bytecode_operand_names_operand,
    __invoke_get_argument_values_as_tuple_closure_bytecode_operand_names_operand_bytecode_operand_names_operand_2,
    __invoke_get_argument_values_as_tuple_closure_bytecode_operand_names_operand_get_argument_values_as_tuple_closure,
    __invoke_get_argument_values_as_tuple_closure_get_argument_values_as_tuple_closure,
    __invoke_get_argument_values_as_tuple_closure_get_argument_values_as_tuple_closure_2,
    __invoke_try_cse_closure_try_cse_closure,
};
use crate::src::copies::lib::utility::{
    __integer_sequence_10, __integer_sequence_3, __integer_sequence_4, __integer_sequence_5, __integer_sequence_9,
    integer_sequence_12, integer_sequence_20, integer_sequence_6,
};
use crate::src::deoptimizer::deoptimize_reason::DeoptimizeReason;
use crate::src::handles::handles::Handle_2;
use crate::src::interpreter::bytecode_flags_and_tokens::LiteralFlag;
use crate::src::interpreter::bytecode_generator::SlotKind;
use crate::src::interpreter::bytecode_register::Register;
use crate::src::maglev::maglev_assembler::{MaglevAssembler, MapCompare, ZoneLabelRef};
use crate::src::maglev::maglev_ir::{
    AssertCondition, BuiltinStringPrototypeCharCodeOrCodePointAtMode, CallWithSpreadArgsNoSpreadClosure,
    CheckMapsWithMigration, CheckMapsWithMigrationAndDeopt, CheckType, ConstructWithSpreadArgsNoSpreadClosure,
    DeoptFrame, Float64Ieee754BinaryIeee754Function, Float64Ieee754UnaryIeee754Function, Float64RoundKind,
    Float64ToSilencedFloat64, HandleNoHeapWritesInterrupt, HasInPrototypeChain, Input, IsArrayLength, LoadType, Node,
    NumberConversionMode, PropertyKey, RegisterSnapshot, StringEqualInputMode, ValueNode,
};
use crate::src::maglev::maglev_node_type::NodeType;
use crate::src::maglev::maglev_post_hoc_optimizations_processors::TryCSEClosure;
use crate::src::objects::abstract_code::AbstractCode;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::feedback_vector::FeedbackVector;
use crate::src::objects::fixed_primitive_array::ByteArray;
use crate::src::objects::instance_type::InstanceType;
use crate::src::objects::objects::{Object, ObjectConversion};
use crate::src::objects::property_details::PropertyConstness;
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{Tagged, TaggedSmi, TaggedTaggedIndex};
use crate::src::regexp::regexp_ast::StandardCharacterSet;
use crate::src::regexp::regexp_bytecodes::{
    BytecodeOperandNamesOperandAdvanceCpAndGoto, BytecodeOperandNamesOperandAdvanceCurrentPosition,
    BytecodeOperandNamesOperandAdvanceRegister, BytecodeOperandNamesOperandAndCheck4Chars,
    BytecodeOperandNamesOperandAndCheckNot4Chars, BytecodeOperandNamesOperandBacktrack,
    BytecodeOperandNamesOperandCheck4Chars, BytecodeOperandNamesOperandCheckAtStart,
    BytecodeOperandNamesOperandCheckBitInTable, BytecodeOperandNamesOperandCheckCharacter,
    BytecodeOperandNamesOperandCheckCharacterAfterAnd, BytecodeOperandNamesOperandCheckCharacterGT,
    BytecodeOperandNamesOperandCheckCharacterInRange, BytecodeOperandNamesOperandCheckCharacterLT,
    BytecodeOperandNamesOperandCheckCharacterNotInRange, BytecodeOperandNamesOperandCheckFixedLengthLoop,
    BytecodeOperandNamesOperandCheckNot4Chars, BytecodeOperandNamesOperandCheckNotAtStart,
    BytecodeOperandNamesOperandCheckNotBackRef, BytecodeOperandNamesOperandCheckNotBackRefBackward,
    BytecodeOperandNamesOperandCheckNotBackRefNoCase, BytecodeOperandNamesOperandCheckNotBackRefNoCaseBackward,
    BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicode,
    BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicodeBackward, BytecodeOperandNamesOperandCheckNotCharacter,
    BytecodeOperandNamesOperandCheckNotCharacterAfterAnd, BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd,
    BytecodeOperandNamesOperandCheckPosition, BytecodeOperandNamesOperandCheckSpecialClassRanges,
    BytecodeOperandNamesOperandClearRegisters, BytecodeOperandNamesOperandGoTo,
    BytecodeOperandNamesOperandIfRegisterEqPos, BytecodeOperandNamesOperandIfRegisterGE,
    BytecodeOperandNamesOperandIfRegisterLT, BytecodeOperandNamesOperandLoad2CurrentChars,
    BytecodeOperandNamesOperandLoad2CurrentCharsUnchecked, BytecodeOperandNamesOperandLoad4CurrentChars,
    BytecodeOperandNamesOperandLoad4CurrentCharsUnchecked, BytecodeOperandNamesOperandLoadCurrentCharacter,
    BytecodeOperandNamesOperandLoadCurrentCharacterUnchecked, BytecodeOperandNamesOperandPopRegister,
    BytecodeOperandNamesOperandPushBacktrack, BytecodeOperandNamesOperandPushRegister,
    BytecodeOperandNamesOperandReadCurrentPositionFromRegister,
    BytecodeOperandNamesOperandReadStackPointerFromRegister, BytecodeOperandNamesOperandSetCurrentPositionFromEnd,
    BytecodeOperandNamesOperandSetRegister, BytecodeOperandNamesOperandSkipUntilBitInTable,
    BytecodeOperandNamesOperandSkipUntilChar, BytecodeOperandNamesOperandSkipUntilCharAnd,
    BytecodeOperandNamesOperandSkipUntilCharOrChar, BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable,
    BytecodeOperandNamesOperandSkipUntilOneOfMasked, BytecodeOperandNamesOperandSkipUntilOneOfMasked3,
    BytecodeOperandNamesOperandWriteCurrentPositionToRegister, BytecodeOperandNamesOperandWriteStackPointerToRegister,
    BytecodeOperandsCheckBitInTable, BytecodeOperandsCheckNotCharacterAfterMinusAnd,
    BytecodeOperandsSkipUntilBitInTable, BytecodeOperandsSkipUntilChar, BytecodeOperandsSkipUntilGtOrNotBitInTable,
    BytecodeOperandsSkipUntilOneOfMasked, BytecodeOperandsSkipUntilOneOfMasked3,
};
use crate::src::regexp::regexp_code_generator::GetArgumentValuesAsTupleClosure;
use crate::src::regexp::regexp_macro_assembler::StackCheckFlag;
use crate::src::roots::roots::RootIndex;
use crate::src::sandbox::trusted_pointer_tag::TrustedPointerTag;
use crate::src::utils::boxed_float::Float64;
use crate::src::wasm::struct_types::StructType;
use crate::src::wasm::value_type::{ModuleTypeIndex, ValueType};
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::zone::zone_compact_set::ZoneCompactSet;
use crate::src::zone::zone_containers::ZoneVector;
use rt::{Place as _, Ptr, Text as _};
use std::marker::PhantomData;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::tuple::__tuple_impl;

#[inline]
pub unsafe fn __tuple_compare_equal_instruction_operand_1(
    __x: Ptr<tuple_2<Ptr<InstructionOperand>, Ptr<InstructionOperand>>>,
    __y: Ptr<tuple_2<Ptr<InstructionOperand>, Ptr<InstructionOperand>>>,
) -> bool {
    __tuple_compare_equal(__x, __y) && (*get_copy_0(__x)).eq(get_copy_0(__y))
}

#[inline]
pub unsafe fn __tuple_compare_equal_i32_1(__x: Ptr<TupleI32NodeType>, __y: Ptr<TupleI32NodeType>) -> bool {
    __tuple_compare_equal(__x, __y) && *get_copy_0_5(__x) == *get_copy_0_5(__y)
}

#[inline]
pub unsafe fn __tuple_compare_equal_u32(__x: Ptr<TupleI32NodeType>, __y: Ptr<TupleU32Ref>) -> bool {
    __tuple_compare_equal(__x, __y) && *get_copy_0_5(__x) as u32 == *get_copy_0_10(__y)
}

#[inline]
pub unsafe fn __tuple_compare_equal_float64(__x: Ptr<TupleFloat64>, __y: Ptr<TupleFloat64>) -> bool {
    __tuple_compare_equal(__x, __y) && (*get_copy_float64_0(__x)).eq(*get_copy_float64_0(__y))
}

#[inline]
pub unsafe fn __tuple_compare_equal_heap_object_ref(
    __x: Ptr<TupleHeapObjectRef>,
    __y: Ptr<TupleHeapObjectRef>,
) -> bool {
    __tuple_compare_equal(__x, __y)
        && eq_object_ref(get_copy_heap_object_ref_0(__x).base, get_copy_heap_object_ref_0(__y).base)
}

#[inline]
pub unsafe fn __tuple_compare_equal_internalized_string_ref(
    __x: Ptr<TupleInternalizedStringRef>,
    __y: Ptr<TupleInternalizedStringRef>,
) -> bool {
    __tuple_compare_equal(__x, __y)
        && eq_object_ref(
            get_copy_internalized_string_ref_0(__x).base.base.base.base,
            get_copy_internalized_string_ref_0(__y).base.base.base.base,
        )
}

#[inline]
pub unsafe fn __tuple_compare_equal_js_typed_array_ref_ref_1(
    __x: Ptr<TupleJSTypedArrayRef>,
    __y: Ptr<tuple_2<Ptr<JSTypedArrayRef>, Ptr<ElementsKind>>>,
) -> bool {
    __tuple_compare_equal(__x, __y)
        && eq_object_ref(get_copy_js_typed_array_ref_0(__x).base.base.base.base, get_copy_0(__y).base.base.base.base)
}

#[inline]
pub unsafe fn __tuple_compare_equal_js_typed_array_ref_tuple_1(
    __x: Ptr<TupleJSTypedArrayRef>,
    __y: Ptr<TupleJSTypedArrayRef>,
) -> bool {
    __tuple_compare_equal(__x, __y)
        && eq_object_ref(
            get_copy_js_typed_array_ref_0(__x).base.base.base.base,
            get_copy_js_typed_array_ref_0(__y).base.base.base.base,
        )
}

#[inline]
pub unsafe fn __tuple_compare_equal_name_ref_move_1(
    __x: Ptr<tuple_4<NameRef, WeakHomomorphicFixedArrayRef, i32, CheckType>>,
    __y: Ptr<tuple_4<Ptr<NameRef>, Ptr<WeakHomomorphicFixedArrayRef>, Ptr<i32>, Ptr<CheckType>>>,
) -> bool {
    __tuple_compare_equal(__x, __y) && eq_object_ref(get_copy_0_2(__x).base.base, get_copy_name_ref_move(__y).base.base)
}

#[inline]
pub unsafe fn __tuple_compare_equal_name_ref_tuple_1(
    __x: Ptr<tuple_4<NameRef, WeakHomomorphicFixedArrayRef, i32, CheckType>>,
    __y: Ptr<tuple_4<NameRef, WeakHomomorphicFixedArrayRef, i32, CheckType>>,
) -> bool {
    __tuple_compare_equal(__x, __y) && eq_object_ref(get_copy_0_2(__x).base.base, get_copy_0_2(__y).base.base)
}

#[inline]
pub unsafe fn __tuple_compare_equal_register_1(
    __x: Ptr<TupleRegisterNodeType>,
    __y: Ptr<TupleRegisterNodeType>,
) -> bool {
    __tuple_compare_equal(__x, __y) && (*get_copy_register_node_type_0(__x)).eq(*get_copy_register_node_type_0(__y))
}

#[inline]
pub unsafe fn __tuple_compare_equal_check_type_1(
    __x: Ptr<tuple<CheckType, InstanceType, InstanceType>>,
    __y: Ptr<tuple<CheckType, InstanceType, InstanceType>>,
) -> bool {
    __tuple_compare_equal(__x, __y) && *get_copy_0_tuple(__x) == *get_copy_0_tuple(__y)
}

#[inline]
pub unsafe fn __tuple_compare_equal_value_node(
    __x: Ptr<tuple_3<Ptr<ValueNode>>>,
    __y: Ptr<tuple_3<Ptr<ValueNode>>>,
) -> bool {
    __tuple_compare_equal(__x, __y) && *get_copy_i32_0(__x) == *get_copy_i32_0(__y)
}

#[inline]
pub unsafe fn __tuple_compare_equal_instruction_operand_2(
    __x: Ptr<tuple_2<Ptr<InstructionOperand>, Ptr<InstructionOperand>>>,
    __y: Ptr<tuple_2<Ptr<InstructionOperand>, Ptr<InstructionOperand>>>,
) -> bool {
    __tuple_compare_equal_instruction_operand_1(__x, __y) && (*get_copy_1(__x)).eq(get_copy_1(__y))
}

#[inline]
pub unsafe fn __tuple_compare_equal_i32_2(
    __x: Ptr<TupleI32DeoptimizeReason>,
    __y: Ptr<TupleI32DeoptimizeReason>,
) -> bool {
    __tuple_compare_equal_tuple(__x, __y)
        && *get_copy_i32_1_deoptimize_reason(__x) == *get_copy_i32_1_deoptimize_reason(__y)
}

#[inline]
pub unsafe fn __tuple_compare_equal_i32_2_2(
    __x: Ptr<TupleI32MaybeAssignedFlag>,
    __y: Ptr<TupleI32MaybeAssignedFlag>,
) -> bool {
    __tuple_compare_equal_tuple(__x, __y)
        && *get_copy_i32_1_maybe_assigned_flag(__x) == *get_copy_i32_1_maybe_assigned_flag(__y)
}

#[inline]
pub unsafe fn __tuple_compare_equal_i32_2_3(__x: Ptr<TupleI32NodeType>, __y: Ptr<TupleI32NodeType>) -> bool {
    __tuple_compare_equal_i32_1(__x, __y) && *get_copy_1_5(__x) == *get_copy_1_5(__y)
}

#[inline]
pub unsafe fn __tuple_compare_equal_js_typed_array_ref_ref_2(
    __x: Ptr<TupleJSTypedArrayRef>,
    __y: Ptr<tuple_2<Ptr<JSTypedArrayRef>, Ptr<ElementsKind>>>,
) -> bool {
    __tuple_compare_equal_js_typed_array_ref_ref_1(__x, __y) && *get_copy_js_typed_array_ref_1(__x) == *get_copy_1(__y)
}

#[inline]
pub unsafe fn __tuple_compare_equal_js_typed_array_ref_tuple_2(
    __x: Ptr<TupleJSTypedArrayRef>,
    __y: Ptr<TupleJSTypedArrayRef>,
) -> bool {
    __tuple_compare_equal_js_typed_array_ref_tuple_1(__x, __y)
        && *get_copy_js_typed_array_ref_1(__x) == *get_copy_js_typed_array_ref_1(__y)
}

#[inline]
pub unsafe fn __tuple_compare_equal_name_ref_move_2(
    __x: Ptr<tuple_4<NameRef, WeakHomomorphicFixedArrayRef, i32, CheckType>>,
    __y: Ptr<tuple_4<Ptr<NameRef>, Ptr<WeakHomomorphicFixedArrayRef>, Ptr<i32>, Ptr<CheckType>>>,
) -> bool {
    __tuple_compare_equal_name_ref_move_1(__x, __y)
        && eq_object_ref(get_copy_1_2(__x).base.base, get_copy_1_move(__y).base.base)
}

#[inline]
pub unsafe fn __tuple_compare_equal_name_ref_tuple_2(
    __x: Ptr<tuple_4<NameRef, WeakHomomorphicFixedArrayRef, i32, CheckType>>,
    __y: Ptr<tuple_4<NameRef, WeakHomomorphicFixedArrayRef, i32, CheckType>>,
) -> bool {
    __tuple_compare_equal_name_ref_tuple_1(__x, __y)
        && eq_object_ref(get_copy_1_2(__x).base.base, get_copy_1_2(__y).base.base)
}

#[inline]
pub unsafe fn __tuple_compare_equal_register_2(
    __x: Ptr<TupleRegisterNodeType>,
    __y: Ptr<TupleRegisterNodeType>,
) -> bool {
    __tuple_compare_equal_register_1(__x, __y)
        && *get_copy_register_node_type_1(__x) == *get_copy_register_node_type_1(__y)
}

#[inline]
pub unsafe fn __tuple_compare_equal_assert_condition(
    __x: Ptr<TupleAssertConditionAbortReason>,
    __y: Ptr<TupleAssertConditionAbortReason>,
) -> bool {
    __tuple_compare_equal_assert_condition_1_assert_condition(__x, __y)
        && *get_copy_assert_condition_1_abort_reason(__x) == *get_copy_assert_condition_1_abort_reason(__y)
}

#[inline]
pub unsafe fn __tuple_compare_equal_assert_condition_2(
    __x: Ptr<TupleAssertConditionDeoptimizeReason>,
    __y: Ptr<TupleAssertConditionDeoptimizeReason>,
) -> bool {
    __tuple_compare_equal_assert_condition_1_assert_condition(__x, __y)
        && *get_copy_assert_condition_1_deoptimize_reason(__x) == *get_copy_assert_condition_1_deoptimize_reason(__y)
}

#[inline]
pub unsafe fn __tuple_compare_equal_check_type_2(
    __x: Ptr<tuple<CheckType, InstanceType, InstanceType>>,
    __y: Ptr<tuple<CheckType, InstanceType, InstanceType>>,
) -> bool {
    __tuple_compare_equal_check_type_1(__x, __y) && *get_copy_1_tuple(__x) == *get_copy_1_tuple(__y)
}

#[inline]
pub unsafe fn __tuple_compare_equal_i32_3(__x: Ptr<TupleI32NodeType>, __y: Ptr<TupleI32NodeType>) -> bool {
    __tuple_compare_equal_i32_2_3(__x, __y) && *get_copy_2_6(__x) == *get_copy_2_6(__y)
}

#[inline]
pub unsafe fn __tuple_compare_equal_name_ref_move_3(
    __x: Ptr<tuple_4<NameRef, WeakHomomorphicFixedArrayRef, i32, CheckType>>,
    __y: Ptr<tuple_4<Ptr<NameRef>, Ptr<WeakHomomorphicFixedArrayRef>, Ptr<i32>, Ptr<CheckType>>>,
) -> bool {
    __tuple_compare_equal_name_ref_move_2(__x, __y) && *get_copy_2_tuple(__x) == *get_copy_2_move(__y)
}

#[inline]
pub unsafe fn __tuple_compare_equal_name_ref_tuple_3(
    __x: Ptr<tuple_4<NameRef, WeakHomomorphicFixedArrayRef, i32, CheckType>>,
    __y: Ptr<tuple_4<NameRef, WeakHomomorphicFixedArrayRef, i32, CheckType>>,
) -> bool {
    __tuple_compare_equal_name_ref_tuple_2(__x, __y) && *get_copy_2_tuple(__x) == *get_copy_2_tuple(__y)
}

#[inline]
pub unsafe fn __tuple_compare_equal_check_type_3(
    __x: Ptr<tuple<CheckType, InstanceType, InstanceType>>,
    __y: Ptr<tuple<CheckType, InstanceType, InstanceType>>,
) -> bool {
    __tuple_compare_equal_check_type_2(__x, __y) && *get_copy_2_2(__x) == *get_copy_2_2(__y)
}

#[inline]
pub unsafe fn __tuple_compare_equal_i32_4(__x: Ptr<TupleI32NodeType>, __y: Ptr<TupleI32NodeType>) -> bool {
    __tuple_compare_equal_i32_3(__x, __y) && (*get_copy_3_4(__x)).eq(*get_copy_3_4(__y))
}

#[inline]
pub unsafe fn __tuple_compare_equal_name_ref_move_4(
    __x: Ptr<tuple_4<NameRef, WeakHomomorphicFixedArrayRef, i32, CheckType>>,
    __y: Ptr<tuple_4<Ptr<NameRef>, Ptr<WeakHomomorphicFixedArrayRef>, Ptr<i32>, Ptr<CheckType>>>,
) -> bool {
    __tuple_compare_equal_name_ref_move_3(__x, __y) && *get_copy_3_2(__x) == *get_copy_3_3(__y)
}

#[inline]
pub unsafe fn __tuple_compare_equal_name_ref_tuple_4(
    __x: Ptr<tuple_4<NameRef, WeakHomomorphicFixedArrayRef, i32, CheckType>>,
    __y: Ptr<tuple_4<NameRef, WeakHomomorphicFixedArrayRef, i32, CheckType>>,
) -> bool {
    __tuple_compare_equal_name_ref_tuple_3(__x, __y) && *get_copy_3_2(__x) == *get_copy_3_2(__y)
}

#[inline]
pub unsafe fn __tuple_compare_equal_i32_5(__x: Ptr<TupleI32NodeType>, __y: Ptr<TupleI32NodeType>) -> bool {
    __tuple_compare_equal_i32_4(__x, __y) && *get_copy_4_2(__x) == *get_copy_4_2(__y)
}

#[inline]
pub unsafe fn __tuple_compare_equal_i32_6(__x: Ptr<TupleI32NodeType>, __y: Ptr<TupleI32NodeType>) -> bool {
    __tuple_compare_equal_i32_5(__x, __y) && eq(*get_copy_5(__x), *get_copy_5(__y))
}

#[inline]
pub unsafe fn __tuple_compare_three_way_load_op_kind(
    __x: Ptr<TupleLoadOpKindRegisterRepresentation>,
    __y: Ptr<TupleLoadOpKindRegisterRepresentation>,
    p3: integer_sequence_5<usize>,
) -> strong_ordering {
    let mut result = SYNTH_THREE_WAY_STATIC.p().call_load_op_kind(*get_copy_0_4(__x), *get_copy_0_4(__y));
    if !!eq_strong_ordering_2(result, CmpUnspecifiedParam { _empty: 0 }) {
        result = SYNTH_THREE_WAY_STATIC.p().call_memory_representation(*get_copy_1_4(__x), *get_copy_1_4(__y));
        if !!eq_strong_ordering_2(result, CmpUnspecifiedParam { _empty: 0 }) {
            result = SYNTH_THREE_WAY_STATIC.p().call_register_representation(*get_copy_2_5(__x), *get_copy_2_5(__y));
            if !!eq_strong_ordering_2(result, CmpUnspecifiedParam { _empty: 0 }) {
                result = SYNTH_THREE_WAY_STATIC.p().call_i32(*get_copy_3_tuple(__x), *get_copy_3_tuple(__y));
                if !!eq_strong_ordering_2(result, CmpUnspecifiedParam { _empty: 0 }) {
                    result = SYNTH_THREE_WAY_STATIC.p().call_u8(*get_copy_4_tuple(__x), *get_copy_4_tuple(__y));
                    eq_strong_ordering_2(result, CmpUnspecifiedParam { _empty: 0 });
                }
            }
        }
    }
    result
}

#[inline]
pub unsafe fn __tuple_compare_three_way_slot_kind(
    __x: Ptr<tuple<SlotKind, i32, Ptr<rt::c_void>>>,
    __y: Ptr<tuple<SlotKind, i32, Ptr<rt::c_void>>>,
    p3: integer_sequence_3<usize>,
) -> strong_ordering {
    let mut result = SYNTH_THREE_WAY_STATIC.p().call_slot_kind(*get_copy_0_tuple(__x), *get_copy_0_tuple(__y));
    if !!eq_strong_ordering_2(result, CmpUnspecifiedParam { _empty: 0 }) {
        result = SYNTH_THREE_WAY_STATIC.p().call_i32(*get_copy_1_tuple(__x), *get_copy_1_tuple(__y));
        if !!eq_strong_ordering_2(result, CmpUnspecifiedParam { _empty: 0 }) {
            result = SYNTH_THREE_WAY_STATIC.p().call(*get_copy_2_2(__x), *get_copy_2_2(__y));
            eq_strong_ordering_2(result, CmpUnspecifiedParam { _empty: 0 });
        }
    }
    result
}

#[inline]
pub unsafe fn __tuple_compare_three_way_value_node(
    __x: Ptr<tuple_3<Ptr<ValueNode>>>,
    __y: Ptr<tuple_3<Ptr<ValueNode>>>,
    p3: integer_sequence_2<usize>,
) -> strong_ordering {
    let mut result = SYNTH_THREE_WAY_STATIC.p().call(*get_copy_i32_0(__x), *get_copy_i32_0(__y));
    if !!eq_strong_ordering_2(result, CmpUnspecifiedParam { _empty: 0 }) {
        result = SYNTH_THREE_WAY_STATIC.p().call_i32(*get_copy_i32_1(__x), *get_copy_i32_1(__y));
        eq_strong_ordering_2(result, CmpUnspecifiedParam { _empty: 0 });
    }
    result
}

#[inline]
pub unsafe fn __tuple_compare_three_way_op_index(
    __x: Ptr<tuple<OpIndex, OpIndex, TupleLoadOpKindRegisterRepresentation>>,
    __y: Ptr<tuple<OpIndex, OpIndex, TupleLoadOpKindRegisterRepresentation>>,
    p3: integer_sequence_3<usize>,
) -> weak_ordering {
    let mut result = SYNTH_THREE_WAY_STATIC.p().call_op_index(*get_copy_0_tuple(__x), *get_copy_0_tuple(__y));
    if !!eq_weak_ordering(result, CmpUnspecifiedParam { _empty: 0 }) {
        result = SYNTH_THREE_WAY_STATIC.p().call_op_index(*get_copy_1_tuple(__x), *get_copy_1_tuple(__y));
        if !!eq_weak_ordering(result, CmpUnspecifiedParam { _empty: 0 }) {
            result = SYNTH_THREE_WAY_STATIC
                .p()
                .call_load_op_kind_tuple(get_copy_2_2(__x), get_copy_2_2(__y))
                .to_weak_ordering_2();
            eq_weak_ordering(result, CmpUnspecifiedParam { _empty: 0 });
        }
    }
    result
}

impl __tuple_leaf<0, shared_ptr<NativeModule>> {
    #[inline]
    pub unsafe fn destroy(&self) { self.__value.destroy(); }
}

impl __tuple_leaf<1, LoopLabel_2> {
    #[inline]
    pub unsafe fn destroy(&self) { self.__value.destroy(); }

    #[inline]
    pub unsafe fn construct_with_move(&self, __t: Ptr<LoopLabel_2>) { self.__value.construct_move(__t); }
}

impl __tuple_leaf<2, Label<LabelBase_2<false>>> {
    #[inline]
    pub unsafe fn destroy(&self) { self.__value.destroy(); }

    #[inline]
    pub unsafe fn construct_with_move(&self, __t: Ptr<Label<LabelBase_2<false>>>) { self.__value.construct_move(__t); }
}

impl __tuple_leaf<0, i32> {
    #[inline]
    pub unsafe fn new_i32() -> Self { Self { __value: 0 } }
}

impl __tuple_leaf<1, bool> {
    #[inline]
    pub unsafe fn new_bool() -> Self { Self { __value: false } }
}

impl __tuple_leaf<2, SourcePosition> {
    #[inline]
    pub unsafe fn new_source_position() -> Self {
        Self { __value: SourcePosition::new(NO_SOURCE_POSITION, SourcePosition::NOT_INLINED) }
    }
}

impl __tuple_leaf<0, ConstOrV<Word32, u32>> {
    #[inline]
    pub unsafe fn with_value_bool(__t: bool) -> Self { Self { __value: <ConstOrV<Word32, u32>>::new(__t as u32) } }

    #[inline]
    pub unsafe fn with_value_elements_kind(__t: ElementsKind) -> Self {
        Self { __value: <ConstOrV<Word32, u32>>::new(__t as u32) }
    }
}

impl TupleLeafWord64ConstOrV0 {
    #[inline]
    pub unsafe fn with_value_word64(
        __t: Ptr<ScopedVar<Word64, AssemblerDataViewLoweringReducerVariableReducer>>,
    ) -> Self {
        Self { __value: __t.to_const_or_v::<usize, EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>>() }
    }
}

impl __tuple_leaf<1, f64> {
    #[inline]
    pub unsafe fn with_value_i32(__t: i32) -> Self { Self { __value: __t as f64 } }
}

impl __tuple_leaf<1, Ptr<Node>> {
    #[inline]
    pub unsafe fn with_value_handle_no_heap_writes_interrupt(__t: Ptr<HandleNoHeapWritesInterrupt>) -> Self {
        Self { __value: __t.base.base.base.base.p() }
    }
}

impl __tuple_leaf<2, i32> {
    #[inline]
    pub unsafe fn with_value_u32(__t: u32) -> Self { Self { __value: __t as i32 } }
}

#[inline]
pub unsafe fn __swallow(p1: Ptr<i32>, p2: Ptr<i32>, p3: Ptr<i32>) {}

#[inline]
pub unsafe fn __swallow_move(p1: Ptr<i32>) {}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleImplBytecodeOperandNamesOperandBytecodeOperandNamesOperandIntegralConstantBytecodeOperandNamesOperand {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleImplBytecodeOperandNamesOperandBytecodeOperandNamesOperandIntegralConstantUsize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleImplBytecodeOperandNamesOperandBytecodeOperandNamesOperandOnNotEqual {
    pub _empty: u8,
}

impl TupleImplWord32SmallVectorWord32 {
    #[inline]
    pub unsafe fn construct(&self) {
        TupleLeafWord32_0::construct(self);
        self.base___tuple_leaf_.construct();
    }
}

impl TupleImplU32<i16, ZoneVector<u8>, Ptr<label::Label>> {
    #[inline]
    pub unsafe fn construct(
        &self,
        p1: __forward_args,
        __args: i16,
        __args_2: i16,
        __args_3: Ptr<ZoneVector<u8>>,
        __args_4: Ptr<i32>,
        __args_5: Ptr<Ptr<label::Label>>,
        __args_6: Ptr<i16>,
        __args_7: Ptr<u32>,
        __args_8: Ptr<u32>,
        __args_9: Ptr<i16>,
        __args_10: Ptr<i32>,
        __args_11: Ptr<i16>,
        __args_12: Ptr<u32>,
        __args_13: Ptr<u32>,
        __args_14: Ptr<Ptr<label::Label>>,
        __args_15: Ptr<u32>,
        __args_16: Ptr<u32>,
        __args_17: Ptr<Ptr<label::Label>>,
        __args_18: Ptr<u32>,
        __args_19: Ptr<u32>,
        __args_20: Ptr<Ptr<label::Label>>,
    ) {
        *self.p().cast::<__tuple_leaf<0, i16>>().m() = __tuple_leaf::with_value(__args);
        *rt::base_after!(self.p(), __tuple_leaf<0, i16>, __tuple_leaf<1, i16>).m() = __tuple_leaf::with_value(__args_2);
        self.base___tuple_leaf__.construct_with_move(__args_3);
        self.m().base___tuple_leaf___ = __tuple_leaf::<3, i32>::with_value(*__args_4);
        self.m().base___tuple_leaf____ = __tuple_leaf::<4, Ptr<label::Label>>::with_value(*__args_5);
        self.m().base___tuple_leaf_____ = __tuple_leaf::<5, i16>::with_value(*__args_6);
        self.m().base___tuple_leaf______ = __tuple_leaf::<6, u32>::with_value(*__args_7);
        self.m().base___tuple_leaf_______ = __tuple_leaf::<7, u32>::with_value(*__args_8);
        self.m().base___tuple_leaf________ = __tuple_leaf::<8, i16>::with_value(*__args_9);
        self.m().base___tuple_leaf_________ = __tuple_leaf::<9, i32>::with_value(*__args_10);
        self.m().base___tuple_leaf__________ = __tuple_leaf::<10, i16>::with_value(*__args_11);
        self.m().base___tuple_leaf___________ = __tuple_leaf::<11, u32>::with_value(*__args_12);
        self.m().base___tuple_leaf____________ = __tuple_leaf::<12, u32>::with_value(*__args_13);
        self.m().base___tuple_leaf_____________ = __tuple_leaf::<13, Ptr<label::Label>>::with_value(*__args_14);
        self.m().base___tuple_leaf______________ = __tuple_leaf::<14, u32>::with_value(*__args_15);
        self.m().base___tuple_leaf_______________ = __tuple_leaf::<15, u32>::with_value(*__args_16);
        self.m().base___tuple_leaf________________ = __tuple_leaf::<16, Ptr<label::Label>>::with_value(*__args_17);
        self.m().base___tuple_leaf_________________ = __tuple_leaf::<17, u32>::with_value(*__args_18);
        self.m().base___tuple_leaf__________________ = __tuple_leaf::<18, u32>::with_value(*__args_19);
        self.m().base___tuple_leaf___________________ = __tuple_leaf::<19, Ptr<label::Label>>::with_value(*__args_20);
    }

    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) {
        *self.p().cast::<__tuple_leaf<0, i16>>().m() = other.base___tuple_leaf;
        *rt::base_after!(self.p(), __tuple_leaf<0, i16>, __tuple_leaf<1, i16>).m() = other.base___tuple_leaf_;
        self.base___tuple_leaf__.construct_copy(other.base___tuple_leaf__.p());
        self.m().base___tuple_leaf___ = other.base___tuple_leaf___;
        self.m().base___tuple_leaf____ = other.base___tuple_leaf____;
        self.m().base___tuple_leaf_____ = other.base___tuple_leaf_____;
        self.m().base___tuple_leaf______ = other.base___tuple_leaf______;
        self.m().base___tuple_leaf_______ = other.base___tuple_leaf_______;
        self.m().base___tuple_leaf________ = other.base___tuple_leaf________;
        self.m().base___tuple_leaf_________ = other.base___tuple_leaf_________;
        self.m().base___tuple_leaf__________ = other.base___tuple_leaf__________;
        self.m().base___tuple_leaf___________ = other.base___tuple_leaf___________;
        self.m().base___tuple_leaf____________ = other.base___tuple_leaf____________;
        self.m().base___tuple_leaf_____________ = other.base___tuple_leaf_____________;
        self.m().base___tuple_leaf______________ = other.base___tuple_leaf______________;
        self.m().base___tuple_leaf_______________ = other.base___tuple_leaf_______________;
        self.m().base___tuple_leaf________________ = other.base___tuple_leaf________________;
        self.m().base___tuple_leaf_________________ = other.base___tuple_leaf_________________;
        self.m().base___tuple_leaf__________________ = other.base___tuple_leaf__________________;
        self.m().base___tuple_leaf___________________ = other.base___tuple_leaf___________________;
    }
}

impl TupleImplI16U8 {
    #[inline]
    pub unsafe fn construct(
        &self,
        p1: __forward_args,
        __args: i16,
        __args_2: i16,
        __args_3: u16,
        __args_4: Ptr<ZoneVector<u8>>,
        __args_5: Ptr<i32>,
        __args_6: Ptr<Ptr<label::Label>>,
        __args_7: Ptr<Ptr<label::Label>>,
    ) {
        *self.p().cast::<__tuple_leaf<0, i16>>().m() = __tuple_leaf::with_value(__args);
        self.m().base___tuple_leaf_ = __tuple_leaf::<1, i16>::with_value(__args_2);
        self.m().base___tuple_leaf__ = __tuple_leaf::<2, u16>::with_value(__args_3);
        self.base___tuple_leaf___.construct_with_move(__args_4);
        self.m().base___tuple_leaf____ = __tuple_leaf::<4, i32>::with_value(*__args_5);
        self.m().base___tuple_leaf_____ = __tuple_leaf::<5, Ptr<label::Label>>::with_value(*__args_6);
        self.m().base___tuple_leaf______ = __tuple_leaf::<6, Ptr<label::Label>>::with_value(*__args_7);
    }

    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) {
        *self.p().cast::<__tuple_leaf<0, i16>>().m() = other.base___tuple_leaf;
        self.m().base___tuple_leaf_ = other.base___tuple_leaf_;
        self.m().base___tuple_leaf__ = other.base___tuple_leaf__;
        self.base___tuple_leaf___.construct_copy(other.base___tuple_leaf___.p());
        self.m().base___tuple_leaf____ = other.base___tuple_leaf____;
        self.m().base___tuple_leaf_____ = other.base___tuple_leaf_____;
        self.m().base___tuple_leaf______ = other.base___tuple_leaf______;
    }
}

impl TupleImplI16I32U8 {
    #[inline]
    pub unsafe fn construct(
        &self,
        p1: __forward_args,
        __args: i16,
        __args_2: i16,
        __args_3: Ptr<ZoneVector<u8>>,
        __args_4: Ptr<i32>,
        __args_5: Ptr<Ptr<label::Label>>,
        __args_6: Ptr<Ptr<label::Label>>,
    ) {
        *self.p().cast::<__tuple_leaf<0, i16>>().m() = __tuple_leaf::with_value(__args);
        self.m().base___tuple_leaf_ = __tuple_leaf::<1, i16>::with_value(__args_2);
        self.base___tuple_leaf__.construct_with_move(__args_3);
        self.m().base___tuple_leaf___ = __tuple_leaf::<3, i32>::with_value(*__args_4);
        self.m().base___tuple_leaf____ = __tuple_leaf::<4, Ptr<label::Label>>::with_value(*__args_5);
        self.m().base___tuple_leaf_____ = __tuple_leaf::<5, Ptr<label::Label>>::with_value(*__args_6);
    }

    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) {
        *self.p().cast::<__tuple_leaf<0, i16>>().m() = other.base___tuple_leaf;
        self.m().base___tuple_leaf_ = other.base___tuple_leaf_;
        self.base___tuple_leaf__.construct_copy(other.base___tuple_leaf__.p());
        self.m().base___tuple_leaf___ = other.base___tuple_leaf___;
        self.m().base___tuple_leaf____ = other.base___tuple_leaf____;
        self.m().base___tuple_leaf_____ = other.base___tuple_leaf_____;
    }
}

impl TupleImplRegisterSnapshotUsize {
    #[inline]
    pub unsafe fn with_forward_args_maglev_assembler(
        p1: __forward_args,
        __args: Ptr<MaglevAssembler>,
        __args_2: RegisterSnapshot,
        __args_3: ZoneLabelRef,
        __args_4: Ptr<MapCompare>,
        __args_5: Ptr<CheckMapsWithMigration>,
    ) -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::with_value(__args),
            base___tuple_leaf_: __tuple_leaf::with_value(__args_2),
            base___tuple_leaf__: __tuple_leaf::with_value(__args_3),
            base___tuple_leaf___: __tuple_leaf::with_value_3(__args_4),
            base___tuple_leaf____: __tuple_leaf::with_value(__args_5),
        }
    }
}

impl TupleImplLoopLabel {
    #[inline]
    pub unsafe fn construct_with___forward_args_bool(
        &self,
        p1: __forward_args,
        __args: bool,
        __args_2: Ptr<LoopLabel_2>,
        __args_3: Ptr<Label<LabelBase_2<false>>>,
    ) {
        *self.p().cast::<__tuple_leaf<0, bool>>().m() = __tuple_leaf::with_value(__args);
        self.base___tuple_leaf_.construct_with_move(__args_2);
        self.base___tuple_leaf__.construct_with_move(__args_3);
    }
}

impl TupleImplWord32ConstOrVObject {
    #[inline]
    pub unsafe fn with_forward_args_word32(
        p1: __forward_args,
        __args: V<Object>,
        __args_2: V<Word32>,
        __args_3: i32,
    ) -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::with_value(__args),
            base___tuple_leaf_: __tuple_leaf::with_value_4::<_, Word32>(__args_2),
            base___tuple_leaf__: __tuple_leaf::<2, ConstOrV<Word32, u32>>::with_value_i32(__args_3),
        }
    }
}

impl TupleImplWord64ConstOrV {
    #[inline]
    pub unsafe fn with_forward_args_word64_object(
        p1: __forward_args,
        __args: V<Object>,
        __args_2: i32,
        __args_3: i32,
    ) -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::with_value(__args),
            base___tuple_leaf_: TupleLeafWord64ConstOrV1::with_value_i32(__args_2),
            base___tuple_leaf__: __tuple_leaf::<2, ConstOrV<Word32, u32>>::with_value_i32(__args_3),
        }
    }

    #[inline]
    pub unsafe fn with_forward_args_word64_smi(
        p1: __forward_args,
        __args: V<Smi>,
        __args_2: V<Word64>,
        __args_3: V<Word32>,
    ) -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::with_value_4::<_, Smi>(__args),
            base___tuple_leaf_: TupleLeafWord64ConstOrV1::with_value_4::<_, Word64>(__args_2),
            base___tuple_leaf__: __tuple_leaf::with_value_4::<_, Word32>(__args_3),
        }
    }
}

impl __tuple_impl_3<Ptr<DeoptFrame>, Register, i32> {
    #[inline]
    pub unsafe fn with_forward_args_register(
        p1: __forward_args,
        __args: Ptr<DeoptFrame>,
        __args_2: Register,
        __args_3: u32,
    ) -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::with_value(__args),
            base___tuple_leaf_: __tuple_leaf::with_value(__args_2),
            base___tuple_leaf__: __tuple_leaf::<2, i32>::with_value_u32(__args_3),
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TupleImplU8 {
    #[inline]
    pub unsafe fn with_forward_args_value_type(
        p1: __forward_args,
        __args: Ptr<vector<ValueType, allocator<ValueType>>>,
        __args_2: Ptr<vector<u8, allocator<u8>>>,
    ) -> Self {
        Self {
            base___tuple_leaf: TupleLeafValueType::with_value_vector(__args),
            base___tuple_leaf_: TupleLeafU8_1::with_value_vector(__args_2),
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl __tuple_impl<Ptr<label::Label>, ZoneVector<u8>> {
    #[inline]
    pub unsafe fn construct_with_forward_args_label(
        &self,
        p1: __forward_args,
        __args: Ptr<label::Label>,
        __args_2: Ptr<ZoneVector<u8>>,
    ) {
        *self.p().cast::<__tuple_leaf<0, Ptr<label::Label>>>().m() = __tuple_leaf::with_value(__args);
        self.base___tuple_leaf_.construct_with_move(__args_2);
    }

    #[inline]
    pub unsafe fn construct_copy_label(&self, other: Ptr<Self>) {
        *self.p().cast::<__tuple_leaf<0, Ptr<label::Label>>>().m() = other.base___tuple_leaf;
        self.base___tuple_leaf_.construct_copy(other.base___tuple_leaf_.p());
    }
}

#[cfg(not(feature = "libv8.so"))]
impl __tuple_impl<XsumResult, f64> {
    #[inline]
    pub unsafe fn with_forward_args_xsum_result(p1: __forward_args, __args: XsumResult, __args_2: i32) -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::with_value(__args),
            base___tuple_leaf_: __tuple_leaf::<1, f64>::with_value_i32(__args_2),
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl __tuple_impl<Ptr<node::Node>, Ptr<node::Node>> {
    #[inline]
    pub unsafe fn with_forward_args_node(
        p1: __forward_args,
        __args: Ptr<Ptr<rt::c_void>>,
        __args_2: Ptr<Ptr<rt::c_void>>,
    ) -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::with_value_ptrrtcvoid(__args),
            base___tuple_leaf_: __tuple_leaf::with_value_ptrrtcvoid(__args_2),
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TupleImplWord32ConstOrVWord32 {
    #[inline]
    pub unsafe fn with_forward_args_word32(p1: __forward_args, __args: V<Word32>, __args_2: V<Word32>) -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::with_value_4::<_, Word32>(__args),
            base___tuple_leaf_: __tuple_leaf::with_value_4::<_, Word32>(__args_2),
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl __tuple_impl<ZoneLabelRef, Ptr<Node>> {
    #[inline]
    pub unsafe fn with_forward_args_zone_label_ref(
        p1: __forward_args,
        __args: ZoneLabelRef,
        __args_2: Ptr<HandleNoHeapWritesInterrupt>,
    ) -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::with_value(__args),
            base___tuple_leaf_: __tuple_leaf::<1, Ptr<Node>>::with_value_handle_no_heap_writes_interrupt(__args_2),
        }
    }
}

impl TupleImplUsize<ConstOrV<Word32, u32>> {
    #[inline]
    pub unsafe fn with___forward_args_bool(p1: __forward_args, __args: bool) -> Self {
        Self { base: __tuple_leaf::<0, ConstOrV<Word32, u32>>::with_value_bool(__args) }
    }

    #[inline]
    pub unsafe fn with___forward_args_i32(p1: __forward_args, __args: i32) -> Self {
        Self { base: __tuple_leaf::<0, ConstOrV<Word32, u32>>::with_value_i32(__args) }
    }

    #[inline]
    pub unsafe fn with_forward_args_elements_kind(p1: __forward_args, __args: ElementsKind) -> Self {
        Self { base: __tuple_leaf::<0, ConstOrV<Word32, u32>>::with_value_elements_kind(__args) }
    }
}

impl TupleImplUsizeWord64 {
    #[inline]
    pub unsafe fn with___forward_args_i32(p1: __forward_args, __args: i32) -> Self {
        Self { base: TupleLeafWord64ConstOrV0::with_value_i32(__args) }
    }

    #[inline]
    pub unsafe fn with_forward_args_word64(
        p1: __forward_args,
        __args: Ptr<ScopedVar<Word64, AssemblerDataViewLoweringReducerVariableReducer>>,
    ) -> Self {
        Self { base: TupleLeafWord64ConstOrV0::with_value_word64(__args) }
    }
}

rt::derives!(
    TupleImplBytecodeOperandNamesOperandBytecodeOperandNamesOperandIntegralConstantBytecodeOperandNamesOperand
        as TupleLeafTrue<0, integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>>
);

rt::derives!(
    TupleImplBytecodeOperandNamesOperandBytecodeOperandNamesOperandIntegralConstantUsize
        as TupleLeafTrue<0, integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>>
);

rt::derives!(
    TupleImplBytecodeOperandNamesOperandCpOffsetMask
        as TupleLeafTrue<0, integral_constant<BytecodeOperandNamesOperandSkipUntilCharAnd>>
);

rt::derives!(
    TupleImplBytecodeOperandNamesOperandCpOffsetChar2
        as TupleLeafTrue<0, integral_constant<BytecodeOperandNamesOperandSkipUntilCharOrChar>>
);

rt::derives!(
    TupleImplBytecodeOperandNamesOperandCpOffsetTable
        as TupleLeafTrue<0, integral_constant<BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable>>
);

rt::derives!(
    TupleImplBytecodeOperandNamesOperandBytecodeOperandNamesOperandTable
        as TupleLeafTrue<0, integral_constant<BytecodeOperandNamesOperandSkipUntilBitInTable>>
);

rt::derives!(
    TupleImplBytecodeOperandNamesOperandBytecodeOperandNamesOperandCharacter
        as TupleLeafTrue<0, integral_constant<BytecodeOperandNamesOperandSkipUntilChar>>
);

rt::derives!(
    TupleImplBytecodeOperandNamesOperandBytecodeOperandNamesOperandOnNotEqual
        as TupleLeafTrue<0, integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>>
);

rt::derives!(
    TupleImplBytecodeOperandNamesOperandOnEqualCharacters
        as TupleLeafTrue<0, integral_constant<BytecodeOperandNamesOperandAndCheck4Chars>>
);

rt::derives!(
    TupleImplBytecodeOperandNamesOperandOnNotEqualCharacters
        as TupleLeafTrue<0, integral_constant<BytecodeOperandNamesOperandAndCheckNot4Chars>>
);

rt::derives!(
    TupleImplBytecodeOperandNamesOperandOnEqualCharacter
        as TupleLeafTrue<0, integral_constant<BytecodeOperandNamesOperandCheckCharacterAfterAnd>>
);

rt::derives!(
    TupleImplBytecodeOperandNamesOperandOnInRange
        as TupleLeafTrue<0, integral_constant<BytecodeOperandNamesOperandCheckCharacterInRange>>
);

rt::derives!(
    TupleImplBytecodeOperandNamesOperandOnNotInRange
        as TupleLeafTrue<0, integral_constant<BytecodeOperandNamesOperandCheckCharacterNotInRange>>
);

rt::derives!(
    TupleImplBytecodeOperandNamesOperandOnNotEqualCharacter
        as TupleLeafTrue<0, integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterAnd>>
);

rt::derives!(
    TupleImplBytecodeOperandNamesOperandOnGreaterOrEqual
        as TupleLeafTrue<0, integral_constant<BytecodeOperandNamesOperandIfRegisterGE>>
);

rt::derives!(
    TupleImplBytecodeOperandNamesOperandOnLessThan
        as TupleLeafTrue<0, integral_constant<BytecodeOperandNamesOperandIfRegisterLT>>
);

rt::derives!(
    TupleImplBytecodeOperandNamesOperandOnFailure
        as TupleLeafTrue<0, integral_constant<BytecodeOperandNamesOperandLoad2CurrentChars>>
);

rt::derives!(
    TupleImplBytecodeOperandNamesOperandOnFailure_2
        as TupleLeafTrue<0, integral_constant<BytecodeOperandNamesOperandLoad4CurrentChars>>
);

rt::derives!(
    TupleImplBytecodeOperandNamesOperandOnFailure_3
        as TupleLeafTrue<0, integral_constant<BytecodeOperandNamesOperandLoadCurrentCharacter>>
);

rt::derives!(TupleImplBytecodeOperandNamesOperand<integral_constant<BytecodeOperandNamesOperandAdvanceCpAndGoto>, integral_constant<BytecodeOperandNamesOperandAdvanceCpAndGoto>> as TupleLeafTrue<0, integral_constant<BytecodeOperandNamesOperandAdvanceCpAndGoto>>);

rt::derives!(TupleImplBytecodeOperandNamesOperand<integral_constant<BytecodeOperandNamesOperandAdvanceRegister>, integral_constant<BytecodeOperandNamesOperandAdvanceRegister>> as TupleLeafTrue<0, integral_constant<BytecodeOperandNamesOperandAdvanceRegister>>);

rt::derives!(TupleImplBytecodeOperandNamesOperand<integral_constant<BytecodeOperandNamesOperandCheck4Chars>, integral_constant<BytecodeOperandNamesOperandCheck4Chars>> as TupleLeafTrue<0, integral_constant<BytecodeOperandNamesOperandCheck4Chars>>);

rt::derives!(TupleImplBytecodeOperandNamesOperand<integral_constant<BytecodeOperandNamesOperandCheckAtStart>, integral_constant<BytecodeOperandNamesOperandCheckAtStart>> as TupleLeafTrue<0, integral_constant<BytecodeOperandNamesOperandCheckAtStart>>);

rt::derives!(TupleImplBytecodeOperandNamesOperand<integral_constant<BytecodeOperandNamesOperandCheckBitInTable>, integral_constant<BytecodeOperandNamesOperandCheckBitInTable>> as TupleLeafTrue<0, integral_constant<BytecodeOperandNamesOperandCheckBitInTable>>);

rt::derives!(TupleImplBytecodeOperandNamesOperand<integral_constant<BytecodeOperandNamesOperandCheckCharacter>, integral_constant<BytecodeOperandNamesOperandCheckCharacter>> as TupleLeafTrue<0, integral_constant<BytecodeOperandNamesOperandCheckCharacter>>);

rt::derives!(TupleImplBytecodeOperandNamesOperand<integral_constant<BytecodeOperandNamesOperandCheckCharacterGT>, integral_constant<BytecodeOperandNamesOperandCheckCharacterGT>> as TupleLeafTrue<0, integral_constant<BytecodeOperandNamesOperandCheckCharacterGT>>);

rt::derives!(TupleImplBytecodeOperandNamesOperand<integral_constant<BytecodeOperandNamesOperandCheckCharacterLT>, integral_constant<BytecodeOperandNamesOperandCheckCharacterLT>> as TupleLeafTrue<0, integral_constant<BytecodeOperandNamesOperandCheckCharacterLT>>);

rt::derives!(TupleImplBytecodeOperandNamesOperand<integral_constant<BytecodeOperandNamesOperandCheckNot4Chars>, integral_constant<BytecodeOperandNamesOperandCheckNot4Chars>> as TupleLeafTrue<0, integral_constant<BytecodeOperandNamesOperandCheckNot4Chars>>);

rt::derives!(TupleImplBytecodeOperandNamesOperand<integral_constant<BytecodeOperandNamesOperandCheckNotAtStart>, integral_constant<BytecodeOperandNamesOperandCheckNotAtStart>> as TupleLeafTrue<0, integral_constant<BytecodeOperandNamesOperandCheckNotAtStart>>);

rt::derives!(TupleImplBytecodeOperandNamesOperand<integral_constant<BytecodeOperandNamesOperandCheckNotBackRef>, integral_constant<BytecodeOperandNamesOperandCheckNotBackRef>> as TupleLeafTrue<0, integral_constant<BytecodeOperandNamesOperandCheckNotBackRef>>);

rt::derives!(TupleImplBytecodeOperandNamesOperand<integral_constant<BytecodeOperandNamesOperandCheckNotBackRefBackward>, integral_constant<BytecodeOperandNamesOperandCheckNotBackRefBackward>> as TupleLeafTrue<0, integral_constant<BytecodeOperandNamesOperandCheckNotBackRefBackward>>);

rt::derives!(TupleImplBytecodeOperandNamesOperand<integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCase>, integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCase>> as TupleLeafTrue<0, integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCase>>);

rt::derives!(TupleImplBytecodeOperandNamesOperand<integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCaseBackward>, integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCaseBackward>> as TupleLeafTrue<0, integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCaseBackward>>);

rt::derives!(TupleImplBytecodeOperandNamesOperand<integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicode>, integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicode>> as TupleLeafTrue<0, integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicode>>);

rt::derives!(TupleImplBytecodeOperandNamesOperand<integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicodeBackward>, integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicodeBackward>> as TupleLeafTrue<0, integral_constant<BytecodeOperandNamesOperandCheckNotBackRefNoCaseUnicodeBackward>>);

rt::derives!(TupleImplBytecodeOperandNamesOperand<integral_constant<BytecodeOperandNamesOperandCheckNotCharacter>, integral_constant<BytecodeOperandNamesOperandCheckNotCharacter>> as TupleLeafTrue<0, integral_constant<BytecodeOperandNamesOperandCheckNotCharacter>>);

rt::derives!(TupleImplBytecodeOperandNamesOperand<integral_constant<BytecodeOperandNamesOperandCheckPosition>, integral_constant<BytecodeOperandNamesOperandCheckPosition>> as TupleLeafTrue<0, integral_constant<BytecodeOperandNamesOperandCheckPosition>>);

rt::derives!(TupleImplBytecodeOperandNamesOperand<integral_constant<BytecodeOperandNamesOperandCheckSpecialClassRanges>, integral_constant<BytecodeOperandNamesOperandCheckSpecialClassRanges>> as TupleLeafTrue<0, integral_constant<BytecodeOperandNamesOperandCheckSpecialClassRanges>>);

rt::derives!(TupleImplBytecodeOperandNamesOperand<integral_constant<BytecodeOperandNamesOperandClearRegisters>, integral_constant<BytecodeOperandNamesOperandClearRegisters>> as TupleLeafTrue<0, integral_constant<BytecodeOperandNamesOperandClearRegisters>>);

rt::derives!(TupleImplBytecodeOperandNamesOperand<integral_constant<BytecodeOperandNamesOperandIfRegisterEqPos>, integral_constant<BytecodeOperandNamesOperandIfRegisterEqPos>> as TupleLeafTrue<0, integral_constant<BytecodeOperandNamesOperandIfRegisterEqPos>>);

rt::derives!(TupleImplBytecodeOperandNamesOperand<integral_constant<BytecodeOperandNamesOperandPushRegister>, integral_constant<BytecodeOperandNamesOperandPushRegister>> as TupleLeafTrue<0, integral_constant<BytecodeOperandNamesOperandPushRegister>>);

rt::derives!(TupleImplBytecodeOperandNamesOperand<integral_constant<BytecodeOperandNamesOperandSetRegister>, integral_constant<BytecodeOperandNamesOperandSetRegister>> as TupleLeafTrue<0, integral_constant<BytecodeOperandNamesOperandSetRegister>>);

rt::derives!(TupleImplBytecodeOperandNamesOperand<integral_constant<BytecodeOperandNamesOperandWriteCurrentPositionToRegister>, integral_constant<BytecodeOperandNamesOperandWriteCurrentPositionToRegister>> as TupleLeafTrue<0, integral_constant<BytecodeOperandNamesOperandWriteCurrentPositionToRegister>>);

rt::derives!(TupleImplUsizeBytecodeOperandNamesOperand<integral_constant<BytecodeOperandNamesOperandAdvanceCurrentPosition>> as TupleLeafTrue<0, integral_constant<BytecodeOperandNamesOperandAdvanceCurrentPosition>>);

rt::derives!(TupleImplUsizeBytecodeOperandNamesOperand<integral_constant<BytecodeOperandNamesOperandBacktrack>> as TupleLeafTrue<0, integral_constant<BytecodeOperandNamesOperandBacktrack>>);

rt::derives!(TupleImplUsizeBytecodeOperandNamesOperand<integral_constant<BytecodeOperandNamesOperandCheckFixedLengthLoop>> as TupleLeafTrue<0, integral_constant<BytecodeOperandNamesOperandCheckFixedLengthLoop>>);

rt::derives!(TupleImplUsizeBytecodeOperandNamesOperand<integral_constant<BytecodeOperandNamesOperandGoTo>> as TupleLeafTrue<0, integral_constant<BytecodeOperandNamesOperandGoTo>>);

rt::derives!(TupleImplUsizeBytecodeOperandNamesOperand<integral_constant<BytecodeOperandNamesOperandLoad2CurrentCharsUnchecked>> as TupleLeafTrue<0, integral_constant<BytecodeOperandNamesOperandLoad2CurrentCharsUnchecked>>);

rt::derives!(TupleImplUsizeBytecodeOperandNamesOperand<integral_constant<BytecodeOperandNamesOperandLoad4CurrentCharsUnchecked>> as TupleLeafTrue<0, integral_constant<BytecodeOperandNamesOperandLoad4CurrentCharsUnchecked>>);

rt::derives!(TupleImplUsizeBytecodeOperandNamesOperand<integral_constant<BytecodeOperandNamesOperandLoadCurrentCharacterUnchecked>> as TupleLeafTrue<0, integral_constant<BytecodeOperandNamesOperandLoadCurrentCharacterUnchecked>>);

rt::derives!(TupleImplUsizeBytecodeOperandNamesOperand<integral_constant<BytecodeOperandNamesOperandPopRegister>> as TupleLeafTrue<0, integral_constant<BytecodeOperandNamesOperandPopRegister>>);

rt::derives!(TupleImplUsizeBytecodeOperandNamesOperand<integral_constant<BytecodeOperandNamesOperandPushBacktrack>> as TupleLeafTrue<0, integral_constant<BytecodeOperandNamesOperandPushBacktrack>>);

rt::derives!(TupleImplUsizeBytecodeOperandNamesOperand<integral_constant<BytecodeOperandNamesOperandReadCurrentPositionFromRegister>> as TupleLeafTrue<0, integral_constant<BytecodeOperandNamesOperandReadCurrentPositionFromRegister>>);

rt::derives!(TupleImplUsizeBytecodeOperandNamesOperand<integral_constant<BytecodeOperandNamesOperandReadStackPointerFromRegister>> as TupleLeafTrue<0, integral_constant<BytecodeOperandNamesOperandReadStackPointerFromRegister>>);

rt::derives!(TupleImplUsizeBytecodeOperandNamesOperand<integral_constant<BytecodeOperandNamesOperandSetCurrentPositionFromEnd>> as TupleLeafTrue<0, integral_constant<BytecodeOperandNamesOperandSetCurrentPositionFromEnd>>);

rt::derives!(TupleImplUsizeBytecodeOperandNamesOperand<integral_constant<BytecodeOperandNamesOperandWriteStackPointerToRegister>> as TupleLeafTrue<0, integral_constant<BytecodeOperandNamesOperandWriteStackPointerToRegister>>);

#[inline]
pub unsafe fn __memberwise_copy_assign_object(
    __dest: Ptr<TupleObjectWord32V>,
    __source: Ptr<TupleObjectWord32V>,
    p3: __integer_sequence_3,
) {
    *get_mut_0(__dest).m() = *get_copy_0_tuple(__source);
    __swallow(
        Ptr::to(&mut 0),
        Ptr::to(&mut {
            *get_mut_1(__dest).m() = *get_copy_1_tuple(__source);
            0
        }),
        Ptr::to(&mut {
            *get_mut_2_2(__dest).m() = *get_copy_2_2(__source);
            0
        }),
    );
}

#[inline]
pub unsafe fn __memberwise_copy_assign_value_node(
    __dest: Ptr<tuple_3<Ptr<ValueNode>>>,
    __source: Ptr<tuple_3<Ptr<ValueNode>>>,
    p3: __integer_sequence_2,
) {
    *get_mut_value_node_0(__dest).m() = *get_copy_i32_0(__source);
    crate::lib::tuple::__swallow(
        Ptr::to(&mut 0),
        Ptr::to(&mut {
            *get_mut_value_node_1(__dest).m() = *get_copy_i32_1(__source);
            0
        }),
    );
}

#[inline]
pub unsafe fn __memberwise_forward_assign(
    __dest: Ptr<tuple_2<Ptr<shared_ptr<NativeModule>>, Ptr<bool>>>,
    __source: Ptr<TupleNativeModule>,
    p3: __type_list<shared_ptr<NativeModule>, bool>,
    p4: __integer_sequence_2,
) {
    get_mut_0_2(__dest).assign_move(get_mut_native_module_0(__source));
    crate::lib::tuple::__swallow(
        Ptr::to(&mut 0),
        Ptr::to(&mut {
            *get_mut_1_2(__dest).m() = *get_mut_native_module_1(__source);
            0
        }),
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleOperation {
    pub __base: TupleImplUsize<Operation>,
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleBoolDeoptimizeParameters {
    pub __base: __tuple_impl<bool, Ptr<DeoptimizeParameters>>,
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleBoolTrapId {
    pub __base: __tuple_impl<bool, TrapId>,
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleBoolFrameStateData {
    pub __base: __tuple_impl<bool, FrameStateData>,
}

impl TupleBool {
    // What `std::get` gives of each of them.
    #[inline(always)]
    pub unsafe fn parts(self) -> (bool,) { (self.__base.__value,) }

    /// tuple(const T&...) constructors (including allocator_arg_t variants)
    #[inline]
    pub unsafe fn from_copy(__t: bool) -> Self {
        Self { __base: TupleImplUsize::with___forward_args(__forward_args { _empty: 0 }, __t) }
    }

    #[inline]
    pub unsafe fn new(__u: bool) -> Self {
        Self { __base: TupleImplUsize::with___forward_args(__forward_args { _empty: 0 }, __u) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleBool {
    pub __base: TupleImplUsize<bool>,
}

impl TupleTSCallDescriptor {
    #[inline(always)]
    pub unsafe fn parts(self) -> (Ptr<TSCallDescriptor>, OpEffects) {
        (self.__base.__value, self.__base.base___tuple_leaf_.__value)
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn new(__t: Ptr<TSCallDescriptor>, __t_2: OpEffects) -> Self {
        Self { __base: __tuple_impl::with___forward_args(__forward_args { _empty: 0 }, __t, __t_2) }
    }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleTSCallDescriptor {
    pub __base: __tuple_impl<Ptr<TSCallDescriptor>, OpEffects>,
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleStructType {
    pub __base: __tuple_impl<Ptr<StructType>, ModuleTypeIndex>,
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleI32I32 {
    pub __base: __tuple_impl<i32, i32>,
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleI32DeoptimizeReason {
    pub __base: __tuple_impl<i32, DeoptimizeReason>,
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleI32Label {
    pub __base: __tuple_impl<i32, Ptr<label::Label>>,
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleI32MaybeAssignedFlag {
    pub __base: __tuple_impl<i32, MaybeAssignedFlag>,
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleI32StackCheckFlag {
    pub __base: __tuple_impl<i32, StackCheckFlag>,
}

impl TupleI32<i16, Ptr<u8>, u32> {
    #[inline(always)]
    pub unsafe fn parts(
        self,
    ) -> (i16, i16, Ptr<u8>, i32, u32, i16, u32, u32, i16, i32, i16, u32, u32, u32, u32, u32, u32, u32, u32, u32) {
        (
            self.__base.__value,
            self.__base.base___tuple_leaf_.__value,
            self.__base.base___tuple_leaf__.__value,
            self.__base.base___tuple_leaf___.__value,
            self.__base.base___tuple_leaf____.__value,
            self.__base.base___tuple_leaf_____.__value,
            self.__base.base___tuple_leaf______.__value,
            self.__base.base___tuple_leaf_______.__value,
            self.__base.base___tuple_leaf________.__value,
            self.__base.base___tuple_leaf_________.__value,
            self.__base.base___tuple_leaf__________.__value,
            self.__base.base___tuple_leaf___________.__value,
            self.__base.base___tuple_leaf____________.__value,
            self.__base.base___tuple_leaf_____________.__value,
            self.__base.base___tuple_leaf______________.__value,
            self.__base.base___tuple_leaf_______________.__value,
            self.__base.base___tuple_leaf________________.__value,
            self.__base.base___tuple_leaf_________________.__value,
            self.__base.base___tuple_leaf__________________.__value,
            self.__base.base___tuple_leaf___________________.__value,
        )
    }
}

impl TupleI16U32 {
    #[inline(always)]
    pub unsafe fn parts(self) -> (i16, u32) { (self.__base.__value, self.__base.base___tuple_leaf_.__value) }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn new(__u: i16, __u_2: u32) -> Self {
        Self { __base: __tuple_impl::with___forward_args(__forward_args { _empty: 0 }, __u, __u_2) }
    }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleI16U32 {
    pub __base: __tuple_impl<i16, u32>,
}

impl TupleI16Label {
    #[inline(always)]
    pub unsafe fn parts(self) -> (i16, Ptr<label::Label>) {
        (self.__base.__value, self.__base.base___tuple_leaf_.__value)
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn new(__u: i16, __u_2: Ptr<label::Label>) -> Self {
        Self { __base: __tuple_impl::with___forward_args(__forward_args { _empty: 0 }, __u, __u_2) }
    }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleI16Label {
    pub __base: __tuple_impl<i16, Ptr<label::Label>>,
}

impl TupleI16 {
    #[inline(always)]
    pub unsafe fn parts(self) -> (i16,) { (self.__base.__value,) }

    #[inline]
    pub unsafe fn new(__u: i16) -> Self {
        Self { __base: TupleImplUsize::with___forward_args(__forward_args { _empty: 0 }, __u) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleI16 {
    pub __base: TupleImplUsize<i16>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleBlockTreeConstIterator {
    pub __base: TupleImplBlock,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleBytecodeOperandNamesOperandBytecodeOperandNamesOperandOnNotEqual {
    pub __base: TupleImplBytecodeOperandNamesOperandBytecodeOperandNamesOperandOnNotEqual,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleBytecodeOperandNamesOperandBytecodeOperandNamesOperandIntegralConstantIntegralConstant {
    pub __base:
        TupleImplBytecodeOperandNamesOperandBytecodeOperandNamesOperandIntegralConstantBytecodeOperandNamesOperand,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleBytecodeOperandNamesOperandBytecodeOperandNamesOperandIntegralConstant {
    pub __base: TupleImplBytecodeOperandNamesOperandBytecodeOperandNamesOperandIntegralConstantUsize,
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleNativeModule {
    pub __base: __tuple_impl<shared_ptr<NativeModule>, bool>,
}

impl TupleNativeModule {
    #[inline]
    pub unsafe fn destroy(&self) { self.__base.destroy(); }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn new(__u: shared_ptr<NativeModule>, __u_2: Ptr<bool>) -> Self {
        Self { __base: __tuple_impl::with___forward_args_3(__forward_args { _empty: 0 }, __u, __u_2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleValueTypeVector {
    pub __base: TupleImplU8,
}

impl TupleValueTypeVector {
    #[inline]
    pub unsafe fn destroy(&self) { self.__base.destroy_3(); }

    #[inline]
    pub unsafe fn new(
        __u: Ptr<vector<ValueType, allocator<ValueType>>>,
        __u_2: Ptr<vector<u8, allocator<u8>>>,
    ) -> Self {
        Self { __base: TupleImplU8::with_forward_args_value_type(__forward_args { _empty: 0 }, __u, __u_2) }
    }
}

impl TupleU32U32 {
    #[inline(always)]
    pub unsafe fn parts(self) -> (u32, u32) { (self.__base.__value, self.__base.base___tuple_leaf_.__value) }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn new(__u: u32, __u_2: u32) -> Self {
        Self { __base: __tuple_impl::with___forward_args(__forward_args { _empty: 0 }, __u, __u_2) }
    }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleU32U32 {
    pub __base: __tuple_impl<u32, u32>,
}

impl tuple_1_4 {
    #[inline(always)]
    pub unsafe fn parts(self) -> (u32,) { (self.__base.__value,) }
}

impl TupleU16I32 {
    #[inline(always)]
    pub unsafe fn parts(self) -> (u16, i32) { (self.__base.__value, self.__base.base___tuple_leaf_.__value) }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn new(__u: u16, __u_2: i32) -> Self {
        Self { __base: __tuple_impl::with___forward_args(__forward_args { _empty: 0 }, __u, __u_2) }
    }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleU16I32 {
    pub __base: __tuple_impl<u16, i32>,
}

impl TupleU16I16 {
    #[inline(always)]
    pub unsafe fn parts(self) -> (u16, i16) { (self.__base.__value, self.__base.base___tuple_leaf_.__value) }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn new(__u: u16, __u_2: i16) -> Self {
        Self { __base: __tuple_impl::with___forward_args(__forward_args { _empty: 0 }, __u, __u_2) }
    }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleU16I16 {
    pub __base: __tuple_impl<u16, i16>,
}

impl TupleU16U32 {
    #[inline(always)]
    pub unsafe fn parts(self) -> (u16, u32) { (self.__base.__value, self.__base.base___tuple_leaf_.__value) }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn new(__u: u16, __u_2: u32) -> Self {
        Self { __base: __tuple_impl::with___forward_args(__forward_args { _empty: 0 }, __u, __u_2) }
    }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleU16U32 {
    pub __base: __tuple_impl<u16, u32>,
}

impl TupleU16U16 {
    #[inline(always)]
    pub unsafe fn parts(self) -> (u16, u16) { (self.__base.__value, self.__base.base___tuple_leaf_.__value) }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn new(__u: u16, __u_2: u16) -> Self {
        Self { __base: __tuple_impl::with___forward_args(__forward_args { _empty: 0 }, __u, __u_2) }
    }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleU16U16 {
    pub __base: __tuple_impl<u16, u16>,
}

impl TupleU16Label {
    #[inline(always)]
    pub unsafe fn parts(self) -> (u16, Ptr<label::Label>) {
        (self.__base.__value, self.__base.base___tuple_leaf_.__value)
    }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleU16Label {
    pub __base: __tuple_impl<u16, Ptr<label::Label>>,
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleU16RegisterRepresentation {
    pub __base: __tuple_impl<u16, RegisterRepresentation>,
}

impl TupleU16StackCheckFlag {
    #[inline(always)]
    pub unsafe fn parts(self) -> (u16, StackCheckFlag) { (self.__base.__value, self.__base.base___tuple_leaf_.__value) }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn new(__u: u16, __u_2: StackCheckFlag) -> Self {
        Self { __base: __tuple_impl::with___forward_args(__forward_args { _empty: 0 }, __u, __u_2) }
    }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleU16StackCheckFlag {
    pub __base: __tuple_impl<u16, StackCheckFlag>,
}

impl TupleU16 {
    #[inline(always)]
    pub unsafe fn parts(self) -> (u16,) { (self.__base.__value,) }

    #[inline]
    pub unsafe fn new(__u: u16) -> Self {
        Self { __base: TupleImplUsize::with___forward_args(__forward_args { _empty: 0 }, __u) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleU16 {
    pub __base: TupleImplUsize<u16>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleWord32V {
    pub __base: TupleImplWord32SmallVectorWord32,
}

impl TupleWord32V {
    #[inline]
    pub unsafe fn destroy(&self) { self.__base.destroy_3(); }

    // [tuple.cnstr]

    /// tuple() constructors (including allocator_arg_t variants)
    #[inline]
    pub unsafe fn construct(&self) { self.__base.construct(); }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleSharedFlag {
    pub __base: __tuple_impl<SharedFlag, bool>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleLazyDeoptOnThrow {
    pub __base: TupleImplUsize<LazyDeoptOnThrow>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleAbortReason {
    pub __base: TupleImplUsize<AbortReason>,
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleAllocationType {
    pub __base: __tuple_impl<AllocationType, AllocationAlignment>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleConvertReceiverMode {
    pub __base: TupleImplUsize<ConvertReceiverMode>,
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleCreateArgumentsType {
    pub __base: __tuple_impl<CreateArgumentsType, i32>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleDeoptimizeReason {
    pub __base: TupleImplUsize<DeoptimizeReason>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleElementsKind {
    pub __base: TupleImplUsize<ElementsKind>,
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleFloat64 {
    pub __base: __tuple_impl<Float64, DeoptimizeReason>,
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleScopeInfo {
    pub __base: __tuple_impl<Handle_2<ScopeInfo>, u32>,
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleSharedFunctionInfoFeedbackCell {
    pub __base: __tuple_impl<Handle_2<SharedFunctionInfo>, Handle_2<FeedbackCell>>,
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleLabelByteArray {
    pub __base: __tuple_impl<Ptr<label::Label>, Handle_2<ByteArray>>,
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleLabelU8 {
    pub __base: __tuple_impl<Ptr<label::Label>, ZoneVector<u8>>,
}

impl tuple_1<Ptr<label::Label>> {
    #[inline(always)]
    pub unsafe fn parts(self) -> (Ptr<label::Label>,) { (self.__base.__value,) }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleObjectConversionLazyDeoptOnThrow {
    pub __base: __tuple_impl<ObjectConversion, LazyDeoptOnThrow>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleObjectConversion {
    pub __base: TupleImplUsize<ObjectConversion>,
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleRegisterRegister {
    pub __base: __tuple_impl<register_x64::Register, register_x64::Register>,
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleRegisterZoneLabelRef {
    pub __base: __tuple_impl<register_x64::Register, ZoneLabelRef>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleRegister {
    pub __base: TupleImplUsize<register_x64::Register>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleRootIndex {
    pub __base: TupleImplUsize<RootIndex>,
}

impl TupleSourcePosition {
    #[inline(always)]
    pub unsafe fn parts(self) -> (SourcePosition, i32) { (self.__base.__value, self.__base.base___tuple_leaf_.__value) }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn new(__u: SourcePosition, __u_2: i32) -> Self {
        Self { __base: __tuple_impl::with___forward_args(__forward_args { _empty: 0 }, __u, __u_2) }
    }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleSourcePosition {
    pub __base: __tuple_impl<SourcePosition, i32>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleExternalPointerTagRange {
    pub __base: TupleImplUsize<CppHeapPointerTagRange>,
}

impl TupleAbstractCode {
    #[inline(always)]
    pub unsafe fn parts(self) -> (Tagged<AbstractCode>, i32) {
        (self.__base.__value, self.__base.base___tuple_leaf_.__value)
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn new(__u: Tagged<AbstractCode>, __u_2: i32) -> Self {
        Self { __base: __tuple_impl::with___forward_args(__forward_args { _empty: 0 }, __u, __u_2) }
    }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleAbstractCode {
    pub __base: __tuple_impl<Tagged<AbstractCode>, i32>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleTypedArrayAccessMode {
    pub __base: TupleImplUsize<TypedArrayAccessMode>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleXMMRegister {
    pub __base: TupleImplUsize<XMMRegister>,
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleXsumResult {
    pub __base: __tuple_impl<XsumResult, f64>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleMapRef {
    pub __base: TupleImplUsize<ZoneCompactSet<MapRef>>,
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleCheckForNull {
    pub __base: __tuple_impl<CheckForNull, SharedFlag>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleElementsTransition {
    pub __base: TupleImplUsize<ElementsTransition>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleElementsTransitionWithMultipleSources {
    pub __base: TupleImplUsize<ElementsTransitionWithMultipleSources>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleFeedbackSource {
    pub __base: TupleImplUsize<FeedbackSource>,
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleGrowFastElementsMode {
    pub __base: __tuple_impl<GrowFastElementsMode, FeedbackSource>,
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleHeapObjectRef {
    pub __base: __tuple_impl<HeapObjectRef, DeoptimizeReason>,
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleInternalizedStringRef {
    pub __base: __tuple_impl<InternalizedStringRef, DeoptimizeReason>,
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleJSTypedArrayRef {
    pub __base: __tuple_impl<JSTypedArrayRef, ElementsKind>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleNameRef {
    pub __base: TupleImplUsize<NameRef>,
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleNativeContextRef {
    pub __base: __tuple_impl<NativeContextRef, ConvertReceiverMode>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleStackCheckKind {
    pub __base: TupleImplUsize<StackCheckKind>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleWasmTypeCheckConfig {
    pub __base: TupleImplUsize<WasmTypeCheckConfig>,
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleArgumentsLengthOpKind {
    pub __base: __tuple_impl<ArgumentsLengthOpKind, i32>,
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleAtomicWord32PairOpKind {
    pub __base: __tuple_impl<AtomicWord32PairOpKind, i32>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleBigIntBinopOpKind {
    pub __base: TupleImplUsize<BigIntBinopOpKind>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleBigIntComparisonOpKind {
    pub __base: TupleImplUsize<BigIntComparisonOpKind>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleBigIntUnaryOpKind {
    pub __base: TupleImplUsize<BigIntUnaryOpKind>,
}

impl TupleBlock {
    #[inline(always)]
    pub unsafe fn parts(self) -> (Ptr<Block>, bool) { (self.__base.__value, self.__base.base___tuple_leaf_.__value) }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn new(__t: Ptr<Block>, __t_2: bool) -> Self {
        Self { __base: __tuple_impl::with___forward_args(__forward_args { _empty: 0 }, __t, __t_2) }
    }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleBlock {
    pub __base: __tuple_impl<Ptr<Block>, bool>,
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleComparisonOpKind {
    pub __base: __tuple_impl<ComparisonOpKind, RegisterRepresentation>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleWord32ConstOrV {
    pub __base: TupleImplWord32ConstOrVWord32,
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleConstantOpKind {
    pub __base: __tuple_impl<ConstantOpKind, ConstantOpStorage>,
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleUntaggedKind {
    pub __base:
        __tuple_impl<ConvertJSPrimitiveToUntaggedOpUntaggedKind, ConvertJSPrimitiveToUntaggedOpInputAssumptions>,
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleJSPrimitiveKind {
    pub __base: __tuple_impl<ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind, FeedbackSource>,
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleConvertOpKind {
    pub __base: __tuple_impl<ConvertOpKind, ConvertOpKind>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleDoubleArrayMinMaxOpKind {
    pub __base: TupleImplUsize<DoubleArrayMinMaxOpKind>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleFindOrderedHashEntryOpKind {
    pub __base: TupleImplUsize<FindOrderedHashEntryOpKind>,
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleFloatBinopOpKind {
    pub __base: __tuple_impl<FloatBinopOpKind, FloatRepresentation>,
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleFloatUnaryOpKind {
    pub __base: __tuple_impl<FloatUnaryOpKind, FloatRepresentation>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleFrameConstantOpKind {
    pub __base: TupleImplUsize<FrameConstantOpKind>,
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleGenericBinopOpKind {
    pub __base: __tuple_impl<GenericBinopOpKind, LazyDeoptOnThrow>,
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleGenericUnopOpKind {
    pub __base: __tuple_impl<GenericUnopOpKind, LazyDeoptOnThrow>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleJSStackCheckOpKind {
    pub __base: TupleImplUsize<JSStackCheckOpKind>,
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleLoadOpKind {
    pub __base: __tuple_impl<LoadOpKind, Simd128LoadPairDeinterleaveOpKind>,
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleNewArrayOpKind {
    pub __base: __tuple_impl<NewArrayOpKind, AllocationType>,
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleNumericKind {
    pub __base: __tuple_impl<NumericKind, FloatRepresentation>,
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleObjectIsOpKind {
    pub __base: __tuple_impl<ObjectIsOpKind, ObjectIsOpInputAssumptions>,
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleOpEffects {
    pub __base: __tuple_impl<OpEffects, bool>,
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleOverflowCheckedBinopOpKind {
    pub __base: __tuple_impl<OverflowCheckedBinopOpKind, WordRepresentation>,
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleOverflowCheckedUnaryOpKind {
    pub __base: __tuple_impl<OverflowCheckedUnaryOpKind, WordRepresentation>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleRegisterRepresentation {
    pub __base: TupleImplUsize<RegisterRepresentation>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleSameValueOpMode {
    pub __base: TupleImplUsize<SameValueOpMode>,
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleShiftOpKind {
    pub __base: __tuple_impl<ShiftOpKind, WordRepresentation>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleSimd128BinopOpKind {
    pub __base: TupleImplUsize<Simd128BinopOpKind>,
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleSimd128ExtractLaneOpKind {
    pub __base: __tuple_impl<Simd128ExtractLaneOpKind, u8>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleSimd128ReduceOpKind {
    pub __base: TupleImplUsize<Simd128ReduceOpKind>,
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleSimd128ReplaceLaneOpKind {
    pub __base: __tuple_impl<Simd128ReplaceLaneOpKind, u8>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleSimd128ShiftOpKind {
    pub __base: TupleImplUsize<Simd128ShiftOpKind>,
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleSimd128ShuffleOpKind {
    pub __base: __tuple_impl<Simd128ShuffleOpKind, array<u8, 16>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleSimd128SplatOpKind {
    pub __base: TupleImplUsize<Simd128SplatOpKind>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleSimd128TernaryOpKind {
    pub __base: TupleImplUsize<Simd128TernaryOpKind>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleSimd128TestOpKind {
    pub __base: TupleImplUsize<Simd128TestOpKind>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleSimd128UnaryOpKind {
    pub __base: TupleImplUsize<Simd128UnaryOpKind>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleSimd256BinopOpKind {
    pub __base: TupleImplUsize<Simd256BinopOpKind>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleSimd256ShiftOpKind {
    pub __base: TupleImplUsize<Simd256ShiftOpKind>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleSimd256SplatOpKind {
    pub __base: TupleImplUsize<Simd256SplatOpKind>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleSimd256TernaryOpKind {
    pub __base: TupleImplUsize<Simd256TernaryOpKind>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleSimd256UnaryOpKind {
    pub __base: TupleImplUsize<Simd256UnaryOpKind>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleSimd256UnpackOpKind {
    pub __base: TupleImplUsize<Simd256UnpackOpKind>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleStringAtOpKind {
    pub __base: TupleImplUsize<StringAtOpKind>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleStringComparisonOpKind {
    pub __base: TupleImplUsize<StringComparisonOpKind>,
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleStringToCaseIntlOpKind {
    pub __base: __tuple_impl<StringToCaseIntlOpKind, LazyDeoptOnThrow>,
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleUntaggedKind_2 {
    pub __base:
        __tuple_impl<TruncateJSPrimitiveToUntaggedOpUntaggedKind, TruncateJSPrimitiveToUntaggedOpInputAssumptions>,
}

impl TupleVV<V<Any>> {
    #[inline(always)]
    pub unsafe fn parts(self) -> (V<Any>, V<Any>) { (self.__base.__value, self.__base.base___tuple_leaf_.__value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleWord32PairBinopOpKind {
    pub __base: TupleImplUsize<Word32PairBinopOpKind>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleWord64AddSub128BinopOpKind {
    pub __base: TupleImplUsize<Word64AddSub128BinopOpKind>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleWord64MulWideOpKind {
    pub __base: TupleImplUsize<Word64MulWideOpKind>,
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleWordBinopOpKind {
    pub __base: __tuple_impl<WordBinopOpKind, WordRepresentation>,
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleWordUnaryOpKind {
    pub __base: __tuple_impl<WordUnaryOpKind, WordRepresentation>,
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleRegisterNodeType {
    pub __base: __tuple_impl<Register, NodeType>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleLiteralFlag {
    pub __base: TupleImplUsize<LiteralFlag>,
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleAssertConditionAbortReason {
    pub __base: __tuple_impl<AssertCondition, AbortReason>,
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleAssertConditionDeoptimizeReason {
    pub __base: __tuple_impl<AssertCondition, DeoptimizeReason>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleBuiltinStringPrototypeCharCodeOrCodePointAtMode {
    pub __base: TupleImplUsize<BuiltinStringPrototypeCharCodeOrCodePointAtMode>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleCheckType {
    pub __base: TupleImplUsize<CheckType>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleIeee754Function {
    pub __base: TupleImplUsize<Float64Ieee754BinaryIeee754Function>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleIeee754Function_2 {
    pub __base: TupleImplUsize<Float64Ieee754UnaryIeee754Function>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleFloat64RoundKind {
    pub __base: TupleImplUsize<Float64RoundKind>,
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleInputU32 {
    pub __base: __tuple_impl<Input, u32>,
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleInputSmi {
    pub __base: __tuple_impl<Input, TaggedSmi>,
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleInputInput {
    pub __base: __tuple_impl<Input, Input>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleInput {
    pub __base: TupleImplUsize<Input>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleLoadType {
    pub __base: TupleImplUsize<LoadType>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleNumberConversionMode {
    pub __base: TupleImplUsize<NumberConversionMode>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleStringEqualInputMode {
    pub __base: TupleImplUsize<StringEqualInputMode>,
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleZoneLabelRef {
    pub __base: __tuple_impl<ZoneLabelRef, Ptr<Node>>,
}

impl TupleStandardCharacterSetU32 {
    #[inline(always)]
    pub unsafe fn parts(self) -> (StandardCharacterSet, u32) {
        (self.__base.__value, self.__base.base___tuple_leaf_.__value)
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn new(__u: StandardCharacterSet, __u_2: u32) -> Self {
        Self { __base: __tuple_impl::with___forward_args(__forward_args { _empty: 0 }, __u, __u_2) }
    }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleStandardCharacterSetU32 {
    pub __base: __tuple_impl<StandardCharacterSet, u32>,
}

impl TupleStandardCharacterSetLabel {
    #[inline(always)]
    pub unsafe fn parts(self) -> (StandardCharacterSet, Ptr<label::Label>) {
        (self.__base.__value, self.__base.base___tuple_leaf_.__value)
    }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleStandardCharacterSetLabel {
    pub __base: __tuple_impl<StandardCharacterSet, Ptr<label::Label>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleModuleTypeIndex {
    pub __base: TupleImplUsize<ModuleTypeIndex>,
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleValueTypeTrapId {
    pub __base: __tuple_impl<ValueType, TrapId>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleValueType {
    pub __base: TupleImplUsize<ValueType>,
}

#[cfg(not(feature = "libv8.so"))]
impl TupleVV<V<Word32>> {
    #[inline]
    pub unsafe fn new() -> Self { Self { __base: __tuple_impl::new() } }
}

#[cfg(not(feature = "libv8.so"))]
impl TupleBoolDeoptimizeParameters {
    #[inline]
    pub unsafe fn new(__t: bool, __t_2: Ptr<DeoptimizeParameters>) -> Self {
        Self { __base: __tuple_impl::with___forward_args(__forward_args { _empty: 0 }, __t, __t_2) }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TupleBoolTrapId {
    #[inline]
    pub unsafe fn new(__t: bool, __t_2: TrapId) -> Self {
        Self { __base: __tuple_impl::with___forward_args(__forward_args { _empty: 0 }, __t, __t_2) }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TupleBoolFrameStateData {
    #[inline]
    pub unsafe fn new(__t: bool, __t_2: Ptr<FrameStateData>) -> Self {
        Self { __base: __tuple_impl::with___forward_args_5(__forward_args { _empty: 0 }, __t, __t_2) }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TupleStructType {
    #[inline]
    pub unsafe fn new(__t: Ptr<StructType>, __t_2: ModuleTypeIndex) -> Self {
        Self { __base: __tuple_impl::with___forward_args(__forward_args { _empty: 0 }, __t, __t_2) }
    }
}

impl TupleArray<array<u8, 16>> {
    #[inline]
    pub unsafe fn new(__t: array<u8, 16>) -> Self {
        Self { __base: TupleImplUsize::with___forward_args(__forward_args { _empty: 0 }, __t) }
    }
}

impl TupleArray<array<u8, 32>> {
    #[inline]
    pub unsafe fn new(__t: Ptr<array<u8, 32>>) -> Self {
        Self { __base: TupleImplUsize::with___forward_args_3(__forward_args { _empty: 0 }, __t) }
    }
}

impl tuple_1_3 {
    #[inline]
    pub unsafe fn new(__t: usize) -> Self {
        Self { __base: TupleImplUsize::with___forward_args(__forward_args { _empty: 0 }, __t) }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TupleU16RegisterRepresentation {
    #[inline]
    pub unsafe fn new(__t: u16, __t_2: RegisterRepresentation) -> Self {
        Self { __base: __tuple_impl::with___forward_args(__forward_args { _empty: 0 }, __t, __t_2) }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TupleSharedFlag {
    #[inline]
    pub unsafe fn new(__t: SharedFlag, __t_2: bool) -> Self {
        Self { __base: __tuple_impl::with___forward_args(__forward_args { _empty: 0 }, __t, __t_2) }
    }
}

impl TupleLazyDeoptOnThrow {
    #[inline]
    pub unsafe fn new(__t: LazyDeoptOnThrow) -> Self {
        Self { __base: TupleImplUsize::with___forward_args(__forward_args { _empty: 0 }, __t) }
    }
}

impl TupleAbortReason {
    #[inline]
    pub unsafe fn new(__t: AbortReason) -> Self {
        Self { __base: TupleImplUsize::with___forward_args(__forward_args { _empty: 0 }, __t) }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TupleAllocationType {
    #[inline]
    pub unsafe fn new(__t: AllocationType, __t_2: AllocationAlignment) -> Self {
        Self { __base: __tuple_impl::with___forward_args(__forward_args { _empty: 0 }, __t, __t_2) }
    }
}

impl TupleConvertReceiverMode {
    #[inline]
    pub unsafe fn new(__t: ConvertReceiverMode) -> Self {
        Self { __base: TupleImplUsize::with___forward_args(__forward_args { _empty: 0 }, __t) }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TupleCreateArgumentsType {
    #[inline]
    pub unsafe fn new(__t: CreateArgumentsType, __t_2: i32) -> Self {
        Self { __base: __tuple_impl::with___forward_args(__forward_args { _empty: 0 }, __t, __t_2) }
    }
}

impl TupleElementsKind {
    #[inline]
    pub unsafe fn from_copy(__t: ElementsKind) -> Self {
        Self { __base: TupleImplUsize::with___forward_args(__forward_args { _empty: 0 }, __t) }
    }

    #[inline]
    pub unsafe fn new(__u: ElementsKind) -> Self {
        Self { __base: TupleImplUsize::with___forward_args(__forward_args { _empty: 0 }, __u) }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TupleScopeInfo {
    #[inline]
    pub unsafe fn new(__t: Handle_2<ScopeInfo>, __t_2: u32) -> Self {
        Self { __base: __tuple_impl::with___forward_args(__forward_args { _empty: 0 }, __t, __t_2) }
    }

    #[inline]
    pub unsafe fn with_value(__u: Handle_2<ScopeInfo>, __u_2: u32) -> Self {
        Self { __base: __tuple_impl::with___forward_args(__forward_args { _empty: 0 }, __u, __u_2) }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TupleSharedFunctionInfoFeedbackCell {
    #[inline]
    pub unsafe fn new(__t: Handle_2<SharedFunctionInfo>, __t_2: Handle_2<FeedbackCell>) -> Self {
        Self { __base: __tuple_impl::with___forward_args(__forward_args { _empty: 0 }, __t, __t_2) }
    }

    #[inline]
    pub unsafe fn with_value(__u: Handle_2<SharedFunctionInfo>, __u_2: Handle_2<FeedbackCell>) -> Self {
        Self { __base: __tuple_impl::with___forward_args(__forward_args { _empty: 0 }, __u, __u_2) }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TupleObjectConversionLazyDeoptOnThrow {
    #[inline]
    pub unsafe fn new(__t: ObjectConversion, __t_2: LazyDeoptOnThrow) -> Self {
        Self { __base: __tuple_impl::with___forward_args(__forward_args { _empty: 0 }, __t, __t_2) }
    }
}

impl TupleObjectConversion {
    #[inline]
    pub unsafe fn new(__t: ObjectConversion) -> Self {
        Self { __base: TupleImplUsize::with___forward_args(__forward_args { _empty: 0 }, __t) }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TupleRegisterRegister {
    #[inline]
    pub unsafe fn new(__t: register_x64::Register, __t_2: register_x64::Register) -> Self {
        Self { __base: __tuple_impl::with___forward_args(__forward_args { _empty: 0 }, __t, __t_2) }
    }

    #[inline]
    pub unsafe fn with_value(__u: register_x64::Register, __u_2: register_x64::Register) -> Self {
        Self { __base: __tuple_impl::with___forward_args(__forward_args { _empty: 0 }, __u, __u_2) }
    }
}

impl TupleRegister {
    #[inline]
    pub unsafe fn new(__t: register_x64::Register) -> Self {
        Self { __base: TupleImplUsize::with___forward_args(__forward_args { _empty: 0 }, __t) }
    }

    #[inline]
    pub unsafe fn from_mut(__u: register_x64::Register) -> Self {
        Self { __base: TupleImplUsize::with___forward_args(__forward_args { _empty: 0 }, __u) }
    }
}

impl TupleRootIndex {
    #[inline]
    pub unsafe fn new(__t: RootIndex) -> Self {
        Self { __base: TupleImplUsize::with___forward_args(__forward_args { _empty: 0 }, __t) }
    }
}

impl TupleExternalPointerTagRange {
    #[inline]
    pub unsafe fn new(__t: CppHeapPointerTagRange) -> Self {
        Self { __base: TupleImplUsize::with___forward_args(__forward_args { _empty: 0 }, __t) }
    }
}

impl TupleXMMRegister {
    #[inline]
    pub unsafe fn new(__t: XMMRegister) -> Self {
        Self { __base: TupleImplUsize::with___forward_args(__forward_args { _empty: 0 }, __t) }
    }

    #[inline]
    pub unsafe fn from_mut(__u: XMMRegister) -> Self {
        Self { __base: TupleImplUsize::with___forward_args(__forward_args { _empty: 0 }, __u) }
    }
}

impl TupleMapRef {
    #[inline]
    pub unsafe fn new(__t: ZoneCompactSet<MapRef>) -> Self {
        Self { __base: TupleImplUsize::with___forward_args(__forward_args { _empty: 0 }, __t) }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TupleCheckForNull {
    #[inline]
    pub unsafe fn new(__t: CheckForNull, __t_2: SharedFlag) -> Self {
        Self { __base: __tuple_impl::with___forward_args(__forward_args { _empty: 0 }, __t, __t_2) }
    }
}

impl TupleElementsTransition {
    #[inline]
    pub unsafe fn new(__t: Ptr<ElementsTransition>) -> Self {
        Self { __base: TupleImplUsize::with___forward_args_3(__forward_args { _empty: 0 }, __t) }
    }
}

impl TupleElementsTransitionWithMultipleSources {
    #[inline]
    pub unsafe fn new(__t: Ptr<ElementsTransitionWithMultipleSources>) -> Self {
        Self { __base: TupleImplUsize::with___forward_args_3(__forward_args { _empty: 0 }, __t) }
    }
}

impl TupleFeedbackSource {
    #[inline]
    pub unsafe fn new(__t: FeedbackSource) -> Self {
        Self { __base: TupleImplUsize::with___forward_args(__forward_args { _empty: 0 }, __t) }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TupleGrowFastElementsMode {
    #[inline]
    pub unsafe fn new(__t: GrowFastElementsMode, __t_2: FeedbackSource) -> Self {
        Self { __base: __tuple_impl::with___forward_args(__forward_args { _empty: 0 }, __t, __t_2) }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TupleJSTypedArrayRef {
    #[inline]
    pub unsafe fn new(__t: JSTypedArrayRef, __t_2: ElementsKind) -> Self {
        Self { __base: __tuple_impl::with___forward_args(__forward_args { _empty: 0 }, __t, __t_2) }
    }
}

impl TupleNameRef {
    #[inline]
    pub unsafe fn new(__t: NameRef) -> Self {
        Self { __base: TupleImplUsize::with___forward_args(__forward_args { _empty: 0 }, __t) }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TupleNativeContextRef {
    #[inline]
    pub unsafe fn new(__t: NativeContextRef, __t_2: ConvertReceiverMode) -> Self {
        Self { __base: __tuple_impl::with___forward_args(__forward_args { _empty: 0 }, __t, __t_2) }
    }
}

impl TupleStackCheckKind {
    #[inline]
    pub unsafe fn new(__t: StackCheckKind) -> Self {
        Self { __base: TupleImplUsize::with___forward_args(__forward_args { _empty: 0 }, __t) }
    }
}

impl TupleWasmTypeCheckConfig {
    #[inline]
    pub unsafe fn new(__t: WasmTypeCheckConfig) -> Self {
        Self { __base: TupleImplUsize::with___forward_args(__forward_args { _empty: 0 }, __t) }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TupleArgumentsLengthOpKind {
    #[inline]
    pub unsafe fn new(__t: ArgumentsLengthOpKind, __t_2: i32) -> Self {
        Self { __base: __tuple_impl::with___forward_args(__forward_args { _empty: 0 }, __t, __t_2) }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TupleAtomicWord32PairOpKind {
    #[inline]
    pub unsafe fn new(__t: AtomicWord32PairOpKind, __t_2: i32) -> Self {
        Self { __base: __tuple_impl::with___forward_args(__forward_args { _empty: 0 }, __t, __t_2) }
    }
}

impl TupleBigIntBinopOpKind {
    #[inline]
    pub unsafe fn new(__t: BigIntBinopOpKind) -> Self {
        Self { __base: TupleImplUsize::with___forward_args(__forward_args { _empty: 0 }, __t) }
    }
}

impl TupleBigIntComparisonOpKind {
    #[inline]
    pub unsafe fn new(__t: BigIntComparisonOpKind) -> Self {
        Self { __base: TupleImplUsize::with___forward_args(__forward_args { _empty: 0 }, __t) }
    }
}

impl TupleBigIntUnaryOpKind {
    #[inline]
    pub unsafe fn new(__t: BigIntUnaryOpKind) -> Self {
        Self { __base: TupleImplUsize::with___forward_args(__forward_args { _empty: 0 }, __t) }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TupleComparisonOpKind {
    #[inline]
    pub unsafe fn new(__t: ComparisonOpKind, __t_2: RegisterRepresentation) -> Self {
        Self { __base: __tuple_impl::with___forward_args(__forward_args { _empty: 0 }, __t, __t_2) }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TupleConstantOpKind {
    #[inline]
    pub unsafe fn new(__t: ConstantOpKind, __t_2: ConstantOpStorage) -> Self {
        Self { __base: __tuple_impl::with___forward_args(__forward_args { _empty: 0 }, __t, __t_2) }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TupleUntaggedKind {
    #[inline]
    pub unsafe fn new(
        __t: ConvertJSPrimitiveToUntaggedOpUntaggedKind,
        __t_2: ConvertJSPrimitiveToUntaggedOpInputAssumptions,
    ) -> Self {
        Self { __base: __tuple_impl::with___forward_args(__forward_args { _empty: 0 }, __t, __t_2) }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TupleJSPrimitiveKind {
    #[inline]
    pub unsafe fn new(__t: ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind, __t_2: FeedbackSource) -> Self {
        Self { __base: __tuple_impl::with___forward_args(__forward_args { _empty: 0 }, __t, __t_2) }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TupleConvertOpKind {
    #[inline]
    pub unsafe fn new(__t: ConvertOpKind, __t_2: ConvertOpKind) -> Self {
        Self { __base: __tuple_impl::with___forward_args(__forward_args { _empty: 0 }, __t, __t_2) }
    }
}

impl TupleDoubleArrayMinMaxOpKind {
    #[inline]
    pub unsafe fn new(__t: DoubleArrayMinMaxOpKind) -> Self {
        Self { __base: TupleImplUsize::with___forward_args(__forward_args { _empty: 0 }, __t) }
    }
}

impl TupleFindOrderedHashEntryOpKind {
    #[inline]
    pub unsafe fn new(__t: FindOrderedHashEntryOpKind) -> Self {
        Self { __base: TupleImplUsize::with___forward_args(__forward_args { _empty: 0 }, __t) }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TupleFloatBinopOpKind {
    #[inline]
    pub unsafe fn new(__t: FloatBinopOpKind, __t_2: FloatRepresentation) -> Self {
        Self { __base: __tuple_impl::with___forward_args(__forward_args { _empty: 0 }, __t, __t_2) }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TupleFloatUnaryOpKind {
    #[inline]
    pub unsafe fn new(__t: FloatUnaryOpKind, __t_2: FloatRepresentation) -> Self {
        Self { __base: __tuple_impl::with___forward_args(__forward_args { _empty: 0 }, __t, __t_2) }
    }
}

impl TupleFrameConstantOpKind {
    #[inline]
    pub unsafe fn new(__t: FrameConstantOpKind) -> Self {
        Self { __base: TupleImplUsize::with___forward_args(__forward_args { _empty: 0 }, __t) }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TupleGenericBinopOpKind {
    #[inline]
    pub unsafe fn new(__t: GenericBinopOpKind, __t_2: LazyDeoptOnThrow) -> Self {
        Self { __base: __tuple_impl::with___forward_args(__forward_args { _empty: 0 }, __t, __t_2) }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TupleGenericUnopOpKind {
    #[inline]
    pub unsafe fn new(__t: GenericUnopOpKind, __t_2: LazyDeoptOnThrow) -> Self {
        Self { __base: __tuple_impl::with___forward_args(__forward_args { _empty: 0 }, __t, __t_2) }
    }
}

impl TupleJSStackCheckOpKind {
    #[inline]
    pub unsafe fn new(__t: JSStackCheckOpKind) -> Self {
        Self { __base: TupleImplUsize::with___forward_args(__forward_args { _empty: 0 }, __t) }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TupleLoadOpKind {
    #[inline]
    pub unsafe fn new(__t: LoadOpKind, __t_2: Simd128LoadPairDeinterleaveOpKind) -> Self {
        Self { __base: __tuple_impl::with___forward_args(__forward_args { _empty: 0 }, __t, __t_2) }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TupleNewArrayOpKind {
    #[inline]
    pub unsafe fn new(__t: NewArrayOpKind, __t_2: AllocationType) -> Self {
        Self { __base: __tuple_impl::with___forward_args(__forward_args { _empty: 0 }, __t, __t_2) }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TupleNumericKind {
    #[inline]
    pub unsafe fn new(__t: NumericKind, __t_2: FloatRepresentation) -> Self {
        Self { __base: __tuple_impl::with___forward_args(__forward_args { _empty: 0 }, __t, __t_2) }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TupleObjectIsOpKind {
    #[inline]
    pub unsafe fn new(__t: ObjectIsOpKind, __t_2: ObjectIsOpInputAssumptions) -> Self {
        Self { __base: __tuple_impl::with___forward_args(__forward_args { _empty: 0 }, __t, __t_2) }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TupleOpEffects {
    #[inline]
    pub unsafe fn new(__t: OpEffects, __t_2: bool) -> Self {
        Self { __base: __tuple_impl::with___forward_args(__forward_args { _empty: 0 }, __t, __t_2) }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TupleOverflowCheckedBinopOpKind {
    #[inline]
    pub unsafe fn new(__t: OverflowCheckedBinopOpKind, __t_2: WordRepresentation) -> Self {
        Self { __base: __tuple_impl::with___forward_args(__forward_args { _empty: 0 }, __t, __t_2) }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TupleOverflowCheckedUnaryOpKind {
    #[inline]
    pub unsafe fn new(__t: OverflowCheckedUnaryOpKind, __t_2: WordRepresentation) -> Self {
        Self { __base: __tuple_impl::with___forward_args(__forward_args { _empty: 0 }, __t, __t_2) }
    }
}

impl tuple<RegisterRepresentation, Type, bool> {
    #[inline]
    pub unsafe fn with_3_values_register_representation(
        __t: RegisterRepresentation,
        __t_2: Ptr<Type>,
        __t_3: bool,
    ) -> Self {
        Self { __base: __tuple_impl_3::with___forward_args_2(__forward_args { _empty: 0 }, __t, __t_2, __t_3) }
    }
}

impl TupleRegisterRepresentation {
    #[inline]
    pub unsafe fn new(__t: RegisterRepresentation) -> Self {
        Self { __base: TupleImplUsize::with___forward_args(__forward_args { _empty: 0 }, __t) }
    }
}

impl TupleSameValueOpMode {
    #[inline]
    pub unsafe fn new(__t: SameValueOpMode) -> Self {
        Self { __base: TupleImplUsize::with___forward_args(__forward_args { _empty: 0 }, __t) }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TupleShiftOpKind {
    #[inline]
    pub unsafe fn new(__t: ShiftOpKind, __t_2: WordRepresentation) -> Self {
        Self { __base: __tuple_impl::with___forward_args(__forward_args { _empty: 0 }, __t, __t_2) }
    }
}

impl TupleSimd128BinopOpKind {
    #[inline]
    pub unsafe fn new(__t: Simd128BinopOpKind) -> Self {
        Self { __base: TupleImplUsize::with___forward_args(__forward_args { _empty: 0 }, __t) }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TupleSimd128ExtractLaneOpKind {
    #[inline]
    pub unsafe fn new(__t: Simd128ExtractLaneOpKind, __t_2: u8) -> Self {
        Self { __base: __tuple_impl::with___forward_args(__forward_args { _empty: 0 }, __t, __t_2) }
    }
}

impl TupleSimd128ReduceOpKind {
    #[inline]
    pub unsafe fn new(__t: Simd128ReduceOpKind) -> Self {
        Self { __base: TupleImplUsize::with___forward_args(__forward_args { _empty: 0 }, __t) }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TupleSimd128ReplaceLaneOpKind {
    #[inline]
    pub unsafe fn new(__t: Simd128ReplaceLaneOpKind, __t_2: u8) -> Self {
        Self { __base: __tuple_impl::with___forward_args(__forward_args { _empty: 0 }, __t, __t_2) }
    }
}

impl TupleSimd128ShiftOpKind {
    #[inline]
    pub unsafe fn new(__t: Simd128ShiftOpKind) -> Self {
        Self { __base: TupleImplUsize::with___forward_args(__forward_args { _empty: 0 }, __t) }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TupleSimd128ShuffleOpKind {
    #[inline]
    pub unsafe fn new(__t: Simd128ShuffleOpKind, __t_2: array<u8, 16>) -> Self {
        Self { __base: __tuple_impl::with___forward_args(__forward_args { _empty: 0 }, __t, __t_2) }
    }
}

impl TupleSimd128SplatOpKind {
    #[inline]
    pub unsafe fn new(__t: Simd128SplatOpKind) -> Self {
        Self { __base: TupleImplUsize::with___forward_args(__forward_args { _empty: 0 }, __t) }
    }
}

impl TupleSimd128TernaryOpKind {
    #[inline]
    pub unsafe fn new(__t: Simd128TernaryOpKind) -> Self {
        Self { __base: TupleImplUsize::with___forward_args(__forward_args { _empty: 0 }, __t) }
    }
}

impl TupleSimd128TestOpKind {
    #[inline]
    pub unsafe fn new(__t: Simd128TestOpKind) -> Self {
        Self { __base: TupleImplUsize::with___forward_args(__forward_args { _empty: 0 }, __t) }
    }
}

impl TupleSimd128UnaryOpKind {
    #[inline]
    pub unsafe fn new(__t: Simd128UnaryOpKind) -> Self {
        Self { __base: TupleImplUsize::with___forward_args(__forward_args { _empty: 0 }, __t) }
    }
}

impl TupleSimd256BinopOpKind {
    #[inline]
    pub unsafe fn new(__t: Simd256BinopOpKind) -> Self {
        Self { __base: TupleImplUsize::with___forward_args(__forward_args { _empty: 0 }, __t) }
    }
}

impl TupleSimd256ShiftOpKind {
    #[inline]
    pub unsafe fn new(__t: Simd256ShiftOpKind) -> Self {
        Self { __base: TupleImplUsize::with___forward_args(__forward_args { _empty: 0 }, __t) }
    }
}

impl TupleSimd256SplatOpKind {
    #[inline]
    pub unsafe fn new(__t: Simd256SplatOpKind) -> Self {
        Self { __base: TupleImplUsize::with___forward_args(__forward_args { _empty: 0 }, __t) }
    }
}

impl TupleSimd256TernaryOpKind {
    #[inline]
    pub unsafe fn new(__t: Simd256TernaryOpKind) -> Self {
        Self { __base: TupleImplUsize::with___forward_args(__forward_args { _empty: 0 }, __t) }
    }
}

impl TupleSimd256UnaryOpKind {
    #[inline]
    pub unsafe fn new(__t: Simd256UnaryOpKind) -> Self {
        Self { __base: TupleImplUsize::with___forward_args(__forward_args { _empty: 0 }, __t) }
    }
}

impl TupleSimd256UnpackOpKind {
    #[inline]
    pub unsafe fn new(__t: Simd256UnpackOpKind) -> Self {
        Self { __base: TupleImplUsize::with___forward_args(__forward_args { _empty: 0 }, __t) }
    }
}

impl TupleStringAtOpKind {
    #[inline]
    pub unsafe fn new(__t: StringAtOpKind) -> Self {
        Self { __base: TupleImplUsize::with___forward_args(__forward_args { _empty: 0 }, __t) }
    }
}

impl TupleStringComparisonOpKind {
    #[inline]
    pub unsafe fn new(__t: StringComparisonOpKind) -> Self {
        Self { __base: TupleImplUsize::with___forward_args(__forward_args { _empty: 0 }, __t) }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TupleStringToCaseIntlOpKind {
    #[inline]
    pub unsafe fn new(__t: StringToCaseIntlOpKind, __t_2: LazyDeoptOnThrow) -> Self {
        Self { __base: __tuple_impl::with___forward_args(__forward_args { _empty: 0 }, __t, __t_2) }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TupleUntaggedKind_2 {
    #[inline]
    pub unsafe fn new(
        __t: TruncateJSPrimitiveToUntaggedOpUntaggedKind,
        __t_2: TruncateJSPrimitiveToUntaggedOpInputAssumptions,
    ) -> Self {
        Self { __base: __tuple_impl::with___forward_args(__forward_args { _empty: 0 }, __t, __t_2) }
    }
}

impl TupleWord32PairBinopOpKind {
    #[inline]
    pub unsafe fn new(__t: Word32PairBinopOpKind) -> Self {
        Self { __base: TupleImplUsize::with___forward_args(__forward_args { _empty: 0 }, __t) }
    }
}

impl TupleWord64AddSub128BinopOpKind {
    #[inline]
    pub unsafe fn new(__t: Word64AddSub128BinopOpKind) -> Self {
        Self { __base: TupleImplUsize::with___forward_args(__forward_args { _empty: 0 }, __t) }
    }
}

impl TupleWord64MulWideOpKind {
    #[inline]
    pub unsafe fn new(__t: Word64MulWideOpKind) -> Self {
        Self { __base: TupleImplUsize::with___forward_args(__forward_args { _empty: 0 }, __t) }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TupleWordBinopOpKind {
    #[inline]
    pub unsafe fn new(__t: WordBinopOpKind, __t_2: WordRepresentation) -> Self {
        Self { __base: __tuple_impl::with___forward_args(__forward_args { _empty: 0 }, __t, __t_2) }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TupleWordUnaryOpKind {
    #[inline]
    pub unsafe fn new(__t: WordUnaryOpKind, __t_2: WordRepresentation) -> Self {
        Self { __base: __tuple_impl::with___forward_args(__forward_args { _empty: 0 }, __t, __t_2) }
    }
}

impl TupleLiteralFlag {
    #[inline]
    pub unsafe fn new(__t: LiteralFlag) -> Self {
        Self { __base: TupleImplUsize::with___forward_args(__forward_args { _empty: 0 }, __t) }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TupleAssertConditionAbortReason {
    #[inline]
    pub unsafe fn new(__t: AssertCondition, __t_2: AbortReason) -> Self {
        Self { __base: __tuple_impl::with___forward_args(__forward_args { _empty: 0 }, __t, __t_2) }
    }
}

impl TupleIeee754Function {
    #[inline]
    pub unsafe fn new(__t: Float64Ieee754BinaryIeee754Function) -> Self {
        Self { __base: TupleImplUsize::with___forward_args(__forward_args { _empty: 0 }, __t) }
    }
}

impl TupleIeee754Function_2 {
    #[inline]
    pub unsafe fn new(__t: Float64Ieee754UnaryIeee754Function) -> Self {
        Self { __base: TupleImplUsize::with___forward_args(__forward_args { _empty: 0 }, __t) }
    }
}

impl TupleFloat64RoundKind {
    #[inline]
    pub unsafe fn new(__t: Float64RoundKind) -> Self {
        Self { __base: TupleImplUsize::with___forward_args(__forward_args { _empty: 0 }, __t) }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TupleInputU32 {
    #[inline]
    pub unsafe fn new(__t: Input, __t_2: u32) -> Self {
        Self { __base: __tuple_impl::with___forward_args(__forward_args { _empty: 0 }, __t, __t_2) }
    }

    #[inline]
    pub unsafe fn with_value(__u: Input, __u_2: u32) -> Self {
        Self { __base: __tuple_impl::with___forward_args(__forward_args { _empty: 0 }, __u, __u_2) }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TupleInputSmi {
    #[inline]
    pub unsafe fn new(__t: Input, __t_2: TaggedSmi) -> Self {
        Self { __base: __tuple_impl::with___forward_args(__forward_args { _empty: 0 }, __t, __t_2) }
    }

    #[inline]
    pub unsafe fn with_value(__u: Input, __u_2: TaggedSmi) -> Self {
        Self { __base: __tuple_impl::with___forward_args(__forward_args { _empty: 0 }, __u, __u_2) }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TupleInputInput {
    #[inline]
    pub unsafe fn new(__t: Input, __t_2: Input) -> Self {
        Self { __base: __tuple_impl::with___forward_args(__forward_args { _empty: 0 }, __t, __t_2) }
    }

    #[inline]
    pub unsafe fn with_value(__u: Input, __u_2: Input) -> Self {
        Self { __base: __tuple_impl::with___forward_args(__forward_args { _empty: 0 }, __u, __u_2) }
    }
}

impl TupleInput {
    #[inline]
    pub unsafe fn new(__t: Input) -> Self {
        Self { __base: TupleImplUsize::with___forward_args(__forward_args { _empty: 0 }, __t) }
    }

    #[inline]
    pub unsafe fn from_mut(__u: Input) -> Self {
        Self { __base: TupleImplUsize::with___forward_args(__forward_args { _empty: 0 }, __u) }
    }
}

impl TupleStringEqualInputMode {
    #[inline]
    pub unsafe fn new(__t: StringEqualInputMode) -> Self {
        Self { __base: TupleImplUsize::with___forward_args(__forward_args { _empty: 0 }, __t) }
    }
}

impl TupleModuleTypeIndex {
    #[inline]
    pub unsafe fn new(__t: ModuleTypeIndex) -> Self {
        Self { __base: TupleImplUsize::with___forward_args(__forward_args { _empty: 0 }, __t) }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TupleValueTypeTrapId {
    #[inline]
    pub unsafe fn new(__t: ValueType, __t_2: TrapId) -> Self {
        Self { __base: __tuple_impl::with___forward_args(__forward_args { _empty: 0 }, __t, __t_2) }
    }
}

impl TupleValueType {
    #[inline]
    pub unsafe fn new(__t: ValueType) -> Self {
        Self { __base: TupleImplUsize::with___forward_args(__forward_args { _empty: 0 }, __t) }
    }
}

impl TupleOperation {
    #[inline]
    pub unsafe fn new(__u: Operation) -> Self {
        Self { __base: TupleImplUsize::with___forward_args(__forward_args { _empty: 0 }, __u) }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TupleI32I32 {
    #[inline]
    pub unsafe fn with_value(__u: i32, __u_2: i32) -> Self {
        Self { __base: __tuple_impl::with___forward_args(__forward_args { _empty: 0 }, __u, __u_2) }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TupleI32DeoptimizeReason {
    #[inline]
    pub unsafe fn new(__u: i32, __u_2: DeoptimizeReason) -> Self {
        Self { __base: __tuple_impl::with___forward_args(__forward_args { _empty: 0 }, __u, __u_2) }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TupleI32Label {
    #[inline]
    pub unsafe fn new(__u: i32, __u_2: Ptr<label::Label>) -> Self {
        Self { __base: __tuple_impl::with___forward_args(__forward_args { _empty: 0 }, __u, __u_2) }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TupleI32MaybeAssignedFlag {
    #[inline]
    pub unsafe fn new(__u: i32, __u_2: MaybeAssignedFlag) -> Self {
        Self { __base: __tuple_impl::with___forward_args(__forward_args { _empty: 0 }, __u, __u_2) }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TupleI32StackCheckFlag {
    #[inline]
    pub unsafe fn new(__u: i32, __u_2: StackCheckFlag) -> Self {
        Self { __base: __tuple_impl::with___forward_args(__forward_args { _empty: 0 }, __u, __u_2) }
    }
}

impl TupleI16U8 {
    #[inline]
    pub unsafe fn construct(
        &self,
        __u: i16,
        __u_2: i16,
        __u_3: u16,
        __u_4: Ptr<ZoneVector<u8>>,
        __u_5: Ptr<i32>,
        __u_6: Ptr<Ptr<label::Label>>,
        __u_7: Ptr<Ptr<label::Label>>,
    ) {
        self.__base.construct(__forward_args { _empty: 0 }, __u, __u_2, __u_3, __u_4, __u_5, __u_6, __u_7);
    }

    /// Copy and move constructors (including the allocator_arg_t variants)
    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) { self.__base.construct_copy(other.__base.p()); }
}

impl TupleI32<i16, ZoneVector<u8>, Ptr<label::Label>> {
    #[inline]
    pub unsafe fn construct(
        &self,
        __u: i16,
        __u_2: i16,
        __u_3: Ptr<ZoneVector<u8>>,
        __u_4: Ptr<i32>,
        __u_5: Ptr<Ptr<label::Label>>,
        __u_6: Ptr<i16>,
        __u_7: Ptr<u32>,
        __u_8: Ptr<u32>,
        __u_9: Ptr<i16>,
        __u_10: Ptr<i32>,
        __u_11: Ptr<i16>,
        __u_12: Ptr<u32>,
        __u_13: Ptr<u32>,
        __u_14: Ptr<Ptr<label::Label>>,
        __u_15: Ptr<u32>,
        __u_16: Ptr<u32>,
        __u_17: Ptr<Ptr<label::Label>>,
        __u_18: Ptr<u32>,
        __u_19: Ptr<u32>,
        __u_20: Ptr<Ptr<label::Label>>,
    ) {
        self.__base.construct(
            __forward_args { _empty: 0 },
            __u,
            __u_2,
            __u_3,
            __u_4,
            __u_5,
            __u_6,
            __u_7,
            __u_8,
            __u_9,
            __u_10,
            __u_11,
            __u_12,
            __u_13,
            __u_14,
            __u_15,
            __u_16,
            __u_17,
            __u_18,
            __u_19,
            __u_20,
        );
    }

    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) { self.__base.construct_copy(other.__base.p()); }
}

impl TupleI16I32U8 {
    #[inline]
    pub unsafe fn construct(
        &self,
        __u: i16,
        __u_2: i16,
        __u_3: Ptr<ZoneVector<u8>>,
        __u_4: Ptr<i32>,
        __u_5: Ptr<Ptr<label::Label>>,
        __u_6: Ptr<Ptr<label::Label>>,
    ) {
        self.__base.construct(__forward_args { _empty: 0 }, __u, __u_2, __u_3, __u_4, __u_5, __u_6);
    }

    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) { self.__base.construct_copy(other.__base.p()); }
}

impl TupleBlockTreeConstIterator {
    #[inline]
    pub unsafe fn new(
        __u: __tree_const_iterator<Ptr<Block>, Ptr<__tree_node<Ptr<Block>, Ptr<Block>>>>,
        __u_2: Ptr<Ptr<Block>>,
    ) -> Self {
        Self { __base: TupleImplBlock::with___forward_args(__forward_args { _empty: 0 }, __u, __u_2) }
    }
}

impl TupleDeoptimizeReason {
    #[inline]
    pub unsafe fn new(__u: DeoptimizeReason) -> Self {
        Self { __base: TupleImplUsize::with___forward_args(__forward_args { _empty: 0 }, __u) }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TupleFloat64 {
    #[inline]
    pub unsafe fn new(__u: Float64, __u_2: DeoptimizeReason) -> Self {
        Self { __base: __tuple_impl::with___forward_args(__forward_args { _empty: 0 }, __u, __u_2) }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TupleLabelByteArray {
    #[inline]
    pub unsafe fn new(__u: Ptr<label::Label>, __u_2: Handle_2<ByteArray>) -> Self {
        Self { __base: __tuple_impl::with___forward_args(__forward_args { _empty: 0 }, __u, __u_2) }
    }
}

impl TupleLabelU8 {
    #[inline]
    pub unsafe fn construct(&self, __u: Ptr<label::Label>, __u_2: Ptr<ZoneVector<u8>>) {
        self.__base.construct_with_forward_args_label(__forward_args { _empty: 0 }, __u, __u_2);
    }

    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) { self.__base.construct_copy_label(other.__base.p()); }
}

#[cfg(not(feature = "libv8.so"))]
impl TupleRegisterZoneLabelRef {
    #[inline]
    pub unsafe fn new(__u: register_x64::Register, __u_2: ZoneLabelRef) -> Self {
        Self { __base: __tuple_impl::with___forward_args(__forward_args { _empty: 0 }, __u, __u_2) }
    }
}

impl TupleTypedArrayAccessMode {
    #[inline]
    pub unsafe fn new(__u: TypedArrayAccessMode) -> Self {
        Self { __base: TupleImplUsize::with___forward_args(__forward_args { _empty: 0 }, __u) }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TupleXsumResult {
    #[inline]
    pub unsafe fn new_f64(__u: XsumResult, __u_2: f64) -> Self {
        Self { __base: __tuple_impl::with___forward_args(__forward_args { _empty: 0 }, __u, __u_2) }
    }

    #[inline]
    pub unsafe fn new_i32(__u: XsumResult, __u_2: i32) -> Self {
        Self {
            __base: __tuple_impl::<XsumResult, f64>::with_forward_args_xsum_result(
                __forward_args { _empty: 0 },
                __u,
                __u_2,
            ),
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TupleHeapObjectRef {
    #[inline]
    pub unsafe fn new(__u: HeapObjectRef, __u_2: DeoptimizeReason) -> Self {
        Self { __base: __tuple_impl::with___forward_args(__forward_args { _empty: 0 }, __u, __u_2) }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TupleInternalizedStringRef {
    #[inline]
    pub unsafe fn new(__u: InternalizedStringRef, __u_2: DeoptimizeReason) -> Self {
        Self { __base: __tuple_impl::with___forward_args(__forward_args { _empty: 0 }, __u, __u_2) }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl tuple_2<Ptr<node::Node>, Ptr<node::Node>> {
    #[inline]
    pub unsafe fn new_0_ptrrtcvoid(__u: Ptr<Ptr<rt::c_void>>, __u_2: Ptr<Ptr<rt::c_void>>) -> Self {
        Self {
            __base: __tuple_impl::<Ptr<node::Node>, Ptr<node::Node>>::with_forward_args_node(
                __forward_args { _empty: 0 },
                __u,
                __u_2,
            ),
        }
    }
}

impl TupleWord32ConstOrV {
    #[inline]
    pub unsafe fn new(__u: V<Word32>, __u_2: V<Word32>) -> Self {
        Self {
            __base: TupleImplWord32ConstOrVWord32::with_forward_args_word32(__forward_args { _empty: 0 }, __u, __u_2),
        }
    }
}

impl TupleConstOrV<ConstOrV<Word32, u32>> {
    #[inline]
    pub unsafe fn from_bool(__u: bool) -> Self {
        Self {
            __base: TupleImplUsize::<ConstOrV<Word32, u32>>::with___forward_args_bool(
                __forward_args { _empty: 0 },
                __u,
            ),
        }
    }

    #[inline]
    pub unsafe fn from_i32(__u: i32) -> Self {
        Self {
            __base: TupleImplUsize::<ConstOrV<Word32, u32>>::with___forward_args_i32(__forward_args { _empty: 0 }, __u),
        }
    }

    #[inline]
    pub unsafe fn from_elements_kind(__u: ElementsKind) -> Self {
        Self {
            __base: TupleImplUsize::<ConstOrV<Word32, u32>>::with_forward_args_elements_kind(
                __forward_args { _empty: 0 },
                __u,
            ),
        }
    }

    #[inline]
    pub unsafe fn from_op_index(__u: OpIndex) -> Self {
        Self { __base: TupleImplUsize::with___forward_args_4::<_, OpIndex>(__forward_args { _empty: 0 }, __u) }
    }
}

impl TupleWord64 {
    #[inline]
    pub unsafe fn from_i32(__u: i32) -> Self {
        Self { __base: TupleImplUsizeWord64::with___forward_args_i32(__forward_args { _empty: 0 }, __u) }
    }

    #[inline]
    pub unsafe fn from_word64(__u: Ptr<ScopedVar<Word64, AssemblerDataViewLoweringReducerVariableReducer>>) -> Self {
        Self { __base: TupleImplUsizeWord64::with_forward_args_word64(__forward_args { _empty: 0 }, __u) }
    }
}

impl TupleObjectWord32ConstOrV {
    #[inline]
    pub unsafe fn with_3_values_0_word32(__u: V<Object>, __u_2: V<Word32>, __u_3: i32) -> Self {
        Self {
            __base: TupleImplWord32ConstOrVObject::with_forward_args_word32(
                __forward_args { _empty: 0 },
                __u,
                __u_2,
                __u_3,
            ),
        }
    }
}

impl TupleObjectWord64ConstOrV {
    #[inline]
    pub unsafe fn with_3_values_0_word64_object(__u: V<Object>, __u_2: i32, __u_3: i32) -> Self {
        Self {
            __base: TupleImplWord64ConstOrV::with_forward_args_word64_object(
                __forward_args { _empty: 0 },
                __u,
                __u_2,
                __u_3,
            ),
        }
    }

    #[inline]
    pub unsafe fn with_3_values_0_word64_smi(__u: V<Smi>, __u_2: V<Word64>, __u_3: V<Word32>) -> Self {
        Self {
            __base: TupleImplWord64ConstOrV::with_forward_args_word64_smi(
                __forward_args { _empty: 0 },
                __u,
                __u_2,
                __u_3,
            ),
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TupleRegisterNodeType {
    #[inline]
    pub unsafe fn new(__u: Register, __u_2: NodeType) -> Self {
        Self { __base: __tuple_impl::with___forward_args(__forward_args { _empty: 0 }, __u, __u_2) }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TupleAssertConditionDeoptimizeReason {
    #[inline]
    pub unsafe fn new(__u: AssertCondition, __u_2: DeoptimizeReason) -> Self {
        Self { __base: __tuple_impl::with___forward_args(__forward_args { _empty: 0 }, __u, __u_2) }
    }
}

impl TupleBuiltinStringPrototypeCharCodeOrCodePointAtMode {
    #[inline]
    pub unsafe fn new(__u: BuiltinStringPrototypeCharCodeOrCodePointAtMode) -> Self {
        Self { __base: TupleImplUsize::with___forward_args(__forward_args { _empty: 0 }, __u) }
    }
}

impl TupleCheckType {
    #[inline]
    pub unsafe fn new(__u: CheckType) -> Self {
        Self { __base: TupleImplUsize::with___forward_args(__forward_args { _empty: 0 }, __u) }
    }
}

impl tuple<Ptr<DeoptFrame>, Register, i32> {
    #[inline]
    pub unsafe fn with_3_values_0_register(__u: Ptr<DeoptFrame>, __u_2: Register, __u_3: u32) -> Self {
        Self {
            __base: __tuple_impl_3::<Ptr<DeoptFrame>, Register, i32>::with_forward_args_register(
                __forward_args { _empty: 0 },
                __u,
                __u_2,
                __u_3,
            ),
        }
    }
}

impl TupleLoadType {
    #[inline]
    pub unsafe fn new(__u: LoadType) -> Self {
        Self { __base: TupleImplUsize::with___forward_args(__forward_args { _empty: 0 }, __u) }
    }
}

impl TupleMaglevAssemblerCheckMapsWithMigration {
    #[inline]
    pub unsafe fn with_5_values_0_maglev_assembler(
        __u: Ptr<MaglevAssembler>,
        __u_2: RegisterSnapshot,
        __u_3: ZoneLabelRef,
        __u_4: Ptr<MapCompare>,
        __u_5: Ptr<CheckMapsWithMigration>,
    ) -> Self {
        Self {
            __base: TupleImplRegisterSnapshotUsize::with_forward_args_maglev_assembler(
                __forward_args { _empty: 0 },
                __u,
                __u_2,
                __u_3,
                __u_4,
                __u_5,
            ),
        }
    }
}

impl TupleNumberConversionMode {
    #[inline]
    pub unsafe fn new(__u: NumberConversionMode) -> Self {
        Self { __base: TupleImplUsize::with___forward_args(__forward_args { _empty: 0 }, __u) }
    }
}

impl tuple<RegisterSnapshot, MapCompare, Ptr<CheckMapsWithMigrationAndDeopt>> {
    #[inline]
    pub unsafe fn with_3_values_0_map_compare(
        __u: RegisterSnapshot,
        __u_2: Ptr<MapCompare>,
        __u_3: Ptr<CheckMapsWithMigrationAndDeopt>,
    ) -> Self {
        Self { __base: __tuple_impl_3::with___forward_args_2(__forward_args { _empty: 0 }, __u, __u_2, __u_3) }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TupleZoneLabelRef {
    #[inline]
    pub unsafe fn new(__u: ZoneLabelRef, __u_2: Ptr<HandleNoHeapWritesInterrupt>) -> Self {
        Self {
            __base: __tuple_impl::<ZoneLabelRef, Ptr<Node>>::with_forward_args_zone_label_ref(
                __forward_args { _empty: 0 },
                __u,
                __u_2,
            ),
        }
    }
}

impl TupleObjectWord32V {
    /// [tuple.assign]
    #[inline]
    pub unsafe fn assign(&self, __tuple: Ptr<Self>) -> Ptr<Self> {
        __memberwise_copy_assign_object(self.p(), __tuple, rt::zeroed!(__integer_sequence_3));
        self.p()
    }
}

impl tuple_3<Ptr<ValueNode>> {
    #[inline]
    pub unsafe fn assign(&self, __tuple: Ptr<Self>) -> Ptr<Self> {
        __memberwise_copy_assign_value_node(self.p(), __tuple, rt::zeroed!(__integer_sequence_2));
        self.p()
    }

    #[inline]
    pub unsafe fn assign_move(&self, __tuple: Ptr<Self>) -> Ptr<Self> {
        crate::lib::tuple::__memberwise_forward_assign(
            self.p(),
            __tuple,
            rt::zeroed!(__type_list<Ptr<ValueNode>, i32>),
            rt::zeroed!(__integer_sequence_2),
        );
        self.p()
    }
}

impl TupleOperationStateLiveness {
    #[inline]
    pub unsafe fn assign_pair(
        &self,
        __pair: Ptr<pair<FixedOpIndexSidetable<OperationStateLiveness>, SparseOpIndexSideTable<BlockIndex>>>,
    ) -> Ptr<Self> {
        get_mut_0_2(self.p()).assign_value(__pair.first.p());
        get_mut_1_2(self.p()).assign_move(__pair.second.p());
        self.p()
    }
}

impl TupleWasmCode {
    #[inline]
    pub unsafe fn assign_pair(&self, __pair: Ptr<PairWasmCodeVector>) -> Ptr<Self> {
        get_mut_0_2(self.p()).assign_move(__pair.first.p());
        get_mut_1_2(self.p()).assign_move(__pair.second.p());
        self.p()
    }
}

impl tuple_2<Ptr<Effect>, Ptr<Control>> {
    #[inline]
    pub unsafe fn assign_pair(&self, __pair: Ptr<pair<Ptr<node::Node>, Ptr<node::Node>>>) -> Ptr<Self> {
        get_mut_0_2(self.p()).assign(__pair.first);
        get_mut_1_2(self.p()).assign(__pair.second);
        self.p()
    }
}

impl rt::Destroy for TupleNativeModule {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleNativeModule) { TupleNativeModule::destroy(&*this) }
}

impl rt::Destroy for TupleValueTypeVector {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleValueTypeVector) { TupleValueTypeVector::destroy(&*this) }
}

// get

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn get_mut_bool_0_deoptimize_parameters(__t: Ptr<TupleBoolDeoptimizeParameters>) -> Ptr<bool> {
    __t.__base.get_mut()
}

#[inline]
pub unsafe fn get_mut_bool_0_bool(__t: Ptr<TupleBool>) -> Ptr<bool> { __t.__base.get_mut() }

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn get_mut_struct_type_0(__t: Ptr<TupleStructType>) -> Ptr<Ptr<StructType>> { __t.__base.get_mut() }

#[inline]
pub unsafe fn get_mut_i32_0_i32(__t: Ptr<TupleI32I32U32>) -> Ptr<i32> { __tuple_leaf::<0, i32>::get_mut(&__t.__base) }

#[inline]
pub unsafe fn get_mut_i32_0_i32_2(__t: Ptr<TupleI32I32Label_2>) -> Ptr<i32> {
    __tuple_leaf::<0, i32>::get_mut(&__t.__base)
}

#[inline]
pub unsafe fn get_mut_i32_0_i32_3(__t: Ptr<TupleI32<i32, Handle_2<ByteArray>, Ptr<label::Label>>>) -> Ptr<i32> {
    __t.__base.get_mut()
}

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn get_mut_i32_0_i32_4(__t: Ptr<TupleI32I32>) -> Ptr<i32> { __t.__base.get_mut() }

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn get_mut_i32_0_label(__t: Ptr<TupleI32Label>) -> Ptr<i32> { __t.__base.get_mut() }

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn get_mut_i32_0_stack_check_flag(__t: Ptr<TupleI32StackCheckFlag>) -> Ptr<i32> { __t.__base.get_mut() }

#[inline]
pub unsafe fn get_mut_i32_0_i32_tuple(__t: Ptr<tuple_1_2>) -> Ptr<i32> { __t.__base.get_mut() }

#[inline]
pub unsafe fn get_mut_block_tree_const_iterator_0(
    __t: Ptr<TupleBlockTreeConstIterator>,
) -> Ptr<__tree_const_iterator<Ptr<Block>, Ptr<__tree_node<Ptr<Block>, Ptr<Block>>>>> {
    TupleLeafBlock::get_mut(&__t.__base)
}

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn get_mut_native_module_0(__t: Ptr<TupleNativeModule>) -> Ptr<shared_ptr<NativeModule>> {
    __t.__base.get_mut()
}

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn get_mut_u32_0(__t: Ptr<TupleU32<Ptr<label::Label>>>) -> Ptr<u32> { __t.__base.get_mut() }

#[inline]
pub unsafe fn get_mut_usize(__t: Ptr<tuple_1_3>) -> Ptr<usize> { __t.__base.get_mut() }

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn get_mut_u16_0_label(__t: Ptr<TupleU16Label>) -> Ptr<u16> { __t.__base.get_mut() }

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn get_mut_u16_0_register_representation(__t: Ptr<TupleU16RegisterRepresentation>) -> Ptr<u16> {
    __t.__base.get_mut()
}

#[inline]
pub unsafe fn get_mut_word32_0(__t: Ptr<TupleWord32V>) -> Ptr<SmallVector<V<Word32>, 2>> {
    TupleLeafWord32_0::get_mut(&__t.__base)
}

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn get_mut_shared_flag_0(__t: Ptr<TupleSharedFlag>) -> Ptr<SharedFlag> { __t.__base.get_mut() }

#[inline]
pub unsafe fn get_mut_lazy_deopt_on_throw(__t: Ptr<TupleLazyDeoptOnThrow>) -> Ptr<LazyDeoptOnThrow> {
    __t.__base.get_mut()
}

#[inline]
pub unsafe fn get_mut_abort_reason(__t: Ptr<TupleAbortReason>) -> Ptr<AbortReason> { __t.__base.get_mut() }

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn get_mut_allocation_type_0(__t: Ptr<TupleAllocationType>) -> Ptr<AllocationType> { __t.__base.get_mut() }

#[inline]
pub unsafe fn get_mut_convert_receiver_mode(__t: Ptr<TupleConvertReceiverMode>) -> Ptr<ConvertReceiverMode> {
    __t.__base.get_mut()
}

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn get_mut_create_arguments_type_0(__t: Ptr<TupleCreateArgumentsType>) -> Ptr<CreateArgumentsType> {
    __t.__base.get_mut()
}

#[inline]
pub unsafe fn get_mut_elements_kind(__t: Ptr<TupleElementsKind>) -> Ptr<ElementsKind> { __t.__base.get_mut() }

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn get_mut_label_0(__t: Ptr<TupleLabelByteArray>) -> Ptr<Ptr<label::Label>> { __t.__base.get_mut() }

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn get_mut_object_conversion_0(__t: Ptr<TupleObjectConversionLazyDeoptOnThrow>) -> Ptr<ObjectConversion> {
    __t.__base.get_mut()
}

#[inline]
pub unsafe fn get_mut_root_index(__t: Ptr<TupleRootIndex>) -> Ptr<RootIndex> { __t.__base.get_mut() }

#[inline]
pub unsafe fn get_mut_external_pointer_tag_range(
    __t: Ptr<TupleExternalPointerTagRange>,
) -> Ptr<CppHeapPointerTagRange> {
    __t.__base.get_mut()
}

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn get_mut_xsum_result_0(__t: Ptr<TupleXsumResult>) -> Ptr<XsumResult> { __t.__base.get_mut() }

#[inline]
pub unsafe fn get_mut_map_ref(__t: Ptr<TupleMapRef>) -> Ptr<ZoneCompactSet<MapRef>> { __t.__base.get_mut() }

#[inline]
pub unsafe fn get_mut_elements_transition(__t: Ptr<TupleElementsTransition>) -> Ptr<ElementsTransition> {
    __t.__base.get_mut()
}

#[inline]
pub unsafe fn get_mut_elements_transition_with_multiple_sources(
    __t: Ptr<TupleElementsTransitionWithMultipleSources>,
) -> Ptr<ElementsTransitionWithMultipleSources> {
    __t.__base.get_mut()
}

#[inline]
pub unsafe fn get_mut_feedback_source(__t: Ptr<TupleFeedbackSource>) -> Ptr<FeedbackSource> { __t.__base.get_mut() }

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn get_mut_grow_fast_elements_mode_0(__t: Ptr<TupleGrowFastElementsMode>) -> Ptr<GrowFastElementsMode> {
    __t.__base.get_mut()
}

#[inline]
pub unsafe fn get_mut_stack_check_kind(__t: Ptr<TupleStackCheckKind>) -> Ptr<StackCheckKind> { __t.__base.get_mut() }

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn get_mut_arguments_length_op_kind_0(__t: Ptr<TupleArgumentsLengthOpKind>) -> Ptr<ArgumentsLengthOpKind> {
    __t.__base.get_mut()
}

#[inline]
pub unsafe fn get_mut_bigint_binop_op_kind(__t: Ptr<TupleBigIntBinopOpKind>) -> Ptr<BigIntBinopOpKind> {
    __t.__base.get_mut()
}

#[inline]
pub unsafe fn get_mut_bigint_comparison_op_kind(__t: Ptr<TupleBigIntComparisonOpKind>) -> Ptr<BigIntComparisonOpKind> {
    __t.__base.get_mut()
}

#[inline]
pub unsafe fn get_mut_bigint_unary_op_kind(__t: Ptr<TupleBigIntUnaryOpKind>) -> Ptr<BigIntUnaryOpKind> {
    __t.__base.get_mut()
}

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn get_mut_block_0(__t: Ptr<TupleBlock>) -> Ptr<Ptr<Block>> { __t.__base.get_mut() }

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn get_mut_comparison_op_kind_0(__t: Ptr<TupleComparisonOpKind>) -> Ptr<ComparisonOpKind> {
    __t.__base.get_mut()
}

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn get_mut_constant_op_kind_0(__t: Ptr<TupleConstantOpKind>) -> Ptr<ConstantOpKind> { __t.__base.get_mut() }

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn get_mut_untagged_kind_0(__t: Ptr<TupleUntaggedKind>) -> Ptr<ConvertJSPrimitiveToUntaggedOpUntaggedKind> {
    __t.__base.get_mut()
}

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn get_mut_js_primitive_kind_0(
    __t: Ptr<TupleJSPrimitiveKind>,
) -> Ptr<ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind> {
    __t.__base.get_mut()
}

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn get_mut_convert_op_kind_0(__t: Ptr<TupleConvertOpKind>) -> Ptr<ConvertOpKind> { __t.__base.get_mut() }

#[inline]
pub unsafe fn get_mut_double_array_min_max_op_kind(
    __t: Ptr<TupleDoubleArrayMinMaxOpKind>,
) -> Ptr<DoubleArrayMinMaxOpKind> {
    __t.__base.get_mut()
}

#[inline]
pub unsafe fn get_mut_find_ordered_hash_entry_op_kind(
    __t: Ptr<TupleFindOrderedHashEntryOpKind>,
) -> Ptr<FindOrderedHashEntryOpKind> {
    __t.__base.get_mut()
}

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn get_mut_float_binop_op_kind_0(__t: Ptr<TupleFloatBinopOpKind>) -> Ptr<FloatBinopOpKind> {
    __t.__base.get_mut()
}

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn get_mut_float_unary_op_kind_0(__t: Ptr<TupleFloatUnaryOpKind>) -> Ptr<FloatUnaryOpKind> {
    __t.__base.get_mut()
}

#[inline]
pub unsafe fn get_mut_frame_constant_op_kind(__t: Ptr<TupleFrameConstantOpKind>) -> Ptr<FrameConstantOpKind> {
    __t.__base.get_mut()
}

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn get_mut_generic_binop_op_kind_0(__t: Ptr<TupleGenericBinopOpKind>) -> Ptr<GenericBinopOpKind> {
    __t.__base.get_mut()
}

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn get_mut_generic_unop_op_kind_0(__t: Ptr<TupleGenericUnopOpKind>) -> Ptr<GenericUnopOpKind> {
    __t.__base.get_mut()
}

#[inline]
pub unsafe fn get_mut_js_stack_check_op_kind(__t: Ptr<TupleJSStackCheckOpKind>) -> Ptr<JSStackCheckOpKind> {
    __t.__base.get_mut()
}

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn get_mut_load_op_kind_0(__t: Ptr<TupleLoadOpKind>) -> Ptr<LoadOpKind> { __t.__base.get_mut() }

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn get_mut_new_array_op_kind_0(__t: Ptr<TupleNewArrayOpKind>) -> Ptr<NewArrayOpKind> { __t.__base.get_mut() }

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn get_mut_numeric_kind_0(__t: Ptr<TupleNumericKind>) -> Ptr<NumericKind> { __t.__base.get_mut() }

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn get_mut_object_is_op_kind_0(__t: Ptr<TupleObjectIsOpKind>) -> Ptr<ObjectIsOpKind> { __t.__base.get_mut() }

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn get_mut_overflow_checked_binop_op_kind_0(
    __t: Ptr<TupleOverflowCheckedBinopOpKind>,
) -> Ptr<OverflowCheckedBinopOpKind> {
    __t.__base.get_mut()
}

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn get_mut_overflow_checked_unary_op_kind_0(
    __t: Ptr<TupleOverflowCheckedUnaryOpKind>,
) -> Ptr<OverflowCheckedUnaryOpKind> {
    __t.__base.get_mut()
}

#[inline]
pub unsafe fn get_mut_register_representation(__t: Ptr<TupleRegisterRepresentation>) -> Ptr<RegisterRepresentation> {
    __t.__base.get_mut()
}

#[inline]
pub unsafe fn get_mut_same_value_op_mode(__t: Ptr<TupleSameValueOpMode>) -> Ptr<SameValueOpMode> {
    __t.__base.get_mut()
}

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn get_mut_shift_op_kind_0(__t: Ptr<TupleShiftOpKind>) -> Ptr<ShiftOpKind> { __t.__base.get_mut() }

#[inline]
pub unsafe fn get_mut_simd128_binop_op_kind(__t: Ptr<TupleSimd128BinopOpKind>) -> Ptr<Simd128BinopOpKind> {
    __t.__base.get_mut()
}

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn get_mut_simd128_extract_lane_op_kind_0(
    __t: Ptr<TupleSimd128ExtractLaneOpKind>,
) -> Ptr<Simd128ExtractLaneOpKind> {
    __t.__base.get_mut()
}

#[inline]
pub unsafe fn get_mut_simd128_reduce_op_kind(__t: Ptr<TupleSimd128ReduceOpKind>) -> Ptr<Simd128ReduceOpKind> {
    __t.__base.get_mut()
}

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn get_mut_simd128_replace_lane_op_kind_0(
    __t: Ptr<TupleSimd128ReplaceLaneOpKind>,
) -> Ptr<Simd128ReplaceLaneOpKind> {
    __t.__base.get_mut()
}

#[inline]
pub unsafe fn get_mut_simd128_shift_op_kind(__t: Ptr<TupleSimd128ShiftOpKind>) -> Ptr<Simd128ShiftOpKind> {
    __t.__base.get_mut()
}

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn get_mut_simd128_shuffle_op_kind_0(__t: Ptr<TupleSimd128ShuffleOpKind>) -> Ptr<Simd128ShuffleOpKind> {
    __t.__base.get_mut()
}

#[inline]
pub unsafe fn get_mut_simd128_splat_op_kind(__t: Ptr<TupleSimd128SplatOpKind>) -> Ptr<Simd128SplatOpKind> {
    __t.__base.get_mut()
}

#[inline]
pub unsafe fn get_mut_simd128_ternary_op_kind(__t: Ptr<TupleSimd128TernaryOpKind>) -> Ptr<Simd128TernaryOpKind> {
    __t.__base.get_mut()
}

#[inline]
pub unsafe fn get_mut_simd128_test_op_kind(__t: Ptr<TupleSimd128TestOpKind>) -> Ptr<Simd128TestOpKind> {
    __t.__base.get_mut()
}

#[inline]
pub unsafe fn get_mut_simd128_unary_op_kind(__t: Ptr<TupleSimd128UnaryOpKind>) -> Ptr<Simd128UnaryOpKind> {
    __t.__base.get_mut()
}

#[inline]
pub unsafe fn get_mut_simd256_binop_op_kind(__t: Ptr<TupleSimd256BinopOpKind>) -> Ptr<Simd256BinopOpKind> {
    __t.__base.get_mut()
}

#[inline]
pub unsafe fn get_mut_simd256_shift_op_kind(__t: Ptr<TupleSimd256ShiftOpKind>) -> Ptr<Simd256ShiftOpKind> {
    __t.__base.get_mut()
}

#[inline]
pub unsafe fn get_mut_simd256_splat_op_kind(__t: Ptr<TupleSimd256SplatOpKind>) -> Ptr<Simd256SplatOpKind> {
    __t.__base.get_mut()
}

#[inline]
pub unsafe fn get_mut_simd256_ternary_op_kind(__t: Ptr<TupleSimd256TernaryOpKind>) -> Ptr<Simd256TernaryOpKind> {
    __t.__base.get_mut()
}

#[inline]
pub unsafe fn get_mut_simd256_unary_op_kind(__t: Ptr<TupleSimd256UnaryOpKind>) -> Ptr<Simd256UnaryOpKind> {
    __t.__base.get_mut()
}

#[inline]
pub unsafe fn get_mut_simd256_unpack_op_kind(__t: Ptr<TupleSimd256UnpackOpKind>) -> Ptr<Simd256UnpackOpKind> {
    __t.__base.get_mut()
}

#[inline]
pub unsafe fn get_mut_string_at_op_kind(__t: Ptr<TupleStringAtOpKind>) -> Ptr<StringAtOpKind> { __t.__base.get_mut() }

#[inline]
pub unsafe fn get_mut_string_comparison_op_kind(__t: Ptr<TupleStringComparisonOpKind>) -> Ptr<StringComparisonOpKind> {
    __t.__base.get_mut()
}

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn get_mut_string_to_case_intl_op_kind_0(
    __t: Ptr<TupleStringToCaseIntlOpKind>,
) -> Ptr<StringToCaseIntlOpKind> {
    __t.__base.get_mut()
}

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn get_mut_untagged_kind_0_2(
    __t: Ptr<TupleUntaggedKind_2>,
) -> Ptr<TruncateJSPrimitiveToUntaggedOpUntaggedKind> {
    __t.__base.get_mut()
}

#[inline]
pub unsafe fn get_mut_word32_pair_binop_op_kind(__t: Ptr<TupleWord32PairBinopOpKind>) -> Ptr<Word32PairBinopOpKind> {
    __t.__base.get_mut()
}

#[inline]
pub unsafe fn get_mut_word64_add_sub128_binop_op_kind(
    __t: Ptr<TupleWord64AddSub128BinopOpKind>,
) -> Ptr<Word64AddSub128BinopOpKind> {
    __t.__base.get_mut()
}

#[inline]
pub unsafe fn get_mut_word64_mul_wide_op_kind(__t: Ptr<TupleWord64MulWideOpKind>) -> Ptr<Word64MulWideOpKind> {
    __t.__base.get_mut()
}

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn get_mut_word_binop_op_kind_0(__t: Ptr<TupleWordBinopOpKind>) -> Ptr<WordBinopOpKind> {
    __t.__base.get_mut()
}

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn get_mut_word_unary_op_kind_0(__t: Ptr<TupleWordUnaryOpKind>) -> Ptr<WordUnaryOpKind> {
    __t.__base.get_mut()
}

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn get_mut_value_node_0(__t: Ptr<tuple_3<Ptr<ValueNode>>>) -> Ptr<Ptr<ValueNode>> { __t.__base.get_mut() }

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn get_mut_standard_character_set_0(__t: Ptr<TupleStandardCharacterSetLabel>) -> Ptr<StandardCharacterSet> {
    __t.__base.get_mut()
}

#[inline]
pub unsafe fn get_mut_module_type_index(__t: Ptr<TupleModuleTypeIndex>) -> Ptr<ModuleTypeIndex> { __t.__base.get_mut() }

#[inline]
pub unsafe fn get_mut_value_type(__t: Ptr<TupleValueType>) -> Ptr<ValueType> { __t.__base.get_mut() }

#[inline]
pub unsafe fn get_mut_i32_10(__t: Ptr<TupleI32I32U32>) -> Ptr<Ptr<label::Label>> {
    __t.__base.base___tuple_leaf__________.get_mut()
}

#[inline]
pub unsafe fn get_mut_i32_11(__t: Ptr<TupleI32I32U32>) -> Ptr<Ptr<label::Label>> {
    __t.__base.base___tuple_leaf___________.get_mut()
}

#[inline]
pub unsafe fn get_mut_bool_1(__t: Ptr<TupleBoolDeoptimizeParameters>) -> Ptr<Ptr<DeoptimizeParameters>> {
    __t.__base.base___tuple_leaf_.get_mut()
}

#[inline]
pub unsafe fn get_mut_struct_type_1(__t: Ptr<TupleStructType>) -> Ptr<ModuleTypeIndex> {
    __t.__base.base___tuple_leaf_.get_mut()
}

#[inline]
pub unsafe fn get_mut_i32_1_u32(__t: Ptr<TupleI32I32U32>) -> Ptr<i32> { __t.__base.base___tuple_leaf_.get_mut() }

#[inline]
pub unsafe fn get_mut_i32_1_label(__t: Ptr<TupleI32I32Label_2>) -> Ptr<i32> { __t.__base.base___tuple_leaf_.get_mut() }

#[inline]
pub unsafe fn get_mut_i32_1_i32(__t: Ptr<TupleI32<i32, Handle_2<ByteArray>, Ptr<label::Label>>>) -> Ptr<i32> {
    rt::base_after!(__t.__base.p(), __tuple_leaf<0, i32>, __tuple_leaf<1, i32>).get_mut()
}

#[inline]
pub unsafe fn get_mut_i32_1(__t: Ptr<TupleI32I32>) -> Ptr<i32> { __t.__base.base___tuple_leaf_.get_mut() }

#[inline]
pub unsafe fn get_mut_i32_1_2(__t: Ptr<TupleI32Label>) -> Ptr<Ptr<label::Label>> {
    __t.__base.base___tuple_leaf_.get_mut()
}

#[inline]
pub unsafe fn get_mut_i32_1_3(__t: Ptr<TupleI32StackCheckFlag>) -> Ptr<StackCheckFlag> {
    __t.__base.base___tuple_leaf_.get_mut()
}

#[inline]
pub unsafe fn get_mut_block_tree_const_iterator_1(__t: Ptr<TupleBlockTreeConstIterator>) -> Ptr<Ptr<Ptr<Block>>> {
    __t.__base.base___tuple_leaf_.get_mut()
}

#[inline]
pub unsafe fn get_mut_native_module_1(__t: Ptr<TupleNativeModule>) -> Ptr<bool> {
    __t.__base.base___tuple_leaf_.get_mut()
}

#[inline]
pub unsafe fn get_mut_u32_1(__t: Ptr<TupleU32<Ptr<label::Label>>>) -> Ptr<Ptr<label::Label>> {
    __t.__base.base___tuple_leaf_.get_mut()
}

#[inline]
pub unsafe fn get_mut_u16_1_label(__t: Ptr<TupleU16Label>) -> Ptr<Ptr<label::Label>> {
    __t.__base.base___tuple_leaf_.get_mut()
}

#[inline]
pub unsafe fn get_mut_u16_1_register_representation(
    __t: Ptr<TupleU16RegisterRepresentation>,
) -> Ptr<RegisterRepresentation> {
    __t.__base.base___tuple_leaf_.get_mut()
}

#[inline]
pub unsafe fn get_mut_word32_1(__t: Ptr<TupleWord32V>) -> Ptr<SmallVector<V<Word32>, 2>> {
    __t.__base.base___tuple_leaf_.get_mut()
}

#[inline]
pub unsafe fn get_mut_shared_flag_1(__t: Ptr<TupleSharedFlag>) -> Ptr<bool> { __t.__base.base___tuple_leaf_.get_mut() }

#[inline]
pub unsafe fn get_mut_allocation_type_1(__t: Ptr<TupleAllocationType>) -> Ptr<AllocationAlignment> {
    __t.__base.base___tuple_leaf_.get_mut()
}

#[inline]
pub unsafe fn get_mut_create_arguments_type_1(__t: Ptr<TupleCreateArgumentsType>) -> Ptr<i32> {
    __t.__base.base___tuple_leaf_.get_mut()
}

#[inline]
pub unsafe fn get_mut_label_1(__t: Ptr<TupleLabelByteArray>) -> Ptr<Handle_2<ByteArray>> {
    __t.__base.base___tuple_leaf_.get_mut()
}

#[inline]
pub unsafe fn get_mut_object_conversion_1(__t: Ptr<TupleObjectConversionLazyDeoptOnThrow>) -> Ptr<LazyDeoptOnThrow> {
    __t.__base.base___tuple_leaf_.get_mut()
}

#[inline]
pub unsafe fn get_mut_xsum_result_1(__t: Ptr<TupleXsumResult>) -> Ptr<f64> { __t.__base.base___tuple_leaf_.get_mut() }

#[inline]
pub unsafe fn get_mut_grow_fast_elements_mode_1(__t: Ptr<TupleGrowFastElementsMode>) -> Ptr<FeedbackSource> {
    __t.__base.base___tuple_leaf_.get_mut()
}

#[inline]
pub unsafe fn get_mut_arguments_length_op_kind_1(__t: Ptr<TupleArgumentsLengthOpKind>) -> Ptr<i32> {
    __t.__base.base___tuple_leaf_.get_mut()
}

#[inline]
pub unsafe fn get_mut_block_1(__t: Ptr<TupleBlock>) -> Ptr<bool> { __t.__base.base___tuple_leaf_.get_mut() }

#[inline]
pub unsafe fn get_mut_comparison_op_kind_1(__t: Ptr<TupleComparisonOpKind>) -> Ptr<RegisterRepresentation> {
    __t.__base.base___tuple_leaf_.get_mut()
}

#[inline]
pub unsafe fn get_mut_constant_op_kind_1(__t: Ptr<TupleConstantOpKind>) -> Ptr<ConstantOpStorage> {
    __t.__base.base___tuple_leaf_.get_mut()
}

#[inline]
pub unsafe fn get_mut_untagged_kind_1(
    __t: Ptr<TupleUntaggedKind>,
) -> Ptr<ConvertJSPrimitiveToUntaggedOpInputAssumptions> {
    __t.__base.base___tuple_leaf_.get_mut()
}

#[inline]
pub unsafe fn get_mut_js_primitive_kind_1(__t: Ptr<TupleJSPrimitiveKind>) -> Ptr<FeedbackSource> {
    __t.__base.base___tuple_leaf_.get_mut()
}

#[inline]
pub unsafe fn get_mut_convert_op_kind_1(__t: Ptr<TupleConvertOpKind>) -> Ptr<ConvertOpKind> {
    __t.__base.base___tuple_leaf_.get_mut()
}

#[inline]
pub unsafe fn get_mut_float_binop_op_kind_1(__t: Ptr<TupleFloatBinopOpKind>) -> Ptr<FloatRepresentation> {
    __t.__base.base___tuple_leaf_.get_mut()
}

#[inline]
pub unsafe fn get_mut_float_unary_op_kind_1(__t: Ptr<TupleFloatUnaryOpKind>) -> Ptr<FloatRepresentation> {
    __t.__base.base___tuple_leaf_.get_mut()
}

#[inline]
pub unsafe fn get_mut_generic_binop_op_kind_1(__t: Ptr<TupleGenericBinopOpKind>) -> Ptr<LazyDeoptOnThrow> {
    __t.__base.base___tuple_leaf_.get_mut()
}

#[inline]
pub unsafe fn get_mut_generic_unop_op_kind_1(__t: Ptr<TupleGenericUnopOpKind>) -> Ptr<LazyDeoptOnThrow> {
    __t.__base.base___tuple_leaf_.get_mut()
}

#[inline]
pub unsafe fn get_mut_load_op_kind_1(__t: Ptr<TupleLoadOpKind>) -> Ptr<Simd128LoadPairDeinterleaveOpKind> {
    __t.__base.base___tuple_leaf_.get_mut()
}

#[inline]
pub unsafe fn get_mut_new_array_op_kind_1(__t: Ptr<TupleNewArrayOpKind>) -> Ptr<AllocationType> {
    __t.__base.base___tuple_leaf_.get_mut()
}

#[inline]
pub unsafe fn get_mut_numeric_kind_1(__t: Ptr<TupleNumericKind>) -> Ptr<FloatRepresentation> {
    __t.__base.base___tuple_leaf_.get_mut()
}

#[inline]
pub unsafe fn get_mut_object_is_op_kind_1(__t: Ptr<TupleObjectIsOpKind>) -> Ptr<ObjectIsOpInputAssumptions> {
    __t.__base.base___tuple_leaf_.get_mut()
}

#[inline]
pub unsafe fn get_mut_overflow_checked_binop_op_kind_1(
    __t: Ptr<TupleOverflowCheckedBinopOpKind>,
) -> Ptr<WordRepresentation> {
    __t.__base.base___tuple_leaf_.get_mut()
}

#[inline]
pub unsafe fn get_mut_overflow_checked_unary_op_kind_1(
    __t: Ptr<TupleOverflowCheckedUnaryOpKind>,
) -> Ptr<WordRepresentation> {
    __t.__base.base___tuple_leaf_.get_mut()
}

#[inline]
pub unsafe fn get_mut_shift_op_kind_1(__t: Ptr<TupleShiftOpKind>) -> Ptr<WordRepresentation> {
    __t.__base.base___tuple_leaf_.get_mut()
}

#[inline]
pub unsafe fn get_mut_simd128_extract_lane_op_kind_1(__t: Ptr<TupleSimd128ExtractLaneOpKind>) -> Ptr<u8> {
    __t.__base.base___tuple_leaf_.get_mut()
}

#[inline]
pub unsafe fn get_mut_simd128_replace_lane_op_kind_1(__t: Ptr<TupleSimd128ReplaceLaneOpKind>) -> Ptr<u8> {
    __t.__base.base___tuple_leaf_.get_mut()
}

#[inline]
pub unsafe fn get_mut_simd128_shuffle_op_kind_1(__t: Ptr<TupleSimd128ShuffleOpKind>) -> Ptr<array<u8, 16>> {
    __t.__base.base___tuple_leaf_.get_mut()
}

#[inline]
pub unsafe fn get_mut_string_to_case_intl_op_kind_1(__t: Ptr<TupleStringToCaseIntlOpKind>) -> Ptr<LazyDeoptOnThrow> {
    __t.__base.base___tuple_leaf_.get_mut()
}

#[inline]
pub unsafe fn get_mut_untagged_kind_1_2(
    __t: Ptr<TupleUntaggedKind_2>,
) -> Ptr<TruncateJSPrimitiveToUntaggedOpInputAssumptions> {
    __t.__base.base___tuple_leaf_.get_mut()
}

#[inline]
pub unsafe fn get_mut_word_binop_op_kind_1(__t: Ptr<TupleWordBinopOpKind>) -> Ptr<WordRepresentation> {
    __t.__base.base___tuple_leaf_.get_mut()
}

#[inline]
pub unsafe fn get_mut_word_unary_op_kind_1(__t: Ptr<TupleWordUnaryOpKind>) -> Ptr<WordRepresentation> {
    __t.__base.base___tuple_leaf_.get_mut()
}

#[inline]
pub unsafe fn get_mut_value_node_1(__t: Ptr<tuple_3<Ptr<ValueNode>>>) -> Ptr<i32> {
    __t.__base.base___tuple_leaf_.get_mut()
}

#[inline]
pub unsafe fn get_mut_standard_character_set_1(__t: Ptr<TupleStandardCharacterSetLabel>) -> Ptr<Ptr<label::Label>> {
    __t.__base.base___tuple_leaf_.get_mut()
}

#[inline]
pub unsafe fn get_mut_i32_2_u32(__t: Ptr<TupleI32I32U32>) -> Ptr<u32> { __t.__base.base___tuple_leaf__.get_mut() }

#[inline]
pub unsafe fn get_mut_i32_2_label(__t: Ptr<TupleI32I32Label_2>) -> Ptr<u32> { __t.__base.base___tuple_leaf__.get_mut() }

#[inline]
pub unsafe fn get_mut_i32_3_u32(__t: Ptr<TupleI32I32U32>) -> Ptr<u32> { __t.__base.base___tuple_leaf___.get_mut() }

#[inline]
pub unsafe fn get_mut_i32_3_label(__t: Ptr<TupleI32I32Label_2>) -> Ptr<u32> {
    __t.__base.base___tuple_leaf___.get_mut()
}

#[inline]
pub unsafe fn get_mut_i32_4_u32(__t: Ptr<TupleI32I32U32>) -> Ptr<i32> { __t.__base.base___tuple_leaf____.get_mut() }

#[inline]
pub unsafe fn get_mut_i32_4_label(__t: Ptr<TupleI32I32Label_2>) -> Ptr<i32> {
    __t.__base.base___tuple_leaf____.get_mut()
}

#[inline]
pub unsafe fn get_mut_i32_5_u32(__t: Ptr<TupleI32I32U32>) -> Ptr<u32> { __t.__base.base___tuple_leaf_____.get_mut() }

#[inline]
pub unsafe fn get_mut_i32_5_label(__t: Ptr<TupleI32I32Label_2>) -> Ptr<Ptr<label::Label>> {
    __t.__base.base___tuple_leaf_____.get_mut()
}

#[inline]
pub unsafe fn get_mut_i32_6_u32(__t: Ptr<TupleI32I32U32>) -> Ptr<u32> { __t.__base.base___tuple_leaf______.get_mut() }

#[inline]
pub unsafe fn get_mut_i32_6_label(__t: Ptr<TupleI32I32Label_2>) -> Ptr<Ptr<label::Label>> {
    __t.__base.base___tuple_leaf______.get_mut()
}

#[inline]
pub unsafe fn get_mut_i32_7(__t: Ptr<TupleI32I32U32>) -> Ptr<u32> { __t.__base.base___tuple_leaf_______.get_mut() }

#[inline]
pub unsafe fn get_mut_i32_8(__t: Ptr<TupleI32I32U32>) -> Ptr<u32> { __t.__base.base___tuple_leaf________.get_mut() }

#[inline]
pub unsafe fn get_mut_i32_9(__t: Ptr<TupleI32I32U32>) -> Ptr<Ptr<label::Label>> {
    __t.__base.base___tuple_leaf_________.get_mut()
}

#[inline]
pub unsafe fn get_copy_operation(__t: Ptr<TupleOperation>) -> Ptr<Operation> { __t.__base.get() }

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn get_copy_bool_trap_id_0(__t: Ptr<TupleBoolTrapId>) -> Ptr<bool> { __t.__base.get() }

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn get_copy_bool_frame_state_data_0(__t: Ptr<TupleBoolFrameStateData>) -> Ptr<bool> { __t.__base.get() }

#[inline]
pub unsafe fn get_copy_bool_bool(__t: Ptr<TupleBool>) -> Ptr<bool> { __t.__base.get() }

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn get_copy_ts_call_descriptor_0(__t: Ptr<TupleTSCallDescriptor>) -> Ptr<Ptr<TSCallDescriptor>> {
    __t.__base.get()
}

#[inline]
pub unsafe fn get_copy_struct_type_0_i32(__t: Ptr<TupleStructTypeCheckForNull>) -> Ptr<Ptr<StructType>> {
    __tuple_leaf::<0, Ptr<StructType>>::get(&__t.__base)
}

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn get_copy_struct_type_0_struct_type(__t: Ptr<TupleStructType>) -> Ptr<Ptr<StructType>> { __t.__base.get() }

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn get_copy_i32_0_deoptimize_reason(__t: Ptr<TupleI32DeoptimizeReason>) -> Ptr<i32> { __t.__base.get() }

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn get_copy_i32_0_maybe_assigned_flag(__t: Ptr<TupleI32MaybeAssignedFlag>) -> Ptr<i32> { __t.__base.get() }

#[inline]
pub unsafe fn get_copy_block_tree_const_iterator_0(
    __t: Ptr<TupleBlockTreeConstIterator>,
) -> Ptr<__tree_const_iterator<Ptr<Block>, Ptr<__tree_node<Ptr<Block>, Ptr<Block>>>>> {
    TupleLeafBlock::get(&__t.__base)
}

#[inline]
pub unsafe fn get_copy_bytecode_operand_names_operand(
    __t: Ptr<TupleBytecodeOperandNamesOperandBytecodeOperandNamesOperandOnNotEqual>,
) -> Ptr<integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>> {
    __t.__base.get()
}

#[inline]
pub unsafe fn get_copy_bytecode_operand_names_operand_bytecode_operand_names_operand(
    __t: Ptr<TupleBytecodeOperandNamesOperandBytecodeOperandNamesOperandIntegralConstantIntegralConstant>,
) -> Ptr<integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>> {
    __t.__base.get()
}

#[inline]
pub unsafe fn get_copy_bytecode_operand_names_operand_bytecode_operand_names_operand_tuple(
    __t: Ptr<TupleBytecodeOperandNamesOperandBytecodeOperandNamesOperandIntegralConstant>,
) -> Ptr<integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>> {
    __t.__base.get()
}

#[inline]
pub unsafe fn get_copy_i32_iota_view(
    __t: Ptr<TupleI32IotaView<transform_view<CallWithSpreadArgsNoSpreadClosure>>>,
) -> Ptr<transform_view<CallWithSpreadArgsNoSpreadClosure>> {
    __t.__base.get()
}

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn get_copy_u16_0(__t: Ptr<TupleU16RegisterRepresentation>) -> Ptr<u16> { __t.__base.get() }

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn get_copy_shared_flag_0(__t: Ptr<TupleSharedFlag>) -> Ptr<SharedFlag> { __t.__base.get() }

#[inline]
pub unsafe fn get_copy_lazy_deopt_on_throw(__t: Ptr<TupleLazyDeoptOnThrow>) -> Ptr<LazyDeoptOnThrow> {
    __t.__base.get()
}

#[inline]
pub unsafe fn get_copy_abort_reason(__t: Ptr<TupleAbortReason>) -> Ptr<AbortReason> { __t.__base.get() }

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn get_copy_allocation_type_0(__t: Ptr<TupleAllocationType>) -> Ptr<AllocationType> { __t.__base.get() }

#[inline]
pub unsafe fn get_copy_convert_receiver_mode(__t: Ptr<TupleConvertReceiverMode>) -> Ptr<ConvertReceiverMode> {
    __t.__base.get()
}

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn get_copy_create_arguments_type_0(__t: Ptr<TupleCreateArgumentsType>) -> Ptr<CreateArgumentsType> {
    __t.__base.get()
}

#[inline]
pub unsafe fn get_copy_deoptimize_reason(__t: Ptr<TupleDeoptimizeReason>) -> Ptr<DeoptimizeReason> { __t.__base.get() }

#[inline]
pub unsafe fn get_copy_elements_kind(__t: Ptr<TupleElementsKind>) -> Ptr<ElementsKind> { __t.__base.get() }

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn get_copy_float64_0(__t: Ptr<TupleFloat64>) -> Ptr<Float64> { __t.__base.get() }

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn get_copy_scope_info_0(__t: Ptr<TupleScopeInfo>) -> Ptr<Handle_2<ScopeInfo>> { __t.__base.get() }

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn get_copy_shared_function_info_0(
    __t: Ptr<TupleSharedFunctionInfoFeedbackCell>,
) -> Ptr<Handle_2<SharedFunctionInfo>> {
    __t.__base.get()
}

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn get_copy_object_conversion_0_lazy_deopt_on_throw(
    __t: Ptr<TupleObjectConversionLazyDeoptOnThrow>,
) -> Ptr<ObjectConversion> {
    __t.__base.get()
}

#[inline]
pub unsafe fn get_copy_object_conversion_0_object_conversion(__t: Ptr<TupleObjectConversion>) -> Ptr<ObjectConversion> {
    __t.__base.get()
}

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn get_copy_register_register_0(__t: Ptr<TupleRegisterRegister>) -> Ptr<register_x64::Register> {
    __t.__base.get()
}

#[inline]
pub unsafe fn get_copy_register_register_tuple(__t: Ptr<TupleRegister>) -> Ptr<register_x64::Register> {
    __t.__base.get()
}

#[inline]
pub unsafe fn get_copy_root_index(__t: Ptr<TupleRootIndex>) -> Ptr<RootIndex> { __t.__base.get() }

#[inline]
pub unsafe fn get_copy_external_pointer_tag_range(
    __t: Ptr<TupleExternalPointerTagRange>,
) -> Ptr<CppHeapPointerTagRange> {
    __t.__base.get()
}

#[inline]
pub unsafe fn get_copy_typed_array_access_mode(__t: Ptr<TupleTypedArrayAccessMode>) -> Ptr<TypedArrayAccessMode> {
    __t.__base.get()
}

#[inline]
pub unsafe fn get_copy_xmm_register(__t: Ptr<TupleXMMRegister>) -> Ptr<XMMRegister> { __t.__base.get() }

#[inline]
pub unsafe fn get_copy_map_ref(__t: Ptr<TupleMapRef>) -> Ptr<ZoneCompactSet<MapRef>> { __t.__base.get() }

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn get_copy_check_for_null_0(__t: Ptr<TupleCheckForNull>) -> Ptr<CheckForNull> { __t.__base.get() }

#[inline]
pub unsafe fn get_copy_elements_transition(__t: Ptr<TupleElementsTransition>) -> Ptr<ElementsTransition> {
    __t.__base.get()
}

#[inline]
pub unsafe fn get_copy_elements_transition_with_multiple_sources(
    __t: Ptr<TupleElementsTransitionWithMultipleSources>,
) -> Ptr<ElementsTransitionWithMultipleSources> {
    __t.__base.get()
}

#[inline]
pub unsafe fn get_copy_feedback_source(__t: Ptr<TupleFeedbackSource>) -> Ptr<FeedbackSource> { __t.__base.get() }

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn get_copy_grow_fast_elements_mode_0(__t: Ptr<TupleGrowFastElementsMode>) -> Ptr<GrowFastElementsMode> {
    __t.__base.get()
}

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn get_copy_heap_object_ref_0(__t: Ptr<TupleHeapObjectRef>) -> Ptr<HeapObjectRef> { __t.__base.get() }

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn get_copy_internalized_string_ref_0(__t: Ptr<TupleInternalizedStringRef>) -> Ptr<InternalizedStringRef> {
    __t.__base.get()
}

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn get_copy_js_typed_array_ref_0(__t: Ptr<TupleJSTypedArrayRef>) -> Ptr<JSTypedArrayRef> { __t.__base.get() }

#[inline]
pub unsafe fn get_copy_name_ref_move(
    __t: Ptr<tuple_4<Ptr<NameRef>, Ptr<WeakHomomorphicFixedArrayRef>, Ptr<i32>, Ptr<CheckType>>>,
) -> Ptr<NameRef> {
    __t.__base.get_2()
}

#[inline]
pub unsafe fn get_copy_name_ref(__t: Ptr<TupleNameRef>) -> Ptr<NameRef> { __t.__base.get() }

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn get_copy_native_context_ref_0(__t: Ptr<TupleNativeContextRef>) -> Ptr<NativeContextRef> {
    __t.__base.get()
}

#[inline]
pub unsafe fn get_copy_stack_check_kind(__t: Ptr<TupleStackCheckKind>) -> Ptr<StackCheckKind> { __t.__base.get() }

#[inline]
pub unsafe fn get_copy_wasm_type_check_config(__t: Ptr<TupleWasmTypeCheckConfig>) -> Ptr<WasmTypeCheckConfig> {
    __t.__base.get()
}

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn get_copy_arguments_length_op_kind_0(__t: Ptr<TupleArgumentsLengthOpKind>) -> Ptr<ArgumentsLengthOpKind> {
    __t.__base.get()
}

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn get_copy_atomic_word32_pair_op_kind_0(
    __t: Ptr<TupleAtomicWord32PairOpKind>,
) -> Ptr<AtomicWord32PairOpKind> {
    __t.__base.get()
}

#[inline]
pub unsafe fn get_copy_bigint_binop_op_kind(__t: Ptr<TupleBigIntBinopOpKind>) -> Ptr<BigIntBinopOpKind> {
    __t.__base.get()
}

#[inline]
pub unsafe fn get_copy_bigint_comparison_op_kind(__t: Ptr<TupleBigIntComparisonOpKind>) -> Ptr<BigIntComparisonOpKind> {
    __t.__base.get()
}

#[inline]
pub unsafe fn get_copy_bigint_unary_op_kind(__t: Ptr<TupleBigIntUnaryOpKind>) -> Ptr<BigIntUnaryOpKind> {
    __t.__base.get()
}

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn get_copy_block_0(__t: Ptr<TupleBlock>) -> Ptr<Ptr<Block>> { __t.__base.get() }

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn get_copy_comparison_op_kind_0(__t: Ptr<TupleComparisonOpKind>) -> Ptr<ComparisonOpKind> {
    __t.__base.get()
}

#[inline]
pub unsafe fn get_copy_word32_const_or_v_0(__t: Ptr<TupleWord32ConstOrV>) -> Ptr<ConstOrV<Word32, u32>> {
    __tuple_leaf::<0, ConstOrV<Word32, u32>>::get(&__t.__base)
}

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn get_copy_untagged_kind_0(__t: Ptr<TupleUntaggedKind>) -> Ptr<ConvertJSPrimitiveToUntaggedOpUntaggedKind> {
    __t.__base.get()
}

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn get_copy_js_primitive_kind_0(
    __t: Ptr<TupleJSPrimitiveKind>,
) -> Ptr<ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind> {
    __t.__base.get()
}

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn get_copy_convert_op_kind_0(__t: Ptr<TupleConvertOpKind>) -> Ptr<ConvertOpKind> { __t.__base.get() }

#[inline]
pub unsafe fn get_copy_double_array_min_max_op_kind(
    __t: Ptr<TupleDoubleArrayMinMaxOpKind>,
) -> Ptr<DoubleArrayMinMaxOpKind> {
    __t.__base.get()
}

#[inline]
pub unsafe fn get_copy_find_ordered_hash_entry_op_kind(
    __t: Ptr<TupleFindOrderedHashEntryOpKind>,
) -> Ptr<FindOrderedHashEntryOpKind> {
    __t.__base.get()
}

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn get_copy_float_binop_op_kind_0(__t: Ptr<TupleFloatBinopOpKind>) -> Ptr<FloatBinopOpKind> {
    __t.__base.get()
}

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn get_copy_float_unary_op_kind_0(__t: Ptr<TupleFloatUnaryOpKind>) -> Ptr<FloatUnaryOpKind> {
    __t.__base.get()
}

#[inline]
pub unsafe fn get_copy_frame_constant_op_kind(__t: Ptr<TupleFrameConstantOpKind>) -> Ptr<FrameConstantOpKind> {
    __t.__base.get()
}

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn get_copy_generic_binop_op_kind_0(__t: Ptr<TupleGenericBinopOpKind>) -> Ptr<GenericBinopOpKind> {
    __t.__base.get()
}

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn get_copy_generic_unop_op_kind_0(__t: Ptr<TupleGenericUnopOpKind>) -> Ptr<GenericUnopOpKind> {
    __t.__base.get()
}

#[inline]
pub unsafe fn get_copy_js_stack_check_op_kind(__t: Ptr<TupleJSStackCheckOpKind>) -> Ptr<JSStackCheckOpKind> {
    __t.__base.get()
}

#[inline]
pub unsafe fn get_copy_load_op_kind_0_memory_representation(
    __t: Ptr<TupleLoadOpKindWriteBarrierKind>,
) -> Ptr<LoadOpKind> {
    __tuple_leaf::<0, LoadOpKind>::get(&__t.__base)
}

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn get_copy_load_op_kind_0_simd128_load_pair_deinterleave_op_kind(
    __t: Ptr<TupleLoadOpKind>,
) -> Ptr<LoadOpKind> {
    __t.__base.get()
}

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn get_copy_new_array_op_kind_0(__t: Ptr<TupleNewArrayOpKind>) -> Ptr<NewArrayOpKind> { __t.__base.get() }

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn get_copy_numeric_kind_0(__t: Ptr<TupleNumericKind>) -> Ptr<NumericKind> { __t.__base.get() }

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn get_copy_object_is_op_kind_0(__t: Ptr<TupleObjectIsOpKind>) -> Ptr<ObjectIsOpKind> { __t.__base.get() }

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn get_copy_op_effects_0(__t: Ptr<TupleOpEffects>) -> Ptr<OpEffects> { __t.__base.get() }

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn get_copy_overflow_checked_binop_op_kind_0(
    __t: Ptr<TupleOverflowCheckedBinopOpKind>,
) -> Ptr<OverflowCheckedBinopOpKind> {
    __t.__base.get()
}

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn get_copy_overflow_checked_unary_op_kind_0(
    __t: Ptr<TupleOverflowCheckedUnaryOpKind>,
) -> Ptr<OverflowCheckedUnaryOpKind> {
    __t.__base.get()
}

#[inline]
pub unsafe fn get_copy_register_representation(__t: Ptr<TupleRegisterRepresentation>) -> Ptr<RegisterRepresentation> {
    __t.__base.get()
}

#[inline]
pub unsafe fn get_copy_same_value_op_mode(__t: Ptr<TupleSameValueOpMode>) -> Ptr<SameValueOpMode> { __t.__base.get() }

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn get_copy_shift_op_kind_0(__t: Ptr<TupleShiftOpKind>) -> Ptr<ShiftOpKind> { __t.__base.get() }

#[inline]
pub unsafe fn get_copy_simd128_binop_op_kind(__t: Ptr<TupleSimd128BinopOpKind>) -> Ptr<Simd128BinopOpKind> {
    __t.__base.get()
}

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn get_copy_simd128_extract_lane_op_kind_0(
    __t: Ptr<TupleSimd128ExtractLaneOpKind>,
) -> Ptr<Simd128ExtractLaneOpKind> {
    __t.__base.get()
}

#[inline]
pub unsafe fn get_copy_simd128_reduce_op_kind(__t: Ptr<TupleSimd128ReduceOpKind>) -> Ptr<Simd128ReduceOpKind> {
    __t.__base.get()
}

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn get_copy_simd128_replace_lane_op_kind_0(
    __t: Ptr<TupleSimd128ReplaceLaneOpKind>,
) -> Ptr<Simd128ReplaceLaneOpKind> {
    __t.__base.get()
}

#[inline]
pub unsafe fn get_copy_simd128_shift_op_kind(__t: Ptr<TupleSimd128ShiftOpKind>) -> Ptr<Simd128ShiftOpKind> {
    __t.__base.get()
}

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn get_copy_simd128_shuffle_op_kind_0(__t: Ptr<TupleSimd128ShuffleOpKind>) -> Ptr<Simd128ShuffleOpKind> {
    __t.__base.get()
}

#[inline]
pub unsafe fn get_copy_simd128_splat_op_kind(__t: Ptr<TupleSimd128SplatOpKind>) -> Ptr<Simd128SplatOpKind> {
    __t.__base.get()
}

#[inline]
pub unsafe fn get_copy_simd128_ternary_op_kind(__t: Ptr<TupleSimd128TernaryOpKind>) -> Ptr<Simd128TernaryOpKind> {
    __t.__base.get()
}

#[inline]
pub unsafe fn get_copy_simd128_test_op_kind(__t: Ptr<TupleSimd128TestOpKind>) -> Ptr<Simd128TestOpKind> {
    __t.__base.get()
}

#[inline]
pub unsafe fn get_copy_simd128_unary_op_kind(__t: Ptr<TupleSimd128UnaryOpKind>) -> Ptr<Simd128UnaryOpKind> {
    __t.__base.get()
}

#[inline]
pub unsafe fn get_copy_simd256_binop_op_kind(__t: Ptr<TupleSimd256BinopOpKind>) -> Ptr<Simd256BinopOpKind> {
    __t.__base.get()
}

#[inline]
pub unsafe fn get_copy_simd256_shift_op_kind(__t: Ptr<TupleSimd256ShiftOpKind>) -> Ptr<Simd256ShiftOpKind> {
    __t.__base.get()
}

#[inline]
pub unsafe fn get_copy_simd256_splat_op_kind(__t: Ptr<TupleSimd256SplatOpKind>) -> Ptr<Simd256SplatOpKind> {
    __t.__base.get()
}

#[inline]
pub unsafe fn get_copy_simd256_ternary_op_kind(__t: Ptr<TupleSimd256TernaryOpKind>) -> Ptr<Simd256TernaryOpKind> {
    __t.__base.get()
}

#[inline]
pub unsafe fn get_copy_simd256_unary_op_kind(__t: Ptr<TupleSimd256UnaryOpKind>) -> Ptr<Simd256UnaryOpKind> {
    __t.__base.get()
}

#[inline]
pub unsafe fn get_copy_simd256_unpack_op_kind(__t: Ptr<TupleSimd256UnpackOpKind>) -> Ptr<Simd256UnpackOpKind> {
    __t.__base.get()
}

#[inline]
pub unsafe fn get_copy_string_at_op_kind(__t: Ptr<TupleStringAtOpKind>) -> Ptr<StringAtOpKind> { __t.__base.get() }

#[inline]
pub unsafe fn get_copy_string_comparison_op_kind(__t: Ptr<TupleStringComparisonOpKind>) -> Ptr<StringComparisonOpKind> {
    __t.__base.get()
}

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn get_copy_string_to_case_intl_op_kind_0(
    __t: Ptr<TupleStringToCaseIntlOpKind>,
) -> Ptr<StringToCaseIntlOpKind> {
    __t.__base.get()
}

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn get_copy_untagged_kind_0_2(
    __t: Ptr<TupleUntaggedKind_2>,
) -> Ptr<TruncateJSPrimitiveToUntaggedOpUntaggedKind> {
    __t.__base.get()
}

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn get_copy_word32_v_0(__t: Ptr<TupleVV<V<Word32>>>) -> Ptr<V<Word32>> { __t.__base.get() }

#[inline]
pub unsafe fn get_copy_word32_pair_binop_op_kind(__t: Ptr<TupleWord32PairBinopOpKind>) -> Ptr<Word32PairBinopOpKind> {
    __t.__base.get()
}

#[inline]
pub unsafe fn get_copy_word64_add_sub128_binop_op_kind(
    __t: Ptr<TupleWord64AddSub128BinopOpKind>,
) -> Ptr<Word64AddSub128BinopOpKind> {
    __t.__base.get()
}

#[inline]
pub unsafe fn get_copy_word64_mul_wide_op_kind(__t: Ptr<TupleWord64MulWideOpKind>) -> Ptr<Word64MulWideOpKind> {
    __t.__base.get()
}

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn get_copy_word_binop_op_kind_0(__t: Ptr<TupleWordBinopOpKind>) -> Ptr<WordBinopOpKind> { __t.__base.get() }

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn get_copy_word_unary_op_kind_0(__t: Ptr<TupleWordUnaryOpKind>) -> Ptr<WordUnaryOpKind> { __t.__base.get() }

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn get_copy_register_node_type_0(__t: Ptr<TupleRegisterNodeType>) -> Ptr<Register> { __t.__base.get() }

#[inline]
pub unsafe fn get_copy_literal_flag(__t: Ptr<TupleLiteralFlag>) -> Ptr<LiteralFlag> { __t.__base.get() }

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn get_copy_assert_condition_0_abort_reason(
    __t: Ptr<TupleAssertConditionAbortReason>,
) -> Ptr<AssertCondition> {
    __t.__base.get()
}

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn get_copy_assert_condition_0_deoptimize_reason(
    __t: Ptr<TupleAssertConditionDeoptimizeReason>,
) -> Ptr<AssertCondition> {
    __t.__base.get()
}

#[inline]
pub unsafe fn get_copy_builtin_string_prototype_char_code_or_code_point_at_mode(
    __t: Ptr<TupleBuiltinStringPrototypeCharCodeOrCodePointAtMode>,
) -> Ptr<BuiltinStringPrototypeCharCodeOrCodePointAtMode> {
    __t.__base.get()
}

#[inline]
pub unsafe fn get_copy_check_type(__t: Ptr<TupleCheckType>) -> Ptr<CheckType> { __t.__base.get() }

#[inline]
pub unsafe fn get_copy_ieee754_function(__t: Ptr<TupleIeee754Function>) -> Ptr<Float64Ieee754BinaryIeee754Function> {
    __t.__base.get()
}

#[inline]
pub unsafe fn get_copy_ieee754_function_2(__t: Ptr<TupleIeee754Function_2>) -> Ptr<Float64Ieee754UnaryIeee754Function> {
    __t.__base.get()
}

#[inline]
pub unsafe fn get_copy_float64_round_kind(__t: Ptr<TupleFloat64RoundKind>) -> Ptr<Float64RoundKind> { __t.__base.get() }

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn get_copy_input_u32_0(__t: Ptr<TupleInputU32>) -> Ptr<Input> { __t.__base.get() }

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn get_copy_input_smi_0(__t: Ptr<TupleInputSmi>) -> Ptr<Input> { __t.__base.get() }

#[inline]
pub unsafe fn get_copy_input_input_i32(__t: Ptr<TupleInputTaggedIndexTaggedI32>) -> Ptr<Input> {
    __tuple_leaf::<0, Input>::get(&__t.__base)
}

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn get_copy_input_input_input_tuple(__t: Ptr<TupleInputInput>) -> Ptr<Input> { __t.__base.get() }

#[inline]
pub unsafe fn get_copy_input_input_tuple(__t: Ptr<TupleInput>) -> Ptr<Input> { __t.__base.get() }

#[inline]
pub unsafe fn get_copy_load_type(__t: Ptr<TupleLoadType>) -> Ptr<LoadType> { __t.__base.get() }

#[inline]
pub unsafe fn get_copy_number_conversion_mode(__t: Ptr<TupleNumberConversionMode>) -> Ptr<NumberConversionMode> {
    __t.__base.get()
}

#[inline]
pub unsafe fn get_copy_string_equal_input_mode(__t: Ptr<TupleStringEqualInputMode>) -> Ptr<StringEqualInputMode> {
    __t.__base.get()
}

#[inline]
pub unsafe fn get_copy_module_type_index(__t: Ptr<TupleModuleTypeIndex>) -> Ptr<ModuleTypeIndex> { __t.__base.get() }

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn get_copy_value_type_0_trap_id(__t: Ptr<TupleValueTypeTrapId>) -> Ptr<ValueType> { __t.__base.get() }

#[inline]
pub unsafe fn get_copy_value_type_0_value_type(__t: Ptr<TupleValueType>) -> Ptr<ValueType> { __t.__base.get() }

#[inline]
pub unsafe fn get_copy_bool_trap_id_1(__t: Ptr<TupleBoolTrapId>) -> Ptr<TrapId> { __t.__base.base___tuple_leaf_.get() }

#[inline]
pub unsafe fn get_copy_bool_frame_state_data_1(__t: Ptr<TupleBoolFrameStateData>) -> Ptr<FrameStateData> {
    __t.__base.base___tuple_leaf_.get()
}

#[inline]
pub unsafe fn get_copy_ts_call_descriptor_1(__t: Ptr<TupleTSCallDescriptor>) -> Ptr<OpEffects> {
    __t.__base.base___tuple_leaf_.get()
}

#[inline]
pub unsafe fn get_copy_struct_type_1_i32(__t: Ptr<TupleStructTypeCheckForNull>) -> Ptr<ModuleTypeIndex> {
    __t.__base.base___tuple_leaf_.get()
}

#[inline]
pub unsafe fn get_copy_struct_type_1_struct_type(__t: Ptr<TupleStructType>) -> Ptr<ModuleTypeIndex> {
    __t.__base.base___tuple_leaf_.get()
}

#[inline]
pub unsafe fn get_copy_i32_1_deoptimize_reason(__t: Ptr<TupleI32DeoptimizeReason>) -> Ptr<DeoptimizeReason> {
    __t.__base.base___tuple_leaf_.get()
}

#[inline]
pub unsafe fn get_copy_i32_1_maybe_assigned_flag(__t: Ptr<TupleI32MaybeAssignedFlag>) -> Ptr<MaybeAssignedFlag> {
    __t.__base.base___tuple_leaf_.get()
}

#[inline]
pub unsafe fn get_copy_block_tree_const_iterator_1(__t: Ptr<TupleBlockTreeConstIterator>) -> Ptr<Ptr<Ptr<Block>>> {
    __t.__base.base___tuple_leaf_.get()
}

#[inline]
pub unsafe fn get_copy_u16_1(__t: Ptr<TupleU16RegisterRepresentation>) -> Ptr<RegisterRepresentation> {
    __t.__base.base___tuple_leaf_.get()
}

#[inline]
pub unsafe fn get_copy_shared_flag_1(__t: Ptr<TupleSharedFlag>) -> Ptr<bool> { __t.__base.base___tuple_leaf_.get() }

#[inline]
pub unsafe fn get_copy_allocation_type_1(__t: Ptr<TupleAllocationType>) -> Ptr<AllocationAlignment> {
    __t.__base.base___tuple_leaf_.get()
}

#[inline]
pub unsafe fn get_copy_create_arguments_type_1(__t: Ptr<TupleCreateArgumentsType>) -> Ptr<i32> {
    __t.__base.base___tuple_leaf_.get()
}

#[inline]
pub unsafe fn get_copy_float64_1(__t: Ptr<TupleFloat64>) -> Ptr<DeoptimizeReason> {
    __t.__base.base___tuple_leaf_.get()
}

#[inline]
pub unsafe fn get_copy_scope_info_1(__t: Ptr<TupleScopeInfo>) -> Ptr<u32> { __t.__base.base___tuple_leaf_.get() }

#[inline]
pub unsafe fn get_copy_shared_function_info_1(
    __t: Ptr<TupleSharedFunctionInfoFeedbackCell>,
) -> Ptr<Handle_2<FeedbackCell>> {
    __t.__base.base___tuple_leaf_.get()
}

#[inline]
pub unsafe fn get_copy_object_conversion_1(__t: Ptr<TupleObjectConversionLazyDeoptOnThrow>) -> Ptr<LazyDeoptOnThrow> {
    __t.__base.base___tuple_leaf_.get()
}

#[inline]
pub unsafe fn get_copy_register_register_1(__t: Ptr<TupleRegisterRegister>) -> Ptr<register_x64::Register> {
    __t.__base.base___tuple_leaf_.get()
}

#[inline]
pub unsafe fn get_copy_check_for_null_1(__t: Ptr<TupleCheckForNull>) -> Ptr<SharedFlag> {
    __t.__base.base___tuple_leaf_.get()
}

#[inline]
pub unsafe fn get_copy_grow_fast_elements_mode_1(__t: Ptr<TupleGrowFastElementsMode>) -> Ptr<FeedbackSource> {
    __t.__base.base___tuple_leaf_.get()
}

#[inline]
pub unsafe fn get_copy_heap_object_ref_1(__t: Ptr<TupleHeapObjectRef>) -> Ptr<DeoptimizeReason> {
    __t.__base.base___tuple_leaf_.get()
}

#[inline]
pub unsafe fn get_copy_internalized_string_ref_1(__t: Ptr<TupleInternalizedStringRef>) -> Ptr<DeoptimizeReason> {
    __t.__base.base___tuple_leaf_.get()
}

#[inline]
pub unsafe fn get_copy_js_typed_array_ref_1(__t: Ptr<TupleJSTypedArrayRef>) -> Ptr<ElementsKind> {
    __t.__base.base___tuple_leaf_.get()
}

#[inline]
pub unsafe fn get_copy_native_context_ref_1(__t: Ptr<TupleNativeContextRef>) -> Ptr<ConvertReceiverMode> {
    __t.__base.base___tuple_leaf_.get()
}

#[inline]
pub unsafe fn get_copy_arguments_length_op_kind_1(__t: Ptr<TupleArgumentsLengthOpKind>) -> Ptr<i32> {
    __t.__base.base___tuple_leaf_.get()
}

#[inline]
pub unsafe fn get_copy_atomic_word32_pair_op_kind_1(__t: Ptr<TupleAtomicWord32PairOpKind>) -> Ptr<i32> {
    __t.__base.base___tuple_leaf_.get()
}

#[inline]
pub unsafe fn get_copy_block_1(__t: Ptr<TupleBlock>) -> Ptr<bool> { __t.__base.base___tuple_leaf_.get() }

#[inline]
pub unsafe fn get_copy_comparison_op_kind_1(__t: Ptr<TupleComparisonOpKind>) -> Ptr<RegisterRepresentation> {
    __t.__base.base___tuple_leaf_.get()
}

#[inline]
pub unsafe fn get_copy_word32_const_or_v_1(__t: Ptr<TupleWord32ConstOrV>) -> Ptr<ConstOrV<Word32, u32>> {
    __t.__base.base___tuple_leaf_.get()
}

#[inline]
pub unsafe fn get_copy_untagged_kind_1(
    __t: Ptr<TupleUntaggedKind>,
) -> Ptr<ConvertJSPrimitiveToUntaggedOpInputAssumptions> {
    __t.__base.base___tuple_leaf_.get()
}

#[inline]
pub unsafe fn get_copy_js_primitive_kind_1(__t: Ptr<TupleJSPrimitiveKind>) -> Ptr<FeedbackSource> {
    __t.__base.base___tuple_leaf_.get()
}

#[inline]
pub unsafe fn get_copy_convert_op_kind_1(__t: Ptr<TupleConvertOpKind>) -> Ptr<ConvertOpKind> {
    __t.__base.base___tuple_leaf_.get()
}

#[inline]
pub unsafe fn get_copy_float_binop_op_kind_1(__t: Ptr<TupleFloatBinopOpKind>) -> Ptr<FloatRepresentation> {
    __t.__base.base___tuple_leaf_.get()
}

#[inline]
pub unsafe fn get_copy_float_unary_op_kind_1(__t: Ptr<TupleFloatUnaryOpKind>) -> Ptr<FloatRepresentation> {
    __t.__base.base___tuple_leaf_.get()
}

#[inline]
pub unsafe fn get_copy_generic_binop_op_kind_1(__t: Ptr<TupleGenericBinopOpKind>) -> Ptr<LazyDeoptOnThrow> {
    __t.__base.base___tuple_leaf_.get()
}

#[inline]
pub unsafe fn get_copy_generic_unop_op_kind_1(__t: Ptr<TupleGenericUnopOpKind>) -> Ptr<LazyDeoptOnThrow> {
    __t.__base.base___tuple_leaf_.get()
}

#[inline]
pub unsafe fn get_copy_load_op_kind_1_memory_representation(
    __t: Ptr<TupleLoadOpKindWriteBarrierKind>,
) -> Ptr<MemoryRepresentation> {
    __t.__base.base___tuple_leaf_.get()
}

#[inline]
pub unsafe fn get_copy_load_op_kind_1_simd128_load_pair_deinterleave_op_kind(
    __t: Ptr<TupleLoadOpKind>,
) -> Ptr<Simd128LoadPairDeinterleaveOpKind> {
    __t.__base.base___tuple_leaf_.get()
}

#[inline]
pub unsafe fn get_copy_new_array_op_kind_1(__t: Ptr<TupleNewArrayOpKind>) -> Ptr<AllocationType> {
    __t.__base.base___tuple_leaf_.get()
}

#[inline]
pub unsafe fn get_copy_numeric_kind_1(__t: Ptr<TupleNumericKind>) -> Ptr<FloatRepresentation> {
    __t.__base.base___tuple_leaf_.get()
}

#[inline]
pub unsafe fn get_copy_object_is_op_kind_1(__t: Ptr<TupleObjectIsOpKind>) -> Ptr<ObjectIsOpInputAssumptions> {
    __t.__base.base___tuple_leaf_.get()
}

#[inline]
pub unsafe fn get_copy_op_effects_1(__t: Ptr<TupleOpEffects>) -> Ptr<bool> { __t.__base.base___tuple_leaf_.get() }

#[inline]
pub unsafe fn get_copy_overflow_checked_binop_op_kind_1(
    __t: Ptr<TupleOverflowCheckedBinopOpKind>,
) -> Ptr<WordRepresentation> {
    __t.__base.base___tuple_leaf_.get()
}

#[inline]
pub unsafe fn get_copy_overflow_checked_unary_op_kind_1(
    __t: Ptr<TupleOverflowCheckedUnaryOpKind>,
) -> Ptr<WordRepresentation> {
    __t.__base.base___tuple_leaf_.get()
}

#[inline]
pub unsafe fn get_copy_shift_op_kind_1(__t: Ptr<TupleShiftOpKind>) -> Ptr<WordRepresentation> {
    __t.__base.base___tuple_leaf_.get()
}

#[inline]
pub unsafe fn get_copy_simd128_extract_lane_op_kind_1(__t: Ptr<TupleSimd128ExtractLaneOpKind>) -> Ptr<u8> {
    __t.__base.base___tuple_leaf_.get()
}

#[inline]
pub unsafe fn get_copy_simd128_replace_lane_op_kind_1(__t: Ptr<TupleSimd128ReplaceLaneOpKind>) -> Ptr<u8> {
    __t.__base.base___tuple_leaf_.get()
}

#[inline]
pub unsafe fn get_copy_simd128_shuffle_op_kind_1(__t: Ptr<TupleSimd128ShuffleOpKind>) -> Ptr<array<u8, 16>> {
    __t.__base.base___tuple_leaf_.get()
}

#[inline]
pub unsafe fn get_copy_string_to_case_intl_op_kind_1(__t: Ptr<TupleStringToCaseIntlOpKind>) -> Ptr<LazyDeoptOnThrow> {
    __t.__base.base___tuple_leaf_.get()
}

#[inline]
pub unsafe fn get_copy_untagged_kind_1_2(
    __t: Ptr<TupleUntaggedKind_2>,
) -> Ptr<TruncateJSPrimitiveToUntaggedOpInputAssumptions> {
    __t.__base.base___tuple_leaf_.get()
}

#[inline]
pub unsafe fn get_copy_word32_v_1(__t: Ptr<TupleVV<V<Word32>>>) -> Ptr<V<Word32>> {
    __t.__base.base___tuple_leaf_.get()
}

#[inline]
pub unsafe fn get_copy_word_binop_op_kind_1(__t: Ptr<TupleWordBinopOpKind>) -> Ptr<WordRepresentation> {
    __t.__base.base___tuple_leaf_.get()
}

#[inline]
pub unsafe fn get_copy_word_unary_op_kind_1(__t: Ptr<TupleWordUnaryOpKind>) -> Ptr<WordRepresentation> {
    __t.__base.base___tuple_leaf_.get()
}

#[inline]
pub unsafe fn get_copy_register_node_type_1(__t: Ptr<TupleRegisterNodeType>) -> Ptr<NodeType> {
    __t.__base.base___tuple_leaf_.get()
}

#[inline]
pub unsafe fn get_copy_assert_condition_1_abort_reason(__t: Ptr<TupleAssertConditionAbortReason>) -> Ptr<AbortReason> {
    __t.__base.base___tuple_leaf_.get()
}

#[inline]
pub unsafe fn get_copy_assert_condition_1_deoptimize_reason(
    __t: Ptr<TupleAssertConditionDeoptimizeReason>,
) -> Ptr<DeoptimizeReason> {
    __t.__base.base___tuple_leaf_.get()
}

#[inline]
pub unsafe fn get_copy_input_move_1(__t: Ptr<TupleInputMoveInputInput>) -> Ptr<Input> {
    __t.__base.base___tuple_leaf_.get_2()
}

#[inline]
pub unsafe fn get_copy_input_u32_1(__t: Ptr<TupleInputU32>) -> Ptr<u32> { __t.__base.base___tuple_leaf_.get() }

#[inline]
pub unsafe fn get_copy_input_smi_1(__t: Ptr<TupleInputSmi>) -> Ptr<TaggedSmi> { __t.__base.base___tuple_leaf_.get() }

#[inline]
pub unsafe fn get_copy_input_input_i32_2(__t: Ptr<TupleInputTaggedIndexTaggedI32>) -> Ptr<Input> {
    rt::base_after!(__t.__base.p(), __tuple_leaf<0, Input>, __tuple_leaf<1, Input>).get()
}

#[inline]
pub unsafe fn get_copy_input_input_input(__t: Ptr<TupleInputTaggedIndexTaggedTaggedIndex>) -> Ptr<Input> {
    rt::base_after!(__t.__base.p(), __tuple_leaf<0, Input>, __tuple_leaf<1, Input>).get()
}

#[inline]
pub unsafe fn get_copy_input_input_input_tuple_2(__t: Ptr<TupleInputInput>) -> Ptr<Input> {
    __t.__base.base___tuple_leaf_.get()
}

#[inline]
pub unsafe fn get_copy_value_type_1(__t: Ptr<TupleValueTypeTrapId>) -> Ptr<TrapId> {
    __t.__base.base___tuple_leaf_.get()
}

#[inline]
pub unsafe fn get_copy_struct_type_2(__t: Ptr<TupleStructTypeCheckForNull>) -> Ptr<i32> {
    __t.__base.base___tuple_leaf__.get()
}

#[inline]
pub unsafe fn get_copy_load_op_kind_2(__t: Ptr<TupleLoadOpKindWriteBarrierKind>) -> Ptr<WriteBarrierKind> {
    __t.__base.base___tuple_leaf__.get()
}

#[inline]
pub unsafe fn get_copy_input_move_2(__t: Ptr<TupleInputMoveInputInput>) -> Ptr<Input> {
    __t.__base.base___tuple_leaf__.get_2()
}

#[inline]
pub unsafe fn get_copy_struct_type_3(__t: Ptr<TupleStructTypeCheckForNull>) -> Ptr<CheckForNull> {
    __t.__base.base___tuple_leaf___.get()
}

#[inline]
pub unsafe fn get_copy_load_op_kind_3(__t: Ptr<TupleLoadOpKindWriteBarrierKind>) -> Ptr<optional_2<u8>> {
    __t.__base.base___tuple_leaf___.get()
}

#[inline]
pub unsafe fn get_copy_input_move_3(__t: Ptr<TupleInputMoveInputInput>) -> Ptr<i32> {
    __t.__base.base___tuple_leaf___.get_2()
}

#[inline]
pub unsafe fn get_copy_struct_type_4(__t: Ptr<TupleStructTypeCheckForNull>) -> Ptr<optional_2<u8>> {
    __t.__base.base___tuple_leaf____.get()
}

#[inline]
pub unsafe fn get_copy_load_op_kind_4(__t: Ptr<TupleLoadOpKindWriteBarrierKind>) -> Ptr<i32> {
    __t.__base.base___tuple_leaf____.get()
}

#[inline]
pub unsafe fn get_copy_input_move_4(__t: Ptr<TupleInputMoveInputInput>) -> Ptr<Input> {
    __t.__base.base___tuple_leaf____.get_2()
}

#[inline]
pub unsafe fn get_copy_struct_type_5(__t: Ptr<TupleStructTypeCheckForNull>) -> Ptr<WriteBarrierKind> {
    __t.__base.base___tuple_leaf_____.get()
}

#[inline]
pub unsafe fn get_copy_load_op_kind_5(__t: Ptr<TupleLoadOpKindWriteBarrierKind>) -> Ptr<u8> {
    __t.__base.base___tuple_leaf_____.get()
}

#[inline]
pub unsafe fn get_copy_input_move_5(__t: Ptr<TupleInputMoveInputInput>) -> Ptr<TaggedTaggedIndex> {
    __t.__base.base___tuple_leaf_____.get_2()
}

#[inline]
pub unsafe fn get_copy_struct_type_6(__t: Ptr<TupleStructTypeCheckForNull>) -> Ptr<StructSetOpKind> {
    __t.__base.base___tuple_leaf______.get()
}

#[inline]
pub unsafe fn get_copy_load_op_kind_6(__t: Ptr<TupleLoadOpKindWriteBarrierKind>) -> Ptr<bool> {
    __t.__base.base___tuple_leaf______.get()
}

#[inline]
pub unsafe fn get_copy_input_move_6(__t: Ptr<TupleInputMoveInputInput>) -> Ptr<Handle_2<FeedbackVector>> {
    __t.__base.base___tuple_leaf______.get_2()
}

#[inline]
pub unsafe fn get_copy_load_op_kind_7(__t: Ptr<TupleLoadOpKindWriteBarrierKind>) -> Ptr<TrustedPointerTag> {
    __t.__base.base___tuple_leaf_______.get()
}

#[inline]
pub unsafe fn get_copy_input_move_7(
    __t: Ptr<TupleInputMoveInputInput>,
) -> Ptr<transform_view<ConstructWithSpreadArgsNoSpreadClosure>> {
    __t.__base.base___tuple_leaf_______.get_2()
}

#[inline]
pub unsafe fn get_operation(__t: Ptr<TupleOperation>) -> Ptr<Operation> { __t.__base.get_mut() }

#[inline]
pub unsafe fn get_bool(__t: Ptr<TupleBool>) -> Ptr<bool> { __t.__base.get_mut() }

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn get_i32_0(__t: Ptr<TupleI32DeoptimizeReason>) -> Ptr<i32> { __t.__base.get_mut() }

#[inline]
pub unsafe fn get_bytecode_operand_names_operand(
    __t: Ptr<TupleBytecodeOperandNamesOperandBytecodeOperandNamesOperandOnNotEqual>,
) -> Ptr<integral_constant<BytecodeOperandNamesOperandCheckNotCharacterAfterMinusAnd>> {
    __t.__base.get_mut()
}

#[inline]
pub unsafe fn get_bytecode_operand_names_operand_bytecode_operand_names_operand(
    __t: Ptr<TupleBytecodeOperandNamesOperandBytecodeOperandNamesOperandIntegralConstantIntegralConstant>,
) -> Ptr<integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked3>> {
    __t.__base.get_mut()
}

#[inline]
pub unsafe fn get_bytecode_operand_names_operand_bytecode_operand_names_operand_tuple(
    __t: Ptr<TupleBytecodeOperandNamesOperandBytecodeOperandNamesOperandIntegralConstant>,
) -> Ptr<integral_constant<BytecodeOperandNamesOperandSkipUntilOneOfMasked>> {
    __t.__base.get_mut()
}

#[inline]
pub unsafe fn get_deoptimize_reason(__t: Ptr<TupleDeoptimizeReason>) -> Ptr<DeoptimizeReason> { __t.__base.get_mut() }

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn get_float64_0(__t: Ptr<TupleFloat64>) -> Ptr<Float64> { __t.__base.get_mut() }

#[inline]
pub unsafe fn get_object_conversion(__t: Ptr<TupleObjectConversion>) -> Ptr<ObjectConversion> { __t.__base.get_mut() }

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn get_register_0(__t: Ptr<TupleRegisterZoneLabelRef>) -> Ptr<register_x64::Register> {
    __t.__base.get_mut()
}

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn get_heap_object_ref_0(__t: Ptr<TupleHeapObjectRef>) -> Ptr<HeapObjectRef> { __t.__base.get_mut() }

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn get_internalized_string_ref_0(__t: Ptr<TupleInternalizedStringRef>) -> Ptr<InternalizedStringRef> {
    __t.__base.get_mut()
}

#[inline]
pub unsafe fn get_name_ref(__t: Ptr<TupleNameRef>) -> Ptr<NameRef> { __t.__base.get_mut() }

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn get_word32_0(__t: Ptr<TupleVV<V<Word32>>>) -> Ptr<V<Word32>> { __t.__base.get_mut() }

#[inline]
pub unsafe fn get_literal_flag(__t: Ptr<TupleLiteralFlag>) -> Ptr<LiteralFlag> { __t.__base.get_mut() }

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn get_assert_condition_0_abort_reason(__t: Ptr<TupleAssertConditionAbortReason>) -> Ptr<AssertCondition> {
    __t.__base.get_mut()
}

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn get_assert_condition_0_deoptimize_reason(
    __t: Ptr<TupleAssertConditionDeoptimizeReason>,
) -> Ptr<AssertCondition> {
    __t.__base.get_mut()
}

#[inline]
pub unsafe fn get_check_type(__t: Ptr<TupleCheckType>) -> Ptr<CheckType> { __t.__base.get_mut() }

#[inline]
pub unsafe fn get_ieee754_function(__t: Ptr<TupleIeee754Function>) -> Ptr<Float64Ieee754BinaryIeee754Function> {
    __t.__base.get_mut()
}

#[inline]
pub unsafe fn get_ieee754_function_2(__t: Ptr<TupleIeee754Function_2>) -> Ptr<Float64Ieee754UnaryIeee754Function> {
    __t.__base.get_mut()
}

#[inline]
pub unsafe fn get_float64_round_kind(__t: Ptr<TupleFloat64RoundKind>) -> Ptr<Float64RoundKind> { __t.__base.get_mut() }

#[inline]
pub unsafe fn get_maglev_assembler_move_0(
    __t: Ptr<TupleMaglevAssemblerMoveRegisterRegister_2>,
) -> Ptr<Ptr<MaglevAssembler>> {
    __tuple_leaf::<0, Ptr<Ptr<MaglevAssembler>>>::get_mut_2(&__t.__base)
}

#[inline]
pub unsafe fn get_maglev_assembler_0(__t: Ptr<TupleMaglevAssemblerRegisterRegister_2>) -> Ptr<Ptr<MaglevAssembler>> {
    __tuple_leaf::<0, Ptr<MaglevAssembler>>::get_mut(&__t.__base)
}

#[inline]
pub unsafe fn get_number_conversion_mode(__t: Ptr<TupleNumberConversionMode>) -> Ptr<NumberConversionMode> {
    __t.__base.get_mut()
}

#[inline]
pub unsafe fn get_register_snapshot_0(__t: Ptr<TupleRegisterSnapshotRegisterRegister>) -> Ptr<RegisterSnapshot> {
    __tuple_leaf::<0, RegisterSnapshot>::get_mut(&__t.__base)
}

#[inline]
pub unsafe fn get_string_equal_input_mode(__t: Ptr<TupleStringEqualInputMode>) -> Ptr<StringEqualInputMode> {
    __t.__base.get_mut()
}

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn get_zone_label_ref_0(__t: Ptr<TupleZoneLabelRef>) -> Ptr<ZoneLabelRef> { __t.__base.get_mut() }

#[inline]
pub unsafe fn get_i32_1(__t: Ptr<TupleI32DeoptimizeReason>) -> Ptr<DeoptimizeReason> {
    __t.__base.base___tuple_leaf_.get_mut()
}

#[inline]
pub unsafe fn get_float64_1(__t: Ptr<TupleFloat64>) -> Ptr<DeoptimizeReason> { __t.__base.base___tuple_leaf_.get_mut() }

#[inline]
pub unsafe fn get_register_1(__t: Ptr<TupleRegisterZoneLabelRef>) -> Ptr<ZoneLabelRef> {
    __t.__base.base___tuple_leaf_.get_mut()
}

#[inline]
pub unsafe fn get_source_position(__t: Ptr<TupleSourcePosition>) -> Ptr<i32> { __t.__base.base___tuple_leaf_.get_mut() }

#[inline]
pub unsafe fn get_heap_object_ref_1(__t: Ptr<TupleHeapObjectRef>) -> Ptr<DeoptimizeReason> {
    __t.__base.base___tuple_leaf_.get_mut()
}

#[inline]
pub unsafe fn get_internalized_string_ref_1(__t: Ptr<TupleInternalizedStringRef>) -> Ptr<DeoptimizeReason> {
    __t.__base.base___tuple_leaf_.get_mut()
}

#[inline]
pub unsafe fn get_word32_1(__t: Ptr<TupleVV<V<Word32>>>) -> Ptr<V<Word32>> { __t.__base.base___tuple_leaf_.get_mut() }

#[inline]
pub unsafe fn get_assert_condition_1_abort_reason(__t: Ptr<TupleAssertConditionAbortReason>) -> Ptr<AbortReason> {
    __t.__base.base___tuple_leaf_.get_mut()
}

#[inline]
pub unsafe fn get_assert_condition_1_deoptimize_reason(
    __t: Ptr<TupleAssertConditionDeoptimizeReason>,
) -> Ptr<DeoptimizeReason> {
    __t.__base.base___tuple_leaf_.get_mut()
}

#[inline]
pub unsafe fn get_maglev_assembler_move_1(
    __t: Ptr<TupleMaglevAssemblerMoveRegisterRegister_2>,
) -> Ptr<RegisterSnapshot> {
    rt::base_after!(__t.__base.p(), __tuple_leaf<0, Ptr<Ptr<MaglevAssembler>>>, __tuple_leaf<1, Ptr<RegisterSnapshot>>)
        .get_mut_2()
}

#[inline]
pub unsafe fn get_maglev_assembler_1(__t: Ptr<TupleMaglevAssemblerRegisterRegister_2>) -> Ptr<RegisterSnapshot> {
    __t.__base.base___tuple_leaf_.get_mut()
}

#[inline]
pub unsafe fn get_register_snapshot_1(__t: Ptr<TupleRegisterSnapshotRegisterRegister>) -> Ptr<register_x64::Register> {
    __t.__base.base___tuple_leaf_.get_mut()
}

#[inline]
pub unsafe fn get_zone_label_ref_1(__t: Ptr<TupleZoneLabelRef>) -> Ptr<Ptr<Node>> {
    __t.__base.base___tuple_leaf_.get_mut()
}

#[inline]
pub unsafe fn get_maglev_assembler_2(__t: Ptr<TupleMaglevAssemblerRegisterRegister_2>) -> Ptr<register_x64::Register> {
    __t.__base.base___tuple_leaf__.get_mut()
}

#[inline]
pub unsafe fn get_register_snapshot_2(__t: Ptr<TupleRegisterSnapshotRegisterRegister>) -> Ptr<register_x64::Register> {
    __t.__base.base___tuple_leaf__.get_mut()
}

#[inline]
pub unsafe fn get_maglev_assembler_3(__t: Ptr<TupleMaglevAssemblerRegisterRegister_2>) -> Ptr<register_x64::Register> {
    __t.__base.base___tuple_leaf___.get_mut()
}

#[inline]
pub unsafe fn get_register_snapshot_3(__t: Ptr<TupleRegisterSnapshotRegisterRegister>) -> Ptr<register_x64::Register> {
    __t.__base.base___tuple_leaf___.get_mut()
}

#[inline]
pub unsafe fn get_maglev_assembler_4(__t: Ptr<TupleMaglevAssemblerRegisterRegister_2>) -> Ptr<register_x64::Register> {
    __t.__base.base___tuple_leaf____.get_mut()
}

#[inline]
pub unsafe fn get_register_snapshot_4(__t: Ptr<TupleRegisterSnapshotRegisterRegister>) -> Ptr<register_x64::Register> {
    __t.__base.base___tuple_leaf____.get_mut()
}

#[inline]
pub unsafe fn get_maglev_assembler_5(__t: Ptr<TupleMaglevAssemblerRegisterRegister_2>) -> Ptr<register_x64::Register> {
    __t.__base.base___tuple_leaf_____.get_mut()
}

#[inline]
pub unsafe fn get_register_snapshot_5(__t: Ptr<TupleRegisterSnapshotRegisterRegister>) -> Ptr<register_x64::Register> {
    __t.__base.base___tuple_leaf_____.get_mut()
}

#[inline]
pub unsafe fn get_maglev_assembler_6(__t: Ptr<TupleMaglevAssemblerRegisterRegister_2>) -> Ptr<register_x64::Register> {
    __t.__base.base___tuple_leaf______.get_mut()
}

#[inline]
pub unsafe fn get_register_snapshot_6(
    __t: Ptr<TupleRegisterSnapshotRegisterRegister>,
) -> Ptr<Ptr<HasInPrototypeChain>> {
    __t.__base.base___tuple_leaf______.get_mut()
}

#[inline]
pub unsafe fn get_maglev_assembler_7(
    __t: Ptr<TupleMaglevAssemblerRegisterRegister_2>,
) -> Ptr<Ptr<HasInPrototypeChain>> {
    __t.__base.base___tuple_leaf_______.get_mut()
}

#[inline]
pub unsafe fn get_register_snapshot_7(__t: Ptr<TupleRegisterSnapshotRegisterRegister>) -> Ptr<ZoneLabelRef> {
    __t.__base.base___tuple_leaf_______.get_mut()
}

#[inline]
pub unsafe fn get_maglev_assembler_8(__t: Ptr<TupleMaglevAssemblerRegisterRegister_2>) -> Ptr<ZoneLabelRef> {
    __t.__base.base___tuple_leaf________.get_mut()
}

#[inline]
pub unsafe fn get_register_snapshot_8(__t: Ptr<TupleRegisterSnapshotRegisterRegister>) -> Ptr<ZoneLabelRef> {
    __t.__base.base___tuple_leaf________.get_mut()
}

#[inline]
pub unsafe fn get_maglev_assembler_9(__t: Ptr<TupleMaglevAssemblerRegisterRegister_2>) -> Ptr<ZoneLabelRef> {
    __t.__base.base___tuple_leaf_________.get_mut()
}

#[inline]
pub unsafe fn make_tuple() -> tuple_0 { rt::zeroed!(tuple_0) }

#[inline]
pub unsafe fn make_tuple_label(
    ret: Ptr<TupleBoolLoopLabel>,
    __t: bool,
    __t_2: Ptr<LoopLabel_2>,
    __t_3: Ptr<Label<LabelBase_2<false>>>,
) {
    ret.construct_with_3_values::<Ptr<bool>, _, _>(__t, __t_2, __t_3);
}

#[inline]
pub unsafe fn make_tuple_u16(
    ret: Ptr<TupleI16U8>,
    __t: i16,
    __t_2: i16,
    __t_3: u16,
    __t_4: Ptr<ZoneVector<u8>>,
    __t_5: Ptr<i32>,
    __t_6: Ptr<Ptr<label::Label>>,
    __t_7: Ptr<Ptr<label::Label>>,
) {
    ret.construct(__t, __t_2, __t_3, __t_4, __t_5, __t_6, __t_7);
}

#[inline]
pub unsafe fn make_tuple_u8_i16(
    ret: Ptr<TupleI32<i16, ZoneVector<u8>, Ptr<label::Label>>>,
    __t: i16,
    __t_2: i16,
    __t_3: Ptr<ZoneVector<u8>>,
    __t_4: Ptr<i32>,
    __t_5: Ptr<Ptr<label::Label>>,
    __t_6: Ptr<i16>,
    __t_7: Ptr<u32>,
    __t_8: Ptr<u32>,
    __t_9: Ptr<i16>,
    __t_10: Ptr<i32>,
    __t_11: Ptr<i16>,
    __t_12: Ptr<u32>,
    __t_13: Ptr<u32>,
    __t_14: Ptr<Ptr<label::Label>>,
    __t_15: Ptr<u32>,
    __t_16: Ptr<u32>,
    __t_17: Ptr<Ptr<label::Label>>,
    __t_18: Ptr<u32>,
    __t_19: Ptr<u32>,
    __t_20: Ptr<Ptr<label::Label>>,
) {
    ret.construct(
        __t, __t_2, __t_3, __t_4, __t_5, __t_6, __t_7, __t_8, __t_9, __t_10, __t_11, __t_12, __t_13, __t_14, __t_15,
        __t_16, __t_17, __t_18, __t_19, __t_20,
    );
}

#[inline]
pub unsafe fn make_tuple_u8_label(
    ret: Ptr<TupleI16I32U8>,
    __t: i16,
    __t_2: i16,
    __t_3: Ptr<ZoneVector<u8>>,
    __t_4: Ptr<i32>,
    __t_5: Ptr<Ptr<label::Label>>,
    __t_6: Ptr<Ptr<label::Label>>,
) {
    ret.construct(__t, __t_2, __t_3, __t_4, __t_5, __t_6);
}

#[inline]
pub unsafe fn make_tuple_label_ptr(ret: Ptr<TupleLabelU8>, __t: Ptr<label::Label>, __t_2: Ptr<ZoneVector<u8>>) {
    ret.construct(__t, __t_2);
}

#[inline]
pub unsafe fn forward_as_tuple_u32(
    __t: Ptr<u32>,
    __t_2: Ptr<NodeType>,
    __t_3: Ptr<PropertyConstness>,
    __t_4: Ptr<PropertyKey>,
    __t_5: Ptr<IsArrayLength>,
    __t_6: Ptr<OptionalMapRef>,
) -> TupleU32Ref {
    TupleU32Ref::new(__t, __t_2, __t_3, __t_4, __t_5, __t_6)
}

#[inline]
pub unsafe fn forward_as_tuple_maglev_assembler(
    __t: Ptr<Ptr<MaglevAssembler>>,
    __t_2: Ptr<RegisterSnapshot>,
    __t_3: Ptr<register_x64::Register>,
    __t_4: Ptr<register_x64::Register>,
    __t_5: Ptr<register_x64::Register>,
    __t_6: Ptr<register_x64::Register>,
    __t_7: Ptr<register_x64::Register>,
    __t_8: Ptr<Ptr<HasInPrototypeChain>>,
    __t_9: Ptr<ZoneLabelRef>,
    __t_10: Ptr<ZoneLabelRef>,
) -> TupleMaglevAssemblerMoveRegisterRegister_2 {
    TupleMaglevAssemblerMoveRegisterRegister_2::new(__t, __t_2, __t_3, __t_4, __t_5, __t_6, __t_7, __t_8, __t_9, __t_10)
}

#[inline]
pub unsafe fn eq_instruction_operand(
    __x: Ptr<tuple_2<Ptr<InstructionOperand>, Ptr<InstructionOperand>>>,
    __y: Ptr<tuple_2<Ptr<InstructionOperand>, Ptr<InstructionOperand>>>,
) -> bool {
    __tuple_compare_equal_instruction_operand_2(__x, __y)
}

#[inline]
pub unsafe fn eq_i32(__x: Ptr<TupleI32MaybeAssignedFlag>, __y: Ptr<TupleI32MaybeAssignedFlag>) -> bool {
    __tuple_compare_equal_i32_2_2(__x, __y)
}

#[inline]
pub unsafe fn eq_js_typed_array_ref_ref(
    __x: Ptr<TupleJSTypedArrayRef>,
    __y: Ptr<tuple_2<Ptr<JSTypedArrayRef>, Ptr<ElementsKind>>>,
) -> bool {
    __tuple_compare_equal_js_typed_array_ref_ref_2(__x, __y)
}

#[inline]
pub unsafe fn eq_js_typed_array_ref(__x: Ptr<TupleJSTypedArrayRef>, __y: Ptr<TupleJSTypedArrayRef>) -> bool {
    __tuple_compare_equal_js_typed_array_ref_tuple_2(__x, __y)
}

#[inline]
pub unsafe fn eq_register(__x: Ptr<TupleRegisterNodeType>, __y: Ptr<TupleRegisterNodeType>) -> bool {
    __tuple_compare_equal_register_2(__x, __y)
}

#[inline]
pub unsafe fn eq_assert_condition(
    __x: Ptr<TupleAssertConditionAbortReason>,
    __y: Ptr<TupleAssertConditionAbortReason>,
) -> bool {
    __tuple_compare_equal_assert_condition(__x, __y)
}

#[inline]
pub unsafe fn eq_instance_type(
    __x: Ptr<tuple<CheckType, InstanceType, InstanceType>>,
    __y: Ptr<tuple<CheckType, InstanceType, InstanceType>>,
) -> bool {
    __tuple_compare_equal_check_type_3(__x, __y)
}

#[inline]
pub unsafe fn eq_value_node(__x: Ptr<tuple_3<Ptr<ValueNode>>>, __y: Ptr<tuple_3<Ptr<ValueNode>>>) -> bool {
    __tuple_compare_equal_tuple(__x, __y)
}

// operator<=>

#[inline]
pub unsafe fn cmp_load_op_kind(
    __x: Ptr<TupleLoadOpKindRegisterRepresentation>,
    __y: Ptr<TupleLoadOpKindRegisterRepresentation>,
) -> strong_ordering {
    __tuple_compare_three_way_load_op_kind(__x, __y, integer_sequence_5::<usize> { _empty: 0, _of: PhantomData })
}

#[inline]
pub unsafe fn cmp_value_node(__x: Ptr<tuple_3<Ptr<ValueNode>>>, __y: Ptr<tuple_3<Ptr<ValueNode>>>) -> strong_ordering {
    __tuple_compare_three_way_value_node(__x, __y, integer_sequence_2::<usize> { _empty: 0, _of: PhantomData })
}

impl __tuple_cat<tuple_1<Ptr<bool>>, __integer_sequence_0, __integer_sequence_3> {
    #[inline]
    pub unsafe fn call_object(
        &self,
        mut __t: tuple_1<Ptr<bool>>,
        __t0: Ptr<TupleObjectWord32V>,
    ) -> TupleBoolMoveObjectWord32 {
        forward_as_tuple_with_4_args(get_mut_tuple_ref_2(__t.p()), get_mut_0(__t0), get_mut_1(__t0), get_mut_2_2(__t0))
    }
}

impl __tuple_cat<tuple_1<Ptr<Ptr<MaglevAssembler>>>, __integer_sequence_0, __integer_sequence_9> {
    #[inline]
    pub unsafe fn call(
        &self,
        mut __t: tuple_1<Ptr<Ptr<MaglevAssembler>>>,
        __t0: Ptr<TupleRegisterSnapshotRegisterRegister>,
    ) -> TupleMaglevAssemblerMoveRegisterRegister_2 {
        forward_as_tuple_maglev_assembler(
            get_mut_tuple_ref_2(__t.p()),
            get_register_snapshot_0(__t0),
            get_register_snapshot_1(__t0),
            get_register_snapshot_2(__t0),
            get_register_snapshot_3(__t0),
            get_register_snapshot_4(__t0),
            get_register_snapshot_5(__t0),
            get_register_snapshot_6(__t0),
            get_register_snapshot_7(__t0),
            get_register_snapshot_8(__t0),
        )
    }
}

#[inline]
pub unsafe fn __tuple_cat_select_element_wise_10(
    __src: Ptr<TupleMaglevAssemblerMoveRegisterRegister_2>,
    p2: __integer_sequence_10,
) -> TupleMaglevAssemblerRegisterRegister_2 {
    TupleMaglevAssemblerRegisterRegister_2::new(
        *get_maglev_assembler_move_0(__src),
        *get_maglev_assembler_move_1(__src),
        *get_register_snapshot::<2, register_x64::Register, 16>(__src),
        *get_register_snapshot::<3, register_x64::Register, 24>(__src),
        *get_register_snapshot::<4, register_x64::Register, 32>(__src),
        *get_register_snapshot::<5, register_x64::Register, 40>(__src),
        *get_register_snapshot::<6, register_x64::Register, 48>(__src),
        *get_register_snapshot::<7, Ptr<HasInPrototypeChain>, 56>(__src),
        *get_register_snapshot::<8, ZoneLabelRef, 64>(__src),
        *get_register_snapshot::<9, ZoneLabelRef, 72>(__src),
    )
}

#[inline]
pub unsafe fn __tuple_cat_select_element_wise_4(
    __src: Ptr<
        tuple_4<
            Ptr<Ptr<MaglevAssembler>>,
            Ptr<RegisterSnapshot>,
            Ptr<MapCompare>,
            Ptr<Ptr<CheckMapsWithMigrationAndDeopt>>,
        >,
    >,
    p2: __integer_sequence_4,
) -> tuple_4<Ptr<MaglevAssembler>, RegisterSnapshot, MapCompare, Ptr<CheckMapsWithMigrationAndDeopt>> {
    tuple_4::with_4_values_0_move(
        *get_0_tuple_2(__src),
        *get_1_tuple_2(__src),
        get_2_tuple_2(__src),
        *get_3_tuple_2(__src),
    )
}

#[inline]
pub unsafe fn __tuple_cat_select_element_wise_5(
    __src: Ptr<TupleMaglevAssemblerMoveCheckMapsWithMigration>,
    p2: __integer_sequence_5,
) -> TupleMaglevAssemblerCheckMapsWithMigration {
    TupleMaglevAssemblerCheckMapsWithMigration::with_5_values_0_maglev_assembler(
        *get_0_move(__src),
        *get_1_move(__src),
        *get_2_move(__src),
        get_3_move(__src),
        *get_4_2(__src),
    )
}

#[inline]
pub unsafe fn tuple_cat(
    __t0: Ptr<tuple_1<Ptr<MaglevAssembler>>>,
    __tpls: Ptr<TupleRegisterSnapshotRegisterRegister>,
) -> TupleMaglevAssemblerRegisterRegister_2 {
    __tuple_cat_select_element_wise_10(
        Ptr::to(
            &mut Ptr::to(&mut rt::zeroed!(__tuple_cat<tuple_0, __integer_sequence, __integer_sequence_0>))
                .call_tuple::<_, TupleMaglevAssemblerMoveRegisterRegister_2, __integer_sequence_9>(
                rt::zeroed!(tuple_0),
                __t0,
                __tpls,
            ),
        ),
        rt::zeroed!(__integer_sequence_10),
    )
}

#[inline]
pub unsafe fn tuple_cat_2(
    __t0: Ptr<tuple_1<Ptr<MaglevAssembler>>>,
    __tpls: Ptr<tuple<RegisterSnapshot, MapCompare, Ptr<CheckMapsWithMigrationAndDeopt>>>,
) -> tuple_4<Ptr<MaglevAssembler>, RegisterSnapshot, MapCompare, Ptr<CheckMapsWithMigrationAndDeopt>> {
    __tuple_cat_select_element_wise_4(
        Ptr::to(
            &mut Ptr::to(&mut rt::zeroed!(__tuple_cat<tuple_0, __integer_sequence, __integer_sequence_0>))
                .call_tuple::<_, tuple_4<
                Ptr<Ptr<MaglevAssembler>>,
                Ptr<RegisterSnapshot>,
                Ptr<MapCompare>,
                Ptr<Ptr<CheckMapsWithMigrationAndDeopt>>,
            >, __integer_sequence_3>(rt::zeroed!(tuple_0), __t0, __tpls),
        ),
        rt::zeroed!(__integer_sequence_4),
    )
}

#[inline]
pub unsafe fn tuple_cat_3(
    __t0: Ptr<tuple_1<Ptr<MaglevAssembler>>>,
    __tpls: Ptr<tuple_4<RegisterSnapshot, ZoneLabelRef, MapCompare, Ptr<CheckMapsWithMigration>>>,
) -> TupleMaglevAssemblerCheckMapsWithMigration {
    __tuple_cat_select_element_wise_5(
        Ptr::to(
            &mut Ptr::to(&mut rt::zeroed!(__tuple_cat<tuple_0, __integer_sequence, __integer_sequence_0>))
                .call_tuple::<_, TupleMaglevAssemblerMoveCheckMapsWithMigration, __integer_sequence_4>(
                rt::zeroed!(tuple_0),
                __t0,
                __tpls,
            ),
        ),
        rt::zeroed!(__integer_sequence_5),
    )
}

#[inline]
pub unsafe fn __apply_tuple_impl_2_map_ref(
    __f: Ptr<DerefClosure<Ptr<MapRef>, Ptr<OptionalObjectRef>>>,
    __t: Ptr<tuple_2<Ptr<MapRef>, Ptr<OptionalObjectRef>>>,
    p3: integer_sequence_2<usize>,
) -> tuple_2<Ptr<MapRef>, Ptr<OptionalObjectRef>> {
    __invoke_deref_closure(__f, *get_copy_ptr_0(__t), *get_copy_ptr_1(__t))
}

#[inline]
pub unsafe fn __apply_tuple_impl_2_block(
    __f: Ptr<DerefClosureBlock>,
    __t: Ptr<TupleBlockTreeConstIterator>,
    p3: integer_sequence_2<usize>,
) -> tuple_2<Ptr<Ptr<Block>>, Ptr<Ptr<Block>>> {
    __invoke_deref_closure(__f, get_copy_block_tree_const_iterator_0(__t), *get_copy_block_tree_const_iterator_1(__t))
}

#[inline]
pub unsafe fn __apply_tuple_impl_try_cse_closure(
    __f: Ptr<TryCSEClosure<Float64ToSilencedFloat64>>,
    __t: tuple_0,
    p3: integer_sequence<usize>,
) -> Ptr<Float64ToSilencedFloat64> {
    __invoke_try_cse_closure_try_cse_closure(__f)
}

#[inline]
pub unsafe fn __apply_tuple_impl_2_bytecode_operand_names_operand(
    ret: Ptr<TupleLabelU8>,
    __f: Ptr<GetArgumentValuesAsTupleClosure<BytecodeOperandsCheckBitInTable>>,
    __t: Ptr<
        TupleBytecodeOperandNamesOperandIntegralConstant<
            integral_constant<BytecodeOperandNamesOperandCheckBitInTable>,
            integral_constant<BytecodeOperandNamesOperandCheckBitInTable>,
        >,
    >,
    p3: integer_sequence_2<usize>,
) {
    __invoke_get_argument_values_as_tuple_closure(
        ret,
        __f,
        *get_copy_bytecode_operand_names_operand_0(__t),
        *get_copy_bytecode_operand_names_operand_1(__t),
    );
}

#[inline]
pub unsafe fn __apply_tuple_impl_4_get_argument_values_as_tuple_closure(
    __f: Ptr<GetArgumentValuesAsTupleClosure<BytecodeOperandsCheckNotCharacterAfterMinusAnd>>,
    __t: Ptr<TupleBytecodeOperandNamesOperandBytecodeOperandNamesOperandOnNotEqual>,
    p3: integer_sequence_4<usize>,
) -> tuple_4<u16, u16, u16, Ptr<label::Label>> {
    __invoke_get_argument_values_as_tuple_closure_bytecode_operand_names_operand(
        __f,
        *get_copy_bytecode_operand_names_operand(__t),
        *crate::lib::tuple::get_copy_bytecode_operand_names_operand_bytecode_operand_names_operand_tuple::<1>(__t),
        *crate::lib::tuple::get_copy_bytecode_operand_names_operand_bytecode_operand_names_operand_tuple::<2>(__t),
        *crate::lib::tuple::get_copy_bytecode_operand_names_operand_bytecode_operand_names_operand_tuple::<3>(__t),
    )
}

#[inline]
pub unsafe fn __apply_tuple_impl_6(
    ret: Ptr<TupleI16I32U8>,
    __f: Ptr<GetArgumentValuesAsTupleClosure<BytecodeOperandsSkipUntilBitInTable>>,
    __t: Ptr<TupleBytecodeOperandNamesOperandBytecodeOperandNamesOperandTable>,
    p3: integer_sequence_6,
) {
    __invoke_get_argument_values_as_tuple_closure_get_argument_values_as_tuple_closure(
        ret,
        __f,
        *get_copy_bytecode_operand_names_operand_0_bytecode_operand_names_operand_2(__t),
        *get_copy_bytecode_operand_names_operand_bytecode_operand_names_operand_4::<1, _>(__t),
        *get_copy_bytecode_operand_names_operand_bytecode_operand_names_operand_4::<2, _>(__t),
        *get_copy_bytecode_operand_names_operand_bytecode_operand_names_operand_4::<3, _>(__t),
        *get_copy_bytecode_operand_names_operand_bytecode_operand_names_operand_4::<4, _>(__t),
        *get_copy_bytecode_operand_names_operand_bytecode_operand_names_operand_4::<5, _>(__t),
    );
}

#[inline]
pub unsafe fn __apply_tuple_impl_6_2(
    __f: Ptr<GetArgumentValuesAsTupleClosure<BytecodeOperandsSkipUntilChar>>,
    __t: Ptr<TupleBytecodeOperandNamesOperandBytecodeOperandNamesOperandCharacter>,
    p3: integer_sequence_6,
) -> TupleI16I32U16_2 {
    __invoke_get_argument_values_as_tuple_closure_get_argument_values_as_tuple_closure_2(
        __f,
        *get_copy_bytecode_operand_names_operand_0_bytecode_operand_names_operand_2(__t),
        *get_copy_bytecode_operand_names_operand_bytecode_operand_names_operand_4::<1, _>(__t),
        *get_copy_bytecode_operand_names_operand_bytecode_operand_names_operand_4::<2, _>(__t),
        *get_copy_bytecode_operand_names_operand_bytecode_operand_names_operand_4::<3, _>(__t),
        *get_copy_bytecode_operand_names_operand_bytecode_operand_names_operand_4::<4, _>(__t),
        *get_copy_bytecode_operand_names_operand_bytecode_operand_names_operand_4::<5, _>(__t),
    )
}

#[inline]
pub unsafe fn __apply_tuple_impl_7(
    ret: Ptr<TupleI16U8>,
    __f: Ptr<GetArgumentValuesAsTupleClosure<BytecodeOperandsSkipUntilGtOrNotBitInTable>>,
    __t: Ptr<TupleBytecodeOperandNamesOperandCpOffsetTable>,
    p3: integer_sequence_7<usize>,
) {
    __invoke_get_argument_values_as_tuple_closure_bytecode_operand_names_operand_bytecode_operand_names_operand(
        ret,
        __f,
        *get_copy_bytecode_operand_names_operand_0_bytecode_operand_names_operand(__t),
        *get_copy_bytecode_operand_names_operand_bytecode_operand_names_operand_3::<1, _>(__t),
        *get_copy_bytecode_operand_names_operand_bytecode_operand_names_operand_3::<2, _>(__t),
        *get_copy_bytecode_operand_names_operand_bytecode_operand_names_operand_3::<3, _>(__t),
        *get_copy_bytecode_operand_names_operand_bytecode_operand_names_operand_3::<4, _>(__t),
        *get_copy_bytecode_operand_names_operand_bytecode_operand_names_operand_3::<5, _>(__t),
        *get_copy_bytecode_operand_names_operand_bytecode_operand_names_operand_3::<6, _>(__t),
    );
}

#[inline]
pub unsafe fn __apply_tuple_impl_20(
    ret: Ptr<TupleI32<i16, ZoneVector<u8>, Ptr<label::Label>>>,
    __f: Ptr<GetArgumentValuesAsTupleClosure<BytecodeOperandsSkipUntilOneOfMasked3>>,
    __t: Ptr<TupleBytecodeOperandNamesOperandBytecodeOperandNamesOperandIntegralConstantIntegralConstant>,
    p3: integer_sequence_20,
) {
    __invoke_get_argument_values_as_tuple_closure_bytecode_operand_names_operand_bytecode_operand_names_operand_2(
        ret,
        __f,
        *get_copy_bytecode_operand_names_operand_bytecode_operand_names_operand(__t),
        *crate::lib::tuple::get_copy_bytecode_operand_names_operand_bytecode_operand_names_operand::<1>(__t),
        *crate::lib::tuple::get_copy_bytecode_operand_names_operand_bytecode_operand_names_operand::<2>(__t),
        *crate::lib::tuple::get_copy_bytecode_operand_names_operand_bytecode_operand_names_operand::<3>(__t),
        *crate::lib::tuple::get_copy_bytecode_operand_names_operand_bytecode_operand_names_operand::<4>(__t),
        *crate::lib::tuple::get_copy_bytecode_operand_names_operand_bytecode_operand_names_operand::<5>(__t),
        *crate::lib::tuple::get_copy_bytecode_operand_names_operand_bytecode_operand_names_operand::<6>(__t),
        *crate::lib::tuple::get_copy_bytecode_operand_names_operand_bytecode_operand_names_operand::<7>(__t),
        *crate::lib::tuple::get_copy_bytecode_operand_names_operand_bytecode_operand_names_operand::<8>(__t),
        *crate::lib::tuple::get_copy_bytecode_operand_names_operand_bytecode_operand_names_operand::<9>(__t),
        *crate::lib::tuple::get_copy_bytecode_operand_names_operand_bytecode_operand_names_operand::<10>(__t),
        *crate::lib::tuple::get_copy_bytecode_operand_names_operand_bytecode_operand_names_operand::<11>(__t),
        *crate::lib::tuple::get_copy_bytecode_operand_names_operand_bytecode_operand_names_operand::<12>(__t),
        *crate::lib::tuple::get_copy_bytecode_operand_names_operand_bytecode_operand_names_operand::<13>(__t),
        *crate::lib::tuple::get_copy_bytecode_operand_names_operand_bytecode_operand_names_operand::<14>(__t),
        *crate::lib::tuple::get_copy_bytecode_operand_names_operand_bytecode_operand_names_operand::<15>(__t),
        *crate::lib::tuple::get_copy_bytecode_operand_names_operand_bytecode_operand_names_operand::<16>(__t),
        *crate::lib::tuple::get_copy_bytecode_operand_names_operand_bytecode_operand_names_operand::<17>(__t),
        *crate::lib::tuple::get_copy_bytecode_operand_names_operand_bytecode_operand_names_operand::<18>(__t),
        *crate::lib::tuple::get_copy_bytecode_operand_names_operand_bytecode_operand_names_operand::<19>(__t),
    );
}

#[inline]
pub unsafe fn __apply_tuple_impl_12(
    __f: Ptr<GetArgumentValuesAsTupleClosure<BytecodeOperandsSkipUntilOneOfMasked>>,
    __t: Ptr<TupleBytecodeOperandNamesOperandBytecodeOperandNamesOperandIntegralConstant>,
    p3: integer_sequence_12,
) -> TupleI16U32Label {
    __invoke_get_argument_values_as_tuple_closure_bytecode_operand_names_operand_get_argument_values_as_tuple_closure(
        __f,
        *get_copy_bytecode_operand_names_operand_bytecode_operand_names_operand_tuple(__t),
        *get_copy_bytecode_operand_names_operand_bytecode_operand_names_operand_2::<1>(__t),
        *get_copy_bytecode_operand_names_operand_bytecode_operand_names_operand_2::<2>(__t),
        *get_copy_bytecode_operand_names_operand_bytecode_operand_names_operand_2::<3>(__t),
        *get_copy_bytecode_operand_names_operand_bytecode_operand_names_operand_2::<4>(__t),
        *get_copy_bytecode_operand_names_operand_bytecode_operand_names_operand_2::<5>(__t),
        *get_copy_bytecode_operand_names_operand_bytecode_operand_names_operand_2::<6>(__t),
        *get_copy_bytecode_operand_names_operand_bytecode_operand_names_operand_2::<7>(__t),
        *get_copy_bytecode_operand_names_operand_bytecode_operand_names_operand_2::<8>(__t),
        *get_copy_bytecode_operand_names_operand_bytecode_operand_names_operand_2::<9>(__t),
        *get_copy_bytecode_operand_names_operand_bytecode_operand_names_operand_2::<10>(__t),
        *get_copy_bytecode_operand_names_operand_bytecode_operand_names_operand_2::<11>(__t),
    )
}

#[inline]
pub unsafe fn __apply_tuple_impl_10(
    __f: Option<
        unsafe fn(*mut MaglevAssembler, RegisterSnapshot, u8, u8, u8, u8, u8, *mut HasInPrototypeChain, usize, usize),
    >,
    __t: Ptr<TupleMaglevAssemblerRegisterRegister_2>,
    p3: integer_sequence_10<usize>,
) {
    __invoke_fn_zone_label_ref_2(
        __f,
        *get_maglev_assembler_0(__t),
        *get_maglev_assembler_1(__t),
        *get_maglev_assembler_2(__t),
        *get_maglev_assembler_3(__t),
        *get_maglev_assembler_4(__t),
        *get_maglev_assembler_5(__t),
        *get_maglev_assembler_6(__t),
        *get_maglev_assembler_7(__t),
        *get_maglev_assembler_8(__t),
        *get_maglev_assembler_9(__t),
    );
}

#[inline]
pub unsafe fn __apply_tuple_impl_4_fn(
    __f: Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, MapCompare, *mut CheckMapsWithMigrationAndDeopt)>,
    __t: Ptr<tuple_4<Ptr<MaglevAssembler>, RegisterSnapshot, MapCompare, Ptr<CheckMapsWithMigrationAndDeopt>>>,
    p3: integer_sequence_4<usize>,
) {
    __invoke_fn_check_maps_with_migration_and_deopt(
        __f,
        *get_0_tuple(__t),
        *get_1_tuple(__t),
        get_2_tuple(__t),
        *get_3_tuple(__t),
    );
}

#[inline]
pub unsafe fn __apply_tuple_impl_5(
    __f: Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, usize, MapCompare, *mut CheckMapsWithMigration)>,
    __t: Ptr<TupleMaglevAssemblerCheckMapsWithMigration>,
    p3: integer_sequence_5<usize>,
) {
    __invoke_fn_zone_label_ref_move(__f, *get_0_4(__t), *get_1_4(__t), *get_2_3(__t), get_3(__t), *get_4(__t));
}

#[inline]
pub unsafe fn apply_map_ref(
    __f: Ptr<DerefClosure<Ptr<MapRef>, Ptr<OptionalObjectRef>>>,
    __t: Ptr<tuple_2<Ptr<MapRef>, Ptr<OptionalObjectRef>>>,
) -> tuple_2<Ptr<MapRef>, Ptr<OptionalObjectRef>> {
    __apply_tuple_impl_2_map_ref(__f, __t, rt::zeroed!(integer_sequence_2<usize>))
}

#[inline]
pub unsafe fn apply_block(
    __f: Ptr<DerefClosureBlock>,
    __t: Ptr<TupleBlockTreeConstIterator>,
) -> tuple_2<Ptr<Ptr<Block>>, Ptr<Ptr<Block>>> {
    __apply_tuple_impl_2_block(__f, __t, rt::zeroed!(integer_sequence_2<usize>))
}

#[inline]
pub unsafe fn apply_tuple(
    __f: Ptr<TryCSEClosure<Float64ToSilencedFloat64>>,
    __t: tuple_0,
) -> Ptr<Float64ToSilencedFloat64> {
    __apply_tuple_impl_try_cse_closure(__f, __t, rt::zeroed!(integer_sequence<usize>))
}

#[inline]
pub unsafe fn apply_bytecode_operand_names_operand(
    ret: Ptr<TupleLabelU8>,
    __f: Ptr<GetArgumentValuesAsTupleClosure<BytecodeOperandsCheckBitInTable>>,
    __t: Ptr<
        TupleBytecodeOperandNamesOperandIntegralConstant<
            integral_constant<BytecodeOperandNamesOperandCheckBitInTable>,
            integral_constant<BytecodeOperandNamesOperandCheckBitInTable>,
        >,
    >,
) {
    __apply_tuple_impl_2_bytecode_operand_names_operand(ret, __f, __t, rt::zeroed!(integer_sequence_2<usize>));
}

#[inline]
pub unsafe fn apply_bytecode_operand_names_operand_2(
    ret: Ptr<TupleI16I32U8>,
    __f: Ptr<GetArgumentValuesAsTupleClosure<BytecodeOperandsSkipUntilBitInTable>>,
    __t: Ptr<TupleBytecodeOperandNamesOperandBytecodeOperandNamesOperandTable>,
) {
    __apply_tuple_impl_6(ret, __f, __t, rt::zeroed!(integer_sequence_6));
}

#[inline]
pub unsafe fn apply_bytecode_operand_names_operand_3(
    ret: Ptr<TupleI16U8>,
    __f: Ptr<GetArgumentValuesAsTupleClosure<BytecodeOperandsSkipUntilGtOrNotBitInTable>>,
    __t: Ptr<TupleBytecodeOperandNamesOperandCpOffsetTable>,
) {
    __apply_tuple_impl_7(ret, __f, __t, rt::zeroed!(integer_sequence_7<usize>));
}

#[inline]
pub unsafe fn apply_bytecode_operand_names_operand_4(
    ret: Ptr<TupleI32<i16, ZoneVector<u8>, Ptr<label::Label>>>,
    __f: Ptr<GetArgumentValuesAsTupleClosure<BytecodeOperandsSkipUntilOneOfMasked3>>,
    __t: Ptr<TupleBytecodeOperandNamesOperandBytecodeOperandNamesOperandIntegralConstantIntegralConstant>,
) {
    __apply_tuple_impl_20(ret, __f, __t, rt::zeroed!(integer_sequence_20));
}

#[inline]
pub unsafe fn apply_maglev_assembler(
    __f: Option<
        unsafe fn(*mut MaglevAssembler, RegisterSnapshot, u8, u8, u8, u8, u8, *mut HasInPrototypeChain, usize, usize),
    >,
    __t: Ptr<TupleMaglevAssemblerRegisterRegister_2>,
) {
    __apply_tuple_impl_10(__f, __t, rt::zeroed!(integer_sequence_10<usize>));
}

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/src/copies/lib/tuple.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
