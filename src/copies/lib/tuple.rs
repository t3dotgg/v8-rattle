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

use crate::lib::compare::{
    Closure, CmpUnspecifiedParam, SYNTH_THREE_WAY_STATIC, eq_strong_ordering_2, eq_weak_ordering, strong_ordering,
    weak_ordering,
};
use crate::lib::memory::shared_ptr;
use crate::lib::optional::{OptionalOperationStateLiveness, optional};
use crate::lib::ranges::transform_view;
use crate::lib::tree::TreeConstIteratorBlock;
use crate::lib::tuple::{
    TupleBlockIndex, TupleBoolI32, TupleBoolNativeModule, TupleBoolRef,
    TupleBytecodeOperandNamesOperandBytecodeOperandNamesOperandIntegralConstantBytecodeOperandNamesOperand,
    TupleBytecodeOperandNamesOperandBytecodeOperandNamesOperandIntegralConstantBytecodeOperandNamesOperandIntegralConstant,
    TupleBytecodeOperandNamesOperandBytecodeOperandNamesOperandIntegralConstantTable,
    TupleBytecodeOperandNamesOperandTable, TupleBytecodeOperandNamesOperandTable_2, TupleBytecodeOperandNamesOperand_2,
    TupleCatBool0_1, TupleCatMaglevAssembler1_2, TupleCatTuple0, TupleI16I32Str, TupleI16I32U16_2, TupleI16I32U8,
    TupleI16I32U8_2, TupleI16U32Label, TupleI16U8, TupleI32ByteArrayI32, TupleI32U32I32_3, TupleI32Void,
    TupleImplBoolI32, TupleImplI16I32U8, TupleImplI16I32U8_2, TupleImplI16U8, TupleImplIntegerSequence,
    TupleImplLoopLabel, TupleImplMapCompare, TupleImplRegisterRegisterRegisterSnapshot,
    TupleImplRegisterSnapshotIntegerSequence, TupleImplRegisterUsizeDeoptFrame, TupleImplType, TupleImplU8ZoneVector,
    TupleImplWord32ConstOrV, TupleImplWord64ConstOrV, TupleInputMoveI32Input, TupleInstanceTypeCheckType,
    TupleInstanceTypeCheckType_2, TupleInstanceTypeRef, TupleLeafByteArray2, TupleLeafFeedbackVectorHandleMove6,
    TupleLeafI32IotaViewTransformViewMove7, TupleLeafObjectV0, TupleLeafU8Optional3, TupleLeafU8ZoneVector1,
    TupleLeafU8ZoneVector2, TupleLeafU8ZoneVector3, TupleLoopLabel, TupleMapCompare,
    TupleMemoryRepresentationAtomicMemoryOrder, TupleMemoryRepresentationI32, TupleNodeType, TupleNodeTypeRef,
    TupleObjectVMoveWord32, TupleOpIndex, TupleRegisterDeoptFrame, TupleRegisterRegisterRegister,
    TupleRegisterSnapshotCheckMapsWithMigrationAndDeopt, TupleRegisterSnapshotMapCompare,
    TupleRegisterSnapshotMoveCheckMapsWithMigrationAndDeopt, TupleRegisterSnapshotMoveMapCompare,
    TupleRegisterSnapshotMoveRegisterRegister, TupleRegisterSnapshotRegisterMaglevAssembler, TupleType,
    TupleU8ZoneVector, TupleWeakHomomorphicFixedArrayRefCheckType, TupleWeakHomomorphicFixedArrayRefMove,
    TupleWord32ConstOrV, TupleWord32VObject, TupleWord64ConstOrV, TupleZoneLabelRefMapCompare, __forward_args,
    __swallow, __tuple_compare_equal, __tuple_compare_equal_assert_condition_assert_condition,
    __tuple_compare_equal_assert_condition_assert_condition_2, __tuple_compare_equal_tuple, __tuple_impl, __tuple_leaf,
    forward_as_tuple_7, get_0, get_0_3, get_0_tuple_ref, get_0_tuple_ref_2, get_1_2, get_1_tuple_ref,
    get_1_tuple_ref_2, get_2_2, get_move_0_4, get_move_0_move, get_move_0_tuple_move, get_move_0_tuple_move_2,
    get_move_0_tuple_move_3, get_move_1_5, get_move_1_move, get_move_1_tuple_move, get_move_1_tuple_move_2,
    get_move_2_4, get_move_2_move, get_move_2_tuple_move, get_move_2_tuple_move_2, get_move_3, get_move_3_move,
    get_move_3_tuple_move, get_move_3_tuple_move_2, get_move_4, get_move_4_move, get_t, get_t_0, get_t_0_2, get_t_0_3,
    get_t_0_4, get_t_0_8, get_t_0_9, get_t_0_bytecode_operand_names_operand, get_t_0_tuple, get_t_0_tuple_2,
    get_t_0_tuple_3, get_t_1, get_t_1_2, get_t_1_3, get_t_1_7, get_t_1_move_move_tuple, get_t_1_tuple, get_t_1_tuple_2,
    get_t_1_tuple_3, get_t_2, get_t_2_2, get_t_2_3, get_t_2_4, get_t_2_8, get_t_2_move_tuple, get_t_2_tuple, get_t_3,
    get_t_3_2, get_t_3_move, get_t_3_tuple_2, get_t_4, get_t_4_tuple, get_t_5,
    get_t_bytecode_operand_names_operand_integral_constant_bytecode_operand_names_operand_integral_constant,
    get_t_bytecode_operand_names_operand_integral_constant_bytecode_operand_names_operand_integral_constant_2,
    get_t_bytecode_operand_names_operand_integral_constant_bytecode_operand_names_operand_integral_constant_3,
    get_t_bytecode_operand_names_operand_integral_constant_bytecode_operand_names_operand_integral_constant_tuple,
    tuple, tuple_2, tuple_5,
};
use crate::lib::type_traits::{
    TypeListBool, __invoke_13, __invoke_bytecode_operand_names_operand_2,
    __invoke_bytecode_operand_names_operand_bytecode_operand_names_operand_2, __invoke_move_6, __type_list,
    integral_constant,
};
use crate::lib::utility::{
    IntegerSequence0, IntegerSequence0_1, IntegerSequence0_2, IntegerSequence0_2_2, IntegerSequence0_2_3,
    IntegerSequenceUsize, PairOperationStateLiveness, integer_sequence, integer_sequence_2, integer_sequence_3, pair,
};
use crate::lib::vector::{VectorValueTypeAllocator, VectorWasmCodePtrAllocator, VectorWasmType, VectorWellKnownImport};
use crate::src::base::iterator::TupleIteratorDerefClosure;
use crate::src::base::small_vector::SmallVectorWord32;
use crate::src::builtins::builtins_math_xsum::XsumResult;
use crate::src::codegen::bailout_reason::AbortReason;
use crate::src::codegen::label::Label;
use crate::src::codegen::source_position::SourcePosition;
use crate::src::codegen::x64::register_x64;
use crate::src::common::globals::{MaybeAssignedFlag, NO_SOURCE_POSITION, TypedArrayAccessMode};
use crate::src::common::operation::Operation;
use crate::src::compiler::{heap_refs, node};
use crate::src::compiler::backend::instruction::InstructionOperand;
use crate::src::compiler::heap_refs::{
    HeapObjectRef, InternalizedStringRef, JSTypedArrayRef, MapRef, NameRef, OptionalRef, WeakHomomorphicFixedArrayRef,
    eq_object_ref,
};
use crate::src::compiler::node::{Control, Effect};
use crate::src::compiler::turboshaft::assembler::{
    Label_2, LoopLabel, ScopedVarDataViewLoweringReducerWord64VariableReducer,
    VarDataViewLoweringReducerWord64VariableReducer,
};
use crate::src::compiler::turboshaft::dead_code_elimination_reducer::OperationStateLiveness;
use crate::src::compiler::turboshaft::graph::Block;
use crate::src::compiler::turboshaft::index::{BlockIndex, ConstOrVWord32, ConstOrVWord64, OpIndex, V, WordWithBits};
use crate::src::compiler::turboshaft::operations::LoadOpKind;
use crate::src::compiler::turboshaft::representations::{MemoryRepresentation, RegisterRepresentation};
use crate::src::compiler::turboshaft::sidetable::{FixedOpIndexSidetable, SparseOpIndexSideTable};
use crate::src::compiler::turboshaft::types::Type;
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::copies::lib::type_traits::{
    __invoke, __invoke_2,
    __invoke_bytecode_operand_names_operand_bytecode_operand_names_operand_bytecode_operand_names_operand,
    __invoke_bytecode_operand_names_operand_bytecode_operand_names_operand_get_argument_values_as_tuple_closure,
    __invoke_bytecode_operand_names_operand_get_argument_values_as_tuple_closure, __invoke_for_each_operand_closure,
    __invoke_hash_node_closure, __invoke_register_snapshot_fn, __invoke_register_snapshot_maglev_assembler,
    __invoke_register_snapshot_register_register,
};
use crate::src::copies::lib::utility::{
    IntegerSequence0_1_2, IntegerSequence0_1_2_2, IntegerSequence0_1_2_3, IntegerSequence0_1_2_6,
    IntegerSequence0_1_2_7, IntegerSequenceUsize1, IntegerSequenceUsize1_6, IntegerSequenceUsize1_6_3,
};
use crate::src::deoptimizer::deoptimize_reason::DeoptimizeReason;
use crate::src::handles::handles::Handle;
use crate::src::interpreter::bytecode_flags_and_tokens::LiteralFlag;
use crate::src::interpreter::bytecode_generator::SlotKind;
use crate::src::interpreter::bytecode_register::Register;
use crate::src::maglev::maglev_assembler::{MaglevAssembler, MapCompare, ZoneLabelRef};
use crate::src::maglev::maglev_cse::HashNodeClosure;
use crate::src::maglev::maglev_ir::{
    AssertCondition, BuiltinStringPrototypeCharCodeOrCodePointAtMode, CheckMapsWithMigration,
    CheckMapsWithMigrationAndDeopt, CheckType, ConstructWithSpreadArgsNoSpreadClosure, DeoptFrame,
    Float64Ieee754BinaryIeee754Function, Float64Ieee754UnaryIeee754Function, Float64RoundKind,
    Float64ToSilencedFloat64, HandleNoHeapWritesInterrupt, HasInPrototypeChain, Input, IsArrayLength, LoadType,
    NewConsString, Node, NumberConversionMode, PropertyKey, RegisterSnapshot, StringEqualInputMode,
    ThrowReferenceErrorIfTdzHole, ValueNode,
};
use crate::src::maglev::maglev_node_type::NodeType;
use crate::src::maglev::maglev_post_hoc_optimizations_processors::{
    CommonSubexpressionEliminationProcessorTryCSEClosure,
    CommonSubexpressionEliminationProcessorTryCSEClosureNewConsString,
};
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::feedback_vector::FeedbackVector;
use crate::src::objects::fixed_primitive_array::ByteArray;
use crate::src::objects::instance_type::InstanceType;
use crate::src::objects::objects::{Object, ObjectConversion};
use crate::src::objects::property_details::PropertyConstness;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::TaggedTaggedIndex;
use crate::src::regexp::regexp_bytecodes::{
    BytecodeOperandNamesOperandCheckBitInTable, BytecodeOperandNamesOperandPushBacktrack,
    BytecodeOperandNamesOperandSkipUntilBitInTable, BytecodeOperandNamesOperandSkipUntilChar,
    BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable,
    BytecodeOperandsBaseForEachOperandClosurePushBacktrackForEachOperandOfTypeClosure, BytecodeOperandsCheckBitInTable,
    BytecodeOperandsSkipUntilBitInTable, BytecodeOperandsSkipUntilChar, BytecodeOperandsSkipUntilGtOrNotBitInTable,
    BytecodeOperandsSkipUntilOneOfMasked, BytecodeOperandsSkipUntilOneOfMasked3,
};
use crate::src::regexp::regexp_code_generator::GetArgumentValuesAsTupleClosure;
use crate::src::sandbox::trusted_pointer_tag::TrustedPointerTag;
use crate::src::utils::boxed_float::Float64;
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::zone::zone_compact_set::{ZoneCompactSet, eq};
use crate::src::zone::zone_containers::ZoneVector;

#[inline]
pub unsafe fn __tuple_compare_equal_operation(__x: *const tuple<Operation>, __y: *const tuple<Operation>) -> bool {
    __tuple_compare_equal::<*const tuple<Operation>, *const tuple<Operation>>(__x, __y)
        && *get_t::<Operation>(__x) == *get_t::<Operation>(__y)
}

#[inline]
pub unsafe fn __tuple_compare_equal_operation_2(
    __x: *const tuple<Operation>,
    __y: *const tuple<*const Operation>,
) -> bool {
    __tuple_compare_equal::<*const tuple<Operation>, *const tuple<*const Operation>>(__x, __y)
        && *get_t::<Operation>(__x) == *get_t_0::<*const Operation>(__y)
}

#[inline]
pub unsafe fn __tuple_compare_equal_bool_move_tuple(__x: *const tuple<bool>, __y: *const tuple<*mut bool>) -> bool {
    __tuple_compare_equal::<*const tuple<bool>, *const tuple<*mut bool>>(__x, __y)
        && *get_t::<bool>(__x) == *get_t_0::<*mut bool>(__y)
}

#[inline]
pub unsafe fn __tuple_compare_equal_bool_tuple(__x: *const tuple<bool>, __y: *const tuple<bool>) -> bool {
    __tuple_compare_equal::<*const tuple<bool>, *const tuple<bool>>(__x, __y)
        && *get_t::<bool>(__x) == *get_t::<bool>(__y)
}

#[inline]
pub unsafe fn __tuple_compare_equal_bool_tuple_2(__x: *const tuple<bool>, __y: *const tuple<*const bool>) -> bool {
    __tuple_compare_equal::<*const tuple<bool>, *const tuple<*const bool>>(__x, __y)
        && *get_t::<bool>(__x) == *get_t_0::<*const bool>(__y)
}

#[inline]
pub unsafe fn __tuple_compare_equal_instruction_operand_1(
    __x: *const tuple_2<*const InstructionOperand, *const InstructionOperand>,
    __y: *const tuple_2<*const InstructionOperand, *const InstructionOperand>,
) -> bool {
    __tuple_compare_equal::<
        *const tuple_2<*const InstructionOperand, *const InstructionOperand>,
        *const tuple_2<*const InstructionOperand, *const InstructionOperand>,
    >(__x, __y)
        && InstructionOperand::eq(
            get_t_0_tuple_3::<*const InstructionOperand, *const InstructionOperand>(__x),
            get_t_0_tuple_3::<*const InstructionOperand, *const InstructionOperand>(__y),
        )
}

#[inline]
pub unsafe fn __tuple_compare_equal_i32_1(
    __x: *const tuple_2<i32, DeoptimizeReason>,
    __y: *const tuple_2<*const i32, *const DeoptimizeReason>,
) -> bool {
    __tuple_compare_equal::<*const tuple_2<i32, DeoptimizeReason>, *const tuple_2<*const i32, *const DeoptimizeReason>>(
        __x, __y,
    ) && *get_t_0_tuple_2::<i32, DeoptimizeReason>(__x) == *get_t_0_tuple_3::<*const i32, *const DeoptimizeReason>(__y)
}

#[inline]
pub unsafe fn __tuple_compare_equal_i32_1_2(__x: *const TupleNodeType, __y: *const TupleNodeType) -> bool {
    __tuple_compare_equal::<*const TupleNodeType, *const TupleNodeType>(__x, __y)
        && *get_t_0_4::<i32, NodeType, PropertyConstness, PropertyKey, IsArrayLength, OptionalRef<MapRef>>(__x)
            == *get_t_0_4::<i32, NodeType, PropertyConstness, PropertyKey, IsArrayLength, OptionalRef<MapRef>>(__y)
}

#[inline]
pub unsafe fn __tuple_compare_equal_u32(__x: *const TupleNodeType, __y: *const TupleNodeTypeRef) -> bool {
    __tuple_compare_equal::<*const TupleNodeType, *const TupleNodeTypeRef>(__x, __y)
        && *get_t_0_4::<i32, NodeType, PropertyConstness, PropertyKey, IsArrayLength, OptionalRef<MapRef>>(__x) as u32
            == *get_t_0_9::<u32>(__y)
}

#[inline]
pub unsafe fn __tuple_compare_equal_i32_1_3(__x: *const tuple<i32>, __y: *const tuple<i32>) -> bool {
    __tuple_compare_equal::<*const tuple<i32>, *const tuple<i32>>(__x, __y) && *get_t::<i32>(__x) == *get_t::<i32>(__y)
}

#[inline]
pub unsafe fn __tuple_compare_equal_deoptimize_reason_tuple(
    __x: *const tuple<DeoptimizeReason>,
    __y: *const tuple<*const DeoptimizeReason>,
) -> bool {
    __tuple_compare_equal::<*const tuple<DeoptimizeReason>, *const tuple<*const DeoptimizeReason>>(__x, __y)
        && *get_t::<DeoptimizeReason>(__x) == *get_t_0::<*const DeoptimizeReason>(__y)
}

#[inline]
pub unsafe fn __tuple_compare_equal_deoptimize_reason_move_tuple(
    __x: *const tuple<DeoptimizeReason>,
    __y: *const tuple<*mut DeoptimizeReason>,
) -> bool {
    __tuple_compare_equal::<*const tuple<DeoptimizeReason>, *const tuple<*mut DeoptimizeReason>>(__x, __y)
        && *get_t::<DeoptimizeReason>(__x) == *get_t_0::<*mut DeoptimizeReason>(__y)
}

#[inline]
pub unsafe fn __tuple_compare_equal_deoptimize_reason_tuple_2(
    __x: *const tuple<DeoptimizeReason>,
    __y: *const tuple<DeoptimizeReason>,
) -> bool {
    __tuple_compare_equal::<*const tuple<DeoptimizeReason>, *const tuple<DeoptimizeReason>>(__x, __y)
        && *get_t::<DeoptimizeReason>(__x) == *get_t::<DeoptimizeReason>(__y)
}

#[inline]
pub unsafe fn __tuple_compare_equal_elements_kind_ref_tuple(
    __x: *const tuple<ElementsKind>,
    __y: *const tuple<*mut ElementsKind>,
) -> bool {
    __tuple_compare_equal::<*const tuple<ElementsKind>, *const tuple<*mut ElementsKind>>(__x, __y)
        && *get_t::<ElementsKind>(__x) == *get_t_0::<*mut ElementsKind>(__y)
}

#[inline]
pub unsafe fn __tuple_compare_equal_elements_kind_tuple(
    __x: *const tuple<ElementsKind>,
    __y: *const tuple<ElementsKind>,
) -> bool {
    __tuple_compare_equal::<*const tuple<ElementsKind>, *const tuple<ElementsKind>>(__x, __y)
        && *get_t::<ElementsKind>(__x) == *get_t::<ElementsKind>(__y)
}

#[inline]
pub unsafe fn __tuple_compare_equal_float64_tuple(
    __x: *const tuple_2<Float64, DeoptimizeReason>,
    __y: *const tuple_2<*const Float64, *const DeoptimizeReason>,
) -> bool {
    __tuple_compare_equal::<
        *const tuple_2<Float64, DeoptimizeReason>,
        *const tuple_2<*const Float64, *const DeoptimizeReason>,
    >(__x, __y)
        && (*get_t_0_tuple_2::<Float64, DeoptimizeReason>(__x))
            .eq(*get_t_0_tuple_3::<*const Float64, *const DeoptimizeReason>(__y))
}

#[inline]
pub unsafe fn __tuple_compare_equal_float64_ref_tuple(
    __x: *const tuple_2<Float64, DeoptimizeReason>,
    __y: *const tuple_2<*mut Float64, *mut DeoptimizeReason>,
) -> bool {
    __tuple_compare_equal::<
        *const tuple_2<Float64, DeoptimizeReason>,
        *const tuple_2<*mut Float64, *mut DeoptimizeReason>,
    >(__x, __y)
        && (*get_t_0_tuple_2::<Float64, DeoptimizeReason>(__x))
            .eq(*get_t_0_tuple_3::<*mut Float64, *mut DeoptimizeReason>(__y))
}

#[inline]
pub unsafe fn __tuple_compare_equal_float64_tuple_2(
    __x: *const tuple_2<Float64, DeoptimizeReason>,
    __y: *const tuple_2<Float64, DeoptimizeReason>,
) -> bool {
    __tuple_compare_equal::<*const tuple_2<Float64, DeoptimizeReason>, *const tuple_2<Float64, DeoptimizeReason>>(
        __x, __y,
    ) && (*get_t_0_tuple_2::<Float64, DeoptimizeReason>(__x)).eq(*get_t_0_tuple_2::<Float64, DeoptimizeReason>(__y))
}

#[inline]
pub unsafe fn __tuple_compare_equal_object_conversion(
    __x: *const tuple<ObjectConversion>,
    __y: *const tuple<*const ObjectConversion>,
) -> bool {
    __tuple_compare_equal::<*const tuple<ObjectConversion>, *const tuple<*const ObjectConversion>>(__x, __y)
        && *get_t::<ObjectConversion>(__x) == *get_t_0::<*const ObjectConversion>(__y)
}

#[inline]
pub unsafe fn __tuple_compare_equal_object_conversion_2(
    __x: *const tuple<ObjectConversion>,
    __y: *const tuple<ObjectConversion>,
) -> bool {
    __tuple_compare_equal::<*const tuple<ObjectConversion>, *const tuple<ObjectConversion>>(__x, __y)
        && *get_t::<ObjectConversion>(__x) == *get_t::<ObjectConversion>(__y)
}

#[inline]
pub unsafe fn __tuple_compare_equal_typed_array_access_mode_move_tuple(
    __x: *const tuple<TypedArrayAccessMode>,
    __y: *const tuple<*mut TypedArrayAccessMode>,
) -> bool {
    __tuple_compare_equal::<*const tuple<TypedArrayAccessMode>, *const tuple<*mut TypedArrayAccessMode>>(__x, __y)
        && *get_t::<TypedArrayAccessMode>(__x) == *get_t_0::<*mut TypedArrayAccessMode>(__y)
}

#[inline]
pub unsafe fn __tuple_compare_equal_typed_array_access_mode_tuple(
    __x: *const tuple<TypedArrayAccessMode>,
    __y: *const tuple<TypedArrayAccessMode>,
) -> bool {
    __tuple_compare_equal::<*const tuple<TypedArrayAccessMode>, *const tuple<TypedArrayAccessMode>>(__x, __y)
        && *get_t::<TypedArrayAccessMode>(__x) == *get_t::<TypedArrayAccessMode>(__y)
}

#[inline]
pub unsafe fn __tuple_compare_equal_map_ref_zone_compact_set_tuple(
    __x: *const tuple<ZoneCompactSet<MapRef>>,
    __y: *const tuple<*const ZoneCompactSet<MapRef>>,
) -> bool {
    __tuple_compare_equal::<*const tuple<ZoneCompactSet<MapRef>>, *const tuple<*const ZoneCompactSet<MapRef>>>(__x, __y)
        && eq(*get_t::<ZoneCompactSet<MapRef>>(__x), *get_t_0::<*const ZoneCompactSet<MapRef>>(__y))
}

#[inline]
pub unsafe fn __tuple_compare_equal_map_ref_zone_compact_set_move_tuple(
    __x: *const tuple<ZoneCompactSet<MapRef>>,
    __y: *const tuple<*mut ZoneCompactSet<MapRef>>,
) -> bool {
    __tuple_compare_equal::<*const tuple<ZoneCompactSet<MapRef>>, *const tuple<*mut ZoneCompactSet<MapRef>>>(__x, __y)
        && eq(*get_t::<ZoneCompactSet<MapRef>>(__x), *get_t_0::<*mut ZoneCompactSet<MapRef>>(__y))
}

#[inline]
pub unsafe fn __tuple_compare_equal_map_ref_zone_compact_set_tuple_2(
    __x: *const tuple<ZoneCompactSet<MapRef>>,
    __y: *const tuple<ZoneCompactSet<MapRef>>,
) -> bool {
    __tuple_compare_equal::<*const tuple<ZoneCompactSet<MapRef>>, *const tuple<ZoneCompactSet<MapRef>>>(__x, __y)
        && eq(*get_t::<ZoneCompactSet<MapRef>>(__x), *get_t::<ZoneCompactSet<MapRef>>(__y))
}

#[inline]
pub unsafe fn __tuple_compare_equal_heap_object_ref(
    __x: *const tuple_2<HeapObjectRef, DeoptimizeReason>,
    __y: *const tuple_2<*const HeapObjectRef, *const DeoptimizeReason>,
) -> bool {
    __tuple_compare_equal::<
        *const tuple_2<HeapObjectRef, DeoptimizeReason>,
        *const tuple_2<*const HeapObjectRef, *const DeoptimizeReason>,
    >(__x, __y)
        && eq_object_ref(
            (*get_t_0_tuple_2::<HeapObjectRef, DeoptimizeReason>(__x)).base,
            (*get_t_0_tuple_3::<*const HeapObjectRef, *const DeoptimizeReason>(__y)).base,
        )
}

#[inline]
pub unsafe fn __tuple_compare_equal_heap_object_ref_2(
    __x: *const tuple_2<HeapObjectRef, DeoptimizeReason>,
    __y: *const tuple_2<HeapObjectRef, DeoptimizeReason>,
) -> bool {
    __tuple_compare_equal::<
        *const tuple_2<HeapObjectRef, DeoptimizeReason>,
        *const tuple_2<HeapObjectRef, DeoptimizeReason>,
    >(__x, __y)
        && eq_object_ref(
            (*get_t_0_tuple_2::<HeapObjectRef, DeoptimizeReason>(__x)).base,
            (*get_t_0_tuple_2::<HeapObjectRef, DeoptimizeReason>(__y)).base,
        )
}

#[inline]
pub unsafe fn __tuple_compare_equal_internalized_string_ref_tuple(
    __x: *const tuple_2<InternalizedStringRef, DeoptimizeReason>,
    __y: *const tuple_2<*const InternalizedStringRef, *const DeoptimizeReason>,
) -> bool {
    __tuple_compare_equal::<
        *const tuple_2<InternalizedStringRef, DeoptimizeReason>,
        *const tuple_2<*const InternalizedStringRef, *const DeoptimizeReason>,
    >(__x, __y)
        && eq_object_ref(
            (*get_t_0_tuple_2::<InternalizedStringRef, DeoptimizeReason>(__x)).base.base.base.base,
            (*get_t_0_tuple_3::<*const InternalizedStringRef, *const DeoptimizeReason>(__y)).base.base.base.base,
        )
}

#[inline]
pub unsafe fn __tuple_compare_equal_internalized_string_ref_ref_tuple(
    __x: *const tuple_2<InternalizedStringRef, DeoptimizeReason>,
    __y: *const tuple_2<*mut InternalizedStringRef, *mut DeoptimizeReason>,
) -> bool {
    __tuple_compare_equal::<
        *const tuple_2<InternalizedStringRef, DeoptimizeReason>,
        *const tuple_2<*mut InternalizedStringRef, *mut DeoptimizeReason>,
    >(__x, __y)
        && eq_object_ref(
            (*get_t_0_tuple_2::<InternalizedStringRef, DeoptimizeReason>(__x)).base.base.base.base,
            (*get_t_0_tuple_3::<*mut InternalizedStringRef, *mut DeoptimizeReason>(__y)).base.base.base.base,
        )
}

#[inline]
pub unsafe fn __tuple_compare_equal_internalized_string_ref_tuple_2(
    __x: *const tuple_2<InternalizedStringRef, DeoptimizeReason>,
    __y: *const tuple_2<InternalizedStringRef, DeoptimizeReason>,
) -> bool {
    __tuple_compare_equal::<
        *const tuple_2<InternalizedStringRef, DeoptimizeReason>,
        *const tuple_2<InternalizedStringRef, DeoptimizeReason>,
    >(__x, __y)
        && eq_object_ref(
            (*get_t_0_tuple_2::<InternalizedStringRef, DeoptimizeReason>(__x)).base.base.base.base,
            (*get_t_0_tuple_2::<InternalizedStringRef, DeoptimizeReason>(__y)).base.base.base.base,
        )
}

#[inline]
pub unsafe fn __tuple_compare_equal_js_typed_array_ref_ref_tuple_1(
    __x: *const tuple_2<JSTypedArrayRef, ElementsKind>,
    __y: *const tuple_2<*mut JSTypedArrayRef, *mut ElementsKind>,
) -> bool {
    __tuple_compare_equal::<
        *const tuple_2<JSTypedArrayRef, ElementsKind>,
        *const tuple_2<*mut JSTypedArrayRef, *mut ElementsKind>,
    >(__x, __y)
        && eq_object_ref(
            (*get_t_0_tuple_2::<JSTypedArrayRef, ElementsKind>(__x)).base.base.base.base,
            (*get_t_0_tuple_3::<*mut JSTypedArrayRef, *mut ElementsKind>(__y)).base.base.base.base,
        )
}

#[inline]
pub unsafe fn __tuple_compare_equal_js_typed_array_ref_tuple_1(
    __x: *const tuple_2<JSTypedArrayRef, ElementsKind>,
    __y: *const tuple_2<JSTypedArrayRef, ElementsKind>,
) -> bool {
    __tuple_compare_equal::<*const tuple_2<JSTypedArrayRef, ElementsKind>, *const tuple_2<JSTypedArrayRef, ElementsKind>>(
        __x, __y,
    ) && eq_object_ref(
        (*get_t_0_tuple_2::<JSTypedArrayRef, ElementsKind>(__x)).base.base.base.base,
        (*get_t_0_tuple_2::<JSTypedArrayRef, ElementsKind>(__y)).base.base.base.base,
    )
}

#[inline]
pub unsafe fn __tuple_compare_equal_name_ref_move_tuple_1(
    __x: *const TupleWeakHomomorphicFixedArrayRefCheckType,
    __y: *const TupleWeakHomomorphicFixedArrayRefMove,
) -> bool {
    __tuple_compare_equal::<
        *const TupleWeakHomomorphicFixedArrayRefCheckType,
        *const TupleWeakHomomorphicFixedArrayRefMove,
    >(__x, __y)
        && eq_object_ref(
            (*get_t_0_tuple::<NameRef, WeakHomomorphicFixedArrayRef, i32, CheckType>(__x)).base.base,
            (*get_t_0_name_ref(__y)).base.base,
        )
}

#[inline]
pub unsafe fn __tuple_compare_equal_name_ref_tuple_1(
    __x: *const TupleWeakHomomorphicFixedArrayRefCheckType,
    __y: *const TupleWeakHomomorphicFixedArrayRefCheckType,
) -> bool {
    __tuple_compare_equal::<
        *const TupleWeakHomomorphicFixedArrayRefCheckType,
        *const TupleWeakHomomorphicFixedArrayRefCheckType,
    >(__x, __y)
        && eq_object_ref(
            (*get_t_0_tuple::<NameRef, WeakHomomorphicFixedArrayRef, i32, CheckType>(__x)).base.base,
            (*get_t_0_tuple::<NameRef, WeakHomomorphicFixedArrayRef, i32, CheckType>(__y)).base.base,
        )
}

#[inline]
pub unsafe fn __tuple_compare_equal_name_ref_tuple_1_2(
    __x: *const tuple<NameRef>,
    __y: *const tuple<*const NameRef>,
) -> bool {
    __tuple_compare_equal::<*const tuple<NameRef>, *const tuple<*const NameRef>>(__x, __y)
        && eq_object_ref((*get_t::<NameRef>(__x)).base.base, (*get_t_0::<*const NameRef>(__y)).base.base)
}

#[inline]
pub unsafe fn __tuple_compare_equal_name_ref_ref_tuple(
    __x: *const tuple<NameRef>,
    __y: *const tuple<*mut NameRef>,
) -> bool {
    __tuple_compare_equal::<*const tuple<NameRef>, *const tuple<*mut NameRef>>(__x, __y)
        && eq_object_ref((*get_t::<NameRef>(__x)).base.base, (*get_t_0::<*mut NameRef>(__y)).base.base)
}

#[inline]
pub unsafe fn __tuple_compare_equal_name_ref_tuple_1_3(__x: *const tuple<NameRef>, __y: *const tuple<NameRef>) -> bool {
    __tuple_compare_equal::<*const tuple<NameRef>, *const tuple<NameRef>>(__x, __y)
        && eq_object_ref((*get_t::<NameRef>(__x)).base.base, (*get_t::<NameRef>(__y)).base.base)
}

#[inline]
pub unsafe fn __tuple_compare_equal_register_1(
    __x: *const tuple_2<Register, NodeType>,
    __y: *const tuple_2<Register, NodeType>,
) -> bool {
    __tuple_compare_equal::<*const tuple_2<Register, NodeType>, *const tuple_2<Register, NodeType>>(__x, __y)
        && (*get_t_0_tuple_2::<Register, NodeType>(__x)).eq(*get_t_0_tuple_2::<Register, NodeType>(__y))
}

#[inline]
pub unsafe fn __tuple_compare_equal_literal_flag(
    __x: *const tuple<LiteralFlag>,
    __y: *const tuple<*const LiteralFlag>,
) -> bool {
    __tuple_compare_equal::<*const tuple<LiteralFlag>, *const tuple<*const LiteralFlag>>(__x, __y)
        && *get_t::<LiteralFlag>(__x) == *get_t_0::<*const LiteralFlag>(__y)
}

#[inline]
pub unsafe fn __tuple_compare_equal_literal_flag_2(
    __x: *const tuple<LiteralFlag>,
    __y: *const tuple<LiteralFlag>,
) -> bool {
    __tuple_compare_equal::<*const tuple<LiteralFlag>, *const tuple<LiteralFlag>>(__x, __y)
        && *get_t::<LiteralFlag>(__x) == *get_t::<LiteralFlag>(__y)
}

#[inline]
pub unsafe fn __tuple_compare_equal_builtin_string_prototype_char_code_or_code_point_at_mode_move_tuple(
    __x: *const tuple<BuiltinStringPrototypeCharCodeOrCodePointAtMode>,
    __y: *const tuple<*mut BuiltinStringPrototypeCharCodeOrCodePointAtMode>,
) -> bool {
    __tuple_compare_equal::<
        *const tuple<BuiltinStringPrototypeCharCodeOrCodePointAtMode>,
        *const tuple<*mut BuiltinStringPrototypeCharCodeOrCodePointAtMode>,
    >(__x, __y)
        && *get_t::<BuiltinStringPrototypeCharCodeOrCodePointAtMode>(__x)
            == *get_t_0::<*mut BuiltinStringPrototypeCharCodeOrCodePointAtMode>(__y)
}

#[inline]
pub unsafe fn __tuple_compare_equal_builtin_string_prototype_char_code_or_code_point_at_mode_tuple(
    __x: *const tuple<BuiltinStringPrototypeCharCodeOrCodePointAtMode>,
    __y: *const tuple<BuiltinStringPrototypeCharCodeOrCodePointAtMode>,
) -> bool {
    __tuple_compare_equal::<
        *const tuple<BuiltinStringPrototypeCharCodeOrCodePointAtMode>,
        *const tuple<BuiltinStringPrototypeCharCodeOrCodePointAtMode>,
    >(__x, __y)
        && *get_t::<BuiltinStringPrototypeCharCodeOrCodePointAtMode>(__x)
            == *get_t::<BuiltinStringPrototypeCharCodeOrCodePointAtMode>(__y)
}

#[inline]
pub unsafe fn __tuple_compare_equal_check_type_tuple_1(
    __x: *const TupleInstanceTypeCheckType_2,
    __y: *const TupleInstanceTypeCheckType,
) -> bool {
    __tuple_compare_equal::<*const TupleInstanceTypeCheckType_2, *const TupleInstanceTypeCheckType>(__x, __y)
        && *get_t_0_2::<CheckType, InstanceType, InstanceType>(__x)
            == *get_t_0_3::<*const CheckType, *const InstanceType, *const InstanceType>(__y)
}

#[inline]
pub unsafe fn __tuple_compare_equal_check_type_move_tuple_1(
    __x: *const TupleInstanceTypeCheckType_2,
    __y: *const TupleInstanceTypeRef,
) -> bool {
    __tuple_compare_equal::<*const TupleInstanceTypeCheckType_2, *const TupleInstanceTypeRef>(__x, __y)
        && *get_t_0_2::<CheckType, InstanceType, InstanceType>(__x)
            == *get_t_0_3::<*mut CheckType, *mut InstanceType, *mut InstanceType>(__y)
}

#[inline]
pub unsafe fn __tuple_compare_equal_check_type_tuple_1_2(
    __x: *const TupleInstanceTypeCheckType_2,
    __y: *const TupleInstanceTypeCheckType_2,
) -> bool {
    __tuple_compare_equal::<*const TupleInstanceTypeCheckType_2, *const TupleInstanceTypeCheckType_2>(__x, __y)
        && *get_t_0_2::<CheckType, InstanceType, InstanceType>(__x)
            == *get_t_0_2::<CheckType, InstanceType, InstanceType>(__y)
}

#[inline]
pub unsafe fn __tuple_compare_equal_check_type_tuple_1_3(
    __x: *const tuple<CheckType>,
    __y: *const tuple<*const CheckType>,
) -> bool {
    __tuple_compare_equal::<*const tuple<CheckType>, *const tuple<*const CheckType>>(__x, __y)
        && *get_t::<CheckType>(__x) == *get_t_0::<*const CheckType>(__y)
}

#[inline]
pub unsafe fn __tuple_compare_equal_check_type_tuple_1_4(
    __x: *const tuple<CheckType>,
    __y: *const tuple<CheckType>,
) -> bool {
    __tuple_compare_equal::<*const tuple<CheckType>, *const tuple<CheckType>>(__x, __y)
        && *get_t::<CheckType>(__x) == *get_t::<CheckType>(__y)
}

#[inline]
pub unsafe fn __tuple_compare_equal_ieee754_function_tuple(
    __x: *const tuple<Float64Ieee754BinaryIeee754Function>,
    __y: *const tuple<*const Float64Ieee754BinaryIeee754Function>,
) -> bool {
    __tuple_compare_equal::<
        *const tuple<Float64Ieee754BinaryIeee754Function>,
        *const tuple<*const Float64Ieee754BinaryIeee754Function>,
    >(__x, __y)
        && *get_t::<Float64Ieee754BinaryIeee754Function>(__x)
            == *get_t_0::<*const Float64Ieee754BinaryIeee754Function>(__y)
}

#[inline]
pub unsafe fn __tuple_compare_equal_ieee754_function_move_tuple(
    __x: *const tuple<Float64Ieee754BinaryIeee754Function>,
    __y: *const tuple<*mut Float64Ieee754BinaryIeee754Function>,
) -> bool {
    __tuple_compare_equal::<
        *const tuple<Float64Ieee754BinaryIeee754Function>,
        *const tuple<*mut Float64Ieee754BinaryIeee754Function>,
    >(__x, __y)
        && *get_t::<Float64Ieee754BinaryIeee754Function>(__x)
            == *get_t_0::<*mut Float64Ieee754BinaryIeee754Function>(__y)
}

#[inline]
pub unsafe fn __tuple_compare_equal_ieee754_function_tuple_2(
    __x: *const tuple<Float64Ieee754BinaryIeee754Function>,
    __y: *const tuple<Float64Ieee754BinaryIeee754Function>,
) -> bool {
    __tuple_compare_equal::<
        *const tuple<Float64Ieee754BinaryIeee754Function>,
        *const tuple<Float64Ieee754BinaryIeee754Function>,
    >(__x, __y)
        && *get_t::<Float64Ieee754BinaryIeee754Function>(__x) == *get_t::<Float64Ieee754BinaryIeee754Function>(__y)
}

#[inline]
pub unsafe fn __tuple_compare_equal_ieee754_function_tuple_3(
    __x: *const tuple<Float64Ieee754UnaryIeee754Function>,
    __y: *const tuple<*const Float64Ieee754UnaryIeee754Function>,
) -> bool {
    __tuple_compare_equal::<
        *const tuple<Float64Ieee754UnaryIeee754Function>,
        *const tuple<*const Float64Ieee754UnaryIeee754Function>,
    >(__x, __y)
        && *get_t::<Float64Ieee754UnaryIeee754Function>(__x)
            == *get_t_0::<*const Float64Ieee754UnaryIeee754Function>(__y)
}

#[inline]
pub unsafe fn __tuple_compare_equal_ieee754_function_move_tuple_2(
    __x: *const tuple<Float64Ieee754UnaryIeee754Function>,
    __y: *const tuple<*mut Float64Ieee754UnaryIeee754Function>,
) -> bool {
    __tuple_compare_equal::<
        *const tuple<Float64Ieee754UnaryIeee754Function>,
        *const tuple<*mut Float64Ieee754UnaryIeee754Function>,
    >(__x, __y)
        && *get_t::<Float64Ieee754UnaryIeee754Function>(__x) == *get_t_0::<*mut Float64Ieee754UnaryIeee754Function>(__y)
}

#[inline]
pub unsafe fn __tuple_compare_equal_ieee754_function_tuple_4(
    __x: *const tuple<Float64Ieee754UnaryIeee754Function>,
    __y: *const tuple<Float64Ieee754UnaryIeee754Function>,
) -> bool {
    __tuple_compare_equal::<
        *const tuple<Float64Ieee754UnaryIeee754Function>,
        *const tuple<Float64Ieee754UnaryIeee754Function>,
    >(__x, __y)
        && *get_t::<Float64Ieee754UnaryIeee754Function>(__x) == *get_t::<Float64Ieee754UnaryIeee754Function>(__y)
}

#[inline]
pub unsafe fn __tuple_compare_equal_float64_round_kind(
    __x: *const tuple<Float64RoundKind>,
    __y: *const tuple<*const Float64RoundKind>,
) -> bool {
    __tuple_compare_equal::<*const tuple<Float64RoundKind>, *const tuple<*const Float64RoundKind>>(__x, __y)
        && *get_t::<Float64RoundKind>(__x) == *get_t_0::<*const Float64RoundKind>(__y)
}

#[inline]
pub unsafe fn __tuple_compare_equal_float64_round_kind_2(
    __x: *const tuple<Float64RoundKind>,
    __y: *const tuple<Float64RoundKind>,
) -> bool {
    __tuple_compare_equal::<*const tuple<Float64RoundKind>, *const tuple<Float64RoundKind>>(__x, __y)
        && *get_t::<Float64RoundKind>(__x) == *get_t::<Float64RoundKind>(__y)
}

#[inline]
pub unsafe fn __tuple_compare_equal_load_type(__x: *const tuple<LoadType>, __y: *const tuple<LoadType>) -> bool {
    __tuple_compare_equal::<*const tuple<LoadType>, *const tuple<LoadType>>(__x, __y)
        && *get_t::<LoadType>(__x) == *get_t::<LoadType>(__y)
}

#[inline]
pub unsafe fn __tuple_compare_equal_number_conversion_mode_tuple(
    __x: *const tuple<NumberConversionMode>,
    __y: *const tuple<*const NumberConversionMode>,
) -> bool {
    __tuple_compare_equal::<*const tuple<NumberConversionMode>, *const tuple<*const NumberConversionMode>>(__x, __y)
        && *get_t::<NumberConversionMode>(__x) == *get_t_0::<*const NumberConversionMode>(__y)
}

#[inline]
pub unsafe fn __tuple_compare_equal_number_conversion_mode_move_tuple(
    __x: *const tuple<NumberConversionMode>,
    __y: *const tuple<*mut NumberConversionMode>,
) -> bool {
    __tuple_compare_equal::<*const tuple<NumberConversionMode>, *const tuple<*mut NumberConversionMode>>(__x, __y)
        && *get_t::<NumberConversionMode>(__x) == *get_t_0::<*mut NumberConversionMode>(__y)
}

#[inline]
pub unsafe fn __tuple_compare_equal_number_conversion_mode_tuple_2(
    __x: *const tuple<NumberConversionMode>,
    __y: *const tuple<NumberConversionMode>,
) -> bool {
    __tuple_compare_equal::<*const tuple<NumberConversionMode>, *const tuple<NumberConversionMode>>(__x, __y)
        && *get_t::<NumberConversionMode>(__x) == *get_t::<NumberConversionMode>(__y)
}

#[inline]
pub unsafe fn __tuple_compare_equal_string_equal_input_mode_tuple(
    __x: *const tuple<StringEqualInputMode>,
    __y: *const tuple<*const StringEqualInputMode>,
) -> bool {
    __tuple_compare_equal::<*const tuple<StringEqualInputMode>, *const tuple<*const StringEqualInputMode>>(__x, __y)
        && *get_t::<StringEqualInputMode>(__x) == *get_t_0::<*const StringEqualInputMode>(__y)
}

#[inline]
pub unsafe fn __tuple_compare_equal_string_equal_input_mode_move_tuple(
    __x: *const tuple<StringEqualInputMode>,
    __y: *const tuple<*mut StringEqualInputMode>,
) -> bool {
    __tuple_compare_equal::<*const tuple<StringEqualInputMode>, *const tuple<*mut StringEqualInputMode>>(__x, __y)
        && *get_t::<StringEqualInputMode>(__x) == *get_t_0::<*mut StringEqualInputMode>(__y)
}

#[inline]
pub unsafe fn __tuple_compare_equal_string_equal_input_mode_tuple_2(
    __x: *const tuple<StringEqualInputMode>,
    __y: *const tuple<StringEqualInputMode>,
) -> bool {
    __tuple_compare_equal::<*const tuple<StringEqualInputMode>, *const tuple<StringEqualInputMode>>(__x, __y)
        && *get_t::<StringEqualInputMode>(__x) == *get_t::<StringEqualInputMode>(__y)
}

#[inline]
pub unsafe fn __tuple_compare_equal_value_node(
    __x: *const tuple_2<*mut ValueNode, i32>,
    __y: *const tuple_2<*mut ValueNode, i32>,
) -> bool {
    __tuple_compare_equal::<*const tuple_2<*mut ValueNode, i32>, *const tuple_2<*mut ValueNode, i32>>(__x, __y)
        && *get_t_0_tuple_2::<*mut ValueNode, i32>(__x) == *get_t_0_tuple_2::<*mut ValueNode, i32>(__y)
}

#[inline]
pub unsafe fn __tuple_compare_equal_instruction_operand_2(
    __x: *const tuple_2<*const InstructionOperand, *const InstructionOperand>,
    __y: *const tuple_2<*const InstructionOperand, *const InstructionOperand>,
) -> bool {
    __tuple_compare_equal_instruction_operand_1(__x, __y)
        && InstructionOperand::eq(
            get_t_1_tuple_3::<*const InstructionOperand, *const InstructionOperand>(__x),
            get_t_1_tuple_3::<*const InstructionOperand, *const InstructionOperand>(__y),
        )
}

#[inline]
pub unsafe fn __tuple_compare_equal_i32_2(
    __x: *const tuple_2<i32, DeoptimizeReason>,
    __y: *const tuple_2<*const i32, *const DeoptimizeReason>,
) -> bool {
    __tuple_compare_equal_i32_1(__x, __y)
        && *get_t_1_tuple_2::<i32, DeoptimizeReason>(__x)
            == *get_t_1_tuple_3::<*const i32, *const DeoptimizeReason>(__y)
}

#[inline]
pub unsafe fn __tuple_compare_equal_i32_2_2(
    __x: *const tuple_2<i32, DeoptimizeReason>,
    __y: *const tuple_2<i32, DeoptimizeReason>,
) -> bool {
    __tuple_compare_equal_tuple::<i32, DeoptimizeReason, 0>(__x, __y)
        && *get_t_1_tuple_2::<i32, DeoptimizeReason>(__x) == *get_t_1_tuple_2::<i32, DeoptimizeReason>(__y)
}

#[inline]
pub unsafe fn __tuple_compare_equal_i32_2_3(
    __x: *const tuple_2<i32, MaybeAssignedFlag>,
    __y: *const tuple_2<i32, MaybeAssignedFlag>,
) -> bool {
    __tuple_compare_equal_tuple::<i32, MaybeAssignedFlag, 0>(__x, __y)
        && *get_t_1_tuple_2::<i32, MaybeAssignedFlag>(__x) == *get_t_1_tuple_2::<i32, MaybeAssignedFlag>(__y)
}

#[inline]
pub unsafe fn __tuple_compare_equal_i32_2_4(__x: *const TupleNodeType, __y: *const TupleNodeType) -> bool {
    __tuple_compare_equal_i32_1_2(__x, __y)
        && *get_t_1_3::<i32, NodeType, PropertyConstness, PropertyKey, IsArrayLength, OptionalRef<MapRef>>(__x)
            == *get_t_1_3::<i32, NodeType, PropertyConstness, PropertyKey, IsArrayLength, OptionalRef<MapRef>>(__y)
}

#[inline]
pub unsafe fn __tuple_compare_equal_js_typed_array_ref_ref_tuple_2(
    __x: *const tuple_2<JSTypedArrayRef, ElementsKind>,
    __y: *const tuple_2<*mut JSTypedArrayRef, *mut ElementsKind>,
) -> bool {
    __tuple_compare_equal_js_typed_array_ref_ref_tuple_1(__x, __y)
        && *get_t_1_tuple_2::<JSTypedArrayRef, ElementsKind>(__x)
            == *get_t_1_tuple_3::<*mut JSTypedArrayRef, *mut ElementsKind>(__y)
}

#[inline]
pub unsafe fn __tuple_compare_equal_js_typed_array_ref_tuple_2(
    __x: *const tuple_2<JSTypedArrayRef, ElementsKind>,
    __y: *const tuple_2<JSTypedArrayRef, ElementsKind>,
) -> bool {
    __tuple_compare_equal_js_typed_array_ref_tuple_1(__x, __y)
        && *get_t_1_tuple_2::<JSTypedArrayRef, ElementsKind>(__x)
            == *get_t_1_tuple_2::<JSTypedArrayRef, ElementsKind>(__y)
}

#[inline]
pub unsafe fn __tuple_compare_equal_name_ref_move_tuple_2(
    __x: *const TupleWeakHomomorphicFixedArrayRefCheckType,
    __y: *const TupleWeakHomomorphicFixedArrayRefMove,
) -> bool {
    __tuple_compare_equal_name_ref_move_tuple_1(__x, __y)
        && eq_object_ref(
            (*get_t_1_tuple::<NameRef, WeakHomomorphicFixedArrayRef, i32, CheckType>(__x)).base.base,
            (*get_t_1_move_move_tuple::<NameRef, WeakHomomorphicFixedArrayRef, i32, CheckType>(__y)).base.base,
        )
}

#[inline]
pub unsafe fn __tuple_compare_equal_name_ref_tuple_2(
    __x: *const TupleWeakHomomorphicFixedArrayRefCheckType,
    __y: *const TupleWeakHomomorphicFixedArrayRefCheckType,
) -> bool {
    __tuple_compare_equal_name_ref_tuple_1(__x, __y)
        && eq_object_ref(
            (*get_t_1_tuple::<NameRef, WeakHomomorphicFixedArrayRef, i32, CheckType>(__x)).base.base,
            (*get_t_1_tuple::<NameRef, WeakHomomorphicFixedArrayRef, i32, CheckType>(__y)).base.base,
        )
}

#[inline]
pub unsafe fn __tuple_compare_equal_register_2(
    __x: *const tuple_2<Register, NodeType>,
    __y: *const tuple_2<Register, NodeType>,
) -> bool {
    __tuple_compare_equal_register_1(__x, __y)
        && *get_t_1_tuple_2::<Register, NodeType>(__x) == *get_t_1_tuple_2::<Register, NodeType>(__y)
}

#[inline]
pub unsafe fn __tuple_compare_equal_assert_condition_tuple(
    __x: *const tuple_2<AssertCondition, AbortReason>,
    __y: *const tuple_2<*const AssertCondition, *const AbortReason>,
) -> bool {
    __tuple_compare_equal_assert_condition_assert_condition::<AbortReason>(__x, __y)
        && *get_t_1_tuple_2::<AssertCondition, AbortReason>(__x)
            == *get_t_1_tuple_3::<*const AssertCondition, *const AbortReason>(__y)
}

#[inline]
pub unsafe fn __tuple_compare_equal_assert_condition_move_tuple(
    __x: *const tuple_2<AssertCondition, AbortReason>,
    __y: *const tuple_2<*mut AssertCondition, *mut AbortReason>,
) -> bool {
    crate::lib::tuple::__tuple_compare_equal_assert_condition_tuple::<AbortReason>(__x, __y)
        && *get_t_1_tuple_2::<AssertCondition, AbortReason>(__x)
            == *get_t_1_tuple_3::<*mut AssertCondition, *mut AbortReason>(__y)
}

#[inline]
pub unsafe fn __tuple_compare_equal_assert_condition_tuple_2(
    __x: *const tuple_2<AssertCondition, AbortReason>,
    __y: *const tuple_2<AssertCondition, AbortReason>,
) -> bool {
    __tuple_compare_equal_assert_condition_assert_condition_2::<AbortReason>(__x, __y)
        && *get_t_1_tuple_2::<AssertCondition, AbortReason>(__x)
            == *get_t_1_tuple_2::<AssertCondition, AbortReason>(__y)
}

#[inline]
pub unsafe fn __tuple_compare_equal_check_type_tuple_2(
    __x: *const TupleInstanceTypeCheckType_2,
    __y: *const TupleInstanceTypeCheckType,
) -> bool {
    __tuple_compare_equal_check_type_tuple_1(__x, __y)
        && *get_t_1::<CheckType, InstanceType, InstanceType>(__x)
            == *get_t_1_2::<*const CheckType, *const InstanceType, *const InstanceType>(__y)
}

#[inline]
pub unsafe fn __tuple_compare_equal_check_type_move_tuple_2(
    __x: *const TupleInstanceTypeCheckType_2,
    __y: *const TupleInstanceTypeRef,
) -> bool {
    __tuple_compare_equal_check_type_move_tuple_1(__x, __y)
        && *get_t_1::<CheckType, InstanceType, InstanceType>(__x)
            == *get_t_1_2::<*mut CheckType, *mut InstanceType, *mut InstanceType>(__y)
}

#[inline]
pub unsafe fn __tuple_compare_equal_check_type_tuple_2_2(
    __x: *const TupleInstanceTypeCheckType_2,
    __y: *const TupleInstanceTypeCheckType_2,
) -> bool {
    __tuple_compare_equal_check_type_tuple_1_2(__x, __y)
        && *get_t_1::<CheckType, InstanceType, InstanceType>(__x)
            == *get_t_1::<CheckType, InstanceType, InstanceType>(__y)
}

#[inline]
pub unsafe fn __tuple_compare_equal_i32_3(__x: *const TupleNodeType, __y: *const TupleNodeType) -> bool {
    __tuple_compare_equal_i32_2_4(__x, __y)
        && *get_t_2_4::<i32, NodeType, PropertyConstness, PropertyKey, IsArrayLength, OptionalRef<MapRef>>(__x)
            == *get_t_2_4::<i32, NodeType, PropertyConstness, PropertyKey, IsArrayLength, OptionalRef<MapRef>>(__y)
}

#[inline]
pub unsafe fn __tuple_compare_equal_name_ref_move_tuple_3(
    __x: *const TupleWeakHomomorphicFixedArrayRefCheckType,
    __y: *const TupleWeakHomomorphicFixedArrayRefMove,
) -> bool {
    __tuple_compare_equal_name_ref_move_tuple_2(__x, __y)
        && *get_t_2_tuple::<NameRef, WeakHomomorphicFixedArrayRef, i32, CheckType>(__x)
            == *get_t_2_move_tuple::<NameRef, WeakHomomorphicFixedArrayRef, i32, CheckType>(__y)
}

#[inline]
pub unsafe fn __tuple_compare_equal_name_ref_tuple_3(
    __x: *const TupleWeakHomomorphicFixedArrayRefCheckType,
    __y: *const TupleWeakHomomorphicFixedArrayRefCheckType,
) -> bool {
    __tuple_compare_equal_name_ref_tuple_2(__x, __y)
        && *get_t_2_tuple::<NameRef, WeakHomomorphicFixedArrayRef, i32, CheckType>(__x)
            == *get_t_2_tuple::<NameRef, WeakHomomorphicFixedArrayRef, i32, CheckType>(__y)
}

#[inline]
pub unsafe fn __tuple_compare_equal_check_type_tuple_3(
    __x: *const TupleInstanceTypeCheckType_2,
    __y: *const TupleInstanceTypeCheckType,
) -> bool {
    __tuple_compare_equal_check_type_tuple_2(__x, __y)
        && *get_t_2_2::<CheckType, InstanceType, InstanceType>(__x)
            == *get_t_2_3::<*const CheckType, *const InstanceType, *const InstanceType>(__y)
}

#[inline]
pub unsafe fn __tuple_compare_equal_check_type_move_tuple_3(
    __x: *const TupleInstanceTypeCheckType_2,
    __y: *const TupleInstanceTypeRef,
) -> bool {
    __tuple_compare_equal_check_type_move_tuple_2(__x, __y)
        && *get_t_2_2::<CheckType, InstanceType, InstanceType>(__x)
            == *get_t_2_3::<*mut CheckType, *mut InstanceType, *mut InstanceType>(__y)
}

#[inline]
pub unsafe fn __tuple_compare_equal_check_type_tuple_3_2(
    __x: *const TupleInstanceTypeCheckType_2,
    __y: *const TupleInstanceTypeCheckType_2,
) -> bool {
    __tuple_compare_equal_check_type_tuple_2_2(__x, __y)
        && *get_t_2_2::<CheckType, InstanceType, InstanceType>(__x)
            == *get_t_2_2::<CheckType, InstanceType, InstanceType>(__y)
}

#[inline]
pub unsafe fn __tuple_compare_equal_i32_4(__x: *const TupleNodeType, __y: *const TupleNodeType) -> bool {
    __tuple_compare_equal_i32_3(__x, __y)
        && (*get_t_3_2::<i32, NodeType, PropertyConstness, PropertyKey, IsArrayLength, OptionalRef<MapRef>>(__x))
            .eq(*get_t_3_2::<i32, NodeType, PropertyConstness, PropertyKey, IsArrayLength, OptionalRef<MapRef>>(__y))
}

#[inline]
pub unsafe fn __tuple_compare_equal_name_ref_move_tuple_4(
    __x: *const TupleWeakHomomorphicFixedArrayRefCheckType,
    __y: *const TupleWeakHomomorphicFixedArrayRefMove,
) -> bool {
    __tuple_compare_equal_name_ref_move_tuple_3(__x, __y)
        && *get_t_3::<NameRef, WeakHomomorphicFixedArrayRef, i32, CheckType>(__x)
            == *get_t_3_move::<NameRef, WeakHomomorphicFixedArrayRef, i32, CheckType>(__y)
}

#[inline]
pub unsafe fn __tuple_compare_equal_name_ref_tuple_4(
    __x: *const TupleWeakHomomorphicFixedArrayRefCheckType,
    __y: *const TupleWeakHomomorphicFixedArrayRefCheckType,
) -> bool {
    __tuple_compare_equal_name_ref_tuple_3(__x, __y)
        && *get_t_3::<NameRef, WeakHomomorphicFixedArrayRef, i32, CheckType>(__x)
            == *get_t_3::<NameRef, WeakHomomorphicFixedArrayRef, i32, CheckType>(__y)
}

#[inline]
pub unsafe fn __tuple_compare_equal_i32_5(__x: *const TupleNodeType, __y: *const TupleNodeType) -> bool {
    __tuple_compare_equal_i32_4(__x, __y)
        && *get_t_4_tuple::<i32, NodeType, PropertyConstness, PropertyKey, IsArrayLength, OptionalRef<MapRef>>(__x)
            == *get_t_4_tuple::<i32, NodeType, PropertyConstness, PropertyKey, IsArrayLength, OptionalRef<MapRef>>(__y)
}

#[inline]
pub unsafe fn __tuple_compare_equal_i32_6(__x: *const TupleNodeType, __y: *const TupleNodeType) -> bool {
    __tuple_compare_equal_i32_5(__x, __y)
        && heap_refs::eq::<MapRef>(
            *get_t_5::<i32, NodeType, PropertyConstness, PropertyKey, IsArrayLength, OptionalRef<MapRef>>(__x),
            *get_t_5::<i32, NodeType, PropertyConstness, PropertyKey, IsArrayLength, OptionalRef<MapRef>>(__y),
        )
}

#[inline]
pub unsafe fn __tuple_compare_three_way_load_op_kind(
    __x: *const TupleMemoryRepresentationI32,
    __y: *const TupleMemoryRepresentationI32,
    p3: integer_sequence_3<usize>,
) -> strong_ordering {
    let mut result = Closure::call_load_op_kind(
        SYNTH_THREE_WAY_STATIC.p(),
        *get_t_0_8::<LoadOpKind, MemoryRepresentation, RegisterRepresentation, i32, u8>(__x),
        *get_t_0_8::<LoadOpKind, MemoryRepresentation, RegisterRepresentation, i32, u8>(__y),
    );
    if !!eq_strong_ordering_2(result, CmpUnspecifiedParam { _empty: 0 }) {
        result = Closure::call_memory_representation(
            SYNTH_THREE_WAY_STATIC.p(),
            *get_t_1_7::<LoadOpKind, MemoryRepresentation, RegisterRepresentation, i32, u8>(__x),
            *get_t_1_7::<LoadOpKind, MemoryRepresentation, RegisterRepresentation, i32, u8>(__y),
        );
        if !!eq_strong_ordering_2(result, CmpUnspecifiedParam { _empty: 0 }) {
            result = Closure::call_register_representation(
                SYNTH_THREE_WAY_STATIC.p(),
                *get_t_2_8::<LoadOpKind, MemoryRepresentation, RegisterRepresentation, i32, u8>(__x),
                *get_t_2_8::<LoadOpKind, MemoryRepresentation, RegisterRepresentation, i32, u8>(__y),
            );
            if !!eq_strong_ordering_2(result, CmpUnspecifiedParam { _empty: 0 }) {
                result = Closure::call_i32(
                    SYNTH_THREE_WAY_STATIC.p(),
                    *get_t_3_tuple_2::<LoadOpKind, MemoryRepresentation, RegisterRepresentation, i32, u8>(__x),
                    *get_t_3_tuple_2::<LoadOpKind, MemoryRepresentation, RegisterRepresentation, i32, u8>(__y),
                );
                if !!eq_strong_ordering_2(result, CmpUnspecifiedParam { _empty: 0 }) {
                    result = Closure::call_u8(
                        SYNTH_THREE_WAY_STATIC.p(),
                        *get_t_4::<LoadOpKind, MemoryRepresentation, RegisterRepresentation, i32, u8>(__x),
                        *get_t_4::<LoadOpKind, MemoryRepresentation, RegisterRepresentation, i32, u8>(__y),
                    );
                    eq_strong_ordering_2(result, CmpUnspecifiedParam { _empty: 0 });
                }
            }
        }
    }
    result
}

#[inline]
pub unsafe fn __tuple_compare_three_way_slot_kind(
    __x: *const TupleI32Void,
    __y: *const TupleI32Void,
    p3: integer_sequence_2<usize>,
) -> strong_ordering {
    let mut result = Closure::call_slot_kind(
        SYNTH_THREE_WAY_STATIC.p(),
        *get_t_0_2::<SlotKind, i32, *const rt::c_void>(__x),
        *get_t_0_2::<SlotKind, i32, *const rt::c_void>(__y),
    );
    if !!eq_strong_ordering_2(result, CmpUnspecifiedParam { _empty: 0 }) {
        result = Closure::call_i32(
            SYNTH_THREE_WAY_STATIC.p(),
            *get_t_1::<SlotKind, i32, *const rt::c_void>(__x),
            *get_t_1::<SlotKind, i32, *const rt::c_void>(__y),
        );
        if !!eq_strong_ordering_2(result, CmpUnspecifiedParam { _empty: 0 }) {
            result = Closure::call_void(
                SYNTH_THREE_WAY_STATIC.p(),
                *get_t_2_2::<SlotKind, i32, *const rt::c_void>(__x),
                *get_t_2_2::<SlotKind, i32, *const rt::c_void>(__y),
            );
            eq_strong_ordering_2(result, CmpUnspecifiedParam { _empty: 0 });
        }
    }
    result
}

#[inline]
pub unsafe fn __tuple_compare_three_way_value_node(
    __x: *const tuple_2<*mut ValueNode, i32>,
    __y: *const tuple_2<*mut ValueNode, i32>,
    p3: IntegerSequence0<usize>,
) -> strong_ordering {
    let mut result = Closure::call::<ValueNode>(
        SYNTH_THREE_WAY_STATIC.p(),
        *get_t_0_tuple_2::<*mut ValueNode, i32>(__x),
        *get_t_0_tuple_2::<*mut ValueNode, i32>(__y),
    );
    if !!eq_strong_ordering_2(result, CmpUnspecifiedParam { _empty: 0 }) {
        result = Closure::call_i32(
            SYNTH_THREE_WAY_STATIC.p(),
            *get_t_1_tuple_2::<*mut ValueNode, i32>(__x),
            *get_t_1_tuple_2::<*mut ValueNode, i32>(__y),
        );
        eq_strong_ordering_2(result, CmpUnspecifiedParam { _empty: 0 });
    }
    result
}

#[inline]
pub unsafe fn __tuple_compare_three_way_op_index(
    __x: *const TupleOpIndex,
    __y: *const TupleOpIndex,
    p3: integer_sequence_2<usize>,
) -> weak_ordering {
    let mut result = Closure::call_op_index(
        SYNTH_THREE_WAY_STATIC.p(),
        *get_t_0_2::<OpIndex, OpIndex, TupleMemoryRepresentationI32>(__x),
        *get_t_0_2::<OpIndex, OpIndex, TupleMemoryRepresentationI32>(__y),
    );
    if !!eq_weak_ordering(result, CmpUnspecifiedParam { _empty: 0 }) {
        result = Closure::call_op_index(
            SYNTH_THREE_WAY_STATIC.p(),
            *get_t_1::<OpIndex, OpIndex, TupleMemoryRepresentationI32>(__x),
            *get_t_1::<OpIndex, OpIndex, TupleMemoryRepresentationI32>(__y),
        );
        if !!eq_weak_ordering(result, CmpUnspecifiedParam { _empty: 0 }) {
            result = Closure::call_load_op_kind_tuple(
                SYNTH_THREE_WAY_STATIC.p(),
                get_t_2_2::<OpIndex, OpIndex, TupleMemoryRepresentationI32>(__x),
                get_t_2_2::<OpIndex, OpIndex, TupleMemoryRepresentationI32>(__y),
            )
            .to_weak_ordering_2();
            eq_weak_ordering(result, CmpUnspecifiedParam { _empty: 0 });
        }
    }
    result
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

impl __tuple_leaf<0, ConstOrVWord32> {
    #[inline]
    pub unsafe fn with_t_bool(__t: bool) -> Self { Self { __value: ConstOrVWord32::new(__t as u32) } }

    #[inline]
    pub unsafe fn with_t_elements_kind(__t: ElementsKind) -> Self { Self { __value: ConstOrVWord32::new(__t as u32) } }
}

impl __tuple_leaf<0, ConstOrVWord64> {
    #[inline]
    pub unsafe fn with_t_word64(__t: *mut ScopedVarDataViewLoweringReducerWord64VariableReducer) -> Self {
        Self {
            __value: VarDataViewLoweringReducerWord64VariableReducer::to_word64_const_or_v(
                __t as *const VarDataViewLoweringReducerWord64VariableReducer,
            ),
        }
    }
}

impl __tuple_leaf<1, f64> {
    #[inline]
    pub unsafe fn with_t_i32_1(__t: i32) -> Self { Self { __value: __t as f64 } }
}

impl __tuple_leaf<1, *mut Node> {
    #[inline]
    pub unsafe fn with_t_handle_no_heap_writes_interrupt(__t: *mut HandleNoHeapWritesInterrupt) -> Self {
        Self { __value: &raw mut (*__t).base.base.base.base }
    }
}

impl __tuple_leaf<2, i32> {
    #[inline]
    pub unsafe fn with_t_u32(__t: u32) -> Self { Self { __value: __t as i32 } }
}

#[inline]
pub unsafe fn __swallow_i32(p1: *mut i32, p2: *mut i32, p3: *mut i32) {}

#[inline]
pub unsafe fn __swallow_i32_move(p1: *mut i32) {}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleImplBytecodeOperandNamesOperandBytecodeOperandNamesOperandBytecodeOperandNamesOperand {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleImplBytecodeOperandNamesOperandBytecodeOperandNamesOperandIntegerSequence {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleImplBytecodeOperandNamesOperand3 {
    pub _empty: u8,
}

impl TupleImplBoolI32 {
    #[inline]
    pub unsafe fn new_i32() -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::<0, i32>::new_i32(),
            base___tuple_leaf_: __tuple_leaf::<1, bool>::new_bool(),
            base___tuple_leaf__: __tuple_leaf::<2, SourcePosition>::new_source_position(),
        }
    }
}

impl __tuple_impl<SmallVectorWord32, SmallVectorWord32> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        __tuple_leaf::<0, SmallVectorWord32>::construct(this as *mut __tuple_leaf<0, SmallVectorWord32>);
        __tuple_leaf::<1, SmallVectorWord32>::construct(&raw mut (*this).base___tuple_leaf_);
    }
}

impl TupleImplI16I32U8 {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        p1: __forward_args,
        __args: i16,
        __args_3: i16,
        __args_4: *mut ZoneVector<u8>,
        __args_5: *mut i32,
        __args_6: *mut *mut Label,
        __args_7: *mut i16,
        __args_8: *mut u32,
        __args_9: *mut u32,
        __args_10: *mut i16,
        __args_11: *mut i32,
        __args_12: *mut i16,
        __args_13: *mut u32,
        __args_14: *mut u32,
        __args_15: *mut *mut Label,
        __args_16: *mut u32,
        __args_17: *mut u32,
        __args_18: *mut *mut Label,
        __args_19: *mut u32,
        __args_20: *mut u32,
        __args_21: *mut *mut Label,
    ) {
        *(this as *mut __tuple_leaf<0, i16>) = __tuple_leaf::<0, i16>::with_t(__args);
        (*this).base___tuple_leaf_ = __tuple_leaf::<1, i16>::with_t(__args_3);
        TupleLeafU8ZoneVector2::construct_with_t(&raw mut (*this).base___tuple_leaf__, __args_4);
        (*this).base___tuple_leaf___ = __tuple_leaf::<3, i32>::with_t(*__args_5);
        (*this).base___tuple_leaf____ = __tuple_leaf::<4, *mut Label>::with_t(*__args_6);
        (*this).base___tuple_leaf_____ = __tuple_leaf::<5, i16>::with_t(*__args_7);
        (*this).base___tuple_leaf______ = __tuple_leaf::<6, u32>::with_t(*__args_8);
        (*this).base___tuple_leaf_______ = __tuple_leaf::<7, u32>::with_t(*__args_9);
        (*this).base___tuple_leaf________ = __tuple_leaf::<8, i16>::with_t(*__args_10);
        (*this).base___tuple_leaf_________ = __tuple_leaf::<9, i32>::with_t(*__args_11);
        (*this).base___tuple_leaf__________ = __tuple_leaf::<10, i16>::with_t(*__args_12);
        (*this).base___tuple_leaf___________ = __tuple_leaf::<11, u32>::with_t(*__args_13);
        (*this).base___tuple_leaf____________ = __tuple_leaf::<12, u32>::with_t(*__args_14);
        (*this).base___tuple_leaf_____________ = __tuple_leaf::<13, *mut Label>::with_t(*__args_15);
        (*this).base___tuple_leaf______________ = __tuple_leaf::<14, u32>::with_t(*__args_16);
        (*this).base___tuple_leaf_______________ = __tuple_leaf::<15, u32>::with_t(*__args_17);
        (*this).base___tuple_leaf________________ = __tuple_leaf::<16, *mut Label>::with_t(*__args_18);
        (*this).base___tuple_leaf_________________ = __tuple_leaf::<17, u32>::with_t(*__args_19);
        (*this).base___tuple_leaf__________________ = __tuple_leaf::<18, u32>::with_t(*__args_20);
        (*this).base___tuple_leaf___________________ = __tuple_leaf::<19, *mut Label>::with_t(*__args_21);
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        *(this as *mut __tuple_leaf<0, i16>) = (*p1).base___tuple_leaf;
        (*this).base___tuple_leaf_ = (*p1).base___tuple_leaf_;
        TupleLeafU8ZoneVector2::construct_copy(
            &raw mut (*this).base___tuple_leaf__,
            &raw const (*p1).base___tuple_leaf__,
        );
        (*this).base___tuple_leaf___ = (*p1).base___tuple_leaf___;
        (*this).base___tuple_leaf____ = (*p1).base___tuple_leaf____;
        (*this).base___tuple_leaf_____ = (*p1).base___tuple_leaf_____;
        (*this).base___tuple_leaf______ = (*p1).base___tuple_leaf______;
        (*this).base___tuple_leaf_______ = (*p1).base___tuple_leaf_______;
        (*this).base___tuple_leaf________ = (*p1).base___tuple_leaf________;
        (*this).base___tuple_leaf_________ = (*p1).base___tuple_leaf_________;
        (*this).base___tuple_leaf__________ = (*p1).base___tuple_leaf__________;
        (*this).base___tuple_leaf___________ = (*p1).base___tuple_leaf___________;
        (*this).base___tuple_leaf____________ = (*p1).base___tuple_leaf____________;
        (*this).base___tuple_leaf_____________ = (*p1).base___tuple_leaf_____________;
        (*this).base___tuple_leaf______________ = (*p1).base___tuple_leaf______________;
        (*this).base___tuple_leaf_______________ = (*p1).base___tuple_leaf_______________;
        (*this).base___tuple_leaf________________ = (*p1).base___tuple_leaf________________;
        (*this).base___tuple_leaf_________________ = (*p1).base___tuple_leaf_________________;
        (*this).base___tuple_leaf__________________ = (*p1).base___tuple_leaf__________________;
        (*this).base___tuple_leaf___________________ = (*p1).base___tuple_leaf___________________;
    }
}

impl TupleImplI16U8 {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        p1: __forward_args,
        __args: i16,
        __args_3: i16,
        __args_4: u16,
        __args_5: *mut ZoneVector<u8>,
        __args_6: *mut i32,
        __args_7: *mut *mut Label,
        __args_8: *mut *mut Label,
    ) {
        *(this as *mut __tuple_leaf<0, i16>) = __tuple_leaf::<0, i16>::with_t(__args);
        (*this).base___tuple_leaf_ = __tuple_leaf::<1, i16>::with_t(__args_3);
        (*this).base___tuple_leaf__ = __tuple_leaf::<2, u16>::with_t(__args_4);
        TupleLeafU8ZoneVector3::construct_with_t(&raw mut (*this).base___tuple_leaf___, __args_5);
        (*this).base___tuple_leaf____ = __tuple_leaf::<4, i32>::with_t(*__args_6);
        (*this).base___tuple_leaf_____ = __tuple_leaf::<5, *mut Label>::with_t(*__args_7);
        (*this).base___tuple_leaf______ = __tuple_leaf::<6, *mut Label>::with_t(*__args_8);
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        *(this as *mut __tuple_leaf<0, i16>) = (*p1).base___tuple_leaf;
        (*this).base___tuple_leaf_ = (*p1).base___tuple_leaf_;
        (*this).base___tuple_leaf__ = (*p1).base___tuple_leaf__;
        TupleLeafU8ZoneVector3::construct_copy(
            &raw mut (*this).base___tuple_leaf___,
            &raw const (*p1).base___tuple_leaf___,
        );
        (*this).base___tuple_leaf____ = (*p1).base___tuple_leaf____;
        (*this).base___tuple_leaf_____ = (*p1).base___tuple_leaf_____;
        (*this).base___tuple_leaf______ = (*p1).base___tuple_leaf______;
    }
}

impl TupleImplI16I32U8_2 {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        p1: __forward_args,
        __args: i16,
        __args_3: i16,
        __args_4: *mut ZoneVector<u8>,
        __args_5: *mut i32,
        __args_6: *mut *mut Label,
        __args_7: *mut *mut Label,
    ) {
        *(this as *mut __tuple_leaf<0, i16>) = __tuple_leaf::<0, i16>::with_t(__args);
        (*this).base___tuple_leaf_ = __tuple_leaf::<1, i16>::with_t(__args_3);
        TupleLeafU8ZoneVector2::construct_with_t(&raw mut (*this).base___tuple_leaf__, __args_4);
        (*this).base___tuple_leaf___ = __tuple_leaf::<3, i32>::with_t(*__args_5);
        (*this).base___tuple_leaf____ = __tuple_leaf::<4, *mut Label>::with_t(*__args_6);
        (*this).base___tuple_leaf_____ = __tuple_leaf::<5, *mut Label>::with_t(*__args_7);
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        *(this as *mut __tuple_leaf<0, i16>) = (*p1).base___tuple_leaf;
        (*this).base___tuple_leaf_ = (*p1).base___tuple_leaf_;
        TupleLeafU8ZoneVector2::construct_copy(
            &raw mut (*this).base___tuple_leaf__,
            &raw const (*p1).base___tuple_leaf__,
        );
        (*this).base___tuple_leaf___ = (*p1).base___tuple_leaf___;
        (*this).base___tuple_leaf____ = (*p1).base___tuple_leaf____;
        (*this).base___tuple_leaf_____ = (*p1).base___tuple_leaf_____;
    }
}

impl TupleImplRegisterSnapshotIntegerSequence {
    #[inline]
    pub unsafe fn with_forward_args_maglev_assembler(
        p1: __forward_args,
        __args: *mut MaglevAssembler,
        __args_3: RegisterSnapshot,
        __args_4: ZoneLabelRef,
        __args_5: *mut MapCompare,
        __args_6: *mut CheckMapsWithMigration,
    ) -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::<0, *mut MaglevAssembler>::with_t(__args),
            base___tuple_leaf_: __tuple_leaf::<1, RegisterSnapshot>::with_t(__args_3),
            base___tuple_leaf__: __tuple_leaf::<2, ZoneLabelRef>::with_t(__args_4),
            base___tuple_leaf___: __tuple_leaf::<3, MapCompare>::with_t_2(__args_5),
            base___tuple_leaf____: __tuple_leaf::<4, *mut CheckMapsWithMigration>::with_t(__args_6),
        }
    }
}

impl TupleImplLoopLabel {
    #[inline]
    pub unsafe fn construct_with___forward_args_bool(
        this: *mut Self,
        p1: __forward_args,
        __args: bool,
        __args_3: *mut LoopLabel,
        __args_4: *mut Label_2,
    ) {
        *(this as *mut __tuple_leaf<0, bool>) = __tuple_leaf::<0, bool>::with_t(__args);
        __tuple_leaf::<1, LoopLabel>::construct_with_t(&raw mut (*this).base___tuple_leaf_, __args_3);
        __tuple_leaf::<2, Label_2>::construct_with_t(&raw mut (*this).base___tuple_leaf__, __args_4);
    }
}

impl TupleImplType {
    #[inline]
    pub unsafe fn with_forward_args_type(
        p1: __forward_args,
        __args: RegisterRepresentation,
        __args_3: *const Type,
        __args_4: bool,
    ) -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::<0, RegisterRepresentation>::with_t(__args),
            base___tuple_leaf_: __tuple_leaf::<1, Type>::with_t_4(__args_3),
            base___tuple_leaf__: __tuple_leaf::<2, bool>::with_t(__args_4),
        }
    }
}

impl TupleImplWord32ConstOrV {
    #[inline]
    pub unsafe fn with_forward_args_word32(
        p1: __forward_args,
        __args: V<Object>,
        __args_3: V<WordWithBits<32>>,
        __args_4: i32,
    ) -> Self {
        Self {
            base___tuple_leaf: TupleLeafObjectV0::with_t(__args),
            base___tuple_leaf_: __tuple_leaf::<1, ConstOrVWord32>::with_t_5::<V<WordWithBits<32>>, WordWithBits<32>>(
                __args_3,
            ),
            base___tuple_leaf__: __tuple_leaf::<2, ConstOrVWord32>::with_t_i32(__args_4),
        }
    }
}

impl TupleImplWord64ConstOrV {
    #[inline]
    pub unsafe fn with_forward_args_word64_object(
        p1: __forward_args,
        __args: V<Object>,
        __args_3: i32,
        __args_4: i32,
    ) -> Self {
        Self {
            base___tuple_leaf: TupleLeafObjectV0::with_t(__args),
            base___tuple_leaf_: __tuple_leaf::<1, ConstOrVWord64>::with_t_i32_i32(__args_3),
            base___tuple_leaf__: __tuple_leaf::<2, ConstOrVWord32>::with_t_i32(__args_4),
        }
    }

    #[inline]
    pub unsafe fn with_forward_args_word64_smi(
        p1: __forward_args,
        __args: V<Smi>,
        __args_3: V<WordWithBits<64>>,
        __args_4: V<WordWithBits<32>>,
    ) -> Self {
        Self {
            base___tuple_leaf: TupleLeafObjectV0::with_t_5::<V<Smi>, Smi>(__args),
            base___tuple_leaf_: __tuple_leaf::<1, ConstOrVWord64>::with_t_5::<V<WordWithBits<64>>, WordWithBits<64>>(
                __args_3,
            ),
            base___tuple_leaf__: __tuple_leaf::<2, ConstOrVWord32>::with_t_5::<V<WordWithBits<32>>, WordWithBits<32>>(
                __args_4,
            ),
        }
    }
}

impl TupleImplRegisterUsizeDeoptFrame {
    #[inline]
    pub unsafe fn with_forward_args_register(
        p1: __forward_args,
        __args: *mut DeoptFrame,
        __args_3: Register,
        __args_4: u32,
    ) -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::<0, *mut DeoptFrame>::with_t(__args),
            base___tuple_leaf_: __tuple_leaf::<1, Register>::with_t(__args_3),
            base___tuple_leaf__: __tuple_leaf::<2, i32>::with_t_u32(__args_4),
        }
    }
}

impl TupleImplMapCompare {
    #[inline]
    pub unsafe fn with_forward_args_map_compare(
        p1: __forward_args,
        __args: RegisterSnapshot,
        __args_3: *mut MapCompare,
        __args_4: *mut CheckMapsWithMigrationAndDeopt,
    ) -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::<0, RegisterSnapshot>::with_t(__args),
            base___tuple_leaf_: __tuple_leaf::<1, MapCompare>::with_t_2(__args_3),
            base___tuple_leaf__: __tuple_leaf::<2, *mut CheckMapsWithMigrationAndDeopt>::with_t(__args_4),
        }
    }
}

impl TupleImplU8ZoneVector {
    #[inline]
    pub unsafe fn construct_with___forward_args_u8(
        this: *mut Self,
        p1: __forward_args,
        __args: *mut Label,
        __args_3: *mut ZoneVector<u8>,
    ) {
        *(this as *mut __tuple_leaf<0, *mut Label>) = __tuple_leaf::<0, *mut Label>::with_t(__args);
        TupleLeafU8ZoneVector1::construct_with_t(&raw mut (*this).base___tuple_leaf_, __args_3);
    }
}

impl __tuple_impl<XsumResult, f64> {
    #[inline]
    pub unsafe fn with_forward_args_xsum_result(p1: __forward_args, __args: XsumResult, __args_3: i32) -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::<0, XsumResult>::with_t(__args),
            base___tuple_leaf_: __tuple_leaf::<1, f64>::with_t_i32_1(__args_3),
        }
    }
}

impl __tuple_impl<*mut node::Node, *mut node::Node> {
    #[inline]
    pub unsafe fn with_forward_args_node(
        p1: __forward_args,
        __args: *mut *mut rt::c_void,
        __args_3: *mut *mut rt::c_void,
    ) -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::<0, *mut node::Node>::with_t_mutrtcvoid::<*mut *mut rt::c_void>(__args),
            base___tuple_leaf_: __tuple_leaf::<1, *mut node::Node>::with_t_mutrtcvoid::<*mut *mut rt::c_void>(__args_3),
        }
    }
}

impl __tuple_impl<ConstOrVWord32, ConstOrVWord32> {
    #[inline]
    pub unsafe fn with_forward_args_word32(
        p1: __forward_args,
        __args: V<WordWithBits<32>>,
        __args_3: V<WordWithBits<32>>,
    ) -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::<0, ConstOrVWord32>::with_t_5::<V<WordWithBits<32>>, WordWithBits<32>>(
                __args,
            ),
            base___tuple_leaf_: __tuple_leaf::<1, ConstOrVWord32>::with_t_5::<V<WordWithBits<32>>, WordWithBits<32>>(
                __args_3,
            ),
        }
    }
}

impl __tuple_impl<ZoneLabelRef, *mut Node> {
    #[inline]
    pub unsafe fn with_forward_args_zone_label_ref(
        p1: __forward_args,
        __args: ZoneLabelRef,
        __args_3: *mut HandleNoHeapWritesInterrupt,
    ) -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::<0, ZoneLabelRef>::with_t(__args),
            base___tuple_leaf_: __tuple_leaf::<1, *mut Node>::with_t_handle_no_heap_writes_interrupt(__args_3),
        }
    }
}

impl TupleImplIntegerSequence<ConstOrVWord32> {
    #[inline]
    pub unsafe fn with___forward_args_bool(p1: __forward_args, __args: bool) -> Self {
        Self { base: __tuple_leaf::<0, ConstOrVWord32>::with_t_bool(__args) }
    }

    #[inline]
    pub unsafe fn with___forward_args_i32(p1: __forward_args, __args: i32) -> Self {
        Self { base: __tuple_leaf::<0, ConstOrVWord32>::with_t_i32(__args) }
    }

    #[inline]
    pub unsafe fn with_forward_args_elements_kind(p1: __forward_args, __args: ElementsKind) -> Self {
        Self { base: __tuple_leaf::<0, ConstOrVWord32>::with_t_elements_kind(__args) }
    }
}

impl TupleImplIntegerSequence<ConstOrVWord64> {
    #[inline]
    pub unsafe fn with___forward_args_i32(p1: __forward_args, __args: i32) -> Self {
        Self { base: __tuple_leaf::<0, ConstOrVWord64>::with_t_i32_i32(__args) }
    }

    #[inline]
    pub unsafe fn with_forward_args_word64(
        p1: __forward_args,
        __args: *mut ScopedVarDataViewLoweringReducerWord64VariableReducer,
    ) -> Self {
        Self { base: __tuple_leaf::<0, ConstOrVWord64>::with_t_word64(__args) }
    }
}

#[inline]
pub unsafe fn __memberwise_copy_assign_object(
    __dest: *mut TupleWord32VObject,
    __source: *const TupleWord32VObject,
    p3: IntegerSequence0_1_2,
) {
    *get_0_3::<V<Object>, V<WordWithBits<32>>, V<WordWithBits<32>>>(__dest) =
        *get_t_0_2::<V<Object>, V<WordWithBits<32>>, V<WordWithBits<32>>>(__source);
    __swallow_i32(
        &mut 0,
        &mut {
            *get_1_2::<V<Object>, V<WordWithBits<32>>, V<WordWithBits<32>>>(__dest) =
                *get_t_1::<V<Object>, V<WordWithBits<32>>, V<WordWithBits<32>>>(__source);
            0
        },
        &mut {
            *get_2_2::<V<Object>, V<WordWithBits<32>>, V<WordWithBits<32>>>(__dest) =
                *get_t_2_2::<V<Object>, V<WordWithBits<32>>, V<WordWithBits<32>>>(__source);
            0
        },
    );
}

#[inline]
pub unsafe fn __memberwise_copy_assign_value_node(
    __dest: *mut tuple_2<*mut ValueNode, i32>,
    __source: *const tuple_2<*mut ValueNode, i32>,
    p3: IntegerSequence0_1,
) {
    *get_0_tuple_ref::<*mut ValueNode, i32>(__dest) = *get_t_0_tuple_2::<*mut ValueNode, i32>(__source);
    __swallow(&mut 0, &mut {
        *get_1_tuple_ref::<*mut ValueNode, i32>(__dest) = *get_t_1_tuple_2::<*mut ValueNode, i32>(__source);
        0
    });
}

#[inline]
pub unsafe fn __memberwise_forward_assign_native_module(
    __dest: *mut TupleBoolRef,
    __source: *mut TupleBoolNativeModule,
    p3: TypeListBool,
    p4: IntegerSequence0_1,
) {
    <shared_ptr<NativeModule>>::assign_move(
        get_0_tuple_ref_2::<*mut shared_ptr<NativeModule>, *mut bool>(__dest),
        get_0_tuple_ref::<shared_ptr<NativeModule>, bool>(__source),
    );
    __swallow(&mut 0, &mut {
        *get_1_tuple_ref_2::<*mut shared_ptr<NativeModule>, *mut bool>(__dest) =
            *get_1_tuple_ref::<shared_ptr<NativeModule>, bool>(__source);
        0
    });
}

#[inline]
pub unsafe fn __memberwise_forward_assign_value_node(
    __dest: *mut tuple_2<*mut ValueNode, i32>,
    __source: *mut tuple_2<*mut ValueNode, i32>,
    p3: __type_list<*mut ValueNode, i32>,
    p4: IntegerSequence0_1,
) {
    *get_0_tuple_ref::<*mut ValueNode, i32>(__dest) = *get_0_tuple_ref::<*mut ValueNode, i32>(__source);
    __swallow(&mut 0, &mut {
        *get_1_tuple_ref::<*mut ValueNode, i32>(__dest) = *get_1_tuple_ref::<*mut ValueNode, i32>(__source);
        0
    });
}

impl TupleI16I32Str {
    // What `std::get` gives of each of them.
    #[inline(always)]
    pub unsafe fn parts(
        self,
    ) -> (i16, i16, *const u8, i32, u32, i16, u32, u32, i16, i32, i16, u32, u32, u32, u32, u32, u32, u32, u32, u32)
    {
        (
            self.__base.base___tuple_leaf.__value,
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleBytecodeOperandNamesOperandCharacter {
    pub __base: TupleImplBytecodeOperandNamesOperand3,
}

impl TupleBoolI32 {
    // [tuple.cnstr]

    /// tuple() constructors (including allocator_arg_t variants)
    #[inline]
    pub unsafe fn new_i32() -> Self { Self { __base: TupleImplBoolI32::new_i32() } }
}

impl tuple_2<SmallVectorWord32, SmallVectorWord32> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        __tuple_impl::<SmallVectorWord32, SmallVectorWord32>::construct(&raw mut (*this).__base);
    }
}

impl TupleType {
    /// tuple(const T&...) constructors (including allocator_arg_t variants)
    #[inline]
    pub unsafe fn with_t_register_representation(__t: RegisterRepresentation, __t_2: *const Type, __t_3: bool) -> Self {
        Self { __base: TupleImplType::with_forward_args_type(__forward_args { _empty: 0 }, __t, __t_2, __t_3) }
    }
}

impl TupleLoopLabel {
    #[inline]
    pub unsafe fn construct_with_u_bool(this: *mut Self, __u: bool, __u_2: *mut LoopLabel, __u_3: *mut Label_2) {
        TupleImplLoopLabel::construct_with___forward_args_bool(
            &raw mut (*this).__base,
            __forward_args { _empty: 0 },
            __u,
            __u_2,
            __u_3,
        );
    }
}

impl TupleI16U8 {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        __u: i16,
        __u_2: i16,
        __u_3: u16,
        __u_4: *mut ZoneVector<u8>,
        __u_5: *mut i32,
        __u_6: *mut *mut Label,
        __u_7: *mut *mut Label,
    ) {
        TupleImplI16U8::construct(
            &raw mut (*this).__base,
            __forward_args { _empty: 0 },
            __u,
            __u_2,
            __u_3,
            __u_4,
            __u_5,
            __u_6,
            __u_7,
        );
    }

    /// Copy and move constructors (including the allocator_arg_t variants)
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        TupleImplI16U8::construct_copy(&raw mut (*this).__base, &raw const (*p1).__base);
    }
}

impl TupleI16I32U8 {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        __u: i16,
        __u_2: i16,
        __u_3: *mut ZoneVector<u8>,
        __u_4: *mut i32,
        __u_5: *mut *mut Label,
        __u_6: *mut i16,
        __u_7: *mut u32,
        __u_8: *mut u32,
        __u_9: *mut i16,
        __u_10: *mut i32,
        __u_11: *mut i16,
        __u_12: *mut u32,
        __u_13: *mut u32,
        __u_14: *mut *mut Label,
        __u_15: *mut u32,
        __u_16: *mut u32,
        __u_17: *mut *mut Label,
        __u_18: *mut u32,
        __u_19: *mut u32,
        __u_20: *mut *mut Label,
    ) {
        TupleImplI16I32U8::construct(
            &raw mut (*this).__base,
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
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        TupleImplI16I32U8::construct_copy(&raw mut (*this).__base, &raw const (*p1).__base);
    }
}

impl TupleI16I32U8_2 {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        __u: i16,
        __u_2: i16,
        __u_3: *mut ZoneVector<u8>,
        __u_4: *mut i32,
        __u_5: *mut *mut Label,
        __u_6: *mut *mut Label,
    ) {
        TupleImplI16I32U8_2::construct(
            &raw mut (*this).__base,
            __forward_args { _empty: 0 },
            __u,
            __u_2,
            __u_3,
            __u_4,
            __u_5,
            __u_6,
        );
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        TupleImplI16I32U8_2::construct_copy(&raw mut (*this).__base, &raw const (*p1).__base);
    }
}

impl TupleU8ZoneVector {
    #[inline]
    pub unsafe fn construct_with_u_u8(this: *mut Self, __u: *mut Label, __u_2: *mut ZoneVector<u8>) {
        TupleImplU8ZoneVector::construct_with___forward_args_u8(
            &raw mut (*this).__base,
            __forward_args { _empty: 0 },
            __u,
            __u_2,
        );
    }
}

impl tuple_2<XsumResult, f64> {
    #[inline]
    pub unsafe fn with_u_xsum_result(__u: XsumResult, __u_2: i32) -> Self {
        Self {
            __base: __tuple_impl::<XsumResult, f64>::with_forward_args_xsum_result(
                __forward_args { _empty: 0 },
                __u,
                __u_2,
            ),
        }
    }
}

impl tuple_2<*mut node::Node, *mut node::Node> {
    #[inline]
    pub unsafe fn with_u_node(__u: *mut *mut rt::c_void, __u_2: *mut *mut rt::c_void) -> Self {
        Self {
            __base: __tuple_impl::<*mut node::Node, *mut node::Node>::with_forward_args_node(
                __forward_args { _empty: 0 },
                __u,
                __u_2,
            ),
        }
    }
}

impl tuple_2<ConstOrVWord32, ConstOrVWord32> {
    #[inline]
    pub unsafe fn with_u_word32(__u: V<WordWithBits<32>>, __u_2: V<WordWithBits<32>>) -> Self {
        Self {
            __base: __tuple_impl::<ConstOrVWord32, ConstOrVWord32>::with_forward_args_word32(
                __forward_args { _empty: 0 },
                __u,
                __u_2,
            ),
        }
    }
}

impl tuple<ConstOrVWord32> {
    #[inline]
    pub unsafe fn from_u_bool(__u: bool) -> Self {
        Self {
            __base: TupleImplIntegerSequence::<ConstOrVWord32>::with___forward_args_bool(
                __forward_args { _empty: 0 },
                __u,
            ),
        }
    }

    #[inline]
    pub unsafe fn from_u_i32(__u: i32) -> Self {
        Self {
            __base: TupleImplIntegerSequence::<ConstOrVWord32>::with___forward_args_i32(
                __forward_args { _empty: 0 },
                __u,
            ),
        }
    }

    #[inline]
    pub unsafe fn from_u_elements_kind(__u: ElementsKind) -> Self {
        Self {
            __base: TupleImplIntegerSequence::<ConstOrVWord32>::with_forward_args_elements_kind(
                __forward_args { _empty: 0 },
                __u,
            ),
        }
    }
}

impl tuple<ConstOrVWord64> {
    #[inline]
    pub unsafe fn from_u_i32(__u: i32) -> Self {
        Self {
            __base: TupleImplIntegerSequence::<ConstOrVWord64>::with___forward_args_i32(
                __forward_args { _empty: 0 },
                __u,
            ),
        }
    }

    #[inline]
    pub unsafe fn from_u_word64(__u: *mut ScopedVarDataViewLoweringReducerWord64VariableReducer) -> Self {
        Self {
            __base: TupleImplIntegerSequence::<ConstOrVWord64>::with_forward_args_word64(
                __forward_args { _empty: 0 },
                __u,
            ),
        }
    }
}

impl TupleWord32ConstOrV {
    #[inline]
    pub unsafe fn with_u_word32(__u: V<Object>, __u_2: V<WordWithBits<32>>, __u_3: i32) -> Self {
        Self {
            __base: TupleImplWord32ConstOrV::with_forward_args_word32(__forward_args { _empty: 0 }, __u, __u_2, __u_3),
        }
    }
}

impl TupleWord64ConstOrV {
    #[inline]
    pub unsafe fn with_u_word64_object(__u: V<Object>, __u_2: i32, __u_3: i32) -> Self {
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
    pub unsafe fn with_u_word64_smi(__u: V<Smi>, __u_2: V<WordWithBits<64>>, __u_3: V<WordWithBits<32>>) -> Self {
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

impl TupleRegisterDeoptFrame {
    #[inline]
    pub unsafe fn with_u_register(__u: *mut DeoptFrame, __u_2: Register, __u_3: u32) -> Self {
        Self {
            __base: TupleImplRegisterUsizeDeoptFrame::with_forward_args_register(
                __forward_args { _empty: 0 },
                __u,
                __u_2,
                __u_3,
            ),
        }
    }
}

impl TupleRegisterSnapshotMapCompare {
    #[inline]
    pub unsafe fn with_u_maglev_assembler(
        __u: *mut MaglevAssembler,
        __u_2: RegisterSnapshot,
        __u_3: ZoneLabelRef,
        __u_4: *mut MapCompare,
        __u_5: *mut CheckMapsWithMigration,
    ) -> Self {
        Self {
            __base: TupleImplRegisterSnapshotIntegerSequence::with_forward_args_maglev_assembler(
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

impl TupleRegisterRegisterRegister {
    #[inline]
    pub unsafe fn with_u(
        __u: RegisterSnapshot,
        __u_2: register_x64::Register,
        __u_3: register_x64::Register,
        __u_4: register_x64::Register,
        __u_5: register_x64::Register,
        __u_6: register_x64::Register,
        __u_7: *mut HasInPrototypeChain,
        __u_8: ZoneLabelRef,
        __u_9: ZoneLabelRef,
    ) -> Self {
        Self {
            __base: TupleImplRegisterRegisterRegisterSnapshot::new(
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
            ),
        }
    }
}

impl TupleMapCompare {
    #[inline]
    pub unsafe fn with_u_map_compare(
        __u: RegisterSnapshot,
        __u_2: *mut MapCompare,
        __u_3: *mut CheckMapsWithMigrationAndDeopt,
    ) -> Self {
        Self {
            __base: TupleImplMapCompare::with_forward_args_map_compare(__forward_args { _empty: 0 }, __u, __u_2, __u_3),
        }
    }
}

impl tuple_2<ZoneLabelRef, *mut Node> {
    #[inline]
    pub unsafe fn with_u_zone_label_ref(__u: ZoneLabelRef, __u_2: *mut HandleNoHeapWritesInterrupt) -> Self {
        Self {
            __base: __tuple_impl::<ZoneLabelRef, *mut Node>::with_forward_args_zone_label_ref(
                __forward_args { _empty: 0 },
                __u,
                __u_2,
            ),
        }
    }
}

impl TupleWord32VObject {
    /// [tuple.assign]
    #[inline]
    pub unsafe fn assign(this: *mut Self, __tuple: *const Self) -> *mut Self {
        __memberwise_copy_assign_object(this, __tuple, rt::zeroed!(IntegerSequence0_1_2));
        this
    }
}

impl tuple_2<*mut ValueNode, i32> {
    #[inline]
    pub unsafe fn assign(this: *mut Self, __tuple: *const Self) -> *mut Self {
        __memberwise_copy_assign_value_node(this, __tuple, rt::zeroed!(IntegerSequence0_1));
        this
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, __tuple: *mut Self) -> *mut Self {
        __memberwise_forward_assign_value_node(
            this,
            __tuple,
            rt::zeroed!(__type_list<*mut ValueNode, i32>),
            rt::zeroed!(IntegerSequence0_1),
        );
        this
    }
}

impl TupleBlockIndex {
    #[inline]
    pub unsafe fn assign_pair_operation_state_liveness(
        this: *mut Self,
        __pair: *mut PairOperationStateLiveness,
    ) -> *mut Self {
        OptionalOperationStateLiveness::assign_v::<*mut FixedOpIndexSidetable<OperationStateLiveness>>(
            get_0_tuple_ref_2::<*mut OptionalOperationStateLiveness, *mut SparseOpIndexSideTable<BlockIndex>>(this),
            &raw mut (*__pair).first,
        );
        SparseOpIndexSideTable::<BlockIndex>::assign_move(
            get_1_tuple_ref_2::<*mut OptionalOperationStateLiveness, *mut SparseOpIndexSideTable<BlockIndex>>(this),
            &raw mut (*__pair).second,
        );
        this
    }
}

impl tuple_2<*mut VectorWasmCodePtrAllocator, *mut VectorWellKnownImport> {
    #[inline]
    pub unsafe fn assign_pair_wasm_code(
        this: *mut Self,
        __pair: *mut pair<VectorWasmCodePtrAllocator, VectorWellKnownImport>,
    ) -> *mut Self {
        VectorWasmCodePtrAllocator::assign_move(
            get_0_tuple_ref_2::<*mut VectorWasmCodePtrAllocator, *mut VectorWellKnownImport>(this),
            &raw mut (*__pair).first,
        );
        VectorWellKnownImport::assign_move(
            get_1_tuple_ref_2::<*mut VectorWasmCodePtrAllocator, *mut VectorWellKnownImport>(this),
            &raw mut (*__pair).second,
        );
        this
    }
}

impl tuple_2<*mut Effect, *mut Control> {
    #[inline]
    pub unsafe fn assign_pair_node(this: *mut Self, __pair: *mut pair<*mut node::Node, *mut node::Node>) -> *mut Self {
        Effect::assign(get_0_tuple_ref_2::<*mut Effect, *mut Control>(this), (*__pair).first);
        Control::assign(get_1_tuple_ref_2::<*mut Effect, *mut Control>(this), (*__pair).second);
        this
    }
}

impl rt::Destroy for TupleLoopLabel {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleLoopLabel) { TupleLoopLabel::destroy_2(this) }
}

impl rt::Destroy for TupleBoolNativeModule {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleBoolNativeModule) { TupleBoolNativeModule::destroy_4(this) }
}

impl rt::Destroy for tuple_2<VectorValueTypeAllocator, VectorWasmType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut tuple_2<VectorValueTypeAllocator, VectorWasmType>) {
        tuple_2::<VectorValueTypeAllocator, VectorWasmType>::destroy(this)
    }
}

// get

#[inline]
pub unsafe fn get_0_u32(__t: *mut TupleI32U32I32_3) -> *mut i32 {
    __tuple_leaf::<0, i32>::get(&raw mut (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_0_byte_array(__t: *mut TupleI32ByteArrayI32) -> *mut i32 {
    __tuple_leaf::<0, i32>::get(&raw mut (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_10(__t: *mut TupleI32ByteArrayI32) -> *mut i32 {
    __tuple_leaf::<10, i32>::get(&raw mut (*__t).__base.base___tuple_leaf__________)
}

#[inline]
pub unsafe fn get_11(__t: *mut TupleI32ByteArrayI32) -> *mut u32 {
    __tuple_leaf::<11, u32>::get(&raw mut (*__t).__base.base___tuple_leaf___________)
}

#[inline]
pub unsafe fn get_12(__t: *mut TupleI32ByteArrayI32) -> *mut u32 {
    __tuple_leaf::<12, u32>::get(&raw mut (*__t).__base.base___tuple_leaf____________)
}

#[inline]
pub unsafe fn get_13(__t: *mut TupleI32ByteArrayI32) -> *mut *mut Label {
    __tuple_leaf::<13, *mut Label>::get(&raw mut (*__t).__base.base___tuple_leaf_____________)
}

#[inline]
pub unsafe fn get_14(__t: *mut TupleI32ByteArrayI32) -> *mut u32 {
    __tuple_leaf::<14, u32>::get(&raw mut (*__t).__base.base___tuple_leaf______________)
}

#[inline]
pub unsafe fn get_15(__t: *mut TupleI32ByteArrayI32) -> *mut u32 {
    __tuple_leaf::<15, u32>::get(&raw mut (*__t).__base.base___tuple_leaf_______________)
}

#[inline]
pub unsafe fn get_16(__t: *mut TupleI32ByteArrayI32) -> *mut *mut Label {
    __tuple_leaf::<16, *mut Label>::get(&raw mut (*__t).__base.base___tuple_leaf________________)
}

#[inline]
pub unsafe fn get_17(__t: *mut TupleI32ByteArrayI32) -> *mut u32 {
    __tuple_leaf::<17, u32>::get(&raw mut (*__t).__base.base___tuple_leaf_________________)
}

#[inline]
pub unsafe fn get_18(__t: *mut TupleI32ByteArrayI32) -> *mut u32 {
    __tuple_leaf::<18, u32>::get(&raw mut (*__t).__base.base___tuple_leaf__________________)
}

#[inline]
pub unsafe fn get_19(__t: *mut TupleI32ByteArrayI32) -> *mut *mut Label {
    __tuple_leaf::<19, *mut Label>::get(&raw mut (*__t).__base.base___tuple_leaf___________________)
}

#[inline]
pub unsafe fn get_1_u32(__t: *mut TupleI32U32I32_3) -> *mut i32 {
    __tuple_leaf::<1, i32>::get(&raw mut (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_1_byte_array(__t: *mut TupleI32ByteArrayI32) -> *mut i32 {
    __tuple_leaf::<1, i32>::get(&raw mut (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_2_u32(__t: *mut TupleI32U32I32_3) -> *mut u32 {
    __tuple_leaf::<2, u32>::get(&raw mut (*__t).__base.base___tuple_leaf__)
}

#[inline]
pub unsafe fn get_2_byte_array(__t: *mut TupleI32ByteArrayI32) -> *mut Handle<ByteArray> {
    TupleLeafByteArray2::get(&raw mut (*__t).__base.base___tuple_leaf__)
}

#[inline]
pub unsafe fn get_3_u32(__t: *mut TupleI32U32I32_3) -> *mut u32 {
    __tuple_leaf::<3, u32>::get(&raw mut (*__t).__base.base___tuple_leaf___)
}

#[inline]
pub unsafe fn get_3_byte_array(__t: *mut TupleI32ByteArrayI32) -> *mut i32 {
    __tuple_leaf::<3, i32>::get(&raw mut (*__t).__base.base___tuple_leaf___)
}

#[inline]
pub unsafe fn get_4_u32(__t: *mut TupleI32U32I32_3) -> *mut i32 {
    __tuple_leaf::<4, i32>::get(&raw mut (*__t).__base.base___tuple_leaf____)
}

#[inline]
pub unsafe fn get_4_byte_array(__t: *mut TupleI32ByteArrayI32) -> *mut *mut Label {
    __tuple_leaf::<4, *mut Label>::get(&raw mut (*__t).__base.base___tuple_leaf____)
}

#[inline]
pub unsafe fn get_5_u32(__t: *mut TupleI32U32I32_3) -> *mut *mut Label {
    __tuple_leaf::<5, *mut Label>::get(&raw mut (*__t).__base.base___tuple_leaf_____)
}

#[inline]
pub unsafe fn get_5_byte_array(__t: *mut TupleI32ByteArrayI32) -> *mut i32 {
    __tuple_leaf::<5, i32>::get(&raw mut (*__t).__base.base___tuple_leaf_____)
}

#[inline]
pub unsafe fn get_6_u32(__t: *mut TupleI32U32I32_3) -> *mut *mut Label {
    __tuple_leaf::<6, *mut Label>::get(&raw mut (*__t).__base.base___tuple_leaf______)
}

#[inline]
pub unsafe fn get_6_byte_array(__t: *mut TupleI32ByteArrayI32) -> *mut u32 {
    __tuple_leaf::<6, u32>::get(&raw mut (*__t).__base.base___tuple_leaf______)
}

#[inline]
pub unsafe fn get_7(__t: *mut TupleI32ByteArrayI32) -> *mut u32 {
    __tuple_leaf::<7, u32>::get(&raw mut (*__t).__base.base___tuple_leaf_______)
}

#[inline]
pub unsafe fn get_8(__t: *mut TupleI32ByteArrayI32) -> *mut i32 {
    __tuple_leaf::<8, i32>::get(&raw mut (*__t).__base.base___tuple_leaf________)
}

#[inline]
pub unsafe fn get_9(__t: *mut TupleI32ByteArrayI32) -> *mut i32 {
    __tuple_leaf::<9, i32>::get(&raw mut (*__t).__base.base___tuple_leaf_________)
}

#[inline]
pub unsafe fn get_t_0_name_ref(__t: *const TupleWeakHomomorphicFixedArrayRefMove) -> *mut NameRef {
    __tuple_leaf::<0, *mut NameRef>::get_const_2(&raw const (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_t_0_load_op_kind(__t: *const TupleMemoryRepresentationAtomicMemoryOrder) -> *const LoadOpKind {
    __tuple_leaf::<0, LoadOpKind>::get_const(&raw const (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_t_1_load_op_kind(
    __t: *const TupleMemoryRepresentationAtomicMemoryOrder,
) -> *const MemoryRepresentation {
    __tuple_leaf::<1, MemoryRepresentation>::get_const(&raw const (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_t_1_input(__t: *const TupleInputMoveI32Input) -> *mut Input {
    __tuple_leaf::<1, *mut Input>::get_const_2(&raw const (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_t_2_load_op_kind(__t: *const TupleMemoryRepresentationAtomicMemoryOrder) -> *const WriteBarrierKind {
    __tuple_leaf::<2, WriteBarrierKind>::get_const(&raw const (*__t).__base.base___tuple_leaf__)
}

#[inline]
pub unsafe fn get_t_2_input(__t: *const TupleInputMoveI32Input) -> *mut Input {
    __tuple_leaf::<2, *mut Input>::get_const_2(&raw const (*__t).__base.base___tuple_leaf__)
}

#[inline]
pub unsafe fn get_t_3_load_op_kind(__t: *const TupleMemoryRepresentationAtomicMemoryOrder) -> *const optional<u8> {
    TupleLeafU8Optional3::get_const(&raw const (*__t).__base.base___tuple_leaf___)
}

#[inline]
pub unsafe fn get_t_3_input(__t: *const TupleInputMoveI32Input) -> *mut i32 {
    __tuple_leaf::<3, *mut i32>::get_const_2(&raw const (*__t).__base.base___tuple_leaf___)
}

#[inline]
pub unsafe fn get_t_4_load_op_kind(__t: *const TupleMemoryRepresentationAtomicMemoryOrder) -> *const i32 {
    __tuple_leaf::<4, i32>::get_const(&raw const (*__t).__base.base___tuple_leaf____)
}

#[inline]
pub unsafe fn get_t_4_input(__t: *const TupleInputMoveI32Input) -> *mut Input {
    __tuple_leaf::<4, *mut Input>::get_const_2(&raw const (*__t).__base.base___tuple_leaf____)
}

#[inline]
pub unsafe fn get_t_5_load_op_kind(__t: *const TupleMemoryRepresentationAtomicMemoryOrder) -> *const u8 {
    __tuple_leaf::<5, u8>::get_const(&raw const (*__t).__base.base___tuple_leaf_____)
}

#[inline]
pub unsafe fn get_t_5_input(__t: *const TupleInputMoveI32Input) -> *mut TaggedTaggedIndex {
    __tuple_leaf::<5, *mut TaggedTaggedIndex>::get_const_2(&raw const (*__t).__base.base___tuple_leaf_____)
}

#[inline]
pub unsafe fn get_t_6_load_op_kind(__t: *const TupleMemoryRepresentationAtomicMemoryOrder) -> *const bool {
    __tuple_leaf::<6, bool>::get_const(&raw const (*__t).__base.base___tuple_leaf______)
}

#[inline]
pub unsafe fn get_t_6_input(__t: *const TupleInputMoveI32Input) -> *mut Handle<FeedbackVector> {
    TupleLeafFeedbackVectorHandleMove6::get_const_2(&raw const (*__t).__base.base___tuple_leaf______)
}

#[inline]
pub unsafe fn get_t_7_load_op_kind(__t: *const TupleMemoryRepresentationAtomicMemoryOrder) -> *const TrustedPointerTag {
    __tuple_leaf::<7, TrustedPointerTag>::get_const(&raw const (*__t).__base.base___tuple_leaf_______)
}

#[inline]
pub unsafe fn get_t_7_input(
    __t: *const TupleInputMoveI32Input,
) -> *mut transform_view<ConstructWithSpreadArgsNoSpreadClosure> {
    TupleLeafI32IotaViewTransformViewMove7::get_const_2(&raw const (*__t).__base.base___tuple_leaf_______)
}

#[inline]
pub unsafe fn get_move_0_maglev_assembler_ptr_move(
    __t: *mut TupleRegisterSnapshotMoveRegisterRegister,
) -> *mut *mut MaglevAssembler {
    __tuple_leaf::<0, *mut *mut MaglevAssembler>::get_2(&raw mut (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_move_0_maglev_assembler_ptr(
    __t: *mut TupleRegisterSnapshotRegisterMaglevAssembler,
) -> *mut *mut MaglevAssembler {
    __tuple_leaf::<0, *mut MaglevAssembler>::get(&raw mut (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_move_0_register_snapshot(__t: *mut TupleRegisterRegisterRegister) -> *mut RegisterSnapshot {
    __tuple_leaf::<0, RegisterSnapshot>::get(&raw mut (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_move_1_maglev_assembler_ptr_move(
    __t: *mut TupleRegisterSnapshotMoveRegisterRegister,
) -> *mut RegisterSnapshot {
    __tuple_leaf::<1, *mut RegisterSnapshot>::get_2(&raw mut (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_move_1_maglev_assembler_ptr(
    __t: *mut TupleRegisterSnapshotRegisterMaglevAssembler,
) -> *mut RegisterSnapshot {
    __tuple_leaf::<1, RegisterSnapshot>::get(&raw mut (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_move_1_register_snapshot(__t: *mut TupleRegisterRegisterRegister) -> *mut register_x64::Register {
    __tuple_leaf::<1, register_x64::Register>::get(&raw mut (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_move_2_maglev_assembler_ptr_move(
    __t: *mut TupleRegisterSnapshotMoveRegisterRegister,
) -> *mut register_x64::Register {
    __tuple_leaf::<2, *mut register_x64::Register>::get_2(&raw mut (*__t).__base.base___tuple_leaf__)
}

#[inline]
pub unsafe fn get_move_2_maglev_assembler_ptr(
    __t: *mut TupleRegisterSnapshotRegisterMaglevAssembler,
) -> *mut register_x64::Register {
    __tuple_leaf::<2, register_x64::Register>::get(&raw mut (*__t).__base.base___tuple_leaf__)
}

#[inline]
pub unsafe fn get_move_2_register_snapshot(__t: *mut TupleRegisterRegisterRegister) -> *mut register_x64::Register {
    __tuple_leaf::<2, register_x64::Register>::get(&raw mut (*__t).__base.base___tuple_leaf__)
}

#[inline]
pub unsafe fn get_move_3_maglev_assembler_ptr_move(
    __t: *mut TupleRegisterSnapshotMoveRegisterRegister,
) -> *mut register_x64::Register {
    __tuple_leaf::<3, *mut register_x64::Register>::get_2(&raw mut (*__t).__base.base___tuple_leaf___)
}

#[inline]
pub unsafe fn get_move_3_maglev_assembler_ptr(
    __t: *mut TupleRegisterSnapshotRegisterMaglevAssembler,
) -> *mut register_x64::Register {
    __tuple_leaf::<3, register_x64::Register>::get(&raw mut (*__t).__base.base___tuple_leaf___)
}

#[inline]
pub unsafe fn get_move_3_register_snapshot(__t: *mut TupleRegisterRegisterRegister) -> *mut register_x64::Register {
    __tuple_leaf::<3, register_x64::Register>::get(&raw mut (*__t).__base.base___tuple_leaf___)
}

#[inline]
pub unsafe fn get_move_4_maglev_assembler_ptr_move(
    __t: *mut TupleRegisterSnapshotMoveRegisterRegister,
) -> *mut register_x64::Register {
    __tuple_leaf::<4, *mut register_x64::Register>::get_2(&raw mut (*__t).__base.base___tuple_leaf____)
}

#[inline]
pub unsafe fn get_move_4_maglev_assembler_ptr(
    __t: *mut TupleRegisterSnapshotRegisterMaglevAssembler,
) -> *mut register_x64::Register {
    __tuple_leaf::<4, register_x64::Register>::get(&raw mut (*__t).__base.base___tuple_leaf____)
}

#[inline]
pub unsafe fn get_move_4_register_snapshot(__t: *mut TupleRegisterRegisterRegister) -> *mut register_x64::Register {
    __tuple_leaf::<4, register_x64::Register>::get(&raw mut (*__t).__base.base___tuple_leaf____)
}

#[inline]
pub unsafe fn get_move_5_maglev_assembler_ptr_move(
    __t: *mut TupleRegisterSnapshotMoveRegisterRegister,
) -> *mut register_x64::Register {
    __tuple_leaf::<5, *mut register_x64::Register>::get_2(&raw mut (*__t).__base.base___tuple_leaf_____)
}

#[inline]
pub unsafe fn get_move_5_maglev_assembler_ptr(
    __t: *mut TupleRegisterSnapshotRegisterMaglevAssembler,
) -> *mut register_x64::Register {
    __tuple_leaf::<5, register_x64::Register>::get(&raw mut (*__t).__base.base___tuple_leaf_____)
}

#[inline]
pub unsafe fn get_move_5_register_snapshot(__t: *mut TupleRegisterRegisterRegister) -> *mut register_x64::Register {
    __tuple_leaf::<5, register_x64::Register>::get(&raw mut (*__t).__base.base___tuple_leaf_____)
}

#[inline]
pub unsafe fn get_move_6_maglev_assembler_ptr_move(
    __t: *mut TupleRegisterSnapshotMoveRegisterRegister,
) -> *mut register_x64::Register {
    __tuple_leaf::<6, *mut register_x64::Register>::get_2(&raw mut (*__t).__base.base___tuple_leaf______)
}

#[inline]
pub unsafe fn get_move_6_maglev_assembler_ptr(
    __t: *mut TupleRegisterSnapshotRegisterMaglevAssembler,
) -> *mut register_x64::Register {
    __tuple_leaf::<6, register_x64::Register>::get(&raw mut (*__t).__base.base___tuple_leaf______)
}

#[inline]
pub unsafe fn get_move_6_register_snapshot(__t: *mut TupleRegisterRegisterRegister) -> *mut *mut HasInPrototypeChain {
    __tuple_leaf::<6, *mut HasInPrototypeChain>::get(&raw mut (*__t).__base.base___tuple_leaf______)
}

#[inline]
pub unsafe fn get_move_7_maglev_assembler_ptr_move(
    __t: *mut TupleRegisterSnapshotMoveRegisterRegister,
) -> *mut *mut HasInPrototypeChain {
    __tuple_leaf::<7, *mut *mut HasInPrototypeChain>::get_2(&raw mut (*__t).__base.base___tuple_leaf_______)
}

#[inline]
pub unsafe fn get_move_7_maglev_assembler_ptr(
    __t: *mut TupleRegisterSnapshotRegisterMaglevAssembler,
) -> *mut *mut HasInPrototypeChain {
    __tuple_leaf::<7, *mut HasInPrototypeChain>::get(&raw mut (*__t).__base.base___tuple_leaf_______)
}

#[inline]
pub unsafe fn get_move_7_register_snapshot(__t: *mut TupleRegisterRegisterRegister) -> *mut ZoneLabelRef {
    __tuple_leaf::<7, ZoneLabelRef>::get(&raw mut (*__t).__base.base___tuple_leaf_______)
}

#[inline]
pub unsafe fn get_move_8_maglev_assembler_ptr_move(
    __t: *mut TupleRegisterSnapshotMoveRegisterRegister,
) -> *mut ZoneLabelRef {
    __tuple_leaf::<8, *mut ZoneLabelRef>::get_2(&raw mut (*__t).__base.base___tuple_leaf________)
}

#[inline]
pub unsafe fn get_move_8_maglev_assembler_ptr(
    __t: *mut TupleRegisterSnapshotRegisterMaglevAssembler,
) -> *mut ZoneLabelRef {
    __tuple_leaf::<8, ZoneLabelRef>::get(&raw mut (*__t).__base.base___tuple_leaf________)
}

#[inline]
pub unsafe fn get_move_8_register_snapshot(__t: *mut TupleRegisterRegisterRegister) -> *mut ZoneLabelRef {
    __tuple_leaf::<8, ZoneLabelRef>::get(&raw mut (*__t).__base.base___tuple_leaf________)
}

#[inline]
pub unsafe fn get_move_9_maglev_assembler_ptr_move(
    __t: *mut TupleRegisterSnapshotMoveRegisterRegister,
) -> *mut ZoneLabelRef {
    __tuple_leaf::<9, *mut ZoneLabelRef>::get_2(&raw mut (*__t).__base.base___tuple_leaf_________)
}

#[inline]
pub unsafe fn get_move_9_maglev_assembler_ptr(
    __t: *mut TupleRegisterSnapshotRegisterMaglevAssembler,
) -> *mut ZoneLabelRef {
    __tuple_leaf::<9, ZoneLabelRef>::get(&raw mut (*__t).__base.base___tuple_leaf_________)
}

#[inline]
pub unsafe fn make_tuple() -> tuple_5 { rt::zeroed!(tuple_5) }

#[inline]
pub unsafe fn make_tuple_label(ret: *mut TupleLoopLabel, __t: bool, __t_2: *mut LoopLabel, __t_3: *mut Label_2) {
    TupleLoopLabel::construct_with_u_bool(ret, __t, __t_2, __t_3);
}

#[inline]
pub unsafe fn make_tuple_u16(
    ret: *mut TupleI16U8,
    __t: i16,
    __t_2: i16,
    __t_3: u16,
    __t_4: *mut ZoneVector<u8>,
    __t_5: *mut i32,
    __t_6: *mut *mut Label,
    __t_7: *mut *mut Label,
) {
    TupleI16U8::construct(ret, __t, __t_2, __t_3, __t_4, __t_5, __t_6, __t_7);
}

#[inline]
pub unsafe fn make_tuple_u8_i16(
    ret: *mut TupleI16I32U8,
    __t: i16,
    __t_2: i16,
    __t_3: *mut ZoneVector<u8>,
    __t_4: *mut i32,
    __t_5: *mut *mut Label,
    __t_6: *mut i16,
    __t_7: *mut u32,
    __t_8: *mut u32,
    __t_9: *mut i16,
    __t_10: *mut i32,
    __t_11: *mut i16,
    __t_12: *mut u32,
    __t_13: *mut u32,
    __t_14: *mut *mut Label,
    __t_15: *mut u32,
    __t_16: *mut u32,
    __t_17: *mut *mut Label,
    __t_18: *mut u32,
    __t_19: *mut u32,
    __t_20: *mut *mut Label,
) {
    TupleI16I32U8::construct(
        ret, __t, __t_2, __t_3, __t_4, __t_5, __t_6, __t_7, __t_8, __t_9, __t_10, __t_11, __t_12, __t_13, __t_14,
        __t_15, __t_16, __t_17, __t_18, __t_19, __t_20,
    );
}

#[inline]
pub unsafe fn make_tuple_u8_label(
    ret: *mut TupleI16I32U8_2,
    __t: i16,
    __t_2: i16,
    __t_3: *mut ZoneVector<u8>,
    __t_4: *mut i32,
    __t_5: *mut *mut Label,
    __t_6: *mut *mut Label,
) {
    TupleI16I32U8_2::construct(ret, __t, __t_2, __t_3, __t_4, __t_5, __t_6);
}

#[inline]
pub unsafe fn forward_as_tuple_u32(
    __t: *mut u32,
    __t_2: *mut NodeType,
    __t_3: *mut PropertyConstness,
    __t_4: *mut PropertyKey,
    __t_5: *mut IsArrayLength,
    __t_6: *mut OptionalRef<MapRef>,
) -> TupleNodeTypeRef {
    TupleNodeTypeRef::new(__t, __t_2, __t_3, __t_4, __t_5, __t_6)
}

#[inline]
pub unsafe fn forward_as_tuple_maglev_assembler(
    __t: *mut *mut MaglevAssembler,
    __t_2: *mut RegisterSnapshot,
    __t_3: *mut register_x64::Register,
    __t_4: *mut register_x64::Register,
    __t_5: *mut register_x64::Register,
    __t_6: *mut register_x64::Register,
    __t_7: *mut register_x64::Register,
    __t_8: *mut *mut HasInPrototypeChain,
    __t_9: *mut ZoneLabelRef,
    __t_10: *mut ZoneLabelRef,
) -> TupleRegisterSnapshotMoveRegisterRegister {
    TupleRegisterSnapshotMoveRegisterRegister::new(__t, __t_2, __t_3, __t_4, __t_5, __t_6, __t_7, __t_8, __t_9, __t_10)
}

#[inline]
pub unsafe fn eq_operation(__x: *const tuple<Operation>, __y: *const tuple<Operation>) -> bool {
    __tuple_compare_equal_operation(__x, __y)
}

#[inline]
pub unsafe fn eq_operation_2(__x: *const tuple<Operation>, __y: *const tuple<*const Operation>) -> bool {
    __tuple_compare_equal_operation_2(__x, __y)
}

#[inline]
pub unsafe fn eq_bool(__x: *const tuple<bool>, __y: *const tuple<*mut bool>) -> bool {
    __tuple_compare_equal_bool_move_tuple(__x, __y)
}

#[inline]
pub unsafe fn eq_instruction_operand(
    __x: *const tuple_2<*const InstructionOperand, *const InstructionOperand>,
    __y: *const tuple_2<*const InstructionOperand, *const InstructionOperand>,
) -> bool {
    __tuple_compare_equal_instruction_operand_2(__x, __y)
}

#[inline]
pub unsafe fn eq_deoptimize_reason(
    __x: *const tuple_2<i32, DeoptimizeReason>,
    __y: *const tuple_2<*const i32, *const DeoptimizeReason>,
) -> bool {
    __tuple_compare_equal_i32_2(__x, __y)
}

#[inline]
pub unsafe fn eq_deoptimize_reason_2(
    __x: *const tuple_2<i32, DeoptimizeReason>,
    __y: *const tuple_2<i32, DeoptimizeReason>,
) -> bool {
    __tuple_compare_equal_i32_2_2(__x, __y)
}

#[inline]
pub unsafe fn eq_deoptimize_reason_move_tuple(
    __x: *const tuple<DeoptimizeReason>,
    __y: *const tuple<*mut DeoptimizeReason>,
) -> bool {
    __tuple_compare_equal_deoptimize_reason_move_tuple(__x, __y)
}

#[inline]
pub unsafe fn eq_map_ref(
    __x: *const tuple<ZoneCompactSet<MapRef>>,
    __y: *const tuple<*mut ZoneCompactSet<MapRef>>,
) -> bool {
    __tuple_compare_equal_map_ref_zone_compact_set_move_tuple(__x, __y)
}

#[inline]
pub unsafe fn eq_name_ref(__x: *const tuple<NameRef>, __y: *const tuple<*mut NameRef>) -> bool {
    __tuple_compare_equal_name_ref_ref_tuple(__x, __y)
}

#[inline]
pub unsafe fn eq_abort_reason(
    __x: *const tuple_2<AssertCondition, AbortReason>,
    __y: *const tuple_2<*mut AssertCondition, *mut AbortReason>,
) -> bool {
    __tuple_compare_equal_assert_condition_move_tuple(__x, __y)
}

#[inline]
pub unsafe fn eq_check_type_tuple(__x: *const tuple<CheckType>, __y: *const tuple<*const CheckType>) -> bool {
    __tuple_compare_equal_check_type_tuple_1_3(__x, __y)
}

#[inline]
pub unsafe fn eq_check_type(__x: *const TupleInstanceTypeCheckType_2, __y: *const TupleInstanceTypeCheckType) -> bool {
    __tuple_compare_equal_check_type_tuple_3(__x, __y)
}

#[inline]
pub unsafe fn eq_check_type_move(__x: *const TupleInstanceTypeCheckType_2, __y: *const TupleInstanceTypeRef) -> bool {
    __tuple_compare_equal_check_type_move_tuple_3(__x, __y)
}

#[inline]
pub unsafe fn eq_check_type_2(
    __x: *const TupleInstanceTypeCheckType_2,
    __y: *const TupleInstanceTypeCheckType_2,
) -> bool {
    __tuple_compare_equal_check_type_tuple_3_2(__x, __y)
}

#[inline]
pub unsafe fn eq_check_type_tuple_2(__x: *const tuple<CheckType>, __y: *const tuple<CheckType>) -> bool {
    __tuple_compare_equal_check_type_tuple_1_4(__x, __y)
}

#[inline]
pub unsafe fn eq_ieee754_function(
    __x: *const tuple<Float64Ieee754BinaryIeee754Function>,
    __y: *const tuple<*mut Float64Ieee754BinaryIeee754Function>,
) -> bool {
    __tuple_compare_equal_ieee754_function_move_tuple(__x, __y)
}

#[inline]
pub unsafe fn eq_ieee754_function_2(
    __x: *const tuple<Float64Ieee754UnaryIeee754Function>,
    __y: *const tuple<*mut Float64Ieee754UnaryIeee754Function>,
) -> bool {
    __tuple_compare_equal_ieee754_function_move_tuple_2(__x, __y)
}

#[inline]
pub unsafe fn eq_number_conversion_mode(
    __x: *const tuple<NumberConversionMode>,
    __y: *const tuple<*mut NumberConversionMode>,
) -> bool {
    __tuple_compare_equal_number_conversion_mode_move_tuple(__x, __y)
}

#[inline]
pub unsafe fn eq_string_equal_input_mode(
    __x: *const tuple<StringEqualInputMode>,
    __y: *const tuple<*mut StringEqualInputMode>,
) -> bool {
    __tuple_compare_equal_string_equal_input_mode_move_tuple(__x, __y)
}

#[inline]
pub unsafe fn eq_i32(__x: *const tuple_2<*mut ValueNode, i32>, __y: *const tuple_2<*mut ValueNode, i32>) -> bool {
    __tuple_compare_equal_tuple::<*mut ValueNode, i32, 1>(__x, __y)
}

// operator<=>

#[inline]
pub unsafe fn cmp_load_op_kind(
    __x: *const TupleMemoryRepresentationI32,
    __y: *const TupleMemoryRepresentationI32,
) -> strong_ordering {
    __tuple_compare_three_way_load_op_kind(
        __x,
        __y,
        integer_sequence_3::<usize> { _empty: 0, _of: std::marker::PhantomData },
    )
}

#[inline]
pub unsafe fn cmp_value_node(
    __x: *const tuple_2<*mut ValueNode, i32>,
    __y: *const tuple_2<*mut ValueNode, i32>,
) -> strong_ordering {
    __tuple_compare_three_way_value_node(
        __x,
        __y,
        IntegerSequence0::<usize> { _empty: 0, _of: std::marker::PhantomData },
    )
}

impl TupleCatBool0_1 {
    #[inline]
    pub unsafe fn call_object(
        this: *mut Self,
        mut __t: tuple<*mut bool>,
        __t0: *mut TupleWord32VObject,
    ) -> TupleObjectVMoveWord32 {
        forward_as_tuple_7::<*mut bool, *mut V<Object>, *mut V<WordWithBits<32>>, *mut V<WordWithBits<32>>>(
            get_0::<*mut bool>(&raw mut __t),
            get_0_3::<V<Object>, V<WordWithBits<32>>, V<WordWithBits<32>>>(__t0),
            get_1_2::<V<Object>, V<WordWithBits<32>>, V<WordWithBits<32>>>(__t0),
            get_2_2::<V<Object>, V<WordWithBits<32>>, V<WordWithBits<32>>>(__t0),
        )
    }
}

impl TupleCatMaglevAssembler1_2 {
    #[inline]
    pub unsafe fn call_register_snapshot(
        this: *mut Self,
        mut __t: tuple<*mut *mut MaglevAssembler>,
        __t0: *mut TupleRegisterRegisterRegister,
    ) -> TupleRegisterSnapshotMoveRegisterRegister {
        forward_as_tuple_maglev_assembler(
            get_0::<*mut *mut MaglevAssembler>(&raw mut __t),
            get_move_0_register_snapshot(__t0),
            get_move_1_register_snapshot(__t0),
            get_move_2_register_snapshot(__t0),
            get_move_3_register_snapshot(__t0),
            get_move_4_register_snapshot(__t0),
            get_move_5_register_snapshot(__t0),
            get_move_6_register_snapshot(__t0),
            get_move_7_register_snapshot(__t0),
            get_move_8_register_snapshot(__t0),
        )
    }
}

#[inline]
pub unsafe fn __tuple_cat_select_element_wise_5(
    __src: *mut TupleRegisterSnapshotMoveRegisterRegister,
    p2: IntegerSequence0_1_2_6,
) -> TupleRegisterSnapshotRegisterMaglevAssembler {
    TupleRegisterSnapshotRegisterMaglevAssembler::new(
        *get_move_0_maglev_assembler_ptr_move(__src),
        *get_move_1_maglev_assembler_ptr_move(__src),
        *get_move_2_maglev_assembler_ptr_move(__src),
        *get_move_3_maglev_assembler_ptr_move(__src),
        *get_move_4_maglev_assembler_ptr_move(__src),
        *get_move_5_maglev_assembler_ptr_move(__src),
        *get_move_6_maglev_assembler_ptr_move(__src),
        *get_move_7_maglev_assembler_ptr_move(__src),
        *get_move_8_maglev_assembler_ptr_move(__src),
        *get_move_9_maglev_assembler_ptr_move(__src),
    )
}

#[inline]
pub unsafe fn __tuple_cat_select_element_wise_usize(
    __src: *mut TupleRegisterSnapshotMoveCheckMapsWithMigrationAndDeopt,
    p2: IntegerSequence0_1_2_2,
) -> TupleRegisterSnapshotCheckMapsWithMigrationAndDeopt {
    TupleRegisterSnapshotCheckMapsWithMigrationAndDeopt::with_u_move_map_compare(
        *get_move_0_tuple_move::<
            *mut *mut MaglevAssembler,
            *mut RegisterSnapshot,
            *mut MapCompare,
            *mut CheckMapsWithMigrationAndDeopt,
        >(__src),
        *get_move_1_tuple_move::<
            *mut *mut MaglevAssembler,
            *mut RegisterSnapshot,
            *mut MapCompare,
            *mut CheckMapsWithMigrationAndDeopt,
        >(__src),
        get_move_2_tuple_move::<
            *mut *mut MaglevAssembler,
            *mut RegisterSnapshot,
            *mut MapCompare,
            *mut CheckMapsWithMigrationAndDeopt,
        >(__src),
        *get_move_3_tuple_move::<
            *mut *mut MaglevAssembler,
            *mut RegisterSnapshot,
            *mut MapCompare,
            *mut CheckMapsWithMigrationAndDeopt,
        >(__src),
    )
}

#[inline]
pub unsafe fn __tuple_cat_select_element_wise_maglev_assembler(
    __src: *mut TupleRegisterSnapshotMoveMapCompare,
    p2: IntegerSequence0_1_2_3,
) -> TupleRegisterSnapshotMapCompare {
    TupleRegisterSnapshotMapCompare::with_u_maglev_assembler(
        *get_move_0_move::<
            *mut *mut MaglevAssembler,
            *mut RegisterSnapshot,
            *mut ZoneLabelRef,
            *mut MapCompare,
            *mut CheckMapsWithMigration,
        >(__src),
        *get_move_1_move::<
            *mut *mut MaglevAssembler,
            *mut RegisterSnapshot,
            *mut ZoneLabelRef,
            *mut MapCompare,
            *mut CheckMapsWithMigration,
        >(__src),
        *get_move_2_move::<
            *mut *mut MaglevAssembler,
            *mut RegisterSnapshot,
            *mut ZoneLabelRef,
            *mut MapCompare,
            *mut CheckMapsWithMigration,
        >(__src),
        get_move_3_move::<
            *mut *mut MaglevAssembler,
            *mut RegisterSnapshot,
            *mut ZoneLabelRef,
            *mut MapCompare,
            *mut CheckMapsWithMigration,
        >(__src),
        *get_move_4_move::<
            *mut *mut MaglevAssembler,
            *mut RegisterSnapshot,
            *mut ZoneLabelRef,
            *mut MapCompare,
            *mut CheckMapsWithMigration,
        >(__src),
    )
}

#[inline]
pub unsafe fn tuple_cat(
    __t0: *mut tuple<*mut MaglevAssembler>,
    __tpls: *mut TupleRegisterRegisterRegister,
) -> TupleRegisterSnapshotRegisterMaglevAssembler {
    __tuple_cat_select_element_wise_5(
        &mut TupleCatTuple0::call_tuple::<
            *mut MaglevAssembler,
            *mut TupleRegisterRegisterRegister,
            TupleRegisterSnapshotMoveRegisterRegister,
            IntegerSequence0_1_2_7,
            TupleRegisterRegisterRegister,
        >(&mut rt::zeroed!(TupleCatTuple0), rt::zeroed!(tuple_5), __t0, __tpls),
        rt::zeroed!(IntegerSequence0_1_2_6),
    )
}

#[inline]
pub unsafe fn tuple_cat_2(
    __t0: *mut tuple<*mut MaglevAssembler>,
    __tpls: *mut TupleMapCompare,
) -> TupleRegisterSnapshotCheckMapsWithMigrationAndDeopt {
    __tuple_cat_select_element_wise_usize(
        &mut TupleCatTuple0::call_tuple::<
            *mut MaglevAssembler,
            *mut TupleMapCompare,
            TupleRegisterSnapshotMoveCheckMapsWithMigrationAndDeopt,
            IntegerSequence0_1_2,
            TupleMapCompare,
        >(&mut rt::zeroed!(TupleCatTuple0), rt::zeroed!(tuple_5), __t0, __tpls),
        rt::zeroed!(IntegerSequence0_1_2_2),
    )
}

#[inline]
pub unsafe fn tuple_cat_3(
    __t0: *mut tuple<*mut MaglevAssembler>,
    __tpls: *mut TupleZoneLabelRefMapCompare,
) -> TupleRegisterSnapshotMapCompare {
    __tuple_cat_select_element_wise_maglev_assembler(
        &mut TupleCatTuple0::call_tuple::<
            *mut MaglevAssembler,
            *mut TupleZoneLabelRefMapCompare,
            TupleRegisterSnapshotMoveMapCompare,
            IntegerSequence0_1_2_2,
            TupleZoneLabelRefMapCompare,
        >(&mut rt::zeroed!(TupleCatTuple0), rt::zeroed!(tuple_5), __t0, __tpls),
        rt::zeroed!(IntegerSequence0_1_2_3),
    )
}

#[inline]
pub unsafe fn __apply_tuple_impl_deref_closure(
    __f: *mut TupleIteratorDerefClosure<TreeConstIteratorBlock, *mut *mut Block>,
    __t: *const tuple_2<TreeConstIteratorBlock, *mut *mut Block>,
    p3: IntegerSequence0<usize>,
) -> tuple_2<*const *const Block, *mut *mut Block> {
    __invoke_13::<
        TupleIteratorDerefClosure<TreeConstIteratorBlock, *mut *mut Block>,
        *const TreeConstIteratorBlock,
        *mut *mut Block,
        tuple_2<*const *const Block, *mut *mut Block>,
        TreeConstIteratorBlock,
        *mut *mut Block,
        0,
        0,
        0,
        0,
        0,
        0,
    >(
        __f,
        get_t_0_tuple_2::<TreeConstIteratorBlock, *mut *mut Block>(__t),
        *get_t_1_tuple_2::<TreeConstIteratorBlock, *mut *mut Block>(__t),
    )
}

#[inline]
pub unsafe fn __apply_tuple_impl_hash_node_closure(
    __f: *mut HashNodeClosure<ThrowReferenceErrorIfTdzHole>,
    __t: *mut tuple<NameRef>,
    p3: IntegerSequenceUsize,
) -> usize {
    __invoke_hash_node_closure(__f, get_move_0_tuple_move_3::<NameRef>(__t))
}

#[inline]
pub unsafe fn __apply_tuple_impl_try_cse_closure(
    __f: *mut CommonSubexpressionEliminationProcessorTryCSEClosureNewConsString,
    __t: tuple_5,
    p3: integer_sequence<usize>,
) -> *mut NewConsString {
    __invoke(__f)
}

#[inline]
pub unsafe fn __apply_tuple_impl_try_cse_closure_2(
    __f: *mut CommonSubexpressionEliminationProcessorTryCSEClosure<Float64ToSilencedFloat64>,
    __t: tuple_5,
    p3: integer_sequence<usize>,
) -> *mut Float64ToSilencedFloat64 {
    __invoke_2(__f)
}

#[inline]
pub unsafe fn __apply_tuple_impl_for_each_operand_closure(
    __f: *mut BytecodeOperandsBaseForEachOperandClosurePushBacktrackForEachOperandOfTypeClosure,
    __t: *const TupleBytecodeOperandNamesOperand_2<integral_constant<BytecodeOperandNamesOperandPushBacktrack>>,
    p3: IntegerSequenceUsize,
) {
    __invoke_for_each_operand_closure(
        __f,
        *get_t_0_bytecode_operand_names_operand::<BytecodeOperandNamesOperandPushBacktrack>(__t),
    );
}

#[inline]
pub unsafe fn __apply_tuple_impl_get_argument_values_as_tuple_closure(
    ret: *mut TupleU8ZoneVector,
    __f: *mut GetArgumentValuesAsTupleClosure<BytecodeOperandsCheckBitInTable>,
    __t: *const TupleBytecodeOperandNamesOperandTable,
    p3: IntegerSequence0<usize>,
) {
    __invoke_move_6::<
        TupleU8ZoneVector,
        GetArgumentValuesAsTupleClosure<BytecodeOperandsCheckBitInTable>,
        integral_constant<BytecodeOperandNamesOperandCheckBitInTable>,
        integral_constant<BytecodeOperandNamesOperandCheckBitInTable>,
        integral_constant<BytecodeOperandNamesOperandCheckBitInTable>,
        integral_constant<BytecodeOperandNamesOperandCheckBitInTable>,
    >(
        ret,
        __f,
        *get_t_2::<BytecodeOperandNamesOperandCheckBitInTable, 0>(__t),
        *get_t_2::<BytecodeOperandNamesOperandCheckBitInTable, 1>(__t),
    );
}

#[inline]
pub unsafe fn __apply_tuple_impl_get_argument_values_as_tuple_closure_bytecode_operand_names_operand(
    ret: *mut TupleI16I32U8_2,
    __f: *mut GetArgumentValuesAsTupleClosure<BytecodeOperandsSkipUntilBitInTable>,
    __t: *const TupleBytecodeOperandNamesOperandTable_2,
    p3: IntegerSequenceUsize1,
) {
    __invoke_bytecode_operand_names_operand_get_argument_values_as_tuple_closure(
        ret,
        __f,
        *get_t_bytecode_operand_names_operand_integral_constant_bytecode_operand_names_operand_integral_constant_tuple::<
            BytecodeOperandNamesOperandSkipUntilBitInTable,
            0,
        >(__t),
        *get_t_bytecode_operand_names_operand_integral_constant_bytecode_operand_names_operand_integral_constant_tuple::<
            BytecodeOperandNamesOperandSkipUntilBitInTable,
            1,
        >(__t),
        *get_t_bytecode_operand_names_operand_integral_constant_bytecode_operand_names_operand_integral_constant_tuple::<
            BytecodeOperandNamesOperandSkipUntilBitInTable,
            2,
        >(__t),
        *get_t_bytecode_operand_names_operand_integral_constant_bytecode_operand_names_operand_integral_constant_tuple::<
            BytecodeOperandNamesOperandSkipUntilBitInTable,
            3,
        >(__t),
        *get_t_bytecode_operand_names_operand_integral_constant_bytecode_operand_names_operand_integral_constant_tuple::<
            BytecodeOperandNamesOperandSkipUntilBitInTable,
            4,
        >(__t),
        *get_t_bytecode_operand_names_operand_integral_constant_bytecode_operand_names_operand_integral_constant_tuple::<
            BytecodeOperandNamesOperandSkipUntilBitInTable,
            5,
        >(__t),
    );
}

#[inline]
pub unsafe fn __apply_tuple_impl_get_argument_values_as_tuple_closure_bytecode_operand_names_operand_2(
    __f: *mut GetArgumentValuesAsTupleClosure<BytecodeOperandsSkipUntilChar>,
    __t: *const crate::lib::tuple::TupleBytecodeOperandNamesOperandCharacter,
    p3: IntegerSequenceUsize1,
) -> TupleI16I32U16_2 {
    __invoke_bytecode_operand_names_operand_2::<
        GetArgumentValuesAsTupleClosure<BytecodeOperandsSkipUntilChar>,
        BytecodeOperandNamesOperandSkipUntilChar,
        u16,
        *mut Label,
    >(
        __f,
        *get_t_bytecode_operand_names_operand_integral_constant_bytecode_operand_names_operand_integral_constant_tuple::<
            BytecodeOperandNamesOperandSkipUntilChar,
            0,
        >(__t),
        *get_t_bytecode_operand_names_operand_integral_constant_bytecode_operand_names_operand_integral_constant_tuple::<
            BytecodeOperandNamesOperandSkipUntilChar,
            1,
        >(__t),
        *get_t_bytecode_operand_names_operand_integral_constant_bytecode_operand_names_operand_integral_constant_tuple::<
            BytecodeOperandNamesOperandSkipUntilChar,
            2,
        >(__t),
        *get_t_bytecode_operand_names_operand_integral_constant_bytecode_operand_names_operand_integral_constant_tuple::<
            BytecodeOperandNamesOperandSkipUntilChar,
            3,
        >(__t),
        *get_t_bytecode_operand_names_operand_integral_constant_bytecode_operand_names_operand_integral_constant_tuple::<
            BytecodeOperandNamesOperandSkipUntilChar,
            4,
        >(__t),
        *get_t_bytecode_operand_names_operand_integral_constant_bytecode_operand_names_operand_integral_constant_tuple::<
            BytecodeOperandNamesOperandSkipUntilChar,
            5,
        >(__t),
    )
}

#[inline]
pub unsafe fn __apply_tuple_impl_get_argument_values_as_tuple_closure_get_argument_values_as_tuple_closure(
    ret: *mut TupleI16U8,
    __f: *mut GetArgumentValuesAsTupleClosure<BytecodeOperandsSkipUntilGtOrNotBitInTable>,
    __t: *const TupleBytecodeOperandNamesOperandBytecodeOperandNamesOperandIntegralConstantTable,
    p3: IntegerSequence0_2_2<usize>,
) {
    __invoke_bytecode_operand_names_operand_bytecode_operand_names_operand_get_argument_values_as_tuple_closure(
        ret,
        __f,
        *get_t_bytecode_operand_names_operand_integral_constant_bytecode_operand_names_operand_integral_constant::<
            BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable,
            0,
        >(__t),
        *get_t_bytecode_operand_names_operand_integral_constant_bytecode_operand_names_operand_integral_constant::<
            BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable,
            1,
        >(__t),
        *get_t_bytecode_operand_names_operand_integral_constant_bytecode_operand_names_operand_integral_constant::<
            BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable,
            2,
        >(__t),
        *get_t_bytecode_operand_names_operand_integral_constant_bytecode_operand_names_operand_integral_constant::<
            BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable,
            3,
        >(__t),
        *get_t_bytecode_operand_names_operand_integral_constant_bytecode_operand_names_operand_integral_constant::<
            BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable,
            4,
        >(__t),
        *get_t_bytecode_operand_names_operand_integral_constant_bytecode_operand_names_operand_integral_constant::<
            BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable,
            5,
        >(__t),
        *get_t_bytecode_operand_names_operand_integral_constant_bytecode_operand_names_operand_integral_constant::<
            BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable,
            6,
        >(__t),
    );
}

#[inline]
pub unsafe fn __apply_tuple_impl_get_argument_values_as_tuple_closure_7_12(
    ret: *mut TupleI16I32U8,
    __f: *mut GetArgumentValuesAsTupleClosure<BytecodeOperandsSkipUntilOneOfMasked3>,
    __t: *const TupleBytecodeOperandNamesOperandBytecodeOperandNamesOperandIntegralConstantBytecodeOperandNamesOperandIntegralConstant,
    p3: IntegerSequenceUsize1_6_3,
) {
    __invoke_bytecode_operand_names_operand_bytecode_operand_names_operand_bytecode_operand_names_operand(
        ret,
        __f,
        *get_t_bytecode_operand_names_operand_integral_constant_bytecode_operand_names_operand_integral_constant_2::<0>(
            __t,
        ),
        *get_t_bytecode_operand_names_operand_integral_constant_bytecode_operand_names_operand_integral_constant_2::<1>(
            __t,
        ),
        *get_t_bytecode_operand_names_operand_integral_constant_bytecode_operand_names_operand_integral_constant_2::<2>(
            __t,
        ),
        *get_t_bytecode_operand_names_operand_integral_constant_bytecode_operand_names_operand_integral_constant_2::<3>(
            __t,
        ),
        *get_t_bytecode_operand_names_operand_integral_constant_bytecode_operand_names_operand_integral_constant_2::<4>(
            __t,
        ),
        *get_t_bytecode_operand_names_operand_integral_constant_bytecode_operand_names_operand_integral_constant_2::<5>(
            __t,
        ),
        *get_t_bytecode_operand_names_operand_integral_constant_bytecode_operand_names_operand_integral_constant_2::<6>(
            __t,
        ),
        *get_t_bytecode_operand_names_operand_integral_constant_bytecode_operand_names_operand_integral_constant_2::<7>(
            __t,
        ),
        *get_t_bytecode_operand_names_operand_integral_constant_bytecode_operand_names_operand_integral_constant_2::<8>(
            __t,
        ),
        *get_t_bytecode_operand_names_operand_integral_constant_bytecode_operand_names_operand_integral_constant_2::<9>(
            __t,
        ),
        *get_t_bytecode_operand_names_operand_integral_constant_bytecode_operand_names_operand_integral_constant_2::<10>(
            __t,
        ),
        *get_t_bytecode_operand_names_operand_integral_constant_bytecode_operand_names_operand_integral_constant_2::<11>(
            __t,
        ),
        *get_t_bytecode_operand_names_operand_integral_constant_bytecode_operand_names_operand_integral_constant_2::<12>(
            __t,
        ),
        *get_t_bytecode_operand_names_operand_integral_constant_bytecode_operand_names_operand_integral_constant_2::<13>(
            __t,
        ),
        *get_t_bytecode_operand_names_operand_integral_constant_bytecode_operand_names_operand_integral_constant_2::<14>(
            __t,
        ),
        *get_t_bytecode_operand_names_operand_integral_constant_bytecode_operand_names_operand_integral_constant_2::<15>(
            __t,
        ),
        *get_t_bytecode_operand_names_operand_integral_constant_bytecode_operand_names_operand_integral_constant_2::<16>(
            __t,
        ),
        *get_t_bytecode_operand_names_operand_integral_constant_bytecode_operand_names_operand_integral_constant_2::<17>(
            __t,
        ),
        *get_t_bytecode_operand_names_operand_integral_constant_bytecode_operand_names_operand_integral_constant_2::<18>(
            __t,
        ),
        *get_t_bytecode_operand_names_operand_integral_constant_bytecode_operand_names_operand_integral_constant_2::<19>(
            __t,
        ),
    );
}

#[inline]
pub unsafe fn __apply_tuple_impl_get_argument_values_as_tuple_closure_7_get_argument_values_as_tuple_closure(
    __f: *mut GetArgumentValuesAsTupleClosure<BytecodeOperandsSkipUntilOneOfMasked>,
    __t: *const TupleBytecodeOperandNamesOperandBytecodeOperandNamesOperandIntegralConstantBytecodeOperandNamesOperand,
    p3: IntegerSequenceUsize1_6,
) -> TupleI16U32Label {
    __invoke_bytecode_operand_names_operand_bytecode_operand_names_operand_2::<
        GetArgumentValuesAsTupleClosure<BytecodeOperandsSkipUntilOneOfMasked>,
        *mut Label,
    >(
        __f,
        *get_t_bytecode_operand_names_operand_integral_constant_bytecode_operand_names_operand_integral_constant_3::<0>(
            __t,
        ),
        *get_t_bytecode_operand_names_operand_integral_constant_bytecode_operand_names_operand_integral_constant_3::<1>(
            __t,
        ),
        *get_t_bytecode_operand_names_operand_integral_constant_bytecode_operand_names_operand_integral_constant_3::<2>(
            __t,
        ),
        *get_t_bytecode_operand_names_operand_integral_constant_bytecode_operand_names_operand_integral_constant_3::<3>(
            __t,
        ),
        *get_t_bytecode_operand_names_operand_integral_constant_bytecode_operand_names_operand_integral_constant_3::<4>(
            __t,
        ),
        *get_t_bytecode_operand_names_operand_integral_constant_bytecode_operand_names_operand_integral_constant_3::<5>(
            __t,
        ),
        *get_t_bytecode_operand_names_operand_integral_constant_bytecode_operand_names_operand_integral_constant_3::<6>(
            __t,
        ),
        *get_t_bytecode_operand_names_operand_integral_constant_bytecode_operand_names_operand_integral_constant_3::<7>(
            __t,
        ),
        *get_t_bytecode_operand_names_operand_integral_constant_bytecode_operand_names_operand_integral_constant_3::<8>(
            __t,
        ),
        *get_t_bytecode_operand_names_operand_integral_constant_bytecode_operand_names_operand_integral_constant_3::<9>(
            __t,
        ),
        *get_t_bytecode_operand_names_operand_integral_constant_bytecode_operand_names_operand_integral_constant_3::<10>(
            __t,
        ),
        *get_t_bytecode_operand_names_operand_integral_constant_bytecode_operand_names_operand_integral_constant_3::<11>(
            __t,
        ),
    )
}

#[inline]
pub unsafe fn __apply_tuple_impl_fn_5(
    __f: Option<
        unsafe fn(*mut MaglevAssembler, RegisterSnapshot, u8, u8, u8, u8, u8, *mut HasInPrototypeChain, usize, usize),
    >,
    __t: *mut TupleRegisterSnapshotRegisterMaglevAssembler,
    p3: IntegerSequence0_2_3<usize>,
) {
    __invoke_register_snapshot_register_register(
        __f,
        *get_move_0_maglev_assembler_ptr(__t),
        *get_move_1_maglev_assembler_ptr(__t),
        *get_move_2_maglev_assembler_ptr(__t),
        *get_move_3_maglev_assembler_ptr(__t),
        *get_move_4_maglev_assembler_ptr(__t),
        *get_move_5_maglev_assembler_ptr(__t),
        *get_move_6_maglev_assembler_ptr(__t),
        *get_move_7_maglev_assembler_ptr(__t),
        *get_move_8_maglev_assembler_ptr(__t),
        *get_move_9_maglev_assembler_ptr(__t),
    );
}

#[inline]
pub unsafe fn __apply_tuple_impl_fn_maglev_assembler(
    __f: Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, MapCompare, *mut CheckMapsWithMigrationAndDeopt)>,
    __t: *mut TupleRegisterSnapshotCheckMapsWithMigrationAndDeopt,
    p3: IntegerSequence0_2<usize>,
) {
    __invoke_register_snapshot_maglev_assembler(
        __f,
        *get_move_0_tuple_move_2::<
            *mut MaglevAssembler,
            RegisterSnapshot,
            MapCompare,
            *mut CheckMapsWithMigrationAndDeopt,
        >(__t),
        *get_move_1_tuple_move_2::<
            *mut MaglevAssembler,
            RegisterSnapshot,
            MapCompare,
            *mut CheckMapsWithMigrationAndDeopt,
        >(__t),
        get_move_2_tuple_move_2::<
            *mut MaglevAssembler,
            RegisterSnapshot,
            MapCompare,
            *mut CheckMapsWithMigrationAndDeopt,
        >(__t),
        *get_move_3_tuple_move_2::<
            *mut MaglevAssembler,
            RegisterSnapshot,
            MapCompare,
            *mut CheckMapsWithMigrationAndDeopt,
        >(__t),
    );
}

#[inline]
pub unsafe fn __apply_tuple_impl_fn_fn(
    __f: Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, usize, MapCompare, *mut CheckMapsWithMigration)>,
    __t: *mut TupleRegisterSnapshotMapCompare,
    p3: integer_sequence_3<usize>,
) {
    __invoke_register_snapshot_fn(
        __f,
        *get_move_0_4::<*mut MaglevAssembler, RegisterSnapshot, ZoneLabelRef, MapCompare, *mut CheckMapsWithMigration>(
            __t,
        ),
        *get_move_1_5::<*mut MaglevAssembler, RegisterSnapshot, ZoneLabelRef, MapCompare, *mut CheckMapsWithMigration>(
            __t,
        ),
        *get_move_2_4::<*mut MaglevAssembler, RegisterSnapshot, ZoneLabelRef, MapCompare, *mut CheckMapsWithMigration>(
            __t,
        ),
        get_move_3::<*mut MaglevAssembler, RegisterSnapshot, ZoneLabelRef, MapCompare, *mut CheckMapsWithMigration>(
            __t,
        ),
        *get_move_4::<*mut MaglevAssembler, RegisterSnapshot, ZoneLabelRef, MapCompare, *mut CheckMapsWithMigration>(
            __t,
        ),
    );
}

#[inline]
pub unsafe fn apply_deref_closure(
    __f: *mut TupleIteratorDerefClosure<TreeConstIteratorBlock, *mut *mut Block>,
    __t: *const tuple_2<TreeConstIteratorBlock, *mut *mut Block>,
) -> tuple_2<*const *const Block, *mut *mut Block> {
    __apply_tuple_impl_deref_closure(__f, __t, rt::zeroed!(IntegerSequence0<usize>))
}

#[inline]
pub unsafe fn apply_hash_node_closure(
    __f: *mut HashNodeClosure<ThrowReferenceErrorIfTdzHole>,
    __t: *mut tuple<NameRef>,
) -> usize {
    __apply_tuple_impl_hash_node_closure(__f, __t, rt::zeroed!(IntegerSequenceUsize))
}

#[inline]
pub unsafe fn apply_try_cse_closure(
    __f: *mut CommonSubexpressionEliminationProcessorTryCSEClosureNewConsString,
    __t: tuple_5,
) -> *mut NewConsString {
    __apply_tuple_impl_try_cse_closure(__f, __t, rt::zeroed!(integer_sequence<usize>))
}

#[inline]
pub unsafe fn apply_try_cse_closure_2(
    __f: *mut CommonSubexpressionEliminationProcessorTryCSEClosure<Float64ToSilencedFloat64>,
    __t: tuple_5,
) -> *mut Float64ToSilencedFloat64 {
    __apply_tuple_impl_try_cse_closure_2(__f, __t, rt::zeroed!(integer_sequence<usize>))
}

#[inline]
pub unsafe fn apply_for_each_operand_closure(
    __f: *mut BytecodeOperandsBaseForEachOperandClosurePushBacktrackForEachOperandOfTypeClosure,
    __t: *const TupleBytecodeOperandNamesOperand_2<integral_constant<BytecodeOperandNamesOperandPushBacktrack>>,
) {
    __apply_tuple_impl_for_each_operand_closure(__f, __t, rt::zeroed!(IntegerSequenceUsize));
}

#[inline]
pub unsafe fn apply_get_argument_values_as_tuple_closure(
    ret: *mut TupleU8ZoneVector,
    __f: *mut GetArgumentValuesAsTupleClosure<BytecodeOperandsCheckBitInTable>,
    __t: *const TupleBytecodeOperandNamesOperandTable,
) {
    __apply_tuple_impl_get_argument_values_as_tuple_closure(ret, __f, __t, rt::zeroed!(IntegerSequence0<usize>));
}

#[inline]
pub unsafe fn apply_get_argument_values_as_tuple_closure_2(
    ret: *mut TupleI16I32U8_2,
    __f: *mut GetArgumentValuesAsTupleClosure<BytecodeOperandsSkipUntilBitInTable>,
    __t: *const TupleBytecodeOperandNamesOperandTable_2,
) {
    __apply_tuple_impl_get_argument_values_as_tuple_closure_bytecode_operand_names_operand(
        ret,
        __f,
        __t,
        rt::zeroed!(IntegerSequenceUsize1),
    );
}

#[inline]
pub unsafe fn apply_get_argument_values_as_tuple_closure_3(
    ret: *mut TupleI16U8,
    __f: *mut GetArgumentValuesAsTupleClosure<BytecodeOperandsSkipUntilGtOrNotBitInTable>,
    __t: *const TupleBytecodeOperandNamesOperandBytecodeOperandNamesOperandIntegralConstantTable,
) {
    __apply_tuple_impl_get_argument_values_as_tuple_closure_get_argument_values_as_tuple_closure(
        ret,
        __f,
        __t,
        rt::zeroed!(IntegerSequence0_2_2<usize>),
    );
}

#[inline]
pub unsafe fn apply_get_argument_values_as_tuple_closure_4(
    ret: *mut TupleI16I32U8,
    __f: *mut GetArgumentValuesAsTupleClosure<BytecodeOperandsSkipUntilOneOfMasked3>,
    __t: *const TupleBytecodeOperandNamesOperandBytecodeOperandNamesOperandIntegralConstantBytecodeOperandNamesOperandIntegralConstant,
) {
    __apply_tuple_impl_get_argument_values_as_tuple_closure_7_12(ret, __f, __t, rt::zeroed!(IntegerSequenceUsize1_6_3));
}

#[inline]
pub unsafe fn apply_fn(
    __f: Option<
        unsafe fn(*mut MaglevAssembler, RegisterSnapshot, u8, u8, u8, u8, u8, *mut HasInPrototypeChain, usize, usize),
    >,
    __t: *mut TupleRegisterSnapshotRegisterMaglevAssembler,
) {
    __apply_tuple_impl_fn_5(__f, __t, rt::zeroed!(IntegerSequence0_2_3<usize>));
}

#[inline]
pub unsafe fn apply_fn_2(
    __f: Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, MapCompare, *mut CheckMapsWithMigrationAndDeopt)>,
    __t: *mut TupleRegisterSnapshotCheckMapsWithMigrationAndDeopt,
) {
    __apply_tuple_impl_fn_maglev_assembler(__f, __t, rt::zeroed!(IntegerSequence0_2<usize>));
}

#[inline]
pub unsafe fn apply_fn_3(
    __f: Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, usize, MapCompare, *mut CheckMapsWithMigration)>,
    __t: *mut TupleRegisterSnapshotMapCompare,
) {
    __apply_tuple_impl_fn_fn(__f, __t, rt::zeroed!(integer_sequence_3<usize>));
}
