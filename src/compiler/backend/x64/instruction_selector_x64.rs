// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/backend/x64/instruction-selector-x64.cc

use crate::copies::src::base::overflowing_math::negate_with_wraparound;
use crate::include::v8_internal::{HEAP_OBJECT_TAG, is64};
use crate::lib::iterator;
use crate::lib::algorithm::{all_of_u32, copy_n};
use crate::lib::array::array;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{begin, end};
use crate::lib::optional::{NULLOPT, optional_2, optional_3};
use crate::lib::utility::swap_mut;
use crate::src::base::bit_field::{
    AccessModeField, AddressingModeField, AtomicWidthField, BIT_FIELD_SHIFT_23, BIT_FIELD_SHIFT_29, BitField,
    LaneSizeField, RecordWriteModeField, VectorLengthField,
};
use crate::src::base::bits::signed_add_overflow32;
use crate::src::base::bounds::is_in_range;
use crate::src::base::enum_set::EnumSet;
use crate::src::base::iterator::reversed;
use crate::src::base::logging::{check, check_eq, unimplemented, unreachable, v8_fatal};
use crate::src::base::macros::arraysize;
use crate::src::base::small_vector::SmallVector;
use crate::src::base::strong_alias::SharedFlag;
use crate::src::codegen::atomic_memory_order::{AtomicMemoryOrder, atomic_memory_order};
use crate::src::codegen::cpu_features::{CpuFeature, CpuFeatures};
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::linkage_location::LinkageLocation;
use crate::src::codegen::machine_type::{
    MachineRepresentation, MachineSemantic, MachineType, can_be_tagged_or_compressed_pointer, element_size_log2_of,
    is_any_compressed, is_any_tagged,
};
use crate::src::codegen::macro_assembler_base::MacroAssemblerBase;
use crate::src::codegen::register::should_pad_arguments;
use crate::src::codegen::x64::assembler_x64::{RoundingMode, use_apx_cmovcc, use_avx10_1};
use crate::src::codegen::x64::register_x64::{RAX, RCX, RDX, XMM0, XMM1};
use crate::src::common::globals::{
    BITS_PER_BYTE, INT32_SIZE, SIMD128_SIZE, SIMD256_SIZE, SYSTEM_POINTER_SIZE, SYSTEM_POINTER_SIZE_LOG2,
};
use crate::src::compiler::backend::instruction::{Constant, ImmediateOperand, ImmediateType, InstructionOperand};
use crate::src::compiler::backend::instruction_codes::{
    AddressingMode, ArchOpcode, AtomicWidth, FlagsCondition, LaneSize, MemoryAccessMode, RecordWriteMode,
    STACK_POINTER_GREATER_THAN_CONDITION, VectorLength, lane_size_bits, write_barrier_kind_to_record_write_mode,
};
use crate::src::compiler::backend::instruction_selector::{
    EnableSwitchJumpTable, FlagsContinuation, InstructionSelector, PushParameter, SimdShuffleView, StoreView,
};
use crate::src::compiler::backend::instruction_selector_impl::{OperandGenerator, RegisterUseKind, SwitchInfo};
use crate::src::compiler::backend::simd_shuffle::{ShuffleEntry16, SimdShuffle, SimdSwizzle};
use crate::src::compiler::globals::{MemoryAccessKind, StackCheckKind};
use crate::src::compiler::linkage::CallDescriptor;
use crate::src::compiler::machine_operator::{
    AlignmentRequirements, MachineOperatorBuilderFlag, StoreRepresentation, bitor,
};
use crate::src::compiler::node_matchers::DisplacementMode;
use crate::src::compiler::turboshaft::index::{
    Any, AnyOrNone, OpIndex, OptionalOpIndex, OptionalV, Untagged, V, Word, Word32, Word64,
};
use crate::src::compiler::turboshaft::load_store_simplification_reducer::LoadStoreSimplificationConfiguration;
use crate::src::compiler::turboshaft::operation_matcher::{OptionMatch, ValueMatch};
use crate::src::compiler::turboshaft::operations::{
    AbortCSADcheckOp, AtomicRMWOp, BitcastWord32PairToFloat64Op, ChangeOp, ComparisonOp, ComparisonOpKind, ConstantOp,
    ConstantOpKind, FloatBinopOp, FloatUnaryOp, LaneKind, LoadOp, LoadRootRegisterOp, MemoryBarrierOp,
    OPERATION_T_OPCODE, OP_MASK_T_MASK_1095216660735, OP_MASK_T_MASK_18446744069414584575,
    OP_MASK_T_MASK_281470681743615, OP_MASK_T_MASK_72057589742960895, OpMaskT, Opcode, Operation, OperationT,
    OverflowCheckedBinopOp, OverflowCheckedBinopOpKind, ParameterOp, PhiOp, ProjectionOp, SetStackPointerOp, ShiftOp,
    ShiftOpKind, Simd128BinopOp, Simd128BinopOpKind, Simd128ConstantOp, Simd128ExtractLaneOp, Simd128LaneMemoryOp,
    Simd128LoadTransformOp, Simd128LoadTransformOpTransformKind, Simd128ReplaceLaneOp, Simd128ShiftOp,
    Simd128ShiftOpKind, Simd128ShuffleOp, Simd128ShuffleOpKind, Simd128SplatOp, Simd128TernaryOp, Simd128TestOp,
    Simd128UnaryOp, Simd128UnaryOpKind, Simd256BinopOp, Simd256ConstantOp, Simd256Extract128LaneOp,
    Simd256LoadTransformOp, Simd256LoadTransformOpTransformKind, Simd256PermqOp, Simd256ShiftOp, Simd256ShiftOpKind,
    Simd256ShufdOp, Simd256ShufpsOp, Simd256SplatOp, Simd256TernaryOp, Simd256UnaryOp, Simd256UnpackOp,
    Simd256UnpackOpKind, SimdPack128To256Op, StackPointerGreaterThanOp, StackSlotOp, StoreOp, SwitchOp,
    TaggedBitcastOp, TryChangeOp, Word64Add3Op, Word64AddSub128BinopOp, Word64MulWideOp, WordBinopOp, WordBinopOpKind,
    WordUnaryOp,
};
use crate::src::compiler::turboshaft::representations::{
    MemoryRepresentation, RegisterRepresentation, RegisterRepresentationEnum, WordRepresentation, eq,
    eq_memory_representation, ne, ne_memory_representation,
};
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::copies::base::macros::round_down_with_isize_i32;
use crate::src::flags::flags::FlagValues;
use crate::src::handles::handles::Handle_2;
use crate::src::objects::heap_object::HeapObject;
use crate::src::roots::roots::{RootIndex, RootsTable};
use crate::src::utils::utils::is_int32;
use crate::src::zone::zone_containers::ZoneVector;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{
    src::codegen::machine_type::can_be_compressed_pointer, src::codegen::machine_type::is_integral,
    src::common::globals::TAGGED_SIZE, src::compiler::turboshaft::operations::INPUT_COUNT_1,
    src::compiler::turboshaft::operations::INPUT_COUNT_2, src::compiler::turboshaft::operations::INPUT_COUNT_3,
};

// using OpIndex;
// using OptionalOpIndex;

pub unsafe fn is_compressed(selector: Ptr<InstructionSelector>, node: OpIndex) -> bool {
    if !node.valid() {
        return false;
    }
    if selector.is_load(node) {
        let load = selector.load_view(node);
        return load.loaded_rep().IsCompressed();
    } else {
        let phi = selector.try_cast::<PhiOp, { OperationT::<PhiOp>::OPCODE as u8 }>(V::from_op_index(node));
        if !phi.is_null() {
            let phi_rep = phi.rep.machine_representation();
            return matches!(phi_rep, MachineRepresentation::Compressed | MachineRepresentation::CompressedPointer);
        }
    }
    false
}

/// TODO(dmercadier): consider taking a DisplacementMode as input so that we can
/// be more permissive towards min_int.
pub unsafe fn value_fits_into_immediate(value: isize) -> bool {
    // int32_t min will overflow if displacement mode is NegativeDisplacement.
    let immediate_min = (i32::MIN + 1) as isize;
    let immediate_max = i32::MAX as isize;
    const { assert!((i32::MIN + 1) as isize == LoadStoreSimplificationConfiguration::MIN_OFFSET as isize) };
    const { assert!(i32::MAX as isize == LoadStoreSimplificationConfiguration::MAX_OFFSET as isize) };
    immediate_min <= value && value <= immediate_max
}

pub unsafe fn can_be_immediate(selector: Ptr<InstructionSelector>, node: OpIndex) -> bool {
    // TODO(dmercadier): this is not in sync with get_immediate_integer_value, which
    // is surprising because we often use the pattern
    // `if (can_be_immediate()) { get_immediate_integer_value }`. We should make sure
    // that both functions are in sync.
    let op = selector.get(V::from_op_index(node));
    if !op.is::<{ OPERATION_T_OPCODE as u8 }>() {
        return false;
    }
    let constant = (*op).cast::<ConstantOp>();
    match constant.kind {
        ConstantOpKind::CompressedHeapObject => {
            if !true {
                return false;
            }
            // For builtin code we need static roots
            if !selector.isolate().bootstrapper().is_null() && !true {
                return false;
            }
            let roots_table = selector.isolate().roots_table();
            let mut root_index = RootIndex::UndefinedValue;
            let value = constant.handle();
            if roots_table.is_root_handle(value, root_index.p()) {
                return RootsTable::is_read_only(root_index);
            }
            // Any other object is embedded in the instruction with relocation
            // information, like in {MacroAssembler::Move}. Embedded builtins have to
            // load it from the constants table instead.
            !selector.isolate().is_generating_embedded_builtins()
        }
        ConstantOpKind::Word32 => {
            let value = constant.word32() as i32;
            // int32_t min will overflow if displacement mode is
            // NegativeDisplacement.
            value != i32::MIN
        }
        ConstantOpKind::Word64 => {
            let value = constant.word64() as isize;
            value_fits_into_immediate(value)
        }
        ConstantOpKind::Smi => {
            if is64() {
                let value = constant.smi().ptr() as isize;
                value_fits_into_immediate(value)
            } else {
                let value = constant.smi().ptr() as i32;
                // int32_t min will overflow if displacement mode is
                // NegativeDisplacement.
                value != i32::MIN
            }
        }
        ConstantOpKind::Number => constant.number().get_bits() == 0,
        _ => false,
    }
}

pub unsafe fn get_immediate_integer_value(selector: Ptr<InstructionSelector>, node: OpIndex) -> i32 {
    rt::dcheck!(can_be_immediate(selector, node));
    let constant = (*selector.get(V::from_op_index(node))).cast::<ConstantOp>();
    match constant.kind {
        ConstantOpKind::Word32 => constant.word32() as i32,
        ConstantOpKind::Word64 => constant.word64() as i32,
        ConstantOpKind::Smi => constant.smi().ptr() as i32,
        // DCHECK_EQ(constant.number().get_bits(), 0);
        ConstantOpKind::Number => 0,
        _ => unreachable!(),
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScaledIndexMatch {
    pub base: OpIndex,
    pub index: OpIndex,
    pub scale: i32,
}

impl ScaledIndexMatch {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: OpIndex::new(), index: OpIndex::new(), scale: 0 } }
}

pub unsafe fn match_scaled_index(
    selector: Ptr<InstructionSelector>,
    node: OpIndex,
    index: Ptr<OpIndex>,
    scale: Ptr<i32>,
    power_of_two_plus_one: Ptr<bool>,
) -> bool {
    rt::dcheck!(!index.is_null());
    rt::dcheck!(!scale.is_null());
    let match_scale_constant = |op: Ptr<Operation>, scale: Ptr<i32>, plus_one: Ptr<bool>| -> bool {
        let constant = op.try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>();
        if constant.is_null() {
            return false;
        }
        if !matches!(constant.kind, ConstantOpKind::Word32 | ConstantOpKind::Word64) {
            return false;
        }
        let value = constant.integral();
        if !plus_one.is_null() {
            *plus_one.m() = false;
        }
        if value == 1 {
            *scale.m() = 0;
            return true;
        }
        if value == 2 {
            *scale.m() = 1;
            return true;
        }
        if value == 4 {
            *scale.m() = 2;
            return true;
        }
        if value == 8 {
            *scale.m() = 3;
            return true;
        }
        if plus_one.is_null() {
            return false;
        }
        *plus_one.m() = true;
        if value == 3 {
            *scale.m() = 1;
            return true;
        }
        if value == 5 {
            *scale.m() = 2;
            return true;
        }
        if value == 9 {
            *scale.m() = 3;
            return true;
        }
        false
    };
    let op = selector.get(V::from_op_index(node));
    let binop = op.try_cast::<WordBinopOp, { OperationT::<WordBinopOp>::OPCODE as u8 }>();
    if !binop.is_null() {
        if !matches!(binop.kind, WordBinopOpKind::Mul) {
            return false;
        }
        if match_scale_constant(selector.get(V::from_v(binop.right())), scale, power_of_two_plus_one) {
            *index.m() = binop.left().base;
            return true;
        }
        if match_scale_constant(selector.get(V::from_v(binop.left())), scale, power_of_two_plus_one) {
            *index.m() = binop.right().base;
            return true;
        }
        return false;
    } else {
        let shift = op.try_cast::<ShiftOp, { OperationT::<ShiftOp>::OPCODE as u8 }>();
        if !shift.is_null() {
            if !matches!(shift.kind, ShiftOpKind::ShiftLeft) {
                return false;
            }
            let mut scale_value: isize = 0;
            if selector.match_signed_integral_constant(V::from_v_word32_word_with_bits(shift.right()), scale_value.p())
            {
                if scale_value < 0 || scale_value > 3 {
                    return false;
                }
                *index.m() = shift.left::<Word>().base;
                *scale.m() = scale_value as i32;
                if !power_of_two_plus_one.is_null() {
                    *power_of_two_plus_one.m() = false;
                }
                return true;
            }
        }
    }
    false
}

pub unsafe fn try_match_scaled_index(
    selector: Ptr<InstructionSelector>,
    node: OpIndex,
    allow_power_of_two_plus_one: bool,
) -> optional_3<ScaledIndexMatch> {
    let mut match_ = ScaledIndexMatch::new();
    let mut plus_one = false;
    if match_scaled_index(
        selector,
        node,
        match_.index.p(),
        match_.scale.p(),
        if allow_power_of_two_plus_one { plus_one.p() } else { Ptr::null() },
    ) {
        match_.base = if plus_one { match_.index } else { OpIndex::new() };
        return optional_3::from_value(match_);
    }
    optional_3::from_nullopt_t(NULLOPT)
}

pub unsafe fn try_match_scaled_index32(
    selector: Ptr<InstructionSelector>,
    node: OpIndex,
    allow_power_of_two_plus_one: bool,
) -> optional_3<ScaledIndexMatch> {
    try_match_scaled_index(selector, node, allow_power_of_two_plus_one)
}

pub unsafe fn try_match_scaled_index64(
    selector: Ptr<InstructionSelector>,
    node: OpIndex,
    allow_power_of_two_plus_one: bool,
) -> optional_3<ScaledIndexMatch> {
    try_match_scaled_index(selector, node, allow_power_of_two_plus_one)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaseWithScaledIndexAndDisplacementMatch {
    pub base: OpIndex,
    pub index: OpIndex,
    pub scale: i32,
    pub displacement: isize,
    pub displacement_mode: DisplacementMode,
}

impl BaseWithScaledIndexAndDisplacementMatch {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: OpIndex::new(),
            index: OpIndex::new(),
            scale: 0,
            displacement: 0,
            displacement_mode: DisplacementMode::PositiveDisplacement,
        }
    }
}

pub unsafe fn try_match_base_with_scaled_index_and_displacement64(
    selector: Ptr<InstructionSelector>,
    node: OpIndex,
) -> optional_3<BaseWithScaledIndexAndDisplacementMatch> {
    // The BaseWithIndexAndDisplacementMatcher canonicalizes the order of
    // displacements and scale factors that are used as inputs, so instead of
    // enumerating all possible patterns by brute force, checking for node
    // clusters using the following templates in the following order suffices
    // to find all of the interesting cases (S = index * scale, B = base
    // input, D = displacement input):
    //
    // (S + (B + D))
    // (S + (B + B))
    // (S + D)
    // (S + B)
    // ((S + D) + B)
    // ((S + B) + D)
    // ((B + D) + B)
    // ((B + B) + D)
    // (B + D)
    // (B + B)
    let mut result = BaseWithScaledIndexAndDisplacementMatch::new();
    result.displacement_mode = DisplacementMode::PositiveDisplacement;
    let op = selector.get(V::from_op_index(node));
    let load = op.try_cast::<LoadOp, { OperationT::<LoadOp>::OPCODE as u8 }>();
    if !load.is_null() {
        result.base = load.base();
        result.index = load.index().value_or_invalid();
        result.scale = load.element_size_log2 as i32;
        result.displacement = load.offset as isize;
        if load.kind.tagged_base_bit() {
            result.displacement = result.displacement.wrapping_sub(HEAP_OBJECT_TAG as isize);
        }
        return optional_3::from_value_4(result.p());
    } else {
        let store = op.try_cast::<StoreOp, { OperationT::<StoreOp>::OPCODE as u8 }>();
        if !store.is_null() {
            result.base = store.base();
            result.index = store.index().value_or_invalid();
            result.scale = store.element_size_log2 as i32;
            result.displacement = store.offset as isize;
            if store.kind.tagged_base_bit() {
                result.displacement = result.displacement.wrapping_sub(HEAP_OBJECT_TAG as isize);
            }
            return optional_3::from_value_4(result.p());
        } else if op.is::<{ OperationT::<WordBinopOp>::OPCODE as u8 }>() {
            // Nothing to do here, fall into the case below.
        } else {
            let lane_op = op.try_cast::<Simd128LaneMemoryOp, { OperationT::<Simd128LaneMemoryOp>::OPCODE as u8 }>();
            if !lane_op.is_null() {
                result.base = lane_op.base();
                result.index = lane_op.index();
                result.scale = 0;
                result.displacement = 0;
                if lane_op.kind.tagged_base_bit() {
                    result.displacement = result.displacement.wrapping_sub(HEAP_OBJECT_TAG as isize);
                }
                return optional_3::from_value_4(result.p());
            } else {
                let load_transform_128 =
                    op.try_cast::<Simd128LoadTransformOp, { OperationT::<Simd128LoadTransformOp>::OPCODE as u8 }>();
                if !load_transform_128.is_null() {
                    result.base = load_transform_128.base().base;
                    rt::dcheck!(load_transform_128.offset == 0);
                    if can_be_immediate(selector, load_transform_128.index().base) {
                        result.index = OpIndex::new();
                        result.displacement =
                            get_immediate_integer_value(selector, load_transform_128.index().base) as isize;
                    } else {
                        result.index = load_transform_128.index().base;
                        result.displacement = 0;
                    }
                    result.scale = 0;
                    rt::dcheck!(!load_transform_128.load_kind.tagged_base_bit());
                    return optional_3::from_value_4(result.p());
                } else {
                    let load_transform_256 =
                        op.try_cast::<Simd256LoadTransformOp, { OperationT::<Simd256LoadTransformOp>::OPCODE as u8 }>();
                    if !load_transform_256.is_null() {
                        result.base = load_transform_256.base().base;
                        result.index = load_transform_256.index().base;
                        rt::dcheck!(load_transform_256.offset == 0);
                        result.scale = 0;
                        result.displacement = 0;
                        rt::dcheck!(!load_transform_256.load_kind.tagged_base_bit());
                        return optional_3::from_value_4(result.p());
                    } else {
                        return optional_3::from_nullopt_t(NULLOPT);
                    }
                }
            }
        }
    }
    let binop = (*op).cast::<WordBinopOp>();
    let left = binop.left().base;
    let right = binop.right().base;
    try_match_base_with_scaled_index_and_displacement64_for_word_binop(selector, left, right, binop.is_commutative())
}

pub unsafe fn try_match_base_with_scaled_index_and_displacement64_for_word_binop(
    selector: Ptr<InstructionSelector>,
    left: OpIndex,
    right: OpIndex,
    is_commutative: bool,
) -> optional_3<BaseWithScaledIndexAndDisplacementMatch> {
    // In the comments of this function, the following letters have the following
    // meaning:
    //
    //   S: scaled index. That is, "OpIndex * constant" or "OpIndex << constant",
    //      where "constant" is a small power of 2 (1, 2, 4, 8 for the
    //      multiplication, 0, 1, 2 or 3 for the shift). The "constant" is called
    //      "scale" in the BaseWithScaledIndexAndDisplacementMatch struct that is
    //      returned.
    //
    //   B: base. Just a regular OpIndex.
    //
    //   D: displacement. An integral constant.

    // Helper to check (S + ...)
    let match_s_plus = move |left: OpIndex, right: OpIndex| -> optional_3<BaseWithScaledIndexAndDisplacementMatch> {
        let mut result = BaseWithScaledIndexAndDisplacementMatch::new();
        result.displacement_mode = DisplacementMode::PositiveDisplacement;
        // Check (S + ...)
        if match_scaled_index(selector, left, result.index.p(), result.scale.p(), Ptr::null()) {
            result.displacement_mode = DisplacementMode::PositiveDisplacement;
            // Check (S + (... binop ...))
            let right_binop = selector
                .get(V::from_op_index(right))
                .try_cast::<WordBinopOp, { OperationT::<WordBinopOp>::OPCODE as u8 }>();
            if !right_binop.is_null() {
                // Check (S + (B - D))
                if matches!(right_binop.kind, WordBinopOpKind::Sub) {
                    if !selector.match_signed_integral_constant(V::from_v(right_binop.right()), result.displacement.p())
                    {
                        return optional_3::from_nullopt_t(NULLOPT);
                    }
                    result.base = right_binop.left().base;
                    result.displacement_mode = DisplacementMode::NegativeDisplacement;
                    return optional_3::from_value_4(result.p());
                }
                // Check (S + (... + ...))
                if matches!(right_binop.kind, WordBinopOpKind::Add) {
                    if selector.match_signed_integral_constant(V::from_v(right_binop.right()), result.displacement.p())
                    {
                        // (S + (B + D))
                        result.base = right_binop.left().base;
                    } else if selector
                        .match_signed_integral_constant(V::from_v(right_binop.left()), result.displacement.p())
                    {
                        // (S + (D + B))
                        result.base = right_binop.right().base;
                    } else {
                        // Treat it as (S + B)
                        result.base = right;
                        result.displacement = 0;
                    }
                    return optional_3::from_value_4(result.p());
                }
            }
            // Check (S + D)
            if selector.match_signed_integral_constant(V::from_op_index(right), result.displacement.p()) {
                result.base = OpIndex::new();
                return optional_3::from_value_4(result.p());
            }
            // Treat it as (S + B)
            result.base = right;
            result.displacement = 0;
            return optional_3::from_value_4(result.p());
        }
        optional_3::<BaseWithScaledIndexAndDisplacementMatch>::from_nullopt_t(NULLOPT)
    };
    // Helper to check ((S + ...) + ...)
    let match_s_plus_plus = move |left: OpIndex,
                                  right: OpIndex,
                                  left_add_left: OpIndex,
                                  left_add_right: OpIndex|
          -> optional_3<BaseWithScaledIndexAndDisplacementMatch> {
        // DCHECK_EQ(selector->Get(left).Cast<WordBinopOp>().kind, WordBinopOp::Kind::Add);
        let mut result = BaseWithScaledIndexAndDisplacementMatch::new();
        result.displacement_mode = DisplacementMode::PositiveDisplacement;
        if match_scaled_index(selector, left_add_left, result.index.p(), result.scale.p(), Ptr::null()) {
            result.displacement_mode = DisplacementMode::PositiveDisplacement;
            // Check ((S + D) + B)
            if selector.match_signed_integral_constant(V::from_op_index(left_add_right), result.displacement.p()) {
                result.base = right;
                return optional_3::from_value_4(result.p());
            }
            // Check ((S + B) + D)
            if selector.match_signed_integral_constant(V::from_op_index(right), result.displacement.p()) {
                result.base = left_add_right;
                return optional_3::from_value_4(result.p());
            }
            // Treat it as (B + B) and use index as right B.
            result.base = left;
            result.index = right;
            result.scale = 0;
            rt::dcheck!(result.displacement == 0);
            return optional_3::from_value_4(result.p());
        }
        optional_3::<BaseWithScaledIndexAndDisplacementMatch>::from_nullopt_t(NULLOPT)
    };
    // Helper to check ((... + ...) + ...)
    let match_plus_plus = move |left: OpIndex, right: OpIndex| -> optional_3<BaseWithScaledIndexAndDisplacementMatch> {
        let mut result = BaseWithScaledIndexAndDisplacementMatch::new();
        result.displacement_mode = DisplacementMode::PositiveDisplacement;
        // Check ((... + ...) + ...)
        let left_add =
            selector.get(V::from_op_index(left)).try_cast::<WordBinopOp, { OperationT::<WordBinopOp>::OPCODE as u8 }>();
        if !left_add.is_null() && matches!(left_add.kind, WordBinopOpKind::Add) {
            // Check ((S + ...) + ...)
            let mut maybe_res: optional_3<BaseWithScaledIndexAndDisplacementMatch> =
                match_s_plus_plus(left, right, left_add.left().base, left_add.right().base);
            if maybe_res.to_bool_2() {
                return maybe_res;
            }
            // Check ((... + S) + ...)
            maybe_res = match_s_plus_plus(left, right, left_add.right().base, left_add.left().base);
            if maybe_res.to_bool_2() {
                return maybe_res;
            }
        }
        optional_3::<BaseWithScaledIndexAndDisplacementMatch>::from_nullopt_t(NULLOPT)
    };
    // Check (S + ...)
    let mut maybe_res: optional_3<BaseWithScaledIndexAndDisplacementMatch> = match_s_plus(left, right);
    if maybe_res.to_bool_2() {
        return maybe_res;
    }
    if is_commutative {
        // Check (... + S)
        maybe_res = match_s_plus(right, left);
        if maybe_res.to_bool_2() {
            return maybe_res;
        }
    }
    // Check ((... + ...) + ...)
    maybe_res = match_plus_plus(left, right);
    if maybe_res.to_bool_2() {
        return maybe_res;
    }
    if is_commutative {
        // Check (... + (... + ...))
        maybe_res = match_plus_plus(right, left);
        if maybe_res.to_bool_2() {
            return maybe_res;
        }
    }
    let mut result = BaseWithScaledIndexAndDisplacementMatch::new();
    result.displacement_mode = DisplacementMode::PositiveDisplacement;
    // Check (B + D)
    if selector.match_signed_integral_constant(V::from_op_index(right), result.displacement.p()) {
        result.base = left;
        return optional_3::from_value_4(result.p());
    }
    // Treat as (B + B) and use index as left B.
    result.index = left;
    result.base = right;
    optional_3::from_value_4(result.p())
}

pub unsafe fn try_match_base_with_scaled_index_and_displacement32(
    selector: Ptr<InstructionSelector>,
    node: OpIndex,
) -> optional_3<BaseWithScaledIndexAndDisplacementMatch> {
    try_match_base_with_scaled_index_and_displacement64(selector, node)
}

/// Adds X64-specific methods for generating operands.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct X64OperandGenerator {
    pub base: OperandGenerator,
}

rt::derives!(X64OperandGenerator, base: OperandGenerator);

impl X64OperandGenerator {
    #[inline]
    pub unsafe fn new(selector: Ptr<InstructionSelector>) -> Self { Self { base: OperandGenerator::new(selector) } }

    #[inline]
    pub unsafe fn can_be_immediate(&self, node: OpIndex) -> bool { can_be_immediate(self.selector(), node) }

    #[inline]
    pub unsafe fn get_immediate_integer_value(&self, node: OpIndex) -> i32 {
        get_immediate_integer_value(self.selector(), node)
    }

    #[inline]
    pub unsafe fn can_be_memory_operand(&self, opcode: u32, node: OpIndex, input: OpIndex, effect_level: i32) -> bool {
        if !self.selector().is_load_or_load_immutable(input) {
            return false;
        }
        if !self.selector().can_cover(node, input) {
            return false;
        }
        if effect_level != self.selector().get_effect_level(input) {
            return false;
        }
        let rep = self.selector().load_view(input).loaded_rep().representation();
        match ArchOpcode::try_from_raw(opcode) {
            Some(
                ArchOpcode::X64And
                | ArchOpcode::X64Or
                | ArchOpcode::X64Xor
                | ArchOpcode::X64Add
                | ArchOpcode::X64Add64_3
                | ArchOpcode::X64Add128
                | ArchOpcode::X64Sub128
                | ArchOpcode::X64Sub
                | ArchOpcode::X64Push
                | ArchOpcode::X64Cmp
                | ArchOpcode::X64Test
                | ArchOpcode::X64ImulWide
                | ArchOpcode::X64UmulWide,
            ) => {
                // When pointer compression is enabled 64-bit memory operands can't be
                // used for tagged values.
                return matches!(rep, MachineRepresentation::Word64) || (!true && is_any_tagged(rep));
            }
            Some(
                ArchOpcode::X64And32
                | ArchOpcode::X64Or32
                | ArchOpcode::X64Xor32
                | ArchOpcode::X64Add32
                | ArchOpcode::X64Sub32
                | ArchOpcode::X64Cmp32
                | ArchOpcode::X64Test32,
            ) => {
                // When pointer compression is enabled 32-bit memory operands can be
                // used for tagged values.
                return matches!(rep, MachineRepresentation::Word32) || (is_any_tagged(rep) || is_any_compressed(rep));
            }
            Some(ArchOpcode::AVXFloat64Add | ArchOpcode::AVXFloat64Sub | ArchOpcode::AVXFloat64Mul) => {
                // This is currently always true; it's a condition for symmetry with
                // the Float32 case.
                return matches!(rep, MachineRepresentation::Float64);
            }
            Some(ArchOpcode::AVXFloat32Add | ArchOpcode::AVXFloat32Sub | ArchOpcode::AVXFloat32Mul) => {
                // Representation can be different for f16-to-f32 promoting loads.
                return matches!(rep, MachineRepresentation::Float32);
            }
            Some(ArchOpcode::X64Cmp16 | ArchOpcode::X64Test16) => return matches!(rep, MachineRepresentation::Word16),
            Some(ArchOpcode::X64Cmp8 | ArchOpcode::X64Test8) => return matches!(rep, MachineRepresentation::Word8),
            _ => {}
        }
        false
    }

    #[inline]
    pub unsafe fn is_zero_int_constant(self, node: OpIndex) -> bool {
        let op = self.selector().try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(V::from_op_index(node));
        if !op.is_null() {
            match op.kind {
                ConstantOpKind::Word32 => return op.word32() == 0,
                ConstantOpKind::Word64 => return op.word64() == 0,
                _ => {}
            }
        }
        false
    }

    #[inline]
    pub unsafe fn generate_memory_operand_inputs(
        &self,
        index: OptionalOpIndex,
        scale_exponent: i32,
        mut base: OpIndex,
        mut displacement: isize,
        displacement_mode: DisplacementMode,
        inputs: Ptr<InstructionOperand>,
        input_count: Ptr<usize>,
        reg_kind: RegisterUseKind,
    ) -> AddressingMode {
        let base_before_folding = base;
        let mut fold_base_into_displacement = false;
        let mut fold_value: isize = 0;
        if base.valid() && (index.valid() || displacement != 0) {
            if self.can_be_immediate(base) && index.valid() && value_fits_into_immediate(displacement) {
                fold_value = self.get_immediate_integer_value(base) as isize;
                if matches!(displacement_mode, DisplacementMode::NegativeDisplacement) {
                    fold_value = fold_value.wrapping_sub(displacement);
                } else {
                    fold_value = fold_value.wrapping_add(displacement);
                }
                if fold_value == 0 {
                    base = OpIndex::new();
                    displacement = 0;
                } else if value_fits_into_immediate(fold_value) {
                    base = OpIndex::new();
                    fold_base_into_displacement = true;
                }
            } else if self.is_zero_int_constant(base) {
                base = OpIndex::new();
            }
        }
        let mode: AddressingMode;
        if base.valid() {
            *inputs
                .add({
                    let v = *input_count;
                    *input_count.m() = v.wrapping_add(1);
                    v
                })
                .m() = self.use_register_with_unique_reg(base, reg_kind);
            if index.valid() {
                rt::dcheck!(scale_exponent >= 0 && scale_exponent <= 3);
                *inputs
                    .add({
                        let v = *input_count;
                        *input_count.m() = v.wrapping_add(1);
                        v
                    })
                    .m() = self.use_register_with_unique_reg(index.value(), reg_kind);
                if displacement != 0 {
                    *inputs
                        .add({
                            let v = *input_count;
                            *input_count.m() = v.wrapping_add(1);
                            v
                        })
                        .m() =
                        self.use_immediate64(if matches!(displacement_mode, DisplacementMode::NegativeDisplacement) {
                            displacement.wrapping_neg()
                        } else {
                            displacement
                        });
                    mode = *M_RN_I_MODES.p().cast::<AddressingMode>().offset(scale_exponent as isize);
                } else {
                    mode = *M_RN_MODES.p().cast::<AddressingMode>().offset(scale_exponent as isize);
                }
            } else if displacement == 0 {
                mode = AddressingMode::Mode_MR;
            } else {
                *inputs
                    .add({
                        let v = *input_count;
                        *input_count.m() = v.wrapping_add(1);
                        v
                    })
                    .m() =
                    self.use_immediate64(if matches!(displacement_mode, DisplacementMode::NegativeDisplacement) {
                        displacement.wrapping_neg()
                    } else {
                        displacement
                    });
                mode = AddressingMode::Mode_MRI;
            }
        } else if fold_base_into_displacement {
            rt::dcheck!(!base.valid());
            rt::dcheck!(index.base.valid());
            *inputs
                .add({
                    let v = *input_count;
                    *input_count.m() = v.wrapping_add(1);
                    v
                })
                .m() = self.use_register_with_unique_reg(index.value(), reg_kind);
            *inputs
                .add({
                    let v = *input_count;
                    *input_count.m() = v.wrapping_add(1);
                    v
                })
                .m() = self.use_immediate(fold_value as i32);
            mode = *MN_I_MODES.p().cast::<AddressingMode>().offset(scale_exponent as isize);
        } else if displacement != 0 {
            if !index.valid() {
                // This seems to only occur in (0 + k) cases, but we don't have an
                // addressing mode for a simple constant, so we use the base in a
                // register for Mode_MRI.
                check!(self.is_zero_int_constant(base_before_folding), c"IsZeroIntConstant(base_before_folding)");
                *inputs
                    .add({
                        let v = *input_count;
                        *input_count.m() = v.wrapping_add(1);
                        v
                    })
                    .m() = self.use_register_with_unique_reg(base_before_folding, reg_kind);
                *inputs
                    .add({
                        let v = *input_count;
                        *input_count.m() = v.wrapping_add(1);
                        v
                    })
                    .m() =
                    self.use_immediate64(if matches!(displacement_mode, DisplacementMode::NegativeDisplacement) {
                        displacement.wrapping_neg()
                    } else {
                        displacement
                    });
                mode = AddressingMode::Mode_MRI;
            } else {
                *inputs
                    .add({
                        let v = *input_count;
                        *input_count.m() = v.wrapping_add(1);
                        v
                    })
                    .m() = self.use_register_with_unique_reg(index.value(), reg_kind);
                *inputs
                    .add({
                        let v = *input_count;
                        *input_count.m() = v.wrapping_add(1);
                        v
                    })
                    .m() =
                    self.use_immediate64(if matches!(displacement_mode, DisplacementMode::NegativeDisplacement) {
                        displacement.wrapping_neg()
                    } else {
                        displacement
                    });
                mode = *GENERATE_MEMORY_OPERAND_INPUTS_MN_I_MODES
                    .p()
                    .cast::<AddressingMode>()
                    .offset(scale_exponent as isize);
            }
        } else {
            rt::dcheck!(index.base.valid());
            *inputs
                .add({
                    let v = *input_count;
                    *input_count.m() = v.wrapping_add(1);
                    v
                })
                .m() = self.use_register_with_unique_reg(index.value(), reg_kind);
            mode = *MN_MODES.p().cast::<AddressingMode>().offset(scale_exponent as isize);
            if matches!(mode, AddressingMode::Mode_MR1) {
                // [%r1 + %r1*1] has a smaller encoding than [%r1*2+0]
                *inputs
                    .add({
                        let v = *input_count;
                        *input_count.m() = v.wrapping_add(1);
                        v
                    })
                    .m() = self.use_register_with_unique_reg(index.value(), reg_kind);
            }
        }
        mode
    }
}

pub static M_RN_I_MODES: rt::Const<[AddressingMode; 4]> = rt::Const::new([
    AddressingMode::Mode_MR1I,
    AddressingMode::Mode_MR2I,
    AddressingMode::Mode_MR4I,
    AddressingMode::Mode_MR8I,
]);

pub static M_RN_MODES: rt::Const<[AddressingMode; 4]> = rt::Const::new([
    AddressingMode::Mode_MR1,
    AddressingMode::Mode_MR2,
    AddressingMode::Mode_MR4,
    AddressingMode::Mode_MR8,
]);

pub static MN_I_MODES: rt::Const<[AddressingMode; 4]> = rt::Const::new([
    AddressingMode::Mode_MRI,
    AddressingMode::Mode_M2I,
    AddressingMode::Mode_M4I,
    AddressingMode::Mode_M8I,
]);

pub static GENERATE_MEMORY_OPERAND_INPUTS_MN_I_MODES: rt::Const<[AddressingMode; 4]> = rt::Const::new([
    AddressingMode::Mode_MRI,
    AddressingMode::Mode_M2I,
    AddressingMode::Mode_M4I,
    AddressingMode::Mode_M8I,
]);

pub static MN_MODES: rt::Const<[AddressingMode; 4]> = rt::Const::new([
    AddressingMode::Mode_MR,
    AddressingMode::Mode_MR1,
    AddressingMode::Mode_M4,
    AddressingMode::Mode_M8,
]);

impl X64OperandGenerator {
    #[inline]
    pub unsafe fn get_effective_index_operand(&self, index: OpIndex, mode: Ptr<AddressingMode>) -> InstructionOperand {
        if self.can_be_immediate(index) {
            *mode.m() = AddressingMode::Mode_MRI;
            self.use_immediate_op_index(index)
        } else {
            *mode.m() = AddressingMode::Mode_MR1;
            self.use_unique_register(index)
        }
    }

    #[inline]
    pub unsafe fn can_be_better_left_operand(self, node: OpIndex) -> bool { !self.selector().is_really_live(node) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadStoreView {
    pub base: OpIndex,
    pub index: OptionalOpIndex,
    pub offset: i32,
}

impl LoadStoreView {
    #[inline]
    pub unsafe fn new(op: Ptr<Operation>) -> Self {
        let mut this = Self { base: OpIndex::new(), index: OptionalOpIndex::new(), offset: 0 };
        // DCHECK(op.Is<LoadOp>() || op.Is<StoreOp>());
        let load = op.try_cast::<LoadOp, { OperationT::<LoadOp>::OPCODE as u8 }>();
        if !load.is_null() {
            this.base = load.base();
            this.index = load.index();
            this.offset = load.offset;
        } else {
            // DCHECK(op.Is<StoreOp>());
            let store = (*op).cast::<StoreOp>();
            this.base = store.base();
            this.index = store.index();
            this.offset = store.offset;
        }
        this
    }
}

impl X64OperandGenerator {
    pub unsafe fn get_effective_address_memory_operand(
        &self,
        operand: OpIndex,
        inputs: Ptr<InstructionOperand>,
        input_count: Ptr<usize>,
        reg_kind: RegisterUseKind,
    ) -> AddressingMode {
        let op = self.get(V::from_op_index(operand));
        if op.is::<{ OperationT::<LoadOp>::OPCODE as u8 }>() || op.is::<{ OperationT::<StoreOp>::OPCODE as u8 }>() {
            let load_or_store = LoadStoreView::new(op);
            let mut reference = ExternalReference::new();
            if self.match_external_constant(V::from_op_index(load_or_store.base), reference.p())
                && !load_or_store.index.valid()
            {
                if self.selector().can_address_relative_to_roots_register(reference.p()) {
                    let delta = (load_or_store.offset as isize).wrapping_add(
                        MacroAssemblerBase::root_register_offset_for_external_reference(
                            self.selector().isolate(),
                            reference.p(),
                        ),
                    );
                    if is_int32(delta) {
                        *inputs
                            .add({
                                let v = *input_count;
                                *input_count.m() = v.wrapping_add(1);
                                v
                            })
                            .m() = self.temp_immediate(delta as i32);
                        return AddressingMode::Mode_Root;
                    }
                }
            }
        }
        let m = try_match_base_with_scaled_index_and_displacement64(self.selector(), operand);
        // DCHECK(m.has_value());
        if is_compressed(self.selector(), m.arrow_mut_2().base) {
            // DCHECK(!m->index.valid());
            // DCHECK(m->displacement == 0 || value_fits_into_immediate(m->displacement));
            let mut mode = AddressingMode::Mode_MCR;
            *inputs
                .add({
                    let v = *input_count;
                    *input_count.m() = v.wrapping_add(1);
                    v
                })
                .m() = self.use_register_with_unique_reg(m.arrow_mut_2().base, reg_kind);
            if m.arrow_mut_2().displacement != 0 {
                *inputs
                    .add({
                        let v = *input_count;
                        *input_count.m() = v.wrapping_add(1);
                        v
                    })
                    .m() = if matches!(m.arrow_mut_2().displacement_mode, DisplacementMode::NegativeDisplacement) {
                    self.use_immediate(m.arrow_mut_2().displacement.wrapping_neg() as i32)
                } else {
                    self.use_immediate(m.arrow_mut_2().displacement as i32)
                };
                mode = AddressingMode::Mode_MCRI;
            }
            return mode;
        }
        if m.arrow_mut_2().base.valid()
            && self
                .selector()
                .get(V::from_op_index(m.arrow_mut_2().base))
                .is::<{ OperationT::<LoadRootRegisterOp>::OPCODE as u8 }>()
            && !m.arrow_mut_2().index.valid()
        {
            // DCHECK_EQ(m->scale, 0);
            // DCHECK(value_fits_into_immediate(m->displacement));
            *inputs
                .add({
                    let v = *input_count;
                    *input_count.m() = v.wrapping_add(1);
                    v
                })
                .m() = self.use_immediate(m.arrow_mut_2().displacement as i32);
            AddressingMode::Mode_Root
        } else if value_fits_into_immediate(m.arrow_mut_2().displacement) {
            self.generate_memory_operand_inputs(
                OptionalOpIndex::from_op_index(m.arrow_mut_2().index),
                m.arrow_mut_2().scale,
                m.arrow_mut_2().base,
                m.arrow_mut_2().displacement,
                m.arrow_mut_2().displacement_mode,
                inputs,
                input_count,
                reg_kind,
            )
        } else if !m.arrow_mut_2().base.valid()
            && matches!(m.arrow_mut_2().displacement_mode, DisplacementMode::PositiveDisplacement)
        {
            // The displacement cannot be an immediate, but we can use the
            // displacement as base instead and still benefit from addressing
            // modes for the scale.
            unimplemented!()
        } else {
            // TODO(nicohartmann@): Turn this into a `DCHECK` once we have some
            // coverage.
            check_eq!(m.arrow_mut_2().displacement, 0, c"m->displacement == 0");
            *inputs
                .add({
                    let v = *input_count;
                    *input_count.m() = v.wrapping_add(1);
                    v
                })
                .m() = self.use_register_with_unique_reg(m.arrow_mut_2().base, reg_kind);
            *inputs
                .add({
                    let v = *input_count;
                    *input_count.m() = v.wrapping_add(1);
                    v
                })
                .m() = self.use_register_with_unique_reg(m.arrow_mut_2().index, reg_kind);
            AddressingMode::Mode_MR1
        }
    }
}

pub unsafe fn get_load_opcode_memory_representation(
    loaded_rep: MemoryRepresentation,
    result_rep: RegisterRepresentation,
) -> ArchOpcode {
    // NOTE: The meaning of `loaded_rep` = `MemoryRepresentation::any_tagged()` is
    // we are loading a compressed tagged field, while `result_rep` =
    // `RegisterRepresentation::Tagged()` refers to an uncompressed tagged value.
    match loaded_rep.to_memory_representation_enum() {
        0 => return ArchOpcode::X64Movsxbl,
        1 => return ArchOpcode::X64Movzxbl,
        2 => return ArchOpcode::X64Movsxwl,
        3 => return ArchOpcode::X64Movzxwl,
        4 | 5 => return ArchOpcode::X64Movl,
        6 | 7 => return ArchOpcode::X64Movq,
        8 => return ArchOpcode::X64Movsh,
        9 => return ArchOpcode::X64Movss,
        10 => return ArchOpcode::X64Movsd,
        11 | 12 => {
            if eq(result_rep.base, RegisterRepresentation::compressed().base) {
                return ArchOpcode::X64Movl;
            }
            rt::dcheck!(eq(result_rep.base, RegisterRepresentation::tagged().base));
            return ArchOpcode::X64MovqDecompressTagged;
        }
        13 => {
            if eq(result_rep.base, RegisterRepresentation::compressed().base) {
                return ArchOpcode::X64Movl;
            }
            rt::dcheck!(eq(result_rep.base, RegisterRepresentation::tagged().base));
            return ArchOpcode::X64MovqDecompressTaggedSigned;
        }
        // DCHECK_EQ(result_rep, RegisterRepresentation::Tagged());
        14 | 15 | 16 => return ArchOpcode::X64Movq,
        17 => {
            check!(true, c"V8_ENABLE_SANDBOX_BOOL");
            return ArchOpcode::X64MovqDecompressProtected;
        }
        18 => {
            // Only load_trusted_pointer uses this representation.
            unreachable!();
        }
        19 => return ArchOpcode::X64MovqDecodeSandboxedPointer,
        // DCHECK_EQ(result_rep, RegisterRepresentation::Simd128());
        // DCHECK_EQ(result_rep, RegisterRepresentation::simd256());
        20 => return ArchOpcode::X64Movdqu,
        21 => return ArchOpcode::X64Movdqu256,
        _ => {}
    }
    unreachable!()
}

pub unsafe fn get_load_opcode(load_rep: MachineType) -> ArchOpcode {
    let mut opcode = ArchOpcode::ArchTailCallCodeObject;
    match load_rep.representation() {
        MachineRepresentation::Float16 => {
            opcode = ArchOpcode::X64Movsh;
        }
        MachineRepresentation::Float32 => {
            opcode = ArchOpcode::X64Movss;
        }
        MachineRepresentation::Float64 => {
            opcode = ArchOpcode::X64Movsd;
        }
        // Fall through.
        MachineRepresentation::Bit | MachineRepresentation::Word8 => {
            opcode = if load_rep.IsSigned() { ArchOpcode::X64Movsxbl } else { ArchOpcode::X64Movzxbl };
        }
        MachineRepresentation::Word16 => {
            opcode = if load_rep.IsSigned() { ArchOpcode::X64Movsxwl } else { ArchOpcode::X64Movzxwl };
        }
        MachineRepresentation::Word32 => {
            opcode = ArchOpcode::X64Movl;
        }
        // Fall through.
        MachineRepresentation::CompressedPointer | MachineRepresentation::Compressed => {
            opcode = ArchOpcode::X64Movl;
        }
        MachineRepresentation::TaggedSigned => {
            opcode = ArchOpcode::X64MovqDecompressTaggedSigned;
        }
        MachineRepresentation::TaggedPointer | MachineRepresentation::Tagged => {
            opcode = ArchOpcode::X64MovqDecompressTagged;
        }
        MachineRepresentation::Word64 => {
            opcode = ArchOpcode::X64Movq;
        }
        MachineRepresentation::ProtectedPointer => {
            check!(true, c"V8_ENABLE_SANDBOX_BOOL");
            opcode = ArchOpcode::X64MovqDecompressProtected;
        }
        MachineRepresentation::SandboxedPointer => {
            opcode = ArchOpcode::X64MovqDecodeSandboxedPointer;
        }
        MachineRepresentation::Simd128 => {
            opcode = ArchOpcode::X64Movdqu;
        }
        // Fall through.
        MachineRepresentation::Simd256 => {
            opcode = ArchOpcode::X64Movdqu256;
        }
        // Fall through.
        // Fall through.
        // Fall through.
        MachineRepresentation::None
        | MachineRepresentation::MapWord
        | MachineRepresentation::TrustedPointer
        | MachineRepresentation::Float16RawBits => {
            unreachable!();
        }
    }
    opcode
}

pub unsafe fn get_store_opcode(stored_rep: MemoryRepresentation) -> ArchOpcode {
    match stored_rep.to_memory_representation_enum() {
        0 | 1 => return ArchOpcode::X64Movb,
        2 | 3 => return ArchOpcode::X64Movw,
        4 | 5 => return ArchOpcode::X64Movl,
        6 | 7 => return ArchOpcode::X64Movq,
        8 => return ArchOpcode::X64Movsh,
        9 => return ArchOpcode::X64Movss,
        10 => return ArchOpcode::X64Movsd,
        11 | 12 | 13 => return ArchOpcode::X64MovqCompressTagged,
        14 | 15 | 16 => return ArchOpcode::X64Movq,
        17 => {
            // We never store directly to protected pointers from generated code.
            unreachable!();
        }
        18 => return ArchOpcode::X64MovqStoreTrustedPointer,
        19 => return ArchOpcode::X64MovqEncodeSandboxedPointer,
        20 => return ArchOpcode::X64Movdqu,
        21 => return ArchOpcode::X64Movdqu256,
        _ => {}
    }
    unreachable!()
}

pub unsafe fn get_seq_cst_store_opcode(store_rep: StoreRepresentation) -> ArchOpcode {
    match store_rep.representation() {
        MachineRepresentation::Word8 => ArchOpcode::AtomicStoreWord8,
        MachineRepresentation::Word16 => ArchOpcode::AtomicStoreWord16,
        MachineRepresentation::Word32 => ArchOpcode::AtomicStoreWord32,
        MachineRepresentation::Word64 => ArchOpcode::X64Word64AtomicStoreWord64,
        // Fall through.
        // Fall through.
        MachineRepresentation::TaggedSigned | MachineRepresentation::TaggedPointer | MachineRepresentation::Tagged => {
            ArchOpcode::AtomicStoreWord32
        }
        // Fall through.
        MachineRepresentation::CompressedPointer | MachineRepresentation::Compressed => {
            check!(true, c"COMPRESS_POINTERS_BOOL");
            ArchOpcode::AtomicStoreWord32
        }
        _ => unreachable!(),
    }
}

/// Used for pmin/pmax and relaxed min/max.
pub unsafe fn visit_min_or_max<const VEC_LEN: u8>(
    selector: Ptr<InstructionSelector>,
    node: OpIndex,
    opcode: ArchOpcode,
    flip_inputs: bool,
) {
    let g = X64OperandGenerator::new(selector);
    let op = selector.get(V::from_op_index(node));
    // DCHECK_EQ(op.input_count, 2);
    let dst: InstructionOperand =
        if selector.is_supported(CpuFeature::AVX) { g.define_as_register(node) } else { g.define_same_as_first(node) };
    let instr_code = opcode as u32 | VectorLengthField::encode(VectorLength::from_raw(VEC_LEN));
    if flip_inputs {
        // Due to the way minps/minpd work, we want the dst to be same as the second
        // input: b = pmin(a, b) directly maps to minps b a.
        selector.emit_u32_2_instruction_operands(
            instr_code,
            dst,
            g.use_register(op.input(1)),
            g.use_register(op.input(0)),
            0,
            Ptr::null(),
        );
    } else {
        selector.emit_u32_2_instruction_operands(
            instr_code,
            dst,
            g.use_register(op.input(0)),
            g.use_register(op.input(1)),
            0,
            Ptr::null(),
        );
    }
}

impl InstructionSelector {
    pub unsafe fn visit_trace_instruction(&self, node: OpIndex) {
        // Currently not used by Turboshaft.
        unimplemented!()
    }

    pub unsafe fn visit_stack_slot(&self, node: OpIndex) {
        let stack_slot = (*self).cast::<StackSlotOp>(V::from_op_index(node));
        let slot = self.frame.allocate_spill_slot(stack_slot.size, stack_slot.alignment, stack_slot.is_tagged);
        let g = OperandGenerator::new(self.p());
        let mut t = rt::room!(Constant);
        self.emit_u32_instruction_operand(
            ArchOpcode::ArchStackSlot as u32,
            g.define_as_register(node),
            self.sequence()
                .add_immediate({
                    t.construct(slot);
                    t.p()
                })
                .base,
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_abort_csa_dcheck(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let check = (*self).cast::<AbortCSADcheckOp>(V::from_op_index(node));
        rt::dcheck!(INPUT_COUNT_1 == 1);
        self.emit_u32_instruction_operand(
            ArchOpcode::ArchAbortCSADcheck as u32,
            g.no_output(),
            g.use_fixed(check.message().base, RDX),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_load_lane(&self, node: OpIndex) {
        let load = (*self.get(V::from_op_index(node))).cast::<Simd128LaneMemoryOp>();
        let mut opcode: u32 = match load.lane_kind {
            LaneKind::_8 => ArchOpcode::X64Pinsrb as u32,
            LaneKind::_16 => ArchOpcode::X64Pinsrw as u32,
            LaneKind::_32 => ArchOpcode::X64Pinsrd as u32,
            LaneKind::_64 => ArchOpcode::X64Pinsrq as u32,
        };
        let g = X64OperandGenerator::new(self.p());
        let mut outputs: [InstructionOperand; 1] = [g.define_as_register(node)];
        // Input 0 is value node, 1 is lane idx, and get_effective_address_memory_operand
        // uses up to 3 inputs. This ordering is consistent with other operations that
        // use the same opcode.
        rt::local!(inputs, [InstructionOperand; 5]);
        rt::construct_array(inputs.cast::<InstructionOperand>(), rt::len(inputs), |e_1| {
            *e_1.m() = InstructionOperand::new()
        });
        let mut input_count: usize = 0;
        *inputs
            .cast::<InstructionOperand>()
            .add({
                let v = input_count;
                input_count = v.wrapping_add(1);
                v
            })
            .m() = g.use_register(load.value());
        *inputs
            .cast::<InstructionOperand>()
            .add({
                let v = input_count;
                input_count = v.wrapping_add(1);
                v
            })
            .m() = g.use_immediate(load.lane as i32);
        let mode =
            g.get_effective_address_memory_operand(node, inputs.cast(), input_count.p(), RegisterUseKind::UseRegister);
        opcode |= AddressingModeField::encode(mode);
        rt::dcheck!(5 >= input_count);
        // x64 supports unaligned loads.
        rt::dcheck!(!load.kind.maybe_unaligned_bit());
        if load.kind.with_trap_handler() {
            opcode |= AccessModeField::encode(MemoryAccessMode::MemoryAccessTrapping);
        }
        self.emit_u32_usize(opcode, 1, outputs.p().cast(), input_count, inputs.cast(), 0, Ptr::null());
    }

    pub unsafe fn visit_load_transform(&self, node: OpIndex) {
        let op = (*self.get(V::from_op_index(node))).cast::<Simd128LoadTransformOp>();
        let mut opcode = ArchOpcode::ArchTailCallCodeObject;
        match op.transform_kind {
            Simd128LoadTransformOpTransformKind::_8x8S => {
                opcode = ArchOpcode::X64S128Load8x8S;
            }
            Simd128LoadTransformOpTransformKind::_8x8U => {
                opcode = ArchOpcode::X64S128Load8x8U;
            }
            Simd128LoadTransformOpTransformKind::_16x4S => {
                opcode = ArchOpcode::X64S128Load16x4S;
            }
            Simd128LoadTransformOpTransformKind::_16x4U => {
                opcode = ArchOpcode::X64S128Load16x4U;
            }
            Simd128LoadTransformOpTransformKind::_32x2S => {
                opcode = ArchOpcode::X64S128Load32x2S;
            }
            Simd128LoadTransformOpTransformKind::_32x2U => {
                opcode = ArchOpcode::X64S128Load32x2U;
            }
            Simd128LoadTransformOpTransformKind::_8Splat => {
                opcode = ArchOpcode::X64S128Load8Splat;
            }
            Simd128LoadTransformOpTransformKind::_16Splat => {
                opcode = ArchOpcode::X64S128Load16Splat;
            }
            Simd128LoadTransformOpTransformKind::_32Splat => {
                opcode = ArchOpcode::X64S128Load32Splat;
            }
            Simd128LoadTransformOpTransformKind::_64Splat => {
                opcode = ArchOpcode::X64S128Load64Splat;
            }
            Simd128LoadTransformOpTransformKind::_32Zero => {
                opcode = ArchOpcode::X64Movss;
            }
            Simd128LoadTransformOpTransformKind::_64Zero => {
                opcode = ArchOpcode::X64Movsd;
            }
        }
        // x64 supports unaligned loads
        rt::dcheck!(!op.load_kind.maybe_unaligned_bit());
        let mut code = opcode as u32;
        if op.load_kind.with_trap_handler() {
            code |= AccessModeField::encode(MemoryAccessMode::MemoryAccessTrapping);
        }
        self.visit_load_with_value(node, node, code);
    }

    pub unsafe fn visit_s256_const(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        rt::local!(val, [u32; UINT32_IMMEDIATES as usize]);
        let constant = (*self).cast::<Simd256ConstantOp>(V::from_op_index(node));
        rt::memcpy_inline(val.cast::<rt::c_void>(), constant.value.data().cast::<rt::c_void>(), SIMD256_SIZE as usize);
        // If all bytes are zeros or ones, avoid emitting code for generic constants
        let all_zeros = all_of_u32(begin(val), end(val), |v: u32| v == 0);
        // It's should not happen for Turboshaft, IsZero is checked earlier in
        // instruction selector
        rt::dcheck!(!all_zeros);
        let all_ones = all_of_u32(begin(val), end(val), |v: u32| v == u32::MAX);
        let dst = g.define_as_register(node);
        if all_zeros {
            self.emit_u32(
                ArchOpcode::X64SZero as u32 | VectorLengthField::encode(VectorLength::V256),
                dst,
                0,
                Ptr::null(),
            );
        } else if all_ones {
            self.emit_u32(
                ArchOpcode::X64SAllOnes as u32 | VectorLengthField::encode(VectorLength::V256),
                dst,
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_7_instruction_operands(
                ArchOpcode::X64S256Const as u32,
                dst,
                g.use_immediate(val[0] as i32),
                g.use_immediate(val[1] as i32),
                g.use_immediate(val[2] as i32),
                g.use_immediate(val[3] as i32),
                g.use_immediate(val[4] as i32),
                g.use_immediate(val[5] as i32),
                g.use_immediate(val[6] as i32),
                g.use_immediate(val[7] as i32),
                0,
                Ptr::null(),
            );
        }
    }
}

pub const UINT32_IMMEDIATES: i32 = (SIMD256_SIZE as usize / size_of::<u32>()) as i32;

impl InstructionSelector {
    pub unsafe fn visit_s256_zero(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        self.emit_u32(
            ArchOpcode::X64SZero as u32 | VectorLengthField::encode(VectorLength::V256),
            g.define_as_register(node),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_simd256_load_transform(&self, node: OpIndex) {
        let op = (*self.get(V::from_op_index(node))).cast::<Simd256LoadTransformOp>();
        let mut opcode = ArchOpcode::ArchTailCallCodeObject;
        match op.transform_kind {
            Simd256LoadTransformOpTransformKind::_8x16S => {
                opcode = ArchOpcode::X64S256Load8x16S;
            }
            Simd256LoadTransformOpTransformKind::_8x16U => {
                opcode = ArchOpcode::X64S256Load8x16U;
            }
            Simd256LoadTransformOpTransformKind::_8x8U => {
                opcode = ArchOpcode::X64S256Load8x8U;
            }
            Simd256LoadTransformOpTransformKind::_16x8S => {
                opcode = ArchOpcode::X64S256Load16x8S;
            }
            Simd256LoadTransformOpTransformKind::_16x8U => {
                opcode = ArchOpcode::X64S256Load16x8U;
            }
            Simd256LoadTransformOpTransformKind::_32x4S => {
                opcode = ArchOpcode::X64S256Load32x4S;
            }
            Simd256LoadTransformOpTransformKind::_32x4U => {
                opcode = ArchOpcode::X64S256Load32x4U;
            }
            Simd256LoadTransformOpTransformKind::_8Splat => {
                opcode = ArchOpcode::X64S256Load8Splat;
            }
            Simd256LoadTransformOpTransformKind::_16Splat => {
                opcode = ArchOpcode::X64S256Load16Splat;
            }
            Simd256LoadTransformOpTransformKind::_32Splat => {
                opcode = ArchOpcode::X64S256Load32Splat;
            }
            Simd256LoadTransformOpTransformKind::_64Splat => {
                opcode = ArchOpcode::X64S256Load64Splat;
            }
        }
        // x64 supports unaligned loads
        rt::dcheck!(!op.load_kind.maybe_unaligned_bit());
        let mut code = opcode as u32;
        if op.load_kind.with_trap_handler() {
            code |= AccessModeField::encode(MemoryAccessMode::MemoryAccessTrapping);
        }
        self.visit_load_with_value(node, node, code);
    }

    pub unsafe fn visit_f32x8_relaxed_min(&self, node: OpIndex) {
        visit_min_or_max::<{ VectorLength::V256 as u8 }>(self.p(), node, ArchOpcode::X64Minps, false);
    }

    pub unsafe fn visit_f32x8_relaxed_max(&self, node: OpIndex) {
        visit_min_or_max::<{ VectorLength::V256 as u8 }>(self.p(), node, ArchOpcode::X64Maxps, false);
    }

    pub unsafe fn visit_f64x4_relaxed_min(&self, node: OpIndex) {
        visit_min_or_max::<{ VectorLength::V256 as u8 }>(self.p(), node, ArchOpcode::X64Minpd, false);
    }

    pub unsafe fn visit_f64x4_relaxed_max(&self, node: OpIndex) {
        visit_min_or_max::<{ VectorLength::V256 as u8 }>(self.p(), node, ArchOpcode::X64Maxpd, false);
    }

    pub unsafe fn visit_simd256_shufd(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let shufd = (*self.get(V::from_op_index(node))).cast::<Simd256ShufdOp>();
        let mut dst = g.define_as_register(node);
        let src = g.use_unique_register(shufd.input().base);
        let imm = g.use_immediate(shufd.control as i32);
        let mut inputs: [InstructionOperand; 2] = [src, imm];
        self.emit_u32_usize(ArchOpcode::X64Vpshufd as u32, 1, dst.p(), 2, inputs.p().cast(), 0, Ptr::null());
    }

    pub unsafe fn visit_simd256_permq(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let permq = (*self.get(V::from_op_index(node))).cast::<Simd256PermqOp>();
        self.emit_u32_2_instruction_operands(
            ArchOpcode::X64Vpermq as u32,
            g.define_as_register(node),
            g.use_register(permq.input().base),
            g.use_immediate(permq.control as i32),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_simd256_shufps(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let shufps = (*self.get(V::from_op_index(node))).cast::<Simd256ShufpsOp>();
        let mut dst = g.define_as_register(node);
        let src1 = g.use_unique_register(shufps.left().base);
        let src2 = g.use_unique_register(shufps.right().base);
        let imm = g.use_immediate(shufps.control as i32);
        let mut inputs: [InstructionOperand; 3] = [src1, src2, imm];
        self.emit_u32_usize(ArchOpcode::X64Shufps as u32, 1, dst.p(), 3, inputs.p().cast(), 0, Ptr::null());
    }

    pub unsafe fn visit_simd256_unpack(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let unpack = (*self.get(V::from_op_index(node))).cast::<Simd256UnpackOp>();
        let mut dst = g.define_as_register(node);
        let src1 = g.use_unique_register(unpack.left().base);
        let src2 = g.use_unique_register(unpack.right().base);
        let mut inputs: [InstructionOperand; 2] = [src1, src2];
        let mut code = ArchOpcode::ArchTailCallCodeObject;
        match unpack.kind {
            Simd256UnpackOpKind::_32x8High => {
                code = ArchOpcode::X64S32x8UnpackHigh;
            }
            Simd256UnpackOpKind::_32x8Low => {
                code = ArchOpcode::X64S32x8UnpackLow;
            }
        }
        self.emit_u32_usize(code as u32, 1, dst.p(), 2, inputs.p().cast(), 0, Ptr::null());
    }

    pub unsafe fn visit_simd_pack128_to256(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = (*self.get(V::from_op_index(node))).cast::<SimdPack128To256Op>();
        let input0 = op.input(0).base;
        let input1 = op.input(1).base;
        let high_lane_index: i32 = 1;
        let mut dst = g.define_as_register(node);
        let src0 = g.use_unique_register(input0);
        let src1 = g.use_unique_register(input1);
        let imm = g.use_immediate(high_lane_index);
        let mut inputs: [InstructionOperand; 3] = [src0, src1, imm];
        self.emit_u32_usize(ArchOpcode::X64InsertI128 as u32, 1, dst.p(), 3, inputs.p().cast(), 0, Ptr::null());
    }

    /// Visit the load node with a value and opcode to replace with.
    pub unsafe fn visit_load_with_value(&self, node: OpIndex, value: OpIndex, opcode: u32) {
        let g = X64OperandGenerator::new(self.p());
        let temps: Ptr<InstructionOperand> = Ptr::null();
        let temp_count: usize = 0;
        let reg_kind = RegisterUseKind::UseRegister;
        let mut outputs: [InstructionOperand; 1] = [g.define_as_register(node)];
        let mut inputs = rt::room!([InstructionOperand; 3]);
        rt::construct_array(inputs.p().cast::<InstructionOperand>(), rt::len(inputs.p()), |e_1| {
            *e_1.m() = InstructionOperand::new()
        });
        let mut input_count: usize = 0;
        let mode = g.get_effective_address_memory_operand(value, inputs.p().cast(), input_count.p(), reg_kind);
        let mut code = opcode | AddressingModeField::encode(mode);
        if self.is_load(node) {
            let load = self.load_view(node);
            if load.is_trapping() {
                code |= AccessModeField::encode(MemoryAccessMode::MemoryAccessTrapping);
            }
            if load.has_shared_base() {
                code |= <BitField<SharedFlag, 29, 1>>::encode::<{ BIT_FIELD_SHIFT_29 }>(SharedFlag::new(true));
            }
        }
        self.emit_u32_usize(code, 1, outputs.p().cast(), input_count, inputs.p().cast(), temp_count, temps);
    }

    pub unsafe fn visit_load(&self, node: OpIndex) {
        let view = self.load_view(node);
        self.visit_load_with_value(
            node,
            node,
            get_load_opcode_memory_representation(view.ts_loaded_rep(), view.ts_result_rep()) as u32,
        );
    }

    pub unsafe fn visit_trapping_load(&self, node: OpIndex) { self.visit_load(node); }
}

/// Shared routine for Word32/Word64 Atomic Exchange
pub unsafe fn visit_atomic_exchange(
    selector: Ptr<InstructionSelector>,
    node: OpIndex,
    opcode: ArchOpcode,
    width: AtomicWidth,
    access_kind: MemoryAccessKind,
) {
    let atomic_op = (*selector).cast::<AtomicRMWOp>(V::from_op_index(node));
    let g = X64OperandGenerator::new(selector);
    let mut addressing_mode = AddressingMode::Mode_None;
    let mut inputs: [InstructionOperand; 3] = [
        g.use_unique_register(atomic_op.value()),
        g.use_unique_register(atomic_op.base().base),
        g.get_effective_index_operand(atomic_op.index().base, addressing_mode.p()),
    ];
    rt::object!(SmallVector<InstructionOperand, 3>, temps = <SmallVector<InstructionOperand, 3>>::construct());
    if matches!(opcode, ArchOpcode::AtomicExchangeWithWriteBarrier) {
        temps.push_back(g.temp_register());
        temps.push_back(g.temp_register());
        temps.push_back(g.temp_register());
    }
    let mut outputs: [InstructionOperand; 1] = [g.define_same_as_first(node)];
    let mut code = opcode as u32 | AddressingModeField::encode(addressing_mode) | AtomicWidthField::encode(width);
    if matches!(access_kind, MemoryAccessKind::Trapping) {
        code |= AccessModeField::encode(MemoryAccessMode::MemoryAccessTrapping);
    }
    selector.emit_u32_usize(
        code,
        arraysize!(outputs),
        outputs.p().cast(),
        arraysize!(inputs),
        inputs.p().cast(),
        temps.size(),
        temps.data_mut(),
    );
}

pub unsafe fn visit_store_common(selector: Ptr<InstructionSelector>, store: Ptr<StoreView>) {
    let g = X64OperandGenerator::new(selector);
    let base = store.base();
    let index = store.index();
    let mut value = store.value();
    let displacement = store.displacement();
    let element_size_log2 = store.element_size_log2();
    let atomic_order = store.memory_order();
    let acs_kind = store.access_kind();
    let store_rep = store.stored_rep();
    rt::dcheck!(!matches!(store_rep.representation(), MachineRepresentation::MapWord));
    let mut write_barrier_kind = store_rep.write_barrier_kind();
    let is_atomic = store.is_atomic();
    let is_seqcst = atomic_order.to_bool() && *atomic_order.deref_mut() == atomic_memory_order::SEQ_CST;
    if FlagValues::ENABLE_UNCONDITIONAL_WRITE_BARRIERS.to_value()
        && can_be_tagged_or_compressed_pointer(store_rep.representation())
    {
        write_barrier_kind = WriteBarrierKind::FullWriteBarrier;
    }
    let access_mode: MemoryAccessMode = if matches!(acs_kind, MemoryAccessKind::Trapping) {
        MemoryAccessMode::MemoryAccessTrapping
    } else {
        MemoryAccessMode::MemoryAccessDirect
    };
    // DCHECK_IMPLIES(write_barrier_kind == SkippedWriteBarrier, v8_flags.verify_write_barriers);
    if !matches!(write_barrier_kind, WriteBarrierKind::NoWriteBarrier) && !FlagValues::DISABLE_WRITE_BARRIERS.to_value()
    {
        // Uncompressed stores should not happen if we need a write barrier.
        check!(ne_memory_representation(store.ts_stored_rep(), MemoryRepresentation::any_uncompressed_tagged()) && ne_memory_representation(store.ts_stored_rep(), MemoryRepresentation::uncompressed_tagged_pointer()) && ne_memory_representation(store.ts_stored_rep(), MemoryRepresentation::uncompressed_tagged_pointer()), c"(store.ts_stored_rep() != MemoryRepresentation::AnyUncompressedTagged()) && (store.ts_stored_rep() != MemoryRepresentation::UncompressedTaggedPointer()) && (store.ts_stored_rep() != MemoryRepresentation::UncompressedTaggedPointer())");
        let mut addressing_mode = AddressingMode::Mode_None;
        rt::local!(inputs, [InstructionOperand; 5]);
        rt::construct_array(inputs.cast::<InstructionOperand>(), rt::len(inputs), |e_1| {
            *e_1.m() = InstructionOperand::new()
        });
        let mut input_count: usize = 0;
        addressing_mode = g.generate_memory_operand_inputs(
            index,
            element_size_log2 as i32,
            base,
            displacement as isize,
            DisplacementMode::PositiveDisplacement,
            inputs.cast(),
            input_count.p(),
            RegisterUseKind::UseUniqueRegister,
        );
        rt::dcheck!(input_count < 4);
        *inputs
            .cast::<InstructionOperand>()
            .add({
                let v = input_count;
                input_count = v.wrapping_add(1);
                v
            })
            .m() = g.use_unique_register(value);
        let mut temps: [InstructionOperand; 2] = [g.temp_register(), g.temp_register()];
        let mut code: u32;
        if matches!(store_rep.representation(), MachineRepresentation::TrustedPointer) {
            rt::dcheck!(matches!(
                write_barrier_kind,
                WriteBarrierKind::TrustedPointerWriteBarrier | WriteBarrierKind::SkippedWriteBarrier
            ));
            // In this case we need to add the TrustedPointerTag as additional input.
            code = if matches!(write_barrier_kind, WriteBarrierKind::SkippedWriteBarrier) {
                ArchOpcode::ArchStoreTrustedSkippedWriteBarrier
            } else {
                ArchOpcode::ArchStoreTrustedWithWriteBarrier
            } as u32;
            code |= RecordWriteModeField::encode(RecordWriteMode::ValueIsTrustedPointer);
            let tag = store.trusted_pointer_tag();
            *inputs
                .cast::<InstructionOperand>()
                .add({
                    let v = input_count;
                    input_count = v.wrapping_add(1);
                    v
                })
                .m() = g.use_immediate64(tag as isize);
        } else if matches!(write_barrier_kind, WriteBarrierKind::SkippedWriteBarrier) {
            code = if is_atomic {
                ArchOpcode::ArchAtomicStoreSkippedWriteBarrier
            } else {
                ArchOpcode::ArchStoreSkippedWriteBarrier
            } as u32;
            code |= <BitField<bool, 29, 1>>::encode::<{ BIT_FIELD_SHIFT_29 }>(matches!(
                store_rep.representation(),
                MachineRepresentation::TaggedSigned
            ));
        } else {
            code = if is_atomic {
                ArchOpcode::ArchAtomicStoreWithWriteBarrier
            } else {
                ArchOpcode::ArchStoreWithWriteBarrier
            } as u32;
            let record_write_mode = write_barrier_kind_to_record_write_mode(write_barrier_kind);
            code |= RecordWriteModeField::encode(record_write_mode);
        }
        code |= AddressingModeField::encode(addressing_mode);
        code |= AccessModeField::encode(access_mode);
        if atomic_order.has_value() {
            code |= <BitField<AtomicMemoryOrder, 27, 1>>::encode(*atomic_order.deref_mut());
        }
        selector.emit_u32_usize(code, 0, Ptr::null(), input_count, inputs.cast(), arraysize!(temps), temps.p().cast());
    } else {
        let mut temps: Ptr<InstructionOperand> = Ptr::null();
        let temp_count: usize = 0;
        let reg_kind = RegisterUseKind::UseRegister;
        // Release and non-atomic stores emit MOV and sequentially consistent stores
        // emit XCHG.
        // https://www.cl.cam.ac.uk/~pes20/cpp/cpp0xmappings.html

        let mut opcode = ArchOpcode::ArchTailCallCodeObject;
        let mut addressing_mode = AddressingMode::Mode_None;
        let mut inputs = rt::room!([InstructionOperand; 4]);
        rt::construct_array(inputs.p().cast::<InstructionOperand>(), rt::len(inputs.p()), |e_4| {
            *e_4.m() = InstructionOperand::new()
        });
        let mut input_count: usize = 0;
        if is_seqcst {
            // SeqCst stores emit XCHG instead of MOV, so encode the inputs as we
            // would for XCHG. XCHG can't encode the value as an immediate.
            *inputs
                .p()
                .cast::<InstructionOperand>()
                .add({
                    let v = input_count;
                    input_count = v.wrapping_add(1);
                    v
                })
                .m() = g.use_unique_register(value);
            addressing_mode = g.get_effective_address_memory_operand(
                store.to_op_index(),
                inputs.p().cast(),
                input_count.p(),
                RegisterUseKind::UseUniqueRegister,
            );
            opcode = get_seq_cst_store_opcode(store_rep);
        } else {
            if element_size_log2_of(store_rep.representation()) < SYSTEM_POINTER_SIZE_LOG2 {
                let mut value64 = V::<Word64>::new();
                if selector.match_truncate_word64_to_word32(V::from_op_index(value), ValueMatch::new(value64.p())) {
                    value = value64.base;
                }
            }
            addressing_mode = g.get_effective_address_memory_operand(
                store.to_op_index(),
                inputs.p().cast(),
                input_count.p(),
                reg_kind,
            );
            let value_operand: InstructionOperand = if g.can_be_immediate(value) {
                g.use_immediate_op_index(value)
            } else {
                g.use_register_with_unique_reg(value, reg_kind)
            };
            let v = input_count;
            input_count = v.wrapping_add(1);
            *inputs.p().cast::<InstructionOperand>().add(v).m() = value_operand;
            opcode = get_store_opcode(store.ts_stored_rep());
        }
        let mut code =
            opcode as u32 | AddressingModeField::encode(addressing_mode) | AccessModeField::encode(access_mode);
        selector.emit_u32_usize(code, 0, Ptr::null(), input_count, inputs.p().cast(), temp_count, temps);
    }
}

impl InstructionSelector {
    pub unsafe fn visit_store_pair(&self, node: OpIndex) { unreachable!() }

    pub unsafe fn visit_store(&self, node: OpIndex) {
        visit_store_common(self.p(), Ptr::to(&mut self.store_view(node)));
    }

    pub unsafe fn visit_trapping_store(&self, node: OpIndex) {
        visit_store_common(self.p(), Ptr::to(&mut self.store_view(node)));
    }

    /// Architecture supports unaligned access, therefore visit_load is used instead
    pub unsafe fn visit_unaligned_load(&self, node: OpIndex) { unreachable!() }

    /// Architecture supports unaligned access, therefore visit_store is used instead
    pub unsafe fn visit_unaligned_store(&self, node: OpIndex) { unreachable!() }

    pub unsafe fn visit_store_lane(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let store = (*self.get(V::from_op_index(node))).cast::<Simd128LaneMemoryOp>();
        let mut opcode: u32 = match store.lane_kind {
            LaneKind::_8 => ArchOpcode::X64Pextrb as u32,
            LaneKind::_16 => ArchOpcode::X64Pextrw as u32,
            LaneKind::_32 => ArchOpcode::X64S128Store32Lane as u32,
            LaneKind::_64 => ArchOpcode::X64S128Store64Lane as u32,
        };
        let mut inputs = rt::room!([InstructionOperand; 4]);
        rt::construct_array(inputs.p().cast::<InstructionOperand>(), rt::len(inputs.p()), |e_1| {
            *e_1.m() = InstructionOperand::new()
        });
        let mut input_count: usize = 0;
        let addressing_mode = g.get_effective_address_memory_operand(
            node,
            inputs.p().cast(),
            input_count.p(),
            RegisterUseKind::UseRegister,
        );
        opcode |= AddressingModeField::encode(addressing_mode);
        if store.kind.with_trap_handler() {
            opcode |= AccessModeField::encode(MemoryAccessMode::MemoryAccessTrapping);
        }
        let value_operand = g.use_register(store.value());
        let v = input_count;
        input_count = v.wrapping_add(1);
        *inputs.p().cast::<InstructionOperand>().add(v).m() = value_operand;
        *inputs
            .p()
            .cast::<InstructionOperand>()
            .add({
                let v_2 = input_count;
                input_count = v_2.wrapping_add(1);
                v_2
            })
            .m() = g.use_immediate(store.lane as i32);
        rt::dcheck!(4 >= input_count);
        self.emit_u32_usize(opcode, 0, Ptr::null(), input_count, inputs.p().cast(), 0, Ptr::null());
    }
}

/// An addition or a subtraction overwrites {left} with its output. If only the
/// frame state needs {left} after it, then the deoptimization exit can undo the
/// operation (see `OutOfLineRestoreInput`), and no copy has to be kept. It needs
/// the other input for that, which mustn't be {left} itself or in memory.
pub unsafe fn try_restore_input(
    selector: Ptr<InstructionSelector>,
    opcode: u32,
    left: OpIndex,
    cont: Ptr<FlagsContinuation>,
) {
    if !cont.is_deoptimize() || !matches!(cont.condition(), FlagsCondition::Overflow) {
        return;
    }
    if selector.is_really_live(left) {
        return;
    }
    let rep = *selector.get(V::from_op_index(left)).outputs_rep().index(0);
    match ArchOpcode::try_from_raw(opcode) {
        Some(ArchOpcode::X64Add32 | ArchOpcode::X64Sub32) => {
            if ne(rep.base, RegisterRepresentation::word32().base) {
                return;
            }
        }
        Some(ArchOpcode::X64Add | ArchOpcode::X64Sub) => {
            if ne(rep.base, RegisterRepresentation::word64().base) {
                return;
            }
        }
        _ => return,
    }
    cont.set_restored_input(left);
}

/// Shared routine for multiple binary operations.
pub unsafe fn visit_binop_with_cont(
    selector: Ptr<InstructionSelector>,
    node: OpIndex,
    mut opcode: u32,
    cont: Ptr<FlagsContinuation>,
) {
    let g = X64OperandGenerator::new(selector);
    let binop = selector.get(V::from_op_index(node));
    rt::dcheck!(binop.input_count == 2);
    let mut left = binop.input(0);
    let mut right = binop.input(1);
    if selector.is_commutative(node) {
        if selector.is::<{ OPERATION_T_OPCODE as u8 }>(V::from_op_index(left))
            && !selector.is::<{ OPERATION_T_OPCODE as u8 }>(V::from_op_index(right))
        {
            swap_mut(left.p(), right.p());
        }
    }
    rt::local!(inputs, [InstructionOperand; 8]);
    rt::construct_array(inputs.cast::<InstructionOperand>(), rt::len(inputs), |e_1| {
        *e_1.m() = InstructionOperand::new()
    });
    let mut input_count: usize = 0;
    let mut outputs = rt::room!([InstructionOperand; 1]);
    rt::construct_array(outputs.p().cast::<InstructionOperand>(), rt::len(outputs.p()), |e_2| {
        *e_2.m() = InstructionOperand::new()
    });
    let mut output_count: usize = 0;
    // TODO(turbofan): match complex addressing modes.
    if left.eq(right) {
        // If both inputs refer to the same operand, enforce allocating a register
        // for both of them to ensure that we don't end up generating code like
        // this:
        //
        //   mov rax, [rbp-0x10]
        //   add rax, [rbp-0x10]
        //   jo label
        let input = g.use_register(left);
        let v = input_count;
        input_count = v.wrapping_add(1);
        *inputs.cast::<InstructionOperand>().add(v).m() = input;
        let v_2 = input_count;
        input_count = v_2.wrapping_add(1);
        *inputs.cast::<InstructionOperand>().add(v_2).m() = input;
    } else if g.can_be_immediate(right) {
        try_restore_input(selector, opcode, left, cont);
        *inputs
            .cast::<InstructionOperand>()
            .add({
                let v = input_count;
                input_count = v.wrapping_add(1);
                v
            })
            .m() = g.use_register(left);
        *inputs
            .cast::<InstructionOperand>()
            .add({
                let v = input_count;
                input_count = v.wrapping_add(1);
                v
            })
            .m() = g.use_immediate_op_index(right);
    } else {
        let effect_level = selector.get_effect_level_with_cont(node, cont);
        if selector.is_commutative(node)
            && g.can_be_better_left_operand(right)
            && (!g.can_be_better_left_operand(left) || !g.can_be_memory_operand(opcode, node, right, effect_level))
        {
            swap_mut(left.p(), right.p());
        }
        if g.can_be_memory_operand(opcode, node, right, effect_level) {
            *inputs
                .cast::<InstructionOperand>()
                .add({
                    let v = input_count;
                    input_count = v.wrapping_add(1);
                    v
                })
                .m() = g.use_register(left);
            let addressing_mode = g.get_effective_address_memory_operand(
                right,
                inputs.cast(),
                input_count.p(),
                RegisterUseKind::UseRegister,
            );
            opcode |= AddressingModeField::encode(addressing_mode);
        } else {
            try_restore_input(selector, opcode, left, cont);
            *inputs
                .cast::<InstructionOperand>()
                .add({
                    let v = input_count;
                    input_count = v.wrapping_add(1);
                    v
                })
                .m() = g.use_register(left);
            *inputs
                .cast::<InstructionOperand>()
                .add({
                    let v = input_count;
                    input_count = v.wrapping_add(1);
                    v
                })
                .m() = g.use_(right);
        }
    }
    *outputs.p().cast::<InstructionOperand>().add(output_count).m() = g.define_same_as_first(node);
    output_count = output_count.wrapping_add(1);
    rt::dcheck!(0 != input_count);
    rt::dcheck!(1 == output_count);
    rt::dcheck!(rt::len(inputs) >= input_count);
    rt::dcheck!(rt::len(outputs.p()) >= output_count);
    selector.emit_with_continuation_usize(opcode, output_count, outputs.p().cast(), input_count, inputs.cast(), cont);
}

/// Shared routine for multiple binary operations.
pub unsafe fn get_word32_constant(
    selector: Ptr<InstructionSelector>,
    node: OpIndex,
    allow_implicit_int64_truncation: bool,
) -> optional_2<i32> {
    let constant = selector.try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(V::from_op_index(node));
    if !constant.is_null() {
        if matches!(constant.kind, ConstantOpKind::Word32) {
            return optional_2::<i32>::from_value_u32(constant.word32());
        }
        if allow_implicit_int64_truncation && matches!(constant.kind, ConstantOpKind::Word64) {
            return optional_2::from_value(constant.word64() as i32);
        }
    }
    optional_2::from_nullopt_t(NULLOPT)
}

pub unsafe fn visit_binop(selector: Ptr<InstructionSelector>, node: OpIndex, opcode: u32) {
    rt::local!(cont = FlagsContinuation::construct());
    visit_binop_with_cont(selector, node, opcode, cont);
}

impl InstructionSelector {
    pub unsafe fn visit_word32_and(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let mut left = V::<Word32>::new();
        if self.match_word_binop::<32, u32>(
            V::from_op_index(node),
            ValueMatch::<Word32, u32>::new(left.p()),
            ValueMatch::<Word32, u32>::from_u32(0xFF),
            OptionMatch::new(),
            OptionMatch::new(),
        ) {
            if self.is_load(left.base) {
                let load_rep = self.load_view(left.base).loaded_rep();
                if matches!(load_rep.representation(), MachineRepresentation::Word8) && load_rep.IsUnsigned() {
                    self.emit_identity(node);
                    return;
                }
            }
            self.emit_u32_instruction_operand(
                ArchOpcode::X64Movzxbl as u32,
                g.define_as_register(node),
                g.use_(left.base),
                0,
                Ptr::null(),
            );
            return;
        } else if self.match_word_binop::<32, u32>(
            V::from_op_index(node),
            ValueMatch::<Word32, u32>::new(left.p()),
            ValueMatch::<Word32, u32>::from_u32(0xFFFF),
            OptionMatch::new(),
            OptionMatch::new(),
        ) {
            if self.is_load(left.base) {
                let load_rep = self.load_view(left.base).loaded_rep();
                if (matches!(load_rep.representation(), MachineRepresentation::Word16)
                    || matches!(load_rep.representation(), MachineRepresentation::Word8))
                    && load_rep.IsUnsigned()
                {
                    self.emit_identity(node);
                    return;
                }
            }
            self.emit_u32_instruction_operand(
                ArchOpcode::X64Movzxwl as u32,
                g.define_as_register(node),
                g.use_(left.base),
                0,
                Ptr::null(),
            );
            return;
        }
        visit_binop(self.p(), node, ArchOpcode::X64And32 as u32);
    }
}

pub unsafe fn try_get_right_word_constant(selector: Ptr<InstructionSelector>, node: OpIndex) -> optional_2<usize> {
    let binop =
        selector.get(V::from_op_index(node)).try_cast::<WordBinopOp, { OperationT::<WordBinopOp>::OPCODE as u8 }>();
    if !binop.is_null() {
        let mut value: usize = 0;
        if selector.match_unsigned_integral_constant(V::from_v(binop.right()), value.p()) {
            return optional_2::from_value(value);
        }
    }
    optional_2::from_nullopt_t(NULLOPT)
}

impl InstructionSelector {
    pub unsafe fn visit_word64_and(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let constant = try_get_right_word_constant(self.p(), node);
        if constant.to_bool() {
            let left = self.get(V::from_op_index(node)).input(0);
            if *constant.deref_mut() == 0xFF {
                self.emit_u32_instruction_operand(
                    ArchOpcode::X64Movzxbq as u32,
                    g.define_as_register(node),
                    g.use_(left),
                    0,
                    Ptr::null(),
                );
                return;
            } else if *constant.deref_mut() == 0xFFFF {
                self.emit_u32_instruction_operand(
                    ArchOpcode::X64Movzxwq as u32,
                    g.define_as_register(node),
                    g.use_(left),
                    0,
                    Ptr::null(),
                );
                return;
            } else if *constant.deref_mut() == 0xFFFFFFFF {
                self.emit_u32_instruction_operand(
                    ArchOpcode::X64Movl as u32,
                    g.define_as_register(node),
                    g.use_(left),
                    0,
                    Ptr::null(),
                );
                return;
            } else if u32::MIN as usize <= *constant.deref_mut() && *constant.deref_mut() <= u32::MAX as usize {
                self.emit_u32_2_instruction_operands(
                    ArchOpcode::X64And32 as u32,
                    g.define_same_as_first(node),
                    g.use_register(left),
                    g.use_immediate(*constant.deref_mut() as i32),
                    0,
                    Ptr::null(),
                );
                return;
            }
        }
        visit_binop(self.p(), node, ArchOpcode::X64And as u32);
    }

    pub unsafe fn visit_word32_or(&self, node: OpIndex) { visit_binop(self.p(), node, ArchOpcode::X64Or32 as u32); }

    pub unsafe fn visit_word64_or(&self, node: OpIndex) { visit_binop(self.p(), node, ArchOpcode::X64Or as u32); }

    pub unsafe fn visit_word32_xor(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let constant = try_get_right_word_constant(self.p(), node);
        if constant.to_bool() {
            if *constant.deref_mut() == usize::MAX {
                self.emit_u32_instruction_operand(
                    ArchOpcode::X64Not32 as u32,
                    g.define_same_as_first(node),
                    g.use_register(self.get(V::from_op_index(node)).input(0)),
                    0,
                    Ptr::null(),
                );
                return;
            }
        }
        visit_binop(self.p(), node, ArchOpcode::X64Xor32 as u32);
    }

    pub unsafe fn visit_word64_xor(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let constant = try_get_right_word_constant(self.p(), node);
        if constant.to_bool() {
            if *constant.deref_mut() == usize::MAX {
                self.emit_u32_instruction_operand(
                    ArchOpcode::X64Not as u32,
                    g.define_same_as_first(node),
                    g.use_register(self.get(V::from_op_index(node)).input(0)),
                    0,
                    Ptr::null(),
                );
                return;
            }
        }
        visit_binop(self.p(), node, ArchOpcode::X64Xor as u32);
    }

    pub unsafe fn visit_stack_pointer_greater_than_with_cont(&self, node: OpIndex, cont: Ptr<FlagsContinuation>) {
        let op = (*self).cast::<StackPointerGreaterThanOp>(V::from_op_index(node));
        let mut opcode =
            ArchOpcode::ArchStackPointerGreaterThan as u32 | <BitField<StackCheckKind, 23, 2>>::encode(op.kind);
        let effect_level = self.get_effect_level_with_cont(node, cont);
        let g = X64OperandGenerator::new(self.p());
        let value = op.stack_limit().base;
        if g.can_be_memory_operand(ArchOpcode::X64Cmp as u32, node, value, effect_level) {
            rt::dcheck!(self.is_load_or_load_immutable(value));
            // get_effective_address_memory_operand can create at most 3 inputs.
            let mut input_count: usize = 0;
            let mut inputs = rt::room!([InstructionOperand; 3]);
            rt::construct_array(inputs.p().cast::<InstructionOperand>(), rt::len(inputs.p()), |e_1| {
                *e_1.m() = InstructionOperand::new()
            });
            let addressing_mode = g.get_effective_address_memory_operand(
                value,
                inputs.p().cast(),
                input_count.p(),
                RegisterUseKind::UseRegister,
            );
            opcode |= AddressingModeField::encode(addressing_mode);
            // DCHECK_LE(input_count, kMaxInputCount);
            self.emit_with_continuation_usize(opcode, 0, Ptr::null(), input_count, inputs.p().cast(), cont);
        } else {
            self.emit_with_continuation_instruction_operand(opcode, g.use_register(value), cont);
        }
    }
}

/// Shared routine for multiple 32-bit shift operations.
pub unsafe fn visit_word32_shift(selector: Ptr<InstructionSelector>, node: OpIndex, opcode: ArchOpcode) {
    let g = X64OperandGenerator::new(selector);
    let op = (*selector).cast::<ShiftOp>(V::from_op_index(node));
    rt::dcheck!(INPUT_COUNT_2 == 2);
    let mut left = op.left::<Word>();
    let right = op.right();
    let mut left64 = V::<Word64>::new();
    if selector.match_truncate_word64_to_word32(V::from_v(left), ValueMatch::new(left64.p())) {
        left = V::<Word>::from_v_word64_word_with_bits(left64);
    }
    if g.can_be_immediate(right.base) {
        selector.emit_u32_2_instruction_operands(
            opcode as u32,
            g.define_same_as_first(node),
            g.use_register(left.base),
            g.use_immediate_op_index(right.base),
            0,
            Ptr::null(),
        );
    } else {
        selector.emit_u32_2_instruction_operands(
            opcode as u32,
            g.define_same_as_first(node),
            g.use_register(left.base),
            g.use_fixed(right.base, RCX),
            0,
            Ptr::null(),
        );
    }
}

/// Shared routine for multiple 64-bit shift operations.
pub unsafe fn visit_word64_shift(selector: Ptr<InstructionSelector>, node: OpIndex, opcode: ArchOpcode) {
    let g = X64OperandGenerator::new(selector);
    let op = (*selector).cast::<ShiftOp>(V::from_op_index(node));
    rt::dcheck!(INPUT_COUNT_2 == 2);
    let left = op.left::<Word>();
    let right = op.right();
    if g.can_be_immediate(right.base) {
        selector.emit_u32_2_instruction_operands(
            opcode as u32,
            g.define_same_as_first(node),
            g.use_register(left.base),
            g.use_immediate_op_index(right.base),
            0,
            Ptr::null(),
        );
    } else {
        selector.emit_u32_2_instruction_operands(
            opcode as u32,
            g.define_same_as_first(node),
            g.use_register(left.base),
            g.use_fixed(right.base, RCX),
            0,
            Ptr::null(),
        );
    }
}

/// Shared routine for multiple shift operations with continuation.
pub unsafe fn try_visit_word_shift(
    selector: Ptr<InstructionSelector>,
    node: OpIndex,
    bits: i32,
    opcode: ArchOpcode,
    cont: Ptr<FlagsContinuation>,
) -> bool {
    rt::dcheck!(bits == 32 || bits == 64);
    let g = X64OperandGenerator::new(selector);
    let op = (*selector).cast::<ShiftOp>(V::from_op_index(node));
    rt::dcheck!(INPUT_COUNT_2 == 2);
    let left = op.left::<Word>();
    let right = op.right();
    // If the shift count is 0, the flags are not affected.
    if !g.can_be_immediate(right.base) || (g.get_immediate_integer_value(right.base) & bits.wrapping_sub(1)) == 0 {
        return false;
    }
    let mut output = g.define_same_as_first(node);
    let mut inputs = rt::room!([InstructionOperand; 2]);
    rt::construct_array(inputs.p().cast::<InstructionOperand>(), rt::len(inputs.p()), |e_1| {
        *e_1.m() = InstructionOperand::new()
    });
    inputs[0] = g.use_register(left.base);
    inputs[1] = g.use_immediate_op_index(right.base);
    selector.emit_with_continuation_usize(opcode as u32, 1, output.p(), 2, inputs.p().cast(), cont);
    true
}

pub unsafe fn emit_lea(
    selector: Ptr<InstructionSelector>,
    mut opcode: u32,
    result: OpIndex,
    index: OpIndex,
    scale: i32,
    base: OpIndex,
    displacement: isize,
    displacement_mode: DisplacementMode,
) {
    let g = X64OperandGenerator::new(selector);
    let mut inputs = rt::room!([InstructionOperand; 4]);
    rt::construct_array(inputs.p().cast::<InstructionOperand>(), rt::len(inputs.p()), |e_1| {
        *e_1.m() = InstructionOperand::new()
    });
    let mut input_count: usize = 0;
    let mode = g.generate_memory_operand_inputs(
        OptionalOpIndex::from_op_index(index),
        scale,
        base,
        displacement,
        displacement_mode,
        inputs.p().cast(),
        input_count.p(),
        RegisterUseKind::UseRegister,
    );
    rt::dcheck!(0 != input_count);
    rt::dcheck!(rt::len(inputs.p()) >= input_count);
    let mut outputs = rt::room!([InstructionOperand; 1]);
    rt::construct_array(outputs.p().cast::<InstructionOperand>(), rt::len(outputs.p()), |e_2| {
        *e_2.m() = InstructionOperand::new()
    });
    outputs[0] = g.define_as_register(result);
    opcode = AddressingModeField::encode(mode) | opcode;
    selector.emit_u32_usize(opcode, 1, outputs.p().cast(), input_count, inputs.p().cast(), 0, Ptr::null());
}

impl InstructionSelector {
    pub unsafe fn visit_word32_shl(&self, node: OpIndex) {
        let mut plus_one = false;
        let mut index = OpIndex::new();
        let mut scale: i32 = 0;
        if match_scaled_index(self.p(), node, index.p(), scale.p(), plus_one.p()) {
            let base: OpIndex = if plus_one { index } else { OpIndex::new() };
            emit_lea(
                self.p(),
                ArchOpcode::X64Lea32 as u32,
                node,
                index,
                scale,
                base,
                0,
                DisplacementMode::PositiveDisplacement,
            );
            return;
        }
        visit_word32_shift(self.p(), node, ArchOpcode::X64Shl32);
    }

    pub unsafe fn visit_word64_shl(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        // TODO(nicohartmann,dmercadier): Port the Int64ScaleMatcher part of the
        // Turbofan version. This is used in the builtin pipeline.
        let shift = (*self.get(V::from_op_index(node))).cast::<ShiftOp>();
        let left = shift.left::<Word>().base;
        let right = shift.right().base;
        let mut cst: i32 = 0;
        if (self.get(V::from_op_index(left)).is_op_mask_t::<{ OP_MASK_T_MASK_18446744069414584575 }, { OpMaskT::<ChangeOp, 0xffffffff000000ff, 72057636987600973>::VALUE }>() || self.get(V::from_op_index(left)).is_op_mask_t::<{ OP_MASK_T_MASK_18446744069414584575 }, { OpMaskT::<ChangeOp, 0xffffffff000000ff, 72057641282568269>::VALUE }>()) && self.match_integral_word32_constant_i32(V::from_op_index(right), cst.p()) && is_in_range(cst, 32, 63) {
            // There's no need to sign/zero-extend to 64-bit if we shift out the
            // upper 32 bits anyway.
            self.emit_u32_2_instruction_operands(ArchOpcode::X64Shl as u32, g.define_same_as_first(node), g.use_register(self.get(V::from_op_index(left)).input(0)), g.use_immediate_op_index(right), 0, Ptr::null());
            return;
        }
        visit_word64_shift(self.p(), node, ArchOpcode::X64Shl);
    }

    pub unsafe fn visit_word32_shr(&self, node: OpIndex) { visit_word32_shift(self.p(), node, ArchOpcode::X64Shr32); }
}

#[inline]
pub unsafe fn add_displacement_to_addressing_mode(mode: AddressingMode) -> AddressingMode {
    match mode {
        AddressingMode::Mode_MR => AddressingMode::Mode_MRI,
        AddressingMode::Mode_MR1 => AddressingMode::Mode_MR1I,
        AddressingMode::Mode_MR2 => AddressingMode::Mode_MR2I,
        AddressingMode::Mode_MR4 => AddressingMode::Mode_MR4I,
        AddressingMode::Mode_MR8 => AddressingMode::Mode_MR8I,
        AddressingMode::Mode_M1 => AddressingMode::Mode_M1I,
        AddressingMode::Mode_M2 => AddressingMode::Mode_M2I,
        AddressingMode::Mode_M4 => AddressingMode::Mode_M4I,
        AddressingMode::Mode_M8 => AddressingMode::Mode_M8I,
        AddressingMode::Mode_None
        | AddressingMode::Mode_MRI
        | AddressingMode::Mode_MR1I
        | AddressingMode::Mode_MR2I
        | AddressingMode::Mode_MR4I
        | AddressingMode::Mode_MR8I
        | AddressingMode::Mode_M1I
        | AddressingMode::Mode_M2I
        | AddressingMode::Mode_M4I
        | AddressingMode::Mode_M8I
        | AddressingMode::Mode_Root
        | AddressingMode::Mode_MCR
        | AddressingMode::Mode_MCRI => unreachable!(),
    }
}

/// {node} should be a right shift. If its input is a 64-bit Load and {node}
/// shifts it to the right by 32 bits, then this function emits a 32-bit Load of
/// the high bits only (allowing 1. to load fewer bits and 2. to get rid of the
/// shift).
pub unsafe fn try_emit_load_for_load_word64_and_shift_right(
    selector: Ptr<InstructionSelector>,
    node: OpIndex,
    opcode: u32,
) -> bool {
    // DCHECK(selector->Get(node).template Cast<ShiftOp>().is_right_shift());
    let shift = (*selector.get(V::from_op_index(node))).cast::<ShiftOp>();
    let g = X64OperandGenerator::new(selector);
    if selector.can_cover(node, shift.left::<Word>().base)
        && selector.get(V::from_v(shift.left::<Word>())).is::<{ OperationT::<LoadOp>::OPCODE as u8 }>()
        && selector.match_integral_word32_constant_u32(V::from_v_word32_word_with_bits(shift.right()), 32)
    {
        // DCHECK_EQ(selector->get_effect_level(node), selector->get_effect_level(shift.left()));
        // Just load and sign-extend the interesting 4 bytes instead. This happens,
        // for example, when we're loading and untagging SMIs.
        let m = try_match_base_with_scaled_index_and_displacement64(selector, shift.left::<Word>().base);
        if m.base.has_value_2()
            && (m.arrow_mut_2().displacement == 0 || value_fits_into_immediate(m.arrow_mut_2().displacement))
        {
            let temps: Ptr<InstructionOperand> = Ptr::null();
            let temp_count: usize = 0;
            let reg_kind = RegisterUseKind::UseRegister;
            let mut input_count: usize = 0;
            let mut inputs = rt::room!([InstructionOperand; 3]);
            rt::construct_array(inputs.p().cast::<InstructionOperand>(), rt::len(inputs.p()), |e_1| {
                *e_1.m() = InstructionOperand::new()
            });
            let mut mode = g.get_effective_address_memory_operand(
                shift.left::<Word>().base,
                inputs.p().cast(),
                input_count.p(),
                reg_kind,
            );
            if m.arrow_mut_2().displacement == 0 {
                // Make sure that the addressing mode indicates the presence of an
                // immediate displacement. It seems that we never use M1 and M2, but we
                // handle them here anyways.
                mode = add_displacement_to_addressing_mode(mode);
                *inputs
                    .p()
                    .cast::<InstructionOperand>()
                    .add({
                        let v = input_count;
                        input_count = v.wrapping_add(1);
                        v
                    })
                    .m() = ImmediateOperand::new(ImmediateType::INLINE_INT32, 4).base;
            } else {
                // In the case that the base address was zero, the displacement will be
                // in a register and replacing it with an immediate is not allowed. This
                // usually only happens in dead code anyway.
                if !inputs.p().cast::<InstructionOperand>().add(input_count.wrapping_sub(1)).is_immediate() {
                    return false;
                }
                let mut displacement: i32 = 0;
                if signed_add_overflow32(m.arrow_mut_2().displacement as i32, 4, displacement.p())
                    || !value_fits_into_immediate(displacement as isize)
                {
                    return false;
                }
                *inputs.p().cast::<InstructionOperand>().add(input_count.wrapping_sub(1)).m() =
                    ImmediateOperand::new(ImmediateType::INLINE_INT32, displacement).base;
            }
            let mut outputs: [InstructionOperand; 1] = [g.define_as_register(node)];
            let code = opcode | AddressingModeField::encode(mode);
            selector.emit_u32_usize(code, 1, outputs.p().cast(), input_count, inputs.p().cast(), temp_count, temps);
            return true;
        }
    }
    false
}

impl InstructionSelector {
    pub unsafe fn visit_word64_shr(&self, node: OpIndex) {
        if try_emit_load_for_load_word64_and_shift_right(self.p(), node, ArchOpcode::X64Movl as u32) {
            return;
        }
        visit_word64_shift(self.p(), node, ArchOpcode::X64Shr);
    }

    pub unsafe fn visit_word32_sar(&self, node: OpIndex) { visit_word32_shift(self.p(), node, ArchOpcode::X64Sar32); }

    pub unsafe fn visit_word64_sar(&self, node: OpIndex) {
        if try_emit_load_for_load_word64_and_shift_right(self.p(), node, ArchOpcode::X64Movsxlq as u32) {
            return;
        }
        visit_word64_shift(self.p(), node, ArchOpcode::X64Sar);
    }

    pub unsafe fn visit_word32_rol(&self, node: OpIndex) { visit_word32_shift(self.p(), node, ArchOpcode::X64Rol32); }

    pub unsafe fn visit_word64_rol(&self, node: OpIndex) { visit_word64_shift(self.p(), node, ArchOpcode::X64Rol); }

    pub unsafe fn visit_word32_ror(&self, node: OpIndex) { visit_word32_shift(self.p(), node, ArchOpcode::X64Ror32); }

    pub unsafe fn visit_word64_ror(&self, node: OpIndex) { visit_word64_shift(self.p(), node, ArchOpcode::X64Ror); }

    pub unsafe fn visit_word32_reverse_bits(&self, node: OpIndex) { unreachable!() }

    pub unsafe fn visit_word64_reverse_bits(&self, node: OpIndex) { unreachable!() }

    pub unsafe fn visit_word64_reverse_bytes(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = (*self).cast::<WordUnaryOp>(V::from_op_index(node));
        rt::dcheck!(INPUT_COUNT_1 == 1);
        self.emit_u32_instruction_operand(
            ArchOpcode::X64Bswap as u32,
            g.define_same_as_first(node),
            g.use_register(op.input().base),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_word32_reverse_bytes(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = (*self).cast::<WordUnaryOp>(V::from_op_index(node));
        rt::dcheck!(INPUT_COUNT_1 == 1);
        self.emit_u32_instruction_operand(
            ArchOpcode::X64Bswap32 as u32,
            g.define_same_as_first(node),
            g.use_register(op.input().base),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_simd128_reverse_bytes(&self, node: OpIndex) { unreachable!() }

    pub unsafe fn visit_int32_add(&self, node: OpIndex) {
        let add = (*self).cast::<WordBinopOp>(V::from_op_index(node));
        let mut left = add.left().base;
        let mut right = add.right().base;
        // No need to truncate the values before Int32Add.
        let mut left64 = V::<Word64>::new();
        if self.match_truncate_word64_to_word32(V::from_op_index(left), ValueMatch::new(left64.p())) {
            left = left64.base;
        }
        let mut right64 = V::<Word64>::new();
        if self.match_truncate_word64_to_word32(V::from_op_index(right), ValueMatch::new(right64.p())) {
            right = right64.base;
        }
        // DCHECK(LhsIsNotOnlyConstant(this->turboshaft_graph(), left, right));
        // Try to match the Add to a leal pattern
        let m = try_match_base_with_scaled_index_and_displacement64_for_word_binop(self.p(), left, right, true);
        if m.base.has_value_2() {
            if value_fits_into_immediate(m.arrow_mut_2().displacement) {
                emit_lea(
                    self.p(),
                    ArchOpcode::X64Lea32 as u32,
                    node,
                    m.arrow_mut_2().index,
                    m.arrow_mut_2().scale,
                    m.arrow_mut_2().base,
                    m.arrow_mut_2().displacement,
                    m.arrow_mut_2().displacement_mode,
                );
                return;
            }
        }
        // No leal pattern match, use addl
        visit_binop(self.p(), node, ArchOpcode::X64Add32 as u32);
    }

    pub unsafe fn visit_int64_add(&self, node: OpIndex) {
        // Try to match the Add to a leaq pattern
        let match_ = try_match_base_with_scaled_index_and_displacement64(self.p(), node);
        if match_.to_bool_2() {
            if value_fits_into_immediate(match_.arrow_mut_2().displacement) {
                emit_lea(
                    self.p(),
                    ArchOpcode::X64Lea as u32,
                    node,
                    match_.arrow_mut_2().index,
                    match_.arrow_mut_2().scale,
                    match_.arrow_mut_2().base,
                    match_.arrow_mut_2().displacement,
                    match_.arrow_mut_2().displacement_mode,
                );
                return;
            }
        }
        // No leal pattern match, use addq
        visit_binop(self.p(), node, ArchOpcode::X64Add as u32);
    }

    pub unsafe fn visit_int64_add_with_overflow(&self, node: OpIndex) {
        let ovf = self.find_projection(node, 1);
        if ovf.valid() {
            let mut cont = FlagsContinuation::for_set(FlagsCondition::Overflow, ovf.value());
            visit_binop_with_cont(self.p(), node, ArchOpcode::X64Add as u32, cont.p());
            return;
        }
        rt::local!(cont = FlagsContinuation::construct());
        visit_binop_with_cont(self.p(), node, ArchOpcode::X64Add as u32, cont);
    }

    pub unsafe fn visit_int32_sub(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let (left, right) = self.inputs(node).parts();
        if g.can_be_immediate(right.base) {
            let imm = g.get_immediate_integer_value(right.base);
            // This is guaranteed by the InstructionSelectionNormalizationReducer. If
            // this DCHECK fails, it indicates a missed optimization only.
            rt::dcheck!(imm != 0);
            // Omit truncation and turn subtractions of constant values into immediate
            // "leal" instructions by negating the value.
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64Lea32 as u32 | AddressingModeField::encode(AddressingMode::Mode_MRI),
                g.define_as_register(node),
                g.use_register(left.base),
                g.temp_immediate(negate_with_wraparound(imm)),
                0,
                Ptr::null(),
            );
            return;
        }
        if self.match_integral_zero(left) {
            self.emit_u32_instruction_operand(
                ArchOpcode::X64Neg32 as u32,
                g.define_same_as_first(node),
                g.use_register(right.base),
                0,
                Ptr::null(),
            );
            return;
        }
        visit_binop(self.p(), node, ArchOpcode::X64Sub32 as u32);
    }

    pub unsafe fn visit_int64_sub(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let binop = (*self.get(V::from_op_index(node))).cast::<WordBinopOp>();
        rt::dcheck!(matches!(binop.kind, WordBinopOpKind::Sub));
        if self.match_integral_zero(V::from_v(binop.left())) {
            self.emit_u32_instruction_operand(
                ArchOpcode::X64Neg as u32,
                g.define_same_as_first(node),
                g.use_register(binop.right().base),
                0,
                Ptr::null(),
            );
            return;
        }
        let constant = try_get_right_word_constant(self.p(), node);
        if constant.to_bool() {
            let immediate_value = (*constant.deref_mut()).wrapping_neg() as isize;
            // This is guaranteed by the InstructionSelectionNormalizationReducer. If
            // this DCHECK fails, it indicates a missed optimization only.
            rt::dcheck!(immediate_value != 0);
            if value_fits_into_immediate(immediate_value) {
                // Turn subtractions of constant values into immediate "leaq" instructions
                // by negating the value.
                self.emit_u32_2_instruction_operands(
                    ArchOpcode::X64Lea as u32 | AddressingModeField::encode(AddressingMode::Mode_MRI),
                    g.define_as_register(node),
                    g.use_register(binop.left().base),
                    g.temp_immediate(immediate_value as i32),
                    0,
                    Ptr::null(),
                );
                return;
            }
        }
        visit_binop(self.p(), node, ArchOpcode::X64Sub as u32);
    }

    pub unsafe fn visit_int64_sub_with_overflow(&self, node: OpIndex) {
        let ovf = self.find_projection(node, 1);
        if ovf.valid() {
            let mut cont = FlagsContinuation::for_set(FlagsCondition::Overflow, ovf.value());
            visit_binop_with_cont(self.p(), node, ArchOpcode::X64Sub as u32, cont.p());
            return;
        }
        rt::local!(cont = FlagsContinuation::construct());
        visit_binop_with_cont(self.p(), node, ArchOpcode::X64Sub as u32, cont);
    }
}

pub unsafe fn visit_mul(selector: Ptr<InstructionSelector>, node: OpIndex, opcode: ArchOpcode) {
    let g = X64OperandGenerator::new(selector);
    let (mut left, mut right) = selector.inputs(node).parts();
    if g.can_be_immediate(right.base) {
        selector.emit_u32_2_instruction_operands(
            opcode as u32,
            g.define_as_register(node),
            g.use_(left.base),
            g.use_immediate_op_index(right.base),
            0,
            Ptr::null(),
        );
    } else {
        if g.can_be_better_left_operand(right.base) {
            swap_mut(left.p(), right.p());
        }
        selector.emit_u32_2_instruction_operands(
            opcode as u32,
            g.define_same_as_first(node),
            g.use_register(left.base),
            g.use_(right.base),
            0,
            Ptr::null(),
        );
    }
}

pub unsafe fn visit_mul_high(selector: Ptr<InstructionSelector>, node: OpIndex, opcode: ArchOpcode) {
    let g = X64OperandGenerator::new(selector);
    let (mut left, mut right) = selector.inputs(node).parts();
    if selector.is_live(left.base) && !selector.is_live(right.base) {
        swap_mut(left.p(), right.p());
    }
    let mut temps: [InstructionOperand; 1] = [g.temp_register_with_reg(RAX)];
    // TODO(turbofan): We use use_unique_register here to improve register
    // allocation.
    selector.emit_u32_2_instruction_operands(
        opcode as u32,
        g.define_as_fixed(node, RDX),
        g.use_fixed(left.base, RAX),
        g.use_unique_register(right.base),
        arraysize!(temps),
        temps.p().cast(),
    );
}

pub unsafe fn visit_div(selector: Ptr<InstructionSelector>, node: OpIndex, opcode: ArchOpcode) {
    let g = X64OperandGenerator::new(selector);
    let (left, right) = selector.inputs(node).parts();
    let mut temps: [InstructionOperand; 1] = [g.temp_register_with_reg(RDX)];
    selector.emit_u32_2_instruction_operands(
        opcode as u32,
        g.define_as_fixed(node, RAX),
        g.use_fixed(left.base, RAX),
        g.use_unique_register(right.base),
        arraysize!(temps),
        temps.p().cast(),
    );
}

pub unsafe fn visit_mod(selector: Ptr<InstructionSelector>, node: OpIndex, opcode: ArchOpcode) {
    let g = X64OperandGenerator::new(selector);
    let (left, right) = selector.inputs(node).parts();
    let mut temps: [InstructionOperand; 1] = [g.temp_register_with_reg(RAX)];
    selector.emit_u32_2_instruction_operands(
        opcode as u32,
        g.define_as_fixed(node, RDX),
        g.use_fixed(left.base, RAX),
        g.use_unique_register(right.base),
        arraysize!(temps),
        temps.p().cast(),
    );
}

impl InstructionSelector {
    pub unsafe fn visit_int32_mul(&self, node: OpIndex) {
        let m = try_match_scaled_index32(self.p(), node, true);
        if m.to_bool() {
            emit_lea(
                self.p(),
                ArchOpcode::X64Lea32 as u32,
                node,
                m.arrow_mut().index,
                m.arrow_mut().scale,
                m.arrow_mut().base,
                0,
                DisplacementMode::PositiveDisplacement,
            );
            return;
        }
        visit_mul(self.p(), node, ArchOpcode::X64Imul32);
    }

    pub unsafe fn visit_int32_mul_with_overflow(&self, node: OpIndex) {
        let ovf = self.find_projection(node, 1);
        if ovf.valid() {
            let mut cont = FlagsContinuation::for_set(FlagsCondition::Overflow, ovf.value());
            visit_binop_with_cont(self.p(), node, ArchOpcode::X64Imul32 as u32, cont.p());
            return;
        }
        rt::local!(cont = FlagsContinuation::construct());
        visit_binop_with_cont(self.p(), node, ArchOpcode::X64Imul32 as u32, cont);
    }

    pub unsafe fn visit_int64_mul(&self, node: OpIndex) {
        let m = try_match_scaled_index64(self.p(), node, true);
        if m.to_bool() {
            emit_lea(
                self.p(),
                ArchOpcode::X64Lea as u32,
                node,
                m.arrow_mut().index,
                m.arrow_mut().scale,
                m.arrow_mut().base,
                0,
                DisplacementMode::PositiveDisplacement,
            );
            return;
        }
        visit_mul(self.p(), node, ArchOpcode::X64Imul);
    }

    pub unsafe fn visit_int64_mul_with_overflow(&self, node: OpIndex) {
        let ovf = self.find_projection(node, 1);
        if ovf.valid() {
            let mut cont = FlagsContinuation::for_set(FlagsCondition::Overflow, ovf.value());
            visit_binop_with_cont(self.p(), node, ArchOpcode::X64Imul as u32, cont.p());
            return;
        }
        rt::local!(cont = FlagsContinuation::construct());
        visit_binop_with_cont(self.p(), node, ArchOpcode::X64Imul as u32, cont);
    }

    pub unsafe fn visit_int32_mul_high(&self, node: OpIndex) {
        visit_mul_high(self.p(), node, ArchOpcode::X64ImulHigh32);
    }

    pub unsafe fn visit_int64_mul_high(&self, node: OpIndex) {
        // We only need half of the result, but the machine instruction is the same
        // as the wide (128 bit result) version.
        visit_mul_high(self.p(), node, ArchOpcode::X64ImulWide);
    }

    pub unsafe fn visit_word64_mul_wide(&self, node: OpIndex, is_signed: bool) {
        let g = X64OperandGenerator::new(self.p());
        let mut inputs = rt::room!([InstructionOperand; 4]);
        rt::construct_array(inputs.p().cast::<InstructionOperand>(), rt::len(inputs.p()), |e_1| {
            *e_1.m() = InstructionOperand::new()
        });
        let mut input_count: usize = 0;
        let mut outputs = rt::room!([InstructionOperand; 2]);
        rt::construct_array(outputs.p().cast::<InstructionOperand>(), rt::len(outputs.p()), |e_2| {
            *e_2.m() = InstructionOperand::new()
        });
        let mut output_count: usize = 0;
        let mut opcode = if is_signed { ArchOpcode::X64ImulWide } else { ArchOpcode::X64UmulWide } as u32;
        let op = (*self.get(V::from_op_index(node))).cast::<Word64MulWideOp>();
        let lhs = op.left();
        let rhs = op.right();
        *inputs
            .p()
            .cast::<InstructionOperand>()
            .add({
                let v = input_count;
                input_count = v.wrapping_add(1);
                v
            })
            .m() = g.use_fixed(lhs.base, RAX);
        let effect_level = self.get_effect_level(node);
        if g.can_be_memory_operand(opcode, node, rhs.base, effect_level) {
            // TODO(524854780): Fix unsafe splits at instruction start position, then
            // remove the UseUniqueRegister constraint here.
            let addressing_mode = g.get_effective_address_memory_operand(
                rhs.base,
                inputs.p().cast(),
                input_count.p(),
                RegisterUseKind::UseUniqueRegister,
            );
            opcode |= AddressingModeField::encode(addressing_mode);
        } else {
            // TODO(524854780): Fix unsafe splits at instruction start position, then
            // switch to {g.Use(rhs)} here.
            *inputs
                .p()
                .cast::<InstructionOperand>()
                .add({
                    let v = input_count;
                    input_count = v.wrapping_add(1);
                    v
                })
                .m() = g.use_unique(rhs.base);
        }
        rt::dcheck!(rt::len(inputs.p()) >= input_count);
        let mut temps = rt::room!([InstructionOperand; 1]);
        rt::construct_array(temps.p().cast::<InstructionOperand>(), rt::len(temps.p()), |e_5| {
            *e_5.m() = InstructionOperand::new()
        });
        let mut temp_count: usize = 0;
        let out_low = self.find_projection(node, 0);
        *outputs.p().cast::<InstructionOperand>().add(output_count).m() =
            g.define_as_fixed(if out_low.valid() { out_low.value() } else { node }, RAX);
        output_count = output_count.wrapping_add(1);
        let out_high = self.find_projection(node, 1);
        if out_high.valid() && self.is_used(out_high.value()) {
            *outputs.p().cast::<InstructionOperand>().add(output_count).m() = g.define_as_fixed(out_high.value(), RDX);
            output_count = output_count.wrapping_add(1);
        } else {
            *temps.p().cast::<InstructionOperand>().add(temp_count).m() = g.temp_register_with_reg(RDX);
            temp_count = temp_count.wrapping_add(1);
        }
        rt::dcheck!(rt::len(outputs.p()) >= output_count);
        self.emit_u32_usize(
            opcode,
            output_count,
            outputs.p().cast(),
            input_count,
            inputs.p().cast(),
            temp_count,
            temps.p().cast(),
        );
    }
}

pub unsafe fn visit_wide_add_sub(selector: Ptr<InstructionSelector>, node: OpIndex, is_add: bool) {
    let g = X64OperandGenerator::new(selector);
    rt::local!(inputs, [InstructionOperand; 8]);
    rt::construct_array(inputs.cast::<InstructionOperand>(), rt::len(inputs), |e_1| {
        *e_1.m() = InstructionOperand::new()
    });
    let mut input_count: usize = 0;
    let mut outputs = rt::room!([InstructionOperand; 2]);
    rt::construct_array(outputs.p().cast::<InstructionOperand>(), rt::len(outputs.p()), |e_2| {
        *e_2.m() = InstructionOperand::new()
    });
    let mut output_count: usize = 0;
    let op = (*selector.get(V::from_op_index(node))).cast::<Word64AddSub128BinopOp>();
    let left_low = op.left_low();
    let left_high = op.left_high();
    let right_low = op.right_low();
    let right_high = op.right_high();
    // Note: we're about to shuffle the order of operands. The incoming IR node
    // has order a_low, a_high, b_low, b_high; to conveniently support the case
    // where we can fall back to a plain 64-bit operation because {out_high} is
    // unused, we define the codegen op to take its inputs in order a_low, b_low,
    // a_high, b_high.
    let mut opcode = if is_add { ArchOpcode::X64Add128 } else { ArchOpcode::X64Sub128 } as u32;
    let mut opcode_no_high = if is_add { ArchOpcode::X64Add } else { ArchOpcode::X64Sub } as u32;
    // a_low.
    *inputs
        .cast::<InstructionOperand>()
        .add({
            let v = input_count;
            input_count = v.wrapping_add(1);
            v
        })
        .m() = g.use_register(left_low.base);
    // b_low.
    let b_low = right_low;
    let effect_level = selector.get_effect_level(node);
    if g.can_be_immediate(b_low.base) {
        *inputs
            .cast::<InstructionOperand>()
            .add({
                let v = input_count;
                input_count = v.wrapping_add(1);
                v
            })
            .m() = g.use_immediate_op_index(b_low.base);
    } else if g.can_be_memory_operand(opcode, node, b_low.base, effect_level) {
        let addressing_mode = g.get_effective_address_memory_operand(
            b_low.base,
            inputs.cast(),
            input_count.p(),
            RegisterUseKind::UseRegister,
        );
        opcode |= AddressingModeField::encode(addressing_mode);
        opcode_no_high |= AddressingModeField::encode(addressing_mode);
    } else {
        *inputs
            .cast::<InstructionOperand>()
            .add({
                let v = input_count;
                input_count = v.wrapping_add(1);
                v
            })
            .m() = g.use_register(b_low.base);
    }
    let out_low = OptionalV::<Word64>::from_index(selector.find_projection(node, 0));
    *outputs.p().cast::<InstructionOperand>().add(output_count).m() =
        g.define_same_as_first(if out_low.valid() { out_low.value().base } else { node });
    output_count = output_count.wrapping_add(1);
    let out_high = OptionalV::<Word64>::from_index(selector.find_projection(node, 1));
    if !out_high.valid() || !selector.is_used(out_high.value().base) {
        selector.emit_u32_usize(
            opcode_no_high,
            output_count,
            outputs.p().cast(),
            input_count,
            inputs.cast(),
            0,
            Ptr::null(),
        );
        return;
    }
    // a_high.
    let a_high_index = input_count as i32;
    *inputs
        .cast::<InstructionOperand>()
        .add({
            let v = input_count;
            input_count = v.wrapping_add(1);
            v
        })
        .m() = g.use_register(left_high.base);
    // b_high.
    if g.can_be_immediate(right_high.base) {
        *inputs
            .cast::<InstructionOperand>()
            .add({
                let v = input_count;
                input_count = v.wrapping_add(1);
                v
            })
            .m() = g.use_immediate_op_index(right_high.base);
    } else if g.can_be_memory_operand(opcode, node, right_high.base, effect_level) {
        let addressing_mode = g.get_effective_address_memory_operand(
            right_high.base,
            inputs.cast(),
            input_count.p(),
            RegisterUseKind::UseUniqueRegister,
        );
        opcode |= <BitField<i32, 23, 9>>::encode::<{ <BitField<i32, 23, 9>>::MAX }, { BIT_FIELD_SHIFT_23 }>(
            addressing_mode as i32,
        );
    } else {
        *inputs
            .cast::<InstructionOperand>()
            .add({
                let v = input_count;
                input_count = v.wrapping_add(1);
                v
            })
            .m() = g.use_unique_register(right_high.base);
    }
    rt::dcheck!(rt::len(inputs) >= input_count);
    *outputs.p().cast::<InstructionOperand>().add(output_count).m() =
        g.define_same_as_input(out_high.value().base, a_high_index);
    output_count = output_count.wrapping_add(1);
    selector.emit_u32_usize(opcode, output_count, outputs.p().cast(), input_count, inputs.cast(), 0, Ptr::null());
}

impl InstructionSelector {
    pub unsafe fn visit_uint64_add128(&self, node: OpIndex) { visit_wide_add_sub(self.p(), node, true); }

    pub unsafe fn visit_uint64_sub128(&self, node: OpIndex) { visit_wide_add_sub(self.p(), node, false); }

    pub unsafe fn visit_uint64_add3_with_carry(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        rt::local!(inputs, [InstructionOperand; 8]);
        rt::construct_array(inputs.cast::<InstructionOperand>(), rt::len(inputs), |e_1| {
            *e_1.m() = InstructionOperand::new()
        });
        let mut input_count: usize = 0;
        let mut outputs = rt::room!([InstructionOperand; 2]);
        rt::construct_array(outputs.p().cast::<InstructionOperand>(), rt::len(outputs.p()), |e_2| {
            *e_2.m() = InstructionOperand::new()
        });
        let mut output_count: usize = 0;
        let op = (*self.get(V::from_op_index(node))).cast::<Word64Add3Op>();
        let mut opcode = ArchOpcode::X64Add64_3 as u32;
        *inputs
            .cast::<InstructionOperand>()
            .add({
                let v = input_count;
                input_count = v.wrapping_add(1);
                v
            })
            .m() = g.use_register(op.first().base);
        let b = op.second();
        let effect_level = self.get_effect_level(node);
        if g.can_be_immediate(b.base) {
            *inputs
                .cast::<InstructionOperand>()
                .add({
                    let v = input_count;
                    input_count = v.wrapping_add(1);
                    v
                })
                .m() = g.use_immediate_op_index(b.base);
        } else if g.can_be_memory_operand(opcode, node, b.base, effect_level) {
            let addressing_mode = g.get_effective_address_memory_operand(
                b.base,
                inputs.cast(),
                input_count.p(),
                RegisterUseKind::UseUniqueRegister,
            );
            opcode |= AddressingModeField::encode(addressing_mode);
        } else {
            *inputs
                .cast::<InstructionOperand>()
                .add({
                    let v = input_count;
                    input_count = v.wrapping_add(1);
                    v
                })
                .m() = g.use_unique(b.base);
        }
        *inputs
            .cast::<InstructionOperand>()
            .add({
                let v = input_count;
                input_count = v.wrapping_add(1);
                v
            })
            .m() = g.use_unique_register(op.third().base);
        rt::dcheck!(rt::len(inputs) >= input_count);
        let out_low = self.find_projection(node, 0);
        *outputs.p().cast::<InstructionOperand>().add(output_count).m() =
            g.define_same_as_first(if out_low.valid() { out_low.value() } else { node });
        output_count = output_count.wrapping_add(1);
        let out_high = self.find_projection(node, 1);
        if out_high.valid() && self.is_used(out_high.value()) {
            *outputs.p().cast::<InstructionOperand>().add(output_count).m() = g.define_as_register(out_high.value());
            output_count = output_count.wrapping_add(1);
        }
        self.emit_u32_usize(opcode, output_count, outputs.p().cast(), input_count, inputs.cast(), 0, Ptr::null());
    }

    pub unsafe fn visit_int32_div(&self, node: OpIndex) { visit_div(self.p(), node, ArchOpcode::X64Idiv32); }

    pub unsafe fn visit_int64_div(&self, node: OpIndex) { visit_div(self.p(), node, ArchOpcode::X64Idiv); }

    pub unsafe fn visit_uint32_div(&self, node: OpIndex) { visit_div(self.p(), node, ArchOpcode::X64Udiv32); }

    pub unsafe fn visit_uint64_div(&self, node: OpIndex) { visit_div(self.p(), node, ArchOpcode::X64Udiv); }

    pub unsafe fn visit_int32_mod(&self, node: OpIndex) { visit_mod(self.p(), node, ArchOpcode::X64Idiv32); }

    pub unsafe fn visit_int64_mod(&self, node: OpIndex) { visit_mod(self.p(), node, ArchOpcode::X64Idiv); }

    pub unsafe fn visit_uint32_mod(&self, node: OpIndex) { visit_mod(self.p(), node, ArchOpcode::X64Udiv32); }

    pub unsafe fn visit_uint64_mod(&self, node: OpIndex) { visit_mod(self.p(), node, ArchOpcode::X64Udiv); }

    pub unsafe fn visit_uint32_mul_high(&self, node: OpIndex) {
        visit_mul_high(self.p(), node, ArchOpcode::X64UmulHigh32);
    }

    pub unsafe fn visit_uint64_mul_high(&self, node: OpIndex) {
        // We only need half of the result, but the machine instruction is the same
        // as the wide (128 bit result) version.
        visit_mul_high(self.p(), node, ArchOpcode::X64UmulWide);
    }

    /// try_truncate_float32_to_int64 and try_truncate_float64_to_int64 operations attempt
    /// truncation from 32|64-bit float to 64-bit integer by performing roughly the
    /// following steps:
    /// 1. Round the original FP value to zero, store in `rounded`;
    /// 2. Convert the original FP value to integer;
    /// 3. Convert the integer value back to floating point, store in
    /// `converted_back`;
    /// 4. If `rounded` == `converted_back`:
    ///      Set Projection(1) := 1;   -- the value was in range
    ///    Else:
    ///      Set Projection(1) := 0;   -- the value was out of range
    pub unsafe fn visit_try_truncate_float32_to_int64(&self, node: OpIndex) {
        let op = (*self).cast::<TryChangeOp>(V::from_op_index(node));
        rt::dcheck!(INPUT_COUNT_1 == 1);
        let g = X64OperandGenerator::new(self.p());
        let mut inputs: [InstructionOperand; 1] = [g.use_register(op.input().base)];
        let mut outputs = rt::room!([InstructionOperand; 2]);
        rt::construct_array(outputs.p().cast::<InstructionOperand>(), rt::len(outputs.p()), |e_1| {
            *e_1.m() = InstructionOperand::new()
        });
        let mut temps = rt::room!([InstructionOperand; 1]);
        rt::construct_array(temps.p().cast::<InstructionOperand>(), rt::len(temps.p()), |e_2| {
            *e_2.m() = InstructionOperand::new()
        });
        let mut output_count: usize = 0;
        let mut temp_count: usize = 0;
        *outputs.p().cast::<InstructionOperand>().add(output_count).m() = g.define_as_register(node);
        output_count = output_count.wrapping_add(1);
        let success_output = self.find_projection(node, 1);
        if success_output.valid() {
            *outputs.p().cast::<InstructionOperand>().add(output_count).m() =
                g.define_as_register(success_output.value());
            output_count = output_count.wrapping_add(1);
            *temps.p().cast::<InstructionOperand>().add(temp_count).m() = g.temp_simd128_register();
            temp_count = temp_count.wrapping_add(1);
        }
        self.emit_u32_usize(
            ArchOpcode::SSEFloat32ToInt64 as u32,
            output_count,
            outputs.p().cast(),
            1,
            inputs.p().cast(),
            temp_count,
            temps.p().cast(),
        );
    }

    /// TryTruncateFloatNNToUintDD operations attempt truncation from NN-bit
    /// float to DD-bit integer by using ConvertFloatToUintDD macro instructions.
    /// It performs a float-to-int instruction, rounding to zero and tests whether
    /// the result is positive integer (the default, fast case), which means the
    /// value is in range. Then, we set Projection(1) := 1. Else, we perform
    /// additional subtraction, conversion and (in case the value was originally
    /// negative, but still within range) we restore it and set Projection(1) := 1.
    /// In all other cases we set Projection(1) := 0, denoting value out of range.
    pub unsafe fn visit_try_truncate_float64_to_uint32(&self, node: OpIndex) {
        let op = (*self).cast::<TryChangeOp>(V::from_op_index(node));
        rt::dcheck!(INPUT_COUNT_1 == 1);
        let g = X64OperandGenerator::new(self.p());
        let mut inputs: [InstructionOperand; 1] = [g.use_register(op.input().base)];
        let mut outputs = rt::room!([InstructionOperand; 2]);
        rt::construct_array(outputs.p().cast::<InstructionOperand>(), rt::len(outputs.p()), |e_1| {
            *e_1.m() = InstructionOperand::new()
        });
        let mut output_count: usize = 0;
        *outputs.p().cast::<InstructionOperand>().add(output_count).m() = g.define_as_register(node);
        output_count = output_count.wrapping_add(1);
        let success_output = self.find_projection(node, 1);
        if success_output.valid() {
            *outputs.p().cast::<InstructionOperand>().add(output_count).m() =
                g.define_as_register(success_output.value());
            output_count = output_count.wrapping_add(1);
        }
        self.emit_u32_usize(
            ArchOpcode::SSEFloat64ToUint32 as u32,
            output_count,
            outputs.p().cast(),
            1,
            inputs.p().cast(),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_try_truncate_float32_to_uint64(&self, node: OpIndex) {
        let op = (*self).cast::<TryChangeOp>(V::from_op_index(node));
        rt::dcheck!(INPUT_COUNT_1 == 1);
        let g = X64OperandGenerator::new(self.p());
        let mut inputs: [InstructionOperand; 1] = [g.use_register(op.input().base)];
        let mut outputs = rt::room!([InstructionOperand; 2]);
        rt::construct_array(outputs.p().cast::<InstructionOperand>(), rt::len(outputs.p()), |e_1| {
            *e_1.m() = InstructionOperand::new()
        });
        let mut output_count: usize = 0;
        *outputs.p().cast::<InstructionOperand>().add(output_count).m() = g.define_as_register(node);
        output_count = output_count.wrapping_add(1);
        let success_output = self.find_projection(node, 1);
        if success_output.valid() {
            *outputs.p().cast::<InstructionOperand>().add(output_count).m() =
                g.define_as_register(success_output.value());
            output_count = output_count.wrapping_add(1);
        }
        self.emit_u32_usize(
            ArchOpcode::SSEFloat32ToUint64 as u32,
            output_count,
            outputs.p().cast(),
            1,
            inputs.p().cast(),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_try_truncate_float64_to_uint64(&self, node: OpIndex) {
        let op = (*self).cast::<TryChangeOp>(V::from_op_index(node));
        rt::dcheck!(INPUT_COUNT_1 == 1);
        let g = X64OperandGenerator::new(self.p());
        let mut inputs: [InstructionOperand; 1] = [g.use_register(op.input().base)];
        let mut outputs = rt::room!([InstructionOperand; 2]);
        rt::construct_array(outputs.p().cast::<InstructionOperand>(), rt::len(outputs.p()), |e_1| {
            *e_1.m() = InstructionOperand::new()
        });
        let mut output_count: usize = 0;
        *outputs.p().cast::<InstructionOperand>().add(output_count).m() = g.define_as_register(node);
        output_count = output_count.wrapping_add(1);
        let success_output = self.find_projection(node, 1);
        if success_output.valid() {
            *outputs.p().cast::<InstructionOperand>().add(output_count).m() =
                g.define_as_register(success_output.value());
            output_count = output_count.wrapping_add(1);
        }
        self.emit_u32_usize(
            ArchOpcode::SSEFloat64ToUint64 as u32,
            output_count,
            outputs.p().cast(),
            1,
            inputs.p().cast(),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_try_truncate_float64_to_int64(&self, node: OpIndex) {
        let op = (*self).cast::<TryChangeOp>(V::from_op_index(node));
        rt::dcheck!(INPUT_COUNT_1 == 1);
        let g = X64OperandGenerator::new(self.p());
        let mut inputs: [InstructionOperand; 1] = [g.use_register(op.input().base)];
        let mut outputs = rt::room!([InstructionOperand; 2]);
        rt::construct_array(outputs.p().cast::<InstructionOperand>(), rt::len(outputs.p()), |e_1| {
            *e_1.m() = InstructionOperand::new()
        });
        let mut temps = rt::room!([InstructionOperand; 1]);
        rt::construct_array(temps.p().cast::<InstructionOperand>(), rt::len(temps.p()), |e_2| {
            *e_2.m() = InstructionOperand::new()
        });
        let mut output_count: usize = 0;
        let mut temp_count: usize = 0;
        *outputs.p().cast::<InstructionOperand>().add(output_count).m() = g.define_as_register(node);
        output_count = output_count.wrapping_add(1);
        let success_output = self.find_projection(node, 1);
        if success_output.valid() {
            *outputs.p().cast::<InstructionOperand>().add(output_count).m() =
                g.define_as_register(success_output.value());
            output_count = output_count.wrapping_add(1);
            *temps.p().cast::<InstructionOperand>().add(temp_count).m() = g.temp_simd128_register();
            temp_count = temp_count.wrapping_add(1);
        }
        self.emit_u32_usize(
            ArchOpcode::SSEFloat64ToInt64 as u32,
            output_count,
            outputs.p().cast(),
            1,
            inputs.p().cast(),
            temp_count,
            temps.p().cast(),
        );
    }

    pub unsafe fn visit_try_truncate_float64_to_int32(&self, node: OpIndex) {
        let op = (*self).cast::<TryChangeOp>(V::from_op_index(node));
        rt::dcheck!(INPUT_COUNT_1 == 1);
        let g = X64OperandGenerator::new(self.p());
        let mut inputs: [InstructionOperand; 1] = [g.use_register(op.input().base)];
        let mut outputs = rt::room!([InstructionOperand; 2]);
        rt::construct_array(outputs.p().cast::<InstructionOperand>(), rt::len(outputs.p()), |e_1| {
            *e_1.m() = InstructionOperand::new()
        });
        let mut temps = rt::room!([InstructionOperand; 1]);
        rt::construct_array(temps.p().cast::<InstructionOperand>(), rt::len(temps.p()), |e_2| {
            *e_2.m() = InstructionOperand::new()
        });
        let mut output_count: usize = 0;
        let mut temp_count: usize = 0;
        *outputs.p().cast::<InstructionOperand>().add(output_count).m() = g.define_as_register(node);
        output_count = output_count.wrapping_add(1);
        let success_output = self.find_projection(node, 1);
        if success_output.valid() {
            *outputs.p().cast::<InstructionOperand>().add(output_count).m() =
                g.define_as_register(success_output.value());
            output_count = output_count.wrapping_add(1);
            *temps.p().cast::<InstructionOperand>().add(temp_count).m() = g.temp_simd128_register();
            temp_count = temp_count.wrapping_add(1);
        }
        self.emit_u32_usize(
            ArchOpcode::SSEFloat64ToInt32 as u32,
            output_count,
            outputs.p().cast(),
            1,
            inputs.p().cast(),
            temp_count,
            temps.p().cast(),
        );
    }

    pub unsafe fn visit_change_int32_to_int64(&self, node: OpIndex) {
        let op = (*self).cast::<ChangeOp>(V::from_op_index(node));
        rt::dcheck!(INPUT_COUNT_1 == 1);
        let g = X64OperandGenerator::new(self.p());
        let value = op.input::<Untagged>();
        if self.is_load_or_load_immutable(value.base) && self.can_cover(node, value.base) {
            let load_rep = self.load_view(value.base).loaded_rep();
            let rep = load_rep.representation();
            let mut opcode: u32 = match rep {
                MachineRepresentation::Bit | MachineRepresentation::Word8 => {
                    (if load_rep.IsSigned() { ArchOpcode::X64Movsxbq } else { ArchOpcode::X64Movzxbq }) as u32
                }
                MachineRepresentation::Word16 => {
                    (if load_rep.IsSigned() { ArchOpcode::X64Movsxwq } else { ArchOpcode::X64Movzxwq }) as u32
                }
                MachineRepresentation::Word32
                | MachineRepresentation::Word64
                | MachineRepresentation::TaggedSigned
                | MachineRepresentation::Tagged
                | MachineRepresentation::TaggedPointer => {
                    // ChangeInt32ToInt64 must interpret its input as a _signed_ 32-bit
                    // integer, so here we must sign-extend the loaded value in any case.
                    ArchOpcode::X64Movsxlq as u32
                }
                _ => unreachable!(),
            };
            let mut outputs: [InstructionOperand; 1] = [g.define_as_register(node)];
            let mut input_count: usize = 0;
            let mut inputs = rt::room!([InstructionOperand; 3]);
            rt::construct_array(inputs.p().cast::<InstructionOperand>(), rt::len(inputs.p()), |e_1| {
                *e_1.m() = InstructionOperand::new()
            });
            let mode = g.get_effective_address_memory_operand(
                value.base,
                inputs.p().cast(),
                input_count.p(),
                RegisterUseKind::UseRegister,
            );
            opcode |= AddressingModeField::encode(mode);
            self.emit_u32_usize(opcode, 1, outputs.p().cast(), input_count, inputs.p().cast(), 0, Ptr::null());
        } else {
            self.emit_u32_instruction_operand(
                ArchOpcode::X64Movsxlq as u32,
                g.define_as_register(node),
                g.use_(value.base),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn zero_extends_word32_to_word64_no_phis(&self, node: OpIndex) -> bool {
        let op = self.get(V::from_op_index(node));
        match op.opcode {
            Opcode::WordBinop => {
                let binop = (*op).cast::<WordBinopOp>();
                if ne(binop.rep.base.base, WordRepresentation::word32().base.base) {
                    return false;
                }
    rt::dcheck!(matches!(binop.kind, WordBinopOpKind::BitwiseAnd | WordBinopOpKind::BitwiseOr | WordBinopOpKind::BitwiseXor | WordBinopOpKind::Add | WordBinopOpKind::Sub | WordBinopOpKind::Mul | WordBinopOpKind::SignedDiv | WordBinopOpKind::UnsignedDiv | WordBinopOpKind::SignedMod | WordBinopOpKind::UnsignedMod | WordBinopOpKind::SignedMulOverflownBits | WordBinopOpKind::UnsignedMulOverflownBits));
                true
            }
            Opcode::Shift => {
                let shift = (*op).cast::<ShiftOp>();
                if ne(shift.rep.base.base, WordRepresentation::word32().base.base) {
                    return false;
                }
    rt::dcheck!(matches!(shift.kind, ShiftOpKind::ShiftLeft | ShiftOpKind::ShiftRightLogical | ShiftOpKind::ShiftRightArithmetic | ShiftOpKind::ShiftRightArithmeticShiftOutZeros | ShiftOpKind::RotateLeft | ShiftOpKind::RotateRight));
                true
            }
            Opcode::Comparison => {
                let comparison = (*op).cast::<ComparisonOp>();
    rt::dcheck!(matches!(comparison.kind, ComparisonOpKind::Equal | ComparisonOpKind::SignedLessThan | ComparisonOpKind::SignedLessThanOrEqual | ComparisonOpKind::UnsignedLessThan | ComparisonOpKind::UnsignedLessThanOrEqual));
                eq(comparison.rep.base, RegisterRepresentation::word32().base)
            }
            Opcode::Projection => {
                let projection = (*op).cast::<ProjectionOp>();
                let binop = self.get(V::<AnyOrNone>::from_v_any(projection.input())).try_cast::<OverflowCheckedBinopOp, { OperationT::<OverflowCheckedBinopOp>::OPCODE as u8 }>();
                if !binop.is_null() {
    rt::dcheck!(matches!(binop.kind, OverflowCheckedBinopOpKind::SignedAdd | OverflowCheckedBinopOpKind::SignedSub | OverflowCheckedBinopOpKind::SignedMul));
                    return eq(binop.rep.base.base, RegisterRepresentation::word32().base);
                }
                false
            }
            Opcode::Load => {
                let load = (*op).cast::<LoadOp>();
                // The movzxbl/movsxbl/movzxwl/movsxwl/movl operations implicitly
                // zero-extend to 64-bit on x64, so the zero-extension is a no-op.
                match load.loaded_rep.to_machine_type().representation() {
                    MachineRepresentation::Word8 | MachineRepresentation::Word16 | MachineRepresentation::Word32 => return true,
                    _ => {}
                }
                false
            }
            Opcode::Constant => {
                let g = X64OperandGenerator::new(self.p());
                // Constants are loaded with movl or movq, or xorl for zero; see
                // CodeGenerator::assemble_move. So any non-negative constant that fits
                // in a 32-bit signed integer is zero-extended to 64 bits.
                if g.can_be_immediate(node) {
                    // So are these compressed heap objects. Others aren't: a root outside of
                    // read-only space is loaded as a full pointer, see {load_tagged_root}.
                    if matches!((*self).cast::<ConstantOp>(V::from_op_index(node)).kind, ConstantOpKind::CompressedHeapObject) {
                        return true;
                    }
                    return g.get_immediate_integer_value(node) >= 0;
                }
                false
            }
            Opcode::Change => self.is_op_mask_t::<{ OP_MASK_T_MASK_18446744069414584575 }, { OpMaskT::<ChangeOp, 0xffffffff000000ff, 281526516318285>::VALUE }>(V::from_op_index(node)),
            _ => false,
        }
    }

    pub unsafe fn visit_change_uint32_to_uint64(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = (*self).cast::<ChangeOp>(V::from_op_index(node));
        rt::dcheck!(INPUT_COUNT_1 == 1);
        let value = op.input::<Untagged>().base;
        if self.zero_extends_word32_to_word64(value, 0) {
            // These 32-bit operations implicitly zero-extend to 64-bit on x64, so the
            // zero-extension is a no-op.
            self.emit_identity(node);
            return;
        }
        self.emit_u32_instruction_operand(
            ArchOpcode::X64Movl as u32,
            g.define_as_register(node),
            g.use_(value),
            0,
            Ptr::null(),
        );
    }
}

pub unsafe fn visit_ro(selector: Ptr<InstructionSelector>, node: OpIndex, opcode: u32) {
    let g = X64OperandGenerator::new(selector);
    let op = selector.get(V::from_op_index(node));
    rt::dcheck!(op.input_count == 1);
    selector.emit_u32_instruction_operand(opcode, g.define_as_register(node), g.use_(op.input(0)), 0, Ptr::null());
}

pub unsafe fn visit_rr(selector: Ptr<InstructionSelector>, node: OpIndex, opcode: u32) {
    let g = X64OperandGenerator::new(selector);
    let op = selector.get(V::from_op_index(node));
    rt::dcheck!(op.input_count == 1);
    selector.emit_u32_instruction_operand(
        opcode,
        g.define_as_register(node),
        g.use_register(op.input(0)),
        0,
        Ptr::null(),
    );
}

pub unsafe fn visit_rro(selector: Ptr<InstructionSelector>, node: OpIndex, opcode: u32) {
    let g = X64OperandGenerator::new(selector);
    let op = selector.get(V::from_op_index(node));
    rt::dcheck!(op.input_count == 2);
    selector.emit_u32_2_instruction_operands(
        opcode,
        g.define_same_as_first(node),
        g.use_register(op.input(0)),
        g.use_(op.input(1)),
        0,
        Ptr::null(),
    );
}

pub unsafe fn visit_float_binop(
    selector: Ptr<InstructionSelector>,
    node: OpIndex,
    mut avx_opcode: u32,
    mut sse_opcode: u32,
) {
    let g = X64OperandGenerator::new(selector);
    let op = (*selector).cast::<FloatBinopOp>(V::from_op_index(node));
    rt::dcheck!(INPUT_COUNT_2 == 2);
    let mut left = op.left();
    let mut right = op.right();
    rt::local!(inputs, [InstructionOperand; 8]);
    rt::construct_array(inputs.cast::<InstructionOperand>(), rt::len(inputs), |e_1| {
        *e_1.m() = InstructionOperand::new()
    });
    let mut input_count: usize = 0;
    let mut outputs = rt::room!([InstructionOperand; 1]);
    rt::construct_array(outputs.p().cast::<InstructionOperand>(), rt::len(outputs.p()), |e_2| {
        *e_2.m() = InstructionOperand::new()
    });
    let mut output_count: usize = 0;
    let mut trapping_load = OpIndex::new();
    if left.eq(right.base) {
        // If both inputs refer to the same operand, enforce allocating a register
        // for both of them to ensure that we don't end up generating code like
        // this:
        //
        //   movss rax, [rbp-0x10]
        //   addss rax, [rbp-0x10]
        //   jo label
        let input = g.use_register(left.base);
        let v = input_count;
        input_count = v.wrapping_add(1);
        *inputs.cast::<InstructionOperand>().add(v).m() = input;
        let v_2 = input_count;
        input_count = v_2.wrapping_add(1);
        *inputs.cast::<InstructionOperand>().add(v_2).m() = input;
    } else {
        let effect_level = selector.get_effect_level(node);
        if selector.is_commutative(node)
            && (g.can_be_better_left_operand(right.base)
                || g.can_be_memory_operand(avx_opcode, node, left.base, effect_level))
            && (!g.can_be_better_left_operand(left.base)
                || !g.can_be_memory_operand(avx_opcode, node, right.base, effect_level))
        {
            swap_mut(left.p(), right.p());
        }
        if g.can_be_memory_operand(avx_opcode, node, right.base, effect_level) {
            *inputs
                .cast::<InstructionOperand>()
                .add({
                    let v = input_count;
                    input_count = v.wrapping_add(1);
                    v
                })
                .m() = g.use_register(left.base);
            let addressing_mode = g.get_effective_address_memory_operand(
                right.base,
                inputs.cast(),
                input_count.p(),
                RegisterUseKind::UseRegister,
            );
            avx_opcode |= AddressingModeField::encode(addressing_mode);
            sse_opcode |= AddressingModeField::encode(addressing_mode);
            if selector.is_trapping_load(right.base) && selector.can_cover_trapping_load(node, right.base) {
                // In {can_be_memory_operand} we have already checked that
                // can_cover(node, right) succeeds, which means that there is no
                // instruction with Effects required_when_unused or
                // produces.control_flow between right and node, and that the node has
                // no other uses. Therefore, we can record the fact that 'right' was
                // embedded in 'node' and we can later delete the Load instruction.
                selector.mark_as_trapping_instruction(node);
                avx_opcode |= AccessModeField::encode(MemoryAccessMode::MemoryAccessTrapping);
                sse_opcode |= AccessModeField::encode(MemoryAccessMode::MemoryAccessTrapping);
                selector.set_trapping_load_to_remove(right.base);
                trapping_load = right.base;
            }
        } else {
            *inputs
                .cast::<InstructionOperand>()
                .add({
                    let v = input_count;
                    input_count = v.wrapping_add(1);
                    v
                })
                .m() = g.use_register(left.base);
            *inputs
                .cast::<InstructionOperand>()
                .add({
                    let v = input_count;
                    input_count = v.wrapping_add(1);
                    v
                })
                .m() = g.use_(right.base);
        }
    }
    rt::dcheck!(0 != input_count);
    rt::dcheck!(rt::len(inputs) >= input_count);
    let code: u32 = if selector.is_supported(CpuFeature::AVX) { avx_opcode } else { sse_opcode };
    *outputs.p().cast::<InstructionOperand>().add(output_count).m() =
        if selector.is_supported(CpuFeature::AVX) { g.define_as_register(node) } else { g.define_same_as_first(node) };
    output_count = output_count.wrapping_add(1);
    rt::dcheck!(1 == output_count);
    rt::dcheck!(rt::len(outputs.p()) >= output_count);
    let instr =
        selector.emit_u32_usize(code, output_count, outputs.p().cast(), input_count, inputs.cast(), 0, Ptr::null());
    if trapping_load.valid() {
        selector.update_source_position(instr, trapping_load);
    }
}

pub unsafe fn visit_float_unop(selector: Ptr<InstructionSelector>, node: OpIndex, input: OpIndex, opcode: u32) {
    let g = X64OperandGenerator::new(selector);
    let dst: InstructionOperand =
        if selector.is_supported(CpuFeature::AVX) { g.define_as_register(node) } else { g.define_same_as_first(node) };
    selector.emit_u32_instruction_operand(opcode, dst, g.use_register(input), 0, Ptr::null());
}

impl InstructionSelector {
    pub unsafe fn visit_bitcast_float32_to_int32(&self, node: OpIndex) {
        visit_ro(self.p(), node, ArchOpcode::X64BitcastFI as u32);
    }

    pub unsafe fn visit_bitcast_float64_to_int64(&self, node: OpIndex) {
        visit_ro(self.p(), node, ArchOpcode::X64BitcastDL as u32);
    }

    pub unsafe fn visit_bitcast_int32_to_float32(&self, node: OpIndex) {
        visit_ro(self.p(), node, ArchOpcode::X64BitcastIF as u32);
    }

    pub unsafe fn visit_bitcast_int64_to_float64(&self, node: OpIndex) {
        visit_ro(self.p(), node, ArchOpcode::X64BitcastLD as u32);
    }

    pub unsafe fn visit_change_float32_to_float64(&self, node: OpIndex) {
        visit_ro(self.p(), node, ArchOpcode::SSEFloat32ToFloat64 as u32);
    }

    pub unsafe fn visit_change_float64_to_int32(&self, node: OpIndex) {
        visit_ro(self.p(), node, ArchOpcode::SSEFloat64ToInt32 as u32);
    }

    pub unsafe fn visit_change_float64_to_int64(&self, node: OpIndex) {
        visit_ro(self.p(), node, ArchOpcode::SSEFloat64ToInt64 as u32);
    }

    pub unsafe fn visit_change_float64_to_uint32(&self, node: OpIndex) {
        visit_ro(
            self.p(),
            node,
            ArchOpcode::SSEFloat64ToUint32 as u32
                | <BitField<i32, 23, 9>>::encode::<{ <BitField<i32, 23, 9>>::MAX }, { BIT_FIELD_SHIFT_23 }>(1),
        );
    }

    pub unsafe fn visit_change_float64_to_uint64(&self, node: OpIndex) {
        visit_ro(self.p(), node, ArchOpcode::SSEFloat64ToUint64 as u32);
    }

    pub unsafe fn visit_change_int32_to_float64(&self, node: OpIndex) {
        visit_ro(self.p(), node, ArchOpcode::SSEInt32ToFloat64 as u32);
    }

    pub unsafe fn visit_change_int64_to_float64(&self, node: OpIndex) {
        visit_ro(self.p(), node, ArchOpcode::SSEInt64ToFloat64 as u32);
    }

    pub unsafe fn visit_change_uint32_to_float64(&self, node: OpIndex) {
        visit_ro(self.p(), node, ArchOpcode::SSEUint32ToFloat64 as u32);
    }

    pub unsafe fn visit_float32_sqrt(&self, node: OpIndex) {
        visit_ro(self.p(), node, ArchOpcode::SSEFloat32Sqrt as u32);
    }

    pub unsafe fn visit_float64_extract_high_word32(&self, node: OpIndex) {
        visit_ro(self.p(), node, ArchOpcode::SSEFloat64ExtractHighWord32 as u32);
    }

    pub unsafe fn visit_float64_extract_low_word32(&self, node: OpIndex) {
        visit_ro(self.p(), node, ArchOpcode::SSEFloat64ExtractLowWord32 as u32);
    }

    pub unsafe fn visit_float64_sqrt(&self, node: OpIndex) {
        visit_ro(self.p(), node, ArchOpcode::SSEFloat64Sqrt as u32);
    }

    pub unsafe fn visit_round_float64_to_int32(&self, node: OpIndex) {
        visit_ro(self.p(), node, ArchOpcode::SSEFloat64ToInt32 as u32);
    }

    pub unsafe fn visit_round_int32_to_float32(&self, node: OpIndex) {
        visit_ro(self.p(), node, ArchOpcode::SSEInt32ToFloat32 as u32);
    }

    pub unsafe fn visit_round_int64_to_float32(&self, node: OpIndex) {
        visit_ro(self.p(), node, ArchOpcode::SSEInt64ToFloat32 as u32);
    }

    pub unsafe fn visit_round_int64_to_float64(&self, node: OpIndex) {
        visit_ro(self.p(), node, ArchOpcode::SSEInt64ToFloat64 as u32);
    }

    pub unsafe fn visit_round_uint32_to_float32(&self, node: OpIndex) {
        visit_ro(self.p(), node, ArchOpcode::SSEUint32ToFloat32 as u32);
    }

    pub unsafe fn visit_round_uint64_to_float32(&self, node: OpIndex) {
        visit_ro(self.p(), node, ArchOpcode::SSEUint64ToFloat32 as u32);
    }

    pub unsafe fn visit_round_uint64_to_float64(&self, node: OpIndex) {
        visit_ro(self.p(), node, ArchOpcode::SSEUint64ToFloat64 as u32);
    }

    pub unsafe fn visit_sign_extend_word16_to_int32(&self, node: OpIndex) {
        visit_ro(self.p(), node, ArchOpcode::X64Movsxwl as u32);
    }

    pub unsafe fn visit_sign_extend_word16_to_int64(&self, node: OpIndex) {
        visit_ro(self.p(), node, ArchOpcode::X64Movsxwq as u32);
    }

    pub unsafe fn visit_sign_extend_word8_to_int32(&self, node: OpIndex) {
        visit_ro(self.p(), node, ArchOpcode::X64Movsxbl as u32);
    }

    pub unsafe fn visit_sign_extend_word8_to_int64(&self, node: OpIndex) {
        visit_ro(self.p(), node, ArchOpcode::X64Movsxbq as u32);
    }

    pub unsafe fn visit_truncate_float32_to_int32(&self, node: OpIndex) {
        visit_ro(self.p(), node, ArchOpcode::SSEFloat32ToInt32 as u32);
    }

    pub unsafe fn visit_truncate_float32_to_uint32(&self, node: OpIndex) {
        visit_ro(self.p(), node, ArchOpcode::SSEFloat32ToUint32 as u32);
    }

    pub unsafe fn visit_truncate_float64_to_float32(&self, node: OpIndex) {
        visit_ro(self.p(), node, ArchOpcode::SSEFloat64ToFloat32 as u32);
    }

    pub unsafe fn visit_truncate_float64_to_int64(&self, node: OpIndex) {
        visit_ro(self.p(), node, ArchOpcode::SSEFloat64ToInt64 as u32);
    }

    pub unsafe fn visit_word32_clz(&self, node: OpIndex) { visit_ro(self.p(), node, ArchOpcode::X64Lzcnt32 as u32); }

    pub unsafe fn visit_word32_ctz(&self, node: OpIndex) { visit_ro(self.p(), node, ArchOpcode::X64Tzcnt32 as u32); }

    pub unsafe fn visit_word32_popcnt(&self, node: OpIndex) {
        visit_ro(self.p(), node, ArchOpcode::X64Popcnt32 as u32);
    }

    pub unsafe fn visit_word64_clz(&self, node: OpIndex) { visit_ro(self.p(), node, ArchOpcode::X64Lzcnt as u32); }

    pub unsafe fn visit_word64_ctz(&self, node: OpIndex) { visit_ro(self.p(), node, ArchOpcode::X64Tzcnt as u32); }

    pub unsafe fn visit_word64_popcnt(&self, node: OpIndex) { visit_ro(self.p(), node, ArchOpcode::X64Popcnt as u32); }

    pub unsafe fn visit_f16x8_ceil(&self, node: OpIndex) {
        visit_rr(
            self.p(),
            node,
            ArchOpcode::X64F16x8Round as u32
                | <BitField<i32, 23, 9>>::encode::<{ <BitField<i32, 23, 9>>::MAX }, { BIT_FIELD_SHIFT_23 }>(
                    RoundingMode::RoundUp as i32,
                ),
        );
    }

    pub unsafe fn visit_f16x8_floor(&self, node: OpIndex) {
        visit_rr(
            self.p(),
            node,
            ArchOpcode::X64F16x8Round as u32
                | <BitField<i32, 23, 9>>::encode::<{ <BitField<i32, 23, 9>>::MAX }, { BIT_FIELD_SHIFT_23 }>(
                    RoundingMode::RoundDown as i32,
                ),
        );
    }

    pub unsafe fn visit_f16x8_nearest_int(&self, node: OpIndex) {
        visit_rr(
            self.p(),
            node,
            ArchOpcode::X64F16x8Round as u32
                | <BitField<i32, 23, 9>>::encode::<{ <BitField<i32, 23, 9>>::MAX }, { BIT_FIELD_SHIFT_23 }>(
                    RoundingMode::RoundToNearest as i32,
                ),
        );
    }

    pub unsafe fn visit_f16x8_trunc(&self, node: OpIndex) {
        visit_rr(
            self.p(),
            node,
            ArchOpcode::X64F16x8Round as u32
                | <BitField<i32, 23, 9>>::encode::<{ <BitField<i32, 23, 9>>::MAX }, { BIT_FIELD_SHIFT_23 }>(
                    RoundingMode::RoundToZero as i32,
                ),
        );
    }

    pub unsafe fn visit_f32x4_ceil(&self, node: OpIndex) {
        visit_rr(
            self.p(),
            node,
            ArchOpcode::X64F32x4Round as u32
                | <BitField<i32, 23, 9>>::encode::<{ <BitField<i32, 23, 9>>::MAX }, { BIT_FIELD_SHIFT_23 }>(
                    RoundingMode::RoundUp as i32,
                ),
        );
    }

    pub unsafe fn visit_f32x4_floor(&self, node: OpIndex) {
        visit_rr(
            self.p(),
            node,
            ArchOpcode::X64F32x4Round as u32
                | <BitField<i32, 23, 9>>::encode::<{ <BitField<i32, 23, 9>>::MAX }, { BIT_FIELD_SHIFT_23 }>(
                    RoundingMode::RoundDown as i32,
                ),
        );
    }

    pub unsafe fn visit_f32x4_nearest_int(&self, node: OpIndex) {
        visit_rr(
            self.p(),
            node,
            ArchOpcode::X64F32x4Round as u32
                | <BitField<i32, 23, 9>>::encode::<{ <BitField<i32, 23, 9>>::MAX }, { BIT_FIELD_SHIFT_23 }>(
                    RoundingMode::RoundToNearest as i32,
                ),
        );
    }

    pub unsafe fn visit_f32x4_trunc(&self, node: OpIndex) {
        visit_rr(
            self.p(),
            node,
            ArchOpcode::X64F32x4Round as u32
                | <BitField<i32, 23, 9>>::encode::<{ <BitField<i32, 23, 9>>::MAX }, { BIT_FIELD_SHIFT_23 }>(
                    RoundingMode::RoundToZero as i32,
                ),
        );
    }

    pub unsafe fn visit_f32x8_ceil(&self, node: OpIndex) {
        visit_rr(
            self.p(),
            node,
            ArchOpcode::X64F32x8Round as u32
                | <BitField<i32, 23, 9>>::encode::<{ <BitField<i32, 23, 9>>::MAX }, { BIT_FIELD_SHIFT_23 }>(
                    RoundingMode::RoundUp as i32,
                ),
        );
    }

    pub unsafe fn visit_f32x8_floor(&self, node: OpIndex) {
        visit_rr(
            self.p(),
            node,
            ArchOpcode::X64F32x8Round as u32
                | <BitField<i32, 23, 9>>::encode::<{ <BitField<i32, 23, 9>>::MAX }, { BIT_FIELD_SHIFT_23 }>(
                    RoundingMode::RoundDown as i32,
                ),
        );
    }

    pub unsafe fn visit_f32x8_nearest_int(&self, node: OpIndex) {
        visit_rr(
            self.p(),
            node,
            ArchOpcode::X64F32x8Round as u32
                | <BitField<i32, 23, 9>>::encode::<{ <BitField<i32, 23, 9>>::MAX }, { BIT_FIELD_SHIFT_23 }>(
                    RoundingMode::RoundToNearest as i32,
                ),
        );
    }

    pub unsafe fn visit_f32x8_trunc(&self, node: OpIndex) {
        visit_rr(
            self.p(),
            node,
            ArchOpcode::X64F32x8Round as u32
                | <BitField<i32, 23, 9>>::encode::<{ <BitField<i32, 23, 9>>::MAX }, { BIT_FIELD_SHIFT_23 }>(
                    RoundingMode::RoundToZero as i32,
                ),
        );
    }

    pub unsafe fn visit_f64x2_ceil(&self, node: OpIndex) {
        visit_rr(
            self.p(),
            node,
            ArchOpcode::X64F64x2Round as u32
                | <BitField<i32, 23, 9>>::encode::<{ <BitField<i32, 23, 9>>::MAX }, { BIT_FIELD_SHIFT_23 }>(
                    RoundingMode::RoundUp as i32,
                ),
        );
    }

    pub unsafe fn visit_f64x2_floor(&self, node: OpIndex) {
        visit_rr(
            self.p(),
            node,
            ArchOpcode::X64F64x2Round as u32
                | <BitField<i32, 23, 9>>::encode::<{ <BitField<i32, 23, 9>>::MAX }, { BIT_FIELD_SHIFT_23 }>(
                    RoundingMode::RoundDown as i32,
                ),
        );
    }

    pub unsafe fn visit_f64x2_nearest_int(&self, node: OpIndex) {
        visit_rr(
            self.p(),
            node,
            ArchOpcode::X64F64x2Round as u32
                | <BitField<i32, 23, 9>>::encode::<{ <BitField<i32, 23, 9>>::MAX }, { BIT_FIELD_SHIFT_23 }>(
                    RoundingMode::RoundToNearest as i32,
                ),
        );
    }

    pub unsafe fn visit_f64x2_trunc(&self, node: OpIndex) {
        visit_rr(
            self.p(),
            node,
            ArchOpcode::X64F64x2Round as u32
                | <BitField<i32, 23, 9>>::encode::<{ <BitField<i32, 23, 9>>::MAX }, { BIT_FIELD_SHIFT_23 }>(
                    RoundingMode::RoundToZero as i32,
                ),
        );
    }

    pub unsafe fn visit_float32_round_down(&self, node: OpIndex) {
        visit_rr(
            self.p(),
            node,
            ArchOpcode::SSEFloat32Round as u32
                | <BitField<i32, 23, 9>>::encode::<{ <BitField<i32, 23, 9>>::MAX }, { BIT_FIELD_SHIFT_23 }>(
                    RoundingMode::RoundDown as i32,
                ),
        );
    }

    pub unsafe fn visit_float32_round_ties_even(&self, node: OpIndex) {
        visit_rr(
            self.p(),
            node,
            ArchOpcode::SSEFloat32Round as u32
                | <BitField<i32, 23, 9>>::encode::<{ <BitField<i32, 23, 9>>::MAX }, { BIT_FIELD_SHIFT_23 }>(
                    RoundingMode::RoundToNearest as i32,
                ),
        );
    }

    pub unsafe fn visit_float32_round_truncate(&self, node: OpIndex) {
        visit_rr(
            self.p(),
            node,
            ArchOpcode::SSEFloat32Round as u32
                | <BitField<i32, 23, 9>>::encode::<{ <BitField<i32, 23, 9>>::MAX }, { BIT_FIELD_SHIFT_23 }>(
                    RoundingMode::RoundToZero as i32,
                ),
        );
    }

    pub unsafe fn visit_float32_round_up(&self, node: OpIndex) {
        visit_rr(
            self.p(),
            node,
            ArchOpcode::SSEFloat32Round as u32
                | <BitField<i32, 23, 9>>::encode::<{ <BitField<i32, 23, 9>>::MAX }, { BIT_FIELD_SHIFT_23 }>(
                    RoundingMode::RoundUp as i32,
                ),
        );
    }

    pub unsafe fn visit_float64_round_down(&self, node: OpIndex) {
        visit_rr(
            self.p(),
            node,
            ArchOpcode::SSEFloat64Round as u32
                | <BitField<i32, 23, 9>>::encode::<{ <BitField<i32, 23, 9>>::MAX }, { BIT_FIELD_SHIFT_23 }>(
                    RoundingMode::RoundDown as i32,
                ),
        );
    }

    pub unsafe fn visit_float64_round_ties_even(&self, node: OpIndex) {
        visit_rr(
            self.p(),
            node,
            ArchOpcode::SSEFloat64Round as u32
                | <BitField<i32, 23, 9>>::encode::<{ <BitField<i32, 23, 9>>::MAX }, { BIT_FIELD_SHIFT_23 }>(
                    RoundingMode::RoundToNearest as i32,
                ),
        );
    }

    pub unsafe fn visit_float64_round_truncate(&self, node: OpIndex) {
        visit_rr(
            self.p(),
            node,
            ArchOpcode::SSEFloat64Round as u32
                | <BitField<i32, 23, 9>>::encode::<{ <BitField<i32, 23, 9>>::MAX }, { BIT_FIELD_SHIFT_23 }>(
                    RoundingMode::RoundToZero as i32,
                ),
        );
    }

    pub unsafe fn visit_float64_round_up(&self, node: OpIndex) {
        visit_rr(
            self.p(),
            node,
            ArchOpcode::SSEFloat64Round as u32
                | <BitField<i32, 23, 9>>::encode::<{ <BitField<i32, 23, 9>>::MAX }, { BIT_FIELD_SHIFT_23 }>(
                    RoundingMode::RoundUp as i32,
                ),
        );
    }

    pub unsafe fn visit_sign_extend_word32_to_int64(&self, node: OpIndex) {
        visit_rr(self.p(), node, ArchOpcode::X64Movsxlq as u32);
    }

    pub unsafe fn visit_truncate_float64_to_uint32(&self, node: OpIndex) {
        visit_rr(
            self.p(),
            node,
            ArchOpcode::SSEFloat64ToUint32 as u32
                | <BitField<i32, 23, 9>>::encode::<{ <BitField<i32, 23, 9>>::MAX }, { BIT_FIELD_SHIFT_23 }>(0),
        );
    }

    pub unsafe fn visit_truncate_float64_to_word32(&self, node: OpIndex) {
        visit_rr(self.p(), node, ArchOpcode::ArchTruncateDoubleToI as u32);
    }

    pub unsafe fn visit_truncate_float64_to_float16_raw_bits(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = (*self).cast::<ChangeOp>(V::from_op_index(node));
        let mut temps: [InstructionOperand; 2] = [g.temp_double_register(), g.temp_register()];
        self.emit_u32_instruction_operand(
            ArchOpcode::SSEFloat64ToFloat16RawBits as u32,
            g.define_as_register(node),
            g.use_unique_register(op.input::<Untagged>().base),
            arraysize!(temps),
            temps.p().cast(),
        );
    }

    pub unsafe fn visit_change_float16_raw_bits_to_float64(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = (*self).cast::<ChangeOp>(V::from_op_index(node));
        let mut temps: [InstructionOperand; 1] = [g.temp_double_register()];
        self.emit_u32_instruction_operand(
            ArchOpcode::SSEFloat16RawBitsToFloat64 as u32,
            g.define_as_register(node),
            g.use_register(op.input::<Untagged>().base),
            arraysize!(temps),
            temps.p().cast(),
        );
    }

    pub unsafe fn visit_truncate_int64_to_int32(&self, node: OpIndex) {
        // We rely on the fact that TruncateInt64ToInt32 zero extends the
        // value (see zero_extends_word32_to_word64). So all code paths here
        // have to satisfy that condition.
        let g = X64OperandGenerator::new(self.p());
        let op = (*self).cast::<ChangeOp>(V::from_op_index(node));
        let mut value = op.input::<Untagged>().base;
        let value_op = self.try_cast_op_mask_t::<TaggedBitcastOp, { OP_MASK_T_MASK_72057589742960895 }, { OpMaskT::<TaggedBitcastOp, 0xffffff000000ff, 285881613156432>::VALUE }>(V::from_op_index(value));
        let can_cover: bool;
        if !value_op.is_null() {
            can_cover = self.can_cover(node, value) && self.can_cover(node, value_op.input());
            value = value_op.input();
        } else {
            can_cover = self.can_cover(node, value);
        }
        if can_cover {
            let value_op = self.get(V::from_op_index(value));
            let mut shift = value_op.try_cast_op_mask_t::<ShiftOp, { OP_MASK_T_MASK_281470681743615 }, { OpMaskT::<ShiftOp, 0xffff000000ff, 1103806595147>::VALUE }>();
            if !shift.is_null() || !({
                shift = value_op.try_cast_op_mask_t::<ShiftOp, { OP_MASK_T_MASK_281470681743615 }, { OpMaskT::<ShiftOp, 0xffff000000ff, 1108101562443>::VALUE }>();
                shift
            }).is_null() {
                if self.match_integral_word32_constant_u32(V::from_v_word32_word_with_bits(shift.right()), 32) {
                    if self.can_cover(value, shift.left::<Word>().base) && try_emit_load_for_load_word64_and_shift_right(self.p(), value, ArchOpcode::X64Movl as u32) {
                        // We just defined and emitted a 32-bit Load for {value} (the upper
                        // 32 bits only since it was getting shifted by 32 bits to the right
                        // afterwards); we now define {node} as a rename of {value} without
                        // needing to do a truncation.
                        self.emit_identity(node);
                        return;
                    }
                    self.emit_u32_2_instruction_operands(ArchOpcode::X64Shr as u32, g.define_same_as_first(node), g.use_register(shift.left::<Word>().base), g.temp_immediate(32), 0, Ptr::null());
                    return;
                }
            }
        }
        self.emit_u32_instruction_operand(
            ArchOpcode::X64Movl as u32,
            g.define_as_register(node),
            g.use_(value),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_float32_add(&self, node: OpIndex) {
        visit_float_binop(self.p(), node, ArchOpcode::AVXFloat32Add as u32, ArchOpcode::SSEFloat32Add as u32);
    }

    pub unsafe fn visit_float32_sub(&self, node: OpIndex) {
        visit_float_binop(self.p(), node, ArchOpcode::AVXFloat32Sub as u32, ArchOpcode::SSEFloat32Sub as u32);
    }

    pub unsafe fn visit_float32_mul(&self, node: OpIndex) {
        visit_float_binop(self.p(), node, ArchOpcode::AVXFloat32Mul as u32, ArchOpcode::SSEFloat32Mul as u32);
    }

    pub unsafe fn visit_float32_div(&self, node: OpIndex) {
        visit_float_binop(self.p(), node, ArchOpcode::AVXFloat32Div as u32, ArchOpcode::SSEFloat32Div as u32);
    }

    pub unsafe fn visit_float32_abs(&self, node: OpIndex) {
        let op = (*self).cast::<FloatUnaryOp>(V::from_op_index(node));
        rt::dcheck!(INPUT_COUNT_1 == 1);
        visit_float_unop(self.p(), node, op.input().base, ArchOpcode::X64Float32Abs as u32);
    }

    pub unsafe fn visit_float32_max(&self, node: OpIndex) {
        visit_rro(self.p(), node, ArchOpcode::SSEFloat32Max as u32);
    }

    pub unsafe fn visit_float32_min(&self, node: OpIndex) {
        visit_rro(self.p(), node, ArchOpcode::SSEFloat32Min as u32);
    }

    pub unsafe fn visit_float64_add(&self, node: OpIndex) {
        visit_float_binop(self.p(), node, ArchOpcode::AVXFloat64Add as u32, ArchOpcode::SSEFloat64Add as u32);
    }

    pub unsafe fn visit_float64_sub(&self, node: OpIndex) {
        visit_float_binop(self.p(), node, ArchOpcode::AVXFloat64Sub as u32, ArchOpcode::SSEFloat64Sub as u32);
    }

    pub unsafe fn visit_float64_mul(&self, node: OpIndex) {
        visit_float_binop(self.p(), node, ArchOpcode::AVXFloat64Mul as u32, ArchOpcode::SSEFloat64Mul as u32);
    }

    pub unsafe fn visit_float64_div(&self, node: OpIndex) {
        visit_float_binop(self.p(), node, ArchOpcode::AVXFloat64Div as u32, ArchOpcode::SSEFloat64Div as u32);
    }

    pub unsafe fn visit_float64_mod(&self, node: OpIndex) {
        let op = (*self).cast::<FloatBinopOp>(V::from_op_index(node));
        rt::dcheck!(INPUT_COUNT_2 == 2);
        let g = X64OperandGenerator::new(self.p());
        let mut temps: [InstructionOperand; 2] = [g.temp_register_with_reg(RAX), g.temp_double_register()];
        self.emit_u32_2_instruction_operands(
            ArchOpcode::SSEFloat64Mod as u32,
            g.define_same_as_first(node),
            g.use_unique_register(op.left().base),
            g.use_unique_register(op.right().base),
            if self.is_supported(CpuFeature::FMA3) { 2i32 } else { 1i32 } as usize,
            temps.p().cast(),
        );
    }

    pub unsafe fn visit_float64_max(&self, node: OpIndex) {
        visit_rro(self.p(), node, ArchOpcode::SSEFloat64Max as u32);
    }

    pub unsafe fn visit_float64_min(&self, node: OpIndex) {
        visit_rro(self.p(), node, ArchOpcode::SSEFloat64Min as u32);
    }

    pub unsafe fn visit_float64_abs(&self, node: OpIndex) {
        let op = (*self).cast::<FloatUnaryOp>(V::from_op_index(node));
        rt::dcheck!(INPUT_COUNT_1 == 1);
        visit_float_unop(self.p(), node, op.input().base, ArchOpcode::X64Float64Abs as u32);
    }

    pub unsafe fn visit_float64_round_ties_away(&self, node: OpIndex) { unreachable!() }

    pub unsafe fn visit_float32_neg(&self, node: OpIndex) {
        let op = (*self).cast::<FloatUnaryOp>(V::from_op_index(node));
        rt::dcheck!(INPUT_COUNT_1 == 1);
        visit_float_unop(self.p(), node, op.input().base, ArchOpcode::X64Float32Neg as u32);
    }

    pub unsafe fn visit_float64_neg(&self, node: OpIndex) {
        let op = (*self).cast::<FloatUnaryOp>(V::from_op_index(node));
        rt::dcheck!(INPUT_COUNT_1 == 1);
        visit_float_unop(self.p(), node, op.input().base, ArchOpcode::X64Float64Neg as u32);
    }

    /// Visit the node and generate code for IEEE 754 functions.
    pub unsafe fn visit_float64_ieee754_binop(&self, node: OpIndex, opcode: u32) {
        let op = (*self).cast::<FloatBinopOp>(V::from_op_index(node));
        rt::dcheck!(INPUT_COUNT_2 == 2);
        let g = X64OperandGenerator::new(self.p());
        self.emit_u32_2_instruction_operands(
            opcode,
            g.define_as_fixed_xmm_register(node, XMM0),
            g.use_fixed_xmm_register(op.left().base, XMM0),
            g.use_fixed_xmm_register(op.right().base, XMM1),
            0,
            Ptr::null(),
        )
        .mark_as_call();
    }

    pub unsafe fn visit_float64_ieee754_unop(&self, node: OpIndex, opcode: u32) {
        let op = (*self).cast::<FloatUnaryOp>(V::from_op_index(node));
        let g = X64OperandGenerator::new(self.p());
        rt::dcheck!(INPUT_COUNT_1 == 1);
        self.emit_u32_instruction_operand(
            opcode,
            g.define_as_fixed_xmm_register(node, XMM0),
            g.use_fixed_xmm_register(op.input().base, XMM0),
            0,
            Ptr::null(),
        )
        .mark_as_call();
    }

    /// Moving floating-point param from GP param register to FPR to participate in
    /// subsequent operations, whether call_c_function or normal floating-point
    /// operations.
    pub unsafe fn emit_move_param_to_fpr(&self, node: OpIndex, index: i32) {}

    pub unsafe fn emit_decompress_tagged_param(&self, node: OpIndex, mut temp_op: InstructionOperand) {
        let g = X64OperandGenerator::new(self.p());
        let mut result_op = g.define_as_register(node);
        let opcode = if eq(
            (*self).cast::<ParameterOp>(V::from_op_index(node)).rep.base,
            RegisterRepresentation::compressed().base,
        ) {
            ArchOpcode::X64Movl
        } else {
            ArchOpcode::X64MovqDecompressTagged
        } as u32;
        self.emit_u32_usize(opcode, 1, result_op.p(), 1, temp_op.p(), 0, Ptr::null());
    }

    /// In LOONG64, calling convention uses free GP param register to pass
    /// floating-point arguments when no FP param register is available. But
    /// gap does not support moving from FPR to GPR, so we add emit_move_fpr_to_param
    /// to complete movement.
    pub unsafe fn emit_move_fpr_to_param(&self, op: Ptr<InstructionOperand>, location: LinkageLocation) {}

    pub unsafe fn emit_prepare_arguments(
        &self,
        arguments: Ptr<ZoneVector<PushParameter>>,
        call_descriptor: Ptr<CallDescriptor>,
        node: OpIndex,
    ) {
        let g = X64OperandGenerator::new(self.p());
        // Prepare for C function call.
        if call_descriptor.is_c_function_call() {
            self.emit_u32_usize(
                ArchOpcode::ArchPrepareCallCFunction as u32
                    | <BitField<i32, 23, 9>>::encode::<{ <BitField<i32, 23, 9>>::MAX }, { BIT_FIELD_SHIFT_23 }>(
                        call_descriptor.parameter_count() as i32,
                    ),
                0,
                Ptr::null(),
                0,
                Ptr::null(),
                0,
                Ptr::null(),
            );
            // Poke any stack arguments.
            let mut n: usize = 0;
            while n < arguments.size() {
                let input = *arguments.index_mut(n);
                if input.node.valid() {
                    let slot = n as i32;
                    let value: InstructionOperand = if g.can_be_immediate(input.node) {
                        g.use_immediate_op_index(input.node)
                    } else {
                        g.use_register(input.node)
                    };
                    self.emit_u32_instruction_operand(
                        ArchOpcode::X64Poke as u32
                            | <BitField<i32, 23, 9>>::encode::<{ <BitField<i32, 23, 9>>::MAX }, { BIT_FIELD_SHIFT_23 }>(
                                slot,
                            ),
                        g.no_output(),
                        value,
                        0,
                        Ptr::null(),
                    );
                }
                n += 1;
            }
        } else {
            // Push any stack arguments.
            let effect_level = self.get_effect_level(node);
            // Since the stack header and local/spill slot sections are separately
            // aligned, the outgoing argument area must consist of an even number of
            // slots to maintain 16-byte alignment. {arguments} has one entry per
            // stack slot, so if it has an odd size we push one extra padding slot
            // first. Like on arm64, the padding thus sits at the highest address,
            // directly above the last argument:
            //
            //   [caller frame / return slots]
            //   padding (Smi zero)      <- only if arguments->size() is odd
            //   argument n-1            <- pushed first among the real arguments
            //   ...
            //   argument 0              <- rsp (16-byte aligned) at the call
            //
            // The callee knows about this slot: CallDescriptor::get_offset_to_returns()
            // and get_stack_parameter_delta() account for it (Linkage), callees compiled
            // by TurboFan drop it in CodeGenerator::assemble_return, and the wasm
            // linkage places stack return slots above it. The padding slot is
            // initialized with Smi zero (rather than just reserved with a stack
            // pointer decrement) because it lies within the argument area of the
            // callee and may thus be visited by the GC as a tagged slot.
            //
            // X64Push accounts for the padding in the code generator's sp_delta
            // bookkeeping like for any other pushed slot, and the call instruction
            // resets sp_delta afterwards.
            //
            // This is a no-op when the flag is off (should_pad_arguments is false).
            let stack_slot_count = arguments.size() as i32;
            if should_pad_arguments(stack_slot_count) {
                self.emit_u32_2_instruction_operands(
                    ArchOpcode::X64Push as u32,
                    g.no_output(),
                    g.use_immediate(SYSTEM_POINTER_SIZE),
                    g.use_immediate(0),
                    0,
                    Ptr::null(),
                );
            }
            let mut stack_decrement: i32 = 0;
            let range = reversed(arguments);
            let begin = range.begin_2();
            let end = range.end_2();
            while iterator::ne(begin, end) {
                'next: {
                    let input = *begin.deref();
                    stack_decrement = stack_decrement.wrapping_add(SYSTEM_POINTER_SIZE);
                    // Skip holes in the param array. These represent both extra slots for
                    // multi-slot values and padding slots for alignment.
                    if !input.node.valid() {
                        break 'next;
                    }
                    let decrement = g.use_immediate(stack_decrement);
                    stack_decrement = 0;
                    if g.can_be_immediate(input.node) {
                        self.emit_u32_2_instruction_operands(
                            ArchOpcode::X64Push as u32,
                            g.no_output(),
                            decrement,
                            g.use_immediate_op_index(input.node),
                            0,
                            Ptr::null(),
                        );
                    } else if self.is_supported(CpuFeature::INTEL_ATOM)
                        || self.sequence().is_fp(self.get_virtual_register(input.node))
                    {
                        // TODO(titzer): X64Push cannot handle stack->stack double moves
                        // because there is no way to encode fixed double slots.
                        self.emit_u32_2_instruction_operands(
                            ArchOpcode::X64Push as u32,
                            g.no_output(),
                            decrement,
                            g.use_register(input.node),
                            0,
                            Ptr::null(),
                        );
                    } else if g.can_be_memory_operand(ArchOpcode::X64Push as u32, node, input.node, effect_level) {
                        let mut outputs = rt::room!([InstructionOperand; 1]);
                        rt::construct_array(outputs.p().cast::<InstructionOperand>(), rt::len(outputs.p()), |e_1| {
                            *e_1.m() = InstructionOperand::new()
                        });
                        rt::local!(inputs, [InstructionOperand; 5]);
                        rt::construct_array(inputs.cast::<InstructionOperand>(), rt::len(inputs), |e_2| {
                            *e_2.m() = InstructionOperand::new()
                        });
                        let mut input_count: usize = 0;
                        let v = input_count;
                        input_count = v.wrapping_add(1);
                        *inputs.cast::<InstructionOperand>().add(v).m() = decrement;
                        let mode = g.get_effective_address_memory_operand(
                            input.node,
                            inputs.cast(),
                            input_count.p(),
                            RegisterUseKind::UseRegister,
                        );
                        let opcode = ArchOpcode::X64Push as u32 | AddressingModeField::encode(mode);
                        self.emit_u32_usize(opcode, 0, outputs.p().cast(), input_count, inputs.cast(), 0, Ptr::null());
                    } else {
                        self.emit_u32_2_instruction_operands(
                            ArchOpcode::X64Push as u32,
                            g.no_output(),
                            decrement,
                            g.use_any(input.node),
                            0,
                            Ptr::null(),
                        );
                    }
                }
                begin.inc();
            }
        }
    }

    pub unsafe fn emit_prepare_results(
        &self,
        results: Ptr<ZoneVector<PushParameter>>,
        call_descriptor: Ptr<CallDescriptor>,
        node: OpIndex,
    ) {
        let g = X64OperandGenerator::new(self.p());
        for mut output in rt::values(results.begin_mut(), results.end_mut()) {
            if !output.location.is_caller_frame_slot() {
                if !output.op.is_invalid() {
                    rt::dcheck!(output.node.valid());
                    let mut result_op = g.define_as_register(output.node);
                    let opcode = if output.needs_decompression {
                        ArchOpcode::X64MovqDecompressTagged
                    } else {
                        ArchOpcode::X64Movl
                    } as u32;
                    self.emit_u32_usize(opcode, 1, result_op.p(), 1, output.op.p(), 0, Ptr::null());
                }
                continue;
            }
            // Skip any alignment holes in nodes.
            if output.node.valid() {
                rt::dcheck!(!call_descriptor.is_c_function_call());
                if output.location.get_type().eq(MachineType::Float32()) {
                    self.mark_as_float32(output.node);
                } else if output.location.get_type().eq(MachineType::Float64()) {
                    self.mark_as_float64(output.node);
                } else if output.location.get_type().eq(MachineType::Simd128()) {
                    self.mark_as_simd128(output.node);
                }
                let offset = call_descriptor.get_offset_to_returns();
                let reverse_slot = output.location.get_location().wrapping_neg().wrapping_sub(offset);
                let mut slot = g.use_immediate(reverse_slot);
                if call_descriptor.is_any_wasm_function_call()
                    && output.location.get_type().eq(MachineType::AnyTagged())
                    && self.is_really_used(output.node)
                {
                    let mut temp = g.temp_register();
                    self.mark_as_representation_machine_representation(MachineRepresentation::Tagged, temp.p());
                    self.emit_u32_usize(ArchOpcode::X64Peek as u32, 1, temp.p(), 1, slot.p(), 0, Ptr::null());
                    let mut result = g.define_as_register(output.node);
                    let opcode = if output.needs_decompression {
                        ArchOpcode::X64MovqDecompressTagged
                    } else {
                        ArchOpcode::X64Movl
                    } as u32;
                    self.emit_u32_usize(opcode, 1, result.p(), 1, temp.p(), 0, Ptr::null());
                    continue;
                }
                let mut result = g.define_as_register(output.node);
                self.emit_u32_usize(ArchOpcode::X64Peek as u32, 1, result.p(), 1, slot.p(), 0, Ptr::null());
            }
        }
    }

    pub unsafe fn is_tail_call_address_immediate(&self) -> bool { true }
}

pub unsafe fn visit_compare_with_memory_operand(
    selector: Ptr<InstructionSelector>,
    mut opcode: u32,
    left: OpIndex,
    right: InstructionOperand,
    cont: Ptr<FlagsContinuation>,
) {
    rt::dcheck!(selector.is_load_or_load_immutable(left));
    let g = X64OperandGenerator::new(selector);
    let mut input_count: usize = 0;
    rt::local!(inputs, [InstructionOperand; 6]);
    rt::construct_array(inputs.cast::<InstructionOperand>(), rt::len(inputs), |e_1| {
        *e_1.m() = InstructionOperand::new()
    });
    let addressing_mode =
        g.get_effective_address_memory_operand(left, inputs.cast(), input_count.p(), RegisterUseKind::UseRegister);
    opcode |= AddressingModeField::encode(addressing_mode);
    let v = input_count;
    input_count = v.wrapping_add(1);
    *inputs.cast::<InstructionOperand>().add(v).m() = right;
    if cont.is_select() {
        if opcode == FlagsCondition::UnorderedEqual as u32 {
            cont.negate();
            *inputs
                .cast::<InstructionOperand>()
                .add({
                    let v_2 = input_count;
                    input_count = v_2.wrapping_add(1);
                    v_2
                })
                .m() = g.use_register(cont.true_value());
            *inputs
                .cast::<InstructionOperand>()
                .add({
                    let v_2 = input_count;
                    input_count = v_2.wrapping_add(1);
                    v_2
                })
                .m() = g.use_(cont.false_value());
        } else {
            *inputs
                .cast::<InstructionOperand>()
                .add({
                    let v_2 = input_count;
                    input_count = v_2.wrapping_add(1);
                    v_2
                })
                .m() = g.use_register(cont.false_value());
            *inputs
                .cast::<InstructionOperand>()
                .add({
                    let v_2 = input_count;
                    input_count = v_2.wrapping_add(1);
                    v_2
                })
                .m() = g.use_(cont.true_value());
        }
    }
    selector.emit_with_continuation_usize(opcode, 0, Ptr::null(), input_count, inputs.cast(), cont);
}

/// Shared routine for multiple compare operations.
pub unsafe fn visit_compare(
    selector: Ptr<InstructionSelector>,
    opcode: u32,
    left: InstructionOperand,
    right: InstructionOperand,
    cont: Ptr<FlagsContinuation>,
) {
    if cont.is_select() {
        let g = X64OperandGenerator::new(selector);
        let mut inputs: [InstructionOperand; 4] = [left, right, InstructionOperand::new(), InstructionOperand::new()];
        if matches!(cont.condition(), FlagsCondition::UnorderedEqual) {
            cont.negate();
            inputs[2] = g.use_register(cont.true_value());
            inputs[3] = g.use_(cont.false_value());
        } else {
            inputs[2] = g.use_register(cont.false_value());
            inputs[3] = g.use_(cont.true_value());
        }
        selector.emit_with_continuation_usize(opcode, 0, Ptr::null(), 4, inputs.p().cast(), cont);
        return;
    }
    selector.emit_with_continuation_2_instruction_operands(opcode, left, right, cont);
}

/// Shared routine for multiple compare operations.
pub unsafe fn visit_compare_op_index(
    selector: Ptr<InstructionSelector>,
    opcode: u32,
    mut left: OpIndex,
    mut right: OpIndex,
    cont: Ptr<FlagsContinuation>,
    commutative: bool,
) {
    let g = X64OperandGenerator::new(selector);
    if commutative && g.can_be_better_left_operand(right) {
        swap_mut(left.p(), right.p());
    }
    visit_compare(selector, opcode, g.use_register(left), g.use_(right), cont);
}

pub unsafe fn machine_type_for_narrow(
    selector: Ptr<InstructionSelector>,
    node: OpIndex,
    hint_node: OpIndex,
) -> MachineType {
    if selector.is_load_or_load_immutable(hint_node) {
        let hint = selector.load_view(hint_node).loaded_rep();
        let mut constant: isize = 0;
        if selector.match_signed_integral_constant(V::from_op_index(node), constant.p()) {
            if hint.eq(MachineType::Int8()) {
                if constant >= i8::MIN as isize && constant <= i8::MAX as isize {
                    return hint;
                }
            } else if hint.eq(MachineType::Uint8()) {
                if constant >= u8::MIN as isize && constant <= u8::MAX as isize {
                    return hint;
                }
            } else if hint.eq(MachineType::Int16()) {
                if constant >= i16::MIN as isize && constant <= i16::MAX as isize {
                    return hint;
                }
            } else if hint.eq(MachineType::Uint16()) {
                if constant >= u16::MIN as isize && constant <= u16::MAX as isize {
                    return hint;
                }
            } else if hint.eq(MachineType::Int32()) {
                if constant >= i32::MIN as isize && constant <= i32::MAX as isize {
                    return hint;
                }
            } else if hint.eq(MachineType::Uint32()) {
                if constant >= u32::MIN as isize && constant <= u32::MAX as isize {
                    return hint;
                }
            }
        }
    }
    if selector.is_load_or_load_immutable(node) {
        return selector.load_view(node).loaded_rep();
    }
    MachineType::None_()
}

pub unsafe fn is_int_constant(selector: Ptr<InstructionSelector>, node: OpIndex) -> bool {
    let constant = selector.get(V::from_op_index(node)).try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>();
    if !constant.is_null() {
        return matches!(constant.kind, ConstantOpKind::Word32 | ConstantOpKind::Word64);
    }
    false
}

pub unsafe fn is_word_and(selector: Ptr<InstructionSelector>, node: OpIndex) -> bool {
    let binop =
        selector.get(V::from_op_index(node)).try_cast::<WordBinopOp, { OperationT::<WordBinopOp>::OPCODE as u8 }>();
    if !binop.is_null() {
        return matches!(binop.kind, WordBinopOpKind::BitwiseAnd);
    }
    false
}

/// The result of WordAnd with a positive interger constant in X64 is known to
/// be sign(zero)-extended. Comparing this result with another positive interger
/// constant can have narrowed operand.
pub unsafe fn machine_type_for_narrow_word_and(
    selector: Ptr<InstructionSelector>,
    and_node: OpIndex,
    constant_node: OpIndex,
) -> MachineType {
    let op = (*selector).cast::<WordBinopOp>(V::from_op_index(and_node));
    rt::dcheck!(INPUT_COUNT_2 == 2);
    let and_left = op.left();
    let and_right = op.right();
    let and_constant_node: OpIndex = if is_int_constant(selector, and_right.base) {
        and_right.base
    } else if is_int_constant(selector, and_left.base) {
        and_left.base
    } else {
        OpIndex::new()
    };
    if and_constant_node.valid() {
        let mut and_constant: isize = 0;
        let mut cmp_constant: isize = 0;
        selector.match_signed_integral_constant(V::from_op_index(and_constant_node), and_constant.p());
        selector.match_signed_integral_constant(V::from_op_index(constant_node), cmp_constant.p());
        if and_constant >= 0 && cmp_constant >= 0 {
            let constant: isize = if and_constant > cmp_constant { and_constant } else { cmp_constant };
            if constant <= i8::MAX as isize {
                return MachineType::Int8();
            } else if constant <= u8::MAX as isize {
                return MachineType::Uint8();
            } else if constant <= i16::MAX as isize {
                return MachineType::Int16();
            } else if constant <= u16::MAX as isize {
                return MachineType::Uint16();
            } else if constant <= i32::MAX as isize {
                return MachineType::Int32();
            } else if constant <= u32::MAX as isize {
                return MachineType::Uint32();
            }
        }
    }
    MachineType::None_()
}

/// Tries to match the size of the given opcode to that of the operands, if
/// possible.
pub unsafe fn try_narrow_opcode_size(
    selector: Ptr<InstructionSelector>,
    opcode: u32,
    left: OpIndex,
    right: OpIndex,
    cont: Ptr<FlagsContinuation>,
) -> u32 {
    let left_type: MachineType;
    let right_type: MachineType;
    if is_word_and(selector, left) && is_int_constant(selector, right) {
        left_type = machine_type_for_narrow_word_and(selector, left, right);
        right_type = left_type;
    } else if is_word_and(selector, right) && is_int_constant(selector, left) {
        right_type = machine_type_for_narrow_word_and(selector, right, left);
        left_type = right_type;
    } else {
        // TODO(epertoso): we can probably get some size information out phi nodes.
        // If the load representations don't match, both operands will be
        // zero/sign-extended to 32bit.
        left_type = machine_type_for_narrow(selector, left, right);
        right_type = machine_type_for_narrow(selector, right, left);
    }
    if left_type.eq(right_type) {
        match left_type.representation() {
            MachineRepresentation::Bit | MachineRepresentation::Word8 => {
                if opcode == ArchOpcode::X64Test as u32 || opcode == ArchOpcode::X64Test32 as u32 {
                    return ArchOpcode::X64Test8 as u32;
                }
                if opcode == ArchOpcode::X64Cmp as u32 || opcode == ArchOpcode::X64Cmp32 as u32 {
                    if matches!(left_type.semantic(), MachineSemantic::Uint32) {
                        cont.overwrite_unsigned_if_signed();
                    } else {
                        let _cmp = matches!(left_type.semantic(), MachineSemantic::Int32);
                        rt::check!(_cmp, v8_fatal, c"MachineSemantic::kInt32 == left_type.semantic()");
                    }
                    return ArchOpcode::X64Cmp8 as u32;
                }
            }
            // Cmp16/Test16 may introduce LCP(Length-Changing-Prefixes) stall, use
            // Cmp32/Test32 instead.
            // Fall through.
            MachineRepresentation::Word16 | MachineRepresentation::Word32 => {
                if opcode == ArchOpcode::X64Test as u32 {
                    return ArchOpcode::X64Test32 as u32;
                }
                if opcode == ArchOpcode::X64Cmp as u32 {
                    if matches!(left_type.semantic(), MachineSemantic::Uint32) {
                        cont.overwrite_unsigned_if_signed();
                    } else {
                        let _cmp = matches!(left_type.semantic(), MachineSemantic::Int32);
                        rt::check!(_cmp, v8_fatal, c"MachineSemantic::kInt32 == left_type.semantic()");
                    }
                    return ArchOpcode::X64Cmp32 as u32;
                }
            }
            MachineRepresentation::TaggedSigned
            | MachineRepresentation::TaggedPointer
            | MachineRepresentation::Tagged => {
                // When pointer compression is enabled the lower 32-bits uniquely
                // identify tagged value.
                if opcode == ArchOpcode::X64Cmp as u32 {
                    return ArchOpcode::X64Cmp32 as u32;
                }
            }
            _ => {}
        }
    }
    opcode
}

/// Remove unnecessary WordAnd
/// For example:
/// 33:  if_false(31)
/// 517: Int32Constant[65535]
/// 518: Word32And(18, 517)
/// 36:  Int32Constant[266]
/// 37:  Int32LessThanOrEqual(36, 518)
/// 38:  Branch[None]
///
/// If Int32LessThanOrEqual select cmp16, the above Word32And can be removed:
/// 33:  if_false(31)
/// 36:  Int32Constant[266]
/// 37:  Int32LessThanOrEqual(36, 18)
/// 38:  Branch[None]
pub unsafe fn remove_unnecessary_word_and(
    selector: Ptr<InstructionSelector>,
    opcode: u32,
    and_node: OpIndex,
) -> OpIndex {
    let mask: isize = if opcode == ArchOpcode::X64Cmp32 as u32 || opcode == ArchOpcode::X64Test32 as u32 {
        u32::MAX as isize
    } else if opcode == ArchOpcode::X64Cmp16 as u32 || opcode == ArchOpcode::X64Test16 as u32 {
        u16::MAX as isize
    } else if opcode == ArchOpcode::X64Cmp8 as u32 || opcode == ArchOpcode::X64Test8 as u32 {
        u8::MAX as isize
    } else {
        return and_node;
    };
    let op = (*selector).cast::<WordBinopOp>(V::from_op_index(and_node));
    rt::dcheck!(INPUT_COUNT_2 == 2);
    let and_left = op.left();
    let and_right = op.right();
    let mut and_constant_node = OpIndex::new();
    let mut and_other_node = OpIndex::new();
    if is_int_constant(selector, and_left.base) {
        and_constant_node = and_left.base;
        and_other_node = and_right.base;
    } else if is_int_constant(selector, and_right.base) {
        and_constant_node = and_right.base;
        and_other_node = and_left.base;
    }
    if and_constant_node.valid() {
        let mut and_constant: isize = 0;
        selector.match_signed_integral_constant(V::from_op_index(and_constant_node), and_constant.p());
        if and_constant == mask {
            return and_other_node;
        }
    }
    and_node
}

/// The 32-bit comparisons only read the lower half of their inputs, so they can
/// skip truncations and bitcasts. Returns the user of the new {*input}, to call
/// {can_be_memory_operand} with, or an invalid index if {user} doesn't cover all
/// skipped operations.
pub unsafe fn skip_truncations_and_bitcasts(
    selector: Ptr<InstructionSelector>,
    mut user: OpIndex,
    input: Ptr<OpIndex>,
) -> OpIndex {
    let mut covered = true;
    loop {
        let op = selector.get(V::from_op_index(*input));
        let covers_input = selector.can_cover(user, *input);
        // Bitcasts of pointers don't commute with GC. If they are covered, there is
        // none between them and the comparison.
        if !op.is_op_mask_t::<{ OP_MASK_T_MASK_18446744069414584575 }, { OpMaskT::<ChangeOp, 0xffffffff000000ff, 281526516318285>::VALUE }>() && !op.is_op_mask_t::<{ OP_MASK_T_MASK_1095216660735 }, { OpMaskT::<TaggedBitcastOp, 0xff000000ff, 80>::VALUE }>() && !op.is_op_mask_t::<{ OP_MASK_T_MASK_72057589742960895 }, { OpMaskT::<TaggedBitcastOp, 0xffffff000000ff, 285881613156432>::VALUE }>() && !(op.is::<{ OperationT::<TaggedBitcastOp>::OPCODE as u8 }>() && covers_input) {
            return if covered { user } else { OpIndex::invalid() };
        }
        covered = covered && covers_input;
        user = *input;
        *input.m() = op.input(0);
    }
}

/// Shared routine for multiple word compare operations.
pub unsafe fn visit_word_compare(
    selector: Ptr<InstructionSelector>,
    node: OpIndex,
    mut opcode: u32,
    cont: Ptr<FlagsContinuation>,
) {
    let mut g = X64OperandGenerator::new(selector);
    let op = selector.get(V::from_op_index(node));
    rt::dcheck!(op.input_count == 2);
    let mut left = op.input(0);
    let mut right = op.input(1);
    let mut left_user = node;
    let mut right_user = node;
    if opcode == ArchOpcode::X64Cmp32 as u32 || opcode == ArchOpcode::X64Test32 as u32 {
        left_user = skip_truncations_and_bitcasts(selector, node, left.p());
        right_user = skip_truncations_and_bitcasts(selector, node, right.p());
    }
    opcode = try_narrow_opcode_size(selector, opcode, left, right, cont);
    // If one of the two inputs is an immediate, make sure it's on the right, or
    // if one of the two inputs is a memory operand, make sure it's on the left.
    let effect_level = selector.get_effect_level_with_cont(node, cont);
    let can_be_memory_operand = {
        let g = g.p();
        let opcode = opcode.p();
        move |user: OpIndex, input: OpIndex| user.valid() && g.can_be_memory_operand(*opcode, user, input, effect_level)
    };
    if (!g.can_be_immediate(right) && g.can_be_immediate(left))
        || (can_be_memory_operand(right_user, right) && !can_be_memory_operand(left_user, left))
    {
        if !selector.is_commutative(node) {
            cont.commute();
        }
        swap_mut(left.p(), right.p());
        swap_mut(left_user.p(), right_user.p());
    }
    if is_word_and(selector, left) {
        left = remove_unnecessary_word_and(selector, opcode, left);
    }
    // Match immediates on right side of comparison.
    if g.can_be_immediate(right) {
        if can_be_memory_operand(left_user, left) {
            visit_compare_with_memory_operand(selector, opcode, left, g.use_immediate_op_index(right), cont);
            return;
        }
        visit_compare(selector, opcode, g.use_(left), g.use_immediate_op_index(right), cont);
        return;
    }
    // Match memory operands on left side of comparison.
    if can_be_memory_operand(left_user, left) {
        visit_compare_with_memory_operand(selector, opcode, left, g.use_register(right), cont);
        return;
    }
    visit_compare_op_index(selector, opcode, left, right, cont, selector.is_commutative(node));
}

pub unsafe fn visit_word64_equal_impl(selector: Ptr<InstructionSelector>, node: OpIndex, cont: Ptr<FlagsContinuation>) {
    if !selector.isolate().is_null() {
        let g = X64OperandGenerator::new(selector);
        let roots_table = selector.isolate().roots_table();
        let mut root_index = RootIndex::UndefinedValue;
        let equal = (*selector.get(V::from_op_index(node))).cast::<ComparisonOp>();
        rt::dcheck!(matches!(equal.kind, ComparisonOpKind::Equal));
        let mut object = Handle_2::<HeapObject>::new();
        if eq(equal.rep.base, RegisterRepresentation::tagged().base)
            && selector.match_heap_constant(equal.right::<Any>(), object.p())
        {
            if roots_table.is_root_handle(object, root_index.p()) {
                let opcode = ArchOpcode::X64Cmp as u32 | AddressingModeField::encode(AddressingMode::Mode_Root);
                visit_compare(
                    selector,
                    opcode,
                    g.temp_immediate(MacroAssemblerBase::root_register_offset_for_root_index(root_index)),
                    g.use_register(equal.left::<Any>().base),
                    cont,
                );
                return;
            }
        }
    }
    visit_word_compare(selector, node, ArchOpcode::X64Cmp as u32, cont);
}

pub unsafe fn match_heap_object_equal(
    selector: Ptr<InstructionSelector>,
    node: OpIndex,
    left: Ptr<OpIndex>,
    right: Ptr<Handle_2<HeapObject>>,
) -> bool {
    let equal = (*selector).cast::<ComparisonOp>(V::from_op_index(node));
    rt::dcheck!(matches!(equal.kind, ComparisonOpKind::Equal));
    if selector.match_heap_constant(equal.right::<Any>(), right) {
        *left.m() = equal.left::<Any>().base;
        return true;
    }
    false
}

pub unsafe fn visit_word32_equal_impl(selector: Ptr<InstructionSelector>, node: OpIndex, cont: Ptr<FlagsContinuation>) {
    if !selector.isolate().is_null() {
        let g = X64OperandGenerator::new(selector);
        let roots_table = selector.isolate().roots_table();
        let mut root_index = RootIndex::UndefinedValue;
        let mut left = OpIndex::new();
        let mut right = Handle_2::<HeapObject>::new();
        // HeapConstants and CompressedHeapConstants can be treated the same when
        // using them as an input to a 32-bit comparison. Check whether either is
        // present.
        if match_heap_object_equal(selector, node, left.p(), right.p()) {
            if roots_table.is_root_handle(right, root_index.p()) {
                rt::dcheck!(left.valid());
                if RootsTable::is_read_only(root_index) {
                    let root = g.temp_immediate(MacroAssemblerBase::read_only_root_ptr_with_isolate(
                        root_index,
                        selector.isolate(),
                    ) as i32);
                    let effect_level = selector.get_effect_level_with_cont(node, cont);
                    if g.can_be_memory_operand(ArchOpcode::X64Cmp32 as u32, node, left, effect_level) {
                        visit_compare_with_memory_operand(selector, ArchOpcode::X64Cmp32 as u32, left, root, cont);
                        return;
                    }
                    visit_compare(selector, ArchOpcode::X64Cmp32 as u32, g.use_register(left), root, cont);
                    return;
                }
                let opcode = ArchOpcode::X64Cmp32 as u32 | AddressingModeField::encode(AddressingMode::Mode_Root);
                visit_compare(
                    selector,
                    opcode,
                    g.temp_immediate(MacroAssemblerBase::root_register_offset_for_root_index(root_index)),
                    g.use_register(left),
                    cont,
                );
                return;
            }
        }
    }
    visit_word_compare(selector, node, ArchOpcode::X64Cmp32 as u32, cont);
}

/// Matches a 32-bit value that is compared with several constants, like in a
/// check for one of several maps: {value} is (x == c1) | (x == c2) | ...
/// Without this, each comparison would be materialized in a register.
pub unsafe fn try_visit_word32_equals_any(
    mut selector: Ptr<InstructionSelector>,
    user: OpIndex,
    value: OpIndex,
    cont: Ptr<FlagsContinuation>,
) -> bool {
    if cont.is_select() {
        return false;
    }
    rt::object!(SmallVector<OpIndex, 8>, constants = <SmallVector<OpIndex, 8>>::construct());
    let mut left = OpIndex::new();
    let mut collect = TryVisitWord32EqualsAnyClosure { selector: selector.p(), left: left.p(), constants };
    if !collect.call(collect.p(), user, value) {
        return false;
    }
    let g = X64OperandGenerator::new(selector);
    rt::local!(inputs, [InstructionOperand; 10]);
    rt::construct_array(inputs.cast::<InstructionOperand>(), rt::len(inputs), |e_1| {
        *e_1.m() = InstructionOperand::new()
    });
    let mut input_count: usize = 0;
    // The inputs are still read after the temporary register was written.
    *inputs.cast::<InstructionOperand>().add(input_count).m() = g.use_unique_register(left);
    input_count = input_count.wrapping_add(1);
    *inputs.cast::<InstructionOperand>().add(input_count).m() = g.temp_immediate(constants.size() as i32);
    input_count = input_count.wrapping_add(1);
    for constant in rt::values(constants.begin_mut(), constants.end_mut()) {
        *inputs.cast::<InstructionOperand>().add(input_count).m() = if g.can_be_immediate(constant) {
            g.use_immediate_op_index(constant)
        } else {
            g.use_unique_register(constant)
        };
        input_count = input_count.wrapping_add(1);
    }
    let mut temps: [InstructionOperand; 1] = [g.temp_register()];
    cont.overwrite_and_negate_if_equal(FlagsCondition::Equal);
    selector.emit_with_continuation_usize_usize(
        ArchOpcode::X64Cmp32Any as u32,
        0,
        Ptr::null(),
        input_count,
        inputs.cast(),
        arraysize!(temps),
        temps.p().cast(),
        cont,
    );
    true
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryVisitWord32EqualsAnyClosure {
    pub selector: Ptr<Ptr<InstructionSelector>>,
    pub left: Ptr<OpIndex>,
    pub constants: Ptr<SmallVector<OpIndex, 8>>,
}

impl TryVisitWord32EqualsAnyClosure {
    #[inline]
    pub unsafe fn call(&self, self_: Ptr<Self>, user: OpIndex, node: OpIndex) -> bool {
        if !(*self.selector).can_cover(user, node) {
            return false;
        }
        let op = (*self.selector).get(V::from_op_index(node));
        if op.is_op_mask_t::<{ OP_MASK_T_MASK_281470681743615 }, { OpMaskT::<WordBinopOp, 0xffff000000ff, 21474836545>::VALUE }>() {
            return self_.call(self_, node, op.input(0)) && self_.call(self_, node, op.input(1));
        }
        let equal = op.try_cast::<ComparisonOp, { OperationT::<ComparisonOp>::OPCODE as u8 }>();
        if equal.is_null()
            || !matches!(equal.kind, ComparisonOpKind::Equal)
            || ne(equal.rep.map_tagged_to_word().base, RegisterRepresentation::word32().base)
            || !(*self.selector)
                .get(V::<AnyOrNone>::from_v_any(equal.right::<Any>()))
                .is::<{ OPERATION_T_OPCODE as u8 }>()
        {
            return false;
        }
        if self.left.valid() && (*self.left).ne(equal.left::<Any>().base) {
            return false;
        }
        if self.constants.size() == 8 {
            return false;
        }
        *self.left.m() = equal.left::<Any>().base;
        self.constants.push_back(equal.right::<Any>().base);
        true
    }
}

pub unsafe fn visit_compare_zero(
    selector: Ptr<InstructionSelector>,
    mut user: OpIndex,
    mut node: OpIndex,
    mut opcode: u32,
    cont: Ptr<FlagsContinuation>,
) {
    let g = X64OperandGenerator::new(selector);
    let op = selector.turboshaft_graph().get_mut(node);
    if cont.is_branch()
        && (matches!(cont.condition(), FlagsCondition::NotEqual) || matches!(cont.condition(), FlagsCondition::Equal))
    {
        let binop = op.try_cast::<WordBinopOp, { OperationT::<WordBinopOp>::OPCODE as u8 }>();
        if !binop.is_null() {
            if selector.is_only_user_of_node_in_same_block(user, node) {
                let is64 = eq(binop.rep.base.base, WordRepresentation::word64().base.base);
                match binop.kind {
                    WordBinopOpKind::Add => {
                        visit_binop_with_cont(
                            selector,
                            node,
                            if is64 { ArchOpcode::X64Add } else { ArchOpcode::X64Add32 } as u32,
                            cont,
                        );
                        return;
                    }
                    WordBinopOpKind::Sub => {
                        visit_binop_with_cont(
                            selector,
                            node,
                            if is64 { ArchOpcode::X64Sub } else { ArchOpcode::X64Sub32 } as u32,
                            cont,
                        );
                        return;
                    }
                    WordBinopOpKind::BitwiseAnd => {
                        visit_binop_with_cont(
                            selector,
                            node,
                            if is64 { ArchOpcode::X64And } else { ArchOpcode::X64And32 } as u32,
                            cont,
                        );
                        return;
                    }
                    WordBinopOpKind::BitwiseOr => {
                        visit_binop_with_cont(
                            selector,
                            node,
                            if is64 { ArchOpcode::X64Or } else { ArchOpcode::X64Or32 } as u32,
                            cont,
                        );
                        return;
                    }
                    _ => {}
                }
            }
        } else {
            let shift = op.try_cast::<ShiftOp, { OperationT::<ShiftOp>::OPCODE as u8 }>();
            if !shift.is_null() {
                if selector.is_only_user_of_node_in_same_block(user, node) {
                    let is64 = eq(shift.rep.base.base, WordRepresentation::word64().base.base);
                    match shift.kind {
                        ShiftOpKind::ShiftLeft => {
                            if try_visit_word_shift(
                                selector,
                                node,
                                if is64 { 64 } else { 32 },
                                if is64 { ArchOpcode::X64Shl } else { ArchOpcode::X64Shl32 },
                                cont,
                            ) {
                                return;
                            }
                        }
                        ShiftOpKind::ShiftRightLogical => {
                            if try_visit_word_shift(
                                selector,
                                node,
                                if is64 { 64 } else { 32 },
                                if is64 { ArchOpcode::X64Shr } else { ArchOpcode::X64Shr32 },
                                cont,
                            ) {
                                return;
                            }
                        }
                        _ => {}
                    }
                }
            }
        }
    }
    let effect_level = selector.get_effect_level_with_cont(node, cont);
    if opcode == ArchOpcode::X64Cmp32 as u32 {
        user = skip_truncations_and_bitcasts(selector, user, node.p());
    }
    let load = selector.try_cast::<LoadOp, { OperationT::<LoadOp>::OPCODE as u8 }>(V::from_op_index(node));
    if !load.is_null() {
        if eq_memory_representation(load.loaded_rep, MemoryRepresentation::int8())
            || eq_memory_representation(load.loaded_rep, MemoryRepresentation::uint8())
        {
            if opcode == ArchOpcode::X64Cmp32 as u32 {
                opcode = ArchOpcode::X64Cmp8 as u32;
            } else if opcode == ArchOpcode::X64Test32 as u32 {
                opcode = ArchOpcode::X64Test8 as u32;
            }
        } else if eq_memory_representation(load.loaded_rep, MemoryRepresentation::int16())
            || eq_memory_representation(load.loaded_rep, MemoryRepresentation::uint16())
        {
            if opcode == ArchOpcode::X64Cmp32 as u32 {
                opcode = ArchOpcode::X64Cmp16 as u32;
            } else if opcode == ArchOpcode::X64Test32 as u32 {
                opcode = ArchOpcode::X64Test16 as u32;
            }
        }
    }
    if user.valid() && g.can_be_memory_operand(opcode, user, node, effect_level) {
        visit_compare_with_memory_operand(selector, opcode, node, g.temp_immediate(0), cont);
    } else {
        visit_compare(selector, opcode, g.use_(node), g.temp_immediate(0), cont);
    }
}

/// Shared routine for multiple float32 compare operations (inputs commuted).
pub unsafe fn visit_float32_compare(selector: Ptr<InstructionSelector>, node: OpIndex, cont: Ptr<FlagsContinuation>) {
    let op = (*selector).cast::<ComparisonOp>(V::from_op_index(node));
    let opcode =
        if selector.is_supported(CpuFeature::AVX) { ArchOpcode::AVXFloat32Cmp } else { ArchOpcode::SSEFloat32Cmp }
            as u32;
    visit_compare_op_index(selector, opcode, op.right::<Any>().base, op.left::<Any>().base, cont, false);
}

/// Shared routine for multiple float64 compare operations (inputs commuted).
pub unsafe fn visit_float64_compare(selector: Ptr<InstructionSelector>, node: OpIndex, cont: Ptr<FlagsContinuation>) {
    let op = (*selector).cast::<ComparisonOp>(V::from_op_index(node));
    let opcode =
        if selector.is_supported(CpuFeature::AVX) { ArchOpcode::AVXFloat64Cmp } else { ArchOpcode::SSEFloat64Cmp }
            as u32;
    visit_compare_op_index(selector, opcode, op.right::<Any>().base, op.left::<Any>().base, cont, false);
}

/// Shared routine for Word32/Word64 Atomic Binops
pub unsafe fn visit_atomic_binop(
    selector: Ptr<InstructionSelector>,
    node: OpIndex,
    opcode: ArchOpcode,
    width: AtomicWidth,
    access_kind: MemoryAccessKind,
) {
    let atomic_op = (*selector).cast::<AtomicRMWOp>(V::from_op_index(node));
    let g = X64OperandGenerator::new(selector);
    let mut addressing_mode = AddressingMode::Mode_None;
    let mut inputs: [InstructionOperand; 3] = [
        g.use_unique_register(atomic_op.value()),
        g.use_unique_register(atomic_op.base().base),
        g.get_effective_index_operand(atomic_op.index().base, addressing_mode.p()),
    ];
    let mut outputs: [InstructionOperand; 1] = [g.define_as_fixed(node, RAX)];
    let mut temps: [InstructionOperand; 1] = [g.temp_register()];
    let mut code = opcode as u32 | AddressingModeField::encode(addressing_mode) | AtomicWidthField::encode(width);
    if matches!(access_kind, MemoryAccessKind::Trapping) {
        code |= AccessModeField::encode(MemoryAccessMode::MemoryAccessTrapping);
    }
    selector.emit_u32_usize(
        code,
        arraysize!(outputs),
        outputs.p().cast(),
        arraysize!(inputs),
        inputs.p().cast(),
        arraysize!(temps),
        temps.p().cast(),
    );
}

/// Shared routine for Word32/Word64 Atomic CmpExchg
pub unsafe fn visit_atomic_compare_exchange(
    selector: Ptr<InstructionSelector>,
    node: OpIndex,
    opcode: ArchOpcode,
    width: AtomicWidth,
    access_kind: MemoryAccessKind,
) {
    let atomic_op = (*selector).cast::<AtomicRMWOp>(V::from_op_index(node));
    let g = X64OperandGenerator::new(selector);
    let mut addressing_mode = AddressingMode::Mode_None;
    let mut inputs: [InstructionOperand; 4] = [
        g.use_fixed(atomic_op.expected().value(), RAX),
        g.use_unique_register(atomic_op.value()),
        g.use_unique_register(atomic_op.base().base),
        g.get_effective_index_operand(atomic_op.index().base, addressing_mode.p()),
    ];
    rt::object!(SmallVector<InstructionOperand, 3>, temps = <SmallVector<InstructionOperand, 3>>::construct());
    if matches!(opcode, ArchOpcode::AtomicCompareExchangeWithWriteBarrier) {
        temps.push_back(g.temp_register());
        temps.push_back(g.temp_register());
        temps.push_back(g.temp_register());
    }
    let mut outputs: [InstructionOperand; 1] = [g.define_as_fixed(node, RAX)];
    let mut code = opcode as u32 | AddressingModeField::encode(addressing_mode) | AtomicWidthField::encode(width);
    if matches!(access_kind, MemoryAccessKind::Trapping) {
        code |= AccessModeField::encode(MemoryAccessMode::MemoryAccessTrapping);
    }
    selector.emit_u32_usize(
        code,
        arraysize!(outputs),
        outputs.p().cast(),
        arraysize!(inputs),
        inputs.p().cast(),
        temps.size(),
        temps.data_mut(),
    );
}

impl InstructionSelector {
    /// Shared routine for word comparison against zero.
    pub unsafe fn visit_word_compare_zero(&self, mut user: OpIndex, mut value: OpIndex, cont: Ptr<FlagsContinuation>) {
        // Try to combine with comparisons against 0 by simply inverting the branch.
        self.consume_equal_zero(user.p(), value.p(), cont);
        if self.can_cover(user, value) {
            let value_op = self.get(V::from_op_index(value));
            let comparison = value_op.try_cast::<ComparisonOp, { OperationT::<ComparisonOp>::OPCODE as u8 }>();
            if !comparison.is_null() {
                if matches!(comparison.kind, ComparisonOpKind::Equal) {
                    match comparison.rep.map_tagged_to_word().value() {
                        RegisterRepresentationEnum::Word32 => {
                            cont.overwrite_and_negate_if_equal(FlagsCondition::Equal);
                            visit_word32_equal_impl(self.p(), value, cont);
                            return;
                        }
                        RegisterRepresentationEnum::Word64 => {
                            cont.overwrite_and_negate_if_equal(FlagsCondition::Equal);
                            if self.match_integral_zero(comparison.right::<Any>()) {
                                // Try to combine the branch with a comparison.
                                if self.can_cover(value, comparison.left::<Any>().base) {
                                    let left_op = self.get(V::<AnyOrNone>::from_v_any(comparison.left::<Any>()));
                                    if left_op.is_op_mask_t::<{ OP_MASK_T_MASK_281470681743615 }, { OpMaskT::<WordBinopOp, 0xffff000000ff, 1129576398913>::VALUE }>() {
                                        visit_word_compare(self.p(), comparison.left::<Any>().base, ArchOpcode::X64Cmp as u32, cont);
                                        return;
                                    } else if left_op.is_op_mask_t::<{ OP_MASK_T_MASK_281470681743615 }, { OpMaskT::<WordBinopOp, 0xffff000000ff, 1116691497025>::VALUE }>() {
                                        visit_word_compare(self.p(), comparison.left::<Any>().base, ArchOpcode::X64Test as u32, cont);
                                        return;
                                    }
                                }
                                visit_compare_zero(self.p(), value, comparison.left::<Any>().base, ArchOpcode::X64Cmp as u32, cont);
                                return;
                            }
                            visit_word64_equal_impl(self.p(), value, cont);
                            return;
                        }
                        RegisterRepresentationEnum::Float32 => {
                            cont.overwrite_and_negate_if_equal(FlagsCondition::UnorderedEqual);
                            visit_float32_compare(self.p(), value, cont);
                            return;
                        }
                        RegisterRepresentationEnum::Float64 => {
                            let is_self_compare = comparison.left::<Any>().eq(comparison.right::<Any>().base);
                            cont.overwrite_and_negate_if_equal(if is_self_compare { FlagsCondition::IsNotNaN } else { FlagsCondition::UnorderedEqual });
                            visit_float64_compare(self.p(), value, cont);
                            return;
                        }
                        _ => {}
                    }
                } else {
                    match comparison.rep.map_tagged_to_word().value() {
                        RegisterRepresentationEnum::Word32 => {
                            cont.overwrite_and_negate_if_equal(self.get_comparison_flag_condition(comparison));
                            visit_word_compare(self.p(), value, ArchOpcode::X64Cmp32 as u32, cont);
                            return;
                        }
                        RegisterRepresentationEnum::Word64 => {
                            cont.overwrite_and_negate_if_equal(self.get_comparison_flag_condition(comparison));
                            visit_word_compare(self.p(), value, ArchOpcode::X64Cmp as u32, cont);
                            return;
                        }
                        RegisterRepresentationEnum::Float32 => {
                            if matches!(comparison.kind, ComparisonOpKind::SignedLessThan) {
                                cont.overwrite_and_negate_if_equal(FlagsCondition::UnsignedGreaterThan);
                                visit_float32_compare(self.p(), value, cont);
                                return;
                            } else {
    rt::dcheck!(matches!(comparison.kind, ComparisonOpKind::SignedLessThanOrEqual));
                                cont.overwrite_and_negate_if_equal(FlagsCondition::UnsignedGreaterThanOrEqual);
                                visit_float32_compare(self.p(), value, cont);
                                return;
                            }
                        }
                        RegisterRepresentationEnum::Float64 => {
                            if matches!(comparison.kind, ComparisonOpKind::SignedLessThan) {
                                if self.match_zero(comparison.left::<Any>()) {
                                    let right = self.get(V::<AnyOrNone>::from_v_any(comparison.right::<Any>()));
                                    if right.is_op_mask_t::<{ OP_MASK_T_MASK_281470681743615 }, { OpMaskT::<FloatUnaryOp, 0xffff000000ff, 3298534883402>::VALUE }>() {
                                        // This matches the pattern
                                        //
                                        //   Float64LessThan(#0.0, Float64Abs(x))
                                        //
                                        // which TurboFan generates for number_to_boolean in the general
                                        // case, and which evaluates to false if x is 0, -0 or NaN. We
                                        // can compile this to a simple (v)ucomisd using not_equal
                                        // flags condition, which avoids the costly Float64Abs.
                                        cont.overwrite_and_negate_if_equal(FlagsCondition::NotEqual);
                                        let opcode = if self.is_supported(CpuFeature::AVX) { ArchOpcode::AVXFloat64Cmp } else { ArchOpcode::SSEFloat64Cmp } as u32;
                                        visit_compare_op_index(self.p(), opcode, comparison.left::<Any>().base, (*right).cast::<FloatUnaryOp>().input().base, cont, false);
                                        return;
                                    }
                                }
                                cont.overwrite_and_negate_if_equal(FlagsCondition::UnsignedGreaterThan);
                                visit_float64_compare(self.p(), value, cont);
                                return;
                            } else {
    rt::dcheck!(matches!(comparison.kind, ComparisonOpKind::SignedLessThanOrEqual));
                                cont.overwrite_and_negate_if_equal(FlagsCondition::UnsignedGreaterThanOrEqual);
                                visit_float64_compare(self.p(), value, cont);
                                return;
                            }
                        }
                        _ => {}
                    }
                }
            } else if value_op.is_op_mask_t::<{ OP_MASK_T_MASK_281470681743615 }, { OpMaskT::<WordBinopOp, 0xffff000000ff, 30064771137>::VALUE }>() {
                visit_word_compare(self.p(), value, ArchOpcode::X64Cmp32 as u32, cont);
                return;
            } else if value_op.is_op_mask_t::<{ OP_MASK_T_MASK_281470681743615 }, { OpMaskT::<WordBinopOp, 0xffff000000ff, 17179869249>::VALUE }>() {
                visit_word_compare(self.p(), value, ArchOpcode::X64Test32 as u32, cont);
                return;
            } else if value_op.is_op_mask_t::<{ OP_MASK_T_MASK_281470681743615 }, { OpMaskT::<WordBinopOp, 0xffff000000ff, 21474836545>::VALUE }>() {
                if try_visit_word32_equals_any(self.p(), user, value, cont) {
                    return;
                }
            } else {
                let projection = value_op.try_cast::<ProjectionOp, { OperationT::<ProjectionOp>::OPCODE as u8 }>();
                if !projection.is_null() {
                    // Check if this is the overflow output projection of an
                    // overflow_checked_binop operation.
                    if projection.index == 1 {
                        // We cannot combine the overflow_checked_binop operation with this branch
                        // unless the 0th projection (the use of the actual value of the
                        // operation is either {OpIndex::invalid()}, which means there's no use
                        // of the actual value, or was already defined, which means it is
                        // scheduled *AFTER* this branch).
                        let node = projection.input().base;
                        let binop = self.try_cast::<OverflowCheckedBinopOp, { OperationT::<OverflowCheckedBinopOp>::OPCODE as u8 }>(V::from_op_index(node));
                        if !binop.is_null() && self.can_do_branch_if_overflow_fusion(node) {
                            let is64 = eq(binop.rep.base.base, WordRepresentation::word64().base.base);
                            cont.overwrite_and_negate_if_equal(FlagsCondition::Overflow);
                            match binop.kind {
                                OverflowCheckedBinopOpKind::SignedAdd => {
                                    visit_binop_with_cont(self.p(), node, if is64 { ArchOpcode::X64Add } else { ArchOpcode::X64Add32 } as u32, cont);
                                    return;
                                }
                                OverflowCheckedBinopOpKind::SignedSub => {
                                    visit_binop_with_cont(self.p(), node, if is64 { ArchOpcode::X64Sub } else { ArchOpcode::X64Sub32 } as u32, cont);
                                    return;
                                }
                                OverflowCheckedBinopOpKind::SignedMul => {
                                    visit_binop_with_cont(self.p(), node, if is64 { ArchOpcode::X64Imul } else { ArchOpcode::X64Imul32 } as u32, cont);
                                    return;
                                }
                            }
                        }
                    }
                } else if value_op.is::<{ OperationT::<StackPointerGreaterThanOp>::OPCODE as u8 }>() {
                    cont.overwrite_and_negate_if_equal(STACK_POINTER_GREATER_THAN_CONDITION);
                    self.visit_stack_pointer_greater_than_with_cont(value, cont);
                    return;
                }
            }
        }
        // Branch could not be combined with a compare, emit compare against 0.
        visit_compare_zero(self.p(), user, value, ArchOpcode::X64Cmp32 as u32, cont);
    }

    pub unsafe fn visit_switch(&self, node: OpIndex, sw: Ptr<SwitchInfo>) {
        let g = X64OperandGenerator::new(self.p());
        let op = (*self).cast::<SwitchOp>(V::from_op_index(node));
        rt::dcheck!(INPUT_COUNT_1 == 1);
        let value_operand = g.use_register(op.input().base);
        // Emit either ArchTableSwitch or ArchBinarySearchSwitch.
        if !matches!(self.enable_switch_jump_table, EnableSwitchJumpTable::DisableSwitchJumpTable) {
            let table_space_cost: usize = 4usize.wrapping_add(sw.value_range());
            let table_time_cost: usize = 3;
            let lookup_space_cost: usize = 3usize.wrapping_add(2usize.wrapping_mul(sw.case_count()));
            let lookup_time_cost = sw.case_count();
            if sw.case_count() > 4
                && table_space_cost.wrapping_add(3 * table_time_cost)
                    <= lookup_space_cost.wrapping_add(3usize.wrapping_mul(lookup_time_cost))
                && sw.min_value() > i32::MIN
                && sw.value_range() <= MAX_TABLE_SWITCH_VALUE_RANGE
            {
                let mut index_operand = g.temp_register();
                if sw.min_value() != 0 {
                    // The leal automatically zero extends, so result is a valid 64-bit
                    // index.
                    self.emit_u32_2_instruction_operands(
                        ArchOpcode::X64Lea32 as u32 | AddressingModeField::encode(AddressingMode::Mode_MRI),
                        index_operand,
                        value_operand,
                        g.temp_immediate(sw.min_value().wrapping_neg()),
                        0,
                        Ptr::null(),
                    );
                } else {
                    // Zero extend, because we use it as 64-bit index into the jump table.
                    if self.zero_extends_word32_to_word64(op.input().base, 0) {
                        // Input value has already been zero-extended.
                        index_operand = value_operand;
                    } else {
                        self.emit_u32_instruction_operand(
                            ArchOpcode::X64Movl as u32,
                            index_operand,
                            value_operand,
                            0,
                            Ptr::null(),
                        );
                    }
                }
                // Generate a table lookup.
                self.emit_table_switch(sw, index_operand.p());
                return;
            }
        }
        // Generate a tree of conditional jumps.
        self.emit_binary_search_switch(sw, value_operand.p());
    }
}

pub const MAX_TABLE_SWITCH_VALUE_RANGE: usize = 2 << 16;

impl InstructionSelector {
    pub unsafe fn visit_word32_equal(&self, node: OpIndex) {
        let mut cont = FlagsContinuation::for_set(FlagsCondition::Equal, node);
        let equal = (*self).cast::<ComparisonOp>(V::from_op_index(node));
        rt::dcheck!(matches!(equal.kind, ComparisonOpKind::Equal));
        rt::dcheck!(
            eq(equal.rep.base, RegisterRepresentation::word32().base)
                || eq(equal.rep.base, RegisterRepresentation::tagged().base)
        );
        if self.match_integral_zero(equal.right::<Any>()) {
            self.visit_word_compare_zero(node, equal.left::<Any>().base, cont.p());
            return;
        }
        visit_word32_equal_impl(self.p(), node, cont.p());
    }

    pub unsafe fn visit_int32_less_than(&self, node: OpIndex) {
        let mut cont = FlagsContinuation::for_set(FlagsCondition::SignedLessThan, node);
        visit_word_compare(self.p(), node, ArchOpcode::X64Cmp32 as u32, cont.p());
    }

    pub unsafe fn visit_int32_less_than_or_equal(&self, node: OpIndex) {
        let mut cont = FlagsContinuation::for_set(FlagsCondition::SignedLessThanOrEqual, node);
        visit_word_compare(self.p(), node, ArchOpcode::X64Cmp32 as u32, cont.p());
    }

    pub unsafe fn visit_uint32_less_than(&self, node: OpIndex) {
        let mut cont = FlagsContinuation::for_set(FlagsCondition::UnsignedLessThan, node);
        visit_word_compare(self.p(), node, ArchOpcode::X64Cmp32 as u32, cont.p());
    }

    pub unsafe fn visit_uint32_less_than_or_equal(&self, node: OpIndex) {
        let mut cont = FlagsContinuation::for_set(FlagsCondition::UnsignedLessThanOrEqual, node);
        visit_word_compare(self.p(), node, ArchOpcode::X64Cmp32 as u32, cont.p());
    }

    pub unsafe fn visit_word64_equal(&self, node: OpIndex) {
        let mut cont = FlagsContinuation::for_set(FlagsCondition::Equal, node);
        let equal = (*self).cast::<ComparisonOp>(V::from_op_index(node));
        rt::dcheck!(matches!(equal.kind, ComparisonOpKind::Equal));
        rt::dcheck!(
            eq(equal.rep.base, RegisterRepresentation::word64().base)
                || eq(equal.rep.base, RegisterRepresentation::tagged().base)
        );
        if self.match_integral_zero(equal.right::<Any>()) {
            if self.can_cover(node, equal.left::<Any>().base) {
                let left_op = self.get(V::<AnyOrNone>::from_v_any(equal.left::<Any>()));
                if left_op.is_op_mask_t::<{ OP_MASK_T_MASK_281470681743615 }, { OpMaskT::<WordBinopOp, 0xffff000000ff, 1129576398913>::VALUE }>() {
                    visit_word_compare(self.p(), equal.left::<Any>().base, ArchOpcode::X64Cmp as u32, cont.p());
                    return;
                } else if left_op.is_op_mask_t::<{ OP_MASK_T_MASK_281470681743615 }, { OpMaskT::<WordBinopOp, 0xffff000000ff, 1116691497025>::VALUE }>() {
                    visit_word_compare(self.p(), equal.left::<Any>().base, ArchOpcode::X64Test as u32, cont.p());
                    return;
                }
            }
        }
        visit_word64_equal_impl(self.p(), node, cont.p());
    }

    pub unsafe fn visit_int32_add_with_overflow(&self, node: OpIndex) {
        let ovf = self.find_projection(node, 1);
        if ovf.valid() {
            let mut cont = FlagsContinuation::for_set(FlagsCondition::Overflow, ovf.value());
            visit_binop_with_cont(self.p(), node, ArchOpcode::X64Add32 as u32, cont.p());
            return;
        }
        rt::local!(cont = FlagsContinuation::construct());
        visit_binop_with_cont(self.p(), node, ArchOpcode::X64Add32 as u32, cont);
    }

    pub unsafe fn visit_int32_sub_with_overflow(&self, node: OpIndex) {
        let ovf = self.find_projection(node, 1);
        if ovf.valid() {
            let mut cont = FlagsContinuation::for_set(FlagsCondition::Overflow, ovf.value());
            visit_binop_with_cont(self.p(), node, ArchOpcode::X64Sub32 as u32, cont.p());
            return;
        }
        rt::local!(cont = FlagsContinuation::construct());
        visit_binop_with_cont(self.p(), node, ArchOpcode::X64Sub32 as u32, cont);
    }

    pub unsafe fn visit_int64_less_than(&self, node: OpIndex) {
        let mut cont = FlagsContinuation::for_set(FlagsCondition::SignedLessThan, node);
        visit_word_compare(self.p(), node, ArchOpcode::X64Cmp as u32, cont.p());
    }

    pub unsafe fn visit_int64_less_than_or_equal(&self, node: OpIndex) {
        let mut cont = FlagsContinuation::for_set(FlagsCondition::SignedLessThanOrEqual, node);
        visit_word_compare(self.p(), node, ArchOpcode::X64Cmp as u32, cont.p());
    }

    pub unsafe fn visit_uint64_less_than(&self, node: OpIndex) {
        let mut cont = FlagsContinuation::for_set(FlagsCondition::UnsignedLessThan, node);
        visit_word_compare(self.p(), node, ArchOpcode::X64Cmp as u32, cont.p());
    }

    pub unsafe fn visit_uint64_less_than_or_equal(&self, node: OpIndex) {
        let mut cont = FlagsContinuation::for_set(FlagsCondition::UnsignedLessThanOrEqual, node);
        visit_word_compare(self.p(), node, ArchOpcode::X64Cmp as u32, cont.p());
    }

    pub unsafe fn visit_float32_equal(&self, node: OpIndex) {
        let mut cont = FlagsContinuation::for_set(FlagsCondition::UnorderedEqual, node);
        visit_float32_compare(self.p(), node, cont.p());
    }

    pub unsafe fn visit_float32_less_than(&self, node: OpIndex) {
        let mut cont = FlagsContinuation::for_set(FlagsCondition::UnsignedGreaterThan, node);
        visit_float32_compare(self.p(), node, cont.p());
    }

    pub unsafe fn visit_float32_less_than_or_equal(&self, node: OpIndex) {
        let mut cont = FlagsContinuation::for_set(FlagsCondition::UnsignedGreaterThanOrEqual, node);
        visit_float32_compare(self.p(), node, cont.p());
    }

    pub unsafe fn visit_float64_equal(&self, node: OpIndex) {
        let op = (*self).cast::<ComparisonOp>(V::from_op_index(node));
        let is_self_compare = op.left::<Any>().eq(op.right::<Any>().base);
        let mut cont = FlagsContinuation::for_set(
            if is_self_compare { FlagsCondition::IsNotNaN } else { FlagsCondition::UnorderedEqual },
            node,
        );
        visit_float64_compare(self.p(), node, cont.p());
    }

    pub unsafe fn visit_float64_less_than(&self, node: OpIndex) {
        // Check for the pattern
        //
        //   Float64LessThan(#0.0, Float64Abs(x))
        //
        // which TurboFan generates for number_to_boolean in the general case,
        // and which evaluates to false if x is 0, -0 or NaN. We can compile
        // this to a simple (v)ucomisd using not_equal flags condition, which
        // avoids the costly Float64Abs.
        let cmp = (*self).cast::<ComparisonOp>(V::from_op_index(node));
        rt::dcheck!(eq(cmp.rep.base, RegisterRepresentation::float64().base));
        rt::dcheck!(matches!(cmp.kind, ComparisonOpKind::SignedLessThan));
        if self.match_zero(cmp.left::<Any>()) {
            let right_op = self.try_cast_op_mask_t::<FloatUnaryOp, { OP_MASK_T_MASK_281470681743615 }, { OpMaskT::<FloatUnaryOp, 0xffff000000ff, 3298534883402>::VALUE }>(V::<AnyOrNone>::from_v_any(cmp.right::<Any>()));
            if !right_op.is_null() {
                let mut cont = FlagsContinuation::for_set(FlagsCondition::NotEqual, node);
                let opcode = if self.is_supported(CpuFeature::AVX) {
                    ArchOpcode::AVXFloat64Cmp
                } else {
                    ArchOpcode::SSEFloat64Cmp
                } as u32;
                visit_compare_op_index(
                    self.p(),
                    opcode,
                    cmp.left::<Any>().base,
                    right_op.input().base,
                    cont.p(),
                    false,
                );
                return;
            }
        }
        let mut cont = FlagsContinuation::for_set(FlagsCondition::UnsignedGreaterThan, node);
        visit_float64_compare(self.p(), node, cont.p());
    }

    pub unsafe fn visit_float64_less_than_or_equal(&self, node: OpIndex) {
        let mut cont = FlagsContinuation::for_set(FlagsCondition::UnsignedGreaterThanOrEqual, node);
        visit_float64_compare(self.p(), node, cont.p());
    }

    pub unsafe fn visit_bitcast_word32_pair_to_float64(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let bitcast = (*self).cast::<BitcastWord32PairToFloat64Op>(V::from_op_index(node));
        let hi = bitcast.high_word32().base;
        let lo = bitcast.low_word32().base;
        // TODO(nicohartmann@): We could try to emit a better sequence here.
        let zero = self.sequence().add_immediate(Ptr::to(&mut Constant::from_f64(0.0))).base;
        let temp = g.temp_double_register();
        self.emit_u32_2_instruction_operands(
            ArchOpcode::SSEFloat64InsertHighWord32 as u32,
            temp,
            zero,
            g.use_(hi),
            0,
            Ptr::null(),
        );
        self.emit_u32_2_instruction_operands(
            ArchOpcode::SSEFloat64InsertLowWord32 as u32,
            g.define_same_as_first(node),
            temp,
            g.use_(lo),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_float64_silence_nan(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = (*self).cast::<FloatUnaryOp>(V::from_op_index(node));
        rt::dcheck!(INPUT_COUNT_1 == 1);
        self.emit_u32_instruction_operand(
            ArchOpcode::SSEFloat64SilenceNaN as u32,
            g.define_same_as_first(node),
            g.use_register(op.input().base),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_memory_barrier(&self, node: OpIndex) {
        let order = (*self).cast::<MemoryBarrierOp>(V::from_op_index(node)).memory_order;
        // x64 is no weaker than release-acquire and only needs to emit an
        // instruction for SeqCst memory barriers.
        if order == atomic_memory_order::SEQ_CST {
            let g = X64OperandGenerator::new(self.p());
            self.emit_u32(ArchOpcode::X64MFence as u32, g.no_output(), 0, Ptr::null());
        }
        // DCHECK_EQ(AtomicMemoryOrder::ACQ_REL, order);
    }

    pub unsafe fn visit_word32_atomic_load(&self, node: OpIndex) {
        let load_rep = self.load_view(node).loaded_rep();
        rt::dcheck!(
            is_integral(load_rep.representation())
                || is_any_tagged(load_rep.representation())
                || can_be_compressed_pointer(load_rep.representation())
        );
        rt::dcheck!(!matches!(load_rep.representation(), MachineRepresentation::Word64));
        rt::dcheck!(!load_rep.IsMapWord());
        // The memory order is ignored as both acquire and sequentially consistent
        // loads can emit MOV.
        // https://www.cl.cam.ac.uk/~pes20/cpp/cpp0xmappings.html
        self.visit_load_with_value(node, node, get_load_opcode(load_rep) as u32);
    }

    pub unsafe fn visit_word64_atomic_load(&self, node: OpIndex) {
        let load_rep = self.load_view(node).loaded_rep();
        rt::dcheck!(!load_rep.IsMapWord());
        // The memory order is ignored as both acquire and sequentially consistent
        // loads can emit MOV.
        // https://www.cl.cam.ac.uk/~pes20/cpp/cpp0xmappings.html
        self.visit_load_with_value(node, node, get_load_opcode(load_rep) as u32);
    }

    pub unsafe fn visit_word32_atomic_store(&self, node: OpIndex) {
        let store = self.store_view(node);
        rt::dcheck!(!matches!(store.stored_rep().representation(), MachineRepresentation::Word64));
        rt::dcheck!(!can_be_tagged_or_compressed_pointer(store.stored_rep().representation()) || TAGGED_SIZE == 4);
        visit_store_common(self.p(), store.p());
    }

    pub unsafe fn visit_word64_atomic_store(&self, node: OpIndex) {
        let store = self.store_view(node);
        rt::dcheck!(!can_be_tagged_or_compressed_pointer(store.stored_rep().representation()) || TAGGED_SIZE == 8);
        visit_store_common(self.p(), store.p());
    }

    pub unsafe fn visit_word32_atomic_exchange(&self, node: OpIndex) {
        let atomic_op = (*self).cast::<AtomicRMWOp>(V::from_op_index(node));
        let mut opcode = ArchOpcode::ArchTailCallCodeObject;
        if eq_memory_representation(atomic_op.memory_rep, MemoryRepresentation::int8()) {
            opcode = ArchOpcode::AtomicExchangeInt8;
        } else if eq_memory_representation(atomic_op.memory_rep, MemoryRepresentation::uint8()) {
            opcode = ArchOpcode::AtomicExchangeUint8;
        } else if eq_memory_representation(atomic_op.memory_rep, MemoryRepresentation::int16()) {
            opcode = ArchOpcode::AtomicExchangeInt16;
        } else if eq_memory_representation(atomic_op.memory_rep, MemoryRepresentation::uint16()) {
            opcode = ArchOpcode::AtomicExchangeUint16;
        } else if eq_memory_representation(atomic_op.memory_rep, MemoryRepresentation::int32())
            || eq_memory_representation(atomic_op.memory_rep, MemoryRepresentation::uint32())
        {
            opcode = ArchOpcode::AtomicExchangeWord32;
        } else {
            unreachable!();
        }
        visit_atomic_exchange(self.p(), node, opcode, AtomicWidth::Word32, atomic_op.memory_access_kind);
    }

    pub unsafe fn visit_word64_atomic_exchange(&self, node: OpIndex) {
        let atomic_op = (*self).cast::<AtomicRMWOp>(V::from_op_index(node));
        let mut opcode = ArchOpcode::ArchTailCallCodeObject;
        if eq_memory_representation(atomic_op.memory_rep, MemoryRepresentation::uint8()) {
            opcode = ArchOpcode::AtomicExchangeUint8;
        } else if eq_memory_representation(atomic_op.memory_rep, MemoryRepresentation::uint16()) {
            opcode = ArchOpcode::AtomicExchangeUint16;
        } else if eq_memory_representation(atomic_op.memory_rep, MemoryRepresentation::uint32()) {
            opcode = ArchOpcode::AtomicExchangeWord32;
        } else if eq_memory_representation(atomic_op.memory_rep, MemoryRepresentation::uint64()) {
            opcode = ArchOpcode::X64Word64AtomicExchangeUint64;
        } else {
            unreachable!();
        }
        visit_atomic_exchange(self.p(), node, opcode, AtomicWidth::Word64, atomic_op.memory_access_kind);
    }

    pub unsafe fn visit_tagged_atomic_exchange(&self, node: OpIndex) {
        let atomic_op = (*self).cast::<AtomicRMWOp>(V::from_op_index(node));
        let width = AtomicWidth::Word32;
        visit_atomic_exchange(
            self.p(),
            node,
            ArchOpcode::AtomicExchangeWithWriteBarrier,
            width,
            atomic_op.memory_access_kind,
        );
    }

    pub unsafe fn visit_word32_atomic_compare_exchange(&self, node: OpIndex) {
        let atomic_op = (*self).cast::<AtomicRMWOp>(V::from_op_index(node));
        let mut opcode = ArchOpcode::ArchTailCallCodeObject;
        if eq_memory_representation(atomic_op.memory_rep, MemoryRepresentation::int8()) {
            opcode = ArchOpcode::AtomicCompareExchangeInt8;
        } else if eq_memory_representation(atomic_op.memory_rep, MemoryRepresentation::uint8()) {
            opcode = ArchOpcode::AtomicCompareExchangeUint8;
        } else if eq_memory_representation(atomic_op.memory_rep, MemoryRepresentation::int16()) {
            opcode = ArchOpcode::AtomicCompareExchangeInt16;
        } else if eq_memory_representation(atomic_op.memory_rep, MemoryRepresentation::uint16()) {
            opcode = ArchOpcode::AtomicCompareExchangeUint16;
        } else if eq_memory_representation(atomic_op.memory_rep, MemoryRepresentation::int32())
            || eq_memory_representation(atomic_op.memory_rep, MemoryRepresentation::uint32())
        {
            opcode = ArchOpcode::AtomicCompareExchangeWord32;
        } else {
            unreachable!();
        }
        visit_atomic_compare_exchange(self.p(), node, opcode, AtomicWidth::Word32, atomic_op.memory_access_kind);
    }

    pub unsafe fn visit_word64_atomic_compare_exchange(&self, node: OpIndex) {
        let atomic_op = (*self).cast::<AtomicRMWOp>(V::from_op_index(node));
        let mut opcode = ArchOpcode::ArchTailCallCodeObject;
        if eq_memory_representation(atomic_op.memory_rep, MemoryRepresentation::uint8()) {
            opcode = ArchOpcode::AtomicCompareExchangeUint8;
        } else if eq_memory_representation(atomic_op.memory_rep, MemoryRepresentation::uint16()) {
            opcode = ArchOpcode::AtomicCompareExchangeUint16;
        } else if eq_memory_representation(atomic_op.memory_rep, MemoryRepresentation::uint32()) {
            opcode = ArchOpcode::AtomicCompareExchangeWord32;
        } else if eq_memory_representation(atomic_op.memory_rep, MemoryRepresentation::uint64()) {
            opcode = ArchOpcode::X64Word64AtomicCompareExchangeUint64;
        } else {
            unreachable!();
        }
        visit_atomic_compare_exchange(self.p(), node, opcode, AtomicWidth::Word64, atomic_op.memory_access_kind);
    }

    pub unsafe fn visit_tagged_atomic_compare_exchange(&self, node: OpIndex) {
        let atomic_op = (*self).cast::<AtomicRMWOp>(V::from_op_index(node));
        let width = AtomicWidth::Word32;
        visit_atomic_compare_exchange(
            self.p(),
            node,
            ArchOpcode::AtomicCompareExchangeWithWriteBarrier,
            width,
            atomic_op.memory_access_kind,
        );
    }

    pub unsafe fn visit_word32_atomic_binary_operation(
        &self,
        node: OpIndex,
        int8_op: ArchOpcode,
        uint8_op: ArchOpcode,
        int16_op: ArchOpcode,
        uint16_op: ArchOpcode,
        word32_op: ArchOpcode,
    ) {
        let atomic_op = (*self).cast::<AtomicRMWOp>(V::from_op_index(node));
        let mut opcode = ArchOpcode::ArchTailCallCodeObject;
        if eq_memory_representation(atomic_op.memory_rep, MemoryRepresentation::int8()) {
            opcode = int8_op;
        } else if eq_memory_representation(atomic_op.memory_rep, MemoryRepresentation::uint8()) {
            opcode = uint8_op;
        } else if eq_memory_representation(atomic_op.memory_rep, MemoryRepresentation::int16()) {
            opcode = int16_op;
        } else if eq_memory_representation(atomic_op.memory_rep, MemoryRepresentation::uint16()) {
            opcode = uint16_op;
        } else if eq_memory_representation(atomic_op.memory_rep, MemoryRepresentation::int32())
            || eq_memory_representation(atomic_op.memory_rep, MemoryRepresentation::uint32())
        {
            opcode = word32_op;
        } else {
            unreachable!();
        }
        visit_atomic_binop(self.p(), node, opcode, AtomicWidth::Word32, atomic_op.memory_access_kind);
    }

    pub unsafe fn visit_word32_atomic_add(&self, node: OpIndex) {
        self.visit_word32_atomic_binary_operation(
            node,
            ArchOpcode::AtomicAddInt8,
            ArchOpcode::AtomicAddUint8,
            ArchOpcode::AtomicAddInt16,
            ArchOpcode::AtomicAddUint16,
            ArchOpcode::AtomicAddWord32,
        );
    }

    pub unsafe fn visit_word32_atomic_sub(&self, node: OpIndex) {
        self.visit_word32_atomic_binary_operation(
            node,
            ArchOpcode::AtomicSubInt8,
            ArchOpcode::AtomicSubUint8,
            ArchOpcode::AtomicSubInt16,
            ArchOpcode::AtomicSubUint16,
            ArchOpcode::AtomicSubWord32,
        );
    }

    pub unsafe fn visit_word32_atomic_and(&self, node: OpIndex) {
        self.visit_word32_atomic_binary_operation(
            node,
            ArchOpcode::AtomicAndInt8,
            ArchOpcode::AtomicAndUint8,
            ArchOpcode::AtomicAndInt16,
            ArchOpcode::AtomicAndUint16,
            ArchOpcode::AtomicAndWord32,
        );
    }

    pub unsafe fn visit_word32_atomic_or(&self, node: OpIndex) {
        self.visit_word32_atomic_binary_operation(
            node,
            ArchOpcode::AtomicOrInt8,
            ArchOpcode::AtomicOrUint8,
            ArchOpcode::AtomicOrInt16,
            ArchOpcode::AtomicOrUint16,
            ArchOpcode::AtomicOrWord32,
        );
    }

    pub unsafe fn visit_word32_atomic_xor(&self, node: OpIndex) {
        self.visit_word32_atomic_binary_operation(
            node,
            ArchOpcode::AtomicXorInt8,
            ArchOpcode::AtomicXorUint8,
            ArchOpcode::AtomicXorInt16,
            ArchOpcode::AtomicXorUint16,
            ArchOpcode::AtomicXorWord32,
        );
    }

    pub unsafe fn visit_word64_atomic_binary_operation(
        &self,
        node: OpIndex,
        uint8_op: ArchOpcode,
        uint16_op: ArchOpcode,
        uint32_op: ArchOpcode,
        word64_op: ArchOpcode,
    ) {
        let atomic_op = (*self).cast::<AtomicRMWOp>(V::from_op_index(node));
        let mut opcode = ArchOpcode::ArchTailCallCodeObject;
        if eq_memory_representation(atomic_op.memory_rep, MemoryRepresentation::uint8()) {
            opcode = uint8_op;
        } else if eq_memory_representation(atomic_op.memory_rep, MemoryRepresentation::uint16()) {
            opcode = uint16_op;
        } else if eq_memory_representation(atomic_op.memory_rep, MemoryRepresentation::uint32()) {
            opcode = uint32_op;
        } else if eq_memory_representation(atomic_op.memory_rep, MemoryRepresentation::uint64()) {
            opcode = word64_op;
        } else {
            unreachable!();
        }
        visit_atomic_binop(self.p(), node, opcode, AtomicWidth::Word64, atomic_op.memory_access_kind);
    }

    pub unsafe fn visit_word64_atomic_add(&self, node: OpIndex) {
        self.visit_word64_atomic_binary_operation(
            node,
            ArchOpcode::AtomicAddUint8,
            ArchOpcode::AtomicAddUint16,
            ArchOpcode::AtomicAddWord32,
            ArchOpcode::X64Word64AtomicAddUint64,
        );
    }

    pub unsafe fn visit_word64_atomic_sub(&self, node: OpIndex) {
        self.visit_word64_atomic_binary_operation(
            node,
            ArchOpcode::AtomicSubUint8,
            ArchOpcode::AtomicSubUint16,
            ArchOpcode::AtomicSubWord32,
            ArchOpcode::X64Word64AtomicSubUint64,
        );
    }

    pub unsafe fn visit_word64_atomic_and(&self, node: OpIndex) {
        self.visit_word64_atomic_binary_operation(
            node,
            ArchOpcode::AtomicAndUint8,
            ArchOpcode::AtomicAndUint16,
            ArchOpcode::AtomicAndWord32,
            ArchOpcode::X64Word64AtomicAndUint64,
        );
    }

    pub unsafe fn visit_word64_atomic_or(&self, node: OpIndex) {
        self.visit_word64_atomic_binary_operation(
            node,
            ArchOpcode::AtomicOrUint8,
            ArchOpcode::AtomicOrUint16,
            ArchOpcode::AtomicOrWord32,
            ArchOpcode::X64Word64AtomicOrUint64,
        );
    }

    pub unsafe fn visit_word64_atomic_xor(&self, node: OpIndex) {
        self.visit_word64_atomic_binary_operation(
            node,
            ArchOpcode::AtomicXorUint8,
            ArchOpcode::AtomicXorUint16,
            ArchOpcode::AtomicXorWord32,
            ArchOpcode::X64Word64AtomicXorUint64,
        );
    }

    pub unsafe fn visit_s128_const(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let mut val = rt::room!([u32; VISIT_S128_CONST_UINT32_IMMEDIATES as usize]);
        let constant = (*self).cast::<Simd128ConstantOp>(V::from_op_index(node));
        rt::memcpy_inline(
            val.p().cast::<rt::c_void>(),
            constant.value.data().cast::<rt::c_void>(),
            SIMD128_SIZE as usize,
        );
        // If all bytes are zeros or ones, avoid emitting code for generic constants
        let all_zeros = !(val[0] != 0 || val[1] != 0 || val[2] != 0 || val[3] != 0);
        let all_ones = val[0] == u32::MAX && val[1] == u32::MAX && val[2] == u32::MAX && val[3] == u32::MAX;
        let dst = g.define_as_register(node);
        if all_zeros {
            self.emit_u32(
                ArchOpcode::X64SZero as u32 | VectorLengthField::encode(VectorLength::V128),
                dst,
                0,
                Ptr::null(),
            );
        } else if all_ones {
            self.emit_u32(
                ArchOpcode::X64SAllOnes as u32 | VectorLengthField::encode(VectorLength::V128),
                dst,
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_4_instruction_operands(
                ArchOpcode::X64S128Const as u32,
                dst,
                g.use_immediate(val[0] as i32),
                g.use_immediate(val[1] as i32),
                g.use_immediate(val[2] as i32),
                g.use_immediate(val[3] as i32),
                0,
                Ptr::null(),
            );
        }
    }
}

pub const VISIT_S128_CONST_UINT32_IMMEDIATES: i32 = (SIMD128_SIZE as usize / size_of::<u32>()) as i32;

impl InstructionSelector {
    pub unsafe fn visit_s128_zero(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        self.emit_u32(
            ArchOpcode::X64SZero as u32 | VectorLengthField::encode(VectorLength::V128),
            g.define_as_register(node),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_i16x16_splat(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 1);
        let input = op.input(0);
        if g.can_be_immediate(input) && g.get_immediate_integer_value(input) == 0 {
            self.emit_u32(
                ArchOpcode::X64SZero as u32 | VectorLengthField::encode(VectorLength::V256),
                g.define_as_register(node),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_instruction_operand(
                ArchOpcode::X64ISplat as u32
                    | LaneSizeField::encode(LaneSize::L16)
                    | VectorLengthField::encode(VectorLength::V256),
                g.define_as_register(node),
                g.use_(input),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_i16x8_splat(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 1);
        let input = op.input(0);
        if g.can_be_immediate(input) && g.get_immediate_integer_value(input) == 0 {
            self.emit_u32(
                ArchOpcode::X64SZero as u32 | VectorLengthField::encode(VectorLength::V128),
                g.define_as_register(node),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_instruction_operand(
                ArchOpcode::X64ISplat as u32
                    | LaneSizeField::encode(LaneSize::L16)
                    | VectorLengthField::encode(VectorLength::V128),
                g.define_as_register(node),
                g.use_(input),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_i32x4_splat(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 1);
        let input = op.input(0);
        if g.can_be_immediate(input) && g.get_immediate_integer_value(input) == 0 {
            self.emit_u32(
                ArchOpcode::X64SZero as u32 | VectorLengthField::encode(VectorLength::V128),
                g.define_as_register(node),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_instruction_operand(
                ArchOpcode::X64ISplat as u32
                    | LaneSizeField::encode(LaneSize::L32)
                    | VectorLengthField::encode(VectorLength::V128),
                g.define_as_register(node),
                g.use_(input),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_i32x8_splat(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 1);
        let input = op.input(0);
        if g.can_be_immediate(input) && g.get_immediate_integer_value(input) == 0 {
            self.emit_u32(
                ArchOpcode::X64SZero as u32 | VectorLengthField::encode(VectorLength::V256),
                g.define_as_register(node),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_instruction_operand(
                ArchOpcode::X64ISplat as u32
                    | LaneSizeField::encode(LaneSize::L32)
                    | VectorLengthField::encode(VectorLength::V256),
                g.define_as_register(node),
                g.use_(input),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_i64x2_splat(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 1);
        let input = op.input(0);
        if g.can_be_immediate(input) && g.get_immediate_integer_value(input) == 0 {
            self.emit_u32(
                ArchOpcode::X64SZero as u32 | VectorLengthField::encode(VectorLength::V128),
                g.define_as_register(node),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_instruction_operand(
                ArchOpcode::X64ISplat as u32
                    | LaneSizeField::encode(LaneSize::L64)
                    | VectorLengthField::encode(VectorLength::V128),
                g.define_as_register(node),
                g.use_(input),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_i64x4_splat(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 1);
        let input = op.input(0);
        if g.can_be_immediate(input) && g.get_immediate_integer_value(input) == 0 {
            self.emit_u32(
                ArchOpcode::X64SZero as u32 | VectorLengthField::encode(VectorLength::V256),
                g.define_as_register(node),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_instruction_operand(
                ArchOpcode::X64ISplat as u32
                    | LaneSizeField::encode(LaneSize::L64)
                    | VectorLengthField::encode(VectorLength::V256),
                g.define_as_register(node),
                g.use_(input),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_i8x16_splat(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 1);
        let input = op.input(0);
        if g.can_be_immediate(input) && g.get_immediate_integer_value(input) == 0 {
            self.emit_u32(
                ArchOpcode::X64SZero as u32 | VectorLengthField::encode(VectorLength::V128),
                g.define_as_register(node),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_instruction_operand(
                ArchOpcode::X64ISplat as u32
                    | LaneSizeField::encode(LaneSize::L8)
                    | VectorLengthField::encode(VectorLength::V128),
                g.define_as_register(node),
                g.use_(input),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_i8x32_splat(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 1);
        let input = op.input(0);
        if g.can_be_immediate(input) && g.get_immediate_integer_value(input) == 0 {
            self.emit_u32(
                ArchOpcode::X64SZero as u32 | VectorLengthField::encode(VectorLength::V256),
                g.define_as_register(node),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_instruction_operand(
                ArchOpcode::X64ISplat as u32
                    | LaneSizeField::encode(LaneSize::L8)
                    | VectorLengthField::encode(VectorLength::V256),
                g.define_as_register(node),
                g.use_(input),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_f64x2_splat(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = (*self).cast::<Simd128SplatOp>(V::from_op_index(node));
        rt::dcheck!(INPUT_COUNT_1 == 1);
        self.emit_u32_instruction_operand(
            ArchOpcode::X64FSplat as u32
                | LaneSizeField::encode(LaneSize::L64)
                | VectorLengthField::encode(VectorLength::V128),
            g.define_as_register(node),
            g.use_(op.input().base),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_f32x4_splat(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = (*self).cast::<Simd128SplatOp>(V::from_op_index(node));
        rt::dcheck!(INPUT_COUNT_1 == 1);
        self.emit_u32_instruction_operand(
            ArchOpcode::X64FSplat as u32
                | LaneSizeField::encode(LaneSize::L32)
                | VectorLengthField::encode(VectorLength::V128),
            g.define_as_register(node),
            g.use_register(op.input().base),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_f16x8_splat(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = (*self).cast::<Simd128SplatOp>(V::from_op_index(node));
        rt::dcheck!(INPUT_COUNT_1 == 1);
        self.emit_u32_instruction_operand(
            ArchOpcode::X64FSplat as u32
                | LaneSizeField::encode(LaneSize::L16)
                | VectorLengthField::encode(VectorLength::V128),
            g.define_as_register(node),
            g.use_register(op.input().base),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_f64x4_splat(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = (*self).cast::<Simd256SplatOp>(V::from_op_index(node));
        rt::dcheck!(INPUT_COUNT_1 == 1);
        self.emit_u32_instruction_operand(
            ArchOpcode::X64FSplat as u32
                | LaneSizeField::encode(LaneSize::L64)
                | VectorLengthField::encode(VectorLength::V256),
            g.define_as_register(node),
            g.use_register(op.input()),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_f32x8_splat(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = (*self).cast::<Simd256SplatOp>(V::from_op_index(node));
        rt::dcheck!(INPUT_COUNT_1 == 1);
        self.emit_u32_instruction_operand(
            ArchOpcode::X64FSplat as u32
                | LaneSizeField::encode(LaneSize::L32)
                | VectorLengthField::encode(VectorLength::V256),
            g.define_as_register(node),
            g.use_register(op.input()),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_f16x16_splat(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = (*self).cast::<Simd256SplatOp>(V::from_op_index(node));
        rt::dcheck!(INPUT_COUNT_1 == 1);
        self.emit_u32_instruction_operand(
            ArchOpcode::X64FSplat as u32
                | LaneSizeField::encode(LaneSize::L16)
                | VectorLengthField::encode(VectorLength::V256),
            g.define_as_register(node),
            g.use_register(op.input()),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_f64x2_extract_lane(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = (*self).cast::<Simd128ExtractLaneOp>(V::from_op_index(node));
        let lane = op.lane as i32;
        self.emit_u32_2_instruction_operands(
            ArchOpcode::X64FExtractLane as u32
                | LaneSizeField::encode(LaneSize::L64)
                | VectorLengthField::encode(VectorLength::V128),
            g.define_as_register(node),
            g.use_register(op.input().base),
            g.use_immediate(lane),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_f32x4_extract_lane(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = (*self).cast::<Simd128ExtractLaneOp>(V::from_op_index(node));
        let lane = op.lane as i32;
        self.emit_u32_2_instruction_operands(
            ArchOpcode::X64FExtractLane as u32
                | LaneSizeField::encode(LaneSize::L32)
                | VectorLengthField::encode(VectorLength::V128),
            g.define_as_register(node),
            g.use_register(op.input().base),
            g.use_immediate(lane),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_f16x8_extract_lane(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = (*self).cast::<Simd128ExtractLaneOp>(V::from_op_index(node));
        let lane = op.lane as i32;
        self.emit_u32_2_instruction_operands(
            ArchOpcode::X64FExtractLane as u32
                | LaneSizeField::encode(LaneSize::L16)
                | VectorLengthField::encode(VectorLength::V128),
            g.define_as_register(node),
            g.use_register(op.input().base),
            g.use_immediate(lane),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_i64x2_extract_lane(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = (*self).cast::<Simd128ExtractLaneOp>(V::from_op_index(node));
        let lane = op.lane as i32;
        self.emit_u32_2_instruction_operands(
            ArchOpcode::X64IExtractLane as u32
                | LaneSizeField::encode(LaneSize::L64)
                | VectorLengthField::encode(VectorLength::V128),
            g.define_as_register(node),
            g.use_register(op.input().base),
            g.use_immediate(lane),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_i32x4_extract_lane(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = (*self).cast::<Simd128ExtractLaneOp>(V::from_op_index(node));
        let lane = op.lane as i32;
        self.emit_u32_2_instruction_operands(
            ArchOpcode::X64IExtractLane as u32
                | LaneSizeField::encode(LaneSize::L32)
                | VectorLengthField::encode(VectorLength::V128),
            g.define_as_register(node),
            g.use_register(op.input().base),
            g.use_immediate(lane),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_i16x8_extract_lane_s(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = (*self).cast::<Simd128ExtractLaneOp>(V::from_op_index(node));
        let lane = op.lane as i32;
        self.emit_u32_2_instruction_operands(
            ArchOpcode::X64IExtractLaneS as u32
                | LaneSizeField::encode(LaneSize::L16)
                | VectorLengthField::encode(VectorLength::V128),
            g.define_as_register(node),
            g.use_register(op.input().base),
            g.use_immediate(lane),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_i8x16_extract_lane_s(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = (*self).cast::<Simd128ExtractLaneOp>(V::from_op_index(node));
        let lane = op.lane as i32;
        self.emit_u32_2_instruction_operands(
            ArchOpcode::X64IExtractLaneS as u32
                | LaneSizeField::encode(LaneSize::L8)
                | VectorLengthField::encode(VectorLength::V128),
            g.define_as_register(node),
            g.use_register(op.input().base),
            g.use_immediate(lane),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_i16x8_extract_lane_u(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = (*self).cast::<Simd128ExtractLaneOp>(V::from_op_index(node));
        self.emit_u32_2_instruction_operands(
            ArchOpcode::X64Pextrw as u32,
            g.define_as_register(node),
            g.use_register(op.input().base),
            g.use_immediate(op.lane as i32),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_i8x16_extract_lane_u(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = (*self).cast::<Simd128ExtractLaneOp>(V::from_op_index(node));
        self.emit_u32_2_instruction_operands(
            ArchOpcode::X64Pextrb as u32,
            g.define_as_register(node),
            g.use_register(op.input().base),
            g.use_immediate(op.lane as i32),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_f16x8_replace_lane(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = (*self).cast::<Simd128ReplaceLaneOp>(V::from_op_index(node));
        self.emit_u32_3_instruction_operands(
            ArchOpcode::X64FReplaceLane as u32
                | LaneSizeField::encode(LaneSize::L16)
                | VectorLengthField::encode(VectorLength::V128),
            g.define_same_as_first(node),
            g.use_register((*op).into_().base),
            g.use_immediate(op.lane as i32),
            g.use_register(op.new_lane().base),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_f32x4_replace_lane(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = (*self).cast::<Simd128ReplaceLaneOp>(V::from_op_index(node));
        self.emit_u32_3_instruction_operands(
            ArchOpcode::X64FReplaceLane as u32
                | LaneSizeField::encode(LaneSize::L32)
                | VectorLengthField::encode(VectorLength::V128),
            g.define_same_as_first(node),
            g.use_register((*op).into_().base),
            g.use_immediate(op.lane as i32),
            g.use_(op.new_lane().base),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_f64x2_replace_lane(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        // When no-AVX, define dst == src to save a move.
        let dst: InstructionOperand =
            if self.is_supported(CpuFeature::AVX) { g.define_as_register(node) } else { g.define_same_as_first(node) };
        let op = (*self).cast::<Simd128ReplaceLaneOp>(V::from_op_index(node));
        self.emit_u32_3_instruction_operands(
            ArchOpcode::X64FReplaceLane as u32
                | LaneSizeField::encode(LaneSize::L64)
                | VectorLengthField::encode(VectorLength::V128),
            dst,
            g.use_register((*op).into_().base),
            g.use_immediate(op.lane as i32),
            g.use_register(op.new_lane().base),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_i16x8_replace_lane(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = (*self).cast::<Simd128ReplaceLaneOp>(V::from_op_index(node));
        self.emit_u32_3_instruction_operands(
            ArchOpcode::X64Pinsrw as u32,
            g.define_as_register(node),
            g.use_register((*op).into_().base),
            g.use_immediate(op.lane as i32),
            g.use_(op.new_lane().base),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_i32x4_replace_lane(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = (*self).cast::<Simd128ReplaceLaneOp>(V::from_op_index(node));
        self.emit_u32_3_instruction_operands(
            ArchOpcode::X64Pinsrd as u32,
            g.define_as_register(node),
            g.use_register((*op).into_().base),
            g.use_immediate(op.lane as i32),
            g.use_(op.new_lane().base),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_i64x2_replace_lane(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = (*self).cast::<Simd128ReplaceLaneOp>(V::from_op_index(node));
        self.emit_u32_3_instruction_operands(
            ArchOpcode::X64Pinsrq as u32,
            g.define_as_register(node),
            g.use_register((*op).into_().base),
            g.use_immediate(op.lane as i32),
            g.use_(op.new_lane().base),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_i8x16_replace_lane(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = (*self).cast::<Simd128ReplaceLaneOp>(V::from_op_index(node));
        self.emit_u32_3_instruction_operands(
            ArchOpcode::X64Pinsrb as u32,
            g.define_as_register(node),
            g.use_register((*op).into_().base),
            g.use_immediate(op.lane as i32),
            g.use_(op.new_lane().base),
            0,
            Ptr::null(),
        );
    }
}

/// Returns true if {shift} is one for lanes of {lane_size}.
pub unsafe fn is_shift_by_one(selector: Ptr<InstructionSelector>, shift: OpIndex, lane_size: LaneSize) -> bool {
    let mut value: i32 = 0;
    selector.match_integral_word32_constant_i32(V::from_op_index(shift), value.p())
        && (value & lane_size_bits(lane_size).wrapping_sub(1)) == 1
}

impl InstructionSelector {
    pub unsafe fn visit_i16x16_shl(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        let dst: InstructionOperand =
            if self.is_supported(CpuFeature::AVX) { g.define_as_register(node) } else { g.define_same_as_first(node) };
        if ArchOpcode::X64IShl == ArchOpcode::X64IShl && is_shift_by_one(self.p(), op.input(1), LaneSize::L16) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IAdd as u32
                    | LaneSizeField::encode(LaneSize::L16)
                    | VectorLengthField::encode(VectorLength::V256),
                dst,
                g.use_register(op.input(0)),
                g.use_register(op.input(0)),
                0,
                Ptr::null(),
            );
        } else if g.can_be_immediate(op.input(1)) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IShl as u32
                    | LaneSizeField::encode(LaneSize::L16)
                    | VectorLengthField::encode(VectorLength::V256),
                dst,
                g.use_register(op.input(0)),
                g.use_immediate_op_index(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IShl as u32
                    | LaneSizeField::encode(LaneSize::L16)
                    | VectorLengthField::encode(VectorLength::V256),
                dst,
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_i16x16_shr_s(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        let dst: InstructionOperand =
            if self.is_supported(CpuFeature::AVX) { g.define_as_register(node) } else { g.define_same_as_first(node) };
        if ArchOpcode::X64IShrS == ArchOpcode::X64IShl && is_shift_by_one(self.p(), op.input(1), LaneSize::L16) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IAdd as u32
                    | LaneSizeField::encode(LaneSize::L16)
                    | VectorLengthField::encode(VectorLength::V256),
                dst,
                g.use_register(op.input(0)),
                g.use_register(op.input(0)),
                0,
                Ptr::null(),
            );
        } else if g.can_be_immediate(op.input(1)) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IShrS as u32
                    | LaneSizeField::encode(LaneSize::L16)
                    | VectorLengthField::encode(VectorLength::V256),
                dst,
                g.use_register(op.input(0)),
                g.use_immediate_op_index(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IShrS as u32
                    | LaneSizeField::encode(LaneSize::L16)
                    | VectorLengthField::encode(VectorLength::V256),
                dst,
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_i16x16_shr_u(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        let dst: InstructionOperand =
            if self.is_supported(CpuFeature::AVX) { g.define_as_register(node) } else { g.define_same_as_first(node) };
        if ArchOpcode::X64IShrU == ArchOpcode::X64IShl && is_shift_by_one(self.p(), op.input(1), LaneSize::L16) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IAdd as u32
                    | LaneSizeField::encode(LaneSize::L16)
                    | VectorLengthField::encode(VectorLength::V256),
                dst,
                g.use_register(op.input(0)),
                g.use_register(op.input(0)),
                0,
                Ptr::null(),
            );
        } else if g.can_be_immediate(op.input(1)) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IShrU as u32
                    | LaneSizeField::encode(LaneSize::L16)
                    | VectorLengthField::encode(VectorLength::V256),
                dst,
                g.use_register(op.input(0)),
                g.use_immediate_op_index(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IShrU as u32
                    | LaneSizeField::encode(LaneSize::L16)
                    | VectorLengthField::encode(VectorLength::V256),
                dst,
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_i16x8_shl(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        let dst: InstructionOperand =
            if self.is_supported(CpuFeature::AVX) { g.define_as_register(node) } else { g.define_same_as_first(node) };
        if ArchOpcode::X64IShl == ArchOpcode::X64IShl && is_shift_by_one(self.p(), op.input(1), LaneSize::L16) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IAdd as u32
                    | LaneSizeField::encode(LaneSize::L16)
                    | VectorLengthField::encode(VectorLength::V128),
                dst,
                g.use_register(op.input(0)),
                g.use_register(op.input(0)),
                0,
                Ptr::null(),
            );
        } else if g.can_be_immediate(op.input(1)) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IShl as u32
                    | LaneSizeField::encode(LaneSize::L16)
                    | VectorLengthField::encode(VectorLength::V128),
                dst,
                g.use_register(op.input(0)),
                g.use_immediate_op_index(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IShl as u32
                    | LaneSizeField::encode(LaneSize::L16)
                    | VectorLengthField::encode(VectorLength::V128),
                dst,
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_i16x8_shr_s(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        let dst: InstructionOperand =
            if self.is_supported(CpuFeature::AVX) { g.define_as_register(node) } else { g.define_same_as_first(node) };
        if ArchOpcode::X64IShrS == ArchOpcode::X64IShl && is_shift_by_one(self.p(), op.input(1), LaneSize::L16) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IAdd as u32
                    | LaneSizeField::encode(LaneSize::L16)
                    | VectorLengthField::encode(VectorLength::V128),
                dst,
                g.use_register(op.input(0)),
                g.use_register(op.input(0)),
                0,
                Ptr::null(),
            );
        } else if g.can_be_immediate(op.input(1)) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IShrS as u32
                    | LaneSizeField::encode(LaneSize::L16)
                    | VectorLengthField::encode(VectorLength::V128),
                dst,
                g.use_register(op.input(0)),
                g.use_immediate_op_index(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IShrS as u32
                    | LaneSizeField::encode(LaneSize::L16)
                    | VectorLengthField::encode(VectorLength::V128),
                dst,
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_i16x8_shr_u(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        let dst: InstructionOperand =
            if self.is_supported(CpuFeature::AVX) { g.define_as_register(node) } else { g.define_same_as_first(node) };
        if ArchOpcode::X64IShrU == ArchOpcode::X64IShl && is_shift_by_one(self.p(), op.input(1), LaneSize::L16) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IAdd as u32
                    | LaneSizeField::encode(LaneSize::L16)
                    | VectorLengthField::encode(VectorLength::V128),
                dst,
                g.use_register(op.input(0)),
                g.use_register(op.input(0)),
                0,
                Ptr::null(),
            );
        } else if g.can_be_immediate(op.input(1)) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IShrU as u32
                    | LaneSizeField::encode(LaneSize::L16)
                    | VectorLengthField::encode(VectorLength::V128),
                dst,
                g.use_register(op.input(0)),
                g.use_immediate_op_index(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IShrU as u32
                    | LaneSizeField::encode(LaneSize::L16)
                    | VectorLengthField::encode(VectorLength::V128),
                dst,
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_i32x4_shl(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        let dst: InstructionOperand =
            if self.is_supported(CpuFeature::AVX) { g.define_as_register(node) } else { g.define_same_as_first(node) };
        if ArchOpcode::X64IShl == ArchOpcode::X64IShl && is_shift_by_one(self.p(), op.input(1), LaneSize::L32) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IAdd as u32
                    | LaneSizeField::encode(LaneSize::L32)
                    | VectorLengthField::encode(VectorLength::V128),
                dst,
                g.use_register(op.input(0)),
                g.use_register(op.input(0)),
                0,
                Ptr::null(),
            );
        } else if g.can_be_immediate(op.input(1)) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IShl as u32
                    | LaneSizeField::encode(LaneSize::L32)
                    | VectorLengthField::encode(VectorLength::V128),
                dst,
                g.use_register(op.input(0)),
                g.use_immediate_op_index(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IShl as u32
                    | LaneSizeField::encode(LaneSize::L32)
                    | VectorLengthField::encode(VectorLength::V128),
                dst,
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_i32x4_shr_s(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        let dst: InstructionOperand =
            if self.is_supported(CpuFeature::AVX) { g.define_as_register(node) } else { g.define_same_as_first(node) };
        if ArchOpcode::X64IShrS == ArchOpcode::X64IShl && is_shift_by_one(self.p(), op.input(1), LaneSize::L32) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IAdd as u32
                    | LaneSizeField::encode(LaneSize::L32)
                    | VectorLengthField::encode(VectorLength::V128),
                dst,
                g.use_register(op.input(0)),
                g.use_register(op.input(0)),
                0,
                Ptr::null(),
            );
        } else if g.can_be_immediate(op.input(1)) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IShrS as u32
                    | LaneSizeField::encode(LaneSize::L32)
                    | VectorLengthField::encode(VectorLength::V128),
                dst,
                g.use_register(op.input(0)),
                g.use_immediate_op_index(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IShrS as u32
                    | LaneSizeField::encode(LaneSize::L32)
                    | VectorLengthField::encode(VectorLength::V128),
                dst,
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_i32x4_shr_u(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        let dst: InstructionOperand =
            if self.is_supported(CpuFeature::AVX) { g.define_as_register(node) } else { g.define_same_as_first(node) };
        if ArchOpcode::X64IShrU == ArchOpcode::X64IShl && is_shift_by_one(self.p(), op.input(1), LaneSize::L32) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IAdd as u32
                    | LaneSizeField::encode(LaneSize::L32)
                    | VectorLengthField::encode(VectorLength::V128),
                dst,
                g.use_register(op.input(0)),
                g.use_register(op.input(0)),
                0,
                Ptr::null(),
            );
        } else if g.can_be_immediate(op.input(1)) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IShrU as u32
                    | LaneSizeField::encode(LaneSize::L32)
                    | VectorLengthField::encode(VectorLength::V128),
                dst,
                g.use_register(op.input(0)),
                g.use_immediate_op_index(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IShrU as u32
                    | LaneSizeField::encode(LaneSize::L32)
                    | VectorLengthField::encode(VectorLength::V128),
                dst,
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_i32x8_shl(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        let dst: InstructionOperand =
            if self.is_supported(CpuFeature::AVX) { g.define_as_register(node) } else { g.define_same_as_first(node) };
        if ArchOpcode::X64IShl == ArchOpcode::X64IShl && is_shift_by_one(self.p(), op.input(1), LaneSize::L32) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IAdd as u32
                    | LaneSizeField::encode(LaneSize::L32)
                    | VectorLengthField::encode(VectorLength::V256),
                dst,
                g.use_register(op.input(0)),
                g.use_register(op.input(0)),
                0,
                Ptr::null(),
            );
        } else if g.can_be_immediate(op.input(1)) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IShl as u32
                    | LaneSizeField::encode(LaneSize::L32)
                    | VectorLengthField::encode(VectorLength::V256),
                dst,
                g.use_register(op.input(0)),
                g.use_immediate_op_index(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IShl as u32
                    | LaneSizeField::encode(LaneSize::L32)
                    | VectorLengthField::encode(VectorLength::V256),
                dst,
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_i32x8_shr_s(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        let dst: InstructionOperand =
            if self.is_supported(CpuFeature::AVX) { g.define_as_register(node) } else { g.define_same_as_first(node) };
        if ArchOpcode::X64IShrS == ArchOpcode::X64IShl && is_shift_by_one(self.p(), op.input(1), LaneSize::L32) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IAdd as u32
                    | LaneSizeField::encode(LaneSize::L32)
                    | VectorLengthField::encode(VectorLength::V256),
                dst,
                g.use_register(op.input(0)),
                g.use_register(op.input(0)),
                0,
                Ptr::null(),
            );
        } else if g.can_be_immediate(op.input(1)) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IShrS as u32
                    | LaneSizeField::encode(LaneSize::L32)
                    | VectorLengthField::encode(VectorLength::V256),
                dst,
                g.use_register(op.input(0)),
                g.use_immediate_op_index(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IShrS as u32
                    | LaneSizeField::encode(LaneSize::L32)
                    | VectorLengthField::encode(VectorLength::V256),
                dst,
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_i32x8_shr_u(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        let dst: InstructionOperand =
            if self.is_supported(CpuFeature::AVX) { g.define_as_register(node) } else { g.define_same_as_first(node) };
        if ArchOpcode::X64IShrU == ArchOpcode::X64IShl && is_shift_by_one(self.p(), op.input(1), LaneSize::L32) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IAdd as u32
                    | LaneSizeField::encode(LaneSize::L32)
                    | VectorLengthField::encode(VectorLength::V256),
                dst,
                g.use_register(op.input(0)),
                g.use_register(op.input(0)),
                0,
                Ptr::null(),
            );
        } else if g.can_be_immediate(op.input(1)) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IShrU as u32
                    | LaneSizeField::encode(LaneSize::L32)
                    | VectorLengthField::encode(VectorLength::V256),
                dst,
                g.use_register(op.input(0)),
                g.use_immediate_op_index(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IShrU as u32
                    | LaneSizeField::encode(LaneSize::L32)
                    | VectorLengthField::encode(VectorLength::V256),
                dst,
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_i64x2_shl(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        let dst: InstructionOperand =
            if self.is_supported(CpuFeature::AVX) { g.define_as_register(node) } else { g.define_same_as_first(node) };
        if ArchOpcode::X64IShl == ArchOpcode::X64IShl && is_shift_by_one(self.p(), op.input(1), LaneSize::L64) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IAdd as u32
                    | LaneSizeField::encode(LaneSize::L64)
                    | VectorLengthField::encode(VectorLength::V128),
                dst,
                g.use_register(op.input(0)),
                g.use_register(op.input(0)),
                0,
                Ptr::null(),
            );
        } else if g.can_be_immediate(op.input(1)) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IShl as u32
                    | LaneSizeField::encode(LaneSize::L64)
                    | VectorLengthField::encode(VectorLength::V128),
                dst,
                g.use_register(op.input(0)),
                g.use_immediate_op_index(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IShl as u32
                    | LaneSizeField::encode(LaneSize::L64)
                    | VectorLengthField::encode(VectorLength::V128),
                dst,
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_i64x2_shr_u(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        let dst: InstructionOperand =
            if self.is_supported(CpuFeature::AVX) { g.define_as_register(node) } else { g.define_same_as_first(node) };
        if ArchOpcode::X64IShrU == ArchOpcode::X64IShl && is_shift_by_one(self.p(), op.input(1), LaneSize::L64) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IAdd as u32
                    | LaneSizeField::encode(LaneSize::L64)
                    | VectorLengthField::encode(VectorLength::V128),
                dst,
                g.use_register(op.input(0)),
                g.use_register(op.input(0)),
                0,
                Ptr::null(),
            );
        } else if g.can_be_immediate(op.input(1)) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IShrU as u32
                    | LaneSizeField::encode(LaneSize::L64)
                    | VectorLengthField::encode(VectorLength::V128),
                dst,
                g.use_register(op.input(0)),
                g.use_immediate_op_index(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IShrU as u32
                    | LaneSizeField::encode(LaneSize::L64)
                    | VectorLengthField::encode(VectorLength::V128),
                dst,
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_i64x4_shl(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        let dst: InstructionOperand =
            if self.is_supported(CpuFeature::AVX) { g.define_as_register(node) } else { g.define_same_as_first(node) };
        if ArchOpcode::X64IShl == ArchOpcode::X64IShl && is_shift_by_one(self.p(), op.input(1), LaneSize::L64) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IAdd as u32
                    | LaneSizeField::encode(LaneSize::L64)
                    | VectorLengthField::encode(VectorLength::V256),
                dst,
                g.use_register(op.input(0)),
                g.use_register(op.input(0)),
                0,
                Ptr::null(),
            );
        } else if g.can_be_immediate(op.input(1)) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IShl as u32
                    | LaneSizeField::encode(LaneSize::L64)
                    | VectorLengthField::encode(VectorLength::V256),
                dst,
                g.use_register(op.input(0)),
                g.use_immediate_op_index(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IShl as u32
                    | LaneSizeField::encode(LaneSize::L64)
                    | VectorLengthField::encode(VectorLength::V256),
                dst,
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_i64x4_shr_u(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        let dst: InstructionOperand =
            if self.is_supported(CpuFeature::AVX) { g.define_as_register(node) } else { g.define_same_as_first(node) };
        if ArchOpcode::X64IShrU == ArchOpcode::X64IShl && is_shift_by_one(self.p(), op.input(1), LaneSize::L64) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IAdd as u32
                    | LaneSizeField::encode(LaneSize::L64)
                    | VectorLengthField::encode(VectorLength::V256),
                dst,
                g.use_register(op.input(0)),
                g.use_register(op.input(0)),
                0,
                Ptr::null(),
            );
        } else if g.can_be_immediate(op.input(1)) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IShrU as u32
                    | LaneSizeField::encode(LaneSize::L64)
                    | VectorLengthField::encode(VectorLength::V256),
                dst,
                g.use_register(op.input(0)),
                g.use_immediate_op_index(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IShrU as u32
                    | LaneSizeField::encode(LaneSize::L64)
                    | VectorLengthField::encode(VectorLength::V256),
                dst,
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_i8x16_shl(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        let output: InstructionOperand =
            if self.is_supported(CpuFeature::AVX) { g.use_register(node) } else { g.define_same_as_first(node) };
        if g.can_be_immediate(op.input(1)) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IShl as u32
                    | LaneSizeField::encode(LaneSize::L8)
                    | VectorLengthField::encode(VectorLength::V128),
                output,
                g.use_register(op.input(0)),
                g.use_immediate_op_index(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            let mut temps: [InstructionOperand; 1] = [g.temp_simd128_register()];
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IShl as u32
                    | LaneSizeField::encode(LaneSize::L8)
                    | VectorLengthField::encode(VectorLength::V128),
                output,
                g.use_unique_register(op.input(0)),
                g.use_unique_register(op.input(1)),
                rt::len(temps.p()),
                temps.p().cast(),
            );
        }
    }

    pub unsafe fn visit_i8x16_shr_s(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        let output: InstructionOperand =
            if self.is_supported(CpuFeature::AVX) { g.use_register(node) } else { g.define_same_as_first(node) };
        if g.can_be_immediate(op.input(1)) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IShrS as u32
                    | LaneSizeField::encode(LaneSize::L8)
                    | VectorLengthField::encode(VectorLength::V128),
                output,
                g.use_register(op.input(0)),
                g.use_immediate_op_index(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            let mut temps: [InstructionOperand; 1] = [g.temp_simd128_register()];
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IShrS as u32
                    | LaneSizeField::encode(LaneSize::L8)
                    | VectorLengthField::encode(VectorLength::V128),
                output,
                g.use_unique_register(op.input(0)),
                g.use_unique_register(op.input(1)),
                rt::len(temps.p()),
                temps.p().cast(),
            );
        }
    }

    pub unsafe fn visit_i8x16_shr_u(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        let output: InstructionOperand =
            if self.is_supported(CpuFeature::AVX) { g.use_register(node) } else { g.define_same_as_first(node) };
        if g.can_be_immediate(op.input(1)) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IShrU as u32
                    | LaneSizeField::encode(LaneSize::L8)
                    | VectorLengthField::encode(VectorLength::V128),
                output,
                g.use_register(op.input(0)),
                g.use_immediate_op_index(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            let mut temps: [InstructionOperand; 1] = [g.temp_simd128_register()];
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IShrU as u32
                    | LaneSizeField::encode(LaneSize::L8)
                    | VectorLengthField::encode(VectorLength::V128),
                output,
                g.use_unique_register(op.input(0)),
                g.use_unique_register(op.input(1)),
                rt::len(temps.p()),
                temps.p().cast(),
            );
        }
    }

    pub unsafe fn visit_f16x8_demote_f32x4_zero(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 1);
        self.emit_u32_instruction_operand(
            ArchOpcode::X64F16x8DemoteF32x4Zero as u32,
            g.define_as_register(node),
            g.use_register(op.input(0)),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_f16x8_s_convert_i16x8(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 1);
        self.emit_u32_instruction_operand(
            ArchOpcode::X64F16x8SConvertI16x8 as u32,
            g.define_as_register(node),
            g.use_register(op.input(0)),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_f16x8_u_convert_i16x8(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 1);
        self.emit_u32_instruction_operand(
            ArchOpcode::X64F16x8UConvertI16x8 as u32,
            g.define_as_register(node),
            g.use_register(op.input(0)),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_f32x4_demote_f64x2_zero(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 1);
        self.emit_u32_instruction_operand(
            ArchOpcode::X64F32x4DemoteF64x2Zero as u32,
            g.define_as_register(node),
            g.use_register(op.input(0)),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_f32x4_promote_low_f16x8(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 1);
        self.emit_u32_instruction_operand(
            ArchOpcode::X64F32x4PromoteLowF16x8 as u32,
            g.define_as_register(node),
            g.use_register(op.input(0)),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_f32x4_s_convert_i32x4(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 1);
        self.emit_u32_instruction_operand(
            ArchOpcode::X64F32x4SConvertI32x4 as u32,
            g.define_as_register(node),
            g.use_register(op.input(0)),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_f32x8_s_convert_i32x8(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 1);
        self.emit_u32_instruction_operand(
            ArchOpcode::X64F32x8SConvertI32x8 as u32,
            g.define_as_register(node),
            g.use_register(op.input(0)),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_f64x2_convert_low_i32x4_s(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 1);
        self.emit_u32_instruction_operand(
            ArchOpcode::X64F64x2ConvertLowI32x4S as u32,
            g.define_as_register(node),
            g.use_register(op.input(0)),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_i16x16_s_convert_i8x16(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 1);
        self.emit_u32_instruction_operand(
            ArchOpcode::X64I16x16SConvertI8x16 as u32,
            g.define_as_register(node),
            g.use_register(op.input(0)),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_i16x16_u_convert_i8x16(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 1);
        self.emit_u32_instruction_operand(
            ArchOpcode::X64I16x16UConvertI8x16 as u32,
            g.define_as_register(node),
            g.use_register(op.input(0)),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_i16x8_s_convert_f16x8(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 1);
        self.emit_u32_instruction_operand(
            ArchOpcode::X64I16x8SConvertF16x8 as u32,
            g.define_as_register(node),
            g.use_register(op.input(0)),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_i16x8_s_convert_i8x16_high(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 1);
        self.emit_u32_instruction_operand(
            ArchOpcode::X64I16x8SConvertI8x16High as u32,
            g.define_as_register(node),
            g.use_register(op.input(0)),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_i16x8_s_convert_i8x16_low(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 1);
        self.emit_u32_instruction_operand(
            ArchOpcode::X64I16x8SConvertI8x16Low as u32,
            g.define_as_register(node),
            g.use_register(op.input(0)),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_i16x8_u_convert_f16x8(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 1);
        self.emit_u32_instruction_operand(
            ArchOpcode::X64I16x8UConvertF16x8 as u32,
            g.define_as_register(node),
            g.use_register(op.input(0)),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_i16x8_u_convert_i8x16_high(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 1);
        self.emit_u32_instruction_operand(
            ArchOpcode::X64I16x8UConvertI8x16High as u32,
            g.define_as_register(node),
            g.use_register(op.input(0)),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_i16x8_u_convert_i8x16_low(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 1);
        self.emit_u32_instruction_operand(
            ArchOpcode::X64I16x8UConvertI8x16Low as u32,
            g.define_as_register(node),
            g.use_register(op.input(0)),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_i32x4_s_convert_i16x8_high(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 1);
        self.emit_u32_instruction_operand(
            ArchOpcode::X64I32x4SConvertI16x8High as u32,
            g.define_as_register(node),
            g.use_register(op.input(0)),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_i32x4_s_convert_i16x8_low(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 1);
        self.emit_u32_instruction_operand(
            ArchOpcode::X64I32x4SConvertI16x8Low as u32,
            g.define_as_register(node),
            g.use_register(op.input(0)),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_i32x4_u_convert_i16x8_high(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 1);
        self.emit_u32_instruction_operand(
            ArchOpcode::X64I32x4UConvertI16x8High as u32,
            g.define_as_register(node),
            g.use_register(op.input(0)),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_i32x4_u_convert_i16x8_low(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 1);
        self.emit_u32_instruction_operand(
            ArchOpcode::X64I32x4UConvertI16x8Low as u32,
            g.define_as_register(node),
            g.use_register(op.input(0)),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_i32x8_s_convert_i16x8(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 1);
        self.emit_u32_instruction_operand(
            ArchOpcode::X64I32x8SConvertI16x8 as u32,
            g.define_as_register(node),
            g.use_register(op.input(0)),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_i32x8_u_convert_i16x8(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 1);
        self.emit_u32_instruction_operand(
            ArchOpcode::X64I32x8UConvertI16x8 as u32,
            g.define_as_register(node),
            g.use_register(op.input(0)),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_i64x2_s_convert_i32x4_high(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 1);
        self.emit_u32_instruction_operand(
            ArchOpcode::X64I64x2SConvertI32x4High as u32,
            g.define_as_register(node),
            g.use_register(op.input(0)),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_i64x2_s_convert_i32x4_low(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 1);
        self.emit_u32_instruction_operand(
            ArchOpcode::X64I64x2SConvertI32x4Low as u32,
            g.define_as_register(node),
            g.use_register(op.input(0)),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_i64x2_u_convert_i32x4_high(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 1);
        self.emit_u32_instruction_operand(
            ArchOpcode::X64I64x2UConvertI32x4High as u32,
            g.define_as_register(node),
            g.use_register(op.input(0)),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_i64x2_u_convert_i32x4_low(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 1);
        self.emit_u32_instruction_operand(
            ArchOpcode::X64I64x2UConvertI32x4Low as u32,
            g.define_as_register(node),
            g.use_register(op.input(0)),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_i64x4_s_convert_i32x4(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 1);
        self.emit_u32_instruction_operand(
            ArchOpcode::X64I64x4SConvertI32x4 as u32,
            g.define_as_register(node),
            g.use_register(op.input(0)),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_i64x4_u_convert_i32x4(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 1);
        self.emit_u32_instruction_operand(
            ArchOpcode::X64I64x4UConvertI32x4 as u32,
            g.define_as_register(node),
            g.use_register(op.input(0)),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_f16x8_abs(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 1);
        self.emit_u32_instruction_operand(
            ArchOpcode::X64FAbs as u32
                | LaneSizeField::encode(LaneSize::L16)
                | VectorLengthField::encode(VectorLength::V128),
            g.define_as_register(node),
            g.use_register(op.input(0)),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_f16x8_neg(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 1);
        self.emit_u32_instruction_operand(
            ArchOpcode::X64FNeg as u32
                | LaneSizeField::encode(LaneSize::L16)
                | VectorLengthField::encode(VectorLength::V128),
            g.define_as_register(node),
            g.use_register(op.input(0)),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_f16x8_sqrt(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 1);
        self.emit_u32_instruction_operand(
            ArchOpcode::X64FSqrt as u32
                | LaneSizeField::encode(LaneSize::L16)
                | VectorLengthField::encode(VectorLength::V128),
            g.define_as_register(node),
            g.use_register(op.input(0)),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_f32x4_abs(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 1);
        self.emit_u32_instruction_operand(
            ArchOpcode::X64FAbs as u32
                | LaneSizeField::encode(LaneSize::L32)
                | VectorLengthField::encode(VectorLength::V128),
            g.define_as_register(node),
            g.use_register(op.input(0)),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_f32x4_neg(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 1);
        self.emit_u32_instruction_operand(
            ArchOpcode::X64FNeg as u32
                | LaneSizeField::encode(LaneSize::L32)
                | VectorLengthField::encode(VectorLength::V128),
            g.define_as_register(node),
            g.use_register(op.input(0)),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_f32x4_sqrt(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 1);
        self.emit_u32_instruction_operand(
            ArchOpcode::X64FSqrt as u32
                | LaneSizeField::encode(LaneSize::L32)
                | VectorLengthField::encode(VectorLength::V128),
            g.define_as_register(node),
            g.use_register(op.input(0)),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_f32x8_abs(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 1);
        self.emit_u32_instruction_operand(
            ArchOpcode::X64FAbs as u32
                | LaneSizeField::encode(LaneSize::L32)
                | VectorLengthField::encode(VectorLength::V256),
            g.define_as_register(node),
            g.use_register(op.input(0)),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_f32x8_neg(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 1);
        self.emit_u32_instruction_operand(
            ArchOpcode::X64FNeg as u32
                | LaneSizeField::encode(LaneSize::L32)
                | VectorLengthField::encode(VectorLength::V256),
            g.define_as_register(node),
            g.use_register(op.input(0)),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_f32x8_sqrt(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 1);
        self.emit_u32_instruction_operand(
            ArchOpcode::X64FSqrt as u32
                | LaneSizeField::encode(LaneSize::L32)
                | VectorLengthField::encode(VectorLength::V256),
            g.define_as_register(node),
            g.use_register(op.input(0)),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_f64x2_sqrt(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 1);
        self.emit_u32_instruction_operand(
            ArchOpcode::X64FSqrt as u32
                | LaneSizeField::encode(LaneSize::L64)
                | VectorLengthField::encode(VectorLength::V128),
            g.define_as_register(node),
            g.use_register(op.input(0)),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_f64x4_abs(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 1);
        self.emit_u32_instruction_operand(
            ArchOpcode::X64FAbs as u32
                | LaneSizeField::encode(LaneSize::L64)
                | VectorLengthField::encode(VectorLength::V256),
            g.define_as_register(node),
            g.use_register(op.input(0)),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_f64x4_neg(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 1);
        self.emit_u32_instruction_operand(
            ArchOpcode::X64FNeg as u32
                | LaneSizeField::encode(LaneSize::L64)
                | VectorLengthField::encode(VectorLength::V256),
            g.define_as_register(node),
            g.use_register(op.input(0)),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_f64x4_sqrt(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 1);
        self.emit_u32_instruction_operand(
            ArchOpcode::X64FSqrt as u32
                | LaneSizeField::encode(LaneSize::L64)
                | VectorLengthField::encode(VectorLength::V256),
            g.define_as_register(node),
            g.use_register(op.input(0)),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_i16x16_abs(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 1);
        self.emit_u32_instruction_operand(
            ArchOpcode::X64IAbs as u32
                | LaneSizeField::encode(LaneSize::L16)
                | VectorLengthField::encode(VectorLength::V256),
            g.define_as_register(node),
            g.use_register(op.input(0)),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_i16x16_neg(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 1);
        self.emit_u32_instruction_operand(
            ArchOpcode::X64INeg as u32
                | LaneSizeField::encode(LaneSize::L16)
                | VectorLengthField::encode(VectorLength::V256),
            g.define_as_register(node),
            g.use_register(op.input(0)),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_i16x8_abs(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 1);
        self.emit_u32_instruction_operand(
            ArchOpcode::X64IAbs as u32
                | LaneSizeField::encode(LaneSize::L16)
                | VectorLengthField::encode(VectorLength::V128),
            g.define_as_register(node),
            g.use_register(op.input(0)),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_i16x8_all_true(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 1);
        self.emit_u32_instruction_operand(
            ArchOpcode::X64IAllTrue as u32
                | LaneSizeField::encode(LaneSize::L16)
                | VectorLengthField::encode(VectorLength::V128),
            g.define_as_register(node),
            g.use_register(op.input(0)),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_i16x8_bit_mask(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 1);
        self.emit_u32_instruction_operand(
            ArchOpcode::X64IBitMask as u32
                | LaneSizeField::encode(LaneSize::L16)
                | VectorLengthField::encode(VectorLength::V128),
            g.define_as_register(node),
            g.use_register(op.input(0)),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_i16x8_neg(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 1);
        self.emit_u32_instruction_operand(
            ArchOpcode::X64INeg as u32
                | LaneSizeField::encode(LaneSize::L16)
                | VectorLengthField::encode(VectorLength::V128),
            g.define_as_register(node),
            g.use_register(op.input(0)),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_i32x4_abs(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 1);
        self.emit_u32_instruction_operand(
            ArchOpcode::X64IAbs as u32
                | LaneSizeField::encode(LaneSize::L32)
                | VectorLengthField::encode(VectorLength::V128),
            g.define_as_register(node),
            g.use_register(op.input(0)),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_i32x4_all_true(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 1);
        self.emit_u32_instruction_operand(
            ArchOpcode::X64IAllTrue as u32
                | LaneSizeField::encode(LaneSize::L32)
                | VectorLengthField::encode(VectorLength::V128),
            g.define_as_register(node),
            g.use_register(op.input(0)),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_i32x4_bit_mask(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 1);
        self.emit_u32_instruction_operand(
            ArchOpcode::X64IBitMask as u32
                | LaneSizeField::encode(LaneSize::L32)
                | VectorLengthField::encode(VectorLength::V128),
            g.define_as_register(node),
            g.use_register(op.input(0)),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_i32x4_neg(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 1);
        self.emit_u32_instruction_operand(
            ArchOpcode::X64INeg as u32
                | LaneSizeField::encode(LaneSize::L32)
                | VectorLengthField::encode(VectorLength::V128),
            g.define_as_register(node),
            g.use_register(op.input(0)),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_i32x8_abs(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 1);
        self.emit_u32_instruction_operand(
            ArchOpcode::X64IAbs as u32
                | LaneSizeField::encode(LaneSize::L32)
                | VectorLengthField::encode(VectorLength::V256),
            g.define_as_register(node),
            g.use_register(op.input(0)),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_i32x8_neg(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 1);
        self.emit_u32_instruction_operand(
            ArchOpcode::X64INeg as u32
                | LaneSizeField::encode(LaneSize::L32)
                | VectorLengthField::encode(VectorLength::V256),
            g.define_as_register(node),
            g.use_register(op.input(0)),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_i64x2_all_true(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 1);
        self.emit_u32_instruction_operand(
            ArchOpcode::X64IAllTrue as u32
                | LaneSizeField::encode(LaneSize::L64)
                | VectorLengthField::encode(VectorLength::V128),
            g.define_as_register(node),
            g.use_register(op.input(0)),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_i64x2_bit_mask(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 1);
        self.emit_u32_instruction_operand(
            ArchOpcode::X64IBitMask as u32
                | LaneSizeField::encode(LaneSize::L64)
                | VectorLengthField::encode(VectorLength::V128),
            g.define_as_register(node),
            g.use_register(op.input(0)),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_i8x16_abs(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 1);
        self.emit_u32_instruction_operand(
            ArchOpcode::X64IAbs as u32
                | LaneSizeField::encode(LaneSize::L8)
                | VectorLengthField::encode(VectorLength::V128),
            g.define_as_register(node),
            g.use_register(op.input(0)),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_i8x16_all_true(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 1);
        self.emit_u32_instruction_operand(
            ArchOpcode::X64IAllTrue as u32
                | LaneSizeField::encode(LaneSize::L8)
                | VectorLengthField::encode(VectorLength::V128),
            g.define_as_register(node),
            g.use_register(op.input(0)),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_i8x16_bit_mask(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 1);
        self.emit_u32_instruction_operand(
            ArchOpcode::X64IBitMask as u32
                | LaneSizeField::encode(LaneSize::L8)
                | VectorLengthField::encode(VectorLength::V128),
            g.define_as_register(node),
            g.use_register(op.input(0)),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_i8x16_neg(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 1);
        self.emit_u32_instruction_operand(
            ArchOpcode::X64INeg as u32
                | LaneSizeField::encode(LaneSize::L8)
                | VectorLengthField::encode(VectorLength::V128),
            g.define_as_register(node),
            g.use_register(op.input(0)),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_i8x32_abs(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 1);
        self.emit_u32_instruction_operand(
            ArchOpcode::X64IAbs as u32
                | LaneSizeField::encode(LaneSize::L8)
                | VectorLengthField::encode(VectorLength::V256),
            g.define_as_register(node),
            g.use_register(op.input(0)),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_i8x32_neg(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 1);
        self.emit_u32_instruction_operand(
            ArchOpcode::X64INeg as u32
                | LaneSizeField::encode(LaneSize::L8)
                | VectorLengthField::encode(VectorLength::V256),
            g.define_as_register(node),
            g.use_register(op.input(0)),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_s128_not(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 1);
        self.emit_u32_instruction_operand(
            ArchOpcode::X64SNot as u32
                | LaneSizeField::encode(LaneSize::L8)
                | VectorLengthField::encode(VectorLength::V128),
            g.define_as_register(node),
            g.use_register(op.input(0)),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_s256_not(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 1);
        self.emit_u32_instruction_operand(
            ArchOpcode::X64SNot as u32
                | LaneSizeField::encode(LaneSize::L8)
                | VectorLengthField::encode(VectorLength::V256),
            g.define_as_register(node),
            g.use_register(op.input(0)),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_f32x4_max(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        self.emit_u32_2_instruction_operands(
            ArchOpcode::X64FMax as u32
                | LaneSizeField::encode(LaneSize::L32)
                | VectorLengthField::encode(VectorLength::V128),
            g.define_same_as_first(node),
            g.use_register(op.input(0)),
            g.use_register(op.input(1)),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_f32x4_min(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        self.emit_u32_2_instruction_operands(
            ArchOpcode::X64FMin as u32
                | LaneSizeField::encode(LaneSize::L32)
                | VectorLengthField::encode(VectorLength::V128),
            g.define_same_as_first(node),
            g.use_register(op.input(0)),
            g.use_register(op.input(1)),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_f32x8_max(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        self.emit_u32_2_instruction_operands(
            ArchOpcode::X64FMax as u32
                | LaneSizeField::encode(LaneSize::L32)
                | VectorLengthField::encode(VectorLength::V256),
            g.define_same_as_first(node),
            g.use_register(op.input(0)),
            g.use_register(op.input(1)),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_f32x8_min(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        self.emit_u32_2_instruction_operands(
            ArchOpcode::X64FMin as u32
                | LaneSizeField::encode(LaneSize::L32)
                | VectorLengthField::encode(VectorLength::V256),
            g.define_same_as_first(node),
            g.use_register(op.input(0)),
            g.use_register(op.input(1)),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_f64x2_max(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        self.emit_u32_2_instruction_operands(
            ArchOpcode::X64FMax as u32
                | LaneSizeField::encode(LaneSize::L64)
                | VectorLengthField::encode(VectorLength::V128),
            g.define_same_as_first(node),
            g.use_register(op.input(0)),
            g.use_register(op.input(1)),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_f64x2_min(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        self.emit_u32_2_instruction_operands(
            ArchOpcode::X64FMin as u32
                | LaneSizeField::encode(LaneSize::L64)
                | VectorLengthField::encode(VectorLength::V128),
            g.define_same_as_first(node),
            g.use_register(op.input(0)),
            g.use_register(op.input(1)),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_f64x4_max(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        self.emit_u32_2_instruction_operands(
            ArchOpcode::X64FMax as u32
                | LaneSizeField::encode(LaneSize::L64)
                | VectorLengthField::encode(VectorLength::V256),
            g.define_same_as_first(node),
            g.use_register(op.input(0)),
            g.use_register(op.input(1)),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_f64x4_min(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        self.emit_u32_2_instruction_operands(
            ArchOpcode::X64FMin as u32
                | LaneSizeField::encode(LaneSize::L64)
                | VectorLengthField::encode(VectorLength::V256),
            g.define_same_as_first(node),
            g.use_register(op.input(0)),
            g.use_register(op.input(1)),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_i16x16_ge_s(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        self.emit_u32_2_instruction_operands(
            ArchOpcode::X64IGeS as u32
                | LaneSizeField::encode(LaneSize::L16)
                | VectorLengthField::encode(VectorLength::V256),
            g.define_same_as_first(node),
            g.use_register(op.input(0)),
            g.use_register(op.input(1)),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_i16x16_ge_u(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        self.emit_u32_2_instruction_operands(
            ArchOpcode::X64IGeU as u32
                | LaneSizeField::encode(LaneSize::L16)
                | VectorLengthField::encode(VectorLength::V256),
            g.define_same_as_first(node),
            g.use_register(op.input(0)),
            g.use_register(op.input(1)),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_i16x16_gt_u(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        self.emit_u32_2_instruction_operands(
            ArchOpcode::X64IGtU as u32
                | LaneSizeField::encode(LaneSize::L16)
                | VectorLengthField::encode(VectorLength::V256),
            g.define_same_as_first(node),
            g.use_register(op.input(0)),
            g.use_register(op.input(1)),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_i16x16_ne(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        self.emit_u32_2_instruction_operands(
            ArchOpcode::X64INe as u32
                | LaneSizeField::encode(LaneSize::L16)
                | VectorLengthField::encode(VectorLength::V256),
            g.define_same_as_first(node),
            g.use_register(op.input(0)),
            g.use_register(op.input(1)),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_i16x8_ge_s(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        self.emit_u32_2_instruction_operands(
            ArchOpcode::X64IGeS as u32
                | LaneSizeField::encode(LaneSize::L16)
                | VectorLengthField::encode(VectorLength::V128),
            g.define_same_as_first(node),
            g.use_register(op.input(0)),
            g.use_register(op.input(1)),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_i16x8_ge_u(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        self.emit_u32_2_instruction_operands(
            ArchOpcode::X64IGeU as u32
                | LaneSizeField::encode(LaneSize::L16)
                | VectorLengthField::encode(VectorLength::V128),
            g.define_same_as_first(node),
            g.use_register(op.input(0)),
            g.use_register(op.input(1)),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_i16x8_gt_u(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        self.emit_u32_2_instruction_operands(
            ArchOpcode::X64IGtU as u32
                | LaneSizeField::encode(LaneSize::L16)
                | VectorLengthField::encode(VectorLength::V128),
            g.define_same_as_first(node),
            g.use_register(op.input(0)),
            g.use_register(op.input(1)),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_i16x8_ne(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        self.emit_u32_2_instruction_operands(
            ArchOpcode::X64INe as u32
                | LaneSizeField::encode(LaneSize::L16)
                | VectorLengthField::encode(VectorLength::V128),
            g.define_same_as_first(node),
            g.use_register(op.input(0)),
            g.use_register(op.input(1)),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_i32x4_ge_s(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        self.emit_u32_2_instruction_operands(
            ArchOpcode::X64IGeS as u32
                | LaneSizeField::encode(LaneSize::L32)
                | VectorLengthField::encode(VectorLength::V128),
            g.define_same_as_first(node),
            g.use_register(op.input(0)),
            g.use_register(op.input(1)),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_i32x4_ge_u(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        self.emit_u32_2_instruction_operands(
            ArchOpcode::X64IGeU as u32
                | LaneSizeField::encode(LaneSize::L32)
                | VectorLengthField::encode(VectorLength::V128),
            g.define_same_as_first(node),
            g.use_register(op.input(0)),
            g.use_register(op.input(1)),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_i32x4_gt_u(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        self.emit_u32_2_instruction_operands(
            ArchOpcode::X64IGtU as u32
                | LaneSizeField::encode(LaneSize::L32)
                | VectorLengthField::encode(VectorLength::V128),
            g.define_same_as_first(node),
            g.use_register(op.input(0)),
            g.use_register(op.input(1)),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_i32x4_ne(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        self.emit_u32_2_instruction_operands(
            ArchOpcode::X64INe as u32
                | LaneSizeField::encode(LaneSize::L32)
                | VectorLengthField::encode(VectorLength::V128),
            g.define_same_as_first(node),
            g.use_register(op.input(0)),
            g.use_register(op.input(1)),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_i32x8_ge_s(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        self.emit_u32_2_instruction_operands(
            ArchOpcode::X64IGeS as u32
                | LaneSizeField::encode(LaneSize::L32)
                | VectorLengthField::encode(VectorLength::V256),
            g.define_same_as_first(node),
            g.use_register(op.input(0)),
            g.use_register(op.input(1)),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_i32x8_ge_u(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        self.emit_u32_2_instruction_operands(
            ArchOpcode::X64IGeU as u32
                | LaneSizeField::encode(LaneSize::L32)
                | VectorLengthField::encode(VectorLength::V256),
            g.define_same_as_first(node),
            g.use_register(op.input(0)),
            g.use_register(op.input(1)),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_i32x8_gt_u(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        self.emit_u32_2_instruction_operands(
            ArchOpcode::X64IGtU as u32
                | LaneSizeField::encode(LaneSize::L32)
                | VectorLengthField::encode(VectorLength::V256),
            g.define_same_as_first(node),
            g.use_register(op.input(0)),
            g.use_register(op.input(1)),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_i32x8_ne(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        self.emit_u32_2_instruction_operands(
            ArchOpcode::X64INe as u32
                | LaneSizeField::encode(LaneSize::L32)
                | VectorLengthField::encode(VectorLength::V256),
            g.define_same_as_first(node),
            g.use_register(op.input(0)),
            g.use_register(op.input(1)),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_i64x2_ne(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        self.emit_u32_2_instruction_operands(
            ArchOpcode::X64INe as u32
                | LaneSizeField::encode(LaneSize::L64)
                | VectorLengthField::encode(VectorLength::V128),
            g.define_same_as_first(node),
            g.use_register(op.input(0)),
            g.use_register(op.input(1)),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_i64x4_ne(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        self.emit_u32_2_instruction_operands(
            ArchOpcode::X64INe as u32
                | LaneSizeField::encode(LaneSize::L64)
                | VectorLengthField::encode(VectorLength::V256),
            g.define_same_as_first(node),
            g.use_register(op.input(0)),
            g.use_register(op.input(1)),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_i8x16_ge_s(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        self.emit_u32_2_instruction_operands(
            ArchOpcode::X64IGeS as u32
                | LaneSizeField::encode(LaneSize::L8)
                | VectorLengthField::encode(VectorLength::V128),
            g.define_same_as_first(node),
            g.use_register(op.input(0)),
            g.use_register(op.input(1)),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_i8x16_ge_u(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        self.emit_u32_2_instruction_operands(
            ArchOpcode::X64IGeU as u32
                | LaneSizeField::encode(LaneSize::L8)
                | VectorLengthField::encode(VectorLength::V128),
            g.define_same_as_first(node),
            g.use_register(op.input(0)),
            g.use_register(op.input(1)),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_i8x16_gt_u(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        self.emit_u32_2_instruction_operands(
            ArchOpcode::X64IGtU as u32
                | LaneSizeField::encode(LaneSize::L8)
                | VectorLengthField::encode(VectorLength::V128),
            g.define_same_as_first(node),
            g.use_register(op.input(0)),
            g.use_register(op.input(1)),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_i8x16_ne(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        self.emit_u32_2_instruction_operands(
            ArchOpcode::X64INe as u32
                | LaneSizeField::encode(LaneSize::L8)
                | VectorLengthField::encode(VectorLength::V128),
            g.define_same_as_first(node),
            g.use_register(op.input(0)),
            g.use_register(op.input(1)),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_i8x32_ge_s(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        self.emit_u32_2_instruction_operands(
            ArchOpcode::X64IGeS as u32
                | LaneSizeField::encode(LaneSize::L8)
                | VectorLengthField::encode(VectorLength::V256),
            g.define_same_as_first(node),
            g.use_register(op.input(0)),
            g.use_register(op.input(1)),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_i8x32_ge_u(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        self.emit_u32_2_instruction_operands(
            ArchOpcode::X64IGeU as u32
                | LaneSizeField::encode(LaneSize::L8)
                | VectorLengthField::encode(VectorLength::V256),
            g.define_same_as_first(node),
            g.use_register(op.input(0)),
            g.use_register(op.input(1)),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_i8x32_gt_u(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        self.emit_u32_2_instruction_operands(
            ArchOpcode::X64IGtU as u32
                | LaneSizeField::encode(LaneSize::L8)
                | VectorLengthField::encode(VectorLength::V256),
            g.define_same_as_first(node),
            g.use_register(op.input(0)),
            g.use_register(op.input(1)),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_i8x32_ne(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        self.emit_u32_2_instruction_operands(
            ArchOpcode::X64INe as u32
                | LaneSizeField::encode(LaneSize::L8)
                | VectorLengthField::encode(VectorLength::V256),
            g.define_same_as_first(node),
            g.use_register(op.input(0)),
            g.use_register(op.input(1)),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_i16x16_ext_mul_i8x16_s(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64I16x16ExtMulI8x16S as u32,
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64I16x16ExtMulI8x16S as u32,
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_i16x16_ext_mul_i8x16_u(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64I16x16ExtMulI8x16U as u32,
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64I16x16ExtMulI8x16U as u32,
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_i16x16_s_convert_i32x8(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64I16x16SConvertI32x8 as u32,
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64I16x16SConvertI32x8 as u32,
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_i16x16_u_convert_i32x8(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64I16x16UConvertI32x8 as u32,
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64I16x16UConvertI32x8 as u32,
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_i16x8_ext_mul_high_i8x16_s(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64I16x8ExtMulHighI8x16S as u32,
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64I16x8ExtMulHighI8x16S as u32,
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_i16x8_ext_mul_high_i8x16_u(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64I16x8ExtMulHighI8x16U as u32,
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64I16x8ExtMulHighI8x16U as u32,
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_i16x8_ext_mul_low_i8x16_s(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64I16x8ExtMulLowI8x16S as u32,
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64I16x8ExtMulLowI8x16S as u32,
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_i16x8_ext_mul_low_i8x16_u(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64I16x8ExtMulLowI8x16U as u32,
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64I16x8ExtMulLowI8x16U as u32,
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_i16x8_q15_mul_r_sat_s(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64I16x8Q15MulRSatS as u32,
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64I16x8Q15MulRSatS as u32,
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_i16x8_relaxed_q15_mul_rs(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64I16x8RelaxedQ15MulRS as u32,
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64I16x8RelaxedQ15MulRS as u32,
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_i16x8_s_convert_i32x4(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64I16x8SConvertI32x4 as u32,
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64I16x8SConvertI32x4 as u32,
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_i16x8_u_convert_i32x4(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64I16x8UConvertI32x4 as u32,
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64I16x8UConvertI32x4 as u32,
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_i32x4_dot_i16x8_s(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64I32x4DotI16x8S as u32,
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64I32x4DotI16x8S as u32,
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_i32x4_ext_mul_high_i16x8_s(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64I32x4ExtMulHighI16x8S as u32,
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64I32x4ExtMulHighI16x8S as u32,
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_i32x4_ext_mul_high_i16x8_u(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64I32x4ExtMulHighI16x8U as u32,
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64I32x4ExtMulHighI16x8U as u32,
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_i32x4_ext_mul_low_i16x8_s(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64I32x4ExtMulLowI16x8S as u32,
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64I32x4ExtMulLowI16x8S as u32,
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_i32x4_ext_mul_low_i16x8_u(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64I32x4ExtMulLowI16x8U as u32,
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64I32x4ExtMulLowI16x8U as u32,
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_i32x8_dot_i16x16_s(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64I32x8DotI16x16S as u32,
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64I32x8DotI16x16S as u32,
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_i32x8_ext_mul_i16x8_s(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64I32x8ExtMulI16x8S as u32,
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64I32x8ExtMulI16x8S as u32,
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_i32x8_ext_mul_i16x8_u(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64I32x8ExtMulI16x8U as u32,
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64I32x8ExtMulI16x8U as u32,
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_i64x4_ext_mul_i32x4_s(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64I64x4ExtMulI32x4S as u32,
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64I64x4ExtMulI32x4S as u32,
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_i64x4_ext_mul_i32x4_u(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64I64x4ExtMulI32x4U as u32,
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64I64x4ExtMulI32x4U as u32,
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_i64x4_mul_even_i32x8_s(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64I64x4MulEvenI32x8S as u32,
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64I64x4MulEvenI32x8S as u32,
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_i64x4_mul_even_i32x8_u(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64I64x4MulEvenI32x8U as u32,
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64I64x4MulEvenI32x8U as u32,
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_i8x16_s_convert_i16x8(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64I8x16SConvertI16x8 as u32,
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64I8x16SConvertI16x8 as u32,
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_i8x16_u_convert_i16x8(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64I8x16UConvertI16x8 as u32,
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64I8x16UConvertI16x8 as u32,
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_i8x32_s_convert_i16x16(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64I8x32SConvertI16x16 as u32,
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64I8x32SConvertI16x16 as u32,
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_i8x32_u_convert_i16x16(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64I8x32UConvertI16x16 as u32,
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64I8x32UConvertI16x16 as u32,
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_f32x4_add(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64FAdd as u32
                    | LaneSizeField::encode(LaneSize::L32)
                    | VectorLengthField::encode(VectorLength::V128),
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64FAdd as u32
                    | LaneSizeField::encode(LaneSize::L32)
                    | VectorLengthField::encode(VectorLength::V128),
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_f32x4_div(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64FDiv as u32
                    | LaneSizeField::encode(LaneSize::L32)
                    | VectorLengthField::encode(VectorLength::V128),
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64FDiv as u32
                    | LaneSizeField::encode(LaneSize::L32)
                    | VectorLengthField::encode(VectorLength::V128),
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_f32x4_eq(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64FEq as u32
                    | LaneSizeField::encode(LaneSize::L32)
                    | VectorLengthField::encode(VectorLength::V128),
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64FEq as u32
                    | LaneSizeField::encode(LaneSize::L32)
                    | VectorLengthField::encode(VectorLength::V128),
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_f32x4_le(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64FLe as u32
                    | LaneSizeField::encode(LaneSize::L32)
                    | VectorLengthField::encode(VectorLength::V128),
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64FLe as u32
                    | LaneSizeField::encode(LaneSize::L32)
                    | VectorLengthField::encode(VectorLength::V128),
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_f32x4_lt(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64FLt as u32
                    | LaneSizeField::encode(LaneSize::L32)
                    | VectorLengthField::encode(VectorLength::V128),
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64FLt as u32
                    | LaneSizeField::encode(LaneSize::L32)
                    | VectorLengthField::encode(VectorLength::V128),
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_f32x4_mul(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64FMul as u32
                    | LaneSizeField::encode(LaneSize::L32)
                    | VectorLengthField::encode(VectorLength::V128),
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64FMul as u32
                    | LaneSizeField::encode(LaneSize::L32)
                    | VectorLengthField::encode(VectorLength::V128),
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_f32x4_ne(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64FNe as u32
                    | LaneSizeField::encode(LaneSize::L32)
                    | VectorLengthField::encode(VectorLength::V128),
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64FNe as u32
                    | LaneSizeField::encode(LaneSize::L32)
                    | VectorLengthField::encode(VectorLength::V128),
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_f32x4_sub(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64FSub as u32
                    | LaneSizeField::encode(LaneSize::L32)
                    | VectorLengthField::encode(VectorLength::V128),
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64FSub as u32
                    | LaneSizeField::encode(LaneSize::L32)
                    | VectorLengthField::encode(VectorLength::V128),
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_f32x8_add(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64FAdd as u32
                    | LaneSizeField::encode(LaneSize::L32)
                    | VectorLengthField::encode(VectorLength::V256),
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64FAdd as u32
                    | LaneSizeField::encode(LaneSize::L32)
                    | VectorLengthField::encode(VectorLength::V256),
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_f32x8_div(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64FDiv as u32
                    | LaneSizeField::encode(LaneSize::L32)
                    | VectorLengthField::encode(VectorLength::V256),
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64FDiv as u32
                    | LaneSizeField::encode(LaneSize::L32)
                    | VectorLengthField::encode(VectorLength::V256),
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_f32x8_eq(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64FEq as u32
                    | LaneSizeField::encode(LaneSize::L32)
                    | VectorLengthField::encode(VectorLength::V256),
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64FEq as u32
                    | LaneSizeField::encode(LaneSize::L32)
                    | VectorLengthField::encode(VectorLength::V256),
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_f32x8_le(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64FLe as u32
                    | LaneSizeField::encode(LaneSize::L32)
                    | VectorLengthField::encode(VectorLength::V256),
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64FLe as u32
                    | LaneSizeField::encode(LaneSize::L32)
                    | VectorLengthField::encode(VectorLength::V256),
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_f32x8_lt(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64FLt as u32
                    | LaneSizeField::encode(LaneSize::L32)
                    | VectorLengthField::encode(VectorLength::V256),
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64FLt as u32
                    | LaneSizeField::encode(LaneSize::L32)
                    | VectorLengthField::encode(VectorLength::V256),
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_f32x8_mul(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64FMul as u32
                    | LaneSizeField::encode(LaneSize::L32)
                    | VectorLengthField::encode(VectorLength::V256),
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64FMul as u32
                    | LaneSizeField::encode(LaneSize::L32)
                    | VectorLengthField::encode(VectorLength::V256),
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_f32x8_ne(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64FNe as u32
                    | LaneSizeField::encode(LaneSize::L32)
                    | VectorLengthField::encode(VectorLength::V256),
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64FNe as u32
                    | LaneSizeField::encode(LaneSize::L32)
                    | VectorLengthField::encode(VectorLength::V256),
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_f32x8_sub(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64FSub as u32
                    | LaneSizeField::encode(LaneSize::L32)
                    | VectorLengthField::encode(VectorLength::V256),
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64FSub as u32
                    | LaneSizeField::encode(LaneSize::L32)
                    | VectorLengthField::encode(VectorLength::V256),
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_f64x2_add(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64FAdd as u32
                    | LaneSizeField::encode(LaneSize::L64)
                    | VectorLengthField::encode(VectorLength::V128),
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64FAdd as u32
                    | LaneSizeField::encode(LaneSize::L64)
                    | VectorLengthField::encode(VectorLength::V128),
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_f64x2_div(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64FDiv as u32
                    | LaneSizeField::encode(LaneSize::L64)
                    | VectorLengthField::encode(VectorLength::V128),
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64FDiv as u32
                    | LaneSizeField::encode(LaneSize::L64)
                    | VectorLengthField::encode(VectorLength::V128),
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_f64x2_eq(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64FEq as u32
                    | LaneSizeField::encode(LaneSize::L64)
                    | VectorLengthField::encode(VectorLength::V128),
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64FEq as u32
                    | LaneSizeField::encode(LaneSize::L64)
                    | VectorLengthField::encode(VectorLength::V128),
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_f64x2_le(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64FLe as u32
                    | LaneSizeField::encode(LaneSize::L64)
                    | VectorLengthField::encode(VectorLength::V128),
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64FLe as u32
                    | LaneSizeField::encode(LaneSize::L64)
                    | VectorLengthField::encode(VectorLength::V128),
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_f64x2_lt(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64FLt as u32
                    | LaneSizeField::encode(LaneSize::L64)
                    | VectorLengthField::encode(VectorLength::V128),
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64FLt as u32
                    | LaneSizeField::encode(LaneSize::L64)
                    | VectorLengthField::encode(VectorLength::V128),
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_f64x2_mul(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64FMul as u32
                    | LaneSizeField::encode(LaneSize::L64)
                    | VectorLengthField::encode(VectorLength::V128),
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64FMul as u32
                    | LaneSizeField::encode(LaneSize::L64)
                    | VectorLengthField::encode(VectorLength::V128),
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_f64x2_ne(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64FNe as u32
                    | LaneSizeField::encode(LaneSize::L64)
                    | VectorLengthField::encode(VectorLength::V128),
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64FNe as u32
                    | LaneSizeField::encode(LaneSize::L64)
                    | VectorLengthField::encode(VectorLength::V128),
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_f64x2_sub(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64FSub as u32
                    | LaneSizeField::encode(LaneSize::L64)
                    | VectorLengthField::encode(VectorLength::V128),
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64FSub as u32
                    | LaneSizeField::encode(LaneSize::L64)
                    | VectorLengthField::encode(VectorLength::V128),
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_f64x4_add(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64FAdd as u32
                    | LaneSizeField::encode(LaneSize::L64)
                    | VectorLengthField::encode(VectorLength::V256),
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64FAdd as u32
                    | LaneSizeField::encode(LaneSize::L64)
                    | VectorLengthField::encode(VectorLength::V256),
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_f64x4_div(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64FDiv as u32
                    | LaneSizeField::encode(LaneSize::L64)
                    | VectorLengthField::encode(VectorLength::V256),
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64FDiv as u32
                    | LaneSizeField::encode(LaneSize::L64)
                    | VectorLengthField::encode(VectorLength::V256),
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_f64x4_eq(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64FEq as u32
                    | LaneSizeField::encode(LaneSize::L64)
                    | VectorLengthField::encode(VectorLength::V256),
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64FEq as u32
                    | LaneSizeField::encode(LaneSize::L64)
                    | VectorLengthField::encode(VectorLength::V256),
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_f64x4_le(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64FLe as u32
                    | LaneSizeField::encode(LaneSize::L64)
                    | VectorLengthField::encode(VectorLength::V256),
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64FLe as u32
                    | LaneSizeField::encode(LaneSize::L64)
                    | VectorLengthField::encode(VectorLength::V256),
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_f64x4_lt(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64FLt as u32
                    | LaneSizeField::encode(LaneSize::L64)
                    | VectorLengthField::encode(VectorLength::V256),
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64FLt as u32
                    | LaneSizeField::encode(LaneSize::L64)
                    | VectorLengthField::encode(VectorLength::V256),
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_f64x4_mul(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64FMul as u32
                    | LaneSizeField::encode(LaneSize::L64)
                    | VectorLengthField::encode(VectorLength::V256),
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64FMul as u32
                    | LaneSizeField::encode(LaneSize::L64)
                    | VectorLengthField::encode(VectorLength::V256),
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_f64x4_ne(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64FNe as u32
                    | LaneSizeField::encode(LaneSize::L64)
                    | VectorLengthField::encode(VectorLength::V256),
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64FNe as u32
                    | LaneSizeField::encode(LaneSize::L64)
                    | VectorLengthField::encode(VectorLength::V256),
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_f64x4_sub(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64FSub as u32
                    | LaneSizeField::encode(LaneSize::L64)
                    | VectorLengthField::encode(VectorLength::V256),
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64FSub as u32
                    | LaneSizeField::encode(LaneSize::L64)
                    | VectorLengthField::encode(VectorLength::V256),
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_i16x16_add(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IAdd as u32
                    | LaneSizeField::encode(LaneSize::L16)
                    | VectorLengthField::encode(VectorLength::V256),
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IAdd as u32
                    | LaneSizeField::encode(LaneSize::L16)
                    | VectorLengthField::encode(VectorLength::V256),
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_i16x16_add_sat_s(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IAddSatS as u32
                    | LaneSizeField::encode(LaneSize::L16)
                    | VectorLengthField::encode(VectorLength::V256),
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IAddSatS as u32
                    | LaneSizeField::encode(LaneSize::L16)
                    | VectorLengthField::encode(VectorLength::V256),
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_i16x16_add_sat_u(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IAddSatU as u32
                    | LaneSizeField::encode(LaneSize::L16)
                    | VectorLengthField::encode(VectorLength::V256),
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IAddSatU as u32
                    | LaneSizeField::encode(LaneSize::L16)
                    | VectorLengthField::encode(VectorLength::V256),
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_i16x16_eq(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IEq as u32
                    | LaneSizeField::encode(LaneSize::L16)
                    | VectorLengthField::encode(VectorLength::V256),
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IEq as u32
                    | LaneSizeField::encode(LaneSize::L16)
                    | VectorLengthField::encode(VectorLength::V256),
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_i16x16_gt_s(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IGtS as u32
                    | LaneSizeField::encode(LaneSize::L16)
                    | VectorLengthField::encode(VectorLength::V256),
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IGtS as u32
                    | LaneSizeField::encode(LaneSize::L16)
                    | VectorLengthField::encode(VectorLength::V256),
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_i16x16_max_s(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IMaxS as u32
                    | LaneSizeField::encode(LaneSize::L16)
                    | VectorLengthField::encode(VectorLength::V256),
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IMaxS as u32
                    | LaneSizeField::encode(LaneSize::L16)
                    | VectorLengthField::encode(VectorLength::V256),
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_i16x16_max_u(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IMaxU as u32
                    | LaneSizeField::encode(LaneSize::L16)
                    | VectorLengthField::encode(VectorLength::V256),
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IMaxU as u32
                    | LaneSizeField::encode(LaneSize::L16)
                    | VectorLengthField::encode(VectorLength::V256),
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_i16x16_min_s(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IMinS as u32
                    | LaneSizeField::encode(LaneSize::L16)
                    | VectorLengthField::encode(VectorLength::V256),
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IMinS as u32
                    | LaneSizeField::encode(LaneSize::L16)
                    | VectorLengthField::encode(VectorLength::V256),
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_i16x16_min_u(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IMinU as u32
                    | LaneSizeField::encode(LaneSize::L16)
                    | VectorLengthField::encode(VectorLength::V256),
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IMinU as u32
                    | LaneSizeField::encode(LaneSize::L16)
                    | VectorLengthField::encode(VectorLength::V256),
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_i16x16_mul(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IMul as u32
                    | LaneSizeField::encode(LaneSize::L16)
                    | VectorLengthField::encode(VectorLength::V256),
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IMul as u32
                    | LaneSizeField::encode(LaneSize::L16)
                    | VectorLengthField::encode(VectorLength::V256),
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_i16x16_rounding_average_u(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IRoundingAverageU as u32
                    | LaneSizeField::encode(LaneSize::L16)
                    | VectorLengthField::encode(VectorLength::V256),
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IRoundingAverageU as u32
                    | LaneSizeField::encode(LaneSize::L16)
                    | VectorLengthField::encode(VectorLength::V256),
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_i16x16_sub(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64ISub as u32
                    | LaneSizeField::encode(LaneSize::L16)
                    | VectorLengthField::encode(VectorLength::V256),
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64ISub as u32
                    | LaneSizeField::encode(LaneSize::L16)
                    | VectorLengthField::encode(VectorLength::V256),
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_i16x16_sub_sat_s(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64ISubSatS as u32
                    | LaneSizeField::encode(LaneSize::L16)
                    | VectorLengthField::encode(VectorLength::V256),
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64ISubSatS as u32
                    | LaneSizeField::encode(LaneSize::L16)
                    | VectorLengthField::encode(VectorLength::V256),
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_i16x16_sub_sat_u(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64ISubSatU as u32
                    | LaneSizeField::encode(LaneSize::L16)
                    | VectorLengthField::encode(VectorLength::V256),
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64ISubSatU as u32
                    | LaneSizeField::encode(LaneSize::L16)
                    | VectorLengthField::encode(VectorLength::V256),
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_i16x8_add(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IAdd as u32
                    | LaneSizeField::encode(LaneSize::L16)
                    | VectorLengthField::encode(VectorLength::V128),
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IAdd as u32
                    | LaneSizeField::encode(LaneSize::L16)
                    | VectorLengthField::encode(VectorLength::V128),
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_i16x8_add_sat_s(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IAddSatS as u32
                    | LaneSizeField::encode(LaneSize::L16)
                    | VectorLengthField::encode(VectorLength::V128),
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IAddSatS as u32
                    | LaneSizeField::encode(LaneSize::L16)
                    | VectorLengthField::encode(VectorLength::V128),
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_i16x8_add_sat_u(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IAddSatU as u32
                    | LaneSizeField::encode(LaneSize::L16)
                    | VectorLengthField::encode(VectorLength::V128),
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IAddSatU as u32
                    | LaneSizeField::encode(LaneSize::L16)
                    | VectorLengthField::encode(VectorLength::V128),
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_i16x8_eq(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IEq as u32
                    | LaneSizeField::encode(LaneSize::L16)
                    | VectorLengthField::encode(VectorLength::V128),
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IEq as u32
                    | LaneSizeField::encode(LaneSize::L16)
                    | VectorLengthField::encode(VectorLength::V128),
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_i16x8_gt_s(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IGtS as u32
                    | LaneSizeField::encode(LaneSize::L16)
                    | VectorLengthField::encode(VectorLength::V128),
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IGtS as u32
                    | LaneSizeField::encode(LaneSize::L16)
                    | VectorLengthField::encode(VectorLength::V128),
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_i16x8_max_s(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IMaxS as u32
                    | LaneSizeField::encode(LaneSize::L16)
                    | VectorLengthField::encode(VectorLength::V128),
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IMaxS as u32
                    | LaneSizeField::encode(LaneSize::L16)
                    | VectorLengthField::encode(VectorLength::V128),
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_i16x8_max_u(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IMaxU as u32
                    | LaneSizeField::encode(LaneSize::L16)
                    | VectorLengthField::encode(VectorLength::V128),
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IMaxU as u32
                    | LaneSizeField::encode(LaneSize::L16)
                    | VectorLengthField::encode(VectorLength::V128),
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_i16x8_min_s(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IMinS as u32
                    | LaneSizeField::encode(LaneSize::L16)
                    | VectorLengthField::encode(VectorLength::V128),
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IMinS as u32
                    | LaneSizeField::encode(LaneSize::L16)
                    | VectorLengthField::encode(VectorLength::V128),
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_i16x8_min_u(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IMinU as u32
                    | LaneSizeField::encode(LaneSize::L16)
                    | VectorLengthField::encode(VectorLength::V128),
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IMinU as u32
                    | LaneSizeField::encode(LaneSize::L16)
                    | VectorLengthField::encode(VectorLength::V128),
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_i16x8_mul(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IMul as u32
                    | LaneSizeField::encode(LaneSize::L16)
                    | VectorLengthField::encode(VectorLength::V128),
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IMul as u32
                    | LaneSizeField::encode(LaneSize::L16)
                    | VectorLengthField::encode(VectorLength::V128),
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_i16x8_rounding_average_u(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IRoundingAverageU as u32
                    | LaneSizeField::encode(LaneSize::L16)
                    | VectorLengthField::encode(VectorLength::V128),
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IRoundingAverageU as u32
                    | LaneSizeField::encode(LaneSize::L16)
                    | VectorLengthField::encode(VectorLength::V128),
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_i16x8_sub(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64ISub as u32
                    | LaneSizeField::encode(LaneSize::L16)
                    | VectorLengthField::encode(VectorLength::V128),
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64ISub as u32
                    | LaneSizeField::encode(LaneSize::L16)
                    | VectorLengthField::encode(VectorLength::V128),
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_i16x8_sub_sat_s(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64ISubSatS as u32
                    | LaneSizeField::encode(LaneSize::L16)
                    | VectorLengthField::encode(VectorLength::V128),
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64ISubSatS as u32
                    | LaneSizeField::encode(LaneSize::L16)
                    | VectorLengthField::encode(VectorLength::V128),
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_i16x8_sub_sat_u(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64ISubSatU as u32
                    | LaneSizeField::encode(LaneSize::L16)
                    | VectorLengthField::encode(VectorLength::V128),
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64ISubSatU as u32
                    | LaneSizeField::encode(LaneSize::L16)
                    | VectorLengthField::encode(VectorLength::V128),
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_i32x4_add(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IAdd as u32
                    | LaneSizeField::encode(LaneSize::L32)
                    | VectorLengthField::encode(VectorLength::V128),
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IAdd as u32
                    | LaneSizeField::encode(LaneSize::L32)
                    | VectorLengthField::encode(VectorLength::V128),
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_i32x4_eq(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IEq as u32
                    | LaneSizeField::encode(LaneSize::L32)
                    | VectorLengthField::encode(VectorLength::V128),
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IEq as u32
                    | LaneSizeField::encode(LaneSize::L32)
                    | VectorLengthField::encode(VectorLength::V128),
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_i32x4_gt_s(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IGtS as u32
                    | LaneSizeField::encode(LaneSize::L32)
                    | VectorLengthField::encode(VectorLength::V128),
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IGtS as u32
                    | LaneSizeField::encode(LaneSize::L32)
                    | VectorLengthField::encode(VectorLength::V128),
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_i32x4_max_s(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IMaxS as u32
                    | LaneSizeField::encode(LaneSize::L32)
                    | VectorLengthField::encode(VectorLength::V128),
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IMaxS as u32
                    | LaneSizeField::encode(LaneSize::L32)
                    | VectorLengthField::encode(VectorLength::V128),
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_i32x4_max_u(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IMaxU as u32
                    | LaneSizeField::encode(LaneSize::L32)
                    | VectorLengthField::encode(VectorLength::V128),
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IMaxU as u32
                    | LaneSizeField::encode(LaneSize::L32)
                    | VectorLengthField::encode(VectorLength::V128),
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_i32x4_min_s(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IMinS as u32
                    | LaneSizeField::encode(LaneSize::L32)
                    | VectorLengthField::encode(VectorLength::V128),
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IMinS as u32
                    | LaneSizeField::encode(LaneSize::L32)
                    | VectorLengthField::encode(VectorLength::V128),
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_i32x4_min_u(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IMinU as u32
                    | LaneSizeField::encode(LaneSize::L32)
                    | VectorLengthField::encode(VectorLength::V128),
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IMinU as u32
                    | LaneSizeField::encode(LaneSize::L32)
                    | VectorLengthField::encode(VectorLength::V128),
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_i32x4_mul(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IMul as u32
                    | LaneSizeField::encode(LaneSize::L32)
                    | VectorLengthField::encode(VectorLength::V128),
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IMul as u32
                    | LaneSizeField::encode(LaneSize::L32)
                    | VectorLengthField::encode(VectorLength::V128),
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_i32x4_sub(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64ISub as u32
                    | LaneSizeField::encode(LaneSize::L32)
                    | VectorLengthField::encode(VectorLength::V128),
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64ISub as u32
                    | LaneSizeField::encode(LaneSize::L32)
                    | VectorLengthField::encode(VectorLength::V128),
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_i32x8_add(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IAdd as u32
                    | LaneSizeField::encode(LaneSize::L32)
                    | VectorLengthField::encode(VectorLength::V256),
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IAdd as u32
                    | LaneSizeField::encode(LaneSize::L32)
                    | VectorLengthField::encode(VectorLength::V256),
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_i32x8_eq(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IEq as u32
                    | LaneSizeField::encode(LaneSize::L32)
                    | VectorLengthField::encode(VectorLength::V256),
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IEq as u32
                    | LaneSizeField::encode(LaneSize::L32)
                    | VectorLengthField::encode(VectorLength::V256),
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_i32x8_gt_s(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IGtS as u32
                    | LaneSizeField::encode(LaneSize::L32)
                    | VectorLengthField::encode(VectorLength::V256),
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IGtS as u32
                    | LaneSizeField::encode(LaneSize::L32)
                    | VectorLengthField::encode(VectorLength::V256),
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_i32x8_max_s(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IMaxS as u32
                    | LaneSizeField::encode(LaneSize::L32)
                    | VectorLengthField::encode(VectorLength::V256),
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IMaxS as u32
                    | LaneSizeField::encode(LaneSize::L32)
                    | VectorLengthField::encode(VectorLength::V256),
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_i32x8_max_u(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IMaxU as u32
                    | LaneSizeField::encode(LaneSize::L32)
                    | VectorLengthField::encode(VectorLength::V256),
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IMaxU as u32
                    | LaneSizeField::encode(LaneSize::L32)
                    | VectorLengthField::encode(VectorLength::V256),
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_i32x8_min_s(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IMinS as u32
                    | LaneSizeField::encode(LaneSize::L32)
                    | VectorLengthField::encode(VectorLength::V256),
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IMinS as u32
                    | LaneSizeField::encode(LaneSize::L32)
                    | VectorLengthField::encode(VectorLength::V256),
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_i32x8_min_u(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IMinU as u32
                    | LaneSizeField::encode(LaneSize::L32)
                    | VectorLengthField::encode(VectorLength::V256),
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IMinU as u32
                    | LaneSizeField::encode(LaneSize::L32)
                    | VectorLengthField::encode(VectorLength::V256),
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_i32x8_mul(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IMul as u32
                    | LaneSizeField::encode(LaneSize::L32)
                    | VectorLengthField::encode(VectorLength::V256),
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IMul as u32
                    | LaneSizeField::encode(LaneSize::L32)
                    | VectorLengthField::encode(VectorLength::V256),
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_i32x8_sub(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64ISub as u32
                    | LaneSizeField::encode(LaneSize::L32)
                    | VectorLengthField::encode(VectorLength::V256),
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64ISub as u32
                    | LaneSizeField::encode(LaneSize::L32)
                    | VectorLengthField::encode(VectorLength::V256),
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_i64x2_add(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IAdd as u32
                    | LaneSizeField::encode(LaneSize::L64)
                    | VectorLengthField::encode(VectorLength::V128),
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IAdd as u32
                    | LaneSizeField::encode(LaneSize::L64)
                    | VectorLengthField::encode(VectorLength::V128),
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_i64x2_eq(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IEq as u32
                    | LaneSizeField::encode(LaneSize::L64)
                    | VectorLengthField::encode(VectorLength::V128),
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IEq as u32
                    | LaneSizeField::encode(LaneSize::L64)
                    | VectorLengthField::encode(VectorLength::V128),
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_i64x2_sub(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64ISub as u32
                    | LaneSizeField::encode(LaneSize::L64)
                    | VectorLengthField::encode(VectorLength::V128),
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64ISub as u32
                    | LaneSizeField::encode(LaneSize::L64)
                    | VectorLengthField::encode(VectorLength::V128),
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_i64x4_add(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IAdd as u32
                    | LaneSizeField::encode(LaneSize::L64)
                    | VectorLengthField::encode(VectorLength::V256),
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IAdd as u32
                    | LaneSizeField::encode(LaneSize::L64)
                    | VectorLengthField::encode(VectorLength::V256),
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_i64x4_eq(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IEq as u32
                    | LaneSizeField::encode(LaneSize::L64)
                    | VectorLengthField::encode(VectorLength::V256),
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IEq as u32
                    | LaneSizeField::encode(LaneSize::L64)
                    | VectorLengthField::encode(VectorLength::V256),
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_i64x4_gt_s(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IGtS as u32
                    | LaneSizeField::encode(LaneSize::L64)
                    | VectorLengthField::encode(VectorLength::V256),
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IGtS as u32
                    | LaneSizeField::encode(LaneSize::L64)
                    | VectorLengthField::encode(VectorLength::V256),
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_i64x4_sub(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64ISub as u32
                    | LaneSizeField::encode(LaneSize::L64)
                    | VectorLengthField::encode(VectorLength::V256),
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64ISub as u32
                    | LaneSizeField::encode(LaneSize::L64)
                    | VectorLengthField::encode(VectorLength::V256),
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_i8x16_add(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IAdd as u32
                    | LaneSizeField::encode(LaneSize::L8)
                    | VectorLengthField::encode(VectorLength::V128),
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IAdd as u32
                    | LaneSizeField::encode(LaneSize::L8)
                    | VectorLengthField::encode(VectorLength::V128),
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_i8x16_add_sat_s(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IAddSatS as u32
                    | LaneSizeField::encode(LaneSize::L8)
                    | VectorLengthField::encode(VectorLength::V128),
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IAddSatS as u32
                    | LaneSizeField::encode(LaneSize::L8)
                    | VectorLengthField::encode(VectorLength::V128),
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_i8x16_add_sat_u(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IAddSatU as u32
                    | LaneSizeField::encode(LaneSize::L8)
                    | VectorLengthField::encode(VectorLength::V128),
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IAddSatU as u32
                    | LaneSizeField::encode(LaneSize::L8)
                    | VectorLengthField::encode(VectorLength::V128),
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_i8x16_eq(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IEq as u32
                    | LaneSizeField::encode(LaneSize::L8)
                    | VectorLengthField::encode(VectorLength::V128),
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IEq as u32
                    | LaneSizeField::encode(LaneSize::L8)
                    | VectorLengthField::encode(VectorLength::V128),
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_i8x16_gt_s(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IGtS as u32
                    | LaneSizeField::encode(LaneSize::L8)
                    | VectorLengthField::encode(VectorLength::V128),
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IGtS as u32
                    | LaneSizeField::encode(LaneSize::L8)
                    | VectorLengthField::encode(VectorLength::V128),
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_i8x16_max_s(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IMaxS as u32
                    | LaneSizeField::encode(LaneSize::L8)
                    | VectorLengthField::encode(VectorLength::V128),
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IMaxS as u32
                    | LaneSizeField::encode(LaneSize::L8)
                    | VectorLengthField::encode(VectorLength::V128),
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_i8x16_max_u(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IMaxU as u32
                    | LaneSizeField::encode(LaneSize::L8)
                    | VectorLengthField::encode(VectorLength::V128),
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IMaxU as u32
                    | LaneSizeField::encode(LaneSize::L8)
                    | VectorLengthField::encode(VectorLength::V128),
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_i8x16_min_s(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IMinS as u32
                    | LaneSizeField::encode(LaneSize::L8)
                    | VectorLengthField::encode(VectorLength::V128),
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IMinS as u32
                    | LaneSizeField::encode(LaneSize::L8)
                    | VectorLengthField::encode(VectorLength::V128),
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_i8x16_min_u(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IMinU as u32
                    | LaneSizeField::encode(LaneSize::L8)
                    | VectorLengthField::encode(VectorLength::V128),
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IMinU as u32
                    | LaneSizeField::encode(LaneSize::L8)
                    | VectorLengthField::encode(VectorLength::V128),
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_i8x16_rounding_average_u(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IRoundingAverageU as u32
                    | LaneSizeField::encode(LaneSize::L8)
                    | VectorLengthField::encode(VectorLength::V128),
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IRoundingAverageU as u32
                    | LaneSizeField::encode(LaneSize::L8)
                    | VectorLengthField::encode(VectorLength::V128),
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_i8x16_sub(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64ISub as u32
                    | LaneSizeField::encode(LaneSize::L8)
                    | VectorLengthField::encode(VectorLength::V128),
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64ISub as u32
                    | LaneSizeField::encode(LaneSize::L8)
                    | VectorLengthField::encode(VectorLength::V128),
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_i8x16_sub_sat_s(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64ISubSatS as u32
                    | LaneSizeField::encode(LaneSize::L8)
                    | VectorLengthField::encode(VectorLength::V128),
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64ISubSatS as u32
                    | LaneSizeField::encode(LaneSize::L8)
                    | VectorLengthField::encode(VectorLength::V128),
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_i8x16_sub_sat_u(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64ISubSatU as u32
                    | LaneSizeField::encode(LaneSize::L8)
                    | VectorLengthField::encode(VectorLength::V128),
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64ISubSatU as u32
                    | LaneSizeField::encode(LaneSize::L8)
                    | VectorLengthField::encode(VectorLength::V128),
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_i8x32_add(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IAdd as u32
                    | LaneSizeField::encode(LaneSize::L8)
                    | VectorLengthField::encode(VectorLength::V256),
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IAdd as u32
                    | LaneSizeField::encode(LaneSize::L8)
                    | VectorLengthField::encode(VectorLength::V256),
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_i8x32_add_sat_s(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IAddSatS as u32
                    | LaneSizeField::encode(LaneSize::L8)
                    | VectorLengthField::encode(VectorLength::V256),
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IAddSatS as u32
                    | LaneSizeField::encode(LaneSize::L8)
                    | VectorLengthField::encode(VectorLength::V256),
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_i8x32_add_sat_u(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IAddSatU as u32
                    | LaneSizeField::encode(LaneSize::L8)
                    | VectorLengthField::encode(VectorLength::V256),
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IAddSatU as u32
                    | LaneSizeField::encode(LaneSize::L8)
                    | VectorLengthField::encode(VectorLength::V256),
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_i8x32_eq(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IEq as u32
                    | LaneSizeField::encode(LaneSize::L8)
                    | VectorLengthField::encode(VectorLength::V256),
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IEq as u32
                    | LaneSizeField::encode(LaneSize::L8)
                    | VectorLengthField::encode(VectorLength::V256),
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_i8x32_gt_s(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IGtS as u32
                    | LaneSizeField::encode(LaneSize::L8)
                    | VectorLengthField::encode(VectorLength::V256),
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IGtS as u32
                    | LaneSizeField::encode(LaneSize::L8)
                    | VectorLengthField::encode(VectorLength::V256),
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_i8x32_max_s(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IMaxS as u32
                    | LaneSizeField::encode(LaneSize::L8)
                    | VectorLengthField::encode(VectorLength::V256),
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IMaxS as u32
                    | LaneSizeField::encode(LaneSize::L8)
                    | VectorLengthField::encode(VectorLength::V256),
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_i8x32_max_u(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IMaxU as u32
                    | LaneSizeField::encode(LaneSize::L8)
                    | VectorLengthField::encode(VectorLength::V256),
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IMaxU as u32
                    | LaneSizeField::encode(LaneSize::L8)
                    | VectorLengthField::encode(VectorLength::V256),
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_i8x32_min_s(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IMinS as u32
                    | LaneSizeField::encode(LaneSize::L8)
                    | VectorLengthField::encode(VectorLength::V256),
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IMinS as u32
                    | LaneSizeField::encode(LaneSize::L8)
                    | VectorLengthField::encode(VectorLength::V256),
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_i8x32_min_u(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IMinU as u32
                    | LaneSizeField::encode(LaneSize::L8)
                    | VectorLengthField::encode(VectorLength::V256),
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IMinU as u32
                    | LaneSizeField::encode(LaneSize::L8)
                    | VectorLengthField::encode(VectorLength::V256),
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_i8x32_rounding_average_u(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IRoundingAverageU as u32
                    | LaneSizeField::encode(LaneSize::L8)
                    | VectorLengthField::encode(VectorLength::V256),
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IRoundingAverageU as u32
                    | LaneSizeField::encode(LaneSize::L8)
                    | VectorLengthField::encode(VectorLength::V256),
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_i8x32_sub(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64ISub as u32
                    | LaneSizeField::encode(LaneSize::L8)
                    | VectorLengthField::encode(VectorLength::V256),
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64ISub as u32
                    | LaneSizeField::encode(LaneSize::L8)
                    | VectorLengthField::encode(VectorLength::V256),
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_i8x32_sub_sat_s(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64ISubSatS as u32
                    | LaneSizeField::encode(LaneSize::L8)
                    | VectorLengthField::encode(VectorLength::V256),
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64ISubSatS as u32
                    | LaneSizeField::encode(LaneSize::L8)
                    | VectorLengthField::encode(VectorLength::V256),
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_i8x32_sub_sat_u(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64ISubSatU as u32
                    | LaneSizeField::encode(LaneSize::L8)
                    | VectorLengthField::encode(VectorLength::V256),
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64ISubSatU as u32
                    | LaneSizeField::encode(LaneSize::L8)
                    | VectorLengthField::encode(VectorLength::V256),
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_s128_and(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64SAnd as u32
                    | LaneSizeField::encode(LaneSize::L8)
                    | VectorLengthField::encode(VectorLength::V128),
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64SAnd as u32
                    | LaneSizeField::encode(LaneSize::L8)
                    | VectorLengthField::encode(VectorLength::V128),
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_s256_and(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64SAnd as u32
                    | LaneSizeField::encode(LaneSize::L8)
                    | VectorLengthField::encode(VectorLength::V256),
                g.define_as_register(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64SAnd as u32
                    | LaneSizeField::encode(LaneSize::L8)
                    | VectorLengthField::encode(VectorLength::V256),
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                0,
                Ptr::null(),
            );
        }
    }
}

/// Two 32-bit lanes of a 128-bit value.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanePair {
    pub input: OpIndex,
    pub lane0: i32,
    pub lane1: i32,
}

/// If these are lanes of a shuffle, finds out where it has them from.
pub unsafe fn look_through_shuffles(selector: Ptr<InstructionSelector>, mut pair: LanePair) -> LanePair {
    let lanes = SIMD128_SIZE / INT32_SIZE;
    let max_shuffles: i32 = 4;
    for _ in 0..max_shuffles {
        let op = selector.try_cast::<Simd128ShuffleOp, { OperationT::<Simd128ShuffleOp>::OPCODE as u8 }>(
            V::from_op_index(pair.input),
        );
        if op.is_null() || !matches!(op.kind, Simd128ShuffleOpKind::I8x16) {
            break;
        }
        let shuffle = op.shuffle.data();
        let mut lane0: u8 = 0;
        let mut lane1: u8 = 0;
        if !SimdShuffle::try_match32x1_shuffle(shuffle.offset(pair.lane0.wrapping_mul(INT32_SIZE) as isize), lane0.p())
            || !SimdShuffle::try_match32x1_shuffle(
                shuffle.offset(pair.lane1.wrapping_mul(INT32_SIZE) as isize),
                lane1.p(),
            )
            || lane0 as i32 / lanes != lane1 as i32 / lanes
        {
            break;
        }
        pair = LanePair {
            input: op.input((lane0 as i32 / lanes) as usize).base,
            lane0: lane0 as i32 % lanes,
            lane1: lane1 as i32 % lanes,
        };
    }
    pair
}

/// An extending multiplication of the 32-bit lanes {lane} and {lane} + 1. The
/// instructions for it, pmuldq and pmuludq, multiply the lanes 0 and 2. So where
/// shuffles have put lanes into place for the operation, they aren't needed:
/// with intrinsics for x64, compiled to WebAssembly, those often are lanes 0
/// and 2.
pub unsafe fn visit_i64x2_ext_mul(
    selector: Ptr<InstructionSelector>,
    node: OpIndex,
    mut opcode: ArchOpcode,
    even_lanes_opcode: ArchOpcode,
    lane: i32,
) {
    let g = X64OperandGenerator::new(selector);
    let op = (*selector).cast::<Simd128BinopOp>(V::from_op_index(node));
    let mut pairs: [LanePair; 2] = [
        look_through_shuffles(selector, LanePair { input: op.left().base, lane0: lane, lane1: lane.wrapping_add(1) }),
        look_through_shuffles(selector, LanePair { input: op.right().base, lane0: lane, lane1: lane.wrapping_add(1) }),
    ];
    let mut inputs = rt::room!([InstructionOperand; 2]);
    rt::construct_array(inputs.p().cast::<InstructionOperand>(), rt::len(inputs.p()), |e_1| {
        *e_1.m() = InstructionOperand::new()
    });
    if pairs[0].input.eq(op.left().base) && pairs[1].input.eq(op.right().base) {
        inputs[0] = g.use_register(op.left().base);
        inputs[1] = g.use_register(op.right().base);
    } else {
        opcode = even_lanes_opcode;
        for i in 0..2i32 {
            let LanePair { input, lane0, lane1 } = *pairs.p().cast::<LanePair>().offset(i as isize);
            if lane0 == 0 && lane1 == 2 {
                *inputs.p().cast::<InstructionOperand>().offset(i as isize).m() = g.use_register(input);
            } else {
                *inputs.p().cast::<InstructionOperand>().offset(i as isize).m() = g.temp_simd128_register();
                let mask = lane0 | (lane0 << 2) | (lane1 << 4) | (lane1 << 6);
                selector.emit_u32_2_instruction_operands(
                    ArchOpcode::X64S32x4Swizzle as u32,
                    *inputs.p().cast::<InstructionOperand>().offset(i as isize),
                    g.use_register(input),
                    g.use_immediate(mask),
                    0,
                    Ptr::null(),
                );
            }
        }
    }
    selector.emit_u32_2_instruction_operands(
        opcode as u32,
        if selector.is_supported(CpuFeature::AVX) { g.define_as_register(node) } else { g.define_same_as_first(node) },
        inputs[0],
        inputs[1],
        0,
        Ptr::null(),
    );
}

/// Returns the size of the lanes if {shl} shifts them to the left and {shr} to
/// the right, and otherwise 0.
pub unsafe fn get_shifted_lane_size(shl: Simd128ShiftOpKind, shr: Simd128ShiftOpKind) -> i32 {
    if matches!(shl, Simd128ShiftOpKind::I64x2Shl) && matches!(shr, Simd128ShiftOpKind::I64x2ShrU) {
        return 8;
    }
    if matches!(shl, Simd128ShiftOpKind::I32x4Shl) && matches!(shr, Simd128ShiftOpKind::I32x4ShrU) {
        return 4;
    }
    if matches!(shl, Simd128ShiftOpKind::I16x8Shl) && matches!(shr, Simd128ShiftOpKind::I16x8ShrU) {
        return 2;
    }
    0
}

pub unsafe fn get_shifted_lane_size_simd256_shift_op_kind(shl: Simd256ShiftOpKind, shr: Simd256ShiftOpKind) -> i32 {
    if matches!(shl, Simd256ShiftOpKind::I64x4Shl) && matches!(shr, Simd256ShiftOpKind::I64x4ShrU) {
        return 8;
    }
    if matches!(shl, Simd256ShiftOpKind::I32x8Shl) && matches!(shr, Simd256ShiftOpKind::I32x8ShrU) {
        return 4;
    }
    if matches!(shl, Simd256ShiftOpKind::I16x16Shl) && matches!(shr, Simd256ShiftOpKind::I16x16ShrU) {
        return 2;
    }
    0
}

/// Matches a rotation of the lanes of {input} by a number of whole bytes. It is
/// the {shuffle} of its bytes, the same one in both halves of 256 bits.
pub unsafe fn match_byte_rotation_simd128_shift_op(
    selector: Ptr<InstructionSelector>,
    left: OpIndex,
    right: OpIndex,
    input: Ptr<OpIndex>,
    shuffle: Ptr<u8>,
) -> bool {
    let mut shl =
        selector.try_cast::<Simd128ShiftOp, { OperationT::<Simd128ShiftOp>::OPCODE as u8 }>(V::from_op_index(left));
    let mut shr =
        selector.try_cast::<Simd128ShiftOp, { OperationT::<Simd128ShiftOp>::OPCODE as u8 }>(V::from_op_index(right));
    if shl.is_null() || shr.is_null() {
        return false;
    }
    let mut lane_size = get_shifted_lane_size(shl.kind, shr.kind);
    if lane_size == 0 {
        swap_mut(shl.p(), shr.p());
        lane_size = get_shifted_lane_size(shl.kind, shr.kind);
        if lane_size == 0 {
            return false;
        }
    }
    let mut shl_bits: i32 = 0;
    let mut shr_bits: i32 = 0;
    if shl.input().ne(shr.input().base)
        || !selector.match_integral_word32_constant_i32(V::from_v_word32_word_with_bits(shl.shift()), shl_bits.p())
        || !selector.match_integral_word32_constant_i32(V::from_v_word32_word_with_bits(shr.shift()), shr_bits.p())
    {
        return false;
    }
    let lane_bits = lane_size.wrapping_mul(BITS_PER_BYTE);
    shl_bits &= lane_bits.wrapping_sub(1);
    shr_bits &= lane_bits.wrapping_sub(1);
    if shl_bits.wrapping_add(shr_bits) != lane_bits || shr_bits % BITS_PER_BYTE != 0 {
        return false;
    }
    *input.m() = shl.input().base;
    for i in 0..SIMD128_SIZE {
        *shuffle.offset(i as isize).m() = round_down_with_isize_i32(i, lane_size as isize)
            .wrapping_add(rt::rem(i + shr_bits / BITS_PER_BYTE, lane_size))
            as u8;
    }
    true
}

pub unsafe fn match_byte_rotation_simd256_shift_op(
    selector: Ptr<InstructionSelector>,
    left: OpIndex,
    right: OpIndex,
    input: Ptr<OpIndex>,
    shuffle: Ptr<u8>,
) -> bool {
    let mut shl =
        selector.try_cast::<Simd256ShiftOp, { OperationT::<Simd256ShiftOp>::OPCODE as u8 }>(V::from_op_index(left));
    let mut shr =
        selector.try_cast::<Simd256ShiftOp, { OperationT::<Simd256ShiftOp>::OPCODE as u8 }>(V::from_op_index(right));
    if shl.is_null() || shr.is_null() {
        return false;
    }
    let mut lane_size = get_shifted_lane_size_simd256_shift_op_kind(shl.kind, shr.kind);
    if lane_size == 0 {
        swap_mut(shl.p(), shr.p());
        lane_size = get_shifted_lane_size_simd256_shift_op_kind(shl.kind, shr.kind);
        if lane_size == 0 {
            return false;
        }
    }
    let mut shl_bits: i32 = 0;
    let mut shr_bits: i32 = 0;
    if shl.input().ne(shr.input().base)
        || !selector.match_integral_word32_constant_i32(V::from_v_word32_word_with_bits(shl.shift()), shl_bits.p())
        || !selector.match_integral_word32_constant_i32(V::from_v_word32_word_with_bits(shr.shift()), shr_bits.p())
    {
        return false;
    }
    let lane_bits = lane_size.wrapping_mul(BITS_PER_BYTE);
    shl_bits &= lane_bits.wrapping_sub(1);
    shr_bits &= lane_bits.wrapping_sub(1);
    if shl_bits.wrapping_add(shr_bits) != lane_bits || shr_bits % BITS_PER_BYTE != 0 {
        return false;
    }
    *input.m() = shl.input().base;
    for i in 0..SIMD128_SIZE {
        *shuffle.offset(i as isize).m() = round_down_with_isize_i32(i, lane_size as isize)
            .wrapping_add(rt::rem(i + shr_bits / BITS_PER_BYTE, lane_size))
            as u8;
    }
    true
}

/// Or and xor. The two halves of a rotation have no bits in common.
pub unsafe fn visit_s128_or_xor(selector: Ptr<InstructionSelector>, node: OpIndex, opcode: ArchOpcode) {
    let g = X64OperandGenerator::new(selector);
    let op = (*selector).cast::<Simd128BinopOp>(V::from_op_index(node));
    let has_avx = selector.is_supported(CpuFeature::AVX);
    let mut input = OpIndex::new();
    rt::local!(shuffle, [u8; SIMD128_SIZE as usize]);
    if match_byte_rotation_simd128_shift_op(selector, op.left().base, op.right().base, input.p(), shuffle.cast()) {
        let mut shuffle32x4 = rt::room!([u8; 4]);
        if SimdShuffle::try_match32x4_shuffle(shuffle.cast(), shuffle32x4.p().cast()) {
            selector.emit_u32_2_instruction_operands(
                ArchOpcode::X64S32x4Swizzle as u32,
                g.define_as_register(node),
                g.use_register(input),
                g.use_immediate(SimdShuffle::pack_shuffle4(shuffle32x4.p().cast()) as i32),
                0,
                Ptr::null(),
            );
        } else {
            selector.emit_u32_5_instruction_operands(
                ArchOpcode::X64I8x16Shuffle as u32,
                if has_avx { g.define_as_register(node) } else { g.define_same_as_first(node) },
                g.use_register(input),
                g.use_immediate(SimdShuffle::pack4_lanes(shuffle.cast())),
                g.use_immediate(SimdShuffle::pack4_lanes(shuffle.cast::<u8>().add(4))),
                g.use_immediate(SimdShuffle::pack4_lanes(shuffle.cast::<u8>().add(8))),
                g.use_immediate(SimdShuffle::pack4_lanes(shuffle.cast::<u8>().add(12))),
                0,
                Ptr::null(),
            );
        }
        return;
    }
    selector.emit_u32_2_instruction_operands(
        opcode as u32 | LaneSizeField::encode(LaneSize::L8) | VectorLengthField::encode(VectorLength::V128),
        if has_avx { g.define_as_register(node) } else { g.define_same_as_first(node) },
        g.use_register(op.left().base),
        g.use_register(op.right().base),
        0,
        Ptr::null(),
    );
}

pub unsafe fn visit_s256_or_xor(selector: Ptr<InstructionSelector>, node: OpIndex, opcode: ArchOpcode) {
    let g = X64OperandGenerator::new(selector);
    let op = (*selector).cast::<Simd256BinopOp>(V::from_op_index(node));
    let mut input = OpIndex::new();
    rt::local!(shuffle, [u8; SIMD128_SIZE as usize]);
    if match_byte_rotation_simd256_shift_op(selector, op.left(), op.right(), input.p(), shuffle.cast()) {
        let mut shuffle32x4 = rt::room!([u8; 4]);
        if SimdShuffle::try_match32x4_shuffle(shuffle.cast(), shuffle32x4.p().cast()) {
            selector.emit_u32_2_instruction_operands(
                ArchOpcode::X64Vpshufd as u32,
                g.define_as_register(node),
                g.use_register(input),
                g.use_immediate(SimdShuffle::pack_shuffle4(shuffle32x4.p().cast()) as i32),
                0,
                Ptr::null(),
            );
        } else {
            selector.emit_u32_5_instruction_operands(
                ArchOpcode::X64Vpshufb as u32,
                g.define_as_register(node),
                g.use_register(input),
                g.use_immediate(SimdShuffle::pack4_lanes(shuffle.cast())),
                g.use_immediate(SimdShuffle::pack4_lanes(shuffle.cast::<u8>().add(4))),
                g.use_immediate(SimdShuffle::pack4_lanes(shuffle.cast::<u8>().add(8))),
                g.use_immediate(SimdShuffle::pack4_lanes(shuffle.cast::<u8>().add(12))),
                0,
                Ptr::null(),
            );
        }
        return;
    }
    selector.emit_u32_2_instruction_operands(
        opcode as u32 | LaneSizeField::encode(LaneSize::L8) | VectorLengthField::encode(VectorLength::V256),
        g.define_as_register(node),
        g.use_register(op.left()),
        g.use_register(op.right()),
        0,
        Ptr::null(),
    );
}

impl InstructionSelector {
    pub unsafe fn visit_i64x2_ext_mul_low_i32x4_s(&self, node: OpIndex) {
        visit_i64x2_ext_mul(
            self.p(),
            node,
            ArchOpcode::X64I64x2ExtMulLowI32x4S,
            ArchOpcode::X64I64x2ExtMulEvenI32x4S,
            0,
        );
    }

    pub unsafe fn visit_i64x2_ext_mul_high_i32x4_s(&self, node: OpIndex) {
        visit_i64x2_ext_mul(
            self.p(),
            node,
            ArchOpcode::X64I64x2ExtMulHighI32x4S,
            ArchOpcode::X64I64x2ExtMulEvenI32x4S,
            2,
        );
    }

    pub unsafe fn visit_i64x2_ext_mul_low_i32x4_u(&self, node: OpIndex) {
        visit_i64x2_ext_mul(
            self.p(),
            node,
            ArchOpcode::X64I64x2ExtMulLowI32x4U,
            ArchOpcode::X64I64x2ExtMulEvenI32x4U,
            0,
        );
    }

    pub unsafe fn visit_i64x2_ext_mul_high_i32x4_u(&self, node: OpIndex) {
        visit_i64x2_ext_mul(
            self.p(),
            node,
            ArchOpcode::X64I64x2ExtMulHighI32x4U,
            ArchOpcode::X64I64x2ExtMulEvenI32x4U,
            2,
        );
    }

    pub unsafe fn visit_s128_or(&self, node: OpIndex) { visit_s128_or_xor(self.p(), node, ArchOpcode::X64SOr); }

    pub unsafe fn visit_s128_xor(&self, node: OpIndex) { visit_s128_or_xor(self.p(), node, ArchOpcode::X64SXor); }

    pub unsafe fn visit_s256_or(&self, node: OpIndex) { visit_s256_or_xor(self.p(), node, ArchOpcode::X64SOr); }

    pub unsafe fn visit_s256_xor(&self, node: OpIndex) { visit_s256_or_xor(self.p(), node, ArchOpcode::X64SXor); }

    pub unsafe fn visit_f16x8_add(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = (*self).cast::<Simd128BinopOp>(V::from_op_index(node));
        let code = ArchOpcode::X64FAdd as u32
            | LaneSizeField::encode(LaneSize::L16)
            | VectorLengthField::encode(VectorLength::V128);
        if use_avx10_1() {
            self.emit_u32_2_instruction_operands(
                code,
                g.define_as_register(node),
                g.use_register(op.left().base),
                g.use_register(op.right().base),
                0,
                Ptr::null(),
            );
        } else {
            let mut temps: [InstructionOperand; 2] = [g.temp_simd256_register(), g.temp_simd256_register()];
            self.emit_u32_2_instruction_operands(
                code,
                g.define_as_register(node),
                g.use_unique_register(op.left().base),
                g.use_unique_register(op.right().base),
                arraysize!(temps),
                temps.p().cast(),
            );
        }
    }

    pub unsafe fn visit_f16x8_sub(&self, node: OpIndex) {
        let operands = X64OperandGenerator::new(self.p());
        let operation = (*self).cast::<Simd128BinopOp>(V::from_op_index(node));
        let code = ArchOpcode::X64FSub as u32
            | LaneSizeField::encode(LaneSize::L16)
            | VectorLengthField::encode(VectorLength::V128);
        if use_avx10_1() {
            self.emit_u32_2_instruction_operands(
                code,
                operands.define_as_register(node),
                operands.use_register(operation.left().base),
                operands.use_register(operation.right().base),
                0,
                Ptr::null(),
            );
        } else {
            let mut temps: [InstructionOperand; 2] =
                [operands.temp_simd256_register(), operands.temp_simd256_register()];
            self.emit_u32_2_instruction_operands(
                code,
                operands.define_as_register(node),
                operands.use_unique_register(operation.left().base),
                operands.use_unique_register(operation.right().base),
                arraysize!(temps),
                temps.p().cast(),
            );
        }
    }

    pub unsafe fn visit_f16x8_mul(&self, node: OpIndex) {
        let operands = X64OperandGenerator::new(self.p());
        let operation = (*self).cast::<Simd128BinopOp>(V::from_op_index(node));
        let code = ArchOpcode::X64FMul as u32
            | LaneSizeField::encode(LaneSize::L16)
            | VectorLengthField::encode(VectorLength::V128);
        if use_avx10_1() {
            self.emit_u32_2_instruction_operands(
                code,
                operands.define_as_register(node),
                operands.use_register(operation.left().base),
                operands.use_register(operation.right().base),
                0,
                Ptr::null(),
            );
        } else {
            let mut temps: [InstructionOperand; 2] =
                [operands.temp_simd256_register(), operands.temp_simd256_register()];
            self.emit_u32_2_instruction_operands(
                code,
                operands.define_as_register(node),
                operands.use_unique_register(operation.left().base),
                operands.use_unique_register(operation.right().base),
                arraysize!(temps),
                temps.p().cast(),
            );
        }
    }

    pub unsafe fn visit_f16x8_div(&self, node: OpIndex) {
        let operands = X64OperandGenerator::new(self.p());
        let operation = (*self).cast::<Simd128BinopOp>(V::from_op_index(node));
        let code = ArchOpcode::X64FDiv as u32
            | LaneSizeField::encode(LaneSize::L16)
            | VectorLengthField::encode(VectorLength::V128);
        if use_avx10_1() {
            self.emit_u32_2_instruction_operands(
                code,
                operands.define_as_register(node),
                operands.use_register(operation.left().base),
                operands.use_register(operation.right().base),
                0,
                Ptr::null(),
            );
        } else {
            let mut temps: [InstructionOperand; 2] =
                [operands.temp_simd256_register(), operands.temp_simd256_register()];
            self.emit_u32_2_instruction_operands(
                code,
                operands.define_as_register(node),
                operands.use_unique_register(operation.left().base),
                operands.use_unique_register(operation.right().base),
                arraysize!(temps),
                temps.p().cast(),
            );
        }
    }

    pub unsafe fn visit_f16x8_eq(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        let mut temps: [InstructionOperand; 2] = [g.temp_simd256_register(), g.temp_simd256_register()];
        let temp_count: usize = rt::len(temps.p());
        self.emit_u32_2_instruction_operands(
            ArchOpcode::X64FEq as u32
                | LaneSizeField::encode(LaneSize::L16)
                | VectorLengthField::encode(VectorLength::V128),
            g.define_as_register(node),
            g.use_unique_register(op.input(0)),
            g.use_unique_register(op.input(1)),
            temp_count,
            temps.p().cast(),
        );
    }

    pub unsafe fn visit_f16x8_le(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        let mut temps: [InstructionOperand; 2] = [g.temp_simd256_register(), g.temp_simd256_register()];
        let temp_count: usize = rt::len(temps.p());
        self.emit_u32_2_instruction_operands(
            ArchOpcode::X64FLe as u32
                | LaneSizeField::encode(LaneSize::L16)
                | VectorLengthField::encode(VectorLength::V128),
            g.define_as_register(node),
            g.use_unique_register(op.input(0)),
            g.use_unique_register(op.input(1)),
            temp_count,
            temps.p().cast(),
        );
    }

    pub unsafe fn visit_f16x8_lt(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        let mut temps: [InstructionOperand; 2] = [g.temp_simd256_register(), g.temp_simd256_register()];
        let temp_count: usize = rt::len(temps.p());
        self.emit_u32_2_instruction_operands(
            ArchOpcode::X64FLt as u32
                | LaneSizeField::encode(LaneSize::L16)
                | VectorLengthField::encode(VectorLength::V128),
            g.define_as_register(node),
            g.use_unique_register(op.input(0)),
            g.use_unique_register(op.input(1)),
            temp_count,
            temps.p().cast(),
        );
    }

    pub unsafe fn visit_f16x8_max(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        let mut temps: [InstructionOperand; 2] = [g.temp_simd256_register(), g.temp_simd256_register()];
        let temp_count: usize = rt::len(temps.p());
        self.emit_u32_2_instruction_operands(
            ArchOpcode::X64FMax as u32
                | LaneSizeField::encode(LaneSize::L16)
                | VectorLengthField::encode(VectorLength::V128),
            g.define_as_register(node),
            g.use_unique_register(op.input(0)),
            g.use_unique_register(op.input(1)),
            temp_count,
            temps.p().cast(),
        );
    }

    pub unsafe fn visit_f16x8_min(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        let mut temps: [InstructionOperand; 2] = [g.temp_simd256_register(), g.temp_simd256_register()];
        let temp_count: usize = rt::len(temps.p());
        self.emit_u32_2_instruction_operands(
            ArchOpcode::X64FMin as u32
                | LaneSizeField::encode(LaneSize::L16)
                | VectorLengthField::encode(VectorLength::V128),
            g.define_as_register(node),
            g.use_unique_register(op.input(0)),
            g.use_unique_register(op.input(1)),
            temp_count,
            temps.p().cast(),
        );
    }

    pub unsafe fn visit_f16x8_ne(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 2);
        let mut temps: [InstructionOperand; 2] = [g.temp_simd256_register(), g.temp_simd256_register()];
        let temp_count: usize = rt::len(temps.p());
        self.emit_u32_2_instruction_operands(
            ArchOpcode::X64FNe as u32
                | LaneSizeField::encode(LaneSize::L16)
                | VectorLengthField::encode(VectorLength::V128),
            g.define_as_register(node),
            g.use_unique_register(op.input(0)),
            g.use_unique_register(op.input(1)),
            temp_count,
            temps.p().cast(),
        );
    }

    pub unsafe fn visit_v128_any_true(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = (*self).cast::<Simd128TestOp>(V::from_op_index(node));
        rt::dcheck!(INPUT_COUNT_1 == 1);
        self.emit_u32_instruction_operand(
            ArchOpcode::X64V128AnyTrue as u32,
            g.define_as_register(node),
            g.use_unique_register(op.input().base),
            0,
            Ptr::null(),
        );
    }
}

pub unsafe fn is_v128_zero_const(selector: Ptr<InstructionSelector>, node: OpIndex) -> bool {
    let op = selector.get(V::from_op_index(node));
    let constant = op.try_cast::<Simd128ConstantOp, { OperationT::<Simd128ConstantOp>::OPCODE as u8 }>();
    if !constant.is_null() {
        return constant.is_zero();
    }
    false
}

pub unsafe fn match_simd128_constant(
    selector: Ptr<InstructionSelector>,
    node: OpIndex,
    constant: Ptr<array<u8, 16>>,
) -> bool {
    rt::dcheck!(!constant.is_null());
    let op = selector.get(V::from_op_index(node));
    let c = op.try_cast::<Simd128ConstantOp, { OperationT::<Simd128ConstantOp>::OPCODE as u8 }>();
    if !c.is_null() {
        *constant.m() = c.value;
        return true;
    }
    false
}

impl InstructionSelector {
    pub unsafe fn visit_s128_select(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = (*self).cast::<Simd128TernaryOp>(V::from_op_index(node));
        rt::dcheck!(INPUT_COUNT_3 == 3);
        let input1_is_zero = is_v128_zero_const(self.p(), op.input(1).base);
        let input2_is_zero = is_v128_zero_const(self.p(), op.input(2).base);
        // AVX10 vpternlogd requires dst to alias the mask.
        let same_as_mask = !self.is_supported(CpuFeature::AVX) || (use_avx10_1() && !input1_is_zero && !input2_is_zero);
        let dst: InstructionOperand =
            if same_as_mask { g.define_same_as_first(node) } else { g.define_as_register(node) };
        if input2_is_zero {
            // select(cond, input1, 0) -> and(cond, input1)
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64SAnd as u32 | VectorLengthField::encode(VectorLength::V128),
                dst,
                g.use_register(op.input(0).base),
                g.use_register(op.input(1).base),
                0,
                Ptr::null(),
            );
        } else if input1_is_zero {
            // select(cond, 0, input2) -> and(not(cond), input2)
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64SAndNot as u32 | VectorLengthField::encode(VectorLength::V128),
                dst,
                g.use_register(op.input(0).base),
                g.use_register(op.input(2).base),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_3_instruction_operands(
                ArchOpcode::X64SSelect as u32 | VectorLengthField::encode(VectorLength::V128),
                dst,
                g.use_register(op.input(0).base),
                g.use_register(op.input(1).base),
                g.use_register(op.input(2).base),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_s256_select(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = (*self).cast::<Simd256TernaryOp>(V::from_op_index(node));
        // vpternlogd requires dst to alias the mask.
        let dst: InstructionOperand =
            if use_avx10_1() { g.define_same_as_first(node) } else { g.define_as_register(node) };
        self.emit_u32_3_instruction_operands(
            ArchOpcode::X64SSelect as u32 | VectorLengthField::encode(VectorLength::V256),
            dst,
            g.use_register(op.input(0).base),
            g.use_register(op.input(1).base),
            g.use_register(op.input(2).base),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_s128_and_not(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = (*self).cast::<Simd128BinopOp>(V::from_op_index(node));
        rt::dcheck!(INPUT_COUNT_2 == 2);
        // andnps a b does ~a & b, but we want a & !b, so flip the input.
        self.emit_u32_2_instruction_operands(
            ArchOpcode::X64SAndNot as u32 | VectorLengthField::encode(VectorLength::V128),
            if self.is_supported(CpuFeature::AVX) { g.define_as_register(node) } else { g.define_same_as_first(node) },
            g.use_register(op.right().base),
            g.use_register(op.left().base),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_s256_and_not(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = (*self).cast::<Simd256BinopOp>(V::from_op_index(node));
        rt::dcheck!(INPUT_COUNT_2 == 2);
        // andnps a b does ~a & b, but we want a & !b, so flip the input.
        self.emit_u32_2_instruction_operands(
            ArchOpcode::X64SAndNot as u32 | VectorLengthField::encode(VectorLength::V256),
            if self.is_supported(CpuFeature::AVX) { g.define_as_register(node) } else { g.define_same_as_first(node) },
            g.use_register(op.right()),
            g.use_register(op.left()),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_f64x2_abs(&self, node: OpIndex) {
        let op = (*self).cast::<Simd128UnaryOp>(V::from_op_index(node));
        rt::dcheck!(INPUT_COUNT_1 == 1);
        visit_float_unop(
            self.p(),
            node,
            op.input().base,
            ArchOpcode::X64FAbs as u32
                | LaneSizeField::encode(LaneSize::L64)
                | VectorLengthField::encode(VectorLength::V128),
        );
    }

    pub unsafe fn visit_f64x2_neg(&self, node: OpIndex) {
        let op = (*self).cast::<Simd128UnaryOp>(V::from_op_index(node));
        rt::dcheck!(INPUT_COUNT_1 == 1);
        visit_float_unop(
            self.p(),
            node,
            op.input().base,
            ArchOpcode::X64FNeg as u32
                | LaneSizeField::encode(LaneSize::L64)
                | VectorLengthField::encode(VectorLength::V128),
        );
    }

    pub unsafe fn visit_f32x4_u_convert_i32x4(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = (*self).cast::<Simd128UnaryOp>(V::from_op_index(node));
        rt::dcheck!(INPUT_COUNT_1 == 1);
        let value = op.input().base;
        // f32x4_s_convert_i32x4 is more efficient than f32x4_u_convert_i32x4 on x64,
        // if the u32x4 input can fit into i32x4, we can use f32x4_s_convert_i32x4
        // instead. Input node with I32x4UConvertI16x8Low/I32x4UConvertI16x8High
        // opcode is one of this kinds.
        let mut can_use_sign_convert = false;
        let unop = self
            .get(V::from_op_index(value))
            .try_cast::<Simd128UnaryOp, { OperationT::<Simd128UnaryOp>::OPCODE as u8 }>();
        if !unop.is_null() {
            if matches!(
                unop.kind,
                Simd128UnaryOpKind::I32x4UConvertI16x8Low | Simd128UnaryOpKind::I32x4UConvertI16x8High
            ) {
                can_use_sign_convert = true;
            }
        }
        if can_use_sign_convert {
            self.emit_u32_instruction_operand(
                ArchOpcode::X64F32x4SConvertI32x4 as u32,
                g.define_as_register(node),
                g.use_register(op.input().base),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_instruction_operand(
                ArchOpcode::X64F32x4UConvertI32x4 as u32,
                g.define_same_as_first(node),
                g.use_register(op.input().base),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_f64x2_qfma(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 3);
        self.emit_u32_3_instruction_operands(
            ArchOpcode::X64F64x2Qfma as u32,
            g.use_register(node),
            g.use_register(op.input(0)),
            g.use_register(op.input(1)),
            g.use_register(op.input(2)),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_f64x2_qfms(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 3);
        self.emit_u32_3_instruction_operands(
            ArchOpcode::X64F64x2Qfms as u32,
            g.use_register(node),
            g.use_register(op.input(0)),
            g.use_register(op.input(1)),
            g.use_register(op.input(2)),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_f32x4_qfma(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 3);
        self.emit_u32_3_instruction_operands(
            ArchOpcode::X64F32x4Qfma as u32,
            g.use_register(node),
            g.use_register(op.input(0)),
            g.use_register(op.input(1)),
            g.use_register(op.input(2)),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_f32x4_qfms(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 3);
        self.emit_u32_3_instruction_operands(
            ArchOpcode::X64F32x4Qfms as u32,
            g.use_register(node),
            g.use_register(op.input(0)),
            g.use_register(op.input(1)),
            g.use_register(op.input(2)),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_f64x4_qfma(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 3);
        self.emit_u32_3_instruction_operands(
            ArchOpcode::X64F64x4Qfma as u32,
            g.use_register(node),
            g.use_register(op.input(0)),
            g.use_register(op.input(1)),
            g.use_register(op.input(2)),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_f64x4_qfms(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 3);
        self.emit_u32_3_instruction_operands(
            ArchOpcode::X64F64x4Qfms as u32,
            g.use_register(node),
            g.use_register(op.input(0)),
            g.use_register(op.input(1)),
            g.use_register(op.input(2)),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_f32x8_qfma(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 3);
        self.emit_u32_3_instruction_operands(
            ArchOpcode::X64F32x8Qfma as u32,
            g.use_register(node),
            g.use_register(op.input(0)),
            g.use_register(op.input(1)),
            g.use_register(op.input(2)),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_f32x8_qfms(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 3);
        self.emit_u32_3_instruction_operands(
            ArchOpcode::X64F32x8Qfms as u32,
            g.use_register(node),
            g.use_register(op.input(0)),
            g.use_register(op.input(1)),
            g.use_register(op.input(2)),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_f16x8_qfma(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 3);
        if use_avx10_1() {
            self.emit_u32_3_instruction_operands(
                ArchOpcode::X64F16x8Qfma as u32,
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                g.use_any(op.input(2)),
                0,
                Ptr::null(),
            );
            return;
        }
        let mut temps: [InstructionOperand; 2] = [g.temp_simd256_register(), g.temp_simd256_register()];
        self.emit_u32_3_instruction_operands(
            ArchOpcode::X64F16x8Qfma as u32,
            g.use_register(node),
            g.use_unique_register(op.input(0)),
            g.use_unique_register(op.input(1)),
            g.use_unique_register(op.input(2)),
            rt::len(temps.p()),
            temps.p().cast(),
        );
    }

    pub unsafe fn visit_f16x8_qfms(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = self.get(V::from_op_index(node));
        rt::dcheck!(op.input_count == 3);
        if use_avx10_1() {
            self.emit_u32_3_instruction_operands(
                ArchOpcode::X64F16x8Qfms as u32,
                g.define_same_as_first(node),
                g.use_register(op.input(0)),
                g.use_register(op.input(1)),
                g.use_any(op.input(2)),
                0,
                Ptr::null(),
            );
            return;
        }
        let mut temps: [InstructionOperand; 2] = [g.temp_simd256_register(), g.temp_simd256_register()];
        self.emit_u32_3_instruction_operands(
            ArchOpcode::X64F16x8Qfms as u32,
            g.use_register(node),
            g.use_unique_register(op.input(0)),
            g.use_unique_register(op.input(1)),
            g.use_unique_register(op.input(2)),
            rt::len(temps.p()),
            temps.p().cast(),
        );
    }

    pub unsafe fn visit_i64x2_neg(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = (*self).cast::<Simd128UnaryOp>(V::from_op_index(node));
        rt::dcheck!(INPUT_COUNT_1 == 1);
        // If AVX unsupported, make sure dst != src to avoid a move.
        let operand0: InstructionOperand = if self.is_supported(CpuFeature::AVX) {
            g.use_register(op.input().base)
        } else {
            g.use_unique_register(op.input().base)
        };
        self.emit_u32_instruction_operand(
            ArchOpcode::X64INeg as u32
                | LaneSizeField::encode(LaneSize::L64)
                | VectorLengthField::encode(VectorLength::V128),
            g.define_as_register(node),
            operand0,
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_i64x2_shr_s(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = (*self).cast::<Simd128ShiftOp>(V::from_op_index(node));
        rt::dcheck!(INPUT_COUNT_2 == 2);
        let dst: InstructionOperand =
            if self.is_supported(CpuFeature::AVX) { g.define_as_register(node) } else { g.define_same_as_first(node) };
        if g.can_be_immediate(op.shift().base) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IShrS as u32
                    | LaneSizeField::encode(LaneSize::L64)
                    | VectorLengthField::encode(VectorLength::V128),
                dst,
                g.use_register(op.input().base),
                g.use_immediate_op_index(op.shift().base),
                0,
                Ptr::null(),
            );
        } else {
            let mut temp_count: i32 = 0;
            let mut temps = rt::room!([InstructionOperand; 1]);
            rt::construct_array(temps.p().cast::<InstructionOperand>(), rt::len(temps.p()), |e_1| {
                *e_1.m() = InstructionOperand::new()
            });
            let input: InstructionOperand;
            if use_avx10_1() {
                input = g.use_register(op.input().base);
            } else {
                input = g.use_unique_register(op.input().base);
                *temps.p().cast::<InstructionOperand>().offset(temp_count as isize).m() = g.temp_simd128_register();
                temp_count = temp_count.wrapping_add(1);
            }
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IShrS as u32
                    | LaneSizeField::encode(LaneSize::L64)
                    | VectorLengthField::encode(VectorLength::V128),
                dst,
                input,
                g.use_register(op.shift().base),
                temp_count as usize,
                temps.p().cast(),
            );
        }
    }

    pub unsafe fn visit_i64x2_mul(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = (*self).cast::<Simd128BinopOp>(V::from_op_index(node));
        rt::dcheck!(INPUT_COUNT_2 == 2);
        let opcode = ArchOpcode::X64IMul as u32
            | LaneSizeField::encode(LaneSize::L64)
            | VectorLengthField::encode(VectorLength::V128);
        if use_avx10_1() {
            self.emit_u32_2_instruction_operands(
                opcode,
                g.define_as_register(node),
                g.use_register(op.left().base),
                g.use_register(op.right().base),
                0,
                Ptr::null(),
            );
            return;
        }
        let mut temps: [InstructionOperand; 1] = [g.temp_simd128_register()];
        self.emit_u32_2_instruction_operands(
            opcode,
            g.define_as_register(node),
            g.use_unique_register(op.left().base),
            g.use_unique_register(op.right().base),
            arraysize!(temps),
            temps.p().cast(),
        );
    }

    pub unsafe fn visit_i64x4_mul(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = (*self).cast::<Simd256BinopOp>(V::from_op_index(node));
        rt::dcheck!(INPUT_COUNT_2 == 2);
        let opcode = ArchOpcode::X64IMul as u32
            | LaneSizeField::encode(LaneSize::L64)
            | VectorLengthField::encode(VectorLength::V256);
        if use_avx10_1() {
            self.emit_u32_2_instruction_operands(
                opcode,
                g.define_as_register(node),
                g.use_register(op.left()),
                g.use_register(op.right()),
                0,
                Ptr::null(),
            );
            return;
        }
        let mut temps: [InstructionOperand; 1] = [g.temp_simd256_register()];
        self.emit_u32_2_instruction_operands(
            opcode,
            g.define_as_register(node),
            g.use_unique_register(op.left()),
            g.use_unique_register(op.right()),
            arraysize!(temps),
            temps.p().cast(),
        );
    }

    pub unsafe fn visit_i32x4_s_convert_f32x4(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = (*self).cast::<Simd128UnaryOp>(V::from_op_index(node));
        rt::dcheck!(INPUT_COUNT_1 == 1);
        self.emit_u32_instruction_operand(
            ArchOpcode::X64I32x4SConvertF32x4 as u32,
            if self.is_supported(CpuFeature::AVX) { g.define_as_register(node) } else { g.define_same_as_first(node) },
            g.use_register(op.input().base),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_i32x8_s_convert_f32x8(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = (*self).cast::<Simd256UnaryOp>(V::from_op_index(node));
        rt::dcheck!(INPUT_COUNT_1 == 1);
        self.emit_u32_instruction_operand(
            ArchOpcode::X64I32x8SConvertF32x8 as u32,
            g.define_as_register(node),
            g.use_register(op.input()),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_i32x4_u_convert_f32x4(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = (*self).cast::<Simd128UnaryOp>(V::from_op_index(node));
        rt::dcheck!(INPUT_COUNT_1 == 1);
        let mut temps: [InstructionOperand; 2] = [g.temp_simd128_register(), g.temp_simd128_register()];
        self.emit_u32_instruction_operand(
            ArchOpcode::X64I32x4UConvertF32x4 as u32,
            g.define_same_as_first(node),
            g.use_register(op.input().base),
            arraysize!(temps),
            temps.p().cast(),
        );
    }

    pub unsafe fn visit_i32x8_u_convert_f32x8(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = (*self).cast::<Simd256UnaryOp>(V::from_op_index(node));
        rt::dcheck!(INPUT_COUNT_1 == 1);
        let mut temps: [InstructionOperand; 2] = [g.temp_simd256_register(), g.temp_simd256_register()];
        self.emit_u32_instruction_operand(
            ArchOpcode::X64I32x8UConvertF32x8 as u32,
            g.define_same_as_first(node),
            g.use_register(op.input()),
            arraysize!(temps),
            temps.p().cast(),
        );
    }

    pub unsafe fn visit_f32x8_u_convert_i32x8(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = (*self).cast::<Simd256UnaryOp>(V::from_op_index(node));
        rt::dcheck!(INPUT_COUNT_1 == 1);
        let value = op.input();
        // F32x8SConvertI32x8 is more efficient than F32x8UConvertI32x8 on x64.
        let mut can_use_sign_convert = false;
        if self.is_op_mask_t::<{ OP_MASK_T_MASK_1095216660735 }, { OpMaskT::<Simd256UnaryOp, 0xff000000ff, 128849018934>::VALUE }>(V::from_op_index(value)) {
            can_use_sign_convert = true;
        }
        if can_use_sign_convert {
            self.emit_u32_instruction_operand(
                ArchOpcode::X64F32x8SConvertI32x8 as u32,
                g.define_as_register(node),
                g.use_register(op.input()),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_instruction_operand(
                ArchOpcode::X64F32x8UConvertI32x8 as u32,
                g.define_same_as_first(node),
                g.use_register(op.input()),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_extract_f128(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = (*self).cast::<Simd256Extract128LaneOp>(V::from_op_index(node));
        if op.lane == 0 {
            self.emit_identity(node);
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64ExtractF128 as u32,
                g.define_as_register(node),
                g.use_register(op.input().base),
                g.use_immediate(op.lane as i32),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_int32_abs_with_overflow(&self, node: OpIndex) { unreachable!() }

    pub unsafe fn visit_int64_abs_with_overflow(&self, node: OpIndex) { unreachable!() }
}

/// Returns true if shuffle can be decomposed into two 16x4 half shuffles
/// followed by a 16x8 blend.
/// E.g. [3 2 1 0 15 14 13 12].
pub unsafe fn try_match16x8_half_shuffle(shuffle16x8: Ptr<u8>, blend_mask: Ptr<u8>) -> bool {
    *blend_mask.m() = 0;
    for i in 0..8i32 {
        if (*shuffle16x8.offset(i as isize) & 4) as i32 != (i & 4) {
            return false;
        }
        *blend_mask.m() |= (if *shuffle16x8.offset(i as isize) > 7 { 1i32 } else { 0i32 } << i) as u8;
    }
    true
}

pub unsafe fn try_match_shufps(shuffle32x4: Ptr<u8>) -> bool {
    rt::dcheck!(8 > *shuffle32x4.add(2));
    rt::dcheck!(8 > *shuffle32x4.add(3));
    // shufps can be used if the first 2 indices select the first input [0-3], and
    // the other 2 indices select the second input [4-7].
    *shuffle32x4.add(0) < 4 && *shuffle32x4.add(1) < 4 && *shuffle32x4.add(2) > 3 && *shuffle32x4.add(3) > 3
}

pub unsafe fn try_match_one_input_is_zeros(
    selector: Ptr<InstructionSelector>,
    view: Ptr<SimdShuffleView>,
    shuffle: Ptr<u8>,
    needs_swap: Ptr<bool>,
) -> bool {
    *needs_swap.m() = false;
    let input0_is_zero = is_v128_zero_const(selector, view.input(0));
    let input1_is_zero = is_v128_zero_const(selector, view.input(1));
    if !input0_is_zero && !input1_is_zero {
        return false;
    }
    if input0_is_zero {
        *needs_swap.m() = true;
    }
    true
}

/// Returns how many instructions a shuffle takes.
pub unsafe fn shuffle_length(mut is_swizzle: bool, shuffle: array<u8, 16>) -> i32 {
    let mut needs_swap = false;
    SimdShuffle::canonicalize_shuffle::<16>(is_swizzle, shuffle.data_mut(), needs_swap.p(), is_swizzle.p());
    if is_swizzle {
        return if SimdShuffle::try_match_identity(shuffle.data_mut()) { 0 } else { 1 };
    }
    let mut arch_shuffle = Ptr::<ShuffleEntry16>::null();
    if SimdShuffle::try_match_arch_shuffle_16(shuffle.data_mut(), is_swizzle, arch_shuffle.p()) {
        match arch_shuffle.opcode {
            ArchOpcode::X64S64x2UnpackLow
            | ArchOpcode::X64S64x2UnpackHigh
            | ArchOpcode::X64S32x4UnpackLow
            | ArchOpcode::X64S32x4UnpackHigh
            | ArchOpcode::X64S16x8UnpackLow
            | ArchOpcode::X64S16x8UnpackHigh
            | ArchOpcode::X64S8x16UnpackLow
            | ArchOpcode::X64S8x16UnpackHigh => return 1,
            _ => {
                // At least as many as the general shuffle.
                return 3;
            }
        }
    }
    let mut offset: u8 = 0;
    let mut shuffle32x4 = rt::room!([u8; 4]);
    rt::local!(shuffle16x8, [u8; 8]);
    if SimdShuffle::try_match_concat(shuffle.data_mut(), offset.p())
        || (SimdShuffle::try_match32x4_shuffle(shuffle.data_mut(), shuffle32x4.p().cast())
            && try_match_shufps(shuffle32x4.p().cast()))
        || (SimdShuffle::try_match16x8_shuffle(shuffle.data_mut(), shuffle16x8.cast())
            && SimdShuffle::try_match_blend(shuffle.data_mut()))
    {
        return 1;
    }
    3
}

/// If inputs of a shuffle are shuffles, the lanes that it takes may come from no
/// more than two values. Then it is a shuffle of those. Looks at it that way if
/// that takes no more instructions than before.
pub unsafe fn try_combine_shuffles(selector: Ptr<InstructionSelector>, view: Ptr<SimdShuffleView>) -> bool {
    let mut inner = rt::room!([Ptr<Simd128ShuffleOp>; 2]);
    for i in 0..2i32 {
        *inner.p().cast::<Ptr<Simd128ShuffleOp>>().offset(i as isize).m() =
            selector.try_cast::<Simd128ShuffleOp, { OperationT::<Simd128ShuffleOp>::OPCODE as u8 }>(V::from_op_index(
                view.input(i),
            ));
        if !(*inner.p().cast::<Ptr<Simd128ShuffleOp>>().offset(i as isize)).is_null()
            && !matches!(
                (*inner.p().cast::<Ptr<Simd128ShuffleOp>>().offset(i as isize)).kind,
                Simd128ShuffleOpKind::I8x16
            )
        {
            *inner.p().cast::<Ptr<Simd128ShuffleOp>>().offset(i as isize).m() = Ptr::null();
        }
    }
    if inner[0].is_null() && inner[1].is_null() {
        return false;
    }
    rt::local!(old_shuffle, array<u8, 16>);
    copy_n::<_, _, ()>(view.data(), SIMD128_SIZE, old_shuffle.begin_mut());
    let old_length = shuffle_length(view.input(0).eq(view.input(1)), *old_shuffle);
    // Look through both inputs, or only through one of them.
    {
        let mut t = rt::room!([i32; 3]);
        *t.p().cast::<i32>().m() = 3;
        *t.p().cast::<i32>().add(1).m() = 1;
        *t.p().cast::<i32>().add(2).m() = 2;
        let range = initializer_list::<i32>::of(t.p().raw());
        for look_through in rt::values(range.begin(), range.end()) {
            rt::local!(shuffle, array<u8, 16>);
            let mut inputs = rt::room!([OpIndex; 2]);
            rt::construct_array(inputs.p().cast::<OpIndex>(), rt::len(inputs.p()), |e_2| *e_2.m() = OpIndex::new());
            let mut input_count: i32 = 0;
            let mut looked_through = false;
            let mut too_many_inputs = false;
            for i in 0..SIMD128_SIZE {
                let mut lane = *old_shuffle.index_mut(i as usize) as i32;
                let index = lane / SIMD128_SIZE;
                let mut input = view.input(index);
                if !(*inner.p().cast::<Ptr<Simd128ShuffleOp>>().offset(index as isize)).is_null()
                    && (look_through & 1i32.wrapping_shl(index as u32)) != 0
                {
                    lane = *(*inner.p().cast::<Ptr<Simd128ShuffleOp>>().offset(index as isize))
                        .shuffle
                        .index((lane % SIMD128_SIZE) as usize) as i32;
                    input = (*inner.p().cast::<Ptr<Simd128ShuffleOp>>().offset(index as isize))
                        .input((lane / SIMD128_SIZE) as usize)
                        .base;
                    looked_through = true;
                }
                let mut new_index: i32 = 0;
                while new_index < input_count && (*inputs.p().cast::<OpIndex>().offset(new_index as isize)).ne(input) {
                    new_index += 1;
                }
                if new_index == input_count {
                    if input_count == 2 {
                        too_many_inputs = true;
                        break;
                    }
                    *inputs.p().cast::<OpIndex>().offset(input_count as isize).m() = input;
                    input_count = input_count.wrapping_add(1);
                }
                *shuffle.index_mut(i as usize).m() =
                    (lane % SIMD128_SIZE).wrapping_add(new_index.wrapping_mul(SIMD128_SIZE)) as u8;
            }
            if !looked_through || too_many_inputs {
                continue;
            }
            if input_count == 1 {
                inputs[1] = inputs[0];
            }
            if shuffle_length(input_count == 1, *shuffle) > old_length {
                continue;
            }
            view.replace(inputs[0], inputs[1], shuffle);
            return true;
        }
    }
    false
}

impl InstructionSelector {
    pub unsafe fn visit_i8x16_shuffle(&self, node: OpIndex) {
        rt::local!(shuffle, [u8; SIMD128_SIZE as usize]);
        let mut is_swizzle = false;
        let mut view = self.simd_shuffle_view(node);
        let max_combined_shuffles: i32 = 4;
        for _ in 0..max_combined_shuffles {
            if !try_combine_shuffles(self.p(), view.p()) {
                break;
            }
        }
        self.canonicalize_shuffle(view.p(), shuffle.cast(), is_swizzle.p());
        let mut imm_count: i32 = 0;
        rt::local!(imms, [u32; MAX_IMMS as usize]);
        let g = X64OperandGenerator::new(self.p());
        // Swizzles don't generally need define_same_as_first to avoid a move.
        let mut no_same_as_first = is_swizzle;
        // We generally need use_register for input0, Use for input1.
        // TODO(v8:9198): We don't have 16-byte alignment for SIMD operands yet, but
        // we retain this logic (continue setting these in the various shuffle match
        // clauses), but ignore it when selecting registers or slots.
        let mut src0_needs_reg = true;
        let mut src1_needs_reg = false;
        let mut opcode = ArchOpcode::X64I8x16Shuffle; // general shuffle is the default
        let mut offset: u8 = 0;
        let mut shuffle32x4 = rt::room!([u8; 4]);
        rt::local!(shuffle16x8, [u8; 8]);
        let mut index: i32 = 0;
        let mut arch_shuffle = Ptr::<ShuffleEntry16>::null();
        let mut needs_swap = false;
        if SimdShuffle::try_match_concat(shuffle.cast(), offset.p()) {
            if SimdShuffle::try_match32x4_rotate(shuffle.cast(), shuffle32x4.p().cast(), is_swizzle) {
                let shuffle_mask = SimdShuffle::pack_shuffle4(shuffle32x4.p().cast());
                opcode = ArchOpcode::X64S32x4Rotate;
                let v = imm_count;
                imm_count = v.wrapping_add(1);
                *imms.cast::<u32>().offset(v as isize).m() = shuffle_mask as u32;
            } else {
                // Swap inputs from the normal order for (v)palignr.
                self.swap_shuffle_inputs(view.p());
                is_swizzle = false; // It's simpler to just handle the general case.
                no_same_as_first = CpuFeatures::is_supported(CpuFeature::AVX);
                // TODO(v8:9608): also see v8:9083
                src1_needs_reg = true;
                opcode = ArchOpcode::X64S8x16Alignr;
                // palignr takes a single imm8 offset.
                let v = imm_count;
                imm_count = v.wrapping_add(1);
                *imms.cast::<u32>().offset(v as isize).m() = offset as u32;
            }
        } else if SimdShuffle::try_match_arch_shuffle_16(shuffle.cast(), is_swizzle, arch_shuffle.p()) {
            opcode = arch_shuffle.opcode;
            src0_needs_reg = arch_shuffle.src0_needs_reg;
            // SSE can't take advantage of both operands in registers and needs
            // same-as-first.
            src1_needs_reg = arch_shuffle.src1_needs_reg;
            no_same_as_first =
                self.is_supported(CpuFeature::AVX) && (is_swizzle || arch_shuffle.no_same_as_first_if_avx);
        } else if SimdShuffle::try_match32x4_shuffle(shuffle.cast(), shuffle32x4.p().cast()) {
            let shuffle_mask = SimdShuffle::pack_shuffle4(shuffle32x4.p().cast());
            if is_swizzle {
                if SimdShuffle::try_match_identity(shuffle.cast()) {
                    // Bypass normal shuffle code generation in this case.
                    let input = view.input(0);
                    // emit_identity
                    self.mark_as_used(input);
                    self.mark_as_defined(node);
                    self.set_rename(node, input);
                    return;
                } else {
                    // pshufd takes a single imm8 shuffle mask.
                    opcode = ArchOpcode::X64S32x4Swizzle;
                    no_same_as_first = true;
                    // TODO(v8:9083): This doesn't strictly require a register, forcing the
                    // swizzles to always use registers until generation of incorrect memory
                    // operands can be fixed.
                    src0_needs_reg = true;
                    let v = imm_count;
                    imm_count = v.wrapping_add(1);
                    *imms.cast::<u32>().offset(v as isize).m() = shuffle_mask as u32;
                }
            } else {
                // 2 operand shuffle
                // A blend is more efficient than a general 32x4 shuffle; try it first.
                if SimdShuffle::try_match_blend(shuffle.cast()) {
                    opcode = ArchOpcode::X64S16x8Blend;
                    let mut blend_mask = SimdShuffle::pack_blend4(shuffle32x4.p().cast());
                    let v = imm_count;
                    imm_count = v.wrapping_add(1);
                    *imms.cast::<u32>().offset(v as isize).m() = blend_mask as u32;
                    no_same_as_first = CpuFeatures::is_supported(CpuFeature::AVX);
                } else if try_match_shufps(shuffle32x4.p().cast()) {
                    opcode = ArchOpcode::X64Shufps;
                    let mask = SimdShuffle::pack_shuffle4(shuffle32x4.p().cast());
                    let v = imm_count;
                    imm_count = v.wrapping_add(1);
                    *imms.cast::<u32>().offset(v as isize).m() = mask as u32;
                    src1_needs_reg = true;
                    no_same_as_first = self.is_supported(CpuFeature::AVX);
                } else {
                    opcode = ArchOpcode::X64S32x4Shuffle;
                    no_same_as_first = true;
                    // TODO(v8:9083): src0 and src1 is used by pshufd in codegen, which
                    // requires memory to be 16-byte aligned, since we cannot guarantee that
                    // yet, force using a register here.
                    src0_needs_reg = true;
                    src1_needs_reg = true;
                    let v = imm_count;
                    imm_count = v.wrapping_add(1);
                    *imms.cast::<u32>().offset(v as isize).m() = shuffle_mask as u32;
                    let mut blend_mask = SimdShuffle::pack_blend4(shuffle32x4.p().cast());
                    let v_2 = imm_count;
                    imm_count = v_2.wrapping_add(1);
                    *imms.cast::<u32>().offset(v_2 as isize).m() = blend_mask as u32;
                }
            }
        } else if SimdShuffle::try_match16x8_shuffle(shuffle.cast(), shuffle16x8.cast()) {
            let mut blend_mask: u8 = 0;
            if SimdShuffle::try_match_blend(shuffle.cast()) {
                opcode = ArchOpcode::X64S16x8Blend;
                blend_mask = SimdShuffle::pack_blend8(shuffle16x8.cast());
                let v = imm_count;
                imm_count = v.wrapping_add(1);
                *imms.cast::<u32>().offset(v as isize).m() = blend_mask as u32;
                no_same_as_first = CpuFeatures::is_supported(CpuFeature::AVX);
            } else if SimdShuffle::try_match_splat::<8, 2>(shuffle.cast(), index.p()) {
                opcode = ArchOpcode::X64S16x8Dup;
                src0_needs_reg = false;
                let v = imm_count;
                imm_count = v.wrapping_add(1);
                *imms.cast::<u32>().offset(v as isize).m() = index as u32;
            } else if try_match16x8_half_shuffle(shuffle16x8.cast(), blend_mask.p()) {
                opcode = if is_swizzle { ArchOpcode::X64S16x8HalfShuffle1 } else { ArchOpcode::X64S16x8HalfShuffle2 };
                // Half-shuffles don't need define_same_as_first or use_register(src0).
                no_same_as_first = true;
                src0_needs_reg = false;
                let mask_lo = SimdShuffle::pack_shuffle4(shuffle16x8.cast());
                let mask_hi = SimdShuffle::pack_shuffle4(shuffle16x8.cast::<u8>().add(4));
                let v = imm_count;
                imm_count = v.wrapping_add(1);
                *imms.cast::<u32>().offset(v as isize).m() = mask_lo as u32;
                let v_2 = imm_count;
                imm_count = v_2.wrapping_add(1);
                *imms.cast::<u32>().offset(v_2 as isize).m() = mask_hi as u32;
                if !is_swizzle {
                    let v_3 = imm_count;
                    imm_count = v_3.wrapping_add(1);
                    *imms.cast::<u32>().offset(v_3 as isize).m() = blend_mask as u32;
                }
            }
        } else if SimdShuffle::try_match_splat_16(shuffle.cast(), index.p()) {
            opcode = ArchOpcode::X64S8x16Dup;
            no_same_as_first = self.is_supported(CpuFeature::AVX);
            src0_needs_reg = true;
            let v = imm_count;
            imm_count = v.wrapping_add(1);
            *imms.cast::<u32>().offset(v as isize).m() = index as u32;
        } else if try_match_one_input_is_zeros(self.p(), view.p(), shuffle.cast(), needs_swap.p()) {
            is_swizzle = true;
            // Swap zeros to input1
            if needs_swap {
                self.swap_shuffle_inputs(view.p());
                for i in 0..SIMD128_SIZE {
                    *shuffle.cast::<u8>().offset(i as isize).m() ^= SIMD128_SIZE as u8;
                }
            }
            if SimdShuffle::try_match_byte_to_dword_zero_extend(shuffle.cast()) {
                opcode = ArchOpcode::X64I32X4ShiftZeroExtendI8x16;
                no_same_as_first = true;
                src0_needs_reg = true;
                let v = imm_count;
                imm_count = v.wrapping_add(1);
                *imms.cast::<u32>().offset(v as isize).m() = shuffle[0] as u32;
            } else {
                // If the most significant bit (bit 7) of each byte of the shuffle control
                // mask is set, then constant zero is written in the result byte. Input1
                // is zeros now, we can avoid using input1 by setting bit 7 of shuffle[i]
                // to 1.
                for i in 0..SIMD128_SIZE {
                    if *shuffle.cast::<u8>().offset(i as isize) as i32 >= SIMD128_SIZE {
                        *shuffle.cast::<u8>().offset(i as isize).m() = 0x80;
                    }
                }
            }
        }
        if matches!(opcode, ArchOpcode::X64I8x16Shuffle) {
            no_same_as_first = !is_swizzle || self.is_supported(CpuFeature::AVX);
            src0_needs_reg = !no_same_as_first;
            *imms
                .cast::<u32>()
                .offset({
                    let v = imm_count;
                    imm_count = v.wrapping_add(1);
                    v
                } as isize)
                .m() = SimdShuffle::pack4_lanes(shuffle.cast()) as u32;
            *imms
                .cast::<u32>()
                .offset({
                    let v = imm_count;
                    imm_count = v.wrapping_add(1);
                    v
                } as isize)
                .m() = SimdShuffle::pack4_lanes(shuffle.cast::<u8>().add(4)) as u32;
            *imms
                .cast::<u32>()
                .offset({
                    let v = imm_count;
                    imm_count = v.wrapping_add(1);
                    v
                } as isize)
                .m() = SimdShuffle::pack4_lanes(shuffle.cast::<u8>().add(8)) as u32;
            *imms
                .cast::<u32>()
                .offset({
                    let v = imm_count;
                    imm_count = v.wrapping_add(1);
                    v
                } as isize)
                .m() = SimdShuffle::pack4_lanes(shuffle.cast::<u8>().add(12)) as u32;
        }
        // Use define_as_register(node) and Use(src0) if we can without forcing an extra
        // move instruction in the CodeGenerator.
        let input0 = view.input(0);
        let mut dst: InstructionOperand = if no_same_as_first {
            g.define_as_register(view.to_op_index())
        } else {
            g.define_same_as_first(view.to_op_index())
        };
        // TODO(v8:9198): Use src0_needs_reg when we have memory alignment for SIMD.
        let src0 = g.use_register(input0);
        let mut input_count: i32 = 0;
        rt::local!(inputs, [InstructionOperand; (2 + MAX_IMMS) as usize]);
        rt::construct_array(inputs.cast::<InstructionOperand>(), rt::len(inputs), |e_19| {
            *e_19.m() = InstructionOperand::new()
        });
        *inputs.cast::<InstructionOperand>().offset(input_count as isize).m() = src0;
        input_count = input_count.wrapping_add(1);
        if !is_swizzle {
            let input1 = view.input(1);
            // TODO(v8:9198): Use src1_needs_reg when we have memory alignment for SIMD.
            *inputs.cast::<InstructionOperand>().offset(input_count as isize).m() = g.use_register(input1);
            input_count = input_count.wrapping_add(1);
        }
        for i in 0..imm_count {
            *inputs.cast::<InstructionOperand>().offset(input_count as isize).m() =
                g.use_immediate(*imms.cast::<u32>().offset(i as isize) as i32);
            input_count = input_count.wrapping_add(1);
        }
        self.emit_u32_usize(opcode as u32, 1, dst.p(), input_count as usize, inputs.cast(), 0, Ptr::null());
    }
}

pub const MAX_IMMS: i32 = 6;

impl InstructionSelector {
    pub unsafe fn visit_i8x16_swizzle(&self, node: OpIndex) {
        let mut opcode = ArchOpcode::X64I8x16Swizzle as u32;
        let binop = (*self).cast::<Simd128BinopOp>(V::from_op_index(node));
        rt::dcheck!(INPUT_COUNT_2 == 2);
        // DCHECK(binop.kind == any_of(Simd128BinopOp::Kind::I8x16Swizzle,
        //     Simd128BinopOp::Kind::I8x16RelaxedSwizzle));
        let relaxed = matches!(binop.kind, Simd128BinopOpKind::I8x16RelaxedSwizzle);
        let left = binop.left().base;
        let right = binop.right().base;
        if relaxed {
            opcode |=
                <BitField<i32, 23, 9>>::encode::<{ <BitField<i32, 23, 9>>::MAX }, { BIT_FIELD_SHIFT_23 }>(true as i32);
        } else {
            rt::local!(imms, array<u8, 16>);
            if match_simd128_constant(self.p(), right, imms) {
                // If the indices vector is a const, check if they are in range, or if the
                // top bit is set, then we can avoid the paddusb in the codegen and simply
                // emit a pshufb.
                opcode |= <BitField<i32, 23, 9>>::encode::<{ <BitField<i32, 23, 9>>::MAX }, { BIT_FIELD_SHIFT_23 }>(
                    SimdSwizzle::all_in_range_or_top_bit_set(*imms) as i32,
                );
            }
        }
        let g = X64OperandGenerator::new(self.p());
        self.emit_u32_2_instruction_operands(
            opcode,
            if self.is_supported(CpuFeature::AVX) { g.define_as_register(node) } else { g.define_same_as_first(node) },
            g.use_register(left),
            g.use_register(right),
            0,
            Ptr::null(),
        );
    }
}

pub unsafe fn visit_relaxed_lane_select(selector: Ptr<InstructionSelector>, node: OpIndex, code: u32) {
    let g = X64OperandGenerator::new(selector);
    let op = selector.get(V::from_op_index(node));
    rt::dcheck!(op.input_count == 3);
    // pblendvb/blendvps/blendvpd copies src2 when mask is set, opposite from Wasm
    // semantics. Node's inputs are: mask, lhs, rhs (determined in
    // wasm-compiler.cc).
    if selector.is_supported(CpuFeature::AVX) {
        selector.emit_u32_3_instruction_operands(
            code,
            g.define_as_register(node),
            g.use_register(op.input(2)),
            g.use_register(op.input(1)),
            g.use_register(op.input(0)),
            0,
            Ptr::null(),
        );
    } else {
        // SSE4.1 pblendvb/blendvps/blendvpd requires xmm0 to hold the mask as an
        // implicit operand.
        selector.emit_u32_3_instruction_operands(
            code,
            g.define_same_as_first(node),
            g.use_register(op.input(2)),
            g.use_register(op.input(1)),
            g.use_fixed_xmm_register(op.input(0), XMM0),
            0,
            Ptr::null(),
        );
    }
}

impl InstructionSelector {
    pub unsafe fn visit_i8x16_relaxed_lane_select(&self, node: OpIndex) {
        visit_relaxed_lane_select(
            self.p(),
            node,
            ArchOpcode::X64Pblendvb as u32 | VectorLengthField::encode(VectorLength::V128),
        );
    }

    pub unsafe fn visit_i16x8_relaxed_lane_select(&self, node: OpIndex) {
        visit_relaxed_lane_select(
            self.p(),
            node,
            ArchOpcode::X64Pblendvb as u32 | VectorLengthField::encode(VectorLength::V128),
        );
    }

    pub unsafe fn visit_i32x4_relaxed_lane_select(&self, node: OpIndex) {
        visit_relaxed_lane_select(
            self.p(),
            node,
            ArchOpcode::X64Blendvps as u32 | VectorLengthField::encode(VectorLength::V128),
        );
    }

    pub unsafe fn visit_i64x2_relaxed_lane_select(&self, node: OpIndex) {
        visit_relaxed_lane_select(
            self.p(),
            node,
            ArchOpcode::X64Blendvpd as u32 | VectorLengthField::encode(VectorLength::V128),
        );
    }

    pub unsafe fn visit_i8x32_relaxed_lane_select(&self, node: OpIndex) {
        visit_relaxed_lane_select(
            self.p(),
            node,
            ArchOpcode::X64Pblendvb as u32 | VectorLengthField::encode(VectorLength::V256),
        );
    }

    pub unsafe fn visit_i16x16_relaxed_lane_select(&self, node: OpIndex) {
        visit_relaxed_lane_select(
            self.p(),
            node,
            ArchOpcode::X64Pblendvb as u32 | VectorLengthField::encode(VectorLength::V256),
        );
    }

    pub unsafe fn visit_i32x8_relaxed_lane_select(&self, node: OpIndex) {
        visit_relaxed_lane_select(
            self.p(),
            node,
            ArchOpcode::X64Blendvps as u32 | VectorLengthField::encode(VectorLength::V256),
        );
    }

    pub unsafe fn visit_i64x4_relaxed_lane_select(&self, node: OpIndex) {
        visit_relaxed_lane_select(
            self.p(),
            node,
            ArchOpcode::X64Blendvpd as u32 | VectorLengthField::encode(VectorLength::V256),
        );
    }
}

pub unsafe fn visit_f16x8_pmin_or_pmax(selector: Ptr<InstructionSelector>, node: OpIndex, opcode: ArchOpcode) {
    let g = X64OperandGenerator::new(selector);
    let op = (*selector).cast::<Simd128BinopOp>(V::from_op_index(node));
    rt::dcheck!(INPUT_COUNT_2 == 2);
    let dst = g.define_as_register(node);
    let instr_code = opcode as u32 | VectorLengthField::encode(VectorLength::V128);
    if use_avx10_1() {
        selector.emit_u32_2_instruction_operands(
            instr_code,
            dst,
            g.use_register(op.right().base),
            g.use_register(op.left().base),
            0,
            Ptr::null(),
        );
        return;
    }
    let mut temps: [InstructionOperand; 2] = [g.temp_simd256_register(), g.temp_simd256_register()];
    let temp_count: usize = arraysize!(temps);
    selector.emit_u32_2_instruction_operands(
        instr_code,
        dst,
        g.use_unique_register(op.right().base),
        g.use_unique_register(op.left().base),
        temp_count,
        temps.p().cast(),
    );
}

impl InstructionSelector {
    pub unsafe fn visit_f16x8_pmin(&self, node: OpIndex) {
        visit_f16x8_pmin_or_pmax(self.p(), node, ArchOpcode::X64Minph);
    }

    pub unsafe fn visit_f16x8_pmax(&self, node: OpIndex) {
        visit_f16x8_pmin_or_pmax(self.p(), node, ArchOpcode::X64Maxph);
    }

    pub unsafe fn visit_f16x8_demote_f64x2_zero(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = (*self).cast::<Simd128UnaryOp>(V::from_op_index(node));
        rt::dcheck!(INPUT_COUNT_1 == 1);
        let mut temps: [InstructionOperand; 3] =
            [g.temp_register(), g.temp_simd128_register(), g.temp_simd128_register()];
        let temp_count: usize = arraysize!(temps);
        self.emit_u32_instruction_operand(
            ArchOpcode::X64F16x8DemoteF64x2Zero as u32,
            g.define_as_register(node),
            g.use_unique_register(op.input().base),
            temp_count,
            temps.p().cast(),
        );
    }

    pub unsafe fn visit_f32x4_pmin(&self, node: OpIndex) {
        visit_min_or_max::<{ VectorLength::V128 as u8 }>(self.p(), node, ArchOpcode::X64Minps, true);
    }

    pub unsafe fn visit_f32x4_pmax(&self, node: OpIndex) {
        visit_min_or_max::<{ VectorLength::V128 as u8 }>(self.p(), node, ArchOpcode::X64Maxps, true);
    }

    pub unsafe fn visit_f64x2_pmin(&self, node: OpIndex) {
        visit_min_or_max::<{ VectorLength::V128 as u8 }>(self.p(), node, ArchOpcode::X64Minpd, true);
    }

    pub unsafe fn visit_f64x2_pmax(&self, node: OpIndex) {
        visit_min_or_max::<{ VectorLength::V128 as u8 }>(self.p(), node, ArchOpcode::X64Maxpd, true);
    }

    pub unsafe fn visit_f32x8_pmin(&self, node: OpIndex) {
        visit_min_or_max::<{ VectorLength::V256 as u8 }>(self.p(), node, ArchOpcode::X64F32x8Pmin, true);
    }

    pub unsafe fn visit_f32x8_pmax(&self, node: OpIndex) {
        visit_min_or_max::<{ VectorLength::V256 as u8 }>(self.p(), node, ArchOpcode::X64F32x8Pmax, true);
    }

    pub unsafe fn visit_f64x4_pmin(&self, node: OpIndex) {
        visit_min_or_max::<{ VectorLength::V256 as u8 }>(self.p(), node, ArchOpcode::X64F64x4Pmin, true);
    }

    pub unsafe fn visit_f64x4_pmax(&self, node: OpIndex) {
        visit_min_or_max::<{ VectorLength::V256 as u8 }>(self.p(), node, ArchOpcode::X64F64x4Pmax, true);
    }

    pub unsafe fn visit_f32x4_relaxed_min(&self, node: OpIndex) {
        visit_min_or_max::<{ VectorLength::V128 as u8 }>(self.p(), node, ArchOpcode::X64Minps, false);
    }

    pub unsafe fn visit_f32x4_relaxed_max(&self, node: OpIndex) {
        visit_min_or_max::<{ VectorLength::V128 as u8 }>(self.p(), node, ArchOpcode::X64Maxps, false);
    }

    pub unsafe fn visit_f64x2_relaxed_min(&self, node: OpIndex) {
        visit_min_or_max::<{ VectorLength::V128 as u8 }>(self.p(), node, ArchOpcode::X64Minpd, false);
    }

    pub unsafe fn visit_f64x2_relaxed_max(&self, node: OpIndex) {
        visit_min_or_max::<{ VectorLength::V128 as u8 }>(self.p(), node, ArchOpcode::X64Maxpd, false);
    }

    pub unsafe fn visit_i32x4_ext_add_pairwise_i16x8_s(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = (*self).cast::<Simd128UnaryOp>(V::from_op_index(node));
        rt::dcheck!(INPUT_COUNT_1 == 1);
        self.emit_u32_instruction_operand(
            ArchOpcode::X64I32x4ExtAddPairwiseI16x8S as u32,
            g.define_as_register(node),
            g.use_register(op.input().base),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_i32x8_ext_add_pairwise_i16x16_s(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = (*self).cast::<Simd256UnaryOp>(V::from_op_index(node));
        rt::dcheck!(INPUT_COUNT_1 == 1);
        self.emit_u32_instruction_operand(
            ArchOpcode::X64I32x8ExtAddPairwiseI16x16S as u32,
            g.define_as_register(node),
            g.use_register(op.input()),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_i32x4_ext_add_pairwise_i16x8_u(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = (*self).cast::<Simd128UnaryOp>(V::from_op_index(node));
        rt::dcheck!(INPUT_COUNT_1 == 1);
        self.emit_u32_instruction_operand(
            ArchOpcode::X64I32x4ExtAddPairwiseI16x8U as u32,
            g.define_as_register(node),
            g.use_register(op.input().base),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_i32x8_ext_add_pairwise_i16x16_u(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = (*self).cast::<Simd256UnaryOp>(V::from_op_index(node));
        rt::dcheck!(INPUT_COUNT_1 == 1);
        self.emit_u32_instruction_operand(
            ArchOpcode::X64I32x8ExtAddPairwiseI16x16U as u32,
            g.define_as_register(node),
            g.use_register(op.input()),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_i16x8_ext_add_pairwise_i8x16_s(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = (*self).cast::<Simd128UnaryOp>(V::from_op_index(node));
        rt::dcheck!(INPUT_COUNT_1 == 1);
        // Codegen depends on dst != src.
        self.emit_u32_instruction_operand(
            ArchOpcode::X64I16x8ExtAddPairwiseI8x16S as u32,
            g.define_as_register(node),
            g.use_unique_register(op.input().base),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_i16x16_ext_add_pairwise_i8x32_s(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = (*self).cast::<Simd256UnaryOp>(V::from_op_index(node));
        rt::dcheck!(INPUT_COUNT_1 == 1);
        self.emit_u32_instruction_operand(
            ArchOpcode::X64I16x16ExtAddPairwiseI8x32S as u32,
            g.define_as_register(node),
            g.use_unique_register(op.input()),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_i16x8_ext_add_pairwise_i8x16_u(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = (*self).cast::<Simd128UnaryOp>(V::from_op_index(node));
        rt::dcheck!(INPUT_COUNT_1 == 1);
        self.emit_u32_instruction_operand(
            ArchOpcode::X64I16x8ExtAddPairwiseI8x16U as u32,
            g.define_as_register(node),
            g.use_register(op.input().base),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_i16x16_ext_add_pairwise_i8x32_u(&self, node: OpIndex) {
        let op = (*self).cast::<Simd256UnaryOp>(V::from_op_index(node));
        rt::dcheck!(INPUT_COUNT_1 == 1);
        let g = X64OperandGenerator::new(self.p());
        self.emit_u32_instruction_operand(
            ArchOpcode::X64I16x16ExtAddPairwiseI8x32U as u32,
            g.define_as_register(node),
            g.use_unique_register(op.input()),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_i8x16_popcnt(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = (*self).cast::<Simd128UnaryOp>(V::from_op_index(node));
        rt::dcheck!(INPUT_COUNT_1 == 1);
        if use_avx10_1() {
            self.emit_u32_instruction_operand(
                ArchOpcode::X64I8x16Popcnt as u32,
                g.define_as_register(node),
                g.use_register(op.input().base),
                0,
                Ptr::null(),
            );
            return;
        }
        let mut temps: [InstructionOperand; 1] = [g.temp_simd128_register()];
        self.emit_u32_instruction_operand(
            ArchOpcode::X64I8x16Popcnt as u32,
            g.define_as_register(node),
            g.use_unique_register(op.input().base),
            arraysize!(temps),
            temps.p().cast(),
        );
    }

    pub unsafe fn visit_f64x2_convert_low_i32x4_u(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = (*self).cast::<Simd128UnaryOp>(V::from_op_index(node));
        rt::dcheck!(INPUT_COUNT_1 == 1);
        let dst: InstructionOperand =
            if self.is_supported(CpuFeature::AVX) { g.define_as_register(node) } else { g.define_same_as_first(node) };
        self.emit_u32_instruction_operand(
            ArchOpcode::X64F64x2ConvertLowI32x4U as u32,
            dst,
            g.use_register(op.input().base),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_i32x4_trunc_sat_f64x2_s_zero(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = (*self).cast::<Simd128UnaryOp>(V::from_op_index(node));
        rt::dcheck!(INPUT_COUNT_1 == 1);
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            // Requires dst != src.
            self.emit_u32_instruction_operand(
                ArchOpcode::X64I32x4TruncSatF64x2SZero as u32,
                g.define_as_register(node),
                g.use_unique_register(op.input().base),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_instruction_operand(
                ArchOpcode::X64I32x4TruncSatF64x2SZero as u32,
                g.define_same_as_first(node),
                g.use_register(op.input().base),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_i32x4_trunc_sat_f64x2_u_zero(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = (*self).cast::<Simd128UnaryOp>(V::from_op_index(node));
        rt::dcheck!(INPUT_COUNT_1 == 1);
        let dst: InstructionOperand = if CpuFeatures::is_supported(CpuFeature::AVX) {
            g.define_as_register(node)
        } else {
            g.define_same_as_first(node)
        };
        self.emit_u32_instruction_operand(
            ArchOpcode::X64I32x4TruncSatF64x2UZero as u32,
            dst,
            g.use_register(op.input().base),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_i32x4_relaxed_trunc_f64x2_s_zero(&self, node: OpIndex) {
        let op = (*self).cast::<Simd128UnaryOp>(V::from_op_index(node));
        rt::dcheck!(INPUT_COUNT_1 == 1);
        visit_float_unop(self.p(), node, op.input().base, ArchOpcode::X64Cvttpd2dq as u32);
    }

    pub unsafe fn visit_i32x4_relaxed_trunc_f64x2_u_zero(&self, node: OpIndex) {
        let op = (*self).cast::<Simd128UnaryOp>(V::from_op_index(node));
        rt::dcheck!(INPUT_COUNT_1 == 1);
        visit_float_unop(self.p(), node, op.input().base, ArchOpcode::X64I32x4TruncF64x2UZero as u32);
    }

    pub unsafe fn visit_i32x4_relaxed_trunc_f32x4_s(&self, node: OpIndex) {
        let op = (*self).cast::<Simd128UnaryOp>(V::from_op_index(node));
        rt::dcheck!(INPUT_COUNT_1 == 1);
        visit_float_unop(
            self.p(),
            node,
            op.input().base,
            ArchOpcode::X64Cvttps2dq as u32 | VectorLengthField::encode(VectorLength::V128),
        );
    }

    pub unsafe fn visit_i32x4_relaxed_trunc_f32x4_u(&self, node: OpIndex) {
        let op = (*self).cast::<Simd128UnaryOp>(V::from_op_index(node));
        rt::dcheck!(INPUT_COUNT_1 == 1);
        let g = X64OperandGenerator::new(self.p());
        let mut temps: [InstructionOperand; 1] = [g.temp_simd128_register()];
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_instruction_operand(
                ArchOpcode::X64I32x4TruncF32x4U as u32,
                g.define_as_register(node),
                g.use_register(op.input().base),
                arraysize!(temps),
                temps.p().cast(),
            );
        } else {
            self.emit_u32_instruction_operand(
                ArchOpcode::X64I32x4TruncF32x4U as u32,
                g.define_same_as_first(node),
                g.use_register(op.input().base),
                arraysize!(temps),
                temps.p().cast(),
            );
        }
    }

    pub unsafe fn visit_i32x8_relaxed_trunc_f32x8_s(&self, node: OpIndex) {
        let op = (*self).cast::<Simd256UnaryOp>(V::from_op_index(node));
        rt::dcheck!(INPUT_COUNT_1 == 1);
        visit_float_unop(
            self.p(),
            node,
            op.input(),
            ArchOpcode::X64Cvttps2dq as u32 | VectorLengthField::encode(VectorLength::V256),
        );
    }

    pub unsafe fn visit_i32x8_relaxed_trunc_f32x8_u(&self, node: OpIndex) {
        let op = (*self).cast::<Simd256UnaryOp>(V::from_op_index(node));
        rt::dcheck!(INPUT_COUNT_1 == 1);
        rt::dcheck!(CpuFeatures::is_supported(CpuFeature::AVX) && CpuFeatures::is_supported(CpuFeature::AVX2));
        let g = X64OperandGenerator::new(self.p());
        let mut temps: [InstructionOperand; 1] = [g.temp_simd256_register()];
        self.emit_u32_instruction_operand(
            ArchOpcode::X64I32x8TruncF32x8U as u32,
            g.define_as_register(node),
            g.use_register(op.input()),
            arraysize!(temps),
            temps.p().cast(),
        );
    }

    pub unsafe fn visit_i64x2_gt_s(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = (*self).cast::<Simd128BinopOp>(V::from_op_index(node));
        rt::dcheck!(INPUT_COUNT_2 == 2);
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IGtS as u32
                    | LaneSizeField::encode(LaneSize::L64)
                    | VectorLengthField::encode(VectorLength::V128),
                g.define_as_register(node),
                g.use_register(op.left().base),
                g.use_register(op.right().base),
                0,
                Ptr::null(),
            );
        } else if CpuFeatures::is_supported(CpuFeature::SSE4_2) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IGtS as u32
                    | LaneSizeField::encode(LaneSize::L64)
                    | VectorLengthField::encode(VectorLength::V128),
                g.define_same_as_first(node),
                g.use_register(op.left().base),
                g.use_register(op.right().base),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IGtS as u32
                    | LaneSizeField::encode(LaneSize::L64)
                    | VectorLengthField::encode(VectorLength::V128),
                g.define_as_register(node),
                g.use_unique_register(op.left().base),
                g.use_unique_register(op.right().base),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_i64x2_ge_s(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = (*self).cast::<Simd128BinopOp>(V::from_op_index(node));
        rt::dcheck!(INPUT_COUNT_2 == 2);
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IGeS as u32
                    | LaneSizeField::encode(LaneSize::L64)
                    | VectorLengthField::encode(VectorLength::V128),
                g.define_as_register(node),
                g.use_register(op.left().base),
                g.use_register(op.right().base),
                0,
                Ptr::null(),
            );
        } else if CpuFeatures::is_supported(CpuFeature::SSE4_2) {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IGeS as u32
                    | LaneSizeField::encode(LaneSize::L64)
                    | VectorLengthField::encode(VectorLength::V128),
                g.define_as_register(node),
                g.use_unique_register(op.left().base),
                g.use_register(op.right().base),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_2_instruction_operands(
                ArchOpcode::X64IGeS as u32
                    | LaneSizeField::encode(LaneSize::L64)
                    | VectorLengthField::encode(VectorLength::V128),
                g.define_as_register(node),
                g.use_unique_register(op.left().base),
                g.use_unique_register(op.right().base),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn visit_i64x4_ge_s(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = (*self).cast::<Simd256BinopOp>(V::from_op_index(node));
        rt::dcheck!(INPUT_COUNT_2 == 2);
        rt::dcheck!(CpuFeatures::is_supported(CpuFeature::AVX2));
        self.emit_u32_2_instruction_operands(
            ArchOpcode::X64IGeS as u32
                | LaneSizeField::encode(LaneSize::L64)
                | VectorLengthField::encode(VectorLength::V256),
            g.define_as_register(node),
            g.use_register(op.left()),
            g.use_register(op.right()),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_i64x2_abs(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = (*self).cast::<Simd128UnaryOp>(V::from_op_index(node));
        rt::dcheck!(INPUT_COUNT_1 == 1);
        let opcode = ArchOpcode::X64IAbs as u32
            | LaneSizeField::encode(LaneSize::L64)
            | VectorLengthField::encode(VectorLength::V128);
        if use_avx10_1() {
            self.emit_u32_instruction_operand(
                opcode,
                g.define_as_register(node),
                g.use_register(op.input().base),
                0,
                Ptr::null(),
            );
            return;
        }
        if self.is_supported(CpuFeature::AVX) {
            self.emit_u32_instruction_operand(
                opcode,
                g.define_as_register(node),
                g.use_unique_register(op.input().base),
                0,
                Ptr::null(),
            );
        } else {
            self.emit_u32_instruction_operand(
                opcode,
                g.define_same_as_first(node),
                g.use_register(op.input().base),
                0,
                Ptr::null(),
            );
        }
    }

    pub unsafe fn can_optimize_f64x2_promote_low_f32x4(&self, node: OpIndex) -> bool {
        let op = (*self).cast::<Simd128UnaryOp>(V::from_op_index(node));
        let input = op.input();
        self.is_op_mask_t::<{ OpMaskT::<Simd128LoadTransformOp, 0xff00000000ff, 12094627905585>::MASK }, { OpMaskT::<Simd128LoadTransformOp, 0xff00000000ff, 12094627905585>::VALUE }>(V::from_v_simd128(input)) && self.can_cover(node, input.base)
    }

    pub unsafe fn visit_f64x2_promote_low_f32x4(&self, node: OpIndex) {
        let op = (*self).cast::<Simd128UnaryOp>(V::from_op_index(node));
        rt::dcheck!(INPUT_COUNT_1 == 1);
        let mut code = ArchOpcode::X64F64x2PromoteLowF32x4 as u32;
        if self.can_optimize_f64x2_promote_low_f32x4(node) {
            let input = op.input();
            let load_transform = (*self).cast::<Simd128LoadTransformOp>(V::from_v_simd128(input));
            if load_transform.load_kind.with_trap_handler() {
                code |= AccessModeField::encode(MemoryAccessMode::MemoryAccessTrapping);
            }
            // LoadTransforms cannot be eliminated, so they are visited even if
            // unused. Mark it as defined so that we don't visit it.
            self.mark_as_defined(input.base);
            self.visit_load_with_value(node, input.base, code);
            return;
        }
        visit_rr(self.p(), node, code);
    }

    pub unsafe fn visit_i16x8_dot_i8x16_i7x16_s(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = (*self).cast::<Simd128BinopOp>(V::from_op_index(node));
        rt::dcheck!(INPUT_COUNT_2 == 2);
        let dst: InstructionOperand = if self.is_supported(CpuFeature::AVX) {
            g.define_as_register(node)
        } else {
            g.define_same_as_input(node, 1)
        };
        self.emit_u32_2_instruction_operands(
            ArchOpcode::X64I16x8DotI8x16I7x16S as u32,
            dst,
            g.use_register(op.left().base),
            g.use_register(op.right().base),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_i32x4_dot_i8x16_i7x16_add_s(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = (*self).cast::<Simd128TernaryOp>(V::from_op_index(node));
        rt::dcheck!(INPUT_COUNT_3 == 3);
        if CpuFeatures::is_supported(CpuFeature::AVX_VNNI) {
            self.emit_u32_3_instruction_operands(
                ArchOpcode::X64I32x4DotI8x16I7x16AddS as u32,
                g.define_same_as_input(node, 2),
                g.use_register(op.input(0).base),
                g.use_register(op.input(1).base),
                g.use_register(op.input(2).base),
                0,
                Ptr::null(),
            );
        } else {
            let mut temps: [InstructionOperand; 1] = [g.temp_simd128_register()];
            self.emit_u32_3_instruction_operands(
                ArchOpcode::X64I32x4DotI8x16I7x16AddS as u32,
                g.define_same_as_input(node, 2),
                g.use_unique_register(op.input(0).base),
                g.use_unique_register(op.input(1).base),
                g.use_unique_register(op.input(2).base),
                arraysize!(temps),
                temps.p().cast(),
            );
        }
    }

    pub unsafe fn visit_i16x16_dot_i8x32_i7x32_s(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = (*self).cast::<Simd256BinopOp>(V::from_op_index(node));
        rt::dcheck!(INPUT_COUNT_2 == 2);
        self.emit_u32_2_instruction_operands(
            ArchOpcode::X64I16x16DotI8x32I7x32S as u32,
            g.define_as_register(node),
            g.use_unique_register(op.left()),
            g.use_register(op.right()),
            0,
            Ptr::null(),
        );
    }

    pub unsafe fn visit_i32x8_dot_i8x32_i7x32_add_s(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = (*self).cast::<Simd256TernaryOp>(V::from_op_index(node));
        rt::dcheck!(INPUT_COUNT_3 == 3);
        if CpuFeatures::is_supported(CpuFeature::AVX_VNNI) {
            self.emit_u32_3_instruction_operands(
                ArchOpcode::X64I32x8DotI8x32I7x32AddS as u32,
                g.define_same_as_input(node, 2),
                g.use_register(op.input(0).base),
                g.use_register(op.input(1).base),
                g.use_register(op.input(2).base),
                0,
                Ptr::null(),
            );
        } else {
            let mut temps: [InstructionOperand; 1] = [g.temp_simd256_register()];
            self.emit_u32_3_instruction_operands(
                ArchOpcode::X64I32x8DotI8x32I7x32AddS as u32,
                g.define_same_as_input(node, 2),
                g.use_unique_register(op.input(0).base),
                g.use_unique_register(op.input(1).base),
                g.use_unique_register(op.input(2).base),
                arraysize!(temps),
                temps.p().cast(),
            );
        }
    }

    pub unsafe fn visit_set_stack_pointer(&self, node: OpIndex) {
        let g = X64OperandGenerator::new(self.p());
        let op = (*self).cast::<SetStackPointerOp>(V::from_op_index(node));
        rt::dcheck!(INPUT_COUNT_1 == 1);
        let mut input = g.use_any(op.value());
        self.emit_u32_usize(ArchOpcode::ArchSetStackPointer as u32, 0, Ptr::null(), 1, input.p(), 0, Ptr::null());
    }

    pub unsafe fn add_output_to_select_continuation(
        &self,
        g: Ptr<OperandGenerator>,
        first_input_index: i32,
        node: OpIndex,
    ) {
        self.continuation_outputs.push_back(Ptr::to(&mut if use_apx_cmovcc() {
            g.define_as_register(node)
        } else {
            g.define_same_as_input(node, first_input_index)
        }));
    }

    pub unsafe fn supported_machine_operator_flags() -> EnumSet<MachineOperatorBuilderFlag, usize> {
        let flags = bitor(MachineOperatorBuilderFlag::Word32ShiftIsSafe, MachineOperatorBuilderFlag::Word32Ctz)
            .bitor_2(MachineOperatorBuilderFlag::Word64Ctz)
            .bitor_2(MachineOperatorBuilderFlag::Word32Rol)
            .bitor_2(MachineOperatorBuilderFlag::Word64Rol)
            .bitor_2(MachineOperatorBuilderFlag::Word32Select)
            .bitor_2(MachineOperatorBuilderFlag::Word64Select);
        if CpuFeatures::is_supported(CpuFeature::POPCNT) {
            flags.bitor_assign(bitor(
                MachineOperatorBuilderFlag::Word32Popcnt,
                MachineOperatorBuilderFlag::Word64Popcnt,
            ));
        }
        if CpuFeatures::is_supported(CpuFeature::SSE4_1) {
            flags.bitor_assign(
                bitor(MachineOperatorBuilderFlag::Float32RoundDown, MachineOperatorBuilderFlag::Float64RoundDown)
                    .bitor_2(MachineOperatorBuilderFlag::Float32RoundUp)
                    .bitor_2(MachineOperatorBuilderFlag::Float64RoundUp)
                    .bitor_2(MachineOperatorBuilderFlag::Float32RoundTruncate)
                    .bitor_2(MachineOperatorBuilderFlag::Float64RoundTruncate)
                    .bitor_2(MachineOperatorBuilderFlag::Float32RoundTiesEven)
                    .bitor_2(MachineOperatorBuilderFlag::Float64RoundTiesEven),
            );
        }
        if CpuFeatures::is_supported(CpuFeature::F16C) {
            // TODO(wasm): Use native AVX10.1 instructions for the remaining vector f16
            // operations. F16C is still needed for their conversion-based lowering.
            flags.bitor_assign(bitor(
                MachineOperatorBuilderFlag::Float16Arithmetic,
                MachineOperatorBuilderFlag::Float16MemAccess,
            ));
            if CpuFeatures::is_supported(CpuFeature::AVX) {
                flags.bitor_assign_machine_operator_builder_flag(MachineOperatorBuilderFlag::Float16RawBitsConversion);
            }
        }
        flags
    }

    pub unsafe fn alignment_requirements() -> AlignmentRequirements {
        AlignmentRequirements::full_unaligned_access_support()
    }
}
