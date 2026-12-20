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
    Closure, CmpUnspecifiedParam, SYNTH_THREE_WAY_STATIC, eq_strong_ordering_2, eq_weak_ordering, strong_ordering,
    weak_ordering,
};
use crate::lib::memory::{allocator, default_delete, shared_ptr, unique_ptr};
use crate::lib::optional::{OptionalMoveBaseOperationStateLiveness, optional, optional_2};
use crate::lib::ranges::transform_view;
use crate::lib::thread::__thread_struct;
use crate::lib::tree::{__tree_const_iterator, __tree_node};
use crate::lib::tuple::{
    TupleArray, TupleBoolLoopLabel, TupleBoolMoveObjectWord32,
    TupleBytecodeOperandNamesOperandBytecodeOperandNamesOperandCharacter,
    TupleBytecodeOperandNamesOperandBytecodeOperandNamesOperandTable, TupleBytecodeOperandNamesOperandCpOffsetTable,
    TupleBytecodeOperandNamesOperandIntegralConstant, TupleBytecodeOperandNamesOperand_2, TupleConstOrV,
    TupleI16I32U16_2, TupleI16I32U8, TupleI16U32Label, TupleI16U8, TupleI32I32Label_2, TupleI32I32U32,
    TupleI32IotaView, TupleI32NodeType, TupleI32_2, TupleImplBlock, TupleImplI16I32U8, TupleImplI16U8,
    TupleImplLoopLabel, TupleImplRegisterRegisterRegisterSnapshot, TupleImplRegisterSnapshotUsize, TupleImplU32,
    TupleImplU8, TupleImplUsize, TupleImplWord32ConstOrVObject, TupleImplWord32ConstOrVWord32,
    TupleImplWord32SmallVectorWord32, TupleImplWord64ConstOrV, TupleInputMoveInputInput,
    TupleInputTaggedIndexTaggedI32, TupleInputTaggedIndexTaggedTaggedIndex, TupleLeafBlock, TupleLeafThreadStruct,
    TupleLeafU8_1, TupleLeafValueType, TupleLeafWord32_0, TupleLeafWord32_1, TupleLoadOpKindRegisterRepresentation,
    TupleLoadOpKindWriteBarrierKind, TupleMaglevAssemblerCheckMapsWithMigration,
    TupleMaglevAssemblerMoveCheckMapsWithMigration, TupleMaglevAssemblerMoveRegisterRegister_2,
    TupleMaglevAssemblerRegisterRegister_2, TupleObjectWord32ConstOrV, TupleObjectWord32V, TupleObjectWord64ConstOrV,
    TupleOperationStateLiveness, TupleRegisterSnapshotRegisterRegister, TupleStructTypeCheckForNull, TupleU32Ref,
    TupleVV, TupleWasmCode, __forward_args, __tuple_cat, __tuple_compare_equal,
    __tuple_compare_equal_assert_condition_1_tuple, __tuple_compare_equal_tuple, __tuple_impl_3, __tuple_leaf,
    forward_as_tuple_6, get_0_4, get_0_move, get_0_tuple, get_0_tuple_2, get_1_4, get_1_move, get_1_tuple,
    get_1_tuple_2, get_2_3, get_2_move, get_2_tuple, get_2_tuple_2, get_3, get_3_move, get_3_tuple, get_3_tuple_2,
    get_4, get_4_2, get_copy_0, get_copy_0_11, get_copy_0_2, get_copy_0_3, get_copy_0_5, get_copy_0_6,
    get_copy_0_tuple, get_copy_0_tuple_3, get_copy_1, get_copy_1_2, get_copy_1_3, get_copy_1_5, get_copy_1_6,
    get_copy_1_move_2, get_copy_1_tuple, get_copy_1_tuple_3, get_copy_2_2, get_copy_2_4, get_copy_2_5, get_copy_2_6,
    get_copy_2_move, get_copy_2_tuple, get_copy_3_2, get_copy_3_3, get_copy_3_4, get_copy_3_tuple, get_copy_4_2,
    get_copy_4_tuple, get_copy_5, get_copy_bytecode_operand_names_operand,
    get_copy_bytecode_operand_names_operand_bytecode_operand_names_operand_bytecode_operand_names_operand,
    get_copy_bytecode_operand_names_operand_bytecode_operand_names_operand_bytecode_operand_names_operand_2,
    get_copy_bytecode_operand_names_operand_bytecode_operand_names_operand_bytecode_operand_names_operand_3,
    get_copy_bytecode_operand_names_operand_bytecode_operand_names_operand_bytecode_operand_names_operand_tuple,
    get_copy_bytecode_operand_names_operand_tuple, get_copy_tuple_2, get_copy_tuple_6, get_mut_0, get_mut_0_5,
    get_mut_1, get_mut_1_5, get_mut_2_2, get_mut_tuple_ref_3, get_register_snapshot, tuple, tuple_0, tuple_1_2,
    tuple_1_3, tuple_1_4, tuple_1_5, tuple_2, tuple_2_2, tuple_2_3, tuple_4,
};
use crate::lib::type_traits::{
    __invoke_13, __invoke_bytecode_operand_names_operand_2,
    __invoke_bytecode_operand_names_operand_bytecode_operand_names_operand_2, __invoke_move_6, __type_list,
    integral_constant,
};
use crate::lib::utility::{
    PairWasmCodeVector, __integer_sequence, __integer_sequence_0, __integer_sequence_2, integer_sequence,
    integer_sequence_0, integer_sequence_1, integer_sequence_10, integer_sequence_2, integer_sequence_4,
    integer_sequence_5, integer_sequence_7, pair,
};
use crate::lib::vector::vector;
use crate::src::base::iterator::DerefClosureBlock;
use crate::src::base::small_vector::SmallVector;
use crate::src::base::strong_alias::{LazyDeoptOnThrow, SharedFlag};
use crate::src::builtins::builtins_math_xsum::XsumResult;
use crate::src::codegen::bailout_reason::AbortReason;
use crate::src::codegen::label::Label;
use crate::src::codegen::source_position::SourcePosition;
use crate::src::codegen::x64::register_x64;
use crate::src::codegen::x64::register_x64::XMMRegister;
use crate::src::common::globals::{
    AllocationAlignment, AllocationType, ConvertReceiverMode, CreateArgumentsType, MaybeAssignedFlag,
    NO_SOURCE_POSITION, TypedArrayAccessMode,
};
use crate::src::common::operation::Operation;
use crate::src::compiler::{heap_refs, node};
use crate::src::compiler::backend::instruction::InstructionOperand;
use crate::src::compiler::common_operator::{DeoptimizeParameters, TrapId};
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::globals::StackCheckKind;
use crate::src::compiler::heap_refs::{
    HeapObjectRef, InternalizedStringRef, JSTypedArrayRef, MapRef, NameRef, NativeContextRef, OptionalMapRef,
    OptionalObjectRef, WeakHomomorphicFixedArrayRef, eq_object_ref,
};
use crate::src::compiler::node::{Control, Effect};
use crate::src::compiler::simplified_operator::{
    ElementsTransition, ElementsTransitionWithMultipleSources, GrowFastElementsMode,
};
use crate::src::compiler::turboshaft::assembler;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerDataViewLoweringReducerVariableReducer, AssemblerOpInterfaceDataViewLoweringReducerVariableReducer,
    EmitProjectionReducer, LabelBase_2, LoopLabel_2, ScopedVar, Var,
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
    __invoke, __invoke_2,
    __invoke_bytecode_operand_names_operand_bytecode_operand_names_operand_bytecode_operand_names_operand,
    __invoke_bytecode_operand_names_operand_bytecode_operand_names_operand_get_argument_values_as_tuple_closure,
    __invoke_bytecode_operand_names_operand_get_argument_values_as_tuple_closure, __invoke_deoptimize_reason,
    __invoke_for_each_operand_closure, __invoke_hash_node_closure, __invoke_register_snapshot_fn,
    __invoke_register_snapshot_maglev_assembler, __invoke_register_snapshot_register_register,
};
use crate::src::copies::lib::utility::{
    __integer_sequence_10, __integer_sequence_3, __integer_sequence_4, __integer_sequence_5, __integer_sequence_9,
    integer_sequence_12, integer_sequence_20, integer_sequence_6,
};
use crate::src::deoptimizer::deoptimize_reason::DeoptimizeReason;
use crate::src::flags::flags_impl::Flag;
use crate::src::handles::handles::Handle;
use crate::src::interpreter::bytecode_flags_and_tokens::LiteralFlag;
use crate::src::interpreter::bytecode_generator::SlotKind;
use crate::src::interpreter::bytecode_register::Register;
use crate::src::maglev::maglev_assembler::{MaglevAssembler, MapCompare, ZoneLabelRef};
use crate::src::maglev::maglev_cse::HashNodeClosure;
use crate::src::maglev::maglev_ir::{
    AssertCondition, BuiltinStringPrototypeCharCodeOrCodePointAtMode, CallWithSpreadArgsNoSpreadClosure,
    CheckMapsWithMigration, CheckMapsWithMigrationAndDeopt, CheckType, CheckValueEqualsInt32,
    ConstructWithSpreadArgsNoSpreadClosure, DeoptFrame, Float64Ieee754BinaryIeee754Function,
    Float64Ieee754UnaryIeee754Function, Float64RoundKind, Float64ToSilencedFloat64, HandleNoHeapWritesInterrupt,
    HasInPrototypeChain, Input, IsArrayLength, LoadType, NewConsString, Node, NumberConversionMode, PropertyKey,
    RegisterSnapshot, StringEqualInputMode, ThrowReferenceErrorIfTdzHole, ValueNode,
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
    Bytecode, BytecodeOperandNamesOperandCheckBitInTable, BytecodeOperandNamesOperandPushBacktrack,
    BytecodeOperandNamesOperandSkipUntilBitInTable, BytecodeOperandNamesOperandSkipUntilChar,
    BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable, BytecodeOperandsCheckBitInTable,
    BytecodeOperandsSkipUntilBitInTable, BytecodeOperandsSkipUntilChar, BytecodeOperandsSkipUntilGtOrNotBitInTable,
    BytecodeOperandsSkipUntilOneOfMasked, BytecodeOperandsSkipUntilOneOfMasked3, ForEachOperandClosure,
    ForEachOperandOfTypeClosure,
};
use crate::src::regexp::regexp_code_generator::GetArgumentValuesAsTupleClosure;
use crate::src::regexp::regexp_macro_assembler::StackCheckFlag;
use crate::src::roots::roots::RootIndex;
use crate::src::sandbox::trusted_pointer_tag::TrustedPointerTag;
use crate::src::utils::boxed_float::Float64;
use crate::src::wasm::struct_types::StructType;
use crate::src::wasm::value_type::{ModuleTypeIndex, ValueType};
use crate::src::wasm::wasm_code_manager::{NativeModule, WasmCode};
use crate::src::wasm::well_known_imports::WellKnownImport;
use crate::src::zone::zone_compact_set::{ZoneCompactSet, eq};
use crate::src::zone::zone_containers::ZoneVector;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::tuple::__tuple_impl;

#[inline]
pub unsafe fn __tuple_compare_equal_bool(__x: *const TupleBool, __y: *const tuple_1_2<*mut bool>) -> bool {
    __tuple_compare_equal::<*const TupleBool, *const tuple_1_2<*mut bool>>(__x, __y)
        && *get_copy_bool_bool(__x) == *get_copy_tuple_2::<bool>(__y)
}

#[inline]
pub unsafe fn __tuple_compare_equal_instruction_operand_1(
    __x: *const tuple_2_2<*const InstructionOperand, *const InstructionOperand>,
    __y: *const tuple_2_2<*const InstructionOperand, *const InstructionOperand>,
) -> bool {
    __tuple_compare_equal::<
        *const tuple_2_2<*const InstructionOperand, *const InstructionOperand>,
        *const tuple_2_2<*const InstructionOperand, *const InstructionOperand>,
    >(__x, __y)
        && InstructionOperand::eq(
            get_copy_0_2::<InstructionOperand, InstructionOperand>(__x),
            get_copy_0_2::<InstructionOperand, InstructionOperand>(__y),
        )
}

#[inline]
pub unsafe fn __tuple_compare_equal_i32_1(__x: *const TupleI32NodeType, __y: *const TupleI32NodeType) -> bool {
    __tuple_compare_equal::<*const TupleI32NodeType, *const TupleI32NodeType>(__x, __y)
        && *get_copy_0_6::<i32, NodeType, PropertyConstness, PropertyKey, IsArrayLength, OptionalMapRef>(__x)
            == *get_copy_0_6::<i32, NodeType, PropertyConstness, PropertyKey, IsArrayLength, OptionalMapRef>(__y)
}

#[inline]
pub unsafe fn __tuple_compare_equal_u32(__x: *const TupleI32NodeType, __y: *const TupleU32Ref) -> bool {
    __tuple_compare_equal::<*const TupleI32NodeType, *const TupleU32Ref>(__x, __y)
        && *get_copy_0_6::<i32, NodeType, PropertyConstness, PropertyKey, IsArrayLength, OptionalMapRef>(__x) as u32
            == *get_copy_0_11::<u32>(__y)
}

#[inline]
pub unsafe fn __tuple_compare_equal_i32_1_2(__x: *const tuple_1_3, __y: *const tuple_1_3) -> bool {
    __tuple_compare_equal::<*const tuple_1_3, *const tuple_1_3>(__x, __y)
        && *get_copy_tuple_6(__x) == *get_copy_tuple_6(__y)
}

#[inline]
pub unsafe fn __tuple_compare_equal_deoptimize_reason(
    __x: *const TupleDeoptimizeReason,
    __y: *const tuple_1_2<*mut DeoptimizeReason>,
) -> bool {
    __tuple_compare_equal::<*const TupleDeoptimizeReason, *const tuple_1_2<*mut DeoptimizeReason>>(__x, __y)
        && *get_copy_deoptimize_reason(__x) == *get_copy_tuple_2::<DeoptimizeReason>(__y)
}

#[inline]
pub unsafe fn __tuple_compare_equal_elements_kind_ref(
    __x: *const TupleElementsKind,
    __y: *const tuple_1_2<*mut ElementsKind>,
) -> bool {
    __tuple_compare_equal::<*const TupleElementsKind, *const tuple_1_2<*mut ElementsKind>>(__x, __y)
        && *get_copy_elements_kind(__x) == *get_copy_tuple_2::<ElementsKind>(__y)
}

#[inline]
pub unsafe fn __tuple_compare_equal_elements_kind_tuple(
    __x: *const TupleElementsKind,
    __y: *const TupleElementsKind,
) -> bool {
    __tuple_compare_equal::<*const TupleElementsKind, *const TupleElementsKind>(__x, __y)
        && *get_copy_elements_kind(__x) == *get_copy_elements_kind(__y)
}

#[inline]
pub unsafe fn __tuple_compare_equal_float64(
    __x: *const TupleFloat64,
    __y: *const tuple_2<*mut Float64, *mut DeoptimizeReason>,
) -> bool {
    __tuple_compare_equal::<*const TupleFloat64, *const tuple_2<*mut Float64, *mut DeoptimizeReason>>(__x, __y)
        && (*get_copy_float64_0(__x)).eq(*get_copy_0::<Float64, DeoptimizeReason>(__y))
}

#[inline]
pub unsafe fn __tuple_compare_equal_typed_array_access_mode_move(
    __x: *const TupleTypedArrayAccessMode,
    __y: *const tuple_1_2<*mut TypedArrayAccessMode>,
) -> bool {
    __tuple_compare_equal::<*const TupleTypedArrayAccessMode, *const tuple_1_2<*mut TypedArrayAccessMode>>(__x, __y)
        && *get_copy_typed_array_access_mode(__x) == *get_copy_tuple_2::<TypedArrayAccessMode>(__y)
}

#[inline]
pub unsafe fn __tuple_compare_equal_typed_array_access_mode_tuple(
    __x: *const TupleTypedArrayAccessMode,
    __y: *const TupleTypedArrayAccessMode,
) -> bool {
    __tuple_compare_equal::<*const TupleTypedArrayAccessMode, *const TupleTypedArrayAccessMode>(__x, __y)
        && *get_copy_typed_array_access_mode(__x) == *get_copy_typed_array_access_mode(__y)
}

#[inline]
pub unsafe fn __tuple_compare_equal_map_ref(
    __x: *const TupleMapRef,
    __y: *const tuple_1_2<*mut ZoneCompactSet<MapRef>>,
) -> bool {
    __tuple_compare_equal::<*const TupleMapRef, *const tuple_1_2<*mut ZoneCompactSet<MapRef>>>(__x, __y)
        && eq(*get_copy_map_ref_zone_compact_set(__x), *get_copy_tuple_2::<ZoneCompactSet<MapRef>>(__y))
}

#[inline]
pub unsafe fn __tuple_compare_equal_internalized_string_ref(
    __x: *const TupleInternalizedStringRef,
    __y: *const tuple_2<*mut InternalizedStringRef, *mut DeoptimizeReason>,
) -> bool {
    __tuple_compare_equal::<
        *const TupleInternalizedStringRef,
        *const tuple_2<*mut InternalizedStringRef, *mut DeoptimizeReason>,
    >(__x, __y)
        && eq_object_ref(
            (*get_copy_internalized_string_ref_0(__x)).base.base.base.base,
            (*get_copy_0::<InternalizedStringRef, DeoptimizeReason>(__y)).base.base.base.base,
        )
}

#[inline]
pub unsafe fn __tuple_compare_equal_js_typed_array_ref_ref_1(
    __x: *const TupleJSTypedArrayRef,
    __y: *const tuple_2<*mut JSTypedArrayRef, *mut ElementsKind>,
) -> bool {
    __tuple_compare_equal::<*const TupleJSTypedArrayRef, *const tuple_2<*mut JSTypedArrayRef, *mut ElementsKind>>(
        __x, __y,
    ) && eq_object_ref(
        (*get_copy_js_typed_array_ref_0(__x)).base.base.base.base,
        (*get_copy_0::<JSTypedArrayRef, ElementsKind>(__y)).base.base.base.base,
    )
}

#[inline]
pub unsafe fn __tuple_compare_equal_js_typed_array_ref_tuple_1(
    __x: *const TupleJSTypedArrayRef,
    __y: *const TupleJSTypedArrayRef,
) -> bool {
    __tuple_compare_equal::<*const TupleJSTypedArrayRef, *const TupleJSTypedArrayRef>(__x, __y)
        && eq_object_ref(
            (*get_copy_js_typed_array_ref_0(__x)).base.base.base.base,
            (*get_copy_js_typed_array_ref_0(__y)).base.base.base.base,
        )
}

#[inline]
pub unsafe fn __tuple_compare_equal_name_ref_move_1(
    __x: *const tuple_4<NameRef, WeakHomomorphicFixedArrayRef, i32, CheckType>,
    __y: *const tuple_4<*mut NameRef, *mut WeakHomomorphicFixedArrayRef, *mut i32, *mut CheckType>,
) -> bool {
    __tuple_compare_equal::<
        *const tuple_4<NameRef, WeakHomomorphicFixedArrayRef, i32, CheckType>,
        *const tuple_4<*mut NameRef, *mut WeakHomomorphicFixedArrayRef, *mut i32, *mut CheckType>,
    >(__x, __y)
        && eq_object_ref(
            (*get_copy_0_3::<NameRef, WeakHomomorphicFixedArrayRef, i32, CheckType>(__x)).base.base,
            (*get_copy_name_ref_move(__y)).base.base,
        )
}

#[inline]
pub unsafe fn __tuple_compare_equal_name_ref_tuple_1(
    __x: *const tuple_4<NameRef, WeakHomomorphicFixedArrayRef, i32, CheckType>,
    __y: *const tuple_4<NameRef, WeakHomomorphicFixedArrayRef, i32, CheckType>,
) -> bool {
    __tuple_compare_equal::<
        *const tuple_4<NameRef, WeakHomomorphicFixedArrayRef, i32, CheckType>,
        *const tuple_4<NameRef, WeakHomomorphicFixedArrayRef, i32, CheckType>,
    >(__x, __y)
        && eq_object_ref(
            (*get_copy_0_3::<NameRef, WeakHomomorphicFixedArrayRef, i32, CheckType>(__x)).base.base,
            (*get_copy_0_3::<NameRef, WeakHomomorphicFixedArrayRef, i32, CheckType>(__y)).base.base,
        )
}

#[inline]
pub unsafe fn __tuple_compare_equal_name_ref_ref(
    __x: *const TupleNameRef,
    __y: *const tuple_1_2<*mut NameRef>,
) -> bool {
    __tuple_compare_equal::<*const TupleNameRef, *const tuple_1_2<*mut NameRef>>(__x, __y)
        && eq_object_ref((*get_copy_name_ref(__x)).base.base, (*get_copy_tuple_2::<NameRef>(__y)).base.base)
}

#[inline]
pub unsafe fn __tuple_compare_equal_register_1(
    __x: *const TupleRegisterNodeType,
    __y: *const TupleRegisterNodeType,
) -> bool {
    __tuple_compare_equal::<*const TupleRegisterNodeType, *const TupleRegisterNodeType>(__x, __y)
        && (*get_copy_register_node_type_0(__x)).eq(*get_copy_register_node_type_0(__y))
}

#[inline]
pub unsafe fn __tuple_compare_equal_builtin_string_prototype_char_code_or_code_point_at_mode_move(
    __x: *const TupleBuiltinStringPrototypeCharCodeOrCodePointAtMode,
    __y: *const tuple_1_2<*mut BuiltinStringPrototypeCharCodeOrCodePointAtMode>,
) -> bool {
    __tuple_compare_equal::<
        *const TupleBuiltinStringPrototypeCharCodeOrCodePointAtMode,
        *const tuple_1_2<*mut BuiltinStringPrototypeCharCodeOrCodePointAtMode>,
    >(__x, __y)
        && *get_copy_builtin_string_prototype_char_code_or_code_point_at_mode(__x)
            == *get_copy_tuple_2::<BuiltinStringPrototypeCharCodeOrCodePointAtMode>(__y)
}

#[inline]
pub unsafe fn __tuple_compare_equal_builtin_string_prototype_char_code_or_code_point_at_mode_tuple(
    __x: *const TupleBuiltinStringPrototypeCharCodeOrCodePointAtMode,
    __y: *const TupleBuiltinStringPrototypeCharCodeOrCodePointAtMode,
) -> bool {
    __tuple_compare_equal::<
        *const TupleBuiltinStringPrototypeCharCodeOrCodePointAtMode,
        *const TupleBuiltinStringPrototypeCharCodeOrCodePointAtMode,
    >(__x, __y)
        && *get_copy_builtin_string_prototype_char_code_or_code_point_at_mode(__x)
            == *get_copy_builtin_string_prototype_char_code_or_code_point_at_mode(__y)
}

#[inline]
pub unsafe fn __tuple_compare_equal_check_type_tuple_1(
    __x: *const tuple<CheckType, InstanceType, InstanceType>,
    __y: *const tuple<*const CheckType, *const InstanceType, *const InstanceType>,
) -> bool {
    __tuple_compare_equal::<
        *const tuple<CheckType, InstanceType, InstanceType>,
        *const tuple<*const CheckType, *const InstanceType, *const InstanceType>,
    >(__x, __y)
        && *get_copy_0_tuple::<CheckType, InstanceType, InstanceType>(__x)
            == *get_copy_0_tuple_3::<*const CheckType, *const InstanceType, *const InstanceType>(__y)
}

#[inline]
pub unsafe fn __tuple_compare_equal_check_type_move_1(
    __x: *const tuple<CheckType, InstanceType, InstanceType>,
    __y: *const tuple<*mut CheckType, *mut InstanceType, *mut InstanceType>,
) -> bool {
    __tuple_compare_equal::<
        *const tuple<CheckType, InstanceType, InstanceType>,
        *const tuple<*mut CheckType, *mut InstanceType, *mut InstanceType>,
    >(__x, __y)
        && *get_copy_0_tuple::<CheckType, InstanceType, InstanceType>(__x)
            == *get_copy_0_tuple_3::<*mut CheckType, *mut InstanceType, *mut InstanceType>(__y)
}

#[inline]
pub unsafe fn __tuple_compare_equal_check_type_tuple_1_2(
    __x: *const tuple<CheckType, InstanceType, InstanceType>,
    __y: *const tuple<CheckType, InstanceType, InstanceType>,
) -> bool {
    __tuple_compare_equal::<
        *const tuple<CheckType, InstanceType, InstanceType>,
        *const tuple<CheckType, InstanceType, InstanceType>,
    >(__x, __y)
        && *get_copy_0_tuple::<CheckType, InstanceType, InstanceType>(__x)
            == *get_copy_0_tuple::<CheckType, InstanceType, InstanceType>(__y)
}

#[inline]
pub unsafe fn __tuple_compare_equal_ieee754_function(
    __x: *const TupleIeee754Function_2,
    __y: *const tuple_1_2<*mut Float64Ieee754BinaryIeee754Function>,
) -> bool {
    __tuple_compare_equal::<*const TupleIeee754Function_2, *const tuple_1_2<*mut Float64Ieee754BinaryIeee754Function>>(
        __x, __y,
    ) && *get_copy_ieee754_function(__x) == *get_copy_tuple_2::<Float64Ieee754BinaryIeee754Function>(__y)
}

#[inline]
pub unsafe fn __tuple_compare_equal_ieee754_function_2(
    __x: *const TupleIeee754Function,
    __y: *const tuple_1_2<*mut Float64Ieee754UnaryIeee754Function>,
) -> bool {
    __tuple_compare_equal::<*const TupleIeee754Function, *const tuple_1_2<*mut Float64Ieee754UnaryIeee754Function>>(
        __x, __y,
    ) && *get_copy_ieee754_function_2(__x) == *get_copy_tuple_2::<Float64Ieee754UnaryIeee754Function>(__y)
}

#[inline]
pub unsafe fn __tuple_compare_equal_load_type(__x: *const TupleLoadType, __y: *const TupleLoadType) -> bool {
    __tuple_compare_equal::<*const TupleLoadType, *const TupleLoadType>(__x, __y)
        && *get_copy_load_type(__x) == *get_copy_load_type(__y)
}

#[inline]
pub unsafe fn __tuple_compare_equal_number_conversion_mode(
    __x: *const TupleNumberConversionMode,
    __y: *const tuple_1_2<*mut NumberConversionMode>,
) -> bool {
    __tuple_compare_equal::<*const TupleNumberConversionMode, *const tuple_1_2<*mut NumberConversionMode>>(__x, __y)
        && *get_copy_number_conversion_mode(__x) == *get_copy_tuple_2::<NumberConversionMode>(__y)
}

#[inline]
pub unsafe fn __tuple_compare_equal_string_equal_input_mode(
    __x: *const TupleStringEqualInputMode,
    __y: *const tuple_1_2<*mut StringEqualInputMode>,
) -> bool {
    __tuple_compare_equal::<*const TupleStringEqualInputMode, *const tuple_1_2<*mut StringEqualInputMode>>(__x, __y)
        && *get_copy_string_equal_input_mode(__x) == *get_copy_tuple_2::<StringEqualInputMode>(__y)
}

#[inline]
pub unsafe fn __tuple_compare_equal_value_node(__x: *const TupleValueNode, __y: *const TupleValueNode) -> bool {
    __tuple_compare_equal::<*const TupleValueNode, *const TupleValueNode>(__x, __y)
        && *get_copy_value_node_0(__x) == *get_copy_value_node_0(__y)
}

#[inline]
pub unsafe fn __tuple_compare_equal_instruction_operand_2(
    __x: *const tuple_2_2<*const InstructionOperand, *const InstructionOperand>,
    __y: *const tuple_2_2<*const InstructionOperand, *const InstructionOperand>,
) -> bool {
    __tuple_compare_equal_instruction_operand_1(__x, __y)
        && InstructionOperand::eq(
            get_copy_1_2::<InstructionOperand, InstructionOperand>(__x),
            get_copy_1_2::<InstructionOperand, InstructionOperand>(__y),
        )
}

#[inline]
pub unsafe fn __tuple_compare_equal_i32_2(
    __x: *const TupleI32MaybeAssignedFlag,
    __y: *const TupleI32MaybeAssignedFlag,
) -> bool {
    __tuple_compare_equal_tuple::<
        TupleI32MaybeAssignedFlag,
        TupleI32MaybeAssignedFlag,
        0,
        i32,
        MaybeAssignedFlag,
        i32,
        MaybeAssignedFlag,
    >(__x, __y)
        && *get_copy_i32_1_maybe_assigned_flag(__x) == *get_copy_i32_1_maybe_assigned_flag(__y)
}

#[inline]
pub unsafe fn __tuple_compare_equal_i32_2_2(__x: *const TupleI32NodeType, __y: *const TupleI32NodeType) -> bool {
    __tuple_compare_equal_i32_1(__x, __y)
        && *get_copy_1_6::<i32, NodeType, PropertyConstness, PropertyKey, IsArrayLength, OptionalMapRef>(__x)
            == *get_copy_1_6::<i32, NodeType, PropertyConstness, PropertyKey, IsArrayLength, OptionalMapRef>(__y)
}

#[inline]
pub unsafe fn __tuple_compare_equal_js_typed_array_ref_ref_2(
    __x: *const TupleJSTypedArrayRef,
    __y: *const tuple_2<*mut JSTypedArrayRef, *mut ElementsKind>,
) -> bool {
    __tuple_compare_equal_js_typed_array_ref_ref_1(__x, __y)
        && *get_copy_js_typed_array_ref_1(__x) == *get_copy_1::<JSTypedArrayRef, ElementsKind>(__y)
}

#[inline]
pub unsafe fn __tuple_compare_equal_js_typed_array_ref_tuple_2(
    __x: *const TupleJSTypedArrayRef,
    __y: *const TupleJSTypedArrayRef,
) -> bool {
    __tuple_compare_equal_js_typed_array_ref_tuple_1(__x, __y)
        && *get_copy_js_typed_array_ref_1(__x) == *get_copy_js_typed_array_ref_1(__y)
}

#[inline]
pub unsafe fn __tuple_compare_equal_name_ref_move_2(
    __x: *const tuple_4<NameRef, WeakHomomorphicFixedArrayRef, i32, CheckType>,
    __y: *const tuple_4<*mut NameRef, *mut WeakHomomorphicFixedArrayRef, *mut i32, *mut CheckType>,
) -> bool {
    __tuple_compare_equal_name_ref_move_1(__x, __y)
        && eq_object_ref(
            (*get_copy_1_3::<NameRef, WeakHomomorphicFixedArrayRef, i32, CheckType>(__x)).base.base,
            (*get_copy_1_move_2::<NameRef, WeakHomomorphicFixedArrayRef, i32, CheckType>(__y)).base.base,
        )
}

#[inline]
pub unsafe fn __tuple_compare_equal_name_ref_tuple_2(
    __x: *const tuple_4<NameRef, WeakHomomorphicFixedArrayRef, i32, CheckType>,
    __y: *const tuple_4<NameRef, WeakHomomorphicFixedArrayRef, i32, CheckType>,
) -> bool {
    __tuple_compare_equal_name_ref_tuple_1(__x, __y)
        && eq_object_ref(
            (*get_copy_1_3::<NameRef, WeakHomomorphicFixedArrayRef, i32, CheckType>(__x)).base.base,
            (*get_copy_1_3::<NameRef, WeakHomomorphicFixedArrayRef, i32, CheckType>(__y)).base.base,
        )
}

#[inline]
pub unsafe fn __tuple_compare_equal_register_2(
    __x: *const TupleRegisterNodeType,
    __y: *const TupleRegisterNodeType,
) -> bool {
    __tuple_compare_equal_register_1(__x, __y)
        && *get_copy_register_node_type_1(__x) == *get_copy_register_node_type_1(__y)
}

#[inline]
pub unsafe fn __tuple_compare_equal_assert_condition(
    __x: *const TupleAssertConditionAbortReason,
    __y: *const tuple_2<*mut AssertCondition, *mut AbortReason>,
) -> bool {
    __tuple_compare_equal_assert_condition_1_tuple::<TupleAssertConditionAbortReason, AbortReason>(__x, __y)
        && *get_copy_assert_condition_1_abort_reason(__x) == *get_copy_1::<AssertCondition, AbortReason>(__y)
}

#[inline]
pub unsafe fn __tuple_compare_equal_check_type_tuple_2(
    __x: *const tuple<CheckType, InstanceType, InstanceType>,
    __y: *const tuple<*const CheckType, *const InstanceType, *const InstanceType>,
) -> bool {
    __tuple_compare_equal_check_type_tuple_1(__x, __y)
        && *get_copy_1_tuple::<CheckType, InstanceType, InstanceType>(__x)
            == *get_copy_1_tuple_3::<*const CheckType, *const InstanceType, *const InstanceType>(__y)
}

#[inline]
pub unsafe fn __tuple_compare_equal_check_type_move_2(
    __x: *const tuple<CheckType, InstanceType, InstanceType>,
    __y: *const tuple<*mut CheckType, *mut InstanceType, *mut InstanceType>,
) -> bool {
    __tuple_compare_equal_check_type_move_1(__x, __y)
        && *get_copy_1_tuple::<CheckType, InstanceType, InstanceType>(__x)
            == *get_copy_1_tuple_3::<*mut CheckType, *mut InstanceType, *mut InstanceType>(__y)
}

#[inline]
pub unsafe fn __tuple_compare_equal_check_type_tuple_2_2(
    __x: *const tuple<CheckType, InstanceType, InstanceType>,
    __y: *const tuple<CheckType, InstanceType, InstanceType>,
) -> bool {
    __tuple_compare_equal_check_type_tuple_1_2(__x, __y)
        && *get_copy_1_tuple::<CheckType, InstanceType, InstanceType>(__x)
            == *get_copy_1_tuple::<CheckType, InstanceType, InstanceType>(__y)
}

#[inline]
pub unsafe fn __tuple_compare_equal_i32_3(__x: *const TupleI32NodeType, __y: *const TupleI32NodeType) -> bool {
    __tuple_compare_equal_i32_2_2(__x, __y)
        && *get_copy_2_6::<i32, NodeType, PropertyConstness, PropertyKey, IsArrayLength, OptionalMapRef>(__x)
            == *get_copy_2_6::<i32, NodeType, PropertyConstness, PropertyKey, IsArrayLength, OptionalMapRef>(__y)
}

#[inline]
pub unsafe fn __tuple_compare_equal_name_ref_move_3(
    __x: *const tuple_4<NameRef, WeakHomomorphicFixedArrayRef, i32, CheckType>,
    __y: *const tuple_4<*mut NameRef, *mut WeakHomomorphicFixedArrayRef, *mut i32, *mut CheckType>,
) -> bool {
    __tuple_compare_equal_name_ref_move_2(__x, __y)
        && *get_copy_2_tuple::<NameRef, WeakHomomorphicFixedArrayRef, i32, CheckType>(__x)
            == *get_copy_2_move::<NameRef, WeakHomomorphicFixedArrayRef, i32, CheckType>(__y)
}

#[inline]
pub unsafe fn __tuple_compare_equal_name_ref_tuple_3(
    __x: *const tuple_4<NameRef, WeakHomomorphicFixedArrayRef, i32, CheckType>,
    __y: *const tuple_4<NameRef, WeakHomomorphicFixedArrayRef, i32, CheckType>,
) -> bool {
    __tuple_compare_equal_name_ref_tuple_2(__x, __y)
        && *get_copy_2_tuple::<NameRef, WeakHomomorphicFixedArrayRef, i32, CheckType>(__x)
            == *get_copy_2_tuple::<NameRef, WeakHomomorphicFixedArrayRef, i32, CheckType>(__y)
}

#[inline]
pub unsafe fn __tuple_compare_equal_check_type_tuple_3(
    __x: *const tuple<CheckType, InstanceType, InstanceType>,
    __y: *const tuple<*const CheckType, *const InstanceType, *const InstanceType>,
) -> bool {
    __tuple_compare_equal_check_type_tuple_2(__x, __y)
        && *get_copy_2_2::<CheckType, InstanceType, InstanceType>(__x)
            == *get_copy_2_4::<*const CheckType, *const InstanceType, *const InstanceType>(__y)
}

#[inline]
pub unsafe fn __tuple_compare_equal_check_type_move_3(
    __x: *const tuple<CheckType, InstanceType, InstanceType>,
    __y: *const tuple<*mut CheckType, *mut InstanceType, *mut InstanceType>,
) -> bool {
    __tuple_compare_equal_check_type_move_2(__x, __y)
        && *get_copy_2_2::<CheckType, InstanceType, InstanceType>(__x)
            == *get_copy_2_4::<*mut CheckType, *mut InstanceType, *mut InstanceType>(__y)
}

#[inline]
pub unsafe fn __tuple_compare_equal_check_type_tuple_3_2(
    __x: *const tuple<CheckType, InstanceType, InstanceType>,
    __y: *const tuple<CheckType, InstanceType, InstanceType>,
) -> bool {
    __tuple_compare_equal_check_type_tuple_2_2(__x, __y)
        && *get_copy_2_2::<CheckType, InstanceType, InstanceType>(__x)
            == *get_copy_2_2::<CheckType, InstanceType, InstanceType>(__y)
}

#[inline]
pub unsafe fn __tuple_compare_equal_i32_4(__x: *const TupleI32NodeType, __y: *const TupleI32NodeType) -> bool {
    __tuple_compare_equal_i32_3(__x, __y)
        && (*get_copy_3_4::<i32, NodeType, PropertyConstness, PropertyKey, IsArrayLength, OptionalMapRef>(__x))
            .eq(*get_copy_3_4::<i32, NodeType, PropertyConstness, PropertyKey, IsArrayLength, OptionalMapRef>(__y))
}

#[inline]
pub unsafe fn __tuple_compare_equal_name_ref_move_4(
    __x: *const tuple_4<NameRef, WeakHomomorphicFixedArrayRef, i32, CheckType>,
    __y: *const tuple_4<*mut NameRef, *mut WeakHomomorphicFixedArrayRef, *mut i32, *mut CheckType>,
) -> bool {
    __tuple_compare_equal_name_ref_move_3(__x, __y)
        && *get_copy_3_2::<NameRef, WeakHomomorphicFixedArrayRef, i32, CheckType>(__x)
            == *get_copy_3_3::<NameRef, WeakHomomorphicFixedArrayRef, i32, CheckType>(__y)
}

#[inline]
pub unsafe fn __tuple_compare_equal_name_ref_tuple_4(
    __x: *const tuple_4<NameRef, WeakHomomorphicFixedArrayRef, i32, CheckType>,
    __y: *const tuple_4<NameRef, WeakHomomorphicFixedArrayRef, i32, CheckType>,
) -> bool {
    __tuple_compare_equal_name_ref_tuple_3(__x, __y)
        && *get_copy_3_2::<NameRef, WeakHomomorphicFixedArrayRef, i32, CheckType>(__x)
            == *get_copy_3_2::<NameRef, WeakHomomorphicFixedArrayRef, i32, CheckType>(__y)
}

#[inline]
pub unsafe fn __tuple_compare_equal_i32_5(__x: *const TupleI32NodeType, __y: *const TupleI32NodeType) -> bool {
    __tuple_compare_equal_i32_4(__x, __y)
        && *get_copy_4_2::<i32, NodeType, PropertyConstness, PropertyKey, IsArrayLength, OptionalMapRef>(__x)
            == *get_copy_4_2::<i32, NodeType, PropertyConstness, PropertyKey, IsArrayLength, OptionalMapRef>(__y)
}

#[inline]
pub unsafe fn __tuple_compare_equal_i32_6(__x: *const TupleI32NodeType, __y: *const TupleI32NodeType) -> bool {
    __tuple_compare_equal_i32_5(__x, __y)
        && heap_refs::eq::<MapRef>(
            *get_copy_5::<i32, NodeType, PropertyConstness, PropertyKey, IsArrayLength, OptionalMapRef>(__x),
            *get_copy_5::<i32, NodeType, PropertyConstness, PropertyKey, IsArrayLength, OptionalMapRef>(__y),
        )
}

#[inline]
pub unsafe fn __tuple_compare_three_way_load_op_kind(
    __x: *const TupleLoadOpKindRegisterRepresentation,
    __y: *const TupleLoadOpKindRegisterRepresentation,
    p3: integer_sequence_5<usize>,
) -> strong_ordering {
    let mut result = Closure::call_load_op_kind(
        SYNTH_THREE_WAY_STATIC.p(),
        *get_copy_0_5::<LoadOpKind, MemoryRepresentation, RegisterRepresentation, i32, u8>(__x),
        *get_copy_0_5::<LoadOpKind, MemoryRepresentation, RegisterRepresentation, i32, u8>(__y),
    );
    if !!eq_strong_ordering_2(result, CmpUnspecifiedParam { _empty: 0 }) {
        result = Closure::call_memory_representation(
            SYNTH_THREE_WAY_STATIC.p(),
            *get_copy_1_5::<LoadOpKind, MemoryRepresentation, RegisterRepresentation, i32, u8>(__x),
            *get_copy_1_5::<LoadOpKind, MemoryRepresentation, RegisterRepresentation, i32, u8>(__y),
        );
        if !!eq_strong_ordering_2(result, CmpUnspecifiedParam { _empty: 0 }) {
            result = Closure::call_register_representation(
                SYNTH_THREE_WAY_STATIC.p(),
                *get_copy_2_5::<LoadOpKind, MemoryRepresentation, RegisterRepresentation, i32, u8>(__x),
                *get_copy_2_5::<LoadOpKind, MemoryRepresentation, RegisterRepresentation, i32, u8>(__y),
            );
            if !!eq_strong_ordering_2(result, CmpUnspecifiedParam { _empty: 0 }) {
                result = Closure::call_i32(
                    SYNTH_THREE_WAY_STATIC.p(),
                    *get_copy_3_tuple::<LoadOpKind, MemoryRepresentation, RegisterRepresentation, i32, u8>(__x),
                    *get_copy_3_tuple::<LoadOpKind, MemoryRepresentation, RegisterRepresentation, i32, u8>(__y),
                );
                if !!eq_strong_ordering_2(result, CmpUnspecifiedParam { _empty: 0 }) {
                    result = Closure::call_u8(
                        SYNTH_THREE_WAY_STATIC.p(),
                        *get_copy_4_tuple::<LoadOpKind, MemoryRepresentation, RegisterRepresentation, i32, u8>(__x),
                        *get_copy_4_tuple::<LoadOpKind, MemoryRepresentation, RegisterRepresentation, i32, u8>(__y),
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
    __x: *const tuple<SlotKind, i32, *const rt::c_void>,
    __y: *const tuple<SlotKind, i32, *const rt::c_void>,
    p3: integer_sequence<usize>,
) -> strong_ordering {
    let mut result = Closure::call_slot_kind(
        SYNTH_THREE_WAY_STATIC.p(),
        *get_copy_0_tuple::<SlotKind, i32, *const rt::c_void>(__x),
        *get_copy_0_tuple::<SlotKind, i32, *const rt::c_void>(__y),
    );
    if !!eq_strong_ordering_2(result, CmpUnspecifiedParam { _empty: 0 }) {
        result = Closure::call_i32(
            SYNTH_THREE_WAY_STATIC.p(),
            *get_copy_1_tuple::<SlotKind, i32, *const rt::c_void>(__x),
            *get_copy_1_tuple::<SlotKind, i32, *const rt::c_void>(__y),
        );
        if !!eq_strong_ordering_2(result, CmpUnspecifiedParam { _empty: 0 }) {
            result = Closure::call_void(
                SYNTH_THREE_WAY_STATIC.p(),
                *get_copy_2_2::<SlotKind, i32, *const rt::c_void>(__x),
                *get_copy_2_2::<SlotKind, i32, *const rt::c_void>(__y),
            );
            eq_strong_ordering_2(result, CmpUnspecifiedParam { _empty: 0 });
        }
    }
    result
}

#[inline]
pub unsafe fn __tuple_compare_three_way_value_node(
    __x: *const TupleValueNode,
    __y: *const TupleValueNode,
    p3: integer_sequence_2<usize>,
) -> strong_ordering {
    let mut result = Closure::call::<ValueNode>(
        SYNTH_THREE_WAY_STATIC.p(),
        *get_copy_value_node_0(__x),
        *get_copy_value_node_0(__y),
    );
    if !!eq_strong_ordering_2(result, CmpUnspecifiedParam { _empty: 0 }) {
        result =
            Closure::call_i32(SYNTH_THREE_WAY_STATIC.p(), *get_copy_value_node_1(__x), *get_copy_value_node_1(__y));
        eq_strong_ordering_2(result, CmpUnspecifiedParam { _empty: 0 });
    }
    result
}

#[inline]
pub unsafe fn __tuple_compare_three_way_op_index(
    __x: *const tuple<OpIndex, OpIndex, TupleLoadOpKindRegisterRepresentation>,
    __y: *const tuple<OpIndex, OpIndex, TupleLoadOpKindRegisterRepresentation>,
    p3: integer_sequence<usize>,
) -> weak_ordering {
    let mut result = Closure::call_op_index(
        SYNTH_THREE_WAY_STATIC.p(),
        *get_copy_0_tuple::<OpIndex, OpIndex, TupleLoadOpKindRegisterRepresentation>(__x),
        *get_copy_0_tuple::<OpIndex, OpIndex, TupleLoadOpKindRegisterRepresentation>(__y),
    );
    if !!eq_weak_ordering(result, CmpUnspecifiedParam { _empty: 0 }) {
        result = Closure::call_op_index(
            SYNTH_THREE_WAY_STATIC.p(),
            *get_copy_1_tuple::<OpIndex, OpIndex, TupleLoadOpKindRegisterRepresentation>(__x),
            *get_copy_1_tuple::<OpIndex, OpIndex, TupleLoadOpKindRegisterRepresentation>(__y),
        );
        if !!eq_weak_ordering(result, CmpUnspecifiedParam { _empty: 0 }) {
            result = Closure::call_load_op_kind_tuple(
                SYNTH_THREE_WAY_STATIC.p(),
                get_copy_2_2::<OpIndex, OpIndex, TupleLoadOpKindRegisterRepresentation>(__x),
                get_copy_2_2::<OpIndex, OpIndex, TupleLoadOpKindRegisterRepresentation>(__y),
            )
            .to_weak_ordering_2();
            eq_weak_ordering(result, CmpUnspecifiedParam { _empty: 0 });
        }
    }
    result
}

impl TupleLeafThreadStruct {
    #[inline]
    pub unsafe fn destroy_thread_struct(this: *mut Self) {
        unique_ptr::<__thread_struct, default_delete<__thread_struct>>::destroy_thread_struct(&raw mut (*this).__value);
    }
}

impl __tuple_leaf<0, i32> {
    #[inline]
    pub unsafe fn new() -> Self { Self { __value: 0 } }
}

impl __tuple_leaf<1, bool> {
    #[inline]
    pub unsafe fn new() -> Self { Self { __value: false } }
}

impl __tuple_leaf<2, SourcePosition> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __value: SourcePosition::new(NO_SOURCE_POSITION, SourcePosition::NOT_INLINED) }
    }
}

impl TupleLeafValueType {
    #[inline]
    pub unsafe fn with_t_value_type(__t: *mut vector<ValueType, allocator<ValueType>>) -> Self {
        Self { __value: vector::<ValueType, allocator<ValueType>>::new_copy(__t) }
    }
}

impl __tuple_leaf<0, ConstOrV<Word32, u32>> {
    #[inline]
    pub unsafe fn with_t_bool_ref(__t: bool) -> Self { Self { __value: ConstOrV::<Word32, u32>::new(__t as u32) } }

    #[inline]
    pub unsafe fn with_t_elements_kind(__t: ElementsKind) -> Self {
        Self { __value: ConstOrV::<Word32, u32>::new(__t as u32) }
    }
}

impl __tuple_leaf<0, ConstOrV<Word64, usize>> {
    #[inline]
    pub unsafe fn with_t_word64(__t: *mut ScopedVar<Word64, AssemblerDataViewLoweringReducerVariableReducer>) -> Self {
        Self {
            __value: Var::<Word64, AssemblerDataViewLoweringReducerVariableReducer>::to_word64_const_or_v::<
                EmitProjectionReducer<AssemblerOpInterfaceDataViewLoweringReducerVariableReducer>,
            >(__t as *const Var<Word64, AssemblerDataViewLoweringReducerVariableReducer>),
        }
    }
}

impl __tuple_leaf<1, f64> {
    #[inline]
    pub unsafe fn with_t_i32(__t: i32) -> Self { Self { __value: __t as f64 } }
}

impl TupleLeafU8_1 {
    #[inline]
    pub unsafe fn with_t_u8(__t: *mut vector<u8, allocator<u8>>) -> Self {
        Self { __value: vector::<u8, allocator<u8>>::new_copy_vector(__t) }
    }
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
pub unsafe fn __swallow(p1: *mut i32, p2: *mut i32, p3: *mut i32) {}

#[inline]
pub unsafe fn __swallow_move(p1: *mut i32) {}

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

impl __tuple_impl_3<i32, bool, SourcePosition> {
    #[inline]
    pub unsafe fn new_i32() -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::<0, i32>::new(),
            base___tuple_leaf_: __tuple_leaf::<1, bool>::new(),
            base___tuple_leaf__: __tuple_leaf::<2, SourcePosition>::new(),
        }
    }
}

impl TupleImplWord32SmallVectorWord32 {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TupleLeafWord32_0::construct(this as *mut TupleLeafWord32_0);
        TupleLeafWord32_1::construct(&raw mut (*this).base___tuple_leaf_);
    }
}

impl TupleImplU32<i16, ZoneVector<u8>, *mut Label> {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        p1: __forward_args,
        __args: i16,
        __args_2: i16,
        __args_3: *mut ZoneVector<u8>,
        __args_4: *mut i32,
        __args_5: *mut *mut Label,
        __args_6: *mut i16,
        __args_7: *mut u32,
        __args_8: *mut u32,
        __args_9: *mut i16,
        __args_10: *mut i32,
        __args_11: *mut i16,
        __args_12: *mut u32,
        __args_13: *mut u32,
        __args_14: *mut *mut Label,
        __args_15: *mut u32,
        __args_16: *mut u32,
        __args_17: *mut *mut Label,
        __args_18: *mut u32,
        __args_19: *mut u32,
        __args_20: *mut *mut Label,
    ) {
        *(this as *mut __tuple_leaf<0, i16>) = __tuple_leaf::<0, i16>::with_t(__args);
        *rt::base_after::<__tuple_leaf<0, i16>, _, __tuple_leaf<1, i16>>(this) =
            __tuple_leaf::<1, i16>::with_t(__args_2);
        __tuple_leaf::<2, ZoneVector<u8>>::construct_with_t(&raw mut (*this).base___tuple_leaf__, __args_3);
        (*this).base___tuple_leaf___ = __tuple_leaf::<3, i32>::with_t(*__args_4);
        (*this).base___tuple_leaf____ = __tuple_leaf::<4, *mut Label>::with_t(*__args_5);
        (*this).base___tuple_leaf_____ = __tuple_leaf::<5, i16>::with_t(*__args_6);
        (*this).base___tuple_leaf______ = __tuple_leaf::<6, u32>::with_t(*__args_7);
        (*this).base___tuple_leaf_______ = __tuple_leaf::<7, u32>::with_t(*__args_8);
        (*this).base___tuple_leaf________ = __tuple_leaf::<8, i16>::with_t(*__args_9);
        (*this).base___tuple_leaf_________ = __tuple_leaf::<9, i32>::with_t(*__args_10);
        (*this).base___tuple_leaf__________ = __tuple_leaf::<10, i16>::with_t(*__args_11);
        (*this).base___tuple_leaf___________ = __tuple_leaf::<11, u32>::with_t(*__args_12);
        (*this).base___tuple_leaf____________ = __tuple_leaf::<12, u32>::with_t(*__args_13);
        (*this).base___tuple_leaf_____________ = __tuple_leaf::<13, *mut Label>::with_t(*__args_14);
        (*this).base___tuple_leaf______________ = __tuple_leaf::<14, u32>::with_t(*__args_15);
        (*this).base___tuple_leaf_______________ = __tuple_leaf::<15, u32>::with_t(*__args_16);
        (*this).base___tuple_leaf________________ = __tuple_leaf::<16, *mut Label>::with_t(*__args_17);
        (*this).base___tuple_leaf_________________ = __tuple_leaf::<17, u32>::with_t(*__args_18);
        (*this).base___tuple_leaf__________________ = __tuple_leaf::<18, u32>::with_t(*__args_19);
        (*this).base___tuple_leaf___________________ = __tuple_leaf::<19, *mut Label>::with_t(*__args_20);
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        *(this as *mut __tuple_leaf<0, i16>) = (*other).base___tuple_leaf;
        *rt::base_after::<__tuple_leaf<0, i16>, _, __tuple_leaf<1, i16>>(this) = (*other).base___tuple_leaf_;
        __tuple_leaf::<2, ZoneVector<u8>>::construct_copy(
            &raw mut (*this).base___tuple_leaf__,
            &raw const (*other).base___tuple_leaf__,
        );
        (*this).base___tuple_leaf___ = (*other).base___tuple_leaf___;
        (*this).base___tuple_leaf____ = (*other).base___tuple_leaf____;
        (*this).base___tuple_leaf_____ = (*other).base___tuple_leaf_____;
        (*this).base___tuple_leaf______ = (*other).base___tuple_leaf______;
        (*this).base___tuple_leaf_______ = (*other).base___tuple_leaf_______;
        (*this).base___tuple_leaf________ = (*other).base___tuple_leaf________;
        (*this).base___tuple_leaf_________ = (*other).base___tuple_leaf_________;
        (*this).base___tuple_leaf__________ = (*other).base___tuple_leaf__________;
        (*this).base___tuple_leaf___________ = (*other).base___tuple_leaf___________;
        (*this).base___tuple_leaf____________ = (*other).base___tuple_leaf____________;
        (*this).base___tuple_leaf_____________ = (*other).base___tuple_leaf_____________;
        (*this).base___tuple_leaf______________ = (*other).base___tuple_leaf______________;
        (*this).base___tuple_leaf_______________ = (*other).base___tuple_leaf_______________;
        (*this).base___tuple_leaf________________ = (*other).base___tuple_leaf________________;
        (*this).base___tuple_leaf_________________ = (*other).base___tuple_leaf_________________;
        (*this).base___tuple_leaf__________________ = (*other).base___tuple_leaf__________________;
        (*this).base___tuple_leaf___________________ = (*other).base___tuple_leaf___________________;
    }
}

impl TupleImplI16U8 {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        p1: __forward_args,
        __args: i16,
        __args_2: i16,
        __args_3: u16,
        __args_4: *mut ZoneVector<u8>,
        __args_5: *mut i32,
        __args_6: *mut *mut Label,
        __args_7: *mut *mut Label,
    ) {
        *(this as *mut __tuple_leaf<0, i16>) = __tuple_leaf::<0, i16>::with_t(__args);
        (*this).base___tuple_leaf_ = __tuple_leaf::<1, i16>::with_t(__args_2);
        (*this).base___tuple_leaf__ = __tuple_leaf::<2, u16>::with_t(__args_3);
        __tuple_leaf::<3, ZoneVector<u8>>::construct_with_t(&raw mut (*this).base___tuple_leaf___, __args_4);
        (*this).base___tuple_leaf____ = __tuple_leaf::<4, i32>::with_t(*__args_5);
        (*this).base___tuple_leaf_____ = __tuple_leaf::<5, *mut Label>::with_t(*__args_6);
        (*this).base___tuple_leaf______ = __tuple_leaf::<6, *mut Label>::with_t(*__args_7);
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        *(this as *mut __tuple_leaf<0, i16>) = (*other).base___tuple_leaf;
        (*this).base___tuple_leaf_ = (*other).base___tuple_leaf_;
        (*this).base___tuple_leaf__ = (*other).base___tuple_leaf__;
        __tuple_leaf::<3, ZoneVector<u8>>::construct_copy(
            &raw mut (*this).base___tuple_leaf___,
            &raw const (*other).base___tuple_leaf___,
        );
        (*this).base___tuple_leaf____ = (*other).base___tuple_leaf____;
        (*this).base___tuple_leaf_____ = (*other).base___tuple_leaf_____;
        (*this).base___tuple_leaf______ = (*other).base___tuple_leaf______;
    }
}

impl TupleImplI16I32U8 {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        p1: __forward_args,
        __args: i16,
        __args_2: i16,
        __args_3: *mut ZoneVector<u8>,
        __args_4: *mut i32,
        __args_5: *mut *mut Label,
        __args_6: *mut *mut Label,
    ) {
        *(this as *mut __tuple_leaf<0, i16>) = __tuple_leaf::<0, i16>::with_t(__args);
        (*this).base___tuple_leaf_ = __tuple_leaf::<1, i16>::with_t(__args_2);
        __tuple_leaf::<2, ZoneVector<u8>>::construct_with_t(&raw mut (*this).base___tuple_leaf__, __args_3);
        (*this).base___tuple_leaf___ = __tuple_leaf::<3, i32>::with_t(*__args_4);
        (*this).base___tuple_leaf____ = __tuple_leaf::<4, *mut Label>::with_t(*__args_5);
        (*this).base___tuple_leaf_____ = __tuple_leaf::<5, *mut Label>::with_t(*__args_6);
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        *(this as *mut __tuple_leaf<0, i16>) = (*other).base___tuple_leaf;
        (*this).base___tuple_leaf_ = (*other).base___tuple_leaf_;
        __tuple_leaf::<2, ZoneVector<u8>>::construct_copy(
            &raw mut (*this).base___tuple_leaf__,
            &raw const (*other).base___tuple_leaf__,
        );
        (*this).base___tuple_leaf___ = (*other).base___tuple_leaf___;
        (*this).base___tuple_leaf____ = (*other).base___tuple_leaf____;
        (*this).base___tuple_leaf_____ = (*other).base___tuple_leaf_____;
    }
}

impl TupleImplRegisterSnapshotUsize {
    #[inline]
    pub unsafe fn with_forward_args_maglev_assembler(
        p1: __forward_args,
        __args: *mut MaglevAssembler,
        __args_2: RegisterSnapshot,
        __args_3: ZoneLabelRef,
        __args_4: *mut MapCompare,
        __args_5: *mut CheckMapsWithMigration,
    ) -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::<0, *mut MaglevAssembler>::with_t(__args),
            base___tuple_leaf_: __tuple_leaf::<1, RegisterSnapshot>::with_t(__args_2),
            base___tuple_leaf__: __tuple_leaf::<2, ZoneLabelRef>::with_t(__args_3),
            base___tuple_leaf___: __tuple_leaf::<3, MapCompare>::with_t_3(__args_4),
            base___tuple_leaf____: __tuple_leaf::<4, *mut CheckMapsWithMigration>::with_t(__args_5),
        }
    }
}

impl TupleImplLoopLabel {
    #[inline]
    pub unsafe fn construct_with___forward_args_bool(
        this: *mut Self,
        p1: __forward_args,
        __args: bool,
        __args_2: *mut LoopLabel_2,
        __args_3: *mut assembler::Label<LabelBase_2<false>>,
    ) {
        *(this as *mut __tuple_leaf<0, bool>) = __tuple_leaf::<0, bool>::with_t(__args);
        __tuple_leaf::<1, LoopLabel_2>::construct_with_t(&raw mut (*this).base___tuple_leaf_, __args_2);
        __tuple_leaf::<2, assembler::Label<LabelBase_2<false>>>::construct_with_t(
            &raw mut (*this).base___tuple_leaf__,
            __args_3,
        );
    }
}

impl __tuple_impl_3<RegisterRepresentation, Type, bool> {
    #[inline]
    pub unsafe fn with_forward_args_type(
        p1: __forward_args,
        __args: RegisterRepresentation,
        __args_2: *const Type,
        __args_3: bool,
    ) -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::<0, RegisterRepresentation>::with_t(__args),
            base___tuple_leaf_: __tuple_leaf::<1, Type>::with_t_6(__args_2),
            base___tuple_leaf__: __tuple_leaf::<2, bool>::with_t(__args_3),
        }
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
            base___tuple_leaf: __tuple_leaf::<0, V<Object>>::with_t(__args),
            base___tuple_leaf_: __tuple_leaf::<1, ConstOrV<Word32, u32>>::with_t_4::<V<Word32>, Word32>(__args_2),
            base___tuple_leaf__: __tuple_leaf::<2, ConstOrV<Word32, u32>>::with_t_i32(__args_3),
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
            base___tuple_leaf: __tuple_leaf::<0, V<Object>>::with_t(__args),
            base___tuple_leaf_: __tuple_leaf::<1, ConstOrV<Word64, usize>>::with_t_i32(__args_2),
            base___tuple_leaf__: __tuple_leaf::<2, ConstOrV<Word32, u32>>::with_t_i32(__args_3),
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
            base___tuple_leaf: __tuple_leaf::<0, V<Object>>::with_t_4::<V<Smi>, Smi>(__args),
            base___tuple_leaf_: __tuple_leaf::<1, ConstOrV<Word64, usize>>::with_t_4::<V<Word64>, Word64>(__args_2),
            base___tuple_leaf__: __tuple_leaf::<2, ConstOrV<Word32, u32>>::with_t_4::<V<Word32>, Word32>(__args_3),
        }
    }
}

impl __tuple_impl_3<*mut DeoptFrame, Register, i32> {
    #[inline]
    pub unsafe fn with_forward_args_register(
        p1: __forward_args,
        __args: *mut DeoptFrame,
        __args_2: Register,
        __args_3: u32,
    ) -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::<0, *mut DeoptFrame>::with_t(__args),
            base___tuple_leaf_: __tuple_leaf::<1, Register>::with_t(__args_2),
            base___tuple_leaf__: __tuple_leaf::<2, i32>::with_t_u32(__args_3),
        }
    }
}

impl __tuple_impl_3<RegisterSnapshot, MapCompare, *mut CheckMapsWithMigrationAndDeopt> {
    #[inline]
    pub unsafe fn with_forward_args_map_compare(
        p1: __forward_args,
        __args: RegisterSnapshot,
        __args_2: *mut MapCompare,
        __args_3: *mut CheckMapsWithMigrationAndDeopt,
    ) -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::<0, RegisterSnapshot>::with_t(__args),
            base___tuple_leaf_: __tuple_leaf::<1, MapCompare>::with_t_3(__args_2),
            base___tuple_leaf__: __tuple_leaf::<2, *mut CheckMapsWithMigrationAndDeopt>::with_t(__args_3),
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TupleImplU8 {
    #[inline]
    pub unsafe fn with_forward_args_value_type(
        p1: __forward_args,
        __args: *mut vector<ValueType, allocator<ValueType>>,
        __args_2: *mut vector<u8, allocator<u8>>,
    ) -> Self {
        Self {
            base___tuple_leaf: TupleLeafValueType::with_t_value_type(__args),
            base___tuple_leaf_: TupleLeafU8_1::with_t_u8(__args_2),
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl __tuple_impl<*mut Label, ZoneVector<u8>> {
    #[inline]
    pub unsafe fn construct_with___forward_args_u8(
        this: *mut Self,
        p1: __forward_args,
        __args: *mut Label,
        __args_2: *mut ZoneVector<u8>,
    ) {
        *(this as *mut __tuple_leaf<0, *mut Label>) = __tuple_leaf::<0, *mut Label>::with_t(__args);
        __tuple_leaf::<1, ZoneVector<u8>>::construct_with_t(&raw mut (*this).base___tuple_leaf_, __args_2);
    }

    #[inline]
    pub unsafe fn construct_copy_label(this: *mut Self, other: *const Self) {
        *(this as *mut __tuple_leaf<0, *mut Label>) = (*other).base___tuple_leaf;
        __tuple_leaf::<1, ZoneVector<u8>>::construct_copy(
            &raw mut (*this).base___tuple_leaf_,
            &raw const (*other).base___tuple_leaf_,
        );
    }
}

#[cfg(not(feature = "libv8.so"))]
impl __tuple_impl<XsumResult, f64> {
    #[inline]
    pub unsafe fn with_forward_args_xsum_result(p1: __forward_args, __args: XsumResult, __args_2: i32) -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::<0, XsumResult>::with_t(__args),
            base___tuple_leaf_: __tuple_leaf::<1, f64>::with_t_i32(__args_2),
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl __tuple_impl<*mut node::Node, *mut node::Node> {
    #[inline]
    pub unsafe fn with_forward_args_node(
        p1: __forward_args,
        __args: *mut *mut rt::c_void,
        __args_2: *mut *mut rt::c_void,
    ) -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::<0, *mut node::Node>::with_t_mutrtcvoid::<*mut *mut rt::c_void>(__args),
            base___tuple_leaf_: __tuple_leaf::<1, *mut node::Node>::with_t_mutrtcvoid::<*mut *mut rt::c_void>(__args_2),
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TupleImplWord32ConstOrVWord32 {
    #[inline]
    pub unsafe fn with_forward_args_word32(p1: __forward_args, __args: V<Word32>, __args_2: V<Word32>) -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::<0, ConstOrV<Word32, u32>>::with_t_4::<V<Word32>, Word32>(__args),
            base___tuple_leaf_: __tuple_leaf::<1, ConstOrV<Word32, u32>>::with_t_4::<V<Word32>, Word32>(__args_2),
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl __tuple_impl<ZoneLabelRef, *mut Node> {
    #[inline]
    pub unsafe fn with_forward_args_zone_label_ref(
        p1: __forward_args,
        __args: ZoneLabelRef,
        __args_2: *mut HandleNoHeapWritesInterrupt,
    ) -> Self {
        Self {
            base___tuple_leaf: __tuple_leaf::<0, ZoneLabelRef>::with_t(__args),
            base___tuple_leaf_: __tuple_leaf::<1, *mut Node>::with_t_handle_no_heap_writes_interrupt(__args_2),
        }
    }
}

impl TupleImplUsize<ConstOrV<Word32, u32>> {
    #[inline]
    pub unsafe fn with___forward_args_bool(p1: __forward_args, __args: bool) -> Self {
        Self { base: __tuple_leaf::<0, ConstOrV<Word32, u32>>::with_t_bool_ref(__args) }
    }

    #[inline]
    pub unsafe fn with___forward_args_i32(p1: __forward_args, __args: i32) -> Self {
        Self { base: __tuple_leaf::<0, ConstOrV<Word32, u32>>::with_t_i32(__args) }
    }

    #[inline]
    pub unsafe fn with_forward_args_elements_kind(p1: __forward_args, __args: ElementsKind) -> Self {
        Self { base: __tuple_leaf::<0, ConstOrV<Word32, u32>>::with_t_elements_kind(__args) }
    }
}

impl TupleImplUsize<ConstOrV<Word64, usize>> {
    #[inline]
    pub unsafe fn with___forward_args_i32(p1: __forward_args, __args: i32) -> Self {
        Self { base: __tuple_leaf::<0, ConstOrV<Word64, usize>>::with_t_i32(__args) }
    }

    #[inline]
    pub unsafe fn with_forward_args_word64(
        p1: __forward_args,
        __args: *mut ScopedVar<Word64, AssemblerDataViewLoweringReducerVariableReducer>,
    ) -> Self {
        Self { base: __tuple_leaf::<0, ConstOrV<Word64, usize>>::with_t_word64(__args) }
    }
}

#[inline]
pub unsafe fn __memberwise_copy_assign_object(
    __dest: *mut TupleObjectWord32V,
    __source: *const TupleObjectWord32V,
    p3: __integer_sequence_3,
) {
    *get_mut_0::<V<Object>, V<Word32>, V<Word32>>(__dest) =
        *get_copy_0_tuple::<V<Object>, V<Word32>, V<Word32>>(__source);
    __swallow(
        &mut 0,
        &mut {
            *get_mut_1::<V<Object>, V<Word32>, V<Word32>>(__dest) =
                *get_copy_1_tuple::<V<Object>, V<Word32>, V<Word32>>(__source);
            0
        },
        &mut {
            *get_mut_2_2::<V<Object>, V<Word32>, V<Word32>>(__dest) =
                *get_copy_2_2::<V<Object>, V<Word32>, V<Word32>>(__source);
            0
        },
    );
}

#[inline]
pub unsafe fn __memberwise_copy_assign_value_node(
    __dest: *mut TupleValueNode,
    __source: *const TupleValueNode,
    p3: __integer_sequence_2,
) {
    *get_mut_value_node_0(__dest) = *get_copy_value_node_0(__source);
    crate::lib::tuple::__swallow(&mut 0, &mut {
        *get_mut_value_node_1(__dest) = *get_copy_value_node_1(__source);
        0
    });
}

#[inline]
pub unsafe fn __memberwise_forward_assign(
    __dest: *mut tuple_2<*mut shared_ptr<NativeModule>, *mut bool>,
    __source: *mut TupleNativeModule,
    p3: __type_list<shared_ptr<NativeModule>, bool>,
    p4: __integer_sequence_2,
) {
    <shared_ptr<NativeModule>>::assign_move(
        get_mut_0_5::<shared_ptr<NativeModule>, bool>(__dest),
        get_mut_native_module_0(__source),
    );
    crate::lib::tuple::__swallow(&mut 0, &mut {
        *get_mut_1_5::<shared_ptr<NativeModule>, bool>(__dest) = *get_mut_native_module_1(__source);
        0
    });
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
    pub __base: __tuple_impl<bool, *const DeoptimizeParameters>,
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
    pub unsafe fn parts(self) -> (bool,) { (self.__base.base.__value,) }

    /// tuple(const T&...) constructors (including allocator_arg_t variants)
    #[inline]
    pub unsafe fn from_copy(__t: bool) -> Self {
        Self { __base: TupleImplUsize::<bool>::with___forward_args(__forward_args { _empty: 0 }, __t) }
    }

    #[inline]
    pub unsafe fn new(__u: bool) -> Self {
        Self { __base: TupleImplUsize::<bool>::with___forward_args(__forward_args { _empty: 0 }, __u) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleBool {
    pub __base: TupleImplUsize<bool>,
}

impl tuple_2_2<*const MapRef, *const OptionalObjectRef> {
    #[inline(always)]
    pub unsafe fn parts(self) -> (*const MapRef, *const OptionalObjectRef) {
        (self.__base.base___tuple_leaf.__value, self.__base.base___tuple_leaf_.__value)
    }
}

impl TupleTSCallDescriptor {
    #[inline(always)]
    pub unsafe fn parts(self) -> (*const TSCallDescriptor, OpEffects) {
        (self.__base.base___tuple_leaf.__value, self.__base.base___tuple_leaf_.__value)
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn new(__t: *const TSCallDescriptor, __t_2: OpEffects) -> Self {
        Self {
            __base: __tuple_impl::<*const TSCallDescriptor, OpEffects>::with___forward_args(
                __forward_args { _empty: 0 },
                __t,
                __t_2,
            ),
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleTSCallDescriptor {
    pub __base: __tuple_impl<*const TSCallDescriptor, OpEffects>,
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleStructType {
    pub __base: __tuple_impl<*const StructType, ModuleTypeIndex>,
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
    pub __base: __tuple_impl<i32, *mut Label>,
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

impl TupleI32_2<i16, *const u8, u32> {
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

impl TupleI16U32 {
    #[inline(always)]
    pub unsafe fn parts(self) -> (i16, u32) {
        (self.__base.base___tuple_leaf.__value, self.__base.base___tuple_leaf_.__value)
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn new(__u: i16, __u_2: u32) -> Self {
        Self { __base: __tuple_impl::<i16, u32>::with___forward_args(__forward_args { _empty: 0 }, __u, __u_2) }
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
    pub unsafe fn parts(self) -> (i16, *mut Label) {
        (self.__base.base___tuple_leaf.__value, self.__base.base___tuple_leaf_.__value)
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn new(__u: i16, __u_2: *mut Label) -> Self {
        Self { __base: __tuple_impl::<i16, *mut Label>::with___forward_args(__forward_args { _empty: 0 }, __u, __u_2) }
    }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleI16Label {
    pub __base: __tuple_impl<i16, *mut Label>,
}

impl TupleI16 {
    #[inline(always)]
    pub unsafe fn parts(self) -> (i16,) { (self.__base.base.__value,) }

    #[inline]
    pub unsafe fn new(__u: i16) -> Self {
        Self { __base: TupleImplUsize::<i16>::with___forward_args(__forward_args { _empty: 0 }, __u) }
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

#[cfg(not(feature = "libv8.so"))]
impl TupleNativeModule {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        __tuple_impl::<shared_ptr<NativeModule>, bool>::destroy_4(&raw mut (*this).__base);
    }

    #[inline]
    pub unsafe fn new(__u: shared_ptr<NativeModule>, __u_2: *mut bool) -> Self {
        Self {
            __base: __tuple_impl::<shared_ptr<NativeModule>, bool>::with___forward_args_move::<shared_ptr<NativeModule>>(
                __forward_args { _empty: 0 },
                __u,
                __u_2,
            ),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleValueTypeVector {
    pub __base: TupleImplU8,
}

impl TupleValueTypeVector {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TupleImplU8::destroy_2(&raw mut (*this).__base); }

    #[inline]
    pub unsafe fn new(
        __u: *mut vector<ValueType, allocator<ValueType>>,
        __u_2: *mut vector<u8, allocator<u8>>,
    ) -> Self {
        Self { __base: TupleImplU8::with_forward_args_value_type(__forward_args { _empty: 0 }, __u, __u_2) }
    }
}

impl TupleU32Str {
    #[inline(always)]
    pub unsafe fn parts(self) -> (u32, *const u8) {
        (self.__base.base___tuple_leaf.__value, self.__base.base___tuple_leaf_.__value)
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn new(__u: u32, __u_2: *const u8) -> Self {
        Self { __base: __tuple_impl::<u32, *const u8>::with___forward_args(__forward_args { _empty: 0 }, __u, __u_2) }
    }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleU32Str {
    pub __base: __tuple_impl<u32, *const u8>,
}

impl TupleU32U32 {
    #[inline(always)]
    pub unsafe fn parts(self) -> (u32, u32) {
        (self.__base.base___tuple_leaf.__value, self.__base.base___tuple_leaf_.__value)
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn new(__u: u32, __u_2: u32) -> Self {
        Self { __base: __tuple_impl::<u32, u32>::with___forward_args(__forward_args { _empty: 0 }, __u, __u_2) }
    }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleU32U32 {
    pub __base: __tuple_impl<u32, u32>,
}

impl TupleU32Label {
    #[inline(always)]
    pub unsafe fn parts(self) -> (u32, *mut Label) {
        (self.__base.base___tuple_leaf.__value, self.__base.base___tuple_leaf_.__value)
    }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleU32Label {
    pub __base: __tuple_impl<u32, *mut Label>,
}

impl tuple_1_5 {
    #[inline(always)]
    pub unsafe fn parts(self) -> (u32,) { (self.__base.base.__value,) }
}

impl TupleU16I32 {
    #[inline(always)]
    pub unsafe fn parts(self) -> (u16, i32) {
        (self.__base.base___tuple_leaf.__value, self.__base.base___tuple_leaf_.__value)
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn new(__u: u16, __u_2: i32) -> Self {
        Self { __base: __tuple_impl::<u16, i32>::with___forward_args(__forward_args { _empty: 0 }, __u, __u_2) }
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
    pub unsafe fn parts(self) -> (u16, i16) {
        (self.__base.base___tuple_leaf.__value, self.__base.base___tuple_leaf_.__value)
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn new(__u: u16, __u_2: i16) -> Self {
        Self { __base: __tuple_impl::<u16, i16>::with___forward_args(__forward_args { _empty: 0 }, __u, __u_2) }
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
    pub unsafe fn parts(self) -> (u16, u32) {
        (self.__base.base___tuple_leaf.__value, self.__base.base___tuple_leaf_.__value)
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn new(__u: u16, __u_2: u32) -> Self {
        Self { __base: __tuple_impl::<u16, u32>::with___forward_args(__forward_args { _empty: 0 }, __u, __u_2) }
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
    pub unsafe fn parts(self) -> (u16, u16) {
        (self.__base.base___tuple_leaf.__value, self.__base.base___tuple_leaf_.__value)
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn new(__u: u16, __u_2: u16) -> Self {
        Self { __base: __tuple_impl::<u16, u16>::with___forward_args(__forward_args { _empty: 0 }, __u, __u_2) }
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
    pub unsafe fn parts(self) -> (u16, *mut Label) {
        (self.__base.base___tuple_leaf.__value, self.__base.base___tuple_leaf_.__value)
    }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleU16Label {
    pub __base: __tuple_impl<u16, *mut Label>,
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleU16RegisterRepresentation {
    pub __base: __tuple_impl<u16, RegisterRepresentation>,
}

impl TupleU16StackCheckFlag {
    #[inline(always)]
    pub unsafe fn parts(self) -> (u16, StackCheckFlag) {
        (self.__base.base___tuple_leaf.__value, self.__base.base___tuple_leaf_.__value)
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn new(__u: u16, __u_2: StackCheckFlag) -> Self {
        Self {
            __base: __tuple_impl::<u16, StackCheckFlag>::with___forward_args(__forward_args { _empty: 0 }, __u, __u_2),
        }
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
    pub unsafe fn parts(self) -> (u16,) { (self.__base.base.__value,) }

    #[inline]
    pub unsafe fn new(__u: u16) -> Self {
        Self { __base: TupleImplUsize::<u16>::with___forward_args(__forward_args { _empty: 0 }, __u) }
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
    pub unsafe fn destroy(this: *mut Self) { TupleImplWord32SmallVectorWord32::destroy_2(&raw mut (*this).__base); }

    // [tuple.cnstr]

    /// tuple() constructors (including allocator_arg_t variants)
    #[inline]
    pub unsafe fn construct(this: *mut Self) { TupleImplWord32SmallVectorWord32::construct(&raw mut (*this).__base); }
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

impl tuple_2<*mut Flag, *mut Flag> {
    #[inline(always)]
    pub unsafe fn parts(self) -> (*mut Flag, *mut Flag) {
        (self.__base.base___tuple_leaf.__value, self.__base.base___tuple_leaf_.__value)
    }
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
    pub __base: __tuple_impl<Handle<ScopeInfo>, u32>,
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleSharedFunctionInfoFeedbackCell {
    pub __base: __tuple_impl<Handle<SharedFunctionInfo>, Handle<FeedbackCell>>,
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleLabelByteArray {
    pub __base: __tuple_impl<*mut Label, Handle<ByteArray>>,
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleLabelU8 {
    pub __base: __tuple_impl<*mut Label, ZoneVector<u8>>,
}

impl tuple_1_2<*mut Label> {
    #[inline(always)]
    pub unsafe fn parts(self) -> (*mut Label,) { (self.__base.base.__value,) }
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
    pub unsafe fn parts(self) -> (SourcePosition, i32) {
        (self.__base.base___tuple_leaf.__value, self.__base.base___tuple_leaf_.__value)
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn new(__u: SourcePosition, __u_2: i32) -> Self {
        Self {
            __base: __tuple_impl::<SourcePosition, i32>::with___forward_args(__forward_args { _empty: 0 }, __u, __u_2),
        }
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
        (self.__base.base___tuple_leaf.__value, self.__base.base___tuple_leaf_.__value)
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn new(__u: Tagged<AbstractCode>, __u_2: i32) -> Self {
        Self {
            __base: __tuple_impl::<Tagged<AbstractCode>, i32>::with___forward_args(
                __forward_args { _empty: 0 },
                __u,
                __u_2,
            ),
        }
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
    pub unsafe fn parts(self) -> (*mut Block, bool) {
        (self.__base.base___tuple_leaf.__value, self.__base.base___tuple_leaf_.__value)
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn new(__t: *mut Block, __t_2: bool) -> Self {
        Self { __base: __tuple_impl::<*mut Block, bool>::with___forward_args(__forward_args { _empty: 0 }, __t, __t_2) }
    }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleBlock {
    pub __base: __tuple_impl<*mut Block, bool>,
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
    pub unsafe fn parts(self) -> (V<Any>, V<Any>) {
        (self.__base.base___tuple_leaf.__value, self.__base.base___tuple_leaf_.__value)
    }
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
pub struct TupleIeee754Function_2 {
    pub __base: TupleImplUsize<Float64Ieee754BinaryIeee754Function>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleIeee754Function {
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
pub struct TupleValueNode {
    pub __base: __tuple_impl<*mut ValueNode, i32>,
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleZoneLabelRef {
    pub __base: __tuple_impl<ZoneLabelRef, *mut Node>,
}

impl TupleStandardCharacterSetU32 {
    #[inline(always)]
    pub unsafe fn parts(self) -> (StandardCharacterSet, u32) {
        (self.__base.base___tuple_leaf.__value, self.__base.base___tuple_leaf_.__value)
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn new(__u: StandardCharacterSet, __u_2: u32) -> Self {
        Self {
            __base: __tuple_impl::<StandardCharacterSet, u32>::with___forward_args(
                __forward_args { _empty: 0 },
                __u,
                __u_2,
            ),
        }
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
    pub unsafe fn parts(self) -> (StandardCharacterSet, *mut Label) {
        (self.__base.base___tuple_leaf.__value, self.__base.base___tuple_leaf_.__value)
    }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TupleStandardCharacterSetLabel {
    pub __base: __tuple_impl<StandardCharacterSet, *mut Label>,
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

impl tuple<i32, bool, SourcePosition> {
    #[inline]
    pub unsafe fn new_i32() -> Self { Self { __base: __tuple_impl_3::<i32, bool, SourcePosition>::new_i32() } }
}

#[cfg(not(feature = "libv8.so"))]
impl TupleVV<V<Word32>> {
    #[inline]
    pub unsafe fn new() -> Self { Self { __base: __tuple_impl::<V<Word32>, V<Word32>>::new() } }
}

#[cfg(not(feature = "libv8.so"))]
impl TupleBoolDeoptimizeParameters {
    #[inline]
    pub unsafe fn new(__t: bool, __t_2: *const DeoptimizeParameters) -> Self {
        Self {
            __base: __tuple_impl::<bool, *const DeoptimizeParameters>::with___forward_args(
                __forward_args { _empty: 0 },
                __t,
                __t_2,
            ),
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TupleBoolTrapId {
    #[inline]
    pub unsafe fn new(__t: bool, __t_2: TrapId) -> Self {
        Self { __base: __tuple_impl::<bool, TrapId>::with___forward_args(__forward_args { _empty: 0 }, __t, __t_2) }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TupleBoolFrameStateData {
    #[inline]
    pub unsafe fn new(__t: bool, __t_2: *const FrameStateData) -> Self {
        Self {
            __base: __tuple_impl::<bool, FrameStateData>::with___forward_args_3(
                __forward_args { _empty: 0 },
                __t,
                __t_2,
            ),
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl tuple_2_3<*const *const Block, *mut *mut Block> {
    #[inline]
    pub unsafe fn new(__t: *const *const Block, __t_2: *mut *mut Block) -> Self {
        Self {
            __base: __tuple_impl::<*const *const Block, *mut *mut Block>::with___forward_args(
                __forward_args { _empty: 0 },
                __t,
                __t_2,
            ),
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TupleStructType {
    #[inline]
    pub unsafe fn new(__t: *const StructType, __t_2: ModuleTypeIndex) -> Self {
        Self {
            __base: __tuple_impl::<*const StructType, ModuleTypeIndex>::with___forward_args(
                __forward_args { _empty: 0 },
                __t,
                __t_2,
            ),
        }
    }
}

impl TupleArray<array<u8, 16>> {
    #[inline]
    pub unsafe fn new(__t: array<u8, 16>) -> Self {
        Self { __base: TupleImplUsize::<array<u8, 16>>::with___forward_args(__forward_args { _empty: 0 }, __t) }
    }
}

impl TupleArray<array<u8, 32>> {
    #[inline]
    pub unsafe fn new(__t: *const array<u8, 32>) -> Self {
        Self { __base: TupleImplUsize::<array<u8, 32>>::with___forward_args_4(__forward_args { _empty: 0 }, __t) }
    }
}

impl tuple_1_4 {
    #[inline]
    pub unsafe fn new(__t: usize) -> Self {
        Self { __base: TupleImplUsize::<usize>::with___forward_args(__forward_args { _empty: 0 }, __t) }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TupleU16RegisterRepresentation {
    #[inline]
    pub unsafe fn new(__t: u16, __t_2: RegisterRepresentation) -> Self {
        Self {
            __base: __tuple_impl::<u16, RegisterRepresentation>::with___forward_args(
                __forward_args { _empty: 0 },
                __t,
                __t_2,
            ),
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TupleSharedFlag {
    #[inline]
    pub unsafe fn new(__t: SharedFlag, __t_2: bool) -> Self {
        Self { __base: __tuple_impl::<SharedFlag, bool>::with___forward_args(__forward_args { _empty: 0 }, __t, __t_2) }
    }
}

impl TupleLazyDeoptOnThrow {
    #[inline]
    pub unsafe fn new(__t: LazyDeoptOnThrow) -> Self {
        Self { __base: TupleImplUsize::<LazyDeoptOnThrow>::with___forward_args(__forward_args { _empty: 0 }, __t) }
    }
}

impl TupleAbortReason {
    #[inline]
    pub unsafe fn new(__t: AbortReason) -> Self {
        Self { __base: TupleImplUsize::<AbortReason>::with___forward_args(__forward_args { _empty: 0 }, __t) }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TupleAllocationType {
    #[inline]
    pub unsafe fn new(__t: AllocationType, __t_2: AllocationAlignment) -> Self {
        Self {
            __base: __tuple_impl::<AllocationType, AllocationAlignment>::with___forward_args(
                __forward_args { _empty: 0 },
                __t,
                __t_2,
            ),
        }
    }
}

impl TupleConvertReceiverMode {
    #[inline]
    pub unsafe fn new(__t: ConvertReceiverMode) -> Self {
        Self { __base: TupleImplUsize::<ConvertReceiverMode>::with___forward_args(__forward_args { _empty: 0 }, __t) }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TupleCreateArgumentsType {
    #[inline]
    pub unsafe fn new(__t: CreateArgumentsType, __t_2: i32) -> Self {
        Self {
            __base: __tuple_impl::<CreateArgumentsType, i32>::with___forward_args(
                __forward_args { _empty: 0 },
                __t,
                __t_2,
            ),
        }
    }
}

impl TupleElementsKind {
    #[inline]
    pub unsafe fn from_copy(__t: ElementsKind) -> Self {
        Self { __base: TupleImplUsize::<ElementsKind>::with___forward_args(__forward_args { _empty: 0 }, __t) }
    }

    #[inline]
    pub unsafe fn new(__u: ElementsKind) -> Self {
        Self { __base: TupleImplUsize::<ElementsKind>::with___forward_args(__forward_args { _empty: 0 }, __u) }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TupleScopeInfo {
    #[inline]
    pub unsafe fn new(__t: Handle<ScopeInfo>, __t_2: u32) -> Self {
        Self {
            __base: __tuple_impl::<Handle<ScopeInfo>, u32>::with___forward_args(
                __forward_args { _empty: 0 },
                __t,
                __t_2,
            ),
        }
    }

    #[inline]
    pub unsafe fn with_u(__u: Handle<ScopeInfo>, __u_2: u32) -> Self {
        Self {
            __base: __tuple_impl::<Handle<ScopeInfo>, u32>::with___forward_args(
                __forward_args { _empty: 0 },
                __u,
                __u_2,
            ),
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TupleSharedFunctionInfoFeedbackCell {
    #[inline]
    pub unsafe fn new(__t: Handle<SharedFunctionInfo>, __t_2: Handle<FeedbackCell>) -> Self {
        Self {
            __base: __tuple_impl::<Handle<SharedFunctionInfo>, Handle<FeedbackCell>>::with___forward_args(
                __forward_args { _empty: 0 },
                __t,
                __t_2,
            ),
        }
    }

    #[inline]
    pub unsafe fn with_u(__u: Handle<SharedFunctionInfo>, __u_2: Handle<FeedbackCell>) -> Self {
        Self {
            __base: __tuple_impl::<Handle<SharedFunctionInfo>, Handle<FeedbackCell>>::with___forward_args(
                __forward_args { _empty: 0 },
                __u,
                __u_2,
            ),
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TupleObjectConversionLazyDeoptOnThrow {
    #[inline]
    pub unsafe fn new(__t: ObjectConversion, __t_2: LazyDeoptOnThrow) -> Self {
        Self {
            __base: __tuple_impl::<ObjectConversion, LazyDeoptOnThrow>::with___forward_args(
                __forward_args { _empty: 0 },
                __t,
                __t_2,
            ),
        }
    }
}

impl TupleObjectConversion {
    #[inline]
    pub unsafe fn new(__t: ObjectConversion) -> Self {
        Self { __base: TupleImplUsize::<ObjectConversion>::with___forward_args(__forward_args { _empty: 0 }, __t) }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TupleRegisterRegister {
    #[inline]
    pub unsafe fn new(__t: register_x64::Register, __t_2: register_x64::Register) -> Self {
        Self {
            __base: __tuple_impl::<register_x64::Register, register_x64::Register>::with___forward_args(
                __forward_args { _empty: 0 },
                __t,
                __t_2,
            ),
        }
    }

    #[inline]
    pub unsafe fn with_u(__u: register_x64::Register, __u_2: register_x64::Register) -> Self {
        Self {
            __base: __tuple_impl::<register_x64::Register, register_x64::Register>::with___forward_args(
                __forward_args { _empty: 0 },
                __u,
                __u_2,
            ),
        }
    }
}

impl TupleRegister {
    #[inline]
    pub unsafe fn new(__t: register_x64::Register) -> Self {
        Self {
            __base: TupleImplUsize::<register_x64::Register>::with___forward_args(__forward_args { _empty: 0 }, __t),
        }
    }

    #[inline]
    pub unsafe fn from_mut(__u: register_x64::Register) -> Self {
        Self {
            __base: TupleImplUsize::<register_x64::Register>::with___forward_args(__forward_args { _empty: 0 }, __u),
        }
    }
}

impl TupleRootIndex {
    #[inline]
    pub unsafe fn new(__t: RootIndex) -> Self {
        Self { __base: TupleImplUsize::<RootIndex>::with___forward_args(__forward_args { _empty: 0 }, __t) }
    }
}

impl TupleExternalPointerTagRange {
    #[inline]
    pub unsafe fn new(__t: CppHeapPointerTagRange) -> Self {
        Self {
            __base: TupleImplUsize::<CppHeapPointerTagRange>::with___forward_args(__forward_args { _empty: 0 }, __t),
        }
    }
}

impl TupleXMMRegister {
    #[inline]
    pub unsafe fn new(__t: XMMRegister) -> Self {
        Self { __base: TupleImplUsize::<XMMRegister>::with___forward_args(__forward_args { _empty: 0 }, __t) }
    }

    #[inline]
    pub unsafe fn from_mut(__u: XMMRegister) -> Self {
        Self { __base: TupleImplUsize::<XMMRegister>::with___forward_args(__forward_args { _empty: 0 }, __u) }
    }
}

impl TupleMapRef {
    #[inline]
    pub unsafe fn new(__t: ZoneCompactSet<MapRef>) -> Self {
        Self {
            __base: TupleImplUsize::<ZoneCompactSet<MapRef>>::with___forward_args(__forward_args { _empty: 0 }, __t),
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TupleCheckForNull {
    #[inline]
    pub unsafe fn new(__t: CheckForNull, __t_2: SharedFlag) -> Self {
        Self {
            __base: __tuple_impl::<CheckForNull, SharedFlag>::with___forward_args(
                __forward_args { _empty: 0 },
                __t,
                __t_2,
            ),
        }
    }
}

impl TupleElementsTransition {
    #[inline]
    pub unsafe fn new(__t: *const ElementsTransition) -> Self {
        Self { __base: TupleImplUsize::<ElementsTransition>::with___forward_args_4(__forward_args { _empty: 0 }, __t) }
    }
}

impl TupleElementsTransitionWithMultipleSources {
    #[inline]
    pub unsafe fn new(__t: *const ElementsTransitionWithMultipleSources) -> Self {
        Self {
            __base: TupleImplUsize::<ElementsTransitionWithMultipleSources>::with___forward_args_4(
                __forward_args { _empty: 0 },
                __t,
            ),
        }
    }
}

impl TupleFeedbackSource {
    #[inline]
    pub unsafe fn new(__t: FeedbackSource) -> Self {
        Self { __base: TupleImplUsize::<FeedbackSource>::with___forward_args(__forward_args { _empty: 0 }, __t) }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TupleGrowFastElementsMode {
    #[inline]
    pub unsafe fn new(__t: GrowFastElementsMode, __t_2: FeedbackSource) -> Self {
        Self {
            __base: __tuple_impl::<GrowFastElementsMode, FeedbackSource>::with___forward_args(
                __forward_args { _empty: 0 },
                __t,
                __t_2,
            ),
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TupleJSTypedArrayRef {
    #[inline]
    pub unsafe fn new(__t: JSTypedArrayRef, __t_2: ElementsKind) -> Self {
        Self {
            __base: __tuple_impl::<JSTypedArrayRef, ElementsKind>::with___forward_args(
                __forward_args { _empty: 0 },
                __t,
                __t_2,
            ),
        }
    }
}

impl TupleNameRef {
    #[inline]
    pub unsafe fn new(__t: NameRef) -> Self {
        Self { __base: TupleImplUsize::<NameRef>::with___forward_args(__forward_args { _empty: 0 }, __t) }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TupleNativeContextRef {
    #[inline]
    pub unsafe fn new(__t: NativeContextRef, __t_2: ConvertReceiverMode) -> Self {
        Self {
            __base: __tuple_impl::<NativeContextRef, ConvertReceiverMode>::with___forward_args(
                __forward_args { _empty: 0 },
                __t,
                __t_2,
            ),
        }
    }
}

impl TupleStackCheckKind {
    #[inline]
    pub unsafe fn new(__t: StackCheckKind) -> Self {
        Self { __base: TupleImplUsize::<StackCheckKind>::with___forward_args(__forward_args { _empty: 0 }, __t) }
    }
}

impl TupleWasmTypeCheckConfig {
    #[inline]
    pub unsafe fn new(__t: WasmTypeCheckConfig) -> Self {
        Self { __base: TupleImplUsize::<WasmTypeCheckConfig>::with___forward_args(__forward_args { _empty: 0 }, __t) }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TupleArgumentsLengthOpKind {
    #[inline]
    pub unsafe fn new(__t: ArgumentsLengthOpKind, __t_2: i32) -> Self {
        Self {
            __base: __tuple_impl::<ArgumentsLengthOpKind, i32>::with___forward_args(
                __forward_args { _empty: 0 },
                __t,
                __t_2,
            ),
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TupleAtomicWord32PairOpKind {
    #[inline]
    pub unsafe fn new(__t: AtomicWord32PairOpKind, __t_2: i32) -> Self {
        Self {
            __base: __tuple_impl::<AtomicWord32PairOpKind, i32>::with___forward_args(
                __forward_args { _empty: 0 },
                __t,
                __t_2,
            ),
        }
    }
}

impl TupleBigIntBinopOpKind {
    #[inline]
    pub unsafe fn new(__t: BigIntBinopOpKind) -> Self {
        Self { __base: TupleImplUsize::<BigIntBinopOpKind>::with___forward_args(__forward_args { _empty: 0 }, __t) }
    }
}

impl TupleBigIntComparisonOpKind {
    #[inline]
    pub unsafe fn new(__t: BigIntComparisonOpKind) -> Self {
        Self {
            __base: TupleImplUsize::<BigIntComparisonOpKind>::with___forward_args(__forward_args { _empty: 0 }, __t),
        }
    }
}

impl TupleBigIntUnaryOpKind {
    #[inline]
    pub unsafe fn new(__t: BigIntUnaryOpKind) -> Self {
        Self { __base: TupleImplUsize::<BigIntUnaryOpKind>::with___forward_args(__forward_args { _empty: 0 }, __t) }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TupleComparisonOpKind {
    #[inline]
    pub unsafe fn new(__t: ComparisonOpKind, __t_2: RegisterRepresentation) -> Self {
        Self {
            __base: __tuple_impl::<ComparisonOpKind, RegisterRepresentation>::with___forward_args(
                __forward_args { _empty: 0 },
                __t,
                __t_2,
            ),
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TupleConstantOpKind {
    #[inline]
    pub unsafe fn new(__t: ConstantOpKind, __t_2: ConstantOpStorage) -> Self {
        Self {
            __base: __tuple_impl::<ConstantOpKind, ConstantOpStorage>::with___forward_args(
                __forward_args { _empty: 0 },
                __t,
                __t_2,
            ),
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TupleUntaggedKind {
    #[inline]
    pub unsafe fn new(
        __t: ConvertJSPrimitiveToUntaggedOpUntaggedKind,
        __t_2: ConvertJSPrimitiveToUntaggedOpInputAssumptions,
    ) -> Self {
        Self {
            __base: __tuple_impl::<
                ConvertJSPrimitiveToUntaggedOpUntaggedKind,
                ConvertJSPrimitiveToUntaggedOpInputAssumptions,
            >::with___forward_args(__forward_args { _empty: 0 }, __t, __t_2),
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TupleJSPrimitiveKind {
    #[inline]
    pub unsafe fn new(__t: ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind, __t_2: FeedbackSource) -> Self {
        Self { __base: __tuple_impl::<ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind, FeedbackSource>::with___forward_args(__forward_args { _empty: 0 }, __t, __t_2) }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TupleConvertOpKind {
    #[inline]
    pub unsafe fn new(__t: ConvertOpKind, __t_2: ConvertOpKind) -> Self {
        Self {
            __base: __tuple_impl::<ConvertOpKind, ConvertOpKind>::with___forward_args(
                __forward_args { _empty: 0 },
                __t,
                __t_2,
            ),
        }
    }
}

impl TupleDoubleArrayMinMaxOpKind {
    #[inline]
    pub unsafe fn new(__t: DoubleArrayMinMaxOpKind) -> Self {
        Self {
            __base: TupleImplUsize::<DoubleArrayMinMaxOpKind>::with___forward_args(__forward_args { _empty: 0 }, __t),
        }
    }
}

impl TupleFindOrderedHashEntryOpKind {
    #[inline]
    pub unsafe fn new(__t: FindOrderedHashEntryOpKind) -> Self {
        Self {
            __base: TupleImplUsize::<FindOrderedHashEntryOpKind>::with___forward_args(
                __forward_args { _empty: 0 },
                __t,
            ),
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TupleFloatBinopOpKind {
    #[inline]
    pub unsafe fn new(__t: FloatBinopOpKind, __t_2: FloatRepresentation) -> Self {
        Self {
            __base: __tuple_impl::<FloatBinopOpKind, FloatRepresentation>::with___forward_args(
                __forward_args { _empty: 0 },
                __t,
                __t_2,
            ),
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TupleFloatUnaryOpKind {
    #[inline]
    pub unsafe fn new(__t: FloatUnaryOpKind, __t_2: FloatRepresentation) -> Self {
        Self {
            __base: __tuple_impl::<FloatUnaryOpKind, FloatRepresentation>::with___forward_args(
                __forward_args { _empty: 0 },
                __t,
                __t_2,
            ),
        }
    }
}

impl TupleFrameConstantOpKind {
    #[inline]
    pub unsafe fn new(__t: FrameConstantOpKind) -> Self {
        Self { __base: TupleImplUsize::<FrameConstantOpKind>::with___forward_args(__forward_args { _empty: 0 }, __t) }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TupleGenericBinopOpKind {
    #[inline]
    pub unsafe fn new(__t: GenericBinopOpKind, __t_2: LazyDeoptOnThrow) -> Self {
        Self {
            __base: __tuple_impl::<GenericBinopOpKind, LazyDeoptOnThrow>::with___forward_args(
                __forward_args { _empty: 0 },
                __t,
                __t_2,
            ),
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TupleGenericUnopOpKind {
    #[inline]
    pub unsafe fn new(__t: GenericUnopOpKind, __t_2: LazyDeoptOnThrow) -> Self {
        Self {
            __base: __tuple_impl::<GenericUnopOpKind, LazyDeoptOnThrow>::with___forward_args(
                __forward_args { _empty: 0 },
                __t,
                __t_2,
            ),
        }
    }
}

impl TupleJSStackCheckOpKind {
    #[inline]
    pub unsafe fn new(__t: JSStackCheckOpKind) -> Self {
        Self { __base: TupleImplUsize::<JSStackCheckOpKind>::with___forward_args(__forward_args { _empty: 0 }, __t) }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TupleLoadOpKind {
    #[inline]
    pub unsafe fn new(__t: LoadOpKind, __t_2: Simd128LoadPairDeinterleaveOpKind) -> Self {
        Self {
            __base: __tuple_impl::<LoadOpKind, Simd128LoadPairDeinterleaveOpKind>::with___forward_args(
                __forward_args { _empty: 0 },
                __t,
                __t_2,
            ),
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TupleNewArrayOpKind {
    #[inline]
    pub unsafe fn new(__t: NewArrayOpKind, __t_2: AllocationType) -> Self {
        Self {
            __base: __tuple_impl::<NewArrayOpKind, AllocationType>::with___forward_args(
                __forward_args { _empty: 0 },
                __t,
                __t_2,
            ),
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TupleNumericKind {
    #[inline]
    pub unsafe fn new(__t: NumericKind, __t_2: FloatRepresentation) -> Self {
        Self {
            __base: __tuple_impl::<NumericKind, FloatRepresentation>::with___forward_args(
                __forward_args { _empty: 0 },
                __t,
                __t_2,
            ),
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TupleObjectIsOpKind {
    #[inline]
    pub unsafe fn new(__t: ObjectIsOpKind, __t_2: ObjectIsOpInputAssumptions) -> Self {
        Self {
            __base: __tuple_impl::<ObjectIsOpKind, ObjectIsOpInputAssumptions>::with___forward_args(
                __forward_args { _empty: 0 },
                __t,
                __t_2,
            ),
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TupleOpEffects {
    #[inline]
    pub unsafe fn new(__t: OpEffects, __t_2: bool) -> Self {
        Self { __base: __tuple_impl::<OpEffects, bool>::with___forward_args(__forward_args { _empty: 0 }, __t, __t_2) }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TupleOverflowCheckedBinopOpKind {
    #[inline]
    pub unsafe fn new(__t: OverflowCheckedBinopOpKind, __t_2: WordRepresentation) -> Self {
        Self {
            __base: __tuple_impl::<OverflowCheckedBinopOpKind, WordRepresentation>::with___forward_args(
                __forward_args { _empty: 0 },
                __t,
                __t_2,
            ),
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TupleOverflowCheckedUnaryOpKind {
    #[inline]
    pub unsafe fn new(__t: OverflowCheckedUnaryOpKind, __t_2: WordRepresentation) -> Self {
        Self {
            __base: __tuple_impl::<OverflowCheckedUnaryOpKind, WordRepresentation>::with___forward_args(
                __forward_args { _empty: 0 },
                __t,
                __t_2,
            ),
        }
    }
}

impl tuple<RegisterRepresentation, Type, bool> {
    #[inline]
    pub unsafe fn with_3_t_register_representation(
        __t: RegisterRepresentation,
        __t_2: *const Type,
        __t_3: bool,
    ) -> Self {
        Self {
            __base: __tuple_impl_3::<RegisterRepresentation, Type, bool>::with_forward_args_type(
                __forward_args { _empty: 0 },
                __t,
                __t_2,
                __t_3,
            ),
        }
    }
}

impl TupleRegisterRepresentation {
    #[inline]
    pub unsafe fn new(__t: RegisterRepresentation) -> Self {
        Self {
            __base: TupleImplUsize::<RegisterRepresentation>::with___forward_args(__forward_args { _empty: 0 }, __t),
        }
    }
}

impl TupleSameValueOpMode {
    #[inline]
    pub unsafe fn new(__t: SameValueOpMode) -> Self {
        Self { __base: TupleImplUsize::<SameValueOpMode>::with___forward_args(__forward_args { _empty: 0 }, __t) }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TupleShiftOpKind {
    #[inline]
    pub unsafe fn new(__t: ShiftOpKind, __t_2: WordRepresentation) -> Self {
        Self {
            __base: __tuple_impl::<ShiftOpKind, WordRepresentation>::with___forward_args(
                __forward_args { _empty: 0 },
                __t,
                __t_2,
            ),
        }
    }
}

impl TupleSimd128BinopOpKind {
    #[inline]
    pub unsafe fn new(__t: Simd128BinopOpKind) -> Self {
        Self { __base: TupleImplUsize::<Simd128BinopOpKind>::with___forward_args(__forward_args { _empty: 0 }, __t) }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TupleSimd128ExtractLaneOpKind {
    #[inline]
    pub unsafe fn new(__t: Simd128ExtractLaneOpKind, __t_2: u8) -> Self {
        Self {
            __base: __tuple_impl::<Simd128ExtractLaneOpKind, u8>::with___forward_args(
                __forward_args { _empty: 0 },
                __t,
                __t_2,
            ),
        }
    }
}

impl TupleSimd128ReduceOpKind {
    #[inline]
    pub unsafe fn new(__t: Simd128ReduceOpKind) -> Self {
        Self { __base: TupleImplUsize::<Simd128ReduceOpKind>::with___forward_args(__forward_args { _empty: 0 }, __t) }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TupleSimd128ReplaceLaneOpKind {
    #[inline]
    pub unsafe fn new(__t: Simd128ReplaceLaneOpKind, __t_2: u8) -> Self {
        Self {
            __base: __tuple_impl::<Simd128ReplaceLaneOpKind, u8>::with___forward_args(
                __forward_args { _empty: 0 },
                __t,
                __t_2,
            ),
        }
    }
}

impl TupleSimd128ShiftOpKind {
    #[inline]
    pub unsafe fn new(__t: Simd128ShiftOpKind) -> Self {
        Self { __base: TupleImplUsize::<Simd128ShiftOpKind>::with___forward_args(__forward_args { _empty: 0 }, __t) }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TupleSimd128ShuffleOpKind {
    #[inline]
    pub unsafe fn new(__t: Simd128ShuffleOpKind, __t_2: array<u8, 16>) -> Self {
        Self {
            __base: __tuple_impl::<Simd128ShuffleOpKind, array<u8, 16>>::with___forward_args(
                __forward_args { _empty: 0 },
                __t,
                __t_2,
            ),
        }
    }
}

impl TupleSimd128SplatOpKind {
    #[inline]
    pub unsafe fn new(__t: Simd128SplatOpKind) -> Self {
        Self { __base: TupleImplUsize::<Simd128SplatOpKind>::with___forward_args(__forward_args { _empty: 0 }, __t) }
    }
}

impl TupleSimd128TernaryOpKind {
    #[inline]
    pub unsafe fn new(__t: Simd128TernaryOpKind) -> Self {
        Self { __base: TupleImplUsize::<Simd128TernaryOpKind>::with___forward_args(__forward_args { _empty: 0 }, __t) }
    }
}

impl TupleSimd128TestOpKind {
    #[inline]
    pub unsafe fn new(__t: Simd128TestOpKind) -> Self {
        Self { __base: TupleImplUsize::<Simd128TestOpKind>::with___forward_args(__forward_args { _empty: 0 }, __t) }
    }
}

impl TupleSimd128UnaryOpKind {
    #[inline]
    pub unsafe fn new(__t: Simd128UnaryOpKind) -> Self {
        Self { __base: TupleImplUsize::<Simd128UnaryOpKind>::with___forward_args(__forward_args { _empty: 0 }, __t) }
    }
}

impl TupleSimd256BinopOpKind {
    #[inline]
    pub unsafe fn new(__t: Simd256BinopOpKind) -> Self {
        Self { __base: TupleImplUsize::<Simd256BinopOpKind>::with___forward_args(__forward_args { _empty: 0 }, __t) }
    }
}

impl TupleSimd256ShiftOpKind {
    #[inline]
    pub unsafe fn new(__t: Simd256ShiftOpKind) -> Self {
        Self { __base: TupleImplUsize::<Simd256ShiftOpKind>::with___forward_args(__forward_args { _empty: 0 }, __t) }
    }
}

impl TupleSimd256SplatOpKind {
    #[inline]
    pub unsafe fn new(__t: Simd256SplatOpKind) -> Self {
        Self { __base: TupleImplUsize::<Simd256SplatOpKind>::with___forward_args(__forward_args { _empty: 0 }, __t) }
    }
}

impl TupleSimd256TernaryOpKind {
    #[inline]
    pub unsafe fn new(__t: Simd256TernaryOpKind) -> Self {
        Self { __base: TupleImplUsize::<Simd256TernaryOpKind>::with___forward_args(__forward_args { _empty: 0 }, __t) }
    }
}

impl TupleSimd256UnaryOpKind {
    #[inline]
    pub unsafe fn new(__t: Simd256UnaryOpKind) -> Self {
        Self { __base: TupleImplUsize::<Simd256UnaryOpKind>::with___forward_args(__forward_args { _empty: 0 }, __t) }
    }
}

impl TupleSimd256UnpackOpKind {
    #[inline]
    pub unsafe fn new(__t: Simd256UnpackOpKind) -> Self {
        Self { __base: TupleImplUsize::<Simd256UnpackOpKind>::with___forward_args(__forward_args { _empty: 0 }, __t) }
    }
}

impl TupleStringAtOpKind {
    #[inline]
    pub unsafe fn new(__t: StringAtOpKind) -> Self {
        Self { __base: TupleImplUsize::<StringAtOpKind>::with___forward_args(__forward_args { _empty: 0 }, __t) }
    }
}

impl TupleStringComparisonOpKind {
    #[inline]
    pub unsafe fn new(__t: StringComparisonOpKind) -> Self {
        Self {
            __base: TupleImplUsize::<StringComparisonOpKind>::with___forward_args(__forward_args { _empty: 0 }, __t),
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TupleStringToCaseIntlOpKind {
    #[inline]
    pub unsafe fn new(__t: StringToCaseIntlOpKind, __t_2: LazyDeoptOnThrow) -> Self {
        Self {
            __base: __tuple_impl::<StringToCaseIntlOpKind, LazyDeoptOnThrow>::with___forward_args(
                __forward_args { _empty: 0 },
                __t,
                __t_2,
            ),
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TupleUntaggedKind_2 {
    #[inline]
    pub unsafe fn new(
        __t: TruncateJSPrimitiveToUntaggedOpUntaggedKind,
        __t_2: TruncateJSPrimitiveToUntaggedOpInputAssumptions,
    ) -> Self {
        Self {
            __base: __tuple_impl::<
                TruncateJSPrimitiveToUntaggedOpUntaggedKind,
                TruncateJSPrimitiveToUntaggedOpInputAssumptions,
            >::with___forward_args(__forward_args { _empty: 0 }, __t, __t_2),
        }
    }
}

impl TupleWord32PairBinopOpKind {
    #[inline]
    pub unsafe fn new(__t: Word32PairBinopOpKind) -> Self {
        Self { __base: TupleImplUsize::<Word32PairBinopOpKind>::with___forward_args(__forward_args { _empty: 0 }, __t) }
    }
}

impl TupleWord64AddSub128BinopOpKind {
    #[inline]
    pub unsafe fn new(__t: Word64AddSub128BinopOpKind) -> Self {
        Self {
            __base: TupleImplUsize::<Word64AddSub128BinopOpKind>::with___forward_args(
                __forward_args { _empty: 0 },
                __t,
            ),
        }
    }
}

impl TupleWord64MulWideOpKind {
    #[inline]
    pub unsafe fn new(__t: Word64MulWideOpKind) -> Self {
        Self { __base: TupleImplUsize::<Word64MulWideOpKind>::with___forward_args(__forward_args { _empty: 0 }, __t) }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TupleWordBinopOpKind {
    #[inline]
    pub unsafe fn new(__t: WordBinopOpKind, __t_2: WordRepresentation) -> Self {
        Self {
            __base: __tuple_impl::<WordBinopOpKind, WordRepresentation>::with___forward_args(
                __forward_args { _empty: 0 },
                __t,
                __t_2,
            ),
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TupleWordUnaryOpKind {
    #[inline]
    pub unsafe fn new(__t: WordUnaryOpKind, __t_2: WordRepresentation) -> Self {
        Self {
            __base: __tuple_impl::<WordUnaryOpKind, WordRepresentation>::with___forward_args(
                __forward_args { _empty: 0 },
                __t,
                __t_2,
            ),
        }
    }
}

impl TupleLiteralFlag {
    #[inline]
    pub unsafe fn new(__t: LiteralFlag) -> Self {
        Self { __base: TupleImplUsize::<LiteralFlag>::with___forward_args(__forward_args { _empty: 0 }, __t) }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TupleAssertConditionAbortReason {
    #[inline]
    pub unsafe fn new(__t: AssertCondition, __t_2: AbortReason) -> Self {
        Self {
            __base: __tuple_impl::<AssertCondition, AbortReason>::with___forward_args(
                __forward_args { _empty: 0 },
                __t,
                __t_2,
            ),
        }
    }
}

impl TupleIeee754Function_2 {
    #[inline]
    pub unsafe fn new(__t: Float64Ieee754BinaryIeee754Function) -> Self {
        Self {
            __base: TupleImplUsize::<Float64Ieee754BinaryIeee754Function>::with___forward_args(
                __forward_args { _empty: 0 },
                __t,
            ),
        }
    }
}

impl TupleIeee754Function {
    #[inline]
    pub unsafe fn new(__t: Float64Ieee754UnaryIeee754Function) -> Self {
        Self {
            __base: TupleImplUsize::<Float64Ieee754UnaryIeee754Function>::with___forward_args(
                __forward_args { _empty: 0 },
                __t,
            ),
        }
    }
}

impl TupleFloat64RoundKind {
    #[inline]
    pub unsafe fn new(__t: Float64RoundKind) -> Self {
        Self { __base: TupleImplUsize::<Float64RoundKind>::with___forward_args(__forward_args { _empty: 0 }, __t) }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TupleInputU32 {
    #[inline]
    pub unsafe fn new(__t: Input, __t_2: u32) -> Self {
        Self { __base: __tuple_impl::<Input, u32>::with___forward_args(__forward_args { _empty: 0 }, __t, __t_2) }
    }

    #[inline]
    pub unsafe fn with_u(__u: Input, __u_2: u32) -> Self {
        Self { __base: __tuple_impl::<Input, u32>::with___forward_args(__forward_args { _empty: 0 }, __u, __u_2) }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TupleInputSmi {
    #[inline]
    pub unsafe fn new(__t: Input, __t_2: TaggedSmi) -> Self {
        Self { __base: __tuple_impl::<Input, TaggedSmi>::with___forward_args(__forward_args { _empty: 0 }, __t, __t_2) }
    }

    #[inline]
    pub unsafe fn with_u(__u: Input, __u_2: TaggedSmi) -> Self {
        Self { __base: __tuple_impl::<Input, TaggedSmi>::with___forward_args(__forward_args { _empty: 0 }, __u, __u_2) }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TupleInputInput {
    #[inline]
    pub unsafe fn new(__t: Input, __t_2: Input) -> Self {
        Self { __base: __tuple_impl::<Input, Input>::with___forward_args(__forward_args { _empty: 0 }, __t, __t_2) }
    }

    #[inline]
    pub unsafe fn with_u(__u: Input, __u_2: Input) -> Self {
        Self { __base: __tuple_impl::<Input, Input>::with___forward_args(__forward_args { _empty: 0 }, __u, __u_2) }
    }
}

impl TupleInput {
    #[inline]
    pub unsafe fn new(__t: Input) -> Self {
        Self { __base: TupleImplUsize::<Input>::with___forward_args(__forward_args { _empty: 0 }, __t) }
    }

    #[inline]
    pub unsafe fn from_mut(__u: Input) -> Self {
        Self { __base: TupleImplUsize::<Input>::with___forward_args(__forward_args { _empty: 0 }, __u) }
    }
}

impl TupleStringEqualInputMode {
    #[inline]
    pub unsafe fn new(__t: StringEqualInputMode) -> Self {
        Self { __base: TupleImplUsize::<StringEqualInputMode>::with___forward_args(__forward_args { _empty: 0 }, __t) }
    }
}

impl TupleModuleTypeIndex {
    #[inline]
    pub unsafe fn new(__t: ModuleTypeIndex) -> Self {
        Self { __base: TupleImplUsize::<ModuleTypeIndex>::with___forward_args(__forward_args { _empty: 0 }, __t) }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TupleValueTypeTrapId {
    #[inline]
    pub unsafe fn new(__t: ValueType, __t_2: TrapId) -> Self {
        Self {
            __base: __tuple_impl::<ValueType, TrapId>::with___forward_args(__forward_args { _empty: 0 }, __t, __t_2),
        }
    }
}

impl TupleValueType {
    #[inline]
    pub unsafe fn new(__t: ValueType) -> Self {
        Self { __base: TupleImplUsize::<ValueType>::with___forward_args(__forward_args { _empty: 0 }, __t) }
    }
}

impl TupleOperation {
    #[inline]
    pub unsafe fn new(__u: Operation) -> Self {
        Self { __base: TupleImplUsize::<Operation>::with___forward_args(__forward_args { _empty: 0 }, __u) }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TupleI32I32 {
    #[inline]
    pub unsafe fn with_u(__u: i32, __u_2: i32) -> Self {
        Self { __base: __tuple_impl::<i32, i32>::with___forward_args(__forward_args { _empty: 0 }, __u, __u_2) }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TupleI32DeoptimizeReason {
    #[inline]
    pub unsafe fn new(__u: i32, __u_2: DeoptimizeReason) -> Self {
        Self {
            __base: __tuple_impl::<i32, DeoptimizeReason>::with___forward_args(
                __forward_args { _empty: 0 },
                __u,
                __u_2,
            ),
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TupleI32Label {
    #[inline]
    pub unsafe fn new(__u: i32, __u_2: *mut Label) -> Self {
        Self { __base: __tuple_impl::<i32, *mut Label>::with___forward_args(__forward_args { _empty: 0 }, __u, __u_2) }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TupleI32MaybeAssignedFlag {
    #[inline]
    pub unsafe fn new(__u: i32, __u_2: MaybeAssignedFlag) -> Self {
        Self {
            __base: __tuple_impl::<i32, MaybeAssignedFlag>::with___forward_args(
                __forward_args { _empty: 0 },
                __u,
                __u_2,
            ),
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TupleI32StackCheckFlag {
    #[inline]
    pub unsafe fn new(__u: i32, __u_2: StackCheckFlag) -> Self {
        Self {
            __base: __tuple_impl::<i32, StackCheckFlag>::with___forward_args(__forward_args { _empty: 0 }, __u, __u_2),
        }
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
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        TupleImplI16U8::construct_copy(&raw mut (*this).__base, &raw const (*other).__base);
    }
}

impl TupleI32_2<i16, ZoneVector<u8>, *mut Label> {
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
        TupleImplU32::<i16, ZoneVector<u8>, *mut Label>::construct(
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
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        TupleImplU32::<i16, ZoneVector<u8>, *mut Label>::construct_copy(
            &raw mut (*this).__base,
            &raw const (*other).__base,
        );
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
        __u_6: *mut *mut Label,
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
        );
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        TupleImplI16I32U8::construct_copy(&raw mut (*this).__base, &raw const (*other).__base);
    }
}

impl TupleBlockTreeConstIterator {
    #[inline]
    pub unsafe fn new(
        __u: __tree_const_iterator<*const Block, *mut __tree_node<*const Block, *const Block>>,
        __u_2: *mut *mut Block,
    ) -> Self {
        Self { __base: TupleImplBlock::with___forward_args(__forward_args { _empty: 0 }, __u, __u_2) }
    }
}

impl TupleDeoptimizeReason {
    #[inline]
    pub unsafe fn new(__u: DeoptimizeReason) -> Self {
        Self { __base: TupleImplUsize::<DeoptimizeReason>::with___forward_args(__forward_args { _empty: 0 }, __u) }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TupleFloat64 {
    #[inline]
    pub unsafe fn new(__u: Float64, __u_2: DeoptimizeReason) -> Self {
        Self {
            __base: __tuple_impl::<Float64, DeoptimizeReason>::with___forward_args(
                __forward_args { _empty: 0 },
                __u,
                __u_2,
            ),
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TupleLabelByteArray {
    #[inline]
    pub unsafe fn new(__u: *mut Label, __u_2: Handle<ByteArray>) -> Self {
        Self {
            __base: __tuple_impl::<*mut Label, Handle<ByteArray>>::with___forward_args(
                __forward_args { _empty: 0 },
                __u,
                __u_2,
            ),
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TupleLabelU8 {
    #[inline]
    pub unsafe fn construct(this: *mut Self, __u: *mut Label, __u_2: *mut ZoneVector<u8>) {
        __tuple_impl::<*mut Label, ZoneVector<u8>>::construct_with___forward_args_u8(
            &raw mut (*this).__base,
            __forward_args { _empty: 0 },
            __u,
            __u_2,
        );
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        __tuple_impl::<*mut Label, ZoneVector<u8>>::construct_copy_label(
            &raw mut (*this).__base,
            &raw const (*other).__base,
        );
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TupleRegisterZoneLabelRef {
    #[inline]
    pub unsafe fn new(__u: register_x64::Register, __u_2: ZoneLabelRef) -> Self {
        Self {
            __base: __tuple_impl::<register_x64::Register, ZoneLabelRef>::with___forward_args(
                __forward_args { _empty: 0 },
                __u,
                __u_2,
            ),
        }
    }
}

impl TupleTypedArrayAccessMode {
    #[inline]
    pub unsafe fn new(__u: TypedArrayAccessMode) -> Self {
        Self { __base: TupleImplUsize::<TypedArrayAccessMode>::with___forward_args(__forward_args { _empty: 0 }, __u) }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TupleXsumResult {
    #[inline]
    pub unsafe fn new_f64(__u: XsumResult, __u_2: f64) -> Self {
        Self { __base: __tuple_impl::<XsumResult, f64>::with___forward_args(__forward_args { _empty: 0 }, __u, __u_2) }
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
        Self {
            __base: __tuple_impl::<HeapObjectRef, DeoptimizeReason>::with___forward_args(
                __forward_args { _empty: 0 },
                __u,
                __u_2,
            ),
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TupleInternalizedStringRef {
    #[inline]
    pub unsafe fn new(__u: InternalizedStringRef, __u_2: DeoptimizeReason) -> Self {
        Self {
            __base: __tuple_impl::<InternalizedStringRef, DeoptimizeReason>::with___forward_args(
                __forward_args { _empty: 0 },
                __u,
                __u_2,
            ),
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl tuple_2<*mut node::Node, *mut node::Node> {
    #[inline]
    pub unsafe fn new_0_mutrtcvoid(__u: *mut *mut rt::c_void, __u_2: *mut *mut rt::c_void) -> Self {
        Self {
            __base: __tuple_impl::<*mut node::Node, *mut node::Node>::with_forward_args_node(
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
        Self {
            __base: TupleImplUsize::<ConstOrV<Word32, u32>>::with___forward_args_3::<OpIndex, OpIndex>(
                __forward_args { _empty: 0 },
                __u,
            ),
        }
    }
}

impl TupleConstOrV<ConstOrV<Word64, usize>> {
    #[inline]
    pub unsafe fn from_i32(__u: i32) -> Self {
        Self {
            __base: TupleImplUsize::<ConstOrV<Word64, usize>>::with___forward_args_i32(
                __forward_args { _empty: 0 },
                __u,
            ),
        }
    }

    #[inline]
    pub unsafe fn from_word64(__u: *mut ScopedVar<Word64, AssemblerDataViewLoweringReducerVariableReducer>) -> Self {
        Self {
            __base: TupleImplUsize::<ConstOrV<Word64, usize>>::with_forward_args_word64(
                __forward_args { _empty: 0 },
                __u,
            ),
        }
    }
}

impl TupleObjectWord32ConstOrV {
    #[inline]
    pub unsafe fn with_3_u_word32(__u: V<Object>, __u_2: V<Word32>, __u_3: i32) -> Self {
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
    pub unsafe fn with_3_u_word64_object(__u: V<Object>, __u_2: i32, __u_3: i32) -> Self {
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
    pub unsafe fn with_3_u_word64_smi(__u: V<Smi>, __u_2: V<Word64>, __u_3: V<Word32>) -> Self {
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
        Self {
            __base: __tuple_impl::<Register, NodeType>::with___forward_args(__forward_args { _empty: 0 }, __u, __u_2),
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TupleAssertConditionDeoptimizeReason {
    #[inline]
    pub unsafe fn new(__u: AssertCondition, __u_2: DeoptimizeReason) -> Self {
        Self {
            __base: __tuple_impl::<AssertCondition, DeoptimizeReason>::with___forward_args(
                __forward_args { _empty: 0 },
                __u,
                __u_2,
            ),
        }
    }
}

impl TupleBuiltinStringPrototypeCharCodeOrCodePointAtMode {
    #[inline]
    pub unsafe fn new(__u: BuiltinStringPrototypeCharCodeOrCodePointAtMode) -> Self {
        Self {
            __base: TupleImplUsize::<BuiltinStringPrototypeCharCodeOrCodePointAtMode>::with___forward_args(
                __forward_args { _empty: 0 },
                __u,
            ),
        }
    }
}

impl TupleCheckType {
    #[inline]
    pub unsafe fn new(__u: CheckType) -> Self {
        Self { __base: TupleImplUsize::<CheckType>::with___forward_args(__forward_args { _empty: 0 }, __u) }
    }
}

impl tuple<*mut DeoptFrame, Register, i32> {
    #[inline]
    pub unsafe fn with_3_u_register(__u: *mut DeoptFrame, __u_2: Register, __u_3: u32) -> Self {
        Self {
            __base: __tuple_impl_3::<*mut DeoptFrame, Register, i32>::with_forward_args_register(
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
        Self { __base: TupleImplUsize::<LoadType>::with___forward_args(__forward_args { _empty: 0 }, __u) }
    }
}

impl TupleMaglevAssemblerCheckMapsWithMigration {
    #[inline]
    pub unsafe fn with_5_u_maglev_assembler(
        __u: *mut MaglevAssembler,
        __u_2: RegisterSnapshot,
        __u_3: ZoneLabelRef,
        __u_4: *mut MapCompare,
        __u_5: *mut CheckMapsWithMigration,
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
        Self { __base: TupleImplUsize::<NumberConversionMode>::with___forward_args(__forward_args { _empty: 0 }, __u) }
    }
}

impl TupleRegisterSnapshotRegisterRegister {
    #[inline]
    pub unsafe fn new(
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

impl tuple<RegisterSnapshot, MapCompare, *mut CheckMapsWithMigrationAndDeopt> {
    #[inline]
    pub unsafe fn with_3_u_map_compare(
        __u: RegisterSnapshot,
        __u_2: *mut MapCompare,
        __u_3: *mut CheckMapsWithMigrationAndDeopt,
    ) -> Self {
        Self { __base: __tuple_impl_3::<RegisterSnapshot, MapCompare, *mut CheckMapsWithMigrationAndDeopt>::with_forward_args_map_compare(__forward_args { _empty: 0 }, __u, __u_2, __u_3) }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TupleZoneLabelRef {
    #[inline]
    pub unsafe fn new(__u: ZoneLabelRef, __u_2: *mut HandleNoHeapWritesInterrupt) -> Self {
        Self {
            __base: __tuple_impl::<ZoneLabelRef, *mut Node>::with_forward_args_zone_label_ref(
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
    pub unsafe fn assign(this: *mut Self, __tuple: *const Self) -> *mut Self {
        __memberwise_copy_assign_object(this, __tuple, rt::zeroed!(__integer_sequence_3));
        this
    }
}

impl TupleValueNode {
    #[inline]
    pub unsafe fn assign(this: *mut Self, __tuple: *const Self) -> *mut Self {
        __memberwise_copy_assign_value_node(this, __tuple, rt::zeroed!(__integer_sequence_2));
        this
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, __tuple: *mut Self) -> *mut Self {
        crate::lib::tuple::__memberwise_forward_assign::<Self, Self, *mut ValueNode, i32, ValueNode, i32>(
            this,
            __tuple,
            rt::zeroed!(__type_list<*mut ValueNode, i32>),
            rt::zeroed!(__integer_sequence_2),
        );
        this
    }
}

impl TupleOperationStateLiveness {
    #[inline]
    pub unsafe fn assign_pair(
        this: *mut Self,
        __pair: *mut pair<FixedOpIndexSidetable<OperationStateLiveness>, SparseOpIndexSideTable<BlockIndex>>,
    ) -> *mut Self {
        optional_2::<FixedOpIndexSidetable<OperationStateLiveness>, OptionalMoveBaseOperationStateLiveness>::assign_v_move_3(get_mut_0_5::<optional_2<FixedOpIndexSidetable<OperationStateLiveness>, OptionalMoveBaseOperationStateLiveness>, SparseOpIndexSideTable<BlockIndex>>(this), &raw mut (*__pair).first);
        SparseOpIndexSideTable::<BlockIndex>::assign_move(
            get_mut_1_5::<
                optional_2<FixedOpIndexSidetable<OperationStateLiveness>, OptionalMoveBaseOperationStateLiveness>,
                SparseOpIndexSideTable<BlockIndex>,
            >(this),
            &raw mut (*__pair).second,
        );
        this
    }
}

impl TupleWasmCode {
    #[inline]
    pub unsafe fn assign_pair(this: *mut Self, __pair: *mut PairWasmCodeVector) -> *mut Self {
        vector::<*mut WasmCode, allocator<*mut WasmCode>>::assign_move(
            get_mut_0_5::<
                vector<*mut WasmCode, allocator<*mut WasmCode>>,
                vector<WellKnownImport, allocator<WellKnownImport>>,
            >(this),
            &raw mut (*__pair).first,
        );
        vector::<WellKnownImport, allocator<WellKnownImport>>::assign_move(
            get_mut_1_5::<
                vector<*mut WasmCode, allocator<*mut WasmCode>>,
                vector<WellKnownImport, allocator<WellKnownImport>>,
            >(this),
            &raw mut (*__pair).second,
        );
        this
    }
}

impl tuple_2<*mut Effect, *mut Control> {
    #[inline]
    pub unsafe fn assign_pair(this: *mut Self, __pair: *mut pair<*mut node::Node, *mut node::Node>) -> *mut Self {
        Effect::assign(get_mut_0_5::<Effect, Control>(this), (*__pair).first);
        Control::assign(get_mut_1_5::<Effect, Control>(this), (*__pair).second);
        this
    }
}

impl rt::Destroy for TupleBoolLoopLabel {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleBoolLoopLabel) { TupleBoolLoopLabel::destroy_3(this) }
}

impl rt::Destroy for TupleNativeModule {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleNativeModule) { TupleNativeModule::destroy(this) }
}

impl rt::Destroy for TupleValueTypeVector {
    #[inline(always)]
    unsafe fn destroy(this: *mut TupleValueTypeVector) { TupleValueTypeVector::destroy(this) }
}

// get

#[inline]
pub unsafe fn get_mut_bool_0_deoptimize_parameters(__t: *mut TupleBoolDeoptimizeParameters) -> *mut bool {
    __tuple_leaf::<0, bool>::get_mut(&raw mut (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_mut_bool_0_bool(__t: *mut TupleBool) -> *mut bool {
    __tuple_leaf::<0, bool>::get_mut(&raw mut (*__t).__base.base)
}

#[inline]
pub unsafe fn get_mut_map_ref_ptr_0(
    __t: *mut tuple_2_2<*const MapRef, *const OptionalObjectRef>,
) -> *mut *const MapRef {
    __tuple_leaf::<0, *const MapRef>::get_mut(&raw mut (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_mut_struct_type_0(__t: *mut TupleStructType) -> *mut *const StructType {
    __tuple_leaf::<0, *const StructType>::get_mut(&raw mut (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_mut_i32_0_i32(__t: *mut TupleI32I32U32) -> *mut i32 {
    __tuple_leaf::<0, i32>::get_mut(&raw mut (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_mut_i32_0_i32_2(__t: *mut TupleI32I32Label_2) -> *mut i32 {
    __tuple_leaf::<0, i32>::get_mut(&raw mut (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_mut_i32_0_i32_3(__t: *mut TupleI32_2<i32, Handle<ByteArray>, *mut Label>) -> *mut i32 {
    __tuple_leaf::<0, i32>::get_mut(&raw mut (*__t).__base as *mut __tuple_leaf<0, i32>)
}

#[inline]
pub unsafe fn get_mut_i32_0_i32_4(__t: *mut TupleI32I32) -> *mut i32 {
    __tuple_leaf::<0, i32>::get_mut(&raw mut (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_mut_i32_0_label(__t: *mut TupleI32Label) -> *mut i32 {
    __tuple_leaf::<0, i32>::get_mut(&raw mut (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_mut_i32_0_stack_check_flag(__t: *mut TupleI32StackCheckFlag) -> *mut i32 {
    __tuple_leaf::<0, i32>::get_mut(&raw mut (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_mut_i32_0_i32_tuple(__t: *mut tuple_1_3) -> *mut i32 {
    __tuple_leaf::<0, i32>::get_mut(&raw mut (*__t).__base.base)
}

#[inline]
pub unsafe fn get_mut_block_tree_const_iterator_0(
    __t: *mut TupleBlockTreeConstIterator,
) -> *mut __tree_const_iterator<*const Block, *mut __tree_node<*const Block, *const Block>> {
    TupleLeafBlock::get_mut(&raw mut (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_mut_native_module_0(__t: *mut TupleNativeModule) -> *mut shared_ptr<NativeModule> {
    __tuple_leaf::<0, shared_ptr<NativeModule>>::get_mut(&raw mut (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_mut_u32_0(__t: *mut TupleU32Label) -> *mut u32 {
    __tuple_leaf::<0, u32>::get_mut(&raw mut (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_mut_usize(__t: *mut tuple_1_4) -> *mut usize {
    __tuple_leaf::<0, usize>::get_mut(&raw mut (*__t).__base.base)
}

#[inline]
pub unsafe fn get_mut_u16_0_label(__t: *mut TupleU16Label) -> *mut u16 {
    __tuple_leaf::<0, u16>::get_mut(&raw mut (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_mut_u16_0_register_representation(__t: *mut TupleU16RegisterRepresentation) -> *mut u16 {
    __tuple_leaf::<0, u16>::get_mut(&raw mut (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_mut_word32_0(__t: *mut TupleWord32V) -> *mut SmallVector<V<Word32>, 2> {
    TupleLeafWord32_0::get_mut(&raw mut (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_mut_shared_flag_0(__t: *mut TupleSharedFlag) -> *mut SharedFlag {
    __tuple_leaf::<0, SharedFlag>::get_mut(&raw mut (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_mut_lazy_deopt_on_throw(__t: *mut TupleLazyDeoptOnThrow) -> *mut LazyDeoptOnThrow {
    __tuple_leaf::<0, LazyDeoptOnThrow>::get_mut(&raw mut (*__t).__base.base)
}

#[inline]
pub unsafe fn get_mut_abort_reason(__t: *mut TupleAbortReason) -> *mut AbortReason {
    __tuple_leaf::<0, AbortReason>::get_mut(&raw mut (*__t).__base.base)
}

#[inline]
pub unsafe fn get_mut_allocation_type_0(__t: *mut TupleAllocationType) -> *mut AllocationType {
    __tuple_leaf::<0, AllocationType>::get_mut(&raw mut (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_mut_convert_receiver_mode(__t: *mut TupleConvertReceiverMode) -> *mut ConvertReceiverMode {
    __tuple_leaf::<0, ConvertReceiverMode>::get_mut(&raw mut (*__t).__base.base)
}

#[inline]
pub unsafe fn get_mut_create_arguments_type_0(__t: *mut TupleCreateArgumentsType) -> *mut CreateArgumentsType {
    __tuple_leaf::<0, CreateArgumentsType>::get_mut(&raw mut (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_mut_elements_kind(__t: *mut TupleElementsKind) -> *mut ElementsKind {
    __tuple_leaf::<0, ElementsKind>::get_mut(&raw mut (*__t).__base.base)
}

#[inline]
pub unsafe fn get_mut_label_0_byte_array(__t: *mut TupleLabelByteArray) -> *mut *mut Label {
    __tuple_leaf::<0, *mut Label>::get_mut(&raw mut (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_mut_label_0_label(__t: *mut tuple_1_2<*mut Label>) -> *mut *mut Label {
    __tuple_leaf::<0, *mut Label>::get_mut(&raw mut (*__t).__base.base)
}

#[inline]
pub unsafe fn get_mut_object_conversion_0(__t: *mut TupleObjectConversionLazyDeoptOnThrow) -> *mut ObjectConversion {
    __tuple_leaf::<0, ObjectConversion>::get_mut(&raw mut (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_mut_root_index(__t: *mut TupleRootIndex) -> *mut RootIndex {
    __tuple_leaf::<0, RootIndex>::get_mut(&raw mut (*__t).__base.base)
}

#[inline]
pub unsafe fn get_mut_external_pointer_tag_range(
    __t: *mut TupleExternalPointerTagRange,
) -> *mut CppHeapPointerTagRange {
    __tuple_leaf::<0, CppHeapPointerTagRange>::get_mut(&raw mut (*__t).__base.base)
}

#[inline]
pub unsafe fn get_mut_xsum_result_0(__t: *mut TupleXsumResult) -> *mut XsumResult {
    __tuple_leaf::<0, XsumResult>::get_mut(&raw mut (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_mut_map_ref_zone_compact_set(__t: *mut TupleMapRef) -> *mut ZoneCompactSet<MapRef> {
    __tuple_leaf::<0, ZoneCompactSet<MapRef>>::get_mut(&raw mut (*__t).__base.base)
}

#[inline]
pub unsafe fn get_mut_elements_transition(__t: *mut TupleElementsTransition) -> *mut ElementsTransition {
    __tuple_leaf::<0, ElementsTransition>::get_mut(&raw mut (*__t).__base.base)
}

#[inline]
pub unsafe fn get_mut_elements_transition_with_multiple_sources(
    __t: *mut TupleElementsTransitionWithMultipleSources,
) -> *mut ElementsTransitionWithMultipleSources {
    __tuple_leaf::<0, ElementsTransitionWithMultipleSources>::get_mut(&raw mut (*__t).__base.base)
}

#[inline]
pub unsafe fn get_mut_feedback_source(__t: *mut TupleFeedbackSource) -> *mut FeedbackSource {
    __tuple_leaf::<0, FeedbackSource>::get_mut(&raw mut (*__t).__base.base)
}

#[inline]
pub unsafe fn get_mut_grow_fast_elements_mode_0(__t: *mut TupleGrowFastElementsMode) -> *mut GrowFastElementsMode {
    __tuple_leaf::<0, GrowFastElementsMode>::get_mut(&raw mut (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_mut_node_0(__t: *mut tuple_2<*mut node::Node, *mut node::Node>) -> *mut *mut node::Node {
    __tuple_leaf::<0, *mut node::Node>::get_mut(&raw mut (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_mut_stack_check_kind(__t: *mut TupleStackCheckKind) -> *mut StackCheckKind {
    __tuple_leaf::<0, StackCheckKind>::get_mut(&raw mut (*__t).__base.base)
}

#[inline]
pub unsafe fn get_mut_arguments_length_op_kind_0(__t: *mut TupleArgumentsLengthOpKind) -> *mut ArgumentsLengthOpKind {
    __tuple_leaf::<0, ArgumentsLengthOpKind>::get_mut(&raw mut (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_mut_bigint_binop_op_kind(__t: *mut TupleBigIntBinopOpKind) -> *mut BigIntBinopOpKind {
    __tuple_leaf::<0, BigIntBinopOpKind>::get_mut(&raw mut (*__t).__base.base)
}

#[inline]
pub unsafe fn get_mut_bigint_comparison_op_kind(__t: *mut TupleBigIntComparisonOpKind) -> *mut BigIntComparisonOpKind {
    __tuple_leaf::<0, BigIntComparisonOpKind>::get_mut(&raw mut (*__t).__base.base)
}

#[inline]
pub unsafe fn get_mut_bigint_unary_op_kind(__t: *mut TupleBigIntUnaryOpKind) -> *mut BigIntUnaryOpKind {
    __tuple_leaf::<0, BigIntUnaryOpKind>::get_mut(&raw mut (*__t).__base.base)
}

#[inline]
pub unsafe fn get_mut_block_0(__t: *mut TupleBlock) -> *mut *mut Block {
    __tuple_leaf::<0, *mut Block>::get_mut(&raw mut (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_mut_comparison_op_kind_0(__t: *mut TupleComparisonOpKind) -> *mut ComparisonOpKind {
    __tuple_leaf::<0, ComparisonOpKind>::get_mut(&raw mut (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_mut_constant_op_kind_0(__t: *mut TupleConstantOpKind) -> *mut ConstantOpKind {
    __tuple_leaf::<0, ConstantOpKind>::get_mut(&raw mut (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_mut_untagged_kind_0(__t: *mut TupleUntaggedKind) -> *mut ConvertJSPrimitiveToUntaggedOpUntaggedKind {
    __tuple_leaf::<0, ConvertJSPrimitiveToUntaggedOpUntaggedKind>::get_mut(&raw mut (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_mut_js_primitive_kind_0(
    __t: *mut TupleJSPrimitiveKind,
) -> *mut ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind {
    __tuple_leaf::<0, ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind>::get_mut(
        &raw mut (*__t).__base.base___tuple_leaf,
    )
}

#[inline]
pub unsafe fn get_mut_convert_op_kind_0(__t: *mut TupleConvertOpKind) -> *mut ConvertOpKind {
    __tuple_leaf::<0, ConvertOpKind>::get_mut(&raw mut (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_mut_double_array_min_max_op_kind(
    __t: *mut TupleDoubleArrayMinMaxOpKind,
) -> *mut DoubleArrayMinMaxOpKind {
    __tuple_leaf::<0, DoubleArrayMinMaxOpKind>::get_mut(&raw mut (*__t).__base.base)
}

#[inline]
pub unsafe fn get_mut_find_ordered_hash_entry_op_kind(
    __t: *mut TupleFindOrderedHashEntryOpKind,
) -> *mut FindOrderedHashEntryOpKind {
    __tuple_leaf::<0, FindOrderedHashEntryOpKind>::get_mut(&raw mut (*__t).__base.base)
}

#[inline]
pub unsafe fn get_mut_float_binop_op_kind_0(__t: *mut TupleFloatBinopOpKind) -> *mut FloatBinopOpKind {
    __tuple_leaf::<0, FloatBinopOpKind>::get_mut(&raw mut (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_mut_float_unary_op_kind_0(__t: *mut TupleFloatUnaryOpKind) -> *mut FloatUnaryOpKind {
    __tuple_leaf::<0, FloatUnaryOpKind>::get_mut(&raw mut (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_mut_frame_constant_op_kind(__t: *mut TupleFrameConstantOpKind) -> *mut FrameConstantOpKind {
    __tuple_leaf::<0, FrameConstantOpKind>::get_mut(&raw mut (*__t).__base.base)
}

#[inline]
pub unsafe fn get_mut_generic_binop_op_kind_0(__t: *mut TupleGenericBinopOpKind) -> *mut GenericBinopOpKind {
    __tuple_leaf::<0, GenericBinopOpKind>::get_mut(&raw mut (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_mut_generic_unop_op_kind_0(__t: *mut TupleGenericUnopOpKind) -> *mut GenericUnopOpKind {
    __tuple_leaf::<0, GenericUnopOpKind>::get_mut(&raw mut (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_mut_js_stack_check_op_kind(__t: *mut TupleJSStackCheckOpKind) -> *mut JSStackCheckOpKind {
    __tuple_leaf::<0, JSStackCheckOpKind>::get_mut(&raw mut (*__t).__base.base)
}

#[inline]
pub unsafe fn get_mut_load_op_kind_0(__t: *mut TupleLoadOpKind) -> *mut LoadOpKind {
    __tuple_leaf::<0, LoadOpKind>::get_mut(&raw mut (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_mut_new_array_op_kind_0(__t: *mut TupleNewArrayOpKind) -> *mut NewArrayOpKind {
    __tuple_leaf::<0, NewArrayOpKind>::get_mut(&raw mut (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_mut_numeric_kind_0(__t: *mut TupleNumericKind) -> *mut NumericKind {
    __tuple_leaf::<0, NumericKind>::get_mut(&raw mut (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_mut_object_is_op_kind_0(__t: *mut TupleObjectIsOpKind) -> *mut ObjectIsOpKind {
    __tuple_leaf::<0, ObjectIsOpKind>::get_mut(&raw mut (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_mut_overflow_checked_binop_op_kind_0(
    __t: *mut TupleOverflowCheckedBinopOpKind,
) -> *mut OverflowCheckedBinopOpKind {
    __tuple_leaf::<0, OverflowCheckedBinopOpKind>::get_mut(&raw mut (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_mut_overflow_checked_unary_op_kind_0(
    __t: *mut TupleOverflowCheckedUnaryOpKind,
) -> *mut OverflowCheckedUnaryOpKind {
    __tuple_leaf::<0, OverflowCheckedUnaryOpKind>::get_mut(&raw mut (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_mut_register_representation(__t: *mut TupleRegisterRepresentation) -> *mut RegisterRepresentation {
    __tuple_leaf::<0, RegisterRepresentation>::get_mut(&raw mut (*__t).__base.base)
}

#[inline]
pub unsafe fn get_mut_same_value_op_mode(__t: *mut TupleSameValueOpMode) -> *mut SameValueOpMode {
    __tuple_leaf::<0, SameValueOpMode>::get_mut(&raw mut (*__t).__base.base)
}

#[inline]
pub unsafe fn get_mut_shift_op_kind_0(__t: *mut TupleShiftOpKind) -> *mut ShiftOpKind {
    __tuple_leaf::<0, ShiftOpKind>::get_mut(&raw mut (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_mut_simd128_binop_op_kind(__t: *mut TupleSimd128BinopOpKind) -> *mut Simd128BinopOpKind {
    __tuple_leaf::<0, Simd128BinopOpKind>::get_mut(&raw mut (*__t).__base.base)
}

#[inline]
pub unsafe fn get_mut_simd128_extract_lane_op_kind_0(
    __t: *mut TupleSimd128ExtractLaneOpKind,
) -> *mut Simd128ExtractLaneOpKind {
    __tuple_leaf::<0, Simd128ExtractLaneOpKind>::get_mut(&raw mut (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_mut_simd128_reduce_op_kind(__t: *mut TupleSimd128ReduceOpKind) -> *mut Simd128ReduceOpKind {
    __tuple_leaf::<0, Simd128ReduceOpKind>::get_mut(&raw mut (*__t).__base.base)
}

#[inline]
pub unsafe fn get_mut_simd128_replace_lane_op_kind_0(
    __t: *mut TupleSimd128ReplaceLaneOpKind,
) -> *mut Simd128ReplaceLaneOpKind {
    __tuple_leaf::<0, Simd128ReplaceLaneOpKind>::get_mut(&raw mut (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_mut_simd128_shift_op_kind(__t: *mut TupleSimd128ShiftOpKind) -> *mut Simd128ShiftOpKind {
    __tuple_leaf::<0, Simd128ShiftOpKind>::get_mut(&raw mut (*__t).__base.base)
}

#[inline]
pub unsafe fn get_mut_simd128_shuffle_op_kind_0(__t: *mut TupleSimd128ShuffleOpKind) -> *mut Simd128ShuffleOpKind {
    __tuple_leaf::<0, Simd128ShuffleOpKind>::get_mut(&raw mut (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_mut_simd128_splat_op_kind(__t: *mut TupleSimd128SplatOpKind) -> *mut Simd128SplatOpKind {
    __tuple_leaf::<0, Simd128SplatOpKind>::get_mut(&raw mut (*__t).__base.base)
}

#[inline]
pub unsafe fn get_mut_simd128_ternary_op_kind(__t: *mut TupleSimd128TernaryOpKind) -> *mut Simd128TernaryOpKind {
    __tuple_leaf::<0, Simd128TernaryOpKind>::get_mut(&raw mut (*__t).__base.base)
}

#[inline]
pub unsafe fn get_mut_simd128_test_op_kind(__t: *mut TupleSimd128TestOpKind) -> *mut Simd128TestOpKind {
    __tuple_leaf::<0, Simd128TestOpKind>::get_mut(&raw mut (*__t).__base.base)
}

#[inline]
pub unsafe fn get_mut_simd128_unary_op_kind(__t: *mut TupleSimd128UnaryOpKind) -> *mut Simd128UnaryOpKind {
    __tuple_leaf::<0, Simd128UnaryOpKind>::get_mut(&raw mut (*__t).__base.base)
}

#[inline]
pub unsafe fn get_mut_simd256_binop_op_kind(__t: *mut TupleSimd256BinopOpKind) -> *mut Simd256BinopOpKind {
    __tuple_leaf::<0, Simd256BinopOpKind>::get_mut(&raw mut (*__t).__base.base)
}

#[inline]
pub unsafe fn get_mut_simd256_shift_op_kind(__t: *mut TupleSimd256ShiftOpKind) -> *mut Simd256ShiftOpKind {
    __tuple_leaf::<0, Simd256ShiftOpKind>::get_mut(&raw mut (*__t).__base.base)
}

#[inline]
pub unsafe fn get_mut_simd256_splat_op_kind(__t: *mut TupleSimd256SplatOpKind) -> *mut Simd256SplatOpKind {
    __tuple_leaf::<0, Simd256SplatOpKind>::get_mut(&raw mut (*__t).__base.base)
}

#[inline]
pub unsafe fn get_mut_simd256_ternary_op_kind(__t: *mut TupleSimd256TernaryOpKind) -> *mut Simd256TernaryOpKind {
    __tuple_leaf::<0, Simd256TernaryOpKind>::get_mut(&raw mut (*__t).__base.base)
}

#[inline]
pub unsafe fn get_mut_simd256_unary_op_kind(__t: *mut TupleSimd256UnaryOpKind) -> *mut Simd256UnaryOpKind {
    __tuple_leaf::<0, Simd256UnaryOpKind>::get_mut(&raw mut (*__t).__base.base)
}

#[inline]
pub unsafe fn get_mut_simd256_unpack_op_kind(__t: *mut TupleSimd256UnpackOpKind) -> *mut Simd256UnpackOpKind {
    __tuple_leaf::<0, Simd256UnpackOpKind>::get_mut(&raw mut (*__t).__base.base)
}

#[inline]
pub unsafe fn get_mut_string_at_op_kind(__t: *mut TupleStringAtOpKind) -> *mut StringAtOpKind {
    __tuple_leaf::<0, StringAtOpKind>::get_mut(&raw mut (*__t).__base.base)
}

#[inline]
pub unsafe fn get_mut_string_comparison_op_kind(__t: *mut TupleStringComparisonOpKind) -> *mut StringComparisonOpKind {
    __tuple_leaf::<0, StringComparisonOpKind>::get_mut(&raw mut (*__t).__base.base)
}

#[inline]
pub unsafe fn get_mut_string_to_case_intl_op_kind_0(
    __t: *mut TupleStringToCaseIntlOpKind,
) -> *mut StringToCaseIntlOpKind {
    __tuple_leaf::<0, StringToCaseIntlOpKind>::get_mut(&raw mut (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_mut_untagged_kind_0_2(
    __t: *mut TupleUntaggedKind_2,
) -> *mut TruncateJSPrimitiveToUntaggedOpUntaggedKind {
    __tuple_leaf::<0, TruncateJSPrimitiveToUntaggedOpUntaggedKind>::get_mut(&raw mut (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_mut_word32_pair_binop_op_kind(__t: *mut TupleWord32PairBinopOpKind) -> *mut Word32PairBinopOpKind {
    __tuple_leaf::<0, Word32PairBinopOpKind>::get_mut(&raw mut (*__t).__base.base)
}

#[inline]
pub unsafe fn get_mut_word64_add_sub128_binop_op_kind(
    __t: *mut TupleWord64AddSub128BinopOpKind,
) -> *mut Word64AddSub128BinopOpKind {
    __tuple_leaf::<0, Word64AddSub128BinopOpKind>::get_mut(&raw mut (*__t).__base.base)
}

#[inline]
pub unsafe fn get_mut_word64_mul_wide_op_kind(__t: *mut TupleWord64MulWideOpKind) -> *mut Word64MulWideOpKind {
    __tuple_leaf::<0, Word64MulWideOpKind>::get_mut(&raw mut (*__t).__base.base)
}

#[inline]
pub unsafe fn get_mut_word_binop_op_kind_0(__t: *mut TupleWordBinopOpKind) -> *mut WordBinopOpKind {
    __tuple_leaf::<0, WordBinopOpKind>::get_mut(&raw mut (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_mut_word_unary_op_kind_0(__t: *mut TupleWordUnaryOpKind) -> *mut WordUnaryOpKind {
    __tuple_leaf::<0, WordUnaryOpKind>::get_mut(&raw mut (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_mut_value_node_0(__t: *mut TupleValueNode) -> *mut *mut ValueNode {
    __tuple_leaf::<0, *mut ValueNode>::get_mut(&raw mut (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_mut_standard_character_set_0(__t: *mut TupleStandardCharacterSetLabel) -> *mut StandardCharacterSet {
    __tuple_leaf::<0, i8>::get_mut(&raw mut (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_mut_module_type_index(__t: *mut TupleModuleTypeIndex) -> *mut ModuleTypeIndex {
    __tuple_leaf::<0, ModuleTypeIndex>::get_mut(&raw mut (*__t).__base.base)
}

#[inline]
pub unsafe fn get_mut_value_type(__t: *mut TupleValueType) -> *mut ValueType {
    __tuple_leaf::<0, ValueType>::get_mut(&raw mut (*__t).__base.base)
}

#[inline]
pub unsafe fn get_mut_i32_10(__t: *mut TupleI32I32U32) -> *mut *mut Label {
    __tuple_leaf::<10, *mut Label>::get_mut(&raw mut (*__t).__base.base___tuple_leaf__________)
}

#[inline]
pub unsafe fn get_mut_i32_11(__t: *mut TupleI32I32U32) -> *mut *mut Label {
    __tuple_leaf::<11, *mut Label>::get_mut(&raw mut (*__t).__base.base___tuple_leaf___________)
}

#[inline]
pub unsafe fn get_mut_bool_1(__t: *mut TupleBoolDeoptimizeParameters) -> *mut *const DeoptimizeParameters {
    __tuple_leaf::<1, *const DeoptimizeParameters>::get_mut(&raw mut (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_mut_map_ref_ptr_1(
    __t: *mut tuple_2_2<*const MapRef, *const OptionalObjectRef>,
) -> *mut *const OptionalObjectRef {
    __tuple_leaf::<1, *const OptionalObjectRef>::get_mut(&raw mut (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_mut_struct_type_1(__t: *mut TupleStructType) -> *mut ModuleTypeIndex {
    __tuple_leaf::<1, ModuleTypeIndex>::get_mut(&raw mut (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_mut_i32_1_u32(__t: *mut TupleI32I32U32) -> *mut i32 {
    __tuple_leaf::<1, i32>::get_mut(&raw mut (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_mut_i32_1_label(__t: *mut TupleI32I32Label_2) -> *mut i32 {
    __tuple_leaf::<1, i32>::get_mut(&raw mut (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_mut_i32_1_i32(__t: *mut TupleI32_2<i32, Handle<ByteArray>, *mut Label>) -> *mut i32 {
    __tuple_leaf::<1, i32>::get_mut(rt::base_after::<__tuple_leaf<0, i32>, _, _>(&raw mut (*__t).__base))
}

#[inline]
pub unsafe fn get_mut_i32_1(__t: *mut TupleI32I32) -> *mut i32 {
    __tuple_leaf::<1, i32>::get_mut(&raw mut (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_mut_i32_1_2(__t: *mut TupleI32Label) -> *mut *mut Label {
    __tuple_leaf::<1, *mut Label>::get_mut(&raw mut (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_mut_i32_1_3(__t: *mut TupleI32StackCheckFlag) -> *mut StackCheckFlag {
    __tuple_leaf::<1, StackCheckFlag>::get_mut(&raw mut (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_mut_block_tree_const_iterator_1(__t: *mut TupleBlockTreeConstIterator) -> *mut *mut *mut Block {
    __tuple_leaf::<1, *mut *mut Block>::get_mut(&raw mut (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_mut_native_module_1(__t: *mut TupleNativeModule) -> *mut bool {
    __tuple_leaf::<1, bool>::get_mut(&raw mut (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_mut_u32_1(__t: *mut TupleU32Label) -> *mut *mut Label {
    __tuple_leaf::<1, *mut Label>::get_mut(&raw mut (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_mut_u16_1_label(__t: *mut TupleU16Label) -> *mut *mut Label {
    __tuple_leaf::<1, *mut Label>::get_mut(&raw mut (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_mut_u16_1_register_representation(
    __t: *mut TupleU16RegisterRepresentation,
) -> *mut RegisterRepresentation {
    __tuple_leaf::<1, RegisterRepresentation>::get_mut(&raw mut (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_mut_word32_1(__t: *mut TupleWord32V) -> *mut SmallVector<V<Word32>, 2> {
    TupleLeafWord32_1::get_mut(&raw mut (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_mut_shared_flag_1(__t: *mut TupleSharedFlag) -> *mut bool {
    __tuple_leaf::<1, bool>::get_mut(&raw mut (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_mut_allocation_type_1(__t: *mut TupleAllocationType) -> *mut AllocationAlignment {
    __tuple_leaf::<1, AllocationAlignment>::get_mut(&raw mut (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_mut_create_arguments_type_1(__t: *mut TupleCreateArgumentsType) -> *mut i32 {
    __tuple_leaf::<1, i32>::get_mut(&raw mut (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_mut_label_1(__t: *mut TupleLabelByteArray) -> *mut Handle<ByteArray> {
    __tuple_leaf::<1, Handle<ByteArray>>::get_mut(&raw mut (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_mut_object_conversion_1(__t: *mut TupleObjectConversionLazyDeoptOnThrow) -> *mut LazyDeoptOnThrow {
    __tuple_leaf::<1, LazyDeoptOnThrow>::get_mut(&raw mut (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_mut_xsum_result_1(__t: *mut TupleXsumResult) -> *mut f64 {
    __tuple_leaf::<1, f64>::get_mut(&raw mut (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_mut_grow_fast_elements_mode_1(__t: *mut TupleGrowFastElementsMode) -> *mut FeedbackSource {
    __tuple_leaf::<1, FeedbackSource>::get_mut(&raw mut (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_mut_node_1(__t: *mut tuple_2<*mut node::Node, *mut node::Node>) -> *mut *mut node::Node {
    __tuple_leaf::<1, *mut node::Node>::get_mut(&raw mut (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_mut_arguments_length_op_kind_1(__t: *mut TupleArgumentsLengthOpKind) -> *mut i32 {
    __tuple_leaf::<1, i32>::get_mut(&raw mut (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_mut_block_1(__t: *mut TupleBlock) -> *mut bool {
    __tuple_leaf::<1, bool>::get_mut(&raw mut (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_mut_comparison_op_kind_1(__t: *mut TupleComparisonOpKind) -> *mut RegisterRepresentation {
    __tuple_leaf::<1, RegisterRepresentation>::get_mut(&raw mut (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_mut_constant_op_kind_1(__t: *mut TupleConstantOpKind) -> *mut ConstantOpStorage {
    __tuple_leaf::<1, ConstantOpStorage>::get_mut(&raw mut (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_mut_untagged_kind_1(
    __t: *mut TupleUntaggedKind,
) -> *mut ConvertJSPrimitiveToUntaggedOpInputAssumptions {
    __tuple_leaf::<1, ConvertJSPrimitiveToUntaggedOpInputAssumptions>::get_mut(
        &raw mut (*__t).__base.base___tuple_leaf_,
    )
}

#[inline]
pub unsafe fn get_mut_js_primitive_kind_1(__t: *mut TupleJSPrimitiveKind) -> *mut FeedbackSource {
    __tuple_leaf::<1, FeedbackSource>::get_mut(&raw mut (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_mut_convert_op_kind_1(__t: *mut TupleConvertOpKind) -> *mut ConvertOpKind {
    __tuple_leaf::<1, ConvertOpKind>::get_mut(&raw mut (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_mut_float_binop_op_kind_1(__t: *mut TupleFloatBinopOpKind) -> *mut FloatRepresentation {
    __tuple_leaf::<1, FloatRepresentation>::get_mut(&raw mut (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_mut_float_unary_op_kind_1(__t: *mut TupleFloatUnaryOpKind) -> *mut FloatRepresentation {
    __tuple_leaf::<1, FloatRepresentation>::get_mut(&raw mut (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_mut_generic_binop_op_kind_1(__t: *mut TupleGenericBinopOpKind) -> *mut LazyDeoptOnThrow {
    __tuple_leaf::<1, LazyDeoptOnThrow>::get_mut(&raw mut (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_mut_generic_unop_op_kind_1(__t: *mut TupleGenericUnopOpKind) -> *mut LazyDeoptOnThrow {
    __tuple_leaf::<1, LazyDeoptOnThrow>::get_mut(&raw mut (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_mut_load_op_kind_1(__t: *mut TupleLoadOpKind) -> *mut Simd128LoadPairDeinterleaveOpKind {
    __tuple_leaf::<1, Simd128LoadPairDeinterleaveOpKind>::get_mut(&raw mut (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_mut_new_array_op_kind_1(__t: *mut TupleNewArrayOpKind) -> *mut AllocationType {
    __tuple_leaf::<1, AllocationType>::get_mut(&raw mut (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_mut_numeric_kind_1(__t: *mut TupleNumericKind) -> *mut FloatRepresentation {
    __tuple_leaf::<1, FloatRepresentation>::get_mut(&raw mut (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_mut_object_is_op_kind_1(__t: *mut TupleObjectIsOpKind) -> *mut ObjectIsOpInputAssumptions {
    __tuple_leaf::<1, ObjectIsOpInputAssumptions>::get_mut(&raw mut (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_mut_overflow_checked_binop_op_kind_1(
    __t: *mut TupleOverflowCheckedBinopOpKind,
) -> *mut WordRepresentation {
    __tuple_leaf::<1, WordRepresentation>::get_mut(&raw mut (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_mut_overflow_checked_unary_op_kind_1(
    __t: *mut TupleOverflowCheckedUnaryOpKind,
) -> *mut WordRepresentation {
    __tuple_leaf::<1, WordRepresentation>::get_mut(&raw mut (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_mut_shift_op_kind_1(__t: *mut TupleShiftOpKind) -> *mut WordRepresentation {
    __tuple_leaf::<1, WordRepresentation>::get_mut(&raw mut (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_mut_simd128_extract_lane_op_kind_1(__t: *mut TupleSimd128ExtractLaneOpKind) -> *mut u8 {
    __tuple_leaf::<1, u8>::get_mut(&raw mut (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_mut_simd128_replace_lane_op_kind_1(__t: *mut TupleSimd128ReplaceLaneOpKind) -> *mut u8 {
    __tuple_leaf::<1, u8>::get_mut(&raw mut (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_mut_simd128_shuffle_op_kind_1(__t: *mut TupleSimd128ShuffleOpKind) -> *mut array<u8, 16> {
    __tuple_leaf::<1, array<u8, 16>>::get_mut(&raw mut (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_mut_string_to_case_intl_op_kind_1(__t: *mut TupleStringToCaseIntlOpKind) -> *mut LazyDeoptOnThrow {
    __tuple_leaf::<1, LazyDeoptOnThrow>::get_mut(&raw mut (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_mut_untagged_kind_1_2(
    __t: *mut TupleUntaggedKind_2,
) -> *mut TruncateJSPrimitiveToUntaggedOpInputAssumptions {
    __tuple_leaf::<1, TruncateJSPrimitiveToUntaggedOpInputAssumptions>::get_mut(
        &raw mut (*__t).__base.base___tuple_leaf_,
    )
}

#[inline]
pub unsafe fn get_mut_word_binop_op_kind_1(__t: *mut TupleWordBinopOpKind) -> *mut WordRepresentation {
    __tuple_leaf::<1, WordRepresentation>::get_mut(&raw mut (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_mut_word_unary_op_kind_1(__t: *mut TupleWordUnaryOpKind) -> *mut WordRepresentation {
    __tuple_leaf::<1, WordRepresentation>::get_mut(&raw mut (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_mut_value_node_1(__t: *mut TupleValueNode) -> *mut i32 {
    __tuple_leaf::<1, i32>::get_mut(&raw mut (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_mut_standard_character_set_1(__t: *mut TupleStandardCharacterSetLabel) -> *mut *mut Label {
    __tuple_leaf::<1, *mut Label>::get_mut(&raw mut (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_mut_i32_2_u32(__t: *mut TupleI32I32U32) -> *mut u32 {
    __tuple_leaf::<2, u32>::get_mut(&raw mut (*__t).__base.base___tuple_leaf__)
}

#[inline]
pub unsafe fn get_mut_i32_2_label(__t: *mut TupleI32I32Label_2) -> *mut u32 {
    __tuple_leaf::<2, u32>::get_mut(&raw mut (*__t).__base.base___tuple_leaf__)
}

#[inline]
pub unsafe fn get_mut_i32_3_u32(__t: *mut TupleI32I32U32) -> *mut u32 {
    __tuple_leaf::<3, u32>::get_mut(&raw mut (*__t).__base.base___tuple_leaf___)
}

#[inline]
pub unsafe fn get_mut_i32_3_label(__t: *mut TupleI32I32Label_2) -> *mut u32 {
    __tuple_leaf::<3, u32>::get_mut(&raw mut (*__t).__base.base___tuple_leaf___)
}

#[inline]
pub unsafe fn get_mut_i32_4_u32(__t: *mut TupleI32I32U32) -> *mut i32 {
    __tuple_leaf::<4, i32>::get_mut(&raw mut (*__t).__base.base___tuple_leaf____)
}

#[inline]
pub unsafe fn get_mut_i32_4_label(__t: *mut TupleI32I32Label_2) -> *mut i32 {
    __tuple_leaf::<4, i32>::get_mut(&raw mut (*__t).__base.base___tuple_leaf____)
}

#[inline]
pub unsafe fn get_mut_i32_5_u32(__t: *mut TupleI32I32U32) -> *mut u32 {
    __tuple_leaf::<5, u32>::get_mut(&raw mut (*__t).__base.base___tuple_leaf_____)
}

#[inline]
pub unsafe fn get_mut_i32_5_label(__t: *mut TupleI32I32Label_2) -> *mut *mut Label {
    __tuple_leaf::<5, *mut Label>::get_mut(&raw mut (*__t).__base.base___tuple_leaf_____)
}

#[inline]
pub unsafe fn get_mut_i32_6_u32(__t: *mut TupleI32I32U32) -> *mut u32 {
    __tuple_leaf::<6, u32>::get_mut(&raw mut (*__t).__base.base___tuple_leaf______)
}

#[inline]
pub unsafe fn get_mut_i32_6_label(__t: *mut TupleI32I32Label_2) -> *mut *mut Label {
    __tuple_leaf::<6, *mut Label>::get_mut(&raw mut (*__t).__base.base___tuple_leaf______)
}

#[inline]
pub unsafe fn get_mut_i32_7(__t: *mut TupleI32I32U32) -> *mut u32 {
    __tuple_leaf::<7, u32>::get_mut(&raw mut (*__t).__base.base___tuple_leaf_______)
}

#[inline]
pub unsafe fn get_mut_i32_8(__t: *mut TupleI32I32U32) -> *mut u32 {
    __tuple_leaf::<8, u32>::get_mut(&raw mut (*__t).__base.base___tuple_leaf________)
}

#[inline]
pub unsafe fn get_mut_i32_9(__t: *mut TupleI32I32U32) -> *mut *mut Label {
    __tuple_leaf::<9, *mut Label>::get_mut(&raw mut (*__t).__base.base___tuple_leaf_________)
}

#[inline]
pub unsafe fn get_copy_operation(__t: *const TupleOperation) -> *const Operation {
    __tuple_leaf::<0, Operation>::get(&raw const (*__t).__base.base)
}

#[inline]
pub unsafe fn get_copy_bool_trap_id_0(__t: *const TupleBoolTrapId) -> *const bool {
    __tuple_leaf::<0, bool>::get(&raw const (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_copy_bool_frame_state_data_0(__t: *const TupleBoolFrameStateData) -> *const bool {
    __tuple_leaf::<0, bool>::get(&raw const (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_copy_bool_bool(__t: *const TupleBool) -> *const bool {
    __tuple_leaf::<0, bool>::get(&raw const (*__t).__base.base)
}

#[inline]
pub unsafe fn get_copy_map_ref_ptr_0(
    __t: *const tuple_2_2<*const MapRef, *const OptionalObjectRef>,
) -> *const *const MapRef {
    __tuple_leaf::<0, *const MapRef>::get(&raw const (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_copy_ts_call_descriptor_0(__t: *const TupleTSCallDescriptor) -> *const *const TSCallDescriptor {
    __tuple_leaf::<0, *const TSCallDescriptor>::get(&raw const (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_copy_struct_type_0_i32(__t: *const TupleStructTypeCheckForNull) -> *const *const StructType {
    __tuple_leaf::<0, *const StructType>::get(&raw const (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_copy_struct_type_0_struct_type(__t: *const TupleStructType) -> *const *const StructType {
    __tuple_leaf::<0, *const StructType>::get(&raw const (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_copy_i32_0_deoptimize_reason(__t: *const TupleI32DeoptimizeReason) -> *const i32 {
    __tuple_leaf::<0, i32>::get(&raw const (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_copy_i32_0_maybe_assigned_flag(__t: *const TupleI32MaybeAssignedFlag) -> *const i32 {
    __tuple_leaf::<0, i32>::get(&raw const (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_copy_block_tree_const_iterator_0(
    __t: *const TupleBlockTreeConstIterator,
) -> *const __tree_const_iterator<*const Block, *mut __tree_node<*const Block, *const Block>> {
    TupleLeafBlock::get(&raw const (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_copy_i32_iota_view(
    __t: *const TupleI32IotaView<transform_view<CallWithSpreadArgsNoSpreadClosure>>,
) -> *const transform_view<CallWithSpreadArgsNoSpreadClosure> {
    __tuple_leaf::<0, transform_view<CallWithSpreadArgsNoSpreadClosure>>::get(&raw const (*__t).__base.base)
}

#[inline]
pub unsafe fn get_copy_u16_0(__t: *const TupleU16RegisterRepresentation) -> *const u16 {
    __tuple_leaf::<0, u16>::get(&raw const (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_copy_shared_flag_0(__t: *const TupleSharedFlag) -> *const SharedFlag {
    __tuple_leaf::<0, SharedFlag>::get(&raw const (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_copy_lazy_deopt_on_throw(__t: *const TupleLazyDeoptOnThrow) -> *const LazyDeoptOnThrow {
    __tuple_leaf::<0, LazyDeoptOnThrow>::get(&raw const (*__t).__base.base)
}

#[inline]
pub unsafe fn get_copy_abort_reason(__t: *const TupleAbortReason) -> *const AbortReason {
    __tuple_leaf::<0, AbortReason>::get(&raw const (*__t).__base.base)
}

#[inline]
pub unsafe fn get_copy_allocation_type_0(__t: *const TupleAllocationType) -> *const AllocationType {
    __tuple_leaf::<0, AllocationType>::get(&raw const (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_copy_convert_receiver_mode(__t: *const TupleConvertReceiverMode) -> *const ConvertReceiverMode {
    __tuple_leaf::<0, ConvertReceiverMode>::get(&raw const (*__t).__base.base)
}

#[inline]
pub unsafe fn get_copy_create_arguments_type_0(__t: *const TupleCreateArgumentsType) -> *const CreateArgumentsType {
    __tuple_leaf::<0, CreateArgumentsType>::get(&raw const (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_copy_deoptimize_reason(__t: *const TupleDeoptimizeReason) -> *const DeoptimizeReason {
    __tuple_leaf::<0, DeoptimizeReason>::get(&raw const (*__t).__base.base)
}

#[inline]
pub unsafe fn get_copy_elements_kind(__t: *const TupleElementsKind) -> *const ElementsKind {
    __tuple_leaf::<0, ElementsKind>::get(&raw const (*__t).__base.base)
}

#[inline]
pub unsafe fn get_copy_float64_0(__t: *const TupleFloat64) -> *const Float64 {
    __tuple_leaf::<0, Float64>::get(&raw const (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_copy_scope_info_0(__t: *const TupleScopeInfo) -> *const Handle<ScopeInfo> {
    __tuple_leaf::<0, Handle<ScopeInfo>>::get(&raw const (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_copy_shared_function_info_0(
    __t: *const TupleSharedFunctionInfoFeedbackCell,
) -> *const Handle<SharedFunctionInfo> {
    __tuple_leaf::<0, Handle<SharedFunctionInfo>>::get(&raw const (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_copy_object_conversion_0_lazy_deopt_on_throw(
    __t: *const TupleObjectConversionLazyDeoptOnThrow,
) -> *const ObjectConversion {
    __tuple_leaf::<0, ObjectConversion>::get(&raw const (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_copy_object_conversion_0_object_conversion(
    __t: *const TupleObjectConversion,
) -> *const ObjectConversion {
    __tuple_leaf::<0, ObjectConversion>::get(&raw const (*__t).__base.base)
}

#[inline]
pub unsafe fn get_copy_register_register_0(__t: *const TupleRegisterRegister) -> *const register_x64::Register {
    __tuple_leaf::<0, register_x64::Register>::get(&raw const (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_copy_register_register_tuple(__t: *const TupleRegister) -> *const register_x64::Register {
    __tuple_leaf::<0, register_x64::Register>::get(&raw const (*__t).__base.base)
}

#[inline]
pub unsafe fn get_copy_root_index(__t: *const TupleRootIndex) -> *const RootIndex {
    __tuple_leaf::<0, RootIndex>::get(&raw const (*__t).__base.base)
}

#[inline]
pub unsafe fn get_copy_external_pointer_tag_range(
    __t: *const TupleExternalPointerTagRange,
) -> *const CppHeapPointerTagRange {
    __tuple_leaf::<0, CppHeapPointerTagRange>::get(&raw const (*__t).__base.base)
}

#[inline]
pub unsafe fn get_copy_typed_array_access_mode(__t: *const TupleTypedArrayAccessMode) -> *const TypedArrayAccessMode {
    __tuple_leaf::<0, TypedArrayAccessMode>::get(&raw const (*__t).__base.base)
}

#[inline]
pub unsafe fn get_copy_xmm_register(__t: *const TupleXMMRegister) -> *const XMMRegister {
    __tuple_leaf::<0, XMMRegister>::get(&raw const (*__t).__base.base)
}

#[inline]
pub unsafe fn get_copy_map_ref_zone_compact_set(__t: *const TupleMapRef) -> *const ZoneCompactSet<MapRef> {
    __tuple_leaf::<0, ZoneCompactSet<MapRef>>::get(&raw const (*__t).__base.base)
}

#[inline]
pub unsafe fn get_copy_check_for_null_0(__t: *const TupleCheckForNull) -> *const CheckForNull {
    __tuple_leaf::<0, CheckForNull>::get(&raw const (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_copy_elements_transition(__t: *const TupleElementsTransition) -> *const ElementsTransition {
    __tuple_leaf::<0, ElementsTransition>::get(&raw const (*__t).__base.base)
}

#[inline]
pub unsafe fn get_copy_elements_transition_with_multiple_sources(
    __t: *const TupleElementsTransitionWithMultipleSources,
) -> *const ElementsTransitionWithMultipleSources {
    __tuple_leaf::<0, ElementsTransitionWithMultipleSources>::get(&raw const (*__t).__base.base)
}

#[inline]
pub unsafe fn get_copy_feedback_source(__t: *const TupleFeedbackSource) -> *const FeedbackSource {
    __tuple_leaf::<0, FeedbackSource>::get(&raw const (*__t).__base.base)
}

#[inline]
pub unsafe fn get_copy_grow_fast_elements_mode_0(__t: *const TupleGrowFastElementsMode) -> *const GrowFastElementsMode {
    __tuple_leaf::<0, GrowFastElementsMode>::get(&raw const (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_copy_heap_object_ref_0(__t: *const TupleHeapObjectRef) -> *const HeapObjectRef {
    __tuple_leaf::<0, HeapObjectRef>::get(&raw const (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_copy_internalized_string_ref_0(
    __t: *const TupleInternalizedStringRef,
) -> *const InternalizedStringRef {
    __tuple_leaf::<0, InternalizedStringRef>::get(&raw const (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_copy_js_typed_array_ref_0(__t: *const TupleJSTypedArrayRef) -> *const JSTypedArrayRef {
    __tuple_leaf::<0, JSTypedArrayRef>::get(&raw const (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_copy_name_ref_move(
    __t: *const tuple_4<*mut NameRef, *mut WeakHomomorphicFixedArrayRef, *mut i32, *mut CheckType>,
) -> *mut NameRef {
    __tuple_leaf::<0, *mut NameRef>::get_2(&raw const (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_copy_name_ref(__t: *const TupleNameRef) -> *const NameRef {
    __tuple_leaf::<0, NameRef>::get(&raw const (*__t).__base.base)
}

#[inline]
pub unsafe fn get_copy_native_context_ref_0(__t: *const TupleNativeContextRef) -> *const NativeContextRef {
    __tuple_leaf::<0, NativeContextRef>::get(&raw const (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_copy_stack_check_kind(__t: *const TupleStackCheckKind) -> *const StackCheckKind {
    __tuple_leaf::<0, StackCheckKind>::get(&raw const (*__t).__base.base)
}

#[inline]
pub unsafe fn get_copy_wasm_type_check_config(__t: *const TupleWasmTypeCheckConfig) -> *const WasmTypeCheckConfig {
    __tuple_leaf::<0, WasmTypeCheckConfig>::get(&raw const (*__t).__base.base)
}

#[inline]
pub unsafe fn get_copy_arguments_length_op_kind_0(
    __t: *const TupleArgumentsLengthOpKind,
) -> *const ArgumentsLengthOpKind {
    __tuple_leaf::<0, ArgumentsLengthOpKind>::get(&raw const (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_copy_atomic_word32_pair_op_kind_0(
    __t: *const TupleAtomicWord32PairOpKind,
) -> *const AtomicWord32PairOpKind {
    __tuple_leaf::<0, AtomicWord32PairOpKind>::get(&raw const (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_copy_bigint_binop_op_kind(__t: *const TupleBigIntBinopOpKind) -> *const BigIntBinopOpKind {
    __tuple_leaf::<0, BigIntBinopOpKind>::get(&raw const (*__t).__base.base)
}

#[inline]
pub unsafe fn get_copy_bigint_comparison_op_kind(
    __t: *const TupleBigIntComparisonOpKind,
) -> *const BigIntComparisonOpKind {
    __tuple_leaf::<0, BigIntComparisonOpKind>::get(&raw const (*__t).__base.base)
}

#[inline]
pub unsafe fn get_copy_bigint_unary_op_kind(__t: *const TupleBigIntUnaryOpKind) -> *const BigIntUnaryOpKind {
    __tuple_leaf::<0, BigIntUnaryOpKind>::get(&raw const (*__t).__base.base)
}

#[inline]
pub unsafe fn get_copy_block_0(__t: *const TupleBlock) -> *const *mut Block {
    __tuple_leaf::<0, *mut Block>::get(&raw const (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_copy_comparison_op_kind_0(__t: *const TupleComparisonOpKind) -> *const ComparisonOpKind {
    __tuple_leaf::<0, ComparisonOpKind>::get(&raw const (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_copy_word32_const_or_v_0(__t: *const TupleWord32ConstOrV) -> *const ConstOrV<Word32, u32> {
    __tuple_leaf::<0, ConstOrV<Word32, u32>>::get(&raw const (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_copy_untagged_kind_0(
    __t: *const TupleUntaggedKind,
) -> *const ConvertJSPrimitiveToUntaggedOpUntaggedKind {
    __tuple_leaf::<0, ConvertJSPrimitiveToUntaggedOpUntaggedKind>::get(&raw const (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_copy_js_primitive_kind_0(
    __t: *const TupleJSPrimitiveKind,
) -> *const ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind {
    __tuple_leaf::<0, ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind>::get(
        &raw const (*__t).__base.base___tuple_leaf,
    )
}

#[inline]
pub unsafe fn get_copy_convert_op_kind_0(__t: *const TupleConvertOpKind) -> *const ConvertOpKind {
    __tuple_leaf::<0, ConvertOpKind>::get(&raw const (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_copy_double_array_min_max_op_kind(
    __t: *const TupleDoubleArrayMinMaxOpKind,
) -> *const DoubleArrayMinMaxOpKind {
    __tuple_leaf::<0, DoubleArrayMinMaxOpKind>::get(&raw const (*__t).__base.base)
}

#[inline]
pub unsafe fn get_copy_find_ordered_hash_entry_op_kind(
    __t: *const TupleFindOrderedHashEntryOpKind,
) -> *const FindOrderedHashEntryOpKind {
    __tuple_leaf::<0, FindOrderedHashEntryOpKind>::get(&raw const (*__t).__base.base)
}

#[inline]
pub unsafe fn get_copy_float_binop_op_kind_0(__t: *const TupleFloatBinopOpKind) -> *const FloatBinopOpKind {
    __tuple_leaf::<0, FloatBinopOpKind>::get(&raw const (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_copy_float_unary_op_kind_0(__t: *const TupleFloatUnaryOpKind) -> *const FloatUnaryOpKind {
    __tuple_leaf::<0, FloatUnaryOpKind>::get(&raw const (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_copy_frame_constant_op_kind(__t: *const TupleFrameConstantOpKind) -> *const FrameConstantOpKind {
    __tuple_leaf::<0, FrameConstantOpKind>::get(&raw const (*__t).__base.base)
}

#[inline]
pub unsafe fn get_copy_generic_binop_op_kind_0(__t: *const TupleGenericBinopOpKind) -> *const GenericBinopOpKind {
    __tuple_leaf::<0, GenericBinopOpKind>::get(&raw const (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_copy_generic_unop_op_kind_0(__t: *const TupleGenericUnopOpKind) -> *const GenericUnopOpKind {
    __tuple_leaf::<0, GenericUnopOpKind>::get(&raw const (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_copy_js_stack_check_op_kind(__t: *const TupleJSStackCheckOpKind) -> *const JSStackCheckOpKind {
    __tuple_leaf::<0, JSStackCheckOpKind>::get(&raw const (*__t).__base.base)
}

#[inline]
pub unsafe fn get_copy_load_op_kind_0_memory_representation(
    __t: *const TupleLoadOpKindWriteBarrierKind,
) -> *const LoadOpKind {
    __tuple_leaf::<0, LoadOpKind>::get(&raw const (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_copy_load_op_kind_0_simd128_load_pair_deinterleave_op_kind(
    __t: *const TupleLoadOpKind,
) -> *const LoadOpKind {
    __tuple_leaf::<0, LoadOpKind>::get(&raw const (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_copy_new_array_op_kind_0(__t: *const TupleNewArrayOpKind) -> *const NewArrayOpKind {
    __tuple_leaf::<0, NewArrayOpKind>::get(&raw const (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_copy_numeric_kind_0(__t: *const TupleNumericKind) -> *const NumericKind {
    __tuple_leaf::<0, NumericKind>::get(&raw const (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_copy_object_is_op_kind_0(__t: *const TupleObjectIsOpKind) -> *const ObjectIsOpKind {
    __tuple_leaf::<0, ObjectIsOpKind>::get(&raw const (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_copy_op_effects_0(__t: *const TupleOpEffects) -> *const OpEffects {
    __tuple_leaf::<0, OpEffects>::get(&raw const (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_copy_overflow_checked_binop_op_kind_0(
    __t: *const TupleOverflowCheckedBinopOpKind,
) -> *const OverflowCheckedBinopOpKind {
    __tuple_leaf::<0, OverflowCheckedBinopOpKind>::get(&raw const (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_copy_overflow_checked_unary_op_kind_0(
    __t: *const TupleOverflowCheckedUnaryOpKind,
) -> *const OverflowCheckedUnaryOpKind {
    __tuple_leaf::<0, OverflowCheckedUnaryOpKind>::get(&raw const (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_copy_register_representation(
    __t: *const TupleRegisterRepresentation,
) -> *const RegisterRepresentation {
    __tuple_leaf::<0, RegisterRepresentation>::get(&raw const (*__t).__base.base)
}

#[inline]
pub unsafe fn get_copy_same_value_op_mode(__t: *const TupleSameValueOpMode) -> *const SameValueOpMode {
    __tuple_leaf::<0, SameValueOpMode>::get(&raw const (*__t).__base.base)
}

#[inline]
pub unsafe fn get_copy_shift_op_kind_0(__t: *const TupleShiftOpKind) -> *const ShiftOpKind {
    __tuple_leaf::<0, ShiftOpKind>::get(&raw const (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_copy_simd128_binop_op_kind(__t: *const TupleSimd128BinopOpKind) -> *const Simd128BinopOpKind {
    __tuple_leaf::<0, Simd128BinopOpKind>::get(&raw const (*__t).__base.base)
}

#[inline]
pub unsafe fn get_copy_simd128_extract_lane_op_kind_0(
    __t: *const TupleSimd128ExtractLaneOpKind,
) -> *const Simd128ExtractLaneOpKind {
    __tuple_leaf::<0, Simd128ExtractLaneOpKind>::get(&raw const (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_copy_simd128_reduce_op_kind(__t: *const TupleSimd128ReduceOpKind) -> *const Simd128ReduceOpKind {
    __tuple_leaf::<0, Simd128ReduceOpKind>::get(&raw const (*__t).__base.base)
}

#[inline]
pub unsafe fn get_copy_simd128_replace_lane_op_kind_0(
    __t: *const TupleSimd128ReplaceLaneOpKind,
) -> *const Simd128ReplaceLaneOpKind {
    __tuple_leaf::<0, Simd128ReplaceLaneOpKind>::get(&raw const (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_copy_simd128_shift_op_kind(__t: *const TupleSimd128ShiftOpKind) -> *const Simd128ShiftOpKind {
    __tuple_leaf::<0, Simd128ShiftOpKind>::get(&raw const (*__t).__base.base)
}

#[inline]
pub unsafe fn get_copy_simd128_shuffle_op_kind_0(__t: *const TupleSimd128ShuffleOpKind) -> *const Simd128ShuffleOpKind {
    __tuple_leaf::<0, Simd128ShuffleOpKind>::get(&raw const (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_copy_simd128_splat_op_kind(__t: *const TupleSimd128SplatOpKind) -> *const Simd128SplatOpKind {
    __tuple_leaf::<0, Simd128SplatOpKind>::get(&raw const (*__t).__base.base)
}

#[inline]
pub unsafe fn get_copy_simd128_ternary_op_kind(__t: *const TupleSimd128TernaryOpKind) -> *const Simd128TernaryOpKind {
    __tuple_leaf::<0, Simd128TernaryOpKind>::get(&raw const (*__t).__base.base)
}

#[inline]
pub unsafe fn get_copy_simd128_test_op_kind(__t: *const TupleSimd128TestOpKind) -> *const Simd128TestOpKind {
    __tuple_leaf::<0, Simd128TestOpKind>::get(&raw const (*__t).__base.base)
}

#[inline]
pub unsafe fn get_copy_simd128_unary_op_kind(__t: *const TupleSimd128UnaryOpKind) -> *const Simd128UnaryOpKind {
    __tuple_leaf::<0, Simd128UnaryOpKind>::get(&raw const (*__t).__base.base)
}

#[inline]
pub unsafe fn get_copy_simd256_binop_op_kind(__t: *const TupleSimd256BinopOpKind) -> *const Simd256BinopOpKind {
    __tuple_leaf::<0, Simd256BinopOpKind>::get(&raw const (*__t).__base.base)
}

#[inline]
pub unsafe fn get_copy_simd256_shift_op_kind(__t: *const TupleSimd256ShiftOpKind) -> *const Simd256ShiftOpKind {
    __tuple_leaf::<0, Simd256ShiftOpKind>::get(&raw const (*__t).__base.base)
}

#[inline]
pub unsafe fn get_copy_simd256_splat_op_kind(__t: *const TupleSimd256SplatOpKind) -> *const Simd256SplatOpKind {
    __tuple_leaf::<0, Simd256SplatOpKind>::get(&raw const (*__t).__base.base)
}

#[inline]
pub unsafe fn get_copy_simd256_ternary_op_kind(__t: *const TupleSimd256TernaryOpKind) -> *const Simd256TernaryOpKind {
    __tuple_leaf::<0, Simd256TernaryOpKind>::get(&raw const (*__t).__base.base)
}

#[inline]
pub unsafe fn get_copy_simd256_unary_op_kind(__t: *const TupleSimd256UnaryOpKind) -> *const Simd256UnaryOpKind {
    __tuple_leaf::<0, Simd256UnaryOpKind>::get(&raw const (*__t).__base.base)
}

#[inline]
pub unsafe fn get_copy_simd256_unpack_op_kind(__t: *const TupleSimd256UnpackOpKind) -> *const Simd256UnpackOpKind {
    __tuple_leaf::<0, Simd256UnpackOpKind>::get(&raw const (*__t).__base.base)
}

#[inline]
pub unsafe fn get_copy_string_at_op_kind(__t: *const TupleStringAtOpKind) -> *const StringAtOpKind {
    __tuple_leaf::<0, StringAtOpKind>::get(&raw const (*__t).__base.base)
}

#[inline]
pub unsafe fn get_copy_string_comparison_op_kind(
    __t: *const TupleStringComparisonOpKind,
) -> *const StringComparisonOpKind {
    __tuple_leaf::<0, StringComparisonOpKind>::get(&raw const (*__t).__base.base)
}

#[inline]
pub unsafe fn get_copy_string_to_case_intl_op_kind_0(
    __t: *const TupleStringToCaseIntlOpKind,
) -> *const StringToCaseIntlOpKind {
    __tuple_leaf::<0, StringToCaseIntlOpKind>::get(&raw const (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_copy_untagged_kind_0_2(
    __t: *const TupleUntaggedKind_2,
) -> *const TruncateJSPrimitiveToUntaggedOpUntaggedKind {
    __tuple_leaf::<0, TruncateJSPrimitiveToUntaggedOpUntaggedKind>::get(&raw const (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_copy_word32_v_0(__t: *const TupleVV<V<Word32>>) -> *const V<Word32> {
    __tuple_leaf::<0, V<Word32>>::get(&raw const (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_copy_word32_pair_binop_op_kind(
    __t: *const TupleWord32PairBinopOpKind,
) -> *const Word32PairBinopOpKind {
    __tuple_leaf::<0, Word32PairBinopOpKind>::get(&raw const (*__t).__base.base)
}

#[inline]
pub unsafe fn get_copy_word64_add_sub128_binop_op_kind(
    __t: *const TupleWord64AddSub128BinopOpKind,
) -> *const Word64AddSub128BinopOpKind {
    __tuple_leaf::<0, Word64AddSub128BinopOpKind>::get(&raw const (*__t).__base.base)
}

#[inline]
pub unsafe fn get_copy_word64_mul_wide_op_kind(__t: *const TupleWord64MulWideOpKind) -> *const Word64MulWideOpKind {
    __tuple_leaf::<0, Word64MulWideOpKind>::get(&raw const (*__t).__base.base)
}

#[inline]
pub unsafe fn get_copy_word_binop_op_kind_0(__t: *const TupleWordBinopOpKind) -> *const WordBinopOpKind {
    __tuple_leaf::<0, WordBinopOpKind>::get(&raw const (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_copy_word_unary_op_kind_0(__t: *const TupleWordUnaryOpKind) -> *const WordUnaryOpKind {
    __tuple_leaf::<0, WordUnaryOpKind>::get(&raw const (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_copy_register_node_type_0(__t: *const TupleRegisterNodeType) -> *const Register {
    __tuple_leaf::<0, Register>::get(&raw const (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_copy_literal_flag(__t: *const TupleLiteralFlag) -> *const LiteralFlag {
    __tuple_leaf::<0, LiteralFlag>::get(&raw const (*__t).__base.base)
}

#[inline]
pub unsafe fn get_copy_assert_condition_0_abort_reason(
    __t: *const TupleAssertConditionAbortReason,
) -> *const AssertCondition {
    __tuple_leaf::<0, AssertCondition>::get(&raw const (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_copy_assert_condition_0_deoptimize_reason(
    __t: *const TupleAssertConditionDeoptimizeReason,
) -> *const AssertCondition {
    __tuple_leaf::<0, AssertCondition>::get(&raw const (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_copy_builtin_string_prototype_char_code_or_code_point_at_mode(
    __t: *const TupleBuiltinStringPrototypeCharCodeOrCodePointAtMode,
) -> *const BuiltinStringPrototypeCharCodeOrCodePointAtMode {
    __tuple_leaf::<0, BuiltinStringPrototypeCharCodeOrCodePointAtMode>::get(&raw const (*__t).__base.base)
}

#[inline]
pub unsafe fn get_copy_check_type(__t: *const TupleCheckType) -> *const CheckType {
    __tuple_leaf::<0, CheckType>::get(&raw const (*__t).__base.base)
}

#[inline]
pub unsafe fn get_copy_ieee754_function(
    __t: *const TupleIeee754Function_2,
) -> *const Float64Ieee754BinaryIeee754Function {
    __tuple_leaf::<0, Float64Ieee754BinaryIeee754Function>::get(&raw const (*__t).__base.base)
}

#[inline]
pub unsafe fn get_copy_ieee754_function_2(
    __t: *const TupleIeee754Function,
) -> *const Float64Ieee754UnaryIeee754Function {
    __tuple_leaf::<0, Float64Ieee754UnaryIeee754Function>::get(&raw const (*__t).__base.base)
}

#[inline]
pub unsafe fn get_copy_float64_round_kind(__t: *const TupleFloat64RoundKind) -> *const Float64RoundKind {
    __tuple_leaf::<0, Float64RoundKind>::get(&raw const (*__t).__base.base)
}

#[inline]
pub unsafe fn get_copy_input_u32_0(__t: *const TupleInputU32) -> *const Input {
    __tuple_leaf::<0, Input>::get(&raw const (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_copy_input_smi_0(__t: *const TupleInputSmi) -> *const Input {
    __tuple_leaf::<0, Input>::get(&raw const (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_copy_input_input_i32(__t: *const TupleInputTaggedIndexTaggedI32) -> *const Input {
    __tuple_leaf::<0, Input>::get(&raw const (*__t).__base as *const __tuple_leaf<0, Input>)
}

#[inline]
pub unsafe fn get_copy_input_input_input_tuple(__t: *const TupleInputInput) -> *const Input {
    __tuple_leaf::<0, Input>::get(&raw const (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_copy_input_input_tuple(__t: *const TupleInput) -> *const Input {
    __tuple_leaf::<0, Input>::get(&raw const (*__t).__base.base)
}

#[inline]
pub unsafe fn get_copy_load_type(__t: *const TupleLoadType) -> *const LoadType {
    __tuple_leaf::<0, LoadType>::get(&raw const (*__t).__base.base)
}

#[inline]
pub unsafe fn get_copy_number_conversion_mode(__t: *const TupleNumberConversionMode) -> *const NumberConversionMode {
    __tuple_leaf::<0, NumberConversionMode>::get(&raw const (*__t).__base.base)
}

#[inline]
pub unsafe fn get_copy_string_equal_input_mode(__t: *const TupleStringEqualInputMode) -> *const StringEqualInputMode {
    __tuple_leaf::<0, StringEqualInputMode>::get(&raw const (*__t).__base.base)
}

#[inline]
pub unsafe fn get_copy_value_node_0(__t: *const TupleValueNode) -> *const *mut ValueNode {
    __tuple_leaf::<0, *mut ValueNode>::get(&raw const (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_copy_module_type_index(__t: *const TupleModuleTypeIndex) -> *const ModuleTypeIndex {
    __tuple_leaf::<0, ModuleTypeIndex>::get(&raw const (*__t).__base.base)
}

#[inline]
pub unsafe fn get_copy_value_type_0_trap_id(__t: *const TupleValueTypeTrapId) -> *const ValueType {
    __tuple_leaf::<0, ValueType>::get(&raw const (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_copy_value_type_0_value_type(__t: *const TupleValueType) -> *const ValueType {
    __tuple_leaf::<0, ValueType>::get(&raw const (*__t).__base.base)
}

#[inline]
pub unsafe fn get_copy_bool_trap_id_1(__t: *const TupleBoolTrapId) -> *const TrapId {
    __tuple_leaf::<1, i32>::get(&raw const (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_copy_bool_frame_state_data_1(__t: *const TupleBoolFrameStateData) -> *const FrameStateData {
    __tuple_leaf::<1, FrameStateData>::get(&raw const (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_copy_map_ref_ptr_1(
    __t: *const tuple_2_2<*const MapRef, *const OptionalObjectRef>,
) -> *const *const OptionalObjectRef {
    __tuple_leaf::<1, *const OptionalObjectRef>::get(&raw const (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_copy_ts_call_descriptor_1(__t: *const TupleTSCallDescriptor) -> *const OpEffects {
    __tuple_leaf::<1, OpEffects>::get(&raw const (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_copy_struct_type_1_i32(__t: *const TupleStructTypeCheckForNull) -> *const ModuleTypeIndex {
    __tuple_leaf::<1, ModuleTypeIndex>::get(&raw const (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_copy_struct_type_1_struct_type(__t: *const TupleStructType) -> *const ModuleTypeIndex {
    __tuple_leaf::<1, ModuleTypeIndex>::get(&raw const (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_copy_i32_1_deoptimize_reason(__t: *const TupleI32DeoptimizeReason) -> *const DeoptimizeReason {
    __tuple_leaf::<1, DeoptimizeReason>::get(&raw const (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_copy_i32_1_maybe_assigned_flag(__t: *const TupleI32MaybeAssignedFlag) -> *const MaybeAssignedFlag {
    __tuple_leaf::<1, MaybeAssignedFlag>::get(&raw const (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_copy_block_tree_const_iterator_1(__t: *const TupleBlockTreeConstIterator) -> *const *mut *mut Block {
    __tuple_leaf::<1, *mut *mut Block>::get(&raw const (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_copy_u16_1(__t: *const TupleU16RegisterRepresentation) -> *const RegisterRepresentation {
    __tuple_leaf::<1, RegisterRepresentation>::get(&raw const (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_copy_shared_flag_1(__t: *const TupleSharedFlag) -> *const bool {
    __tuple_leaf::<1, bool>::get(&raw const (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_copy_allocation_type_1(__t: *const TupleAllocationType) -> *const AllocationAlignment {
    __tuple_leaf::<1, AllocationAlignment>::get(&raw const (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_copy_create_arguments_type_1(__t: *const TupleCreateArgumentsType) -> *const i32 {
    __tuple_leaf::<1, i32>::get(&raw const (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_copy_float64_1(__t: *const TupleFloat64) -> *const DeoptimizeReason {
    __tuple_leaf::<1, DeoptimizeReason>::get(&raw const (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_copy_scope_info_1(__t: *const TupleScopeInfo) -> *const u32 {
    __tuple_leaf::<1, u32>::get(&raw const (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_copy_shared_function_info_1(
    __t: *const TupleSharedFunctionInfoFeedbackCell,
) -> *const Handle<FeedbackCell> {
    __tuple_leaf::<1, Handle<FeedbackCell>>::get(&raw const (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_copy_object_conversion_1(
    __t: *const TupleObjectConversionLazyDeoptOnThrow,
) -> *const LazyDeoptOnThrow {
    __tuple_leaf::<1, LazyDeoptOnThrow>::get(&raw const (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_copy_register_register_1(__t: *const TupleRegisterRegister) -> *const register_x64::Register {
    __tuple_leaf::<1, register_x64::Register>::get(&raw const (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_copy_check_for_null_1(__t: *const TupleCheckForNull) -> *const SharedFlag {
    __tuple_leaf::<1, SharedFlag>::get(&raw const (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_copy_grow_fast_elements_mode_1(__t: *const TupleGrowFastElementsMode) -> *const FeedbackSource {
    __tuple_leaf::<1, FeedbackSource>::get(&raw const (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_copy_heap_object_ref_1(__t: *const TupleHeapObjectRef) -> *const DeoptimizeReason {
    __tuple_leaf::<1, DeoptimizeReason>::get(&raw const (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_copy_internalized_string_ref_1(__t: *const TupleInternalizedStringRef) -> *const DeoptimizeReason {
    __tuple_leaf::<1, DeoptimizeReason>::get(&raw const (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_copy_js_typed_array_ref_1(__t: *const TupleJSTypedArrayRef) -> *const ElementsKind {
    __tuple_leaf::<1, ElementsKind>::get(&raw const (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_copy_native_context_ref_1(__t: *const TupleNativeContextRef) -> *const ConvertReceiverMode {
    __tuple_leaf::<1, ConvertReceiverMode>::get(&raw const (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_copy_arguments_length_op_kind_1(__t: *const TupleArgumentsLengthOpKind) -> *const i32 {
    __tuple_leaf::<1, i32>::get(&raw const (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_copy_atomic_word32_pair_op_kind_1(__t: *const TupleAtomicWord32PairOpKind) -> *const i32 {
    __tuple_leaf::<1, i32>::get(&raw const (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_copy_block_1(__t: *const TupleBlock) -> *const bool {
    __tuple_leaf::<1, bool>::get(&raw const (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_copy_comparison_op_kind_1(__t: *const TupleComparisonOpKind) -> *const RegisterRepresentation {
    __tuple_leaf::<1, RegisterRepresentation>::get(&raw const (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_copy_word32_const_or_v_1(__t: *const TupleWord32ConstOrV) -> *const ConstOrV<Word32, u32> {
    __tuple_leaf::<1, ConstOrV<Word32, u32>>::get(&raw const (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_copy_untagged_kind_1(
    __t: *const TupleUntaggedKind,
) -> *const ConvertJSPrimitiveToUntaggedOpInputAssumptions {
    __tuple_leaf::<1, ConvertJSPrimitiveToUntaggedOpInputAssumptions>::get(&raw const (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_copy_js_primitive_kind_1(__t: *const TupleJSPrimitiveKind) -> *const FeedbackSource {
    __tuple_leaf::<1, FeedbackSource>::get(&raw const (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_copy_convert_op_kind_1(__t: *const TupleConvertOpKind) -> *const ConvertOpKind {
    __tuple_leaf::<1, ConvertOpKind>::get(&raw const (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_copy_float_binop_op_kind_1(__t: *const TupleFloatBinopOpKind) -> *const FloatRepresentation {
    __tuple_leaf::<1, FloatRepresentation>::get(&raw const (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_copy_float_unary_op_kind_1(__t: *const TupleFloatUnaryOpKind) -> *const FloatRepresentation {
    __tuple_leaf::<1, FloatRepresentation>::get(&raw const (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_copy_generic_binop_op_kind_1(__t: *const TupleGenericBinopOpKind) -> *const LazyDeoptOnThrow {
    __tuple_leaf::<1, LazyDeoptOnThrow>::get(&raw const (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_copy_generic_unop_op_kind_1(__t: *const TupleGenericUnopOpKind) -> *const LazyDeoptOnThrow {
    __tuple_leaf::<1, LazyDeoptOnThrow>::get(&raw const (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_copy_load_op_kind_1_memory_representation(
    __t: *const TupleLoadOpKindWriteBarrierKind,
) -> *const MemoryRepresentation {
    __tuple_leaf::<1, MemoryRepresentation>::get(&raw const (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_copy_load_op_kind_1_simd128_load_pair_deinterleave_op_kind(
    __t: *const TupleLoadOpKind,
) -> *const Simd128LoadPairDeinterleaveOpKind {
    __tuple_leaf::<1, Simd128LoadPairDeinterleaveOpKind>::get(&raw const (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_copy_new_array_op_kind_1(__t: *const TupleNewArrayOpKind) -> *const AllocationType {
    __tuple_leaf::<1, AllocationType>::get(&raw const (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_copy_numeric_kind_1(__t: *const TupleNumericKind) -> *const FloatRepresentation {
    __tuple_leaf::<1, FloatRepresentation>::get(&raw const (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_copy_object_is_op_kind_1(__t: *const TupleObjectIsOpKind) -> *const ObjectIsOpInputAssumptions {
    __tuple_leaf::<1, ObjectIsOpInputAssumptions>::get(&raw const (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_copy_op_effects_1(__t: *const TupleOpEffects) -> *const bool {
    __tuple_leaf::<1, bool>::get(&raw const (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_copy_overflow_checked_binop_op_kind_1(
    __t: *const TupleOverflowCheckedBinopOpKind,
) -> *const WordRepresentation {
    __tuple_leaf::<1, WordRepresentation>::get(&raw const (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_copy_overflow_checked_unary_op_kind_1(
    __t: *const TupleOverflowCheckedUnaryOpKind,
) -> *const WordRepresentation {
    __tuple_leaf::<1, WordRepresentation>::get(&raw const (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_copy_shift_op_kind_1(__t: *const TupleShiftOpKind) -> *const WordRepresentation {
    __tuple_leaf::<1, WordRepresentation>::get(&raw const (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_copy_simd128_extract_lane_op_kind_1(__t: *const TupleSimd128ExtractLaneOpKind) -> *const u8 {
    __tuple_leaf::<1, u8>::get(&raw const (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_copy_simd128_replace_lane_op_kind_1(__t: *const TupleSimd128ReplaceLaneOpKind) -> *const u8 {
    __tuple_leaf::<1, u8>::get(&raw const (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_copy_simd128_shuffle_op_kind_1(__t: *const TupleSimd128ShuffleOpKind) -> *const array<u8, 16> {
    __tuple_leaf::<1, array<u8, 16>>::get(&raw const (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_copy_string_to_case_intl_op_kind_1(
    __t: *const TupleStringToCaseIntlOpKind,
) -> *const LazyDeoptOnThrow {
    __tuple_leaf::<1, LazyDeoptOnThrow>::get(&raw const (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_copy_untagged_kind_1_2(
    __t: *const TupleUntaggedKind_2,
) -> *const TruncateJSPrimitiveToUntaggedOpInputAssumptions {
    __tuple_leaf::<1, TruncateJSPrimitiveToUntaggedOpInputAssumptions>::get(&raw const (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_copy_word32_v_1(__t: *const TupleVV<V<Word32>>) -> *const V<Word32> {
    __tuple_leaf::<1, V<Word32>>::get(&raw const (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_copy_word_binop_op_kind_1(__t: *const TupleWordBinopOpKind) -> *const WordRepresentation {
    __tuple_leaf::<1, WordRepresentation>::get(&raw const (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_copy_word_unary_op_kind_1(__t: *const TupleWordUnaryOpKind) -> *const WordRepresentation {
    __tuple_leaf::<1, WordRepresentation>::get(&raw const (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_copy_register_node_type_1(__t: *const TupleRegisterNodeType) -> *const NodeType {
    __tuple_leaf::<1, u32>::get(&raw const (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_copy_assert_condition_1_abort_reason(
    __t: *const TupleAssertConditionAbortReason,
) -> *const AbortReason {
    __tuple_leaf::<1, AbortReason>::get(&raw const (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_copy_assert_condition_1_deoptimize_reason(
    __t: *const TupleAssertConditionDeoptimizeReason,
) -> *const DeoptimizeReason {
    __tuple_leaf::<1, DeoptimizeReason>::get(&raw const (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_copy_input_move_1(__t: *const TupleInputMoveInputInput) -> *mut Input {
    __tuple_leaf::<1, *mut Input>::get_2(&raw const (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_copy_input_u32_1(__t: *const TupleInputU32) -> *const u32 {
    __tuple_leaf::<1, u32>::get(&raw const (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_copy_input_smi_1(__t: *const TupleInputSmi) -> *const TaggedSmi {
    __tuple_leaf::<1, TaggedSmi>::get(&raw const (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_copy_input_input_i32_2(__t: *const TupleInputTaggedIndexTaggedI32) -> *const Input {
    __tuple_leaf::<1, Input>::get((&raw const (*__t).__base as *const u8).add(size_of::<__tuple_leaf<0, Input>>())
        as *const __tuple_leaf<1, Input>)
}

#[inline]
pub unsafe fn get_copy_input_input_input(__t: *const TupleInputTaggedIndexTaggedTaggedIndex) -> *const Input {
    __tuple_leaf::<1, Input>::get((&raw const (*__t).__base as *const u8).add(size_of::<__tuple_leaf<0, Input>>())
        as *const __tuple_leaf<1, Input>)
}

#[inline]
pub unsafe fn get_copy_input_input_input_tuple_2(__t: *const TupleInputInput) -> *const Input {
    __tuple_leaf::<1, Input>::get(&raw const (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_copy_value_node_1(__t: *const TupleValueNode) -> *const i32 {
    __tuple_leaf::<1, i32>::get(&raw const (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_copy_value_type_1(__t: *const TupleValueTypeTrapId) -> *const TrapId {
    __tuple_leaf::<1, i32>::get(&raw const (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_copy_struct_type_2(__t: *const TupleStructTypeCheckForNull) -> *const i32 {
    __tuple_leaf::<2, i32>::get(&raw const (*__t).__base.base___tuple_leaf__)
}

#[inline]
pub unsafe fn get_copy_load_op_kind_2(__t: *const TupleLoadOpKindWriteBarrierKind) -> *const WriteBarrierKind {
    __tuple_leaf::<2, WriteBarrierKind>::get(&raw const (*__t).__base.base___tuple_leaf__)
}

#[inline]
pub unsafe fn get_copy_input_move_2(__t: *const TupleInputMoveInputInput) -> *mut Input {
    __tuple_leaf::<2, *mut Input>::get_2(&raw const (*__t).__base.base___tuple_leaf__)
}

#[inline]
pub unsafe fn get_copy_struct_type_3(__t: *const TupleStructTypeCheckForNull) -> *const CheckForNull {
    __tuple_leaf::<3, CheckForNull>::get(&raw const (*__t).__base.base___tuple_leaf___)
}

#[inline]
pub unsafe fn get_copy_load_op_kind_3(__t: *const TupleLoadOpKindWriteBarrierKind) -> *const optional<u8> {
    __tuple_leaf::<3, optional<u8>>::get(&raw const (*__t).__base.base___tuple_leaf___)
}

#[inline]
pub unsafe fn get_copy_input_move_3(__t: *const TupleInputMoveInputInput) -> *mut i32 {
    __tuple_leaf::<3, *mut i32>::get_2(&raw const (*__t).__base.base___tuple_leaf___)
}

#[inline]
pub unsafe fn get_copy_struct_type_4(__t: *const TupleStructTypeCheckForNull) -> *const optional<u8> {
    __tuple_leaf::<4, optional<u8>>::get(&raw const (*__t).__base.base___tuple_leaf____)
}

#[inline]
pub unsafe fn get_copy_load_op_kind_4(__t: *const TupleLoadOpKindWriteBarrierKind) -> *const i32 {
    __tuple_leaf::<4, i32>::get(&raw const (*__t).__base.base___tuple_leaf____)
}

#[inline]
pub unsafe fn get_copy_input_move_4(__t: *const TupleInputMoveInputInput) -> *mut Input {
    __tuple_leaf::<4, *mut Input>::get_2(&raw const (*__t).__base.base___tuple_leaf____)
}

#[inline]
pub unsafe fn get_copy_struct_type_5(__t: *const TupleStructTypeCheckForNull) -> *const WriteBarrierKind {
    __tuple_leaf::<5, WriteBarrierKind>::get(&raw const (*__t).__base.base___tuple_leaf_____)
}

#[inline]
pub unsafe fn get_copy_load_op_kind_5(__t: *const TupleLoadOpKindWriteBarrierKind) -> *const u8 {
    __tuple_leaf::<5, u8>::get(&raw const (*__t).__base.base___tuple_leaf_____)
}

#[inline]
pub unsafe fn get_copy_input_move_5(__t: *const TupleInputMoveInputInput) -> *mut TaggedTaggedIndex {
    __tuple_leaf::<5, *mut TaggedTaggedIndex>::get_2(&raw const (*__t).__base.base___tuple_leaf_____)
}

#[inline]
pub unsafe fn get_copy_struct_type_6(__t: *const TupleStructTypeCheckForNull) -> *const StructSetOpKind {
    __tuple_leaf::<6, StructSetOpKind>::get(&raw const (*__t).__base.base___tuple_leaf______)
}

#[inline]
pub unsafe fn get_copy_load_op_kind_6(__t: *const TupleLoadOpKindWriteBarrierKind) -> *const bool {
    __tuple_leaf::<6, bool>::get(&raw const (*__t).__base.base___tuple_leaf______)
}

#[inline]
pub unsafe fn get_copy_input_move_6(__t: *const TupleInputMoveInputInput) -> *mut Handle<FeedbackVector> {
    __tuple_leaf::<6, *mut Handle<FeedbackVector>>::get_2(&raw const (*__t).__base.base___tuple_leaf______)
}

#[inline]
pub unsafe fn get_copy_load_op_kind_7(__t: *const TupleLoadOpKindWriteBarrierKind) -> *const TrustedPointerTag {
    __tuple_leaf::<7, TrustedPointerTag>::get(&raw const (*__t).__base.base___tuple_leaf_______)
}

#[inline]
pub unsafe fn get_copy_input_move_7(
    __t: *const TupleInputMoveInputInput,
) -> *mut transform_view<ConstructWithSpreadArgsNoSpreadClosure> {
    __tuple_leaf::<7, *mut transform_view<ConstructWithSpreadArgsNoSpreadClosure>>::get_2(
        &raw const (*__t).__base.base___tuple_leaf_______,
    )
}

#[inline]
pub unsafe fn get_operation(__t: *mut TupleOperation) -> *mut Operation {
    __tuple_leaf::<0, Operation>::get_mut(&raw mut (*__t).__base.base)
}

#[inline]
pub unsafe fn get_bool(__t: *mut TupleBool) -> *mut bool {
    __tuple_leaf::<0, bool>::get_mut(&raw mut (*__t).__base.base)
}

#[inline]
pub unsafe fn get_i32_0(__t: *mut TupleI32DeoptimizeReason) -> *mut i32 {
    __tuple_leaf::<0, i32>::get_mut(&raw mut (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_deoptimize_reason(__t: *mut TupleDeoptimizeReason) -> *mut DeoptimizeReason {
    __tuple_leaf::<0, DeoptimizeReason>::get_mut(&raw mut (*__t).__base.base)
}

#[inline]
pub unsafe fn get_float64_0(__t: *mut TupleFloat64) -> *mut Float64 {
    __tuple_leaf::<0, Float64>::get_mut(&raw mut (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_object_conversion(__t: *mut TupleObjectConversion) -> *mut ObjectConversion {
    __tuple_leaf::<0, ObjectConversion>::get_mut(&raw mut (*__t).__base.base)
}

#[inline]
pub unsafe fn get_register_0(__t: *mut TupleRegisterZoneLabelRef) -> *mut register_x64::Register {
    __tuple_leaf::<0, register_x64::Register>::get_mut(&raw mut (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_heap_object_ref_0(__t: *mut TupleHeapObjectRef) -> *mut HeapObjectRef {
    __tuple_leaf::<0, HeapObjectRef>::get_mut(&raw mut (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_internalized_string_ref_0(__t: *mut TupleInternalizedStringRef) -> *mut InternalizedStringRef {
    __tuple_leaf::<0, InternalizedStringRef>::get_mut(&raw mut (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_name_ref(__t: *mut TupleNameRef) -> *mut NameRef {
    __tuple_leaf::<0, NameRef>::get_mut(&raw mut (*__t).__base.base)
}

#[inline]
pub unsafe fn get_word32_0(__t: *mut TupleVV<V<Word32>>) -> *mut V<Word32> {
    __tuple_leaf::<0, V<Word32>>::get_mut(&raw mut (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_literal_flag(__t: *mut TupleLiteralFlag) -> *mut LiteralFlag {
    __tuple_leaf::<0, LiteralFlag>::get_mut(&raw mut (*__t).__base.base)
}

#[inline]
pub unsafe fn get_assert_condition_0_abort_reason(__t: *mut TupleAssertConditionAbortReason) -> *mut AssertCondition {
    __tuple_leaf::<0, AssertCondition>::get_mut(&raw mut (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_assert_condition_0_deoptimize_reason(
    __t: *mut TupleAssertConditionDeoptimizeReason,
) -> *mut AssertCondition {
    __tuple_leaf::<0, AssertCondition>::get_mut(&raw mut (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_check_type(__t: *mut TupleCheckType) -> *mut CheckType {
    __tuple_leaf::<0, CheckType>::get_mut(&raw mut (*__t).__base.base)
}

#[inline]
pub unsafe fn get_ieee754_function(__t: *mut TupleIeee754Function_2) -> *mut Float64Ieee754BinaryIeee754Function {
    __tuple_leaf::<0, Float64Ieee754BinaryIeee754Function>::get_mut(&raw mut (*__t).__base.base)
}

#[inline]
pub unsafe fn get_ieee754_function_2(__t: *mut TupleIeee754Function) -> *mut Float64Ieee754UnaryIeee754Function {
    __tuple_leaf::<0, Float64Ieee754UnaryIeee754Function>::get_mut(&raw mut (*__t).__base.base)
}

#[inline]
pub unsafe fn get_float64_round_kind(__t: *mut TupleFloat64RoundKind) -> *mut Float64RoundKind {
    __tuple_leaf::<0, Float64RoundKind>::get_mut(&raw mut (*__t).__base.base)
}

#[inline]
pub unsafe fn get_maglev_assembler_move_0(
    __t: *mut TupleMaglevAssemblerMoveRegisterRegister_2,
) -> *mut *mut MaglevAssembler {
    __tuple_leaf::<0, *mut *mut MaglevAssembler>::get_mut_2(
        &raw mut (*__t).__base as *mut __tuple_leaf<0, *mut *mut MaglevAssembler>,
    )
}

#[inline]
pub unsafe fn get_maglev_assembler_0(__t: *mut TupleMaglevAssemblerRegisterRegister_2) -> *mut *mut MaglevAssembler {
    __tuple_leaf::<0, *mut MaglevAssembler>::get_mut(&raw mut (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_number_conversion_mode(__t: *mut TupleNumberConversionMode) -> *mut NumberConversionMode {
    __tuple_leaf::<0, NumberConversionMode>::get_mut(&raw mut (*__t).__base.base)
}

#[inline]
pub unsafe fn get_register_snapshot_0(__t: *mut TupleRegisterSnapshotRegisterRegister) -> *mut RegisterSnapshot {
    __tuple_leaf::<0, RegisterSnapshot>::get_mut(&raw mut (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_string_equal_input_mode(__t: *mut TupleStringEqualInputMode) -> *mut StringEqualInputMode {
    __tuple_leaf::<0, StringEqualInputMode>::get_mut(&raw mut (*__t).__base.base)
}

#[inline]
pub unsafe fn get_zone_label_ref_0(__t: *mut TupleZoneLabelRef) -> *mut ZoneLabelRef {
    __tuple_leaf::<0, ZoneLabelRef>::get_mut(&raw mut (*__t).__base.base___tuple_leaf)
}

#[inline]
pub unsafe fn get_i32_1(__t: *mut TupleI32DeoptimizeReason) -> *mut DeoptimizeReason {
    __tuple_leaf::<1, DeoptimizeReason>::get_mut(&raw mut (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_float64_1(__t: *mut TupleFloat64) -> *mut DeoptimizeReason {
    __tuple_leaf::<1, DeoptimizeReason>::get_mut(&raw mut (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_register_1(__t: *mut TupleRegisterZoneLabelRef) -> *mut ZoneLabelRef {
    __tuple_leaf::<1, ZoneLabelRef>::get_mut(&raw mut (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_source_position(__t: *mut TupleSourcePosition) -> *mut i32 {
    __tuple_leaf::<1, i32>::get_mut(&raw mut (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_heap_object_ref_1(__t: *mut TupleHeapObjectRef) -> *mut DeoptimizeReason {
    __tuple_leaf::<1, DeoptimizeReason>::get_mut(&raw mut (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_internalized_string_ref_1(__t: *mut TupleInternalizedStringRef) -> *mut DeoptimizeReason {
    __tuple_leaf::<1, DeoptimizeReason>::get_mut(&raw mut (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_word32_1(__t: *mut TupleVV<V<Word32>>) -> *mut V<Word32> {
    __tuple_leaf::<1, V<Word32>>::get_mut(&raw mut (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_assert_condition_1_abort_reason(__t: *mut TupleAssertConditionAbortReason) -> *mut AbortReason {
    __tuple_leaf::<1, AbortReason>::get_mut(&raw mut (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_assert_condition_1_deoptimize_reason(
    __t: *mut TupleAssertConditionDeoptimizeReason,
) -> *mut DeoptimizeReason {
    __tuple_leaf::<1, DeoptimizeReason>::get_mut(&raw mut (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_maglev_assembler_move_1(
    __t: *mut TupleMaglevAssemblerMoveRegisterRegister_2,
) -> *mut RegisterSnapshot {
    __tuple_leaf::<1, *mut RegisterSnapshot>::get_mut_2(rt::base_after::<
        __tuple_leaf<0, *mut *mut MaglevAssembler>,
        _,
        _,
    >(&raw mut (*__t).__base))
}

#[inline]
pub unsafe fn get_maglev_assembler_1(__t: *mut TupleMaglevAssemblerRegisterRegister_2) -> *mut RegisterSnapshot {
    __tuple_leaf::<1, RegisterSnapshot>::get_mut(&raw mut (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_register_snapshot_1(__t: *mut TupleRegisterSnapshotRegisterRegister) -> *mut register_x64::Register {
    __tuple_leaf::<1, register_x64::Register>::get_mut(&raw mut (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_zone_label_ref_1(__t: *mut TupleZoneLabelRef) -> *mut *mut Node {
    __tuple_leaf::<1, *mut Node>::get_mut(&raw mut (*__t).__base.base___tuple_leaf_)
}

#[inline]
pub unsafe fn get_maglev_assembler_2(__t: *mut TupleMaglevAssemblerRegisterRegister_2) -> *mut register_x64::Register {
    __tuple_leaf::<2, register_x64::Register>::get_mut(&raw mut (*__t).__base.base___tuple_leaf__)
}

#[inline]
pub unsafe fn get_register_snapshot_2(__t: *mut TupleRegisterSnapshotRegisterRegister) -> *mut register_x64::Register {
    __tuple_leaf::<2, register_x64::Register>::get_mut(&raw mut (*__t).__base.base___tuple_leaf__)
}

#[inline]
pub unsafe fn get_maglev_assembler_3(__t: *mut TupleMaglevAssemblerRegisterRegister_2) -> *mut register_x64::Register {
    __tuple_leaf::<3, register_x64::Register>::get_mut(&raw mut (*__t).__base.base___tuple_leaf___)
}

#[inline]
pub unsafe fn get_register_snapshot_3(__t: *mut TupleRegisterSnapshotRegisterRegister) -> *mut register_x64::Register {
    __tuple_leaf::<3, register_x64::Register>::get_mut(&raw mut (*__t).__base.base___tuple_leaf___)
}

#[inline]
pub unsafe fn get_maglev_assembler_4(__t: *mut TupleMaglevAssemblerRegisterRegister_2) -> *mut register_x64::Register {
    __tuple_leaf::<4, register_x64::Register>::get_mut(&raw mut (*__t).__base.base___tuple_leaf____)
}

#[inline]
pub unsafe fn get_register_snapshot_4(__t: *mut TupleRegisterSnapshotRegisterRegister) -> *mut register_x64::Register {
    __tuple_leaf::<4, register_x64::Register>::get_mut(&raw mut (*__t).__base.base___tuple_leaf____)
}

#[inline]
pub unsafe fn get_maglev_assembler_5(__t: *mut TupleMaglevAssemblerRegisterRegister_2) -> *mut register_x64::Register {
    __tuple_leaf::<5, register_x64::Register>::get_mut(&raw mut (*__t).__base.base___tuple_leaf_____)
}

#[inline]
pub unsafe fn get_register_snapshot_5(__t: *mut TupleRegisterSnapshotRegisterRegister) -> *mut register_x64::Register {
    __tuple_leaf::<5, register_x64::Register>::get_mut(&raw mut (*__t).__base.base___tuple_leaf_____)
}

#[inline]
pub unsafe fn get_maglev_assembler_6(__t: *mut TupleMaglevAssemblerRegisterRegister_2) -> *mut register_x64::Register {
    __tuple_leaf::<6, register_x64::Register>::get_mut(&raw mut (*__t).__base.base___tuple_leaf______)
}

#[inline]
pub unsafe fn get_register_snapshot_6(
    __t: *mut TupleRegisterSnapshotRegisterRegister,
) -> *mut *mut HasInPrototypeChain {
    __tuple_leaf::<6, *mut HasInPrototypeChain>::get_mut(&raw mut (*__t).__base.base___tuple_leaf______)
}

#[inline]
pub unsafe fn get_maglev_assembler_7(
    __t: *mut TupleMaglevAssemblerRegisterRegister_2,
) -> *mut *mut HasInPrototypeChain {
    __tuple_leaf::<7, *mut HasInPrototypeChain>::get_mut(&raw mut (*__t).__base.base___tuple_leaf_______)
}

#[inline]
pub unsafe fn get_register_snapshot_7(__t: *mut TupleRegisterSnapshotRegisterRegister) -> *mut ZoneLabelRef {
    __tuple_leaf::<7, ZoneLabelRef>::get_mut(&raw mut (*__t).__base.base___tuple_leaf_______)
}

#[inline]
pub unsafe fn get_maglev_assembler_8(__t: *mut TupleMaglevAssemblerRegisterRegister_2) -> *mut ZoneLabelRef {
    __tuple_leaf::<8, ZoneLabelRef>::get_mut(&raw mut (*__t).__base.base___tuple_leaf________)
}

#[inline]
pub unsafe fn get_register_snapshot_8(__t: *mut TupleRegisterSnapshotRegisterRegister) -> *mut ZoneLabelRef {
    __tuple_leaf::<8, ZoneLabelRef>::get_mut(&raw mut (*__t).__base.base___tuple_leaf________)
}

#[inline]
pub unsafe fn get_maglev_assembler_9(__t: *mut TupleMaglevAssemblerRegisterRegister_2) -> *mut ZoneLabelRef {
    __tuple_leaf::<9, ZoneLabelRef>::get_mut(&raw mut (*__t).__base.base___tuple_leaf_________)
}

#[inline]
pub unsafe fn make_tuple() -> tuple_0 { rt::zeroed!(tuple_0) }

#[inline]
pub unsafe fn make_tuple_label(
    ret: *mut TupleBoolLoopLabel,
    __t: bool,
    __t_2: *mut LoopLabel_2,
    __t_3: *mut assembler::Label<LabelBase_2<false>>,
) {
    TupleBoolLoopLabel::construct_with_3_u::<bool, *mut LoopLabel_2, *mut bool>(ret, __t, __t_2, __t_3);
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
    ret: *mut TupleI32_2<i16, ZoneVector<u8>, *mut Label>,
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
    TupleI32_2::<i16, ZoneVector<u8>, *mut Label>::construct(
        ret, __t, __t_2, __t_3, __t_4, __t_5, __t_6, __t_7, __t_8, __t_9, __t_10, __t_11, __t_12, __t_13, __t_14,
        __t_15, __t_16, __t_17, __t_18, __t_19, __t_20,
    );
}

#[inline]
pub unsafe fn make_tuple_u8_label(
    ret: *mut TupleI16I32U8,
    __t: i16,
    __t_2: i16,
    __t_3: *mut ZoneVector<u8>,
    __t_4: *mut i32,
    __t_5: *mut *mut Label,
    __t_6: *mut *mut Label,
) {
    TupleI16I32U8::construct(ret, __t, __t_2, __t_3, __t_4, __t_5, __t_6);
}

#[inline]
pub unsafe fn make_tuple_label_ptr(ret: *mut TupleLabelU8, __t: *mut Label, __t_2: *mut ZoneVector<u8>) {
    TupleLabelU8::construct(ret, __t, __t_2);
}

#[inline]
pub unsafe fn forward_as_tuple_u32(
    __t: *mut u32,
    __t_2: *mut NodeType,
    __t_3: *mut PropertyConstness,
    __t_4: *mut PropertyKey,
    __t_5: *mut IsArrayLength,
    __t_6: *mut OptionalMapRef,
) -> TupleU32Ref {
    TupleU32Ref::new(__t, __t_2, __t_3, __t_4, __t_5, __t_6)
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
) -> TupleMaglevAssemblerMoveRegisterRegister_2 {
    TupleMaglevAssemblerMoveRegisterRegister_2::new(__t, __t_2, __t_3, __t_4, __t_5, __t_6, __t_7, __t_8, __t_9, __t_10)
}

#[inline]
pub unsafe fn eq_bool(__x: *const TupleBool, __y: *const tuple_1_2<*mut bool>) -> bool {
    __tuple_compare_equal_bool(__x, __y)
}

#[inline]
pub unsafe fn eq_instruction_operand(
    __x: *const tuple_2_2<*const InstructionOperand, *const InstructionOperand>,
    __y: *const tuple_2_2<*const InstructionOperand, *const InstructionOperand>,
) -> bool {
    __tuple_compare_equal_instruction_operand_2(__x, __y)
}

#[inline]
pub unsafe fn eq_maybe_assigned_flag(
    __x: *const TupleI32MaybeAssignedFlag,
    __y: *const TupleI32MaybeAssignedFlag,
) -> bool {
    __tuple_compare_equal_i32_2(__x, __y)
}

#[inline]
pub unsafe fn eq_deoptimize_reason(
    __x: *const TupleDeoptimizeReason,
    __y: *const tuple_1_2<*mut DeoptimizeReason>,
) -> bool {
    __tuple_compare_equal_deoptimize_reason(__x, __y)
}

#[inline]
pub unsafe fn eq_map_ref(__x: *const TupleMapRef, __y: *const tuple_1_2<*mut ZoneCompactSet<MapRef>>) -> bool {
    __tuple_compare_equal_map_ref(__x, __y)
}

#[inline]
pub unsafe fn eq_elements_kind_ref(
    __x: *const TupleJSTypedArrayRef,
    __y: *const tuple_2<*mut JSTypedArrayRef, *mut ElementsKind>,
) -> bool {
    __tuple_compare_equal_js_typed_array_ref_ref_2(__x, __y)
}

#[inline]
pub unsafe fn eq_elements_kind(__x: *const TupleJSTypedArrayRef, __y: *const TupleJSTypedArrayRef) -> bool {
    __tuple_compare_equal_js_typed_array_ref_tuple_2(__x, __y)
}

#[inline]
pub unsafe fn eq_name_ref(__x: *const TupleNameRef, __y: *const tuple_1_2<*mut NameRef>) -> bool {
    __tuple_compare_equal_name_ref_ref(__x, __y)
}

#[inline]
pub unsafe fn eq_node_type(__x: *const TupleRegisterNodeType, __y: *const TupleRegisterNodeType) -> bool {
    __tuple_compare_equal_register_2(__x, __y)
}

#[inline]
pub unsafe fn eq_abort_reason(
    __x: *const TupleAssertConditionAbortReason,
    __y: *const tuple_2<*mut AssertCondition, *mut AbortReason>,
) -> bool {
    __tuple_compare_equal_assert_condition(__x, __y)
}

#[inline]
pub unsafe fn eq_check_type(
    __x: *const tuple<CheckType, InstanceType, InstanceType>,
    __y: *const tuple<*const CheckType, *const InstanceType, *const InstanceType>,
) -> bool {
    __tuple_compare_equal_check_type_tuple_3(__x, __y)
}

#[inline]
pub unsafe fn eq_check_type_move(
    __x: *const tuple<CheckType, InstanceType, InstanceType>,
    __y: *const tuple<*mut CheckType, *mut InstanceType, *mut InstanceType>,
) -> bool {
    __tuple_compare_equal_check_type_move_3(__x, __y)
}

#[inline]
pub unsafe fn eq_check_type_2(
    __x: *const tuple<CheckType, InstanceType, InstanceType>,
    __y: *const tuple<CheckType, InstanceType, InstanceType>,
) -> bool {
    __tuple_compare_equal_check_type_tuple_3_2(__x, __y)
}

#[inline]
pub unsafe fn eq_ieee754_function(
    __x: *const TupleIeee754Function_2,
    __y: *const tuple_1_2<*mut Float64Ieee754BinaryIeee754Function>,
) -> bool {
    __tuple_compare_equal_ieee754_function(__x, __y)
}

#[inline]
pub unsafe fn eq_ieee754_function_2(
    __x: *const TupleIeee754Function,
    __y: *const tuple_1_2<*mut Float64Ieee754UnaryIeee754Function>,
) -> bool {
    __tuple_compare_equal_ieee754_function_2(__x, __y)
}

#[inline]
pub unsafe fn eq_number_conversion_mode(
    __x: *const TupleNumberConversionMode,
    __y: *const tuple_1_2<*mut NumberConversionMode>,
) -> bool {
    __tuple_compare_equal_number_conversion_mode(__x, __y)
}

#[inline]
pub unsafe fn eq_string_equal_input_mode(
    __x: *const TupleStringEqualInputMode,
    __y: *const tuple_1_2<*mut StringEqualInputMode>,
) -> bool {
    __tuple_compare_equal_string_equal_input_mode(__x, __y)
}

#[inline]
pub unsafe fn eq_i32(__x: *const TupleValueNode, __y: *const TupleValueNode) -> bool {
    __tuple_compare_equal_tuple::<TupleValueNode, TupleValueNode, 1, *mut ValueNode, i32, *mut ValueNode, i32>(__x, __y)
}

// operator<=>

#[inline]
pub unsafe fn cmp_load_op_kind(
    __x: *const TupleLoadOpKindRegisterRepresentation,
    __y: *const TupleLoadOpKindRegisterRepresentation,
) -> strong_ordering {
    __tuple_compare_three_way_load_op_kind(
        __x,
        __y,
        integer_sequence_5::<usize> { _empty: 0, _of: std::marker::PhantomData },
    )
}

#[inline]
pub unsafe fn cmp_value_node(__x: *const TupleValueNode, __y: *const TupleValueNode) -> strong_ordering {
    __tuple_compare_three_way_value_node(
        __x,
        __y,
        integer_sequence_2::<usize> { _empty: 0, _of: std::marker::PhantomData },
    )
}

impl __tuple_cat<tuple_1_2<*mut bool>, __integer_sequence_0, __integer_sequence_3> {
    #[inline]
    pub unsafe fn call_object(
        this: *mut Self,
        mut __t: tuple_1_2<*mut bool>,
        __t0: *mut TupleObjectWord32V,
    ) -> TupleBoolMoveObjectWord32 {
        forward_as_tuple_6::<*mut bool, *mut V<Object>, *mut V<Word32>, *mut V<Word32>>(
            get_mut_tuple_ref_3::<bool>(&raw mut __t),
            get_mut_0::<V<Object>, V<Word32>, V<Word32>>(__t0),
            get_mut_1::<V<Object>, V<Word32>, V<Word32>>(__t0),
            get_mut_2_2::<V<Object>, V<Word32>, V<Word32>>(__t0),
        )
    }
}

impl __tuple_cat<tuple_1_2<*mut *mut MaglevAssembler>, __integer_sequence_0, __integer_sequence_9> {
    #[inline]
    pub unsafe fn call(
        this: *mut Self,
        mut __t: tuple_1_2<*mut *mut MaglevAssembler>,
        __t0: *mut TupleRegisterSnapshotRegisterRegister,
    ) -> TupleMaglevAssemblerMoveRegisterRegister_2 {
        forward_as_tuple_maglev_assembler(
            get_mut_tuple_ref_3::<*mut MaglevAssembler>(&raw mut __t),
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
    __src: *mut TupleMaglevAssemblerMoveRegisterRegister_2,
    p2: __integer_sequence_10,
) -> TupleMaglevAssemblerRegisterRegister_2 {
    TupleMaglevAssemblerRegisterRegister_2::new(
        *get_maglev_assembler_move_0(__src),
        *get_maglev_assembler_move_1(__src),
        *get_register_snapshot::<register_x64::Register, 2, 16>(__src),
        *get_register_snapshot::<register_x64::Register, 3, 24>(__src),
        *get_register_snapshot::<register_x64::Register, 4, 32>(__src),
        *get_register_snapshot::<register_x64::Register, 5, 40>(__src),
        *get_register_snapshot::<register_x64::Register, 6, 48>(__src),
        *get_register_snapshot::<*mut HasInPrototypeChain, 7, 56>(__src),
        *get_register_snapshot::<ZoneLabelRef, 8, 64>(__src),
        *get_register_snapshot::<ZoneLabelRef, 9, 72>(__src),
    )
}

#[inline]
pub unsafe fn __tuple_cat_select_element_wise_4(
    __src: *mut tuple_4<
        *mut *mut MaglevAssembler,
        *mut RegisterSnapshot,
        *mut MapCompare,
        *mut *mut CheckMapsWithMigrationAndDeopt,
    >,
    p2: __integer_sequence_4,
) -> tuple_4<*mut MaglevAssembler, RegisterSnapshot, MapCompare, *mut CheckMapsWithMigrationAndDeopt> {
    tuple_4::<*mut MaglevAssembler, RegisterSnapshot, MapCompare, *mut CheckMapsWithMigrationAndDeopt>::with_4_u_move_map_compare(*get_0_tuple_2::<*mut *mut MaglevAssembler, *mut RegisterSnapshot, *mut MapCompare, *mut CheckMapsWithMigrationAndDeopt>(__src), *get_1_tuple_2::<*mut *mut MaglevAssembler, *mut RegisterSnapshot, *mut MapCompare, *mut CheckMapsWithMigrationAndDeopt>(__src), get_2_tuple_2::<*mut *mut MaglevAssembler, *mut RegisterSnapshot, *mut MapCompare, *mut CheckMapsWithMigrationAndDeopt>(__src), *get_3_tuple_2::<*mut *mut MaglevAssembler, *mut RegisterSnapshot, *mut MapCompare, *mut CheckMapsWithMigrationAndDeopt>(__src))
}

#[inline]
pub unsafe fn __tuple_cat_select_element_wise_5(
    __src: *mut TupleMaglevAssemblerMoveCheckMapsWithMigration,
    p2: __integer_sequence_5,
) -> TupleMaglevAssemblerCheckMapsWithMigration {
    TupleMaglevAssemblerCheckMapsWithMigration::with_5_u_maglev_assembler(
        *get_0_move::<
            *mut *mut MaglevAssembler,
            *mut RegisterSnapshot,
            *mut ZoneLabelRef,
            *mut MapCompare,
            *mut CheckMapsWithMigration,
        >(__src),
        *get_1_move::<
            *mut *mut MaglevAssembler,
            *mut RegisterSnapshot,
            *mut ZoneLabelRef,
            *mut MapCompare,
            *mut CheckMapsWithMigration,
        >(__src),
        *get_2_move::<
            *mut *mut MaglevAssembler,
            *mut RegisterSnapshot,
            *mut ZoneLabelRef,
            *mut MapCompare,
            *mut CheckMapsWithMigration,
        >(__src),
        get_3_move::<
            *mut *mut MaglevAssembler,
            *mut RegisterSnapshot,
            *mut ZoneLabelRef,
            *mut MapCompare,
            *mut CheckMapsWithMigration,
        >(__src),
        *get_4_2::<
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
    __t0: *mut tuple_1_2<*mut MaglevAssembler>,
    __tpls: *mut TupleRegisterSnapshotRegisterRegister,
) -> TupleMaglevAssemblerRegisterRegister_2 {
    __tuple_cat_select_element_wise_10(
        &mut __tuple_cat::<tuple_0, __integer_sequence, __integer_sequence_0>::call_tuple::<
            *mut tuple_1_2<*mut MaglevAssembler>,
            *mut TupleRegisterSnapshotRegisterRegister,
            TupleMaglevAssemblerMoveRegisterRegister_2,
            tuple_1_2<*mut *mut MaglevAssembler>,
            __integer_sequence_9,
            TupleRegisterSnapshotRegisterRegister,
            (),
            (),
            (),
            *mut *mut MaglevAssembler,
            *mut MaglevAssembler,
            *mut MaglevAssembler,
        >(
            &mut rt::zeroed!(__tuple_cat<tuple_0, __integer_sequence, __integer_sequence_0>),
            rt::zeroed!(tuple_0),
            __t0,
            __tpls,
        ),
        rt::zeroed!(__integer_sequence_10),
    )
}

#[inline]
pub unsafe fn tuple_cat_2(
    __t0: *mut tuple_1_2<*mut MaglevAssembler>,
    __tpls: *mut tuple<RegisterSnapshot, MapCompare, *mut CheckMapsWithMigrationAndDeopt>,
) -> tuple_4<*mut MaglevAssembler, RegisterSnapshot, MapCompare, *mut CheckMapsWithMigrationAndDeopt> {
    __tuple_cat_select_element_wise_4(
        &mut __tuple_cat::<tuple_0, __integer_sequence, __integer_sequence_0>::call_tuple::<
            *mut tuple_1_2<*mut MaglevAssembler>,
            *mut tuple<RegisterSnapshot, MapCompare, *mut CheckMapsWithMigrationAndDeopt>,
            tuple_4<
                *mut *mut MaglevAssembler,
                *mut RegisterSnapshot,
                *mut MapCompare,
                *mut *mut CheckMapsWithMigrationAndDeopt,
            >,
            tuple_1_2<*mut *mut MaglevAssembler>,
            __integer_sequence_3,
            tuple<RegisterSnapshot, MapCompare, *mut CheckMapsWithMigrationAndDeopt>,
            (),
            (),
            (),
            *mut *mut MaglevAssembler,
            *mut MaglevAssembler,
            *mut MaglevAssembler,
        >(
            &mut rt::zeroed!(__tuple_cat<tuple_0, __integer_sequence, __integer_sequence_0>),
            rt::zeroed!(tuple_0),
            __t0,
            __tpls,
        ),
        rt::zeroed!(__integer_sequence_4),
    )
}

#[inline]
pub unsafe fn tuple_cat_3(
    __t0: *mut tuple_1_2<*mut MaglevAssembler>,
    __tpls: *mut tuple_4<RegisterSnapshot, ZoneLabelRef, MapCompare, *mut CheckMapsWithMigration>,
) -> TupleMaglevAssemblerCheckMapsWithMigration {
    __tuple_cat_select_element_wise_5(
        &mut __tuple_cat::<tuple_0, __integer_sequence, __integer_sequence_0>::call_tuple::<
            *mut tuple_1_2<*mut MaglevAssembler>,
            *mut tuple_4<RegisterSnapshot, ZoneLabelRef, MapCompare, *mut CheckMapsWithMigration>,
            TupleMaglevAssemblerMoveCheckMapsWithMigration,
            tuple_1_2<*mut *mut MaglevAssembler>,
            __integer_sequence_4,
            tuple_4<RegisterSnapshot, ZoneLabelRef, MapCompare, *mut CheckMapsWithMigration>,
            (),
            (),
            (),
            *mut *mut MaglevAssembler,
            *mut MaglevAssembler,
            *mut MaglevAssembler,
        >(
            &mut rt::zeroed!(__tuple_cat<tuple_0, __integer_sequence, __integer_sequence_0>),
            rt::zeroed!(tuple_0),
            __t0,
            __tpls,
        ),
        rt::zeroed!(__integer_sequence_5),
    )
}

#[inline]
pub unsafe fn __apply_tuple_impl_2_deref_closure(
    __f: *mut DerefClosureBlock,
    __t: *const TupleBlockTreeConstIterator,
    p3: integer_sequence_2<usize>,
) -> tuple_2_3<*const *const Block, *mut *mut Block> {
    __invoke_13::<
        DerefClosureBlock,
        *const __tree_const_iterator<*const Block, *mut __tree_node<*const Block, *const Block>>,
        *mut *mut Block,
        tuple_2_3<*const *const Block, *mut *mut Block>,
        __tree_const_iterator<*const Block, *mut __tree_node<*const Block, *const Block>>,
        *mut *mut Block,
        (),
        0,
        0,
        0,
        0,
        0,
        0,
        (),
    >(__f, get_copy_block_tree_const_iterator_0(__t), *get_copy_block_tree_const_iterator_1(__t))
}

#[inline]
pub unsafe fn __apply_tuple_impl_2_hash_node_closure(
    __f: *mut HashNodeClosure<CheckValueEqualsInt32>,
    __t: *mut TupleI32DeoptimizeReason,
    p3: integer_sequence_2<usize>,
) -> usize {
    __invoke_deoptimize_reason(__f, get_i32_0(__t), get_i32_1(__t))
}

#[inline]
pub unsafe fn __apply_tuple_impl_0_hash_node_closure(
    __f: *mut HashNodeClosure<ThrowReferenceErrorIfTdzHole>,
    __t: *mut TupleNameRef,
    p3: integer_sequence_1,
) -> usize {
    __invoke_hash_node_closure(__f, get_name_ref(__t))
}

#[inline]
pub unsafe fn __apply_tuple_impl_try_cse_closure(
    __f: *mut TryCSEClosure<NewConsString, array<*mut ValueNode, 3>>,
    __t: tuple_0,
    p3: integer_sequence_0<usize>,
) -> *mut NewConsString {
    __invoke(__f)
}

#[inline]
pub unsafe fn __apply_tuple_impl_try_cse_closure_2(
    __f: *mut TryCSEClosure<Float64ToSilencedFloat64>,
    __t: tuple_0,
    p3: integer_sequence_0<usize>,
) -> *mut Float64ToSilencedFloat64 {
    __invoke_2(__f)
}

#[inline]
pub unsafe fn __apply_tuple_impl_0_for_each_operand_closure(
    __f: *mut ForEachOperandClosure<ForEachOperandOfTypeClosure<{ Bytecode::PushBacktrack as u8 }>>,
    __t: *const TupleBytecodeOperandNamesOperand_2<integral_constant<BytecodeOperandNamesOperandPushBacktrack>>,
    p3: integer_sequence_1,
) {
    __invoke_for_each_operand_closure(
        __f,
        *get_copy_bytecode_operand_names_operand_tuple::<BytecodeOperandNamesOperandPushBacktrack>(__t),
    );
}

#[inline]
pub unsafe fn __apply_tuple_impl_2_get_argument_values_as_tuple_closure(
    ret: *mut TupleLabelU8,
    __f: *mut GetArgumentValuesAsTupleClosure<BytecodeOperandsCheckBitInTable>,
    __t: *const TupleBytecodeOperandNamesOperandIntegralConstant<
        integral_constant<BytecodeOperandNamesOperandCheckBitInTable>,
        integral_constant<BytecodeOperandNamesOperandCheckBitInTable>,
    >,
    p3: integer_sequence_2<usize>,
) {
    __invoke_move_6::<
        TupleLabelU8,
        GetArgumentValuesAsTupleClosure<BytecodeOperandsCheckBitInTable>,
        integral_constant<BytecodeOperandNamesOperandCheckBitInTable>,
        integral_constant<BytecodeOperandNamesOperandCheckBitInTable>,
        integral_constant<BytecodeOperandNamesOperandCheckBitInTable>,
        integral_constant<BytecodeOperandNamesOperandCheckBitInTable>,
    >(
        ret,
        __f,
        *get_copy_bytecode_operand_names_operand::<BytecodeOperandNamesOperandCheckBitInTable, 0>(__t),
        *get_copy_bytecode_operand_names_operand::<BytecodeOperandNamesOperandCheckBitInTable, 1>(__t),
    );
}

#[inline]
pub unsafe fn __apply_tuple_impl_6(
    ret: *mut TupleI16I32U8,
    __f: *mut GetArgumentValuesAsTupleClosure<BytecodeOperandsSkipUntilBitInTable>,
    __t: *const TupleBytecodeOperandNamesOperandBytecodeOperandNamesOperandTable,
    p3: integer_sequence_6,
) {
    __invoke_bytecode_operand_names_operand_get_argument_values_as_tuple_closure(
        ret,
        __f,
        *get_copy_bytecode_operand_names_operand_bytecode_operand_names_operand_bytecode_operand_names_operand_tuple::<
            BytecodeOperandNamesOperandSkipUntilBitInTable,
            0,
        >(__t),
        *get_copy_bytecode_operand_names_operand_bytecode_operand_names_operand_bytecode_operand_names_operand_tuple::<
            BytecodeOperandNamesOperandSkipUntilBitInTable,
            1,
        >(__t),
        *get_copy_bytecode_operand_names_operand_bytecode_operand_names_operand_bytecode_operand_names_operand_tuple::<
            BytecodeOperandNamesOperandSkipUntilBitInTable,
            2,
        >(__t),
        *get_copy_bytecode_operand_names_operand_bytecode_operand_names_operand_bytecode_operand_names_operand_tuple::<
            BytecodeOperandNamesOperandSkipUntilBitInTable,
            3,
        >(__t),
        *get_copy_bytecode_operand_names_operand_bytecode_operand_names_operand_bytecode_operand_names_operand_tuple::<
            BytecodeOperandNamesOperandSkipUntilBitInTable,
            4,
        >(__t),
        *get_copy_bytecode_operand_names_operand_bytecode_operand_names_operand_bytecode_operand_names_operand_tuple::<
            BytecodeOperandNamesOperandSkipUntilBitInTable,
            5,
        >(__t),
    );
}

#[inline]
pub unsafe fn __apply_tuple_impl_6_2(
    __f: *mut GetArgumentValuesAsTupleClosure<BytecodeOperandsSkipUntilChar>,
    __t: *const TupleBytecodeOperandNamesOperandBytecodeOperandNamesOperandCharacter,
    p3: integer_sequence_6,
) -> TupleI16I32U16_2 {
    __invoke_bytecode_operand_names_operand_2::<
        GetArgumentValuesAsTupleClosure<BytecodeOperandsSkipUntilChar>,
        BytecodeOperandNamesOperandSkipUntilChar,
        u16,
        *mut Label,
    >(
        __f,
        *get_copy_bytecode_operand_names_operand_bytecode_operand_names_operand_bytecode_operand_names_operand_tuple::<
            BytecodeOperandNamesOperandSkipUntilChar,
            0,
        >(__t),
        *get_copy_bytecode_operand_names_operand_bytecode_operand_names_operand_bytecode_operand_names_operand_tuple::<
            BytecodeOperandNamesOperandSkipUntilChar,
            1,
        >(__t),
        *get_copy_bytecode_operand_names_operand_bytecode_operand_names_operand_bytecode_operand_names_operand_tuple::<
            BytecodeOperandNamesOperandSkipUntilChar,
            2,
        >(__t),
        *get_copy_bytecode_operand_names_operand_bytecode_operand_names_operand_bytecode_operand_names_operand_tuple::<
            BytecodeOperandNamesOperandSkipUntilChar,
            3,
        >(__t),
        *get_copy_bytecode_operand_names_operand_bytecode_operand_names_operand_bytecode_operand_names_operand_tuple::<
            BytecodeOperandNamesOperandSkipUntilChar,
            4,
        >(__t),
        *get_copy_bytecode_operand_names_operand_bytecode_operand_names_operand_bytecode_operand_names_operand_tuple::<
            BytecodeOperandNamesOperandSkipUntilChar,
            5,
        >(__t),
    )
}

#[inline]
pub unsafe fn __apply_tuple_impl_7(
    ret: *mut TupleI16U8,
    __f: *mut GetArgumentValuesAsTupleClosure<BytecodeOperandsSkipUntilGtOrNotBitInTable>,
    __t: *const TupleBytecodeOperandNamesOperandCpOffsetTable,
    p3: integer_sequence_7<usize>,
) {
    __invoke_bytecode_operand_names_operand_bytecode_operand_names_operand_get_argument_values_as_tuple_closure(
        ret,
        __f,
        *get_copy_bytecode_operand_names_operand_bytecode_operand_names_operand_bytecode_operand_names_operand_3::<
            BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable,
            0,
        >(__t),
        *get_copy_bytecode_operand_names_operand_bytecode_operand_names_operand_bytecode_operand_names_operand_3::<
            BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable,
            1,
        >(__t),
        *get_copy_bytecode_operand_names_operand_bytecode_operand_names_operand_bytecode_operand_names_operand_3::<
            BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable,
            2,
        >(__t),
        *get_copy_bytecode_operand_names_operand_bytecode_operand_names_operand_bytecode_operand_names_operand_3::<
            BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable,
            3,
        >(__t),
        *get_copy_bytecode_operand_names_operand_bytecode_operand_names_operand_bytecode_operand_names_operand_3::<
            BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable,
            4,
        >(__t),
        *get_copy_bytecode_operand_names_operand_bytecode_operand_names_operand_bytecode_operand_names_operand_3::<
            BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable,
            5,
        >(__t),
        *get_copy_bytecode_operand_names_operand_bytecode_operand_names_operand_bytecode_operand_names_operand_3::<
            BytecodeOperandNamesOperandSkipUntilGtOrNotBitInTable,
            6,
        >(__t),
    );
}

#[inline]
pub unsafe fn __apply_tuple_impl_20(
    ret: *mut TupleI32_2<i16, ZoneVector<u8>, *mut Label>,
    __f: *mut GetArgumentValuesAsTupleClosure<BytecodeOperandsSkipUntilOneOfMasked3>,
    __t: *const TupleBytecodeOperandNamesOperandBytecodeOperandNamesOperandIntegralConstantIntegralConstant,
    p3: integer_sequence_20,
) {
    __invoke_bytecode_operand_names_operand_bytecode_operand_names_operand_bytecode_operand_names_operand(
        ret,
        __f,
        *get_copy_bytecode_operand_names_operand_bytecode_operand_names_operand_bytecode_operand_names_operand::<0>(
            __t,
        ),
        *get_copy_bytecode_operand_names_operand_bytecode_operand_names_operand_bytecode_operand_names_operand::<1>(
            __t,
        ),
        *get_copy_bytecode_operand_names_operand_bytecode_operand_names_operand_bytecode_operand_names_operand::<2>(
            __t,
        ),
        *get_copy_bytecode_operand_names_operand_bytecode_operand_names_operand_bytecode_operand_names_operand::<3>(
            __t,
        ),
        *get_copy_bytecode_operand_names_operand_bytecode_operand_names_operand_bytecode_operand_names_operand::<4>(
            __t,
        ),
        *get_copy_bytecode_operand_names_operand_bytecode_operand_names_operand_bytecode_operand_names_operand::<5>(
            __t,
        ),
        *get_copy_bytecode_operand_names_operand_bytecode_operand_names_operand_bytecode_operand_names_operand::<6>(
            __t,
        ),
        *get_copy_bytecode_operand_names_operand_bytecode_operand_names_operand_bytecode_operand_names_operand::<7>(
            __t,
        ),
        *get_copy_bytecode_operand_names_operand_bytecode_operand_names_operand_bytecode_operand_names_operand::<8>(
            __t,
        ),
        *get_copy_bytecode_operand_names_operand_bytecode_operand_names_operand_bytecode_operand_names_operand::<9>(
            __t,
        ),
        *get_copy_bytecode_operand_names_operand_bytecode_operand_names_operand_bytecode_operand_names_operand::<10>(
            __t,
        ),
        *get_copy_bytecode_operand_names_operand_bytecode_operand_names_operand_bytecode_operand_names_operand::<11>(
            __t,
        ),
        *get_copy_bytecode_operand_names_operand_bytecode_operand_names_operand_bytecode_operand_names_operand::<12>(
            __t,
        ),
        *get_copy_bytecode_operand_names_operand_bytecode_operand_names_operand_bytecode_operand_names_operand::<13>(
            __t,
        ),
        *get_copy_bytecode_operand_names_operand_bytecode_operand_names_operand_bytecode_operand_names_operand::<14>(
            __t,
        ),
        *get_copy_bytecode_operand_names_operand_bytecode_operand_names_operand_bytecode_operand_names_operand::<15>(
            __t,
        ),
        *get_copy_bytecode_operand_names_operand_bytecode_operand_names_operand_bytecode_operand_names_operand::<16>(
            __t,
        ),
        *get_copy_bytecode_operand_names_operand_bytecode_operand_names_operand_bytecode_operand_names_operand::<17>(
            __t,
        ),
        *get_copy_bytecode_operand_names_operand_bytecode_operand_names_operand_bytecode_operand_names_operand::<18>(
            __t,
        ),
        *get_copy_bytecode_operand_names_operand_bytecode_operand_names_operand_bytecode_operand_names_operand::<19>(
            __t,
        ),
    );
}

#[inline]
pub unsafe fn __apply_tuple_impl_12(
    __f: *mut GetArgumentValuesAsTupleClosure<BytecodeOperandsSkipUntilOneOfMasked>,
    __t: *const TupleBytecodeOperandNamesOperandBytecodeOperandNamesOperandIntegralConstant,
    p3: integer_sequence_12,
) -> TupleI16U32Label {
    __invoke_bytecode_operand_names_operand_bytecode_operand_names_operand_2::<
        GetArgumentValuesAsTupleClosure<BytecodeOperandsSkipUntilOneOfMasked>,
        *mut Label,
    >(
        __f,
        *get_copy_bytecode_operand_names_operand_bytecode_operand_names_operand_bytecode_operand_names_operand_2::<0>(
            __t,
        ),
        *get_copy_bytecode_operand_names_operand_bytecode_operand_names_operand_bytecode_operand_names_operand_2::<1>(
            __t,
        ),
        *get_copy_bytecode_operand_names_operand_bytecode_operand_names_operand_bytecode_operand_names_operand_2::<2>(
            __t,
        ),
        *get_copy_bytecode_operand_names_operand_bytecode_operand_names_operand_bytecode_operand_names_operand_2::<3>(
            __t,
        ),
        *get_copy_bytecode_operand_names_operand_bytecode_operand_names_operand_bytecode_operand_names_operand_2::<4>(
            __t,
        ),
        *get_copy_bytecode_operand_names_operand_bytecode_operand_names_operand_bytecode_operand_names_operand_2::<5>(
            __t,
        ),
        *get_copy_bytecode_operand_names_operand_bytecode_operand_names_operand_bytecode_operand_names_operand_2::<6>(
            __t,
        ),
        *get_copy_bytecode_operand_names_operand_bytecode_operand_names_operand_bytecode_operand_names_operand_2::<7>(
            __t,
        ),
        *get_copy_bytecode_operand_names_operand_bytecode_operand_names_operand_bytecode_operand_names_operand_2::<8>(
            __t,
        ),
        *get_copy_bytecode_operand_names_operand_bytecode_operand_names_operand_bytecode_operand_names_operand_2::<9>(
            __t,
        ),
        *get_copy_bytecode_operand_names_operand_bytecode_operand_names_operand_bytecode_operand_names_operand_2::<10>(
            __t,
        ),
        *get_copy_bytecode_operand_names_operand_bytecode_operand_names_operand_bytecode_operand_names_operand_2::<11>(
            __t,
        ),
    )
}

#[inline]
pub unsafe fn __apply_tuple_impl_10(
    __f: Option<
        unsafe fn(*mut MaglevAssembler, RegisterSnapshot, u8, u8, u8, u8, u8, *mut HasInPrototypeChain, usize, usize),
    >,
    __t: *mut TupleMaglevAssemblerRegisterRegister_2,
    p3: integer_sequence_10<usize>,
) {
    __invoke_register_snapshot_register_register(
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
pub unsafe fn __apply_tuple_impl_4(
    __f: Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, MapCompare, *mut CheckMapsWithMigrationAndDeopt)>,
    __t: *mut tuple_4<*mut MaglevAssembler, RegisterSnapshot, MapCompare, *mut CheckMapsWithMigrationAndDeopt>,
    p3: integer_sequence_4<usize>,
) {
    __invoke_register_snapshot_maglev_assembler(
        __f,
        *get_0_tuple::<*mut MaglevAssembler, RegisterSnapshot, MapCompare, *mut CheckMapsWithMigrationAndDeopt>(__t),
        *get_1_tuple::<*mut MaglevAssembler, RegisterSnapshot, MapCompare, *mut CheckMapsWithMigrationAndDeopt>(__t),
        get_2_tuple::<*mut MaglevAssembler, RegisterSnapshot, MapCompare, *mut CheckMapsWithMigrationAndDeopt>(__t),
        *get_3_tuple::<*mut MaglevAssembler, RegisterSnapshot, MapCompare, *mut CheckMapsWithMigrationAndDeopt>(__t),
    );
}

#[inline]
pub unsafe fn __apply_tuple_impl_5(
    __f: Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, usize, MapCompare, *mut CheckMapsWithMigration)>,
    __t: *mut TupleMaglevAssemblerCheckMapsWithMigration,
    p3: integer_sequence_5<usize>,
) {
    __invoke_register_snapshot_fn(
        __f,
        *get_0_4::<*mut MaglevAssembler, RegisterSnapshot, ZoneLabelRef, MapCompare, *mut CheckMapsWithMigration>(__t),
        *get_1_4::<*mut MaglevAssembler, RegisterSnapshot, ZoneLabelRef, MapCompare, *mut CheckMapsWithMigration>(__t),
        *get_2_3::<*mut MaglevAssembler, RegisterSnapshot, ZoneLabelRef, MapCompare, *mut CheckMapsWithMigration>(__t),
        get_3::<*mut MaglevAssembler, RegisterSnapshot, ZoneLabelRef, MapCompare, *mut CheckMapsWithMigration>(__t),
        *get_4::<*mut MaglevAssembler, RegisterSnapshot, ZoneLabelRef, MapCompare, *mut CheckMapsWithMigration>(__t),
    );
}

#[inline]
pub unsafe fn apply_deref_closure(
    __f: *mut DerefClosureBlock,
    __t: *const TupleBlockTreeConstIterator,
) -> tuple_2_3<*const *const Block, *mut *mut Block> {
    __apply_tuple_impl_2_deref_closure(__f, __t, rt::zeroed!(integer_sequence_2<usize>))
}

#[inline]
pub unsafe fn apply_hash_node_closure_i32(
    __f: *mut HashNodeClosure<CheckValueEqualsInt32>,
    __t: *mut TupleI32DeoptimizeReason,
) -> usize {
    __apply_tuple_impl_2_hash_node_closure(__f, __t, rt::zeroed!(integer_sequence_2<usize>))
}

#[inline]
pub unsafe fn apply_hash_node_closure_name_ref(
    __f: *mut HashNodeClosure<ThrowReferenceErrorIfTdzHole>,
    __t: *mut TupleNameRef,
) -> usize {
    __apply_tuple_impl_0_hash_node_closure(__f, __t, rt::zeroed!(integer_sequence_1))
}

#[inline]
pub unsafe fn apply_try_cse_closure(
    __f: *mut TryCSEClosure<NewConsString, array<*mut ValueNode, 3>>,
    __t: tuple_0,
) -> *mut NewConsString {
    __apply_tuple_impl_try_cse_closure(__f, __t, rt::zeroed!(integer_sequence_0<usize>))
}

#[inline]
pub unsafe fn apply_try_cse_closure_2(
    __f: *mut TryCSEClosure<Float64ToSilencedFloat64>,
    __t: tuple_0,
) -> *mut Float64ToSilencedFloat64 {
    __apply_tuple_impl_try_cse_closure_2(__f, __t, rt::zeroed!(integer_sequence_0<usize>))
}

#[inline]
pub unsafe fn apply_for_each_operand_closure(
    __f: *mut ForEachOperandClosure<ForEachOperandOfTypeClosure<{ Bytecode::PushBacktrack as u8 }>>,
    __t: *const TupleBytecodeOperandNamesOperand_2<integral_constant<BytecodeOperandNamesOperandPushBacktrack>>,
) {
    __apply_tuple_impl_0_for_each_operand_closure(__f, __t, rt::zeroed!(integer_sequence_1));
}

#[inline]
pub unsafe fn apply_get_argument_values_as_tuple_closure(
    ret: *mut TupleLabelU8,
    __f: *mut GetArgumentValuesAsTupleClosure<BytecodeOperandsCheckBitInTable>,
    __t: *const TupleBytecodeOperandNamesOperandIntegralConstant<
        integral_constant<BytecodeOperandNamesOperandCheckBitInTable>,
        integral_constant<BytecodeOperandNamesOperandCheckBitInTable>,
    >,
) {
    __apply_tuple_impl_2_get_argument_values_as_tuple_closure(ret, __f, __t, rt::zeroed!(integer_sequence_2<usize>));
}

#[inline]
pub unsafe fn apply_get_argument_values_as_tuple_closure_2(
    ret: *mut TupleI16I32U8,
    __f: *mut GetArgumentValuesAsTupleClosure<BytecodeOperandsSkipUntilBitInTable>,
    __t: *const TupleBytecodeOperandNamesOperandBytecodeOperandNamesOperandTable,
) {
    __apply_tuple_impl_6(ret, __f, __t, rt::zeroed!(integer_sequence_6));
}

#[inline]
pub unsafe fn apply_get_argument_values_as_tuple_closure_3(
    ret: *mut TupleI16U8,
    __f: *mut GetArgumentValuesAsTupleClosure<BytecodeOperandsSkipUntilGtOrNotBitInTable>,
    __t: *const TupleBytecodeOperandNamesOperandCpOffsetTable,
) {
    __apply_tuple_impl_7(ret, __f, __t, rt::zeroed!(integer_sequence_7<usize>));
}

#[inline]
pub unsafe fn apply_get_argument_values_as_tuple_closure_4(
    ret: *mut TupleI32_2<i16, ZoneVector<u8>, *mut Label>,
    __f: *mut GetArgumentValuesAsTupleClosure<BytecodeOperandsSkipUntilOneOfMasked3>,
    __t: *const TupleBytecodeOperandNamesOperandBytecodeOperandNamesOperandIntegralConstantIntegralConstant,
) {
    __apply_tuple_impl_20(ret, __f, __t, rt::zeroed!(integer_sequence_20));
}

#[inline]
pub unsafe fn apply_fn(
    __f: Option<
        unsafe fn(*mut MaglevAssembler, RegisterSnapshot, u8, u8, u8, u8, u8, *mut HasInPrototypeChain, usize, usize),
    >,
    __t: *mut TupleMaglevAssemblerRegisterRegister_2,
) {
    __apply_tuple_impl_10(__f, __t, rt::zeroed!(integer_sequence_10<usize>));
}

#[inline]
pub unsafe fn apply_fn_2(
    __f: Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, MapCompare, *mut CheckMapsWithMigrationAndDeopt)>,
    __t: *mut tuple_4<*mut MaglevAssembler, RegisterSnapshot, MapCompare, *mut CheckMapsWithMigrationAndDeopt>,
) {
    __apply_tuple_impl_4(__f, __t, rt::zeroed!(integer_sequence_4<usize>));
}

#[inline]
pub unsafe fn apply_fn_3(
    __f: Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, usize, MapCompare, *mut CheckMapsWithMigration)>,
    __t: *mut TupleMaglevAssemblerCheckMapsWithMigration,
) {
    __apply_tuple_impl_5(__f, __t, rt::zeroed!(integer_sequence_5<usize>));
}

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/src/copies/lib/tuple.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
