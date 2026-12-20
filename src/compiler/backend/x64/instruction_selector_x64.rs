// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/backend/x64/instruction-selector-x64.cc

use crate::copies::src::base::overflowing_math::negate_with_wraparound;
use crate::experimental::redline::commands::minimize_command::Call;
use crate::include::v8_internal::{HEAP_OBJECT_TAG, is64};
use crate::lib::algorithm::all_of_u32;
use crate::lib::array::array;
use crate::lib::iterator::{begin, end, ne_ptr, reverse_iterator};
use crate::lib::optional::{NULLOPT, OptionalStorageBaseBaseWithScaledIndexAndDisplacementMatch, optional};
use crate::lib::utility::swap_ref;
use crate::opaque::SharedFlagTag;
use crate::src::base::bit_field::{
    BIT_FIELD_SHIFT_23, BIT_FIELD_SHIFT_29, BitFieldAddressingMode, BitFieldAtomicMemoryOrder, BitFieldAtomicWidth,
    BitFieldBool29, BitFieldI32_23_9, BitFieldLaneSize, BitFieldMemoryAccessMode, BitFieldRecordWriteMode,
    BitFieldSharedFlag29, BitFieldStackCheckKind, BitFieldVectorLength,
};
use crate::src::base::bits::signed_add_overflow32;
use crate::src::base::bounds::is_in_range;
use crate::src::base::enum_set::EnumSet;
use crate::src::base::iterator::reversed;
use crate::src::base::logging::{check, unimplemented, unreachable, v8_fatal};
use crate::src::base::macros::arraysize;
use crate::src::base::small_vector::SmallVector;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::codegen::atomic_memory_order::atomic_memory_order;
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
use crate::src::common::globals::{SIMD128_SIZE, SIMD256_SIZE, SYSTEM_POINTER_SIZE, SYSTEM_POINTER_SIZE_LOG2};
use crate::src::compiler::backend::instruction::{
    Constant, ImmediateOperand, ImmediateType, Instruction, InstructionOperand, InstructionSequence,
};
use crate::src::compiler::backend::instruction_codes::{
    AddressingMode, ArchOpcode, AtomicWidth, FlagsCondition, LaneSize, MemoryAccessMode, RecordWriteMode,
    STACK_POINTER_GREATER_THAN_CONDITION, VectorLength, write_barrier_kind_to_record_write_mode,
};
use crate::src::compiler::backend::instruction_selector::{
    EnableSwitchJumpTable, FlagsContinuation, InstructionSelector, LoadView, PushParameter, SimdShuffleView, StoreView,
};
use crate::src::compiler::backend::instruction_selector_impl::{OperandGenerator, RegisterUseKind, SwitchInfo};
use crate::src::compiler::backend::simd_shuffle::{ShuffleEntry16, SimdShuffle, SimdSwizzle};
use crate::src::compiler::frame::Frame;
use crate::src::compiler::globals::MemoryAccessKind;
use crate::src::compiler::linkage::CallDescriptor;
use crate::src::compiler::machine_operator::{
    AlignmentRequirements, MachineOperatorBuilderFlag, StoreRepresentation, bitor,
};
use crate::src::compiler::node_matchers::DisplacementMode;
use crate::src::compiler::turboshaft::graph::Graph;
use crate::src::compiler::turboshaft::index::{
    Any, OpIndex, OptionalOpIndex, OptionalV, UntaggedUnion, UntaggedUnionFloat32, UntaggedUnionWord32, V, VAnyOrNone,
    WordWithBits,
};
use crate::src::compiler::turboshaft::load_store_simplification_reducer::LoadStoreSimplificationConfiguration;
use crate::src::compiler::turboshaft::operation_matcher::{
    OperationMatcher, OptionMatch, ValueMatchWord32, ValueMatchWord64,
};
use crate::src::compiler::turboshaft::operations::{
    AbortCSADcheckOp, AtomicRMWOp, BitcastWord32PairToFloat64Op, ChangeOp, ComparisonOp, ComparisonOpKind, ConstantOp,
    ConstantOpKind, FloatBinopOp, FloatUnaryOp, LaneKind, LoadOp, LoadRootRegisterOp, MemoryBarrierOp,
    OPERATION_T_OPCODE, OP_MASK_T_MASK_1095216660735, OP_MASK_T_MASK_18446744069414584575,
    OP_MASK_T_MASK_281470681743615, OP_MASK_T_MASK_72057589742960895, OpMaskT1103806595146, OpMaskT1108101562442,
    OpMaskT1116691497024, OpMaskT1129576398912, OpMaskT12094627905585, OpMaskT128849018934, OpMaskT17179869248,
    OpMaskT281526516318284, OpMaskT285881613156431, OpMaskT30064771136, OpMaskT3298534883401, OpMaskT72057636987600972,
    OpMaskT72057641282568268, Opcode, Operation, OperationT, OverflowCheckedBinopOp, OverflowCheckedBinopOpKind,
    ParameterOp, PhiOp, ProjectionOp, SetStackPointerOp, ShiftOp, ShiftOpKind, Simd128BinopOp, Simd128BinopOpKind,
    Simd128ConstantOp, Simd128ExtractLaneOp, Simd128LaneMemoryOp, Simd128LoadTransformOp,
    Simd128LoadTransformOpTransformKind, Simd128ReplaceLaneOp, Simd128ShiftOp, Simd128SplatOp, Simd128TernaryOp,
    Simd128TestOp, Simd128UnaryOp, Simd128UnaryOpKind, Simd256BinopOp, Simd256ConstantOp, Simd256Extract128LaneOp,
    Simd256LoadTransformOp, Simd256LoadTransformOpTransformKind, Simd256ShufdOp, Simd256ShufpsOp, Simd256SplatOp,
    Simd256TernaryOp, Simd256UnaryOp, Simd256UnpackOp, Simd256UnpackOpKind, SimdPack128To256Op,
    StackPointerGreaterThanOp, StackSlotOp, StoreOp, SwitchOp, TaggedBitcastOp, TryChangeOp, Word64Add3Op,
    Word64AddSub128BinopOp, Word64MulWideOp, WordBinopOp, WordBinopOpKind, WordUnaryOp,
};
use crate::src::compiler::turboshaft::representations::{
    MemoryRepresentation, RegisterRepresentation, RegisterRepresentationEnum, WordRepresentation, eq,
    eq_memory_representation, ne, ne_memory_representation,
};
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::copies::base::logging::{cmp_eq_impl_i32, cmp_eq_impl_machine_semantic};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::FlagValues;
use crate::src::handles::handles::Handle;
use crate::src::objects::heap_object::HeapObject;
use crate::src::roots::roots::{RootIndex, RootsTable};
use crate::src::utils::utils::is_int32;
use crate::src::zone::zone_containers::ZoneVector;

// using OpIndex;
// using OptionalOpIndex;

pub unsafe fn is_compressed(selector: *mut InstructionSelector, node: OpIndex) -> bool {
    if !node.valid() {
        return false;
    }
    if InstructionSelector::is_load(selector, node) {
        let load = InstructionSelector::load_view(selector, node);
        return LoadView::loaded_rep(&raw const load).IsCompressed();
    } else {
        let phi =
            (*selector).base.try_cast::<PhiOp, { OperationT::<PhiOp>::OPCODE as u8 }>(VAnyOrNone::from_op_index(node));
        if !phi.is_null() {
            let phi_rep = (*phi).rep.base.machine_representation();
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

pub unsafe fn can_be_immediate(selector: *mut InstructionSelector, node: OpIndex) -> bool {
    // TODO(dmercadier): this is not in sync with get_immediate_integer_value, which
    // is surprising because we often use the pattern
    // `if (can_be_immediate()) { get_immediate_integer_value }`. We should make sure
    // that both functions are in sync.
    let op = (*selector).base.get(VAnyOrNone::from_op_index(node));
    if !Operation::is::<{ OPERATION_T_OPCODE as u8 }>(op) {
        return false;
    }
    let constant = Operation::cast_const::<ConstantOp>(op);
    match (*constant).kind {
        ConstantOpKind::CompressedHeapObject => {
            if !true {
                return false;
            }
            // For builtin code we need static roots
            if !Isolate::bootstrapper(InstructionSelector::isolate(selector)).is_null() && !true {
                return false;
            }
            let roots_table = Isolate::roots_table(InstructionSelector::isolate(selector)) as *const RootsTable;
            let mut root_index = RootIndex::UndefinedValue;
            let value = ConstantOp::handle(constant);
            if RootsTable::is_root_handle(roots_table, value, &raw mut root_index) {
                return RootsTable::is_read_only(root_index);
            }
            false
        }
        ConstantOpKind::Word32 => {
            let value = ConstantOp::word32(constant) as i32;
            // int32_t min will overflow if displacement mode is
            // NegativeDisplacement.
            value != i32::MIN
        }
        ConstantOpKind::Word64 => {
            let value = ConstantOp::word64(constant) as isize;
            value_fits_into_immediate(value)
        }
        ConstantOpKind::Smi => {
            if is64() {
                let value = ConstantOp::smi(constant).base.ptr() as isize;
                value_fits_into_immediate(value)
            } else {
                let value = ConstantOp::smi(constant).base.ptr() as i32;
                // int32_t min will overflow if displacement mode is
                // NegativeDisplacement.
                value != i32::MIN
            }
        }
        ConstantOpKind::Number => ConstantOp::number(constant).get_bits() == 0,
        _ => false,
    }
}

pub unsafe fn get_immediate_integer_value(selector: *mut InstructionSelector, node: OpIndex) -> i32 {
    let constant = Operation::cast_const::<ConstantOp>((*selector).base.get(VAnyOrNone::from_op_index(node)));
    match (*constant).kind {
        ConstantOpKind::Word32 => ConstantOp::word32(constant) as i32,
        ConstantOpKind::Word64 => ConstantOp::word64(constant) as i32,
        ConstantOpKind::Smi => ConstantOp::smi(constant).base.ptr() as i32,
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
    selector: *mut InstructionSelector,
    node: OpIndex,
    index: *mut OpIndex,
    scale: *mut i32,
    power_of_two_plus_one: *mut bool,
) -> bool {
    let match_scale_constant = MatchScaledIndexClosure { _empty: 0 };
    let op = (*selector).base.get(VAnyOrNone::from_op_index(node));
    let binop = Operation::try_cast::<WordBinopOp, { OperationT::<WordBinopOp>::OPCODE as u8 }>(op);
    if !binop.is_null() {
        if !matches!((*binop).kind, WordBinopOpKind::Mul) {
            return false;
        }
        if MatchScaledIndexClosure::call(
            &raw const match_scale_constant,
            (*selector).base.get(VAnyOrNone::from_v(WordBinopOp::right(binop))),
            scale,
            power_of_two_plus_one,
        ) {
            *index = WordBinopOp::left(binop).base;
            return true;
        }
        if MatchScaledIndexClosure::call(
            &raw const match_scale_constant,
            (*selector).base.get(VAnyOrNone::from_v(WordBinopOp::left(binop))),
            scale,
            power_of_two_plus_one,
        ) {
            *index = WordBinopOp::right(binop).base;
            return true;
        }
        return false;
    } else {
        let shift = Operation::try_cast::<ShiftOp, { OperationT::<ShiftOp>::OPCODE as u8 }>(op);
        if !shift.is_null() {
            if !matches!((*shift).kind, ShiftOpKind::ShiftLeft) {
                return false;
            }
            let mut scale_value: isize = 0;
            if (*selector).base.match_signed_integral_constant(
                V::<Any>::from_v_word32_word_with_bits(ShiftOp::right(shift)),
                &raw mut scale_value,
            ) {
                if scale_value < 0 || scale_value > 3 {
                    return false;
                }
                *index = ShiftOp::left::<UntaggedUnionWord32>(shift).base;
                *scale = scale_value as i32;
                if !power_of_two_plus_one.is_null() {
                    *power_of_two_plus_one = false;
                }
                return true;
            }
        }
    }
    false
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatchScaledIndexClosure {
    pub _empty: u8,
}

impl MatchScaledIndexClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, op: *const Operation, scale: *mut i32, plus_one: *mut bool) -> bool {
        let constant = Operation::try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(op);
        if constant.is_null() {
            return false;
        }
        if !matches!((*constant).kind, ConstantOpKind::Word32 | ConstantOpKind::Word64) {
            return false;
        }
        let value = ConstantOp::integral(constant);
        if !plus_one.is_null() {
            *plus_one = false;
        }
        if value == 1 {
            *scale = 0;
            return true;
        }
        if value == 2 {
            *scale = 1;
            return true;
        }
        if value == 4 {
            *scale = 2;
            return true;
        }
        if value == 8 {
            *scale = 3;
            return true;
        }
        if plus_one.is_null() {
            return false;
        }
        *plus_one = true;
        if value == 3 {
            *scale = 1;
            return true;
        }
        if value == 5 {
            *scale = 2;
            return true;
        }
        if value == 9 {
            *scale = 3;
            return true;
        }
        false
    }
}

pub unsafe fn try_match_scaled_index(
    selector: *mut InstructionSelector,
    node: OpIndex,
    allow_power_of_two_plus_one: bool,
) -> optional<ScaledIndexMatch> {
    let mut match_ = ScaledIndexMatch::new();
    let mut plus_one = false;
    if match_scaled_index(
        selector,
        node,
        &raw mut match_.index,
        &raw mut match_.scale,
        if allow_power_of_two_plus_one { &raw mut plus_one } else { std::ptr::null_mut::<bool>() },
    ) {
        match_.base = if plus_one { match_.index } else { OpIndex::new() };
        return optional::from_v(match_);
    }
    optional::from_nullopt_t(NULLOPT)
}

pub unsafe fn try_match_scaled_index32(
    selector: *mut InstructionSelector,
    node: OpIndex,
    allow_power_of_two_plus_one: bool,
) -> optional<ScaledIndexMatch> {
    try_match_scaled_index(selector, node, allow_power_of_two_plus_one)
}

pub unsafe fn try_match_scaled_index64(
    selector: *mut InstructionSelector,
    node: OpIndex,
    allow_power_of_two_plus_one: bool,
) -> optional<ScaledIndexMatch> {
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
    selector: *mut InstructionSelector,
    node: OpIndex,
) -> optional<BaseWithScaledIndexAndDisplacementMatch> {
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
    let op = (*selector).base.get(VAnyOrNone::from_op_index(node));
    let load = Operation::try_cast::<LoadOp, { OperationT::<LoadOp>::OPCODE as u8 }>(op);
    if !load.is_null() {
        result.base = LoadOp::base(load);
        result.index = LoadOp::index(load).value_or_invalid();
        result.scale = (*load).element_size_log2 as i32;
        result.displacement = (*load).offset as isize;
        if (*load).kind.tagged_base_bit() {
            result.displacement = result.displacement.wrapping_sub(HEAP_OBJECT_TAG as isize);
        }
        return optional::from_v_5(&raw mut result);
    } else {
        let store = Operation::try_cast::<StoreOp, { OperationT::<StoreOp>::OPCODE as u8 }>(op);
        if !store.is_null() {
            result.base = StoreOp::base(store);
            result.index = StoreOp::index(store).value_or_invalid();
            result.scale = (*store).element_size_log2 as i32;
            result.displacement = (*store).offset as isize;
            if (*store).kind.tagged_base_bit() {
                result.displacement = result.displacement.wrapping_sub(HEAP_OBJECT_TAG as isize);
            }
            return optional::from_v_5(&raw mut result);
        } else if Operation::is::<{ OperationT::<WordBinopOp>::OPCODE as u8 }>(op) {
            // Nothing to do here, fall into the case below.
        } else {
            let lane_op =
                Operation::try_cast::<Simd128LaneMemoryOp, { OperationT::<Simd128LaneMemoryOp>::OPCODE as u8 }>(op);
            if !lane_op.is_null() {
                result.base = Simd128LaneMemoryOp::base(lane_op);
                result.index = Simd128LaneMemoryOp::index(lane_op);
                result.scale = 0;
                result.displacement = 0;
                if (*lane_op).kind.tagged_base_bit() {
                    result.displacement = result.displacement.wrapping_sub(HEAP_OBJECT_TAG as isize);
                }
                return optional::from_v_5(&raw mut result);
            } else {
                let load_transform_128 = Operation::try_cast::<
                    Simd128LoadTransformOp,
                    { OperationT::<Simd128LoadTransformOp>::OPCODE as u8 },
                >(op);
                if !load_transform_128.is_null() {
                    result.base = Simd128LoadTransformOp::base(load_transform_128).base;
                    if can_be_immediate(selector, Simd128LoadTransformOp::index(load_transform_128).base) {
                        result.index = OpIndex::new();
                        result.displacement = get_immediate_integer_value(
                            selector,
                            Simd128LoadTransformOp::index(load_transform_128).base,
                        ) as isize;
                    } else {
                        result.index = Simd128LoadTransformOp::index(load_transform_128).base;
                        result.displacement = 0;
                    }
                    result.scale = 0;
                    return optional::from_v_5(&raw mut result);
                } else {
                    let load_transform_256 = Operation::try_cast::<
                        Simd256LoadTransformOp,
                        { OperationT::<Simd256LoadTransformOp>::OPCODE as u8 },
                    >(op);
                    if !load_transform_256.is_null() {
                        result.base = Simd256LoadTransformOp::base(load_transform_256).base;
                        result.index = Simd256LoadTransformOp::index(load_transform_256).base;
                        result.scale = 0;
                        result.displacement = 0;
                        return optional::from_v_5(&raw mut result);
                    } else {
                        return optional::from_nullopt_t(NULLOPT);
                    }
                }
            }
        }
    }
    let binop = Operation::cast_const::<WordBinopOp>(op);
    let left = WordBinopOp::left(binop).base;
    let right = WordBinopOp::right(binop).base;
    try_match_base_with_scaled_index_and_displacement64_for_word_binop(
        selector,
        left,
        right,
        WordBinopOp::is_commutative(binop),
    )
}

pub unsafe fn try_match_base_with_scaled_index_and_displacement64_for_word_binop(
    mut selector: *mut InstructionSelector,
    left: OpIndex,
    right: OpIndex,
    is_commutative: bool,
) -> optional<BaseWithScaledIndexAndDisplacementMatch> {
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
    let match_s_plus =
        TryMatchBaseWithScaledIndexAndDisplacement64ForWordBinopClosure_2 { selector: &raw mut selector };
    // Helper to check ((S + ...) + ...)
    let mut match_s_plus_plus =
        TryMatchBaseWithScaledIndexAndDisplacement64ForWordBinopClosure { selector: &raw mut selector };
    // Helper to check ((... + ...) + ...)
    let match_plus_plus = TryMatchBaseWithScaledIndexAndDisplacement64ForWordBinopClosure_3 {
        selector: &raw mut selector,
        match_s_plus_plus: &raw mut match_s_plus_plus,
    };
    // Check (S + ...)
    let mut maybe_res =
        TryMatchBaseWithScaledIndexAndDisplacement64ForWordBinopClosure_2::call(&raw const match_s_plus, left, right);
    if optional::<BaseWithScaledIndexAndDisplacementMatch>::to_bool_2(&raw const maybe_res) {
        return maybe_res;
    }
    if is_commutative {
        // Check (... + S)
        maybe_res = TryMatchBaseWithScaledIndexAndDisplacement64ForWordBinopClosure_2::call(
            &raw const match_s_plus,
            right,
            left,
        );
        if optional::<BaseWithScaledIndexAndDisplacementMatch>::to_bool_2(&raw const maybe_res) {
            return maybe_res;
        }
    }
    // Check ((... + ...) + ...)
    maybe_res = TryMatchBaseWithScaledIndexAndDisplacement64ForWordBinopClosure_3::call(
        &raw const match_plus_plus,
        left,
        right,
    );
    if optional::<BaseWithScaledIndexAndDisplacementMatch>::to_bool_2(&raw const maybe_res) {
        return maybe_res;
    }
    if is_commutative {
        // Check (... + (... + ...))
        maybe_res = TryMatchBaseWithScaledIndexAndDisplacement64ForWordBinopClosure_3::call(
            &raw const match_plus_plus,
            right,
            left,
        );
        if optional::<BaseWithScaledIndexAndDisplacementMatch>::to_bool_2(&raw const maybe_res) {
            return maybe_res;
        }
    }
    let mut result = BaseWithScaledIndexAndDisplacementMatch::new();
    result.displacement_mode = DisplacementMode::PositiveDisplacement;
    // Check (B + D)
    if (*selector).base.match_signed_integral_constant(V::<Any>::from_op_index(right), &raw mut result.displacement) {
        result.base = left;
        return optional::from_v_5(&raw mut result);
    }
    // Treat as (B + B) and use index as left B.
    result.index = left;
    result.base = right;
    optional::from_v_5(&raw mut result)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryMatchBaseWithScaledIndexAndDisplacement64ForWordBinopClosure_2 {
    pub selector: *mut *mut InstructionSelector,
}

impl TryMatchBaseWithScaledIndexAndDisplacement64ForWordBinopClosure_2 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        left: OpIndex,
        right: OpIndex,
    ) -> optional<BaseWithScaledIndexAndDisplacementMatch> {
        let mut result = BaseWithScaledIndexAndDisplacementMatch::new();
        result.displacement_mode = DisplacementMode::PositiveDisplacement;
        // Check (S + ...)
        if match_scaled_index(
            *(*this).selector,
            left,
            &raw mut result.index,
            &raw mut result.scale,
            std::ptr::null_mut::<bool>(),
        ) {
            result.displacement_mode = DisplacementMode::PositiveDisplacement;
            // Check (S + (... binop ...))
            let right_binop = Operation::try_cast::<WordBinopOp, { OperationT::<WordBinopOp>::OPCODE as u8 }>(
                (**(*this).selector).base.get(VAnyOrNone::from_op_index(right)),
            );
            if !right_binop.is_null() {
                // Check (S + (B - D))
                if matches!((*right_binop).kind, WordBinopOpKind::Sub) {
                    if !(**(*this).selector).base.match_signed_integral_constant(
                        V::<Any>::from_v(WordBinopOp::right(right_binop)),
                        &raw mut result.displacement,
                    ) {
                        return optional::from_nullopt_t(NULLOPT);
                    }
                    result.base = WordBinopOp::left(right_binop).base;
                    result.displacement_mode = DisplacementMode::NegativeDisplacement;
                    return optional::from_v_5(&raw mut result);
                }
                // Check (S + (... + ...))
                if matches!((*right_binop).kind, WordBinopOpKind::Add) {
                    if (**(*this).selector).base.match_signed_integral_constant(
                        V::<Any>::from_v(WordBinopOp::right(right_binop)),
                        &raw mut result.displacement,
                    ) {
                        // (S + (B + D))
                        result.base = WordBinopOp::left(right_binop).base;
                    } else if (**(*this).selector).base.match_signed_integral_constant(
                        V::<Any>::from_v(WordBinopOp::left(right_binop)),
                        &raw mut result.displacement,
                    ) {
                        // (S + (D + B))
                        result.base = WordBinopOp::right(right_binop).base;
                    } else {
                        // Treat it as (S + B)
                        result.base = right;
                        result.displacement = 0;
                    }
                    return optional::from_v_5(&raw mut result);
                }
            }
            // Check (S + D)
            if (**(*this).selector)
                .base
                .match_signed_integral_constant(V::<Any>::from_op_index(right), &raw mut result.displacement)
            {
                result.base = OpIndex::new();
                return optional::from_v_5(&raw mut result);
            }
            // Treat it as (S + B)
            result.base = right;
            result.displacement = 0;
            return optional::from_v_5(&raw mut result);
        }
        optional::from_nullopt_t(NULLOPT)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryMatchBaseWithScaledIndexAndDisplacement64ForWordBinopClosure {
    pub selector: *mut *mut InstructionSelector,
}

impl TryMatchBaseWithScaledIndexAndDisplacement64ForWordBinopClosure {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        left: OpIndex,
        right: OpIndex,
        left_add_left: OpIndex,
        left_add_right: OpIndex,
    ) -> optional<BaseWithScaledIndexAndDisplacementMatch> {
        let mut result = BaseWithScaledIndexAndDisplacementMatch::new();
        result.displacement_mode = DisplacementMode::PositiveDisplacement;
        if match_scaled_index(
            *(*this).selector,
            left_add_left,
            &raw mut result.index,
            &raw mut result.scale,
            std::ptr::null_mut::<bool>(),
        ) {
            result.displacement_mode = DisplacementMode::PositiveDisplacement;
            // Check ((S + D) + B)
            if (**(*this).selector)
                .base
                .match_signed_integral_constant(V::<Any>::from_op_index(left_add_right), &raw mut result.displacement)
            {
                result.base = right;
                return optional::from_v_5(&raw mut result);
            }
            // Check ((S + B) + D)
            if (**(*this).selector)
                .base
                .match_signed_integral_constant(V::<Any>::from_op_index(right), &raw mut result.displacement)
            {
                result.base = left_add_right;
                return optional::from_v_5(&raw mut result);
            }
            // Treat it as (B + B) and use index as right B.
            result.base = left;
            result.index = right;
            result.scale = 0;
            return optional::from_v_5(&raw mut result);
        }
        optional::from_nullopt_t(NULLOPT)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryMatchBaseWithScaledIndexAndDisplacement64ForWordBinopClosure_3 {
    pub selector: *mut *mut InstructionSelector,
    pub match_s_plus_plus: *mut TryMatchBaseWithScaledIndexAndDisplacement64ForWordBinopClosure,
}

impl TryMatchBaseWithScaledIndexAndDisplacement64ForWordBinopClosure_3 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        left: OpIndex,
        right: OpIndex,
    ) -> optional<BaseWithScaledIndexAndDisplacementMatch> {
        let mut result = BaseWithScaledIndexAndDisplacementMatch::new();
        result.displacement_mode = DisplacementMode::PositiveDisplacement;
        // Check ((... + ...) + ...)
        let left_add = Operation::try_cast::<WordBinopOp, { OperationT::<WordBinopOp>::OPCODE as u8 }>(
            (**(*this).selector).base.get(VAnyOrNone::from_op_index(left)),
        );
        if !left_add.is_null() && matches!((*left_add).kind, WordBinopOpKind::Add) {
            // Check ((S + ...) + ...)
            let mut maybe_res = TryMatchBaseWithScaledIndexAndDisplacement64ForWordBinopClosure::call(
                (*this).match_s_plus_plus,
                left,
                right,
                WordBinopOp::left(left_add).base,
                WordBinopOp::right(left_add).base,
            );
            if optional::<BaseWithScaledIndexAndDisplacementMatch>::to_bool_2(&raw const maybe_res) {
                return maybe_res;
            }
            // Check ((... + S) + ...)
            maybe_res = TryMatchBaseWithScaledIndexAndDisplacement64ForWordBinopClosure::call(
                (*this).match_s_plus_plus,
                left,
                right,
                WordBinopOp::right(left_add).base,
                WordBinopOp::left(left_add).base,
            );
            if optional::<BaseWithScaledIndexAndDisplacementMatch>::to_bool_2(&raw const maybe_res) {
                return maybe_res;
            }
        }
        optional::from_nullopt_t(NULLOPT)
    }
}

pub unsafe fn try_match_base_with_scaled_index_and_displacement32(
    selector: *mut InstructionSelector,
    node: OpIndex,
) -> optional<BaseWithScaledIndexAndDisplacementMatch> {
    try_match_base_with_scaled_index_and_displacement64(selector, node)
}

/// Adds X64-specific methods for generating operands.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct X64OperandGenerator {
    pub base: OperandGenerator,
}

impl X64OperandGenerator {
    #[inline]
    pub unsafe fn new(selector: *mut InstructionSelector) -> Self { Self { base: OperandGenerator::new(selector) } }

    #[inline]
    pub unsafe fn can_be_immediate(this: *mut Self, node: OpIndex) -> bool {
        can_be_immediate((*this).base.selector(), node)
    }

    #[inline]
    pub unsafe fn get_immediate_integer_value(this: *mut Self, node: OpIndex) -> i32 {
        get_immediate_integer_value((*this).base.selector(), node)
    }

    #[inline]
    pub unsafe fn can_be_memory_operand(
        this: *mut Self,
        opcode: u32,
        node: OpIndex,
        input: OpIndex,
        effect_level: i32,
    ) -> bool {
        if !InstructionSelector::is_load_or_load_immutable((*this).base.selector(), input) {
            return false;
        }
        if !InstructionSelector::can_cover((*this).base.selector(), node, input) {
            return false;
        }
        if effect_level != InstructionSelector::get_effect_level((*this).base.selector(), input) {
            return false;
        }
        let rep =
            LoadView::loaded_rep(&InstructionSelector::load_view((*this).base.selector(), input)).representation();
        match opcode {
            188 /* kX64And */ | 198 /* kX64Or */ | 200 /* kX64Xor */ | 183 /* kX64Add */ | 184 /* kX64Add64_3 */ | 185 /* kX64Add128 */ | 187 /* kX64Sub128 */ | 202 /* kX64Sub */ | 292 /* kX64Push */ | 190 /* kX64Cmp */ | 194 /* kX64Test */ | 205 /* kX64ImulWide */ | 206 /* kX64UmulWide */ => {
                // When pointer compression is enabled 64-bit memory operands can't be
                // used for tagged values.
                return matches!(rep, MachineRepresentation::Word64) || (!true && is_any_tagged(rep));
            }
            189 /* kX64And32 */ | 199 /* kX64Or32 */ | 201 /* kX64Xor32 */ | 186 /* kX64Add32 */ | 203 /* kX64Sub32 */ | 191 /* kX64Cmp32 */ | 195 /* kX64Test32 */ => {
                // When pointer compression is enabled 32-bit memory operands can be
                // used for tagged values.
                return matches!(rep, MachineRepresentation::Word32) || (is_any_tagged(rep) || is_any_compressed(rep));
            }
            179 /* kAVXFloat64Add */ | 180 /* kAVXFloat64Sub */ | 181 /* kAVXFloat64Mul */ => {
                // This is currently always true; it's a condition for symmetry with
                // the Float32 case.
                return matches!(rep, MachineRepresentation::Float64);
            }
            175 /* kAVXFloat32Add */ | 176 /* kAVXFloat32Sub */ | 177 /* kAVXFloat32Mul */ => {
                // Representation can be different for f16-to-f32 promoting loads.
                return matches!(rep, MachineRepresentation::Float32);
            }
            192 /* kX64Cmp16 */ | 196 /* kX64Test16 */ => return matches!(rep, MachineRepresentation::Word16),
            193 /* kX64Cmp8 */ | 197 /* kX64Test8 */ => return matches!(rep, MachineRepresentation::Word8),
            _ => {}
        }
        false
    }

    #[inline]
    pub unsafe fn is_zero_int_constant(self, node: OpIndex) -> bool {
        let op = (*self.base.selector())
            .base
            .try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(VAnyOrNone::from_op_index(node));
        if !op.is_null() {
            match (*op).kind {
                ConstantOpKind::Word32 => return ConstantOp::word32(op) == 0,
                ConstantOpKind::Word64 => return ConstantOp::word64(op) == 0,
                _ => {}
            }
        }
        false
    }

    #[inline]
    pub unsafe fn generate_memory_operand_inputs(
        this: *mut Self,
        index: OptionalOpIndex,
        scale_exponent: i32,
        mut base: OpIndex,
        mut displacement: isize,
        displacement_mode: DisplacementMode,
        inputs: *mut InstructionOperand,
        input_count: *mut usize,
        reg_kind: RegisterUseKind,
    ) -> AddressingMode {
        let base_before_folding = base;
        let mut fold_base_into_displacement = false;
        let mut fold_value: isize = 0;
        if base.valid() && (index.base.valid() || displacement != 0) {
            if Self::can_be_immediate(this, base) && index.base.valid() && value_fits_into_immediate(displacement) {
                fold_value = Self::get_immediate_integer_value(this, base) as isize;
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
            } else if (*this).is_zero_int_constant(base) {
                base = OpIndex::new();
            }
        }
        let mode: AddressingMode;
        if base.valid() {
            *inputs.add({
                let v = *input_count;
                *input_count = v.wrapping_add(1);
                v
            }) = OperandGenerator::use_register_with_unique_reg(this as *mut OperandGenerator, base, reg_kind);
            if index.base.valid() {
                *inputs.add({
                    let v = *input_count;
                    *input_count = v.wrapping_add(1);
                    v
                }) = OperandGenerator::use_register_with_unique_reg(
                    this as *mut OperandGenerator,
                    index.value(),
                    reg_kind,
                );
                if displacement != 0 {
                    *inputs.add({
                        let v = *input_count;
                        *input_count = v.wrapping_add(1);
                        v
                    }) = OperandGenerator::use_immediate64(
                        this as *mut OperandGenerator,
                        if matches!(displacement_mode, DisplacementMode::NegativeDisplacement) {
                            displacement.wrapping_neg()
                        } else {
                            displacement
                        },
                    );
                    mode = *(M_RN_I_MODES.p() as *const AddressingMode).offset(scale_exponent as isize);
                } else {
                    mode = *(M_RN_MODES.p() as *const AddressingMode).offset(scale_exponent as isize);
                }
            } else if displacement == 0 {
                mode = AddressingMode::Mode_MR;
            } else {
                *inputs.add({
                    let v = *input_count;
                    *input_count = v.wrapping_add(1);
                    v
                }) = OperandGenerator::use_immediate64(
                    this as *mut OperandGenerator,
                    if matches!(displacement_mode, DisplacementMode::NegativeDisplacement) {
                        displacement.wrapping_neg()
                    } else {
                        displacement
                    },
                );
                mode = AddressingMode::Mode_MRI;
            }
        } else if fold_base_into_displacement {
            *inputs.add({
                let v = *input_count;
                *input_count = v.wrapping_add(1);
                v
            }) = OperandGenerator::use_register_with_unique_reg(this as *mut OperandGenerator, index.value(), reg_kind);
            *inputs.add({
                let v = *input_count;
                *input_count = v.wrapping_add(1);
                v
            }) = OperandGenerator::use_immediate(this as *mut OperandGenerator, fold_value as i32);
            mode = *(MN_I_MODES.p() as *const AddressingMode).offset(scale_exponent as isize);
        } else if displacement != 0 {
            if !index.base.valid() {
                // This seems to only occur in (0 + k) cases, but we don't have an
                // addressing mode for a simple constant, so we use the base in a
                // register for Mode_MRI.
                check!((*this).is_zero_int_constant(base_before_folding), c"IsZeroIntConstant(base_before_folding)");
                *inputs.add({
                    let v = *input_count;
                    *input_count = v.wrapping_add(1);
                    v
                }) = OperandGenerator::use_register_with_unique_reg(
                    this as *mut OperandGenerator,
                    base_before_folding,
                    reg_kind,
                );
                *inputs.add({
                    let v = *input_count;
                    *input_count = v.wrapping_add(1);
                    v
                }) = OperandGenerator::use_immediate64(
                    this as *mut OperandGenerator,
                    if matches!(displacement_mode, DisplacementMode::NegativeDisplacement) {
                        displacement.wrapping_neg()
                    } else {
                        displacement
                    },
                );
                mode = AddressingMode::Mode_MRI;
            } else {
                *inputs.add({
                    let v = *input_count;
                    *input_count = v.wrapping_add(1);
                    v
                }) = OperandGenerator::use_register_with_unique_reg(
                    this as *mut OperandGenerator,
                    index.value(),
                    reg_kind,
                );
                *inputs.add({
                    let v = *input_count;
                    *input_count = v.wrapping_add(1);
                    v
                }) = OperandGenerator::use_immediate64(
                    this as *mut OperandGenerator,
                    if matches!(displacement_mode, DisplacementMode::NegativeDisplacement) {
                        displacement.wrapping_neg()
                    } else {
                        displacement
                    },
                );
                mode = *(GENERATE_MEMORY_OPERAND_INPUTS_MN_I_MODES.p() as *const AddressingMode)
                    .offset(scale_exponent as isize);
            }
        } else {
            *inputs.add({
                let v = *input_count;
                *input_count = v.wrapping_add(1);
                v
            }) = OperandGenerator::use_register_with_unique_reg(this as *mut OperandGenerator, index.value(), reg_kind);
            mode = *(MN_MODES.p() as *const AddressingMode).offset(scale_exponent as isize);
            if matches!(mode, AddressingMode::Mode_MR1) {
                // [%r1 + %r1*1] has a smaller encoding than [%r1*2+0]
                *inputs.add({
                    let v = *input_count;
                    *input_count = v.wrapping_add(1);
                    v
                }) = OperandGenerator::use_register_with_unique_reg(
                    this as *mut OperandGenerator,
                    index.value(),
                    reg_kind,
                );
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
    pub unsafe fn get_effective_index_operand(
        this: *mut Self,
        index: OpIndex,
        mode: *mut AddressingMode,
    ) -> InstructionOperand {
        if Self::can_be_immediate(this, index) {
            *mode = AddressingMode::Mode_MRI;
            OperandGenerator::use_immediate_op_index(this as *mut OperandGenerator, index)
        } else {
            *mode = AddressingMode::Mode_MR1;
            OperandGenerator::use_unique_register(this as *mut OperandGenerator, index)
        }
    }

    #[inline]
    pub unsafe fn can_be_better_left_operand(self, node: OpIndex) -> bool {
        !InstructionSelector::is_really_live(self.base.selector(), node)
    }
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
    pub unsafe fn new(op: *const Operation) -> Self {
        let mut this = Self { base: OpIndex::new(), index: OptionalOpIndex::new(), offset: 0 };
        let load = Operation::try_cast::<LoadOp, { OperationT::<LoadOp>::OPCODE as u8 }>(op);
        if !load.is_null() {
            this.base = LoadOp::base(load);
            this.index = LoadOp::index(load);
            this.offset = (*load).offset;
        } else {
            let store = Operation::cast_const::<StoreOp>(op);
            this.base = StoreOp::base(store);
            this.index = StoreOp::index(store);
            this.offset = (*store).offset;
        }
        this
    }
}

impl X64OperandGenerator {
    pub unsafe fn get_effective_address_memory_operand(
        this: *mut Self,
        operand: OpIndex,
        inputs: *mut InstructionOperand,
        input_count: *mut usize,
        reg_kind: RegisterUseKind,
    ) -> AddressingMode {
        let op = (*this).base.base.get(VAnyOrNone::from_op_index(operand));
        if Operation::is::<{ OperationT::<LoadOp>::OPCODE as u8 }>(op)
            || Operation::is::<{ OperationT::<StoreOp>::OPCODE as u8 }>(op)
        {
            let load_or_store = LoadStoreView::new(op);
            let mut reference = ExternalReference::new();
            if (*this)
                .base
                .base
                .match_external_constant(V::<Any>::from_op_index(load_or_store.base), &raw mut reference)
                && !load_or_store.index.base.valid()
            {
                if InstructionSelector::can_address_relative_to_roots_register(
                    (*this).base.selector(),
                    &raw const reference,
                ) {
                    let delta = (load_or_store.offset as isize).wrapping_add(
                        MacroAssemblerBase::root_register_offset_for_external_reference(
                            InstructionSelector::isolate((*this).base.selector()),
                            &raw const reference,
                        ),
                    );
                    if is_int32(delta) {
                        *inputs.add({
                            let v = *input_count;
                            *input_count = v.wrapping_add(1);
                            v
                        }) = OperandGenerator::temp_immediate(this as *mut OperandGenerator, delta as i32);
                        return AddressingMode::Mode_Root;
                    }
                }
            }
        }
        let mut m = try_match_base_with_scaled_index_and_displacement64((*this).base.selector(), operand);
        if is_compressed(
            (*this).base.selector(),
            (*optional::<BaseWithScaledIndexAndDisplacementMatch>::arrow_mut(&raw mut m)).base,
        ) {
            let mut mode = AddressingMode::Mode_MCR;
            *inputs.add({
                let v = *input_count;
                *input_count = v.wrapping_add(1);
                v
            }) = OperandGenerator::use_register_with_unique_reg(
                this as *mut OperandGenerator,
                (*optional::<BaseWithScaledIndexAndDisplacementMatch>::arrow_mut(&raw mut m)).base,
                reg_kind,
            );
            if (*optional::<BaseWithScaledIndexAndDisplacementMatch>::arrow_mut(&raw mut m)).displacement != 0 {
                *inputs.add({
                    let v = *input_count;
                    *input_count = v.wrapping_add(1);
                    v
                }) = if matches!(
                    (*optional::<BaseWithScaledIndexAndDisplacementMatch>::arrow_mut(&raw mut m)).displacement_mode,
                    DisplacementMode::NegativeDisplacement
                ) {
                    OperandGenerator::use_immediate(
                        this as *mut OperandGenerator,
                        (*optional::<BaseWithScaledIndexAndDisplacementMatch>::arrow_mut(&raw mut m))
                            .displacement
                            .wrapping_neg() as i32,
                    )
                } else {
                    OperandGenerator::use_immediate(
                        this as *mut OperandGenerator,
                        (*optional::<BaseWithScaledIndexAndDisplacementMatch>::arrow_mut(&raw mut m)).displacement
                            as i32,
                    )
                };
                mode = AddressingMode::Mode_MCRI;
            }
            return mode;
        }
        if (*optional::<BaseWithScaledIndexAndDisplacementMatch>::arrow_mut(&raw mut m)).base.valid()
            && Operation::is::<{ OperationT::<LoadRootRegisterOp>::OPCODE as u8 }>((*(*this).base.selector()).base.get(
                VAnyOrNone::from_op_index(
                    (*optional::<BaseWithScaledIndexAndDisplacementMatch>::arrow_mut(&raw mut m)).base,
                ),
            ))
            && !(*optional::<BaseWithScaledIndexAndDisplacementMatch>::arrow_mut(&raw mut m)).index.valid()
        {
            *inputs.add({
                let v = *input_count;
                *input_count = v.wrapping_add(1);
                v
            }) = OperandGenerator::use_immediate(
                this as *mut OperandGenerator,
                (*optional::<BaseWithScaledIndexAndDisplacementMatch>::arrow_mut(&raw mut m)).displacement as i32,
            );
            AddressingMode::Mode_Root
        } else if value_fits_into_immediate(
            (*optional::<BaseWithScaledIndexAndDisplacementMatch>::arrow_mut(&raw mut m)).displacement,
        ) {
            Self::generate_memory_operand_inputs(
                this,
                OptionalOpIndex::from_op_index(
                    (*optional::<BaseWithScaledIndexAndDisplacementMatch>::arrow_mut(&raw mut m)).index,
                ),
                (*optional::<BaseWithScaledIndexAndDisplacementMatch>::arrow_mut(&raw mut m)).scale,
                (*optional::<BaseWithScaledIndexAndDisplacementMatch>::arrow_mut(&raw mut m)).base,
                (*optional::<BaseWithScaledIndexAndDisplacementMatch>::arrow_mut(&raw mut m)).displacement,
                (*optional::<BaseWithScaledIndexAndDisplacementMatch>::arrow_mut(&raw mut m)).displacement_mode,
                inputs,
                input_count,
                reg_kind,
            )
        } else if !(*optional::<BaseWithScaledIndexAndDisplacementMatch>::arrow_mut(&raw mut m)).base.valid()
            && matches!(
                (*optional::<BaseWithScaledIndexAndDisplacementMatch>::arrow_mut(&raw mut m)).displacement_mode,
                DisplacementMode::PositiveDisplacement
            )
        {
            // The displacement cannot be an immediate, but we can use the
            // displacement as base instead and still benefit from addressing
            // modes for the scale.
            unimplemented!()
        } else {
            // TODO(nicohartmann@): Turn this into a `DCHECK` once we have some
            // coverage.
            let _cmp = cmp_eq_impl_i32(
                (*optional::<BaseWithScaledIndexAndDisplacementMatch>::arrow_mut(&raw mut m)).displacement,
                0,
            );
            rt::check!(_cmp, v8_fatal, c"m->displacement == 0");
            *inputs.add({
                let v = *input_count;
                *input_count = v.wrapping_add(1);
                v
            }) = OperandGenerator::use_register_with_unique_reg(
                this as *mut OperandGenerator,
                (*optional::<BaseWithScaledIndexAndDisplacementMatch>::arrow_mut(&raw mut m)).base,
                reg_kind,
            );
            *inputs.add({
                let v = *input_count;
                *input_count = v.wrapping_add(1);
                v
            }) = OperandGenerator::use_register_with_unique_reg(
                this as *mut OperandGenerator,
                (*optional::<BaseWithScaledIndexAndDisplacementMatch>::arrow_mut(&raw mut m)).index,
                reg_kind,
            );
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
            return ArchOpcode::X64MovqDecompressTagged;
        }
        13 => {
            if eq(result_rep.base, RegisterRepresentation::compressed().base) {
                return ArchOpcode::X64Movl;
            }
            return ArchOpcode::X64MovqDecompressTaggedSigned;
        }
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
    selector: *mut InstructionSelector,
    node: OpIndex,
    opcode: ArchOpcode,
    flip_inputs: bool,
) {
    let mut g = X64OperandGenerator::new(selector);
    let op = (*selector).base.get(VAnyOrNone::from_op_index(node));
    let dst: InstructionOperand = if InstructionSelector::is_supported(selector, CpuFeature::AVX) {
        OperandGenerator::define_as_register(&raw mut g.base, node)
    } else {
        OperandGenerator::define_same_as_first(&raw mut g.base, node)
    };
    let instr_code = opcode as u32 | BitFieldVectorLength::encode_vector_length(VectorLength::vector_length(VEC_LEN));
    if flip_inputs {
        // Due to the way minps/minpd work, we want the dst to be same as the second
        // input: b = pmin(a, b) directly maps to minps b a.
        InstructionSelector::emit_u32_instruction_operand_instruction_operand(
            selector,
            instr_code,
            dst,
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    } else {
        InstructionSelector::emit_u32_instruction_operand_instruction_operand(
            selector,
            instr_code,
            dst,
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }
}

impl InstructionSelector {
    pub unsafe fn visit_trace_instruction(this: *mut Self, node: OpIndex) {
        // Currently not used by Turboshaft.
        unimplemented!()
    }

    pub unsafe fn visit_stack_slot(this: *mut Self, node: OpIndex) {
        let stack_slot = (*this).base.cast::<StackSlotOp>(VAnyOrNone::from_op_index(node));
        let slot = Frame::allocate_spill_slot(
            (*this).frame,
            (*stack_slot).size,
            (*stack_slot).alignment,
            (*stack_slot).is_tagged,
        );
        let mut g = OperandGenerator::new(this);
        {
            let mut t = rt::room!(Constant);
            Self::emit_u32_instruction_operand(
                this,
                ArchOpcode::ArchStackSlot as u32,
                OperandGenerator::define_as_register(&raw mut g, node),
                InstructionSequence::add_immediate(Self::sequence(this), {
                    Constant::construct(&raw mut t, slot);
                    &raw mut t
                })
                .base,
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_abort_csa_dcheck(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let check = (*this).base.cast::<AbortCSADcheckOp>(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand(
            this,
            ArchOpcode::ArchAbortCSADcheck as u32,
            OperandGenerator::no_output(&raw mut g.base),
            OperandGenerator::use_fixed(&raw mut g.base, AbortCSADcheckOp::message(check).base, RDX),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_load_lane(this: *mut Self, node: OpIndex) {
        let load = Operation::cast_const::<Simd128LaneMemoryOp>((*this).base.get(VAnyOrNone::from_op_index(node)));
        let mut opcode: u32 = match (*load).lane_kind {
            LaneKind::_8 => ArchOpcode::X64Pinsrb as u32,
            LaneKind::_16 => ArchOpcode::X64Pinsrw as u32,
            LaneKind::_32 => ArchOpcode::X64Pinsrd as u32,
            LaneKind::_64 => ArchOpcode::X64Pinsrq as u32,
        };
        let mut g = X64OperandGenerator::new(this);
        let mut outputs: [InstructionOperand; 1] = [OperandGenerator::define_as_register(&raw mut g.base, node)];
        // Input 0 is value node, 1 is lane idx, and get_effective_address_memory_operand
        // uses up to 3 inputs. This ordering is consistent with other operations that
        // use the same opcode.
        rt::local!(inputs, [InstructionOperand; 5]);
        rt::construct_array(inputs as *mut InstructionOperand, rt::len(inputs), |e_1| *e_1 = InstructionOperand::new());
        let mut input_count: usize = 0;
        *(inputs as *mut InstructionOperand).add({
            let v = input_count;
            input_count = v.wrapping_add(1);
            v
        }) = OperandGenerator::use_register(&raw mut g.base, Simd128LaneMemoryOp::value(load));
        *(inputs as *mut InstructionOperand).add({
            let v = input_count;
            input_count = v.wrapping_add(1);
            v
        }) = OperandGenerator::use_immediate(&raw mut g.base, (*load).lane as i32);
        let mode = X64OperandGenerator::get_effective_address_memory_operand(
            &raw mut g,
            node,
            inputs as *mut InstructionOperand,
            &raw mut input_count,
            RegisterUseKind::UseRegister,
        );
        opcode |= BitFieldAddressingMode::encode_addressing_mode(mode);
        // x64 supports unaligned loads.
        if (*load).kind.with_trap_handler() {
            opcode |= BitFieldMemoryAccessMode::encode_memory_access_mode(MemoryAccessMode::MemoryAccessTrapping);
        }
        Self::emit_u32_usize(
            this,
            opcode,
            1,
            &raw mut outputs as *mut InstructionOperand,
            input_count,
            inputs as *mut InstructionOperand,
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_load_transform(this: *mut Self, node: OpIndex) {
        let op = Operation::cast_const::<Simd128LoadTransformOp>((*this).base.get(VAnyOrNone::from_op_index(node)));
        let mut opcode = ArchOpcode::ArchTailCallCodeObject;
        match (*op).transform_kind {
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
        let mut code = opcode as u32;
        if (*op).load_kind.with_trap_handler() {
            code |= BitFieldMemoryAccessMode::encode_memory_access_mode(MemoryAccessMode::MemoryAccessTrapping);
        }
        Self::visit_load_with_value(this, node, node, code);
    }

    pub unsafe fn visit_s256_const(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        rt::local!(val, [u32; UINT32_IMMEDIATES as usize]);
        let constant = (*this).base.cast::<Simd256ConstantOp>(VAnyOrNone::from_op_index(node));
        rt::memcpy_inline(
            val as *mut rt::c_void,
            array::<u8, 32>::data_const(&raw const (*constant).value) as *const rt::c_void,
            SIMD256_SIZE as usize,
        );
        // If all bytes are zeros or ones, avoid emitting code for generic constants
        let all_zeros = all_of_u32::<InstructionSelectorVisitS256ConstClosure>(
            begin::<u32, 8>(val),
            end::<u32, 8>(val),
            InstructionSelectorVisitS256ConstClosure { _empty: 0 },
        );
        // It's should not happen for Turboshaft, is_zero is checked earlier in
        // instruction selector
        let all_ones = all_of_u32::<InstructionSelectorVisitS256ConstClosure_2>(
            begin::<u32, 8>(val),
            end::<u32, 8>(val),
            InstructionSelectorVisitS256ConstClosure_2 { _empty: 0 },
        );
        let dst = OperandGenerator::define_as_register(&raw mut g.base, node);
        if all_zeros {
            Self::emit_u32(
                this,
                ArchOpcode::X64SZero as u32 | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                dst,
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else if all_ones {
            Self::emit_u32(
                this,
                ArchOpcode::X64SAllOnes as u32 | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                dst,
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand_instruction_operand_instruction_operand_instruction_operand_instruction_operand_instruction_operand(this, ArchOpcode::X64S256Const as u32, dst, OperandGenerator::use_immediate(&raw mut g.base, (*val)[0] as i32), OperandGenerator::use_immediate(&raw mut g.base, (*val)[1] as i32), OperandGenerator::use_immediate(&raw mut g.base, (*val)[2] as i32), OperandGenerator::use_immediate(&raw mut g.base, (*val)[3] as i32), OperandGenerator::use_immediate(&raw mut g.base, (*val)[4] as i32), OperandGenerator::use_immediate(&raw mut g.base, (*val)[5] as i32), OperandGenerator::use_immediate(&raw mut g.base, (*val)[6] as i32), OperandGenerator::use_immediate(&raw mut g.base, (*val)[7] as i32), 0, std::ptr::null_mut::<InstructionOperand>());
        }
    }
}

pub const UINT32_IMMEDIATES: i32 = (SIMD256_SIZE as usize / size_of::<u32>()) as i32;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionSelectorVisitS256ConstClosure {
    pub _empty: u8,
}

impl InstructionSelectorVisitS256ConstClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, v: u32) -> bool { v == 0 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionSelectorVisitS256ConstClosure_2 {
    pub _empty: u8,
}

impl InstructionSelectorVisitS256ConstClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, v: u32) -> bool { v == u32::MAX }
}

impl Call<u32, bool, 0, (), 0> for InstructionSelectorVisitS256ConstClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, v: u32) -> bool { InstructionSelectorVisitS256ConstClosure::call(this, v) }
}

impl Call<u32, bool, 0, (), 0> for InstructionSelectorVisitS256ConstClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self, v: u32) -> bool { InstructionSelectorVisitS256ConstClosure_2::call(this, v) }
}

impl InstructionSelector {
    pub unsafe fn visit_s256_zero(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        Self::emit_u32(
            this,
            ArchOpcode::X64SZero as u32 | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
            OperandGenerator::define_as_register(&raw mut g.base, node),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_simd256_load_transform(this: *mut Self, node: OpIndex) {
        let op = Operation::cast_const::<Simd256LoadTransformOp>((*this).base.get(VAnyOrNone::from_op_index(node)));
        let mut opcode = ArchOpcode::ArchTailCallCodeObject;
        match (*op).transform_kind {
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
        let mut code = opcode as u32;
        if (*op).load_kind.with_trap_handler() {
            code |= BitFieldMemoryAccessMode::encode_memory_access_mode(MemoryAccessMode::MemoryAccessTrapping);
        }
        Self::visit_load_with_value(this, node, node, code);
    }

    pub unsafe fn visit_f32x8_relaxed_min(this: *mut Self, node: OpIndex) {
        visit_min_or_max::<{ VectorLength::V256 as u8 }>(this, node, ArchOpcode::X64Minps, false);
    }

    pub unsafe fn visit_f32x8_relaxed_max(this: *mut Self, node: OpIndex) {
        visit_min_or_max::<{ VectorLength::V256 as u8 }>(this, node, ArchOpcode::X64Maxps, false);
    }

    pub unsafe fn visit_f64x4_relaxed_min(this: *mut Self, node: OpIndex) {
        visit_min_or_max::<{ VectorLength::V256 as u8 }>(this, node, ArchOpcode::X64Minpd, false);
    }

    pub unsafe fn visit_f64x4_relaxed_max(this: *mut Self, node: OpIndex) {
        visit_min_or_max::<{ VectorLength::V256 as u8 }>(this, node, ArchOpcode::X64Maxpd, false);
    }

    pub unsafe fn visit_simd256_shufd(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let shufd = Operation::cast_const::<Simd256ShufdOp>((*this).base.get(VAnyOrNone::from_op_index(node)));
        let mut dst = OperandGenerator::define_as_register(&raw mut g.base, node);
        let src = OperandGenerator::use_unique_register(&raw mut g.base, Simd256ShufdOp::input(shufd).base);
        let imm = OperandGenerator::use_immediate(&raw mut g.base, (*shufd).control as i32);
        let mut inputs: [InstructionOperand; 2] = [src, imm];
        Self::emit_u32_usize(
            this,
            ArchOpcode::X64Vpshufd as u32,
            1,
            &raw mut dst,
            2,
            &raw mut inputs as *mut InstructionOperand,
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_simd256_shufps(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let shufps = Operation::cast_const::<Simd256ShufpsOp>((*this).base.get(VAnyOrNone::from_op_index(node)));
        let mut dst = OperandGenerator::define_as_register(&raw mut g.base, node);
        let src1 = OperandGenerator::use_unique_register(&raw mut g.base, Simd256ShufpsOp::left(shufps).base);
        let src2 = OperandGenerator::use_unique_register(&raw mut g.base, Simd256ShufpsOp::right(shufps).base);
        let imm = OperandGenerator::use_immediate(&raw mut g.base, (*shufps).control as i32);
        let mut inputs: [InstructionOperand; 3] = [src1, src2, imm];
        Self::emit_u32_usize(
            this,
            ArchOpcode::X64Shufps as u32,
            1,
            &raw mut dst,
            3,
            &raw mut inputs as *mut InstructionOperand,
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_simd256_unpack(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let unpack = Operation::cast_const::<Simd256UnpackOp>((*this).base.get(VAnyOrNone::from_op_index(node)));
        let mut dst = OperandGenerator::define_as_register(&raw mut g.base, node);
        let src1 = OperandGenerator::use_unique_register(&raw mut g.base, Simd256UnpackOp::left(unpack).base);
        let src2 = OperandGenerator::use_unique_register(&raw mut g.base, Simd256UnpackOp::right(unpack).base);
        let mut inputs: [InstructionOperand; 2] = [src1, src2];
        let mut code = ArchOpcode::ArchTailCallCodeObject;
        match (*unpack).kind {
            Simd256UnpackOpKind::_32x8High => {
                code = ArchOpcode::X64S32x8UnpackHigh;
            }
            Simd256UnpackOpKind::_32x8Low => {
                code = ArchOpcode::X64S32x8UnpackLow;
            }
        }
        Self::emit_u32_usize(
            this,
            code as u32,
            1,
            &raw mut dst,
            2,
            &raw mut inputs as *mut InstructionOperand,
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_simd_pack128_to256(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = Operation::cast_const::<SimdPack128To256Op>((*this).base.get(VAnyOrNone::from_op_index(node)));
        let input0 = OperationT::<SimdPack128To256Op>::input_const_usize_3(&raw const (*op).base.base, 0).base;
        let input1 = OperationT::<SimdPack128To256Op>::input_const_usize_3(&raw const (*op).base.base, 1).base;
        let high_lane_index: i32 = 1;
        let mut dst = OperandGenerator::define_as_register(&raw mut g.base, node);
        let src0 = OperandGenerator::use_unique_register(&raw mut g.base, input0);
        let src1 = OperandGenerator::use_unique_register(&raw mut g.base, input1);
        let imm = OperandGenerator::use_immediate(&raw mut g.base, high_lane_index);
        let mut inputs: [InstructionOperand; 3] = [src0, src1, imm];
        Self::emit_u32_usize(
            this,
            ArchOpcode::X64InsertI128 as u32,
            1,
            &raw mut dst,
            3,
            &raw mut inputs as *mut InstructionOperand,
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    /// Visit the load node with a value and opcode to replace with.
    pub unsafe fn visit_load_with_value(this: *mut Self, node: OpIndex, value: OpIndex, opcode: u32) {
        let mut g = X64OperandGenerator::new(this);
        let temps: *mut InstructionOperand = std::ptr::null_mut::<InstructionOperand>();
        let temp_count: usize = 0;
        let reg_kind = RegisterUseKind::UseRegister;
        let mut outputs: [InstructionOperand; 1] = [OperandGenerator::define_as_register(&raw mut g.base, node)];
        let mut inputs = rt::room!([InstructionOperand; 3]);
        rt::construct_array(&raw mut inputs as *mut InstructionOperand, rt::len(&raw const inputs), |e_1| {
            *e_1 = InstructionOperand::new()
        });
        let mut input_count: usize = 0;
        let mode = X64OperandGenerator::get_effective_address_memory_operand(
            &raw mut g,
            value,
            &raw mut inputs as *mut InstructionOperand,
            &raw mut input_count,
            reg_kind,
        );
        let mut code = opcode | BitFieldAddressingMode::encode_addressing_mode(mode);
        if Self::is_load(this, node) {
            let load = Self::load_view(this, node);
            if LoadView::is_trapping(&raw const load) {
                code |= BitFieldMemoryAccessMode::encode_memory_access_mode(MemoryAccessMode::MemoryAccessTrapping);
            }
            if LoadView::has_shared_base(&raw const load) {
                code |= BitFieldSharedFlag29::encode_4::<{ BIT_FIELD_SHIFT_29 }>(
                    StrongAlias::<SharedFlagTag, bool>::from_move(true),
                );
            }
        }
        Self::emit_u32_usize(
            this,
            code,
            1,
            &raw mut outputs as *mut InstructionOperand,
            input_count,
            &raw mut inputs as *mut InstructionOperand,
            temp_count,
            temps,
        );
    }

    pub unsafe fn visit_load(this: *mut Self, node: OpIndex) {
        let view = Self::load_view(this, node);
        Self::visit_load_with_value(
            this,
            node,
            node,
            get_load_opcode_memory_representation(
                LoadView::ts_loaded_rep(&raw const view),
                LoadView::ts_result_rep(&raw const view),
            ) as u32,
        );
    }

    pub unsafe fn visit_trapping_load(this: *mut Self, node: OpIndex) { Self::visit_load(this, node); }
}

/// Shared routine for Word32/Word64 Atomic Exchange
pub unsafe fn visit_atomic_exchange(
    selector: *mut InstructionSelector,
    node: OpIndex,
    opcode: ArchOpcode,
    width: AtomicWidth,
    access_kind: MemoryAccessKind,
) {
    let atomic_op = (*selector).base.cast::<AtomicRMWOp>(VAnyOrNone::from_op_index(node));
    let mut g = X64OperandGenerator::new(selector);
    let mut addressing_mode = AddressingMode::Mode_None;
    let mut inputs: [InstructionOperand; 3] = [
        OperandGenerator::use_unique_register(&raw mut g.base, AtomicRMWOp::value(atomic_op)),
        OperandGenerator::use_unique_register(&raw mut g.base, AtomicRMWOp::base(atomic_op).base),
        X64OperandGenerator::get_effective_index_operand(
            &raw mut g,
            AtomicRMWOp::index(atomic_op).base,
            &raw mut addressing_mode,
        ),
    ];
    rt::object!(SmallVector<InstructionOperand, 3>, temps = <SmallVector<InstructionOperand, 3>>::construct_11());
    if matches!(opcode, ArchOpcode::AtomicExchangeWithWriteBarrier) {
        <SmallVector<InstructionOperand, 3>>::push_back(temps, OperandGenerator::temp_register(&raw mut g.base));
        <SmallVector<InstructionOperand, 3>>::push_back(temps, OperandGenerator::temp_register(&raw mut g.base));
        <SmallVector<InstructionOperand, 3>>::push_back(temps, OperandGenerator::temp_register(&raw mut g.base));
    }
    let mut outputs: [InstructionOperand; 1] = [OperandGenerator::define_same_as_first(&raw mut g.base, node)];
    let mut code = opcode as u32
        | BitFieldAddressingMode::encode_addressing_mode(addressing_mode)
        | BitFieldAtomicWidth::encode_atomic_width(width);
    if matches!(access_kind, MemoryAccessKind::Trapping) {
        code |= BitFieldMemoryAccessMode::encode_memory_access_mode(MemoryAccessMode::MemoryAccessTrapping);
    }
    InstructionSelector::emit_u32_usize(
        selector,
        code,
        arraysize!(outputs),
        &raw mut outputs as *mut InstructionOperand,
        arraysize!(inputs),
        &raw mut inputs as *mut InstructionOperand,
        <SmallVector<InstructionOperand, 3>>::size(temps),
        <SmallVector<InstructionOperand, 3>>::data(temps),
    );
}

pub unsafe fn visit_store_common(selector: *mut InstructionSelector, store: *const StoreView) {
    let mut g = X64OperandGenerator::new(selector);
    let base = (*store).base();
    let index = (*store).index();
    let mut value = (*store).value();
    let displacement = (*store).displacement();
    let element_size_log2 = (*store).element_size_log2();
    let mut atomic_order = (*store).memory_order();
    let acs_kind = (*store).access_kind();
    let store_rep = (*store).stored_rep();
    let mut write_barrier_kind = store_rep.write_barrier_kind();
    let is_atomic = (*store).is_atomic();
    let is_seqcst =
        atomic_order.to_bool() && *optional::<u8>::deref_mut(&raw mut atomic_order) == atomic_memory_order::SEQ_CST;
    if FlagValues::ENABLE_UNCONDITIONAL_WRITE_BARRIERS.to_bool()
        && can_be_tagged_or_compressed_pointer(store_rep.representation())
    {
        write_barrier_kind = WriteBarrierKind::FullWriteBarrier;
    }
    let access_mode: MemoryAccessMode = if matches!(acs_kind, MemoryAccessKind::Trapping) {
        MemoryAccessMode::MemoryAccessTrapping
    } else {
        MemoryAccessMode::MemoryAccessDirect
    };
    if !matches!(write_barrier_kind, WriteBarrierKind::NoWriteBarrier) && !FlagValues::DISABLE_WRITE_BARRIERS.to_bool()
    {
        // Uncompressed stores should not happen if we need a write barrier.
        check!(ne_memory_representation((*store).ts_stored_rep(), MemoryRepresentation::any_uncompressed_tagged()) && ne_memory_representation((*store).ts_stored_rep(), MemoryRepresentation::uncompressed_tagged_pointer()) && ne_memory_representation((*store).ts_stored_rep(), MemoryRepresentation::uncompressed_tagged_pointer()), c"(store.ts_stored_rep() != MemoryRepresentation::AnyUncompressedTagged()) && (store.ts_stored_rep() != MemoryRepresentation::UncompressedTaggedPointer()) && (store.ts_stored_rep() != MemoryRepresentation::UncompressedTaggedPointer())");
        let mut addressing_mode = AddressingMode::Mode_None;
        rt::local!(inputs, [InstructionOperand; 5]);
        rt::construct_array(inputs as *mut InstructionOperand, rt::len(inputs), |e_1| *e_1 = InstructionOperand::new());
        let mut input_count: usize = 0;
        addressing_mode = X64OperandGenerator::generate_memory_operand_inputs(
            &raw mut g,
            index,
            element_size_log2 as i32,
            base,
            displacement as isize,
            DisplacementMode::PositiveDisplacement,
            inputs as *mut InstructionOperand,
            &raw mut input_count,
            RegisterUseKind::UseUniqueRegister,
        );
        *(inputs as *mut InstructionOperand).add({
            let v = input_count;
            input_count = v.wrapping_add(1);
            v
        }) = OperandGenerator::use_unique_register(&raw mut g.base, value);
        let mut temps: [InstructionOperand; 2] =
            [OperandGenerator::temp_register(&raw mut g.base), OperandGenerator::temp_register(&raw mut g.base)];
        let mut code: u32;
        if matches!(store_rep.representation(), MachineRepresentation::TrustedPointer) {
            // In this case we need to add the TrustedPointerTag as additional input.
            code = if matches!(write_barrier_kind, WriteBarrierKind::SkippedWriteBarrier) {
                ArchOpcode::ArchStoreTrustedSkippedWriteBarrier
            } else {
                ArchOpcode::ArchStoreTrustedWithWriteBarrier
            } as u32;
            code |= BitFieldRecordWriteMode::encode_record_write_mode(RecordWriteMode::ValueIsTrustedPointer);
            let tag = (*store).trusted_pointer_tag();
            *(inputs as *mut InstructionOperand).add({
                let v = input_count;
                input_count = v.wrapping_add(1);
                v
            }) = OperandGenerator::use_immediate64(&raw mut g.base, tag as isize);
        } else if matches!(write_barrier_kind, WriteBarrierKind::SkippedWriteBarrier) {
            code = if is_atomic {
                ArchOpcode::ArchAtomicStoreSkippedWriteBarrier
            } else {
                ArchOpcode::ArchStoreSkippedWriteBarrier
            } as u32;
            code |= BitFieldBool29::encode_bool::<{ BIT_FIELD_SHIFT_29 }>(matches!(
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
            code |= BitFieldRecordWriteMode::encode_record_write_mode(record_write_mode);
        }
        code |= BitFieldAddressingMode::encode_addressing_mode(addressing_mode);
        code |= BitFieldMemoryAccessMode::encode_memory_access_mode(access_mode);
        if atomic_order.base.base.base.base.base.has_value() {
            code |= BitFieldAtomicMemoryOrder::encode_atomic_memory_order(*optional::<u8>::deref_mut(
                &raw mut atomic_order,
            ));
        }
        InstructionSelector::emit_u32_usize(
            selector,
            code,
            0,
            std::ptr::null_mut::<InstructionOperand>(),
            input_count,
            inputs as *mut InstructionOperand,
            arraysize!(temps),
            &raw mut temps as *mut InstructionOperand,
        );
    } else {
        let mut temps: *mut InstructionOperand = std::ptr::null_mut::<InstructionOperand>();
        let temp_count: usize = 0;
        let reg_kind = RegisterUseKind::UseRegister;
        // Release and non-atomic stores emit MOV and sequentially consistent stores
        // emit XCHG.
        // https://www.cl.cam.ac.uk/~pes20/cpp/cpp0xmappings.html

        let mut opcode = ArchOpcode::ArchTailCallCodeObject;
        let mut addressing_mode = AddressingMode::Mode_None;
        let mut inputs = rt::room!([InstructionOperand; 4]);
        rt::construct_array(&raw mut inputs as *mut InstructionOperand, rt::len(&raw const inputs), |e_4| {
            *e_4 = InstructionOperand::new()
        });
        let mut input_count: usize = 0;
        if is_seqcst {
            // SeqCst stores emit XCHG instead of MOV, so encode the inputs as we
            // would for XCHG. XCHG can't encode the value as an immediate.
            *(&raw mut inputs as *mut InstructionOperand).add({
                let v = input_count;
                input_count = v.wrapping_add(1);
                v
            }) = OperandGenerator::use_unique_register(&raw mut g.base, value);
            addressing_mode = X64OperandGenerator::get_effective_address_memory_operand(
                &raw mut g,
                (*store).to_op_index(),
                &raw mut inputs as *mut InstructionOperand,
                &raw mut input_count,
                RegisterUseKind::UseUniqueRegister,
            );
            opcode = get_seq_cst_store_opcode(store_rep);
        } else {
            if element_size_log2_of(store_rep.representation()) < SYSTEM_POINTER_SIZE_LOG2 {
                let mut value64 = V::<WordWithBits<64>>::new();
                if OperationMatcher::match_truncate_word64_to_word32(
                    selector as *const OperationMatcher,
                    V::<Any>::from_op_index(value),
                    ValueMatchWord64::new(&raw mut value64),
                ) {
                    value = value64.base;
                }
            }
            addressing_mode = X64OperandGenerator::get_effective_address_memory_operand(
                &raw mut g,
                (*store).to_op_index(),
                &raw mut inputs as *mut InstructionOperand,
                &raw mut input_count,
                reg_kind,
            );
            let value_operand: InstructionOperand = if X64OperandGenerator::can_be_immediate(&raw mut g, value) {
                OperandGenerator::use_immediate_op_index(&raw mut g.base, value)
            } else {
                OperandGenerator::use_register_with_unique_reg(&raw mut g.base, value, reg_kind)
            };
            let v = input_count;
            input_count = v.wrapping_add(1);
            *(&raw mut inputs as *mut InstructionOperand).add(v) = value_operand;
            opcode = get_store_opcode((*store).ts_stored_rep());
        }
        let mut code = opcode as u32
            | BitFieldAddressingMode::encode_addressing_mode(addressing_mode)
            | BitFieldMemoryAccessMode::encode_memory_access_mode(access_mode);
        InstructionSelector::emit_u32_usize(
            selector,
            code,
            0,
            std::ptr::null_mut::<InstructionOperand>(),
            input_count,
            &raw mut inputs as *mut InstructionOperand,
            temp_count,
            temps,
        );
    }
}

impl InstructionSelector {
    pub unsafe fn visit_store_pair(this: *mut Self, node: OpIndex) { unreachable!() }

    pub unsafe fn visit_store(this: *mut Self, node: OpIndex) {
        visit_store_common(this, &Self::store_view(this, node));
    }

    pub unsafe fn visit_trapping_store(this: *mut Self, node: OpIndex) {
        visit_store_common(this, &Self::store_view(this, node));
    }

    /// Architecture supports unaligned access, therefore visit_load is used instead
    pub unsafe fn visit_unaligned_load(this: *mut Self, node: OpIndex) { unreachable!() }

    /// Architecture supports unaligned access, therefore visit_store is used instead
    pub unsafe fn visit_unaligned_store(this: *mut Self, node: OpIndex) { unreachable!() }

    pub unsafe fn visit_store_lane(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let store = Operation::cast_const::<Simd128LaneMemoryOp>((*this).base.get(VAnyOrNone::from_op_index(node)));
        let mut opcode: u32 = match (*store).lane_kind {
            LaneKind::_8 => ArchOpcode::X64Pextrb as u32,
            LaneKind::_16 => ArchOpcode::X64Pextrw as u32,
            LaneKind::_32 => ArchOpcode::X64S128Store32Lane as u32,
            LaneKind::_64 => ArchOpcode::X64S128Store64Lane as u32,
        };
        let mut inputs = rt::room!([InstructionOperand; 4]);
        rt::construct_array(&raw mut inputs as *mut InstructionOperand, rt::len(&raw const inputs), |e_1| {
            *e_1 = InstructionOperand::new()
        });
        let mut input_count: usize = 0;
        let addressing_mode = X64OperandGenerator::get_effective_address_memory_operand(
            &raw mut g,
            node,
            &raw mut inputs as *mut InstructionOperand,
            &raw mut input_count,
            RegisterUseKind::UseRegister,
        );
        opcode |= BitFieldAddressingMode::encode_addressing_mode(addressing_mode);
        if (*store).kind.with_trap_handler() {
            opcode |= BitFieldMemoryAccessMode::encode_memory_access_mode(MemoryAccessMode::MemoryAccessTrapping);
        }
        let value_operand = OperandGenerator::use_register(&raw mut g.base, Simd128LaneMemoryOp::value(store));
        let v = input_count;
        input_count = v.wrapping_add(1);
        *(&raw mut inputs as *mut InstructionOperand).add(v) = value_operand;
        *(&raw mut inputs as *mut InstructionOperand).add({
            let v_2 = input_count;
            input_count = v_2.wrapping_add(1);
            v_2
        }) = OperandGenerator::use_immediate(&raw mut g.base, (*store).lane as i32);
        Self::emit_u32_usize(
            this,
            opcode,
            0,
            std::ptr::null_mut::<InstructionOperand>(),
            input_count,
            &raw mut inputs as *mut InstructionOperand,
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }
}

/// Shared routine for multiple binary operations.
pub unsafe fn visit_binop_with_cont(
    selector: *mut InstructionSelector,
    node: OpIndex,
    mut opcode: u32,
    cont: *mut FlagsContinuation,
) {
    let mut g = X64OperandGenerator::new(selector);
    let binop = (*selector).base.get(VAnyOrNone::from_op_index(node));
    let mut left = Operation::input(binop, 0);
    let mut right = Operation::input(binop, 1);
    if InstructionSelector::is_commutative(selector, node) {
        if (*selector).base.is::<{ OPERATION_T_OPCODE as u8 }>(VAnyOrNone::from_op_index(left))
            && !(*selector).base.is::<{ OPERATION_T_OPCODE as u8 }>(VAnyOrNone::from_op_index(right))
        {
            swap_ref::<OpIndex>(&raw mut left, &raw mut right);
        }
    }
    rt::local!(inputs, [InstructionOperand; 8]);
    rt::construct_array(inputs as *mut InstructionOperand, rt::len(inputs), |e_1| *e_1 = InstructionOperand::new());
    let mut input_count: usize = 0;
    let mut outputs = rt::room!([InstructionOperand; 1]);
    rt::construct_array(&raw mut outputs as *mut InstructionOperand, rt::len(&raw const outputs), |e_2| {
        *e_2 = InstructionOperand::new()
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
        let input = OperandGenerator::use_register(&raw mut g.base, left);
        let v = input_count;
        input_count = v.wrapping_add(1);
        *(inputs as *mut InstructionOperand).add(v) = input;
        let v_2 = input_count;
        input_count = v_2.wrapping_add(1);
        *(inputs as *mut InstructionOperand).add(v_2) = input;
    } else if X64OperandGenerator::can_be_immediate(&raw mut g, right) {
        *(inputs as *mut InstructionOperand).add({
            let v = input_count;
            input_count = v.wrapping_add(1);
            v
        }) = OperandGenerator::use_register(&raw mut g.base, left);
        *(inputs as *mut InstructionOperand).add({
            let v = input_count;
            input_count = v.wrapping_add(1);
            v
        }) = OperandGenerator::use_immediate_op_index(&raw mut g.base, right);
    } else {
        let effect_level = InstructionSelector::get_effect_level_with_cont(selector, node, cont);
        if InstructionSelector::is_commutative(selector, node)
            && g.can_be_better_left_operand(right)
            && (!g.can_be_better_left_operand(left)
                || !X64OperandGenerator::can_be_memory_operand(&raw mut g, opcode, node, right, effect_level))
        {
            swap_ref::<OpIndex>(&raw mut left, &raw mut right);
        }
        if X64OperandGenerator::can_be_memory_operand(&raw mut g, opcode, node, right, effect_level) {
            *(inputs as *mut InstructionOperand).add({
                let v = input_count;
                input_count = v.wrapping_add(1);
                v
            }) = OperandGenerator::use_register(&raw mut g.base, left);
            let addressing_mode = X64OperandGenerator::get_effective_address_memory_operand(
                &raw mut g,
                right,
                inputs as *mut InstructionOperand,
                &raw mut input_count,
                RegisterUseKind::UseRegister,
            );
            opcode |= BitFieldAddressingMode::encode_addressing_mode(addressing_mode);
        } else {
            *(inputs as *mut InstructionOperand).add({
                let v = input_count;
                input_count = v.wrapping_add(1);
                v
            }) = OperandGenerator::use_register(&raw mut g.base, left);
            *(inputs as *mut InstructionOperand).add({
                let v = input_count;
                input_count = v.wrapping_add(1);
                v
            }) = OperandGenerator::use_(&raw mut g.base, right);
        }
    }
    *(&raw mut outputs as *mut InstructionOperand).add(output_count) =
        OperandGenerator::define_same_as_first(&raw mut g.base, node);
    output_count = output_count.wrapping_add(1);
    InstructionSelector::emit_with_continuation_usize(
        selector,
        opcode,
        output_count,
        &raw mut outputs as *mut InstructionOperand,
        input_count,
        inputs as *mut InstructionOperand,
        cont,
    );
}

/// Shared routine for multiple binary operations.
pub unsafe fn get_word32_constant(
    selector: *mut InstructionSelector,
    node: OpIndex,
    allow_implicit_int64_truncation: bool,
) -> optional<i32> {
    let constant =
        (*selector).base.try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(VAnyOrNone::from_op_index(node));
    if !constant.is_null() {
        if matches!((*constant).kind, ConstantOpKind::Word32) {
            return optional::<i32>::from_v_u32(ConstantOp::word32(constant));
        }
        if allow_implicit_int64_truncation && matches!((*constant).kind, ConstantOpKind::Word64) {
            return optional::from_v(ConstantOp::word64(constant) as i32);
        }
    }
    optional::<i32>::from_nullopt_t_nullopt_t(NULLOPT)
}

pub unsafe fn visit_binop(selector: *mut InstructionSelector, node: OpIndex, opcode: u32) {
    rt::local!(cont = FlagsContinuation::construct());
    visit_binop_with_cont(selector, node, opcode, cont);
}

impl InstructionSelector {
    pub unsafe fn visit_word32_and(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let mut left = V::<WordWithBits<32>>::new();
        if OperationMatcher::match_word_binop::<ValueMatchWord32>(
            this as *const OperationMatcher,
            V::<Any>::from_op_index(node),
            ValueMatchWord32::new(&raw mut left),
            ValueMatchWord32::from_u32(0xFF),
            OptionMatch::<WordBinopOpKind>::new(),
            OptionMatch::<WordRepresentation>::new(),
        ) {
            if Self::is_load(this, left.base) {
                let load_rep = LoadView::loaded_rep(&Self::load_view(this, left.base));
                if matches!(load_rep.representation(), MachineRepresentation::Word8) && load_rep.IsUnsigned() {
                    Self::emit_identity(this, node);
                    return;
                }
            }
            Self::emit_u32_instruction_operand(
                this,
                ArchOpcode::X64Movzxbl as u32,
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_(&raw mut g.base, left.base),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
            return;
        } else if OperationMatcher::match_word_binop::<ValueMatchWord32>(
            this as *const OperationMatcher,
            V::<Any>::from_op_index(node),
            ValueMatchWord32::new(&raw mut left),
            ValueMatchWord32::from_u32(0xFFFF),
            OptionMatch::<WordBinopOpKind>::new(),
            OptionMatch::<WordRepresentation>::new(),
        ) {
            if Self::is_load(this, left.base) {
                let load_rep = LoadView::loaded_rep(&Self::load_view(this, left.base));
                if (matches!(load_rep.representation(), MachineRepresentation::Word16)
                    || matches!(load_rep.representation(), MachineRepresentation::Word8))
                    && load_rep.IsUnsigned()
                {
                    Self::emit_identity(this, node);
                    return;
                }
            }
            Self::emit_u32_instruction_operand(
                this,
                ArchOpcode::X64Movzxwl as u32,
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_(&raw mut g.base, left.base),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
            return;
        }
        visit_binop(this, node, ArchOpcode::X64And32 as u32);
    }
}

pub unsafe fn try_get_right_word_constant(selector: *mut InstructionSelector, node: OpIndex) -> optional<usize> {
    let binop = Operation::try_cast::<WordBinopOp, { OperationT::<WordBinopOp>::OPCODE as u8 }>(
        (*selector).base.get(VAnyOrNone::from_op_index(node)),
    );
    if !binop.is_null() {
        let mut value: usize = 0;
        if (*selector)
            .base
            .match_unsigned_integral_constant(V::<Any>::from_v(WordBinopOp::right(binop)), &raw mut value)
        {
            return optional::from_v(value);
        }
    }
    optional::<usize>::from_nullopt_t_nullopt_t(NULLOPT)
}

impl InstructionSelector {
    pub unsafe fn visit_word64_and(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let mut constant = try_get_right_word_constant(this, node);
        if constant.to_bool() {
            let left = Operation::input((*this).base.get(VAnyOrNone::from_op_index(node)), 0);
            if *optional::<usize>::deref_mut(&raw mut constant) == 0xFF {
                Self::emit_u32_instruction_operand(
                    this,
                    ArchOpcode::X64Movzxbq as u32,
                    OperandGenerator::define_as_register(&raw mut g.base, node),
                    OperandGenerator::use_(&raw mut g.base, left),
                    0,
                    std::ptr::null_mut::<InstructionOperand>(),
                );
                return;
            } else if *optional::<usize>::deref_mut(&raw mut constant) == 0xFFFF {
                Self::emit_u32_instruction_operand(
                    this,
                    ArchOpcode::X64Movzxwq as u32,
                    OperandGenerator::define_as_register(&raw mut g.base, node),
                    OperandGenerator::use_(&raw mut g.base, left),
                    0,
                    std::ptr::null_mut::<InstructionOperand>(),
                );
                return;
            } else if *optional::<usize>::deref_mut(&raw mut constant) == 0xFFFFFFFF {
                Self::emit_u32_instruction_operand(
                    this,
                    ArchOpcode::X64Movl as u32,
                    OperandGenerator::define_as_register(&raw mut g.base, node),
                    OperandGenerator::use_(&raw mut g.base, left),
                    0,
                    std::ptr::null_mut::<InstructionOperand>(),
                );
                return;
            } else if u32::MIN as usize <= *optional::<usize>::deref_mut(&raw mut constant)
                && *optional::<usize>::deref_mut(&raw mut constant) <= u32::MAX as usize
            {
                Self::emit_u32_instruction_operand_instruction_operand(
                    this,
                    ArchOpcode::X64And32 as u32,
                    OperandGenerator::define_same_as_first(&raw mut g.base, node),
                    OperandGenerator::use_register(&raw mut g.base, left),
                    OperandGenerator::use_immediate(
                        &raw mut g.base,
                        *optional::<usize>::deref_mut(&raw mut constant) as i32,
                    ),
                    0,
                    std::ptr::null_mut::<InstructionOperand>(),
                );
                return;
            }
        }
        visit_binop(this, node, ArchOpcode::X64And as u32);
    }

    pub unsafe fn visit_word32_or(this: *mut Self, node: OpIndex) {
        visit_binop(this, node, ArchOpcode::X64Or32 as u32);
    }

    pub unsafe fn visit_word64_or(this: *mut Self, node: OpIndex) { visit_binop(this, node, ArchOpcode::X64Or as u32); }

    pub unsafe fn visit_word32_xor(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let mut constant = try_get_right_word_constant(this, node);
        if constant.to_bool() {
            if *optional::<usize>::deref_mut(&raw mut constant) == usize::MAX {
                Self::emit_u32_instruction_operand(
                    this,
                    ArchOpcode::X64Not32 as u32,
                    OperandGenerator::define_same_as_first(&raw mut g.base, node),
                    OperandGenerator::use_register(
                        &raw mut g.base,
                        Operation::input((*this).base.get(VAnyOrNone::from_op_index(node)), 0),
                    ),
                    0,
                    std::ptr::null_mut::<InstructionOperand>(),
                );
                return;
            }
        }
        visit_binop(this, node, ArchOpcode::X64Xor32 as u32);
    }

    pub unsafe fn visit_word64_xor(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let mut constant = try_get_right_word_constant(this, node);
        if constant.to_bool() {
            if *optional::<usize>::deref_mut(&raw mut constant) == usize::MAX {
                Self::emit_u32_instruction_operand(
                    this,
                    ArchOpcode::X64Not as u32,
                    OperandGenerator::define_same_as_first(&raw mut g.base, node),
                    OperandGenerator::use_register(
                        &raw mut g.base,
                        Operation::input((*this).base.get(VAnyOrNone::from_op_index(node)), 0),
                    ),
                    0,
                    std::ptr::null_mut::<InstructionOperand>(),
                );
                return;
            }
        }
        visit_binop(this, node, ArchOpcode::X64Xor as u32);
    }

    pub unsafe fn visit_stack_pointer_greater_than_with_cont(
        this: *mut Self,
        node: OpIndex,
        cont: *mut FlagsContinuation,
    ) {
        let op = (*this).base.cast::<StackPointerGreaterThanOp>(VAnyOrNone::from_op_index(node));
        let mut opcode = ArchOpcode::ArchStackPointerGreaterThan as u32
            | BitFieldStackCheckKind::encode_stack_check_kind((*op).kind);
        let effect_level = Self::get_effect_level_with_cont(this, node, cont);
        let mut g = X64OperandGenerator::new(this);
        let value = StackPointerGreaterThanOp::stack_limit(op).base;
        if X64OperandGenerator::can_be_memory_operand(&raw mut g, ArchOpcode::X64Cmp as u32, node, value, effect_level)
        {
            // get_effective_address_memory_operand can create at most 3 inputs.
            let mut input_count: usize = 0;
            let mut inputs = rt::room!([InstructionOperand; 3]);
            rt::construct_array(&raw mut inputs as *mut InstructionOperand, rt::len(&raw const inputs), |e_1| {
                *e_1 = InstructionOperand::new()
            });
            let addressing_mode = X64OperandGenerator::get_effective_address_memory_operand(
                &raw mut g,
                value,
                &raw mut inputs as *mut InstructionOperand,
                &raw mut input_count,
                RegisterUseKind::UseRegister,
            );
            opcode |= BitFieldAddressingMode::encode_addressing_mode(addressing_mode);
            Self::emit_with_continuation_usize(
                this,
                opcode,
                0,
                std::ptr::null_mut::<InstructionOperand>(),
                input_count,
                &raw mut inputs as *mut InstructionOperand,
                cont,
            );
        } else {
            Self::emit_with_continuation_instruction_operand(
                this,
                opcode,
                OperandGenerator::use_register(&raw mut g.base, value),
                cont,
            );
        }
    }
}

/// Shared routine for multiple 32-bit shift operations.
pub unsafe fn visit_word32_shift(selector: *mut InstructionSelector, node: OpIndex, opcode: ArchOpcode) {
    let mut g = X64OperandGenerator::new(selector);
    let op = (*selector).base.cast::<ShiftOp>(VAnyOrNone::from_op_index(node));
    let mut left = ShiftOp::left::<UntaggedUnionWord32>(op);
    let right = ShiftOp::right(op);
    let mut left64 = V::<WordWithBits<64>>::new();
    if OperationMatcher::match_truncate_word64_to_word32(
        selector as *const OperationMatcher,
        V::<Any>::from_v(left),
        ValueMatchWord64::new(&raw mut left64),
    ) {
        left = V::<UntaggedUnionWord32>::from_v_word64_word_with_bits(left64);
    }
    if X64OperandGenerator::can_be_immediate(&raw mut g, right.base) {
        InstructionSelector::emit_u32_instruction_operand_instruction_operand(
            selector,
            opcode as u32,
            OperandGenerator::define_same_as_first(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, left.base),
            OperandGenerator::use_immediate_op_index(&raw mut g.base, right.base),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    } else {
        InstructionSelector::emit_u32_instruction_operand_instruction_operand(
            selector,
            opcode as u32,
            OperandGenerator::define_same_as_first(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, left.base),
            OperandGenerator::use_fixed(&raw mut g.base, right.base, RCX),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }
}

/// Shared routine for multiple 64-bit shift operations.
pub unsafe fn visit_word64_shift(selector: *mut InstructionSelector, node: OpIndex, opcode: ArchOpcode) {
    let mut g = X64OperandGenerator::new(selector);
    let op = (*selector).base.cast::<ShiftOp>(VAnyOrNone::from_op_index(node));
    let left = ShiftOp::left::<UntaggedUnionWord32>(op);
    let right = ShiftOp::right(op);
    if X64OperandGenerator::can_be_immediate(&raw mut g, right.base) {
        InstructionSelector::emit_u32_instruction_operand_instruction_operand(
            selector,
            opcode as u32,
            OperandGenerator::define_same_as_first(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, left.base),
            OperandGenerator::use_immediate_op_index(&raw mut g.base, right.base),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    } else {
        InstructionSelector::emit_u32_instruction_operand_instruction_operand(
            selector,
            opcode as u32,
            OperandGenerator::define_same_as_first(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, left.base),
            OperandGenerator::use_fixed(&raw mut g.base, right.base, RCX),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }
}

/// Shared routine for multiple shift operations with continuation.
pub unsafe fn try_visit_word_shift(
    selector: *mut InstructionSelector,
    node: OpIndex,
    bits: i32,
    opcode: ArchOpcode,
    cont: *mut FlagsContinuation,
) -> bool {
    let mut g = X64OperandGenerator::new(selector);
    let op = (*selector).base.cast::<ShiftOp>(VAnyOrNone::from_op_index(node));
    let left = ShiftOp::left::<UntaggedUnionWord32>(op);
    let right = ShiftOp::right(op);
    // If the shift count is 0, the flags are not affected.
    if !X64OperandGenerator::can_be_immediate(&raw mut g, right.base)
        || (X64OperandGenerator::get_immediate_integer_value(&raw mut g, right.base) & bits.wrapping_sub(1)) == 0
    {
        return false;
    }
    let mut output = OperandGenerator::define_same_as_first(&raw mut g.base, node);
    let mut inputs = rt::room!([InstructionOperand; 2]);
    rt::construct_array(&raw mut inputs as *mut InstructionOperand, rt::len(&raw const inputs), |e_1| {
        *e_1 = InstructionOperand::new()
    });
    inputs[0] = OperandGenerator::use_register(&raw mut g.base, left.base);
    inputs[1] = OperandGenerator::use_immediate_op_index(&raw mut g.base, right.base);
    InstructionSelector::emit_with_continuation_usize(
        selector,
        opcode as u32,
        1,
        &raw mut output,
        2,
        &raw mut inputs as *mut InstructionOperand,
        cont,
    );
    true
}

pub unsafe fn emit_lea(
    selector: *mut InstructionSelector,
    mut opcode: u32,
    result: OpIndex,
    index: OpIndex,
    scale: i32,
    base: OpIndex,
    displacement: isize,
    displacement_mode: DisplacementMode,
) {
    let mut g = X64OperandGenerator::new(selector);
    let mut inputs = rt::room!([InstructionOperand; 4]);
    rt::construct_array(&raw mut inputs as *mut InstructionOperand, rt::len(&raw const inputs), |e_1| {
        *e_1 = InstructionOperand::new()
    });
    let mut input_count: usize = 0;
    let mode = X64OperandGenerator::generate_memory_operand_inputs(
        &raw mut g,
        OptionalOpIndex::from_op_index(index),
        scale,
        base,
        displacement,
        displacement_mode,
        &raw mut inputs as *mut InstructionOperand,
        &raw mut input_count,
        RegisterUseKind::UseRegister,
    );
    let mut outputs = rt::room!([InstructionOperand; 1]);
    rt::construct_array(&raw mut outputs as *mut InstructionOperand, rt::len(&raw const outputs), |e_2| {
        *e_2 = InstructionOperand::new()
    });
    outputs[0] = OperandGenerator::define_as_register(&raw mut g.base, result);
    opcode = BitFieldAddressingMode::encode_addressing_mode(mode) | opcode;
    InstructionSelector::emit_u32_usize(
        selector,
        opcode,
        1,
        &raw mut outputs as *mut InstructionOperand,
        input_count,
        &raw mut inputs as *mut InstructionOperand,
        0,
        std::ptr::null_mut::<InstructionOperand>(),
    );
}

impl InstructionSelector {
    pub unsafe fn visit_word32_shl(this: *mut Self, node: OpIndex) {
        let mut plus_one = false;
        let mut index = OpIndex::new();
        let mut scale: i32 = 0;
        if match_scaled_index(this, node, &raw mut index, &raw mut scale, &raw mut plus_one) {
            let base: OpIndex = if plus_one { index } else { OpIndex::new() };
            emit_lea(
                this,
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
        visit_word32_shift(this, node, ArchOpcode::X64Shl32);
    }

    pub unsafe fn visit_word64_shl(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        // TODO(nicohartmann,dmercadier): Port the Int64ScaleMatcher part of the
        // Turbofan version. This is used in the builtin pipeline.
        let shift = Operation::cast_const::<ShiftOp>((*this).base.get(VAnyOrNone::from_op_index(node)));
        let left = ShiftOp::left::<UntaggedUnionWord32>(shift).base;
        let right = ShiftOp::right(shift).base;
        let mut cst: i32 = 0;
        if (Operation::is_op_mask_t::<{ OP_MASK_T_MASK_18446744069414584575 }, { OpMaskT72057636987600972::VALUE }>(
            (*this).base.get(VAnyOrNone::from_op_index(left)),
        ) || Operation::is_op_mask_t::<{ OP_MASK_T_MASK_18446744069414584575 }, { OpMaskT72057641282568268::VALUE }>(
            (*this).base.get(VAnyOrNone::from_op_index(left)),
        )) && (*this).base.match_integral_word32_constant_i32(V::<Any>::from_op_index(right), &raw mut cst)
            && is_in_range(cst, 32, 63)
        {
            // There's no need to sign/zero-extend to 64-bit if we shift out the
            // upper 32 bits anyway.
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64Shl as u32,
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(
                    &raw mut g.base,
                    Operation::input((*this).base.get(VAnyOrNone::from_op_index(left)), 0),
                ),
                OperandGenerator::use_immediate_op_index(&raw mut g.base, right),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
            return;
        }
        visit_word64_shift(this, node, ArchOpcode::X64Shl);
    }

    pub unsafe fn visit_word32_shr(this: *mut Self, node: OpIndex) {
        visit_word32_shift(this, node, ArchOpcode::X64Shr32);
    }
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
    selector: *mut InstructionSelector,
    node: OpIndex,
    opcode: u32,
) -> bool {
    let shift = Operation::cast_const::<ShiftOp>((*selector).base.get(VAnyOrNone::from_op_index(node)));
    let mut g = X64OperandGenerator::new(selector);
    if InstructionSelector::can_cover(selector, node, ShiftOp::left::<UntaggedUnionWord32>(shift).base)
        && Operation::is::<{ OperationT::<LoadOp>::OPCODE as u8 }>(
            (*selector).base.get(VAnyOrNone::from_v(ShiftOp::left::<UntaggedUnionWord32>(shift))),
        )
        && (*selector)
            .base
            .match_integral_word32_constant_u32(V::<Any>::from_v_word32_word_with_bits(ShiftOp::right(shift)), 32)
    {
        // Just load and sign-extend the interesting 4 bytes instead. This happens,
        // for example, when we're loading and untagging SMIs.
        let mut m = try_match_base_with_scaled_index_and_displacement64(
            selector,
            ShiftOp::left::<UntaggedUnionWord32>(shift).base,
        );
        if OptionalStorageBaseBaseWithScaledIndexAndDisplacementMatch::has_value_3(
            &raw const m.base.base.base.base.base,
        ) && ((*optional::<BaseWithScaledIndexAndDisplacementMatch>::arrow_mut(&raw mut m)).displacement == 0
            || value_fits_into_immediate(
                (*optional::<BaseWithScaledIndexAndDisplacementMatch>::arrow_mut(&raw mut m)).displacement,
            ))
        {
            let temps: *mut InstructionOperand = std::ptr::null_mut::<InstructionOperand>();
            let temp_count: usize = 0;
            let reg_kind = RegisterUseKind::UseRegister;
            let mut input_count: usize = 0;
            let mut inputs = rt::room!([InstructionOperand; 3]);
            rt::construct_array(&raw mut inputs as *mut InstructionOperand, rt::len(&raw const inputs), |e_1| {
                *e_1 = InstructionOperand::new()
            });
            let mut mode = X64OperandGenerator::get_effective_address_memory_operand(
                &raw mut g,
                ShiftOp::left::<UntaggedUnionWord32>(shift).base,
                &raw mut inputs as *mut InstructionOperand,
                &raw mut input_count,
                reg_kind,
            );
            if (*optional::<BaseWithScaledIndexAndDisplacementMatch>::arrow_mut(&raw mut m)).displacement == 0 {
                // Make sure that the addressing mode indicates the presence of an
                // immediate displacement. It seems that we never use M1 and M2, but we
                // handle them here anyways.
                mode = add_displacement_to_addressing_mode(mode);
                *(&raw mut inputs as *mut InstructionOperand).add({
                    let v = input_count;
                    input_count = v.wrapping_add(1);
                    v
                }) = ImmediateOperand::new(ImmediateType::INLINE_INT32, 4).base;
            } else {
                // In the case that the base address was zero, the displacement will be
                // in a register and replacing it with an immediate is not allowed. This
                // usually only happens in dead code anyway.
                if !(*(&raw mut inputs as *mut InstructionOperand).add(input_count.wrapping_sub(1))).is_immediate() {
                    return false;
                }
                let mut displacement: i32 = 0;
                if signed_add_overflow32(
                    (*optional::<BaseWithScaledIndexAndDisplacementMatch>::arrow_mut(&raw mut m)).displacement as i32,
                    4,
                    &raw mut displacement,
                ) || !value_fits_into_immediate(displacement as isize)
                {
                    return false;
                }
                *(&raw mut inputs as *mut InstructionOperand).add(input_count.wrapping_sub(1)) =
                    ImmediateOperand::new(ImmediateType::INLINE_INT32, displacement).base;
            }
            let mut outputs: [InstructionOperand; 1] = [OperandGenerator::define_as_register(&raw mut g.base, node)];
            let code = opcode | BitFieldAddressingMode::encode_addressing_mode(mode);
            InstructionSelector::emit_u32_usize(
                selector,
                code,
                1,
                &raw mut outputs as *mut InstructionOperand,
                input_count,
                &raw mut inputs as *mut InstructionOperand,
                temp_count,
                temps,
            );
            return true;
        }
    }
    false
}

impl InstructionSelector {
    pub unsafe fn visit_word64_shr(this: *mut Self, node: OpIndex) {
        if try_emit_load_for_load_word64_and_shift_right(this, node, ArchOpcode::X64Movl as u32) {
            return;
        }
        visit_word64_shift(this, node, ArchOpcode::X64Shr);
    }

    pub unsafe fn visit_word32_sar(this: *mut Self, node: OpIndex) {
        visit_word32_shift(this, node, ArchOpcode::X64Sar32);
    }

    pub unsafe fn visit_word64_sar(this: *mut Self, node: OpIndex) {
        if try_emit_load_for_load_word64_and_shift_right(this, node, ArchOpcode::X64Movsxlq as u32) {
            return;
        }
        visit_word64_shift(this, node, ArchOpcode::X64Sar);
    }

    pub unsafe fn visit_word32_rol(this: *mut Self, node: OpIndex) {
        visit_word32_shift(this, node, ArchOpcode::X64Rol32);
    }

    pub unsafe fn visit_word64_rol(this: *mut Self, node: OpIndex) {
        visit_word64_shift(this, node, ArchOpcode::X64Rol);
    }

    pub unsafe fn visit_word32_ror(this: *mut Self, node: OpIndex) {
        visit_word32_shift(this, node, ArchOpcode::X64Ror32);
    }

    pub unsafe fn visit_word64_ror(this: *mut Self, node: OpIndex) {
        visit_word64_shift(this, node, ArchOpcode::X64Ror);
    }

    pub unsafe fn visit_word32_reverse_bits(this: *mut Self, node: OpIndex) { unreachable!() }

    pub unsafe fn visit_word64_reverse_bits(this: *mut Self, node: OpIndex) { unreachable!() }

    pub unsafe fn visit_word64_reverse_bytes(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.cast::<WordUnaryOp>(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand(
            this,
            ArchOpcode::X64Bswap as u32,
            OperandGenerator::define_same_as_first(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, WordUnaryOp::input(op).base),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_word32_reverse_bytes(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.cast::<WordUnaryOp>(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand(
            this,
            ArchOpcode::X64Bswap32 as u32,
            OperandGenerator::define_same_as_first(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, WordUnaryOp::input(op).base),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_simd128_reverse_bytes(this: *mut Self, node: OpIndex) { unreachable!() }

    pub unsafe fn visit_int32_add(this: *mut Self, node: OpIndex) {
        let add = (*this).base.cast::<WordBinopOp>(VAnyOrNone::from_op_index(node));
        let mut left = WordBinopOp::left(add).base;
        let mut right = WordBinopOp::right(add).base;
        // No need to truncate the values before Int32Add.
        let mut left64 = V::<WordWithBits<64>>::new();
        if OperationMatcher::match_truncate_word64_to_word32(
            this as *const OperationMatcher,
            V::<Any>::from_op_index(left),
            ValueMatchWord64::new(&raw mut left64),
        ) {
            left = left64.base;
        }
        let mut right64 = V::<WordWithBits<64>>::new();
        if OperationMatcher::match_truncate_word64_to_word32(
            this as *const OperationMatcher,
            V::<Any>::from_op_index(right),
            ValueMatchWord64::new(&raw mut right64),
        ) {
            right = right64.base;
        }
        // Try to match the Add to a leal pattern
        let mut m = try_match_base_with_scaled_index_and_displacement64_for_word_binop(this, left, right, true);
        if OptionalStorageBaseBaseWithScaledIndexAndDisplacementMatch::has_value_3(
            &raw const m.base.base.base.base.base,
        ) {
            if value_fits_into_immediate(
                (*optional::<BaseWithScaledIndexAndDisplacementMatch>::arrow_mut(&raw mut m)).displacement,
            ) {
                emit_lea(
                    this,
                    ArchOpcode::X64Lea32 as u32,
                    node,
                    (*optional::<BaseWithScaledIndexAndDisplacementMatch>::arrow_mut(&raw mut m)).index,
                    (*optional::<BaseWithScaledIndexAndDisplacementMatch>::arrow_mut(&raw mut m)).scale,
                    (*optional::<BaseWithScaledIndexAndDisplacementMatch>::arrow_mut(&raw mut m)).base,
                    (*optional::<BaseWithScaledIndexAndDisplacementMatch>::arrow_mut(&raw mut m)).displacement,
                    (*optional::<BaseWithScaledIndexAndDisplacementMatch>::arrow_mut(&raw mut m)).displacement_mode,
                );
                return;
            }
        }
        // No leal pattern match, use addl
        visit_binop(this, node, ArchOpcode::X64Add32 as u32);
    }

    pub unsafe fn visit_int64_add(this: *mut Self, node: OpIndex) {
        // Try to match the Add to a leaq pattern
        let mut match_ = try_match_base_with_scaled_index_and_displacement64(this, node);
        if optional::<BaseWithScaledIndexAndDisplacementMatch>::to_bool_2(&raw const match_) {
            if value_fits_into_immediate(
                (*optional::<BaseWithScaledIndexAndDisplacementMatch>::arrow_mut(&raw mut match_)).displacement,
            ) {
                emit_lea(
                    this,
                    ArchOpcode::X64Lea as u32,
                    node,
                    (*optional::<BaseWithScaledIndexAndDisplacementMatch>::arrow_mut(&raw mut match_)).index,
                    (*optional::<BaseWithScaledIndexAndDisplacementMatch>::arrow_mut(&raw mut match_)).scale,
                    (*optional::<BaseWithScaledIndexAndDisplacementMatch>::arrow_mut(&raw mut match_)).base,
                    (*optional::<BaseWithScaledIndexAndDisplacementMatch>::arrow_mut(&raw mut match_)).displacement,
                    (*optional::<BaseWithScaledIndexAndDisplacementMatch>::arrow_mut(&raw mut match_))
                        .displacement_mode,
                );
                return;
            }
        }
        // No leal pattern match, use addq
        visit_binop(this, node, ArchOpcode::X64Add as u32);
    }

    pub unsafe fn visit_int64_add_with_overflow(this: *mut Self, node: OpIndex) {
        let ovf = Self::find_projection(this, node, 1);
        if ovf.base.valid() {
            let mut cont = FlagsContinuation::for_set(FlagsCondition::Overflow, ovf.value());
            visit_binop_with_cont(this, node, ArchOpcode::X64Add as u32, &raw mut cont);
            return;
        }
        rt::local!(cont = FlagsContinuation::construct());
        visit_binop_with_cont(this, node, ArchOpcode::X64Add as u32, cont);
    }

    pub unsafe fn visit_int32_sub(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let (left, right) = Self::inputs(this, node).parts();
        if X64OperandGenerator::can_be_immediate(&raw mut g, right.base) {
            let imm = X64OperandGenerator::get_immediate_integer_value(&raw mut g, right.base);
            // This is guaranteed by the InstructionSelectionNormalizationReducer. If
            // this DCHECK fails, it indicates a missed optimization only.
            // Omit truncation and turn subtractions of constant values into immediate
            // "leal" instructions by negating the value.
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64Lea32 as u32 | BitFieldAddressingMode::encode_addressing_mode(AddressingMode::Mode_MRI),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, left.base),
                OperandGenerator::temp_immediate(&raw mut g.base, negate_with_wraparound(imm)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
            return;
        }
        if (*this).base.match_integral_zero(left) {
            Self::emit_u32_instruction_operand(
                this,
                ArchOpcode::X64Neg32 as u32,
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, right.base),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
            return;
        }
        visit_binop(this, node, ArchOpcode::X64Sub32 as u32);
    }

    pub unsafe fn visit_int64_sub(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let binop = Operation::cast_const::<WordBinopOp>((*this).base.get(VAnyOrNone::from_op_index(node)));
        if (*this).base.match_integral_zero(V::<Any>::from_v(WordBinopOp::left(binop))) {
            Self::emit_u32_instruction_operand(
                this,
                ArchOpcode::X64Neg as u32,
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, WordBinopOp::right(binop).base),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
            return;
        }
        let mut constant = try_get_right_word_constant(this, node);
        if constant.to_bool() {
            let immediate_value = (*optional::<usize>::deref_mut(&raw mut constant)).wrapping_neg() as isize;
            // This is guaranteed by the InstructionSelectionNormalizationReducer. If
            // this DCHECK fails, it indicates a missed optimization only.
            if value_fits_into_immediate(immediate_value) {
                // Turn subtractions of constant values into immediate "leaq" instructions
                // by negating the value.
                Self::emit_u32_instruction_operand_instruction_operand(
                    this,
                    ArchOpcode::X64Lea as u32
                        | BitFieldAddressingMode::encode_addressing_mode(AddressingMode::Mode_MRI),
                    OperandGenerator::define_as_register(&raw mut g.base, node),
                    OperandGenerator::use_register(&raw mut g.base, WordBinopOp::left(binop).base),
                    OperandGenerator::temp_immediate(&raw mut g.base, immediate_value as i32),
                    0,
                    std::ptr::null_mut::<InstructionOperand>(),
                );
                return;
            }
        }
        visit_binop(this, node, ArchOpcode::X64Sub as u32);
    }

    pub unsafe fn visit_int64_sub_with_overflow(this: *mut Self, node: OpIndex) {
        let ovf = Self::find_projection(this, node, 1);
        if ovf.base.valid() {
            let mut cont = FlagsContinuation::for_set(FlagsCondition::Overflow, ovf.value());
            visit_binop_with_cont(this, node, ArchOpcode::X64Sub as u32, &raw mut cont);
            return;
        }
        rt::local!(cont = FlagsContinuation::construct());
        visit_binop_with_cont(this, node, ArchOpcode::X64Sub as u32, cont);
    }
}

pub unsafe fn visit_mul(selector: *mut InstructionSelector, node: OpIndex, opcode: ArchOpcode) {
    let mut g = X64OperandGenerator::new(selector);
    let (mut left, mut right) = InstructionSelector::inputs(selector, node).parts();
    if X64OperandGenerator::can_be_immediate(&raw mut g, right.base) {
        InstructionSelector::emit_u32_instruction_operand_instruction_operand(
            selector,
            opcode as u32,
            OperandGenerator::define_as_register(&raw mut g.base, node),
            OperandGenerator::use_(&raw mut g.base, left.base),
            OperandGenerator::use_immediate_op_index(&raw mut g.base, right.base),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    } else {
        if g.can_be_better_left_operand(right.base) {
            swap_ref::<V<Any>>(&raw mut left, &raw mut right);
        }
        InstructionSelector::emit_u32_instruction_operand_instruction_operand(
            selector,
            opcode as u32,
            OperandGenerator::define_same_as_first(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, left.base),
            OperandGenerator::use_(&raw mut g.base, right.base),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }
}

pub unsafe fn visit_mul_high(selector: *mut InstructionSelector, node: OpIndex, opcode: ArchOpcode) {
    let mut g = X64OperandGenerator::new(selector);
    let (mut left, mut right) = InstructionSelector::inputs(selector, node).parts();
    if InstructionSelector::is_live(selector, left.base) && !InstructionSelector::is_live(selector, right.base) {
        swap_ref::<V<Any>>(&raw mut left, &raw mut right);
    }
    let mut temps: [InstructionOperand; 1] = [OperandGenerator::temp_register_with_reg(&raw mut g.base, RAX)];
    // TODO(turbofan): We use use_unique_register here to improve register
    // allocation.
    InstructionSelector::emit_u32_instruction_operand_instruction_operand(
        selector,
        opcode as u32,
        OperandGenerator::define_as_fixed(&raw mut g.base, node, RDX),
        OperandGenerator::use_fixed(&raw mut g.base, left.base, RAX),
        OperandGenerator::use_unique_register(&raw mut g.base, right.base),
        arraysize!(temps),
        &raw mut temps as *mut InstructionOperand,
    );
}

pub unsafe fn visit_div(selector: *mut InstructionSelector, node: OpIndex, opcode: ArchOpcode) {
    let mut g = X64OperandGenerator::new(selector);
    let (left, right) = InstructionSelector::inputs(selector, node).parts();
    let mut temps: [InstructionOperand; 1] = [OperandGenerator::temp_register_with_reg(&raw mut g.base, RDX)];
    InstructionSelector::emit_u32_instruction_operand_instruction_operand(
        selector,
        opcode as u32,
        OperandGenerator::define_as_fixed(&raw mut g.base, node, RAX),
        OperandGenerator::use_fixed(&raw mut g.base, left.base, RAX),
        OperandGenerator::use_unique_register(&raw mut g.base, right.base),
        arraysize!(temps),
        &raw mut temps as *mut InstructionOperand,
    );
}

pub unsafe fn visit_mod(selector: *mut InstructionSelector, node: OpIndex, opcode: ArchOpcode) {
    let mut g = X64OperandGenerator::new(selector);
    let (left, right) = InstructionSelector::inputs(selector, node).parts();
    let mut temps: [InstructionOperand; 1] = [OperandGenerator::temp_register_with_reg(&raw mut g.base, RAX)];
    InstructionSelector::emit_u32_instruction_operand_instruction_operand(
        selector,
        opcode as u32,
        OperandGenerator::define_as_fixed(&raw mut g.base, node, RDX),
        OperandGenerator::use_fixed(&raw mut g.base, left.base, RAX),
        OperandGenerator::use_unique_register(&raw mut g.base, right.base),
        arraysize!(temps),
        &raw mut temps as *mut InstructionOperand,
    );
}

impl InstructionSelector {
    pub unsafe fn visit_int32_mul(this: *mut Self, node: OpIndex) {
        let mut m = try_match_scaled_index32(this, node, true);
        if m.to_bool() {
            emit_lea(
                this,
                ArchOpcode::X64Lea32 as u32,
                node,
                (*optional::<ScaledIndexMatch>::arrow_mut_2(&raw mut m)).index,
                (*optional::<ScaledIndexMatch>::arrow_mut_2(&raw mut m)).scale,
                (*optional::<ScaledIndexMatch>::arrow_mut_2(&raw mut m)).base,
                0,
                DisplacementMode::PositiveDisplacement,
            );
            return;
        }
        visit_mul(this, node, ArchOpcode::X64Imul32);
    }

    pub unsafe fn visit_int32_mul_with_overflow(this: *mut Self, node: OpIndex) {
        let ovf = Self::find_projection(this, node, 1);
        if ovf.base.valid() {
            let mut cont = FlagsContinuation::for_set(FlagsCondition::Overflow, ovf.value());
            visit_binop_with_cont(this, node, ArchOpcode::X64Imul32 as u32, &raw mut cont);
            return;
        }
        rt::local!(cont = FlagsContinuation::construct());
        visit_binop_with_cont(this, node, ArchOpcode::X64Imul32 as u32, cont);
    }

    pub unsafe fn visit_int64_mul(this: *mut Self, node: OpIndex) {
        let mut m = try_match_scaled_index64(this, node, true);
        if m.to_bool() {
            emit_lea(
                this,
                ArchOpcode::X64Lea as u32,
                node,
                (*optional::<ScaledIndexMatch>::arrow_mut_2(&raw mut m)).index,
                (*optional::<ScaledIndexMatch>::arrow_mut_2(&raw mut m)).scale,
                (*optional::<ScaledIndexMatch>::arrow_mut_2(&raw mut m)).base,
                0,
                DisplacementMode::PositiveDisplacement,
            );
            return;
        }
        visit_mul(this, node, ArchOpcode::X64Imul);
    }

    pub unsafe fn visit_int64_mul_with_overflow(this: *mut Self, node: OpIndex) {
        let ovf = Self::find_projection(this, node, 1);
        if ovf.base.valid() {
            let mut cont = FlagsContinuation::for_set(FlagsCondition::Overflow, ovf.value());
            visit_binop_with_cont(this, node, ArchOpcode::X64Imul as u32, &raw mut cont);
            return;
        }
        rt::local!(cont = FlagsContinuation::construct());
        visit_binop_with_cont(this, node, ArchOpcode::X64Imul as u32, cont);
    }

    pub unsafe fn visit_int32_mul_high(this: *mut Self, node: OpIndex) {
        visit_mul_high(this, node, ArchOpcode::X64ImulHigh32);
    }

    pub unsafe fn visit_int64_mul_high(this: *mut Self, node: OpIndex) {
        // We only need half of the result, but the machine instruction is the same
        // as the wide (128 bit result) version.
        visit_mul_high(this, node, ArchOpcode::X64ImulWide);
    }

    pub unsafe fn visit_word64_mul_wide(this: *mut Self, node: OpIndex, is_signed: bool) {
        let mut g = X64OperandGenerator::new(this);
        let mut inputs = rt::room!([InstructionOperand; 4]);
        rt::construct_array(&raw mut inputs as *mut InstructionOperand, rt::len(&raw const inputs), |e_1| {
            *e_1 = InstructionOperand::new()
        });
        let mut input_count: usize = 0;
        let mut outputs = rt::room!([InstructionOperand; 2]);
        rt::construct_array(&raw mut outputs as *mut InstructionOperand, rt::len(&raw const outputs), |e_2| {
            *e_2 = InstructionOperand::new()
        });
        let mut output_count: usize = 0;
        let mut opcode = if is_signed { ArchOpcode::X64ImulWide } else { ArchOpcode::X64UmulWide } as u32;
        let op = Operation::cast_const::<Word64MulWideOp>((*this).base.get(VAnyOrNone::from_op_index(node)));
        let lhs = Word64MulWideOp::left(op);
        let rhs = Word64MulWideOp::right(op);
        *(&raw mut inputs as *mut InstructionOperand).add({
            let v = input_count;
            input_count = v.wrapping_add(1);
            v
        }) = OperandGenerator::use_fixed(&raw mut g.base, lhs.base, RAX);
        let effect_level = Self::get_effect_level(this, node);
        if X64OperandGenerator::can_be_memory_operand(&raw mut g, opcode, node, rhs.base, effect_level) {
            // TODO(524854780): Fix unsafe splits at instruction start position, then
            // remove the UseUniqueRegister constraint here.
            let addressing_mode = X64OperandGenerator::get_effective_address_memory_operand(
                &raw mut g,
                rhs.base,
                &raw mut inputs as *mut InstructionOperand,
                &raw mut input_count,
                RegisterUseKind::UseUniqueRegister,
            );
            opcode |= BitFieldAddressingMode::encode_addressing_mode(addressing_mode);
        } else {
            // TODO(524854780): Fix unsafe splits at instruction start position, then
            // switch to {g.Use(rhs)} here.
            *(&raw mut inputs as *mut InstructionOperand).add({
                let v = input_count;
                input_count = v.wrapping_add(1);
                v
            }) = OperandGenerator::use_unique(&raw mut g.base, rhs.base);
        }
        let mut temps = rt::room!([InstructionOperand; 1]);
        rt::construct_array(&raw mut temps as *mut InstructionOperand, rt::len(&raw const temps), |e_5| {
            *e_5 = InstructionOperand::new()
        });
        let mut temp_count: usize = 0;
        let out_low = Self::find_projection(this, node, 0);
        *(&raw mut outputs as *mut InstructionOperand).add(output_count) = OperandGenerator::define_as_fixed(
            &raw mut g.base,
            if out_low.base.valid() { out_low.value() } else { node },
            RAX,
        );
        output_count = output_count.wrapping_add(1);
        let out_high = Self::find_projection(this, node, 1);
        if out_high.base.valid() && Self::is_used(this, out_high.value()) {
            *(&raw mut outputs as *mut InstructionOperand).add(output_count) =
                OperandGenerator::define_as_fixed(&raw mut g.base, out_high.value(), RDX);
            output_count = output_count.wrapping_add(1);
        } else {
            *(&raw mut temps as *mut InstructionOperand).add(temp_count) =
                OperandGenerator::temp_register_with_reg(&raw mut g.base, RDX);
            temp_count = temp_count.wrapping_add(1);
        }
        Self::emit_u32_usize(
            this,
            opcode,
            output_count,
            &raw mut outputs as *mut InstructionOperand,
            input_count,
            &raw mut inputs as *mut InstructionOperand,
            temp_count,
            &raw mut temps as *mut InstructionOperand,
        );
    }
}

pub unsafe fn visit_wide_add_sub(selector: *mut InstructionSelector, node: OpIndex, is_add: bool) {
    let mut g = X64OperandGenerator::new(selector);
    rt::local!(inputs, [InstructionOperand; 8]);
    rt::construct_array(inputs as *mut InstructionOperand, rt::len(inputs), |e_1| *e_1 = InstructionOperand::new());
    let mut input_count: usize = 0;
    let mut outputs = rt::room!([InstructionOperand; 2]);
    rt::construct_array(&raw mut outputs as *mut InstructionOperand, rt::len(&raw const outputs), |e_2| {
        *e_2 = InstructionOperand::new()
    });
    let mut output_count: usize = 0;
    let op = Operation::cast_const::<Word64AddSub128BinopOp>((*selector).base.get(VAnyOrNone::from_op_index(node)));
    let left_low = Word64AddSub128BinopOp::left_low(op);
    let left_high = Word64AddSub128BinopOp::left_high(op);
    let right_low = Word64AddSub128BinopOp::right_low(op);
    let right_high = Word64AddSub128BinopOp::right_high(op);
    // Note: we're about to shuffle the order of operands. The incoming IR node
    // has order a_low, a_high, b_low, b_high; to conveniently support the case
    // where we can fall back to a plain 64-bit operation because {out_high} is
    // unused, we define the codegen op to take its inputs in order a_low, b_low,
    // a_high, b_high.
    let mut opcode = if is_add { ArchOpcode::X64Add128 } else { ArchOpcode::X64Sub128 } as u32;
    let mut opcode_no_high = if is_add { ArchOpcode::X64Add } else { ArchOpcode::X64Sub } as u32;
    // a_low.
    *(inputs as *mut InstructionOperand).add({
        let v = input_count;
        input_count = v.wrapping_add(1);
        v
    }) = OperandGenerator::use_register(&raw mut g.base, left_low.base);
    // b_low.
    let b_low = right_low;
    let effect_level = InstructionSelector::get_effect_level(selector, node);
    if X64OperandGenerator::can_be_immediate(&raw mut g, b_low.base) {
        *(inputs as *mut InstructionOperand).add({
            let v = input_count;
            input_count = v.wrapping_add(1);
            v
        }) = OperandGenerator::use_immediate_op_index(&raw mut g.base, b_low.base);
    } else if X64OperandGenerator::can_be_memory_operand(&raw mut g, opcode, node, b_low.base, effect_level) {
        let addressing_mode = X64OperandGenerator::get_effective_address_memory_operand(
            &raw mut g,
            b_low.base,
            inputs as *mut InstructionOperand,
            &raw mut input_count,
            RegisterUseKind::UseRegister,
        );
        opcode |= BitFieldAddressingMode::encode_addressing_mode(addressing_mode);
        opcode_no_high |= BitFieldAddressingMode::encode_addressing_mode(addressing_mode);
    } else {
        *(inputs as *mut InstructionOperand).add({
            let v = input_count;
            input_count = v.wrapping_add(1);
            v
        }) = OperandGenerator::use_register(&raw mut g.base, b_low.base);
    }
    let out_low = OptionalV::<WordWithBits<64>>::from_index(InstructionSelector::find_projection(selector, node, 0));
    *(&raw mut outputs as *mut InstructionOperand).add(output_count) = OperandGenerator::define_same_as_first(
        &raw mut g.base,
        if out_low.base.base.valid() { out_low.value().base } else { node },
    );
    output_count = output_count.wrapping_add(1);
    let out_high = OptionalV::<WordWithBits<64>>::from_index(InstructionSelector::find_projection(selector, node, 1));
    if !out_high.base.base.valid() || !InstructionSelector::is_used(selector, out_high.value().base) {
        InstructionSelector::emit_u32_usize(
            selector,
            opcode_no_high,
            output_count,
            &raw mut outputs as *mut InstructionOperand,
            input_count,
            inputs as *mut InstructionOperand,
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
        return;
    }
    // a_high.
    let a_high_index = input_count as i32;
    *(inputs as *mut InstructionOperand).add({
        let v = input_count;
        input_count = v.wrapping_add(1);
        v
    }) = OperandGenerator::use_register(&raw mut g.base, left_high.base);
    // b_high.
    if X64OperandGenerator::can_be_immediate(&raw mut g, right_high.base) {
        *(inputs as *mut InstructionOperand).add({
            let v = input_count;
            input_count = v.wrapping_add(1);
            v
        }) = OperandGenerator::use_immediate_op_index(&raw mut g.base, right_high.base);
    } else if X64OperandGenerator::can_be_memory_operand(&raw mut g, opcode, node, right_high.base, effect_level) {
        let addressing_mode = X64OperandGenerator::get_effective_address_memory_operand(
            &raw mut g,
            right_high.base,
            inputs as *mut InstructionOperand,
            &raw mut input_count,
            RegisterUseKind::UseUniqueRegister,
        );
        opcode |=
            BitFieldI32_23_9::encode_i32::<{ BitFieldI32_23_9::MAX }, { BIT_FIELD_SHIFT_23 }>(addressing_mode as i32);
    } else {
        *(inputs as *mut InstructionOperand).add({
            let v = input_count;
            input_count = v.wrapping_add(1);
            v
        }) = OperandGenerator::use_unique_register(&raw mut g.base, right_high.base);
    }
    *(&raw mut outputs as *mut InstructionOperand).add(output_count) =
        OperandGenerator::define_same_as_input(&raw mut g.base, out_high.value().base, a_high_index);
    output_count = output_count.wrapping_add(1);
    InstructionSelector::emit_u32_usize(
        selector,
        opcode,
        output_count,
        &raw mut outputs as *mut InstructionOperand,
        input_count,
        inputs as *mut InstructionOperand,
        0,
        std::ptr::null_mut::<InstructionOperand>(),
    );
}

impl InstructionSelector {
    pub unsafe fn visit_uint64_add128(this: *mut Self, node: OpIndex) { visit_wide_add_sub(this, node, true); }

    pub unsafe fn visit_uint64_sub128(this: *mut Self, node: OpIndex) { visit_wide_add_sub(this, node, false); }

    pub unsafe fn visit_uint64_add3_with_carry(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        rt::local!(inputs, [InstructionOperand; 8]);
        rt::construct_array(inputs as *mut InstructionOperand, rt::len(inputs), |e_1| *e_1 = InstructionOperand::new());
        let mut input_count: usize = 0;
        let mut outputs = rt::room!([InstructionOperand; 2]);
        rt::construct_array(&raw mut outputs as *mut InstructionOperand, rt::len(&raw const outputs), |e_2| {
            *e_2 = InstructionOperand::new()
        });
        let mut output_count: usize = 0;
        let op = Operation::cast_const::<Word64Add3Op>((*this).base.get(VAnyOrNone::from_op_index(node)));
        let mut opcode = ArchOpcode::X64Add64_3 as u32;
        *(inputs as *mut InstructionOperand).add({
            let v = input_count;
            input_count = v.wrapping_add(1);
            v
        }) = OperandGenerator::use_register(&raw mut g.base, Word64Add3Op::first(op).base);
        let b = Word64Add3Op::second(op);
        let effect_level = Self::get_effect_level(this, node);
        if X64OperandGenerator::can_be_immediate(&raw mut g, b.base) {
            *(inputs as *mut InstructionOperand).add({
                let v = input_count;
                input_count = v.wrapping_add(1);
                v
            }) = OperandGenerator::use_immediate_op_index(&raw mut g.base, b.base);
        } else if X64OperandGenerator::can_be_memory_operand(&raw mut g, opcode, node, b.base, effect_level) {
            let addressing_mode = X64OperandGenerator::get_effective_address_memory_operand(
                &raw mut g,
                b.base,
                inputs as *mut InstructionOperand,
                &raw mut input_count,
                RegisterUseKind::UseUniqueRegister,
            );
            opcode |= BitFieldAddressingMode::encode_addressing_mode(addressing_mode);
        } else {
            *(inputs as *mut InstructionOperand).add({
                let v = input_count;
                input_count = v.wrapping_add(1);
                v
            }) = OperandGenerator::use_unique(&raw mut g.base, b.base);
        }
        *(inputs as *mut InstructionOperand).add({
            let v = input_count;
            input_count = v.wrapping_add(1);
            v
        }) = OperandGenerator::use_unique_register(&raw mut g.base, Word64Add3Op::third(op).base);
        let out_low = Self::find_projection(this, node, 0);
        *(&raw mut outputs as *mut InstructionOperand).add(output_count) = OperandGenerator::define_same_as_first(
            &raw mut g.base,
            if out_low.base.valid() { out_low.value() } else { node },
        );
        output_count = output_count.wrapping_add(1);
        let out_high = Self::find_projection(this, node, 1);
        if out_high.base.valid() && Self::is_used(this, out_high.value()) {
            *(&raw mut outputs as *mut InstructionOperand).add(output_count) =
                OperandGenerator::define_as_register(&raw mut g.base, out_high.value());
            output_count = output_count.wrapping_add(1);
        }
        Self::emit_u32_usize(
            this,
            opcode,
            output_count,
            &raw mut outputs as *mut InstructionOperand,
            input_count,
            inputs as *mut InstructionOperand,
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_int32_div(this: *mut Self, node: OpIndex) { visit_div(this, node, ArchOpcode::X64Idiv32); }

    pub unsafe fn visit_int64_div(this: *mut Self, node: OpIndex) { visit_div(this, node, ArchOpcode::X64Idiv); }

    pub unsafe fn visit_uint32_div(this: *mut Self, node: OpIndex) { visit_div(this, node, ArchOpcode::X64Udiv32); }

    pub unsafe fn visit_uint64_div(this: *mut Self, node: OpIndex) { visit_div(this, node, ArchOpcode::X64Udiv); }

    pub unsafe fn visit_int32_mod(this: *mut Self, node: OpIndex) { visit_mod(this, node, ArchOpcode::X64Idiv32); }

    pub unsafe fn visit_int64_mod(this: *mut Self, node: OpIndex) { visit_mod(this, node, ArchOpcode::X64Idiv); }

    pub unsafe fn visit_uint32_mod(this: *mut Self, node: OpIndex) { visit_mod(this, node, ArchOpcode::X64Udiv32); }

    pub unsafe fn visit_uint64_mod(this: *mut Self, node: OpIndex) { visit_mod(this, node, ArchOpcode::X64Udiv); }

    pub unsafe fn visit_uint32_mul_high(this: *mut Self, node: OpIndex) {
        visit_mul_high(this, node, ArchOpcode::X64UmulHigh32);
    }

    pub unsafe fn visit_uint64_mul_high(this: *mut Self, node: OpIndex) {
        // We only need half of the result, but the machine instruction is the same
        // as the wide (128 bit result) version.
        visit_mul_high(this, node, ArchOpcode::X64UmulWide);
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
    pub unsafe fn visit_try_truncate_float32_to_int64(this: *mut Self, node: OpIndex) {
        let op = (*this).base.cast::<TryChangeOp>(VAnyOrNone::from_op_index(node));
        let mut g = X64OperandGenerator::new(this);
        let mut inputs: [InstructionOperand; 1] =
            [OperandGenerator::use_register(&raw mut g.base, TryChangeOp::input(op).base)];
        let mut outputs = rt::room!([InstructionOperand; 2]);
        rt::construct_array(&raw mut outputs as *mut InstructionOperand, rt::len(&raw const outputs), |e_1| {
            *e_1 = InstructionOperand::new()
        });
        let mut temps = rt::room!([InstructionOperand; 1]);
        rt::construct_array(&raw mut temps as *mut InstructionOperand, rt::len(&raw const temps), |e_2| {
            *e_2 = InstructionOperand::new()
        });
        let mut output_count: usize = 0;
        let mut temp_count: usize = 0;
        *(&raw mut outputs as *mut InstructionOperand).add(output_count) =
            OperandGenerator::define_as_register(&raw mut g.base, node);
        output_count = output_count.wrapping_add(1);
        let success_output = Self::find_projection(this, node, 1);
        if success_output.base.valid() {
            *(&raw mut outputs as *mut InstructionOperand).add(output_count) =
                OperandGenerator::define_as_register(&raw mut g.base, success_output.value());
            output_count = output_count.wrapping_add(1);
            *(&raw mut temps as *mut InstructionOperand).add(temp_count) =
                OperandGenerator::temp_simd128_register(&raw mut g.base);
            temp_count = temp_count.wrapping_add(1);
        }
        Self::emit_u32_usize(
            this,
            ArchOpcode::SSEFloat32ToInt64 as u32,
            output_count,
            &raw mut outputs as *mut InstructionOperand,
            1,
            &raw mut inputs as *mut InstructionOperand,
            temp_count,
            &raw mut temps as *mut InstructionOperand,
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
    pub unsafe fn visit_try_truncate_float64_to_uint32(this: *mut Self, node: OpIndex) {
        let op = (*this).base.cast::<TryChangeOp>(VAnyOrNone::from_op_index(node));
        let mut g = X64OperandGenerator::new(this);
        let mut inputs: [InstructionOperand; 1] =
            [OperandGenerator::use_register(&raw mut g.base, TryChangeOp::input(op).base)];
        let mut outputs = rt::room!([InstructionOperand; 2]);
        rt::construct_array(&raw mut outputs as *mut InstructionOperand, rt::len(&raw const outputs), |e_1| {
            *e_1 = InstructionOperand::new()
        });
        let mut output_count: usize = 0;
        *(&raw mut outputs as *mut InstructionOperand).add(output_count) =
            OperandGenerator::define_as_register(&raw mut g.base, node);
        output_count = output_count.wrapping_add(1);
        let success_output = Self::find_projection(this, node, 1);
        if success_output.base.valid() {
            *(&raw mut outputs as *mut InstructionOperand).add(output_count) =
                OperandGenerator::define_as_register(&raw mut g.base, success_output.value());
            output_count = output_count.wrapping_add(1);
        }
        Self::emit_u32_usize(
            this,
            ArchOpcode::SSEFloat64ToUint32 as u32,
            output_count,
            &raw mut outputs as *mut InstructionOperand,
            1,
            &raw mut inputs as *mut InstructionOperand,
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_try_truncate_float32_to_uint64(this: *mut Self, node: OpIndex) {
        let op = (*this).base.cast::<TryChangeOp>(VAnyOrNone::from_op_index(node));
        let mut g = X64OperandGenerator::new(this);
        let mut inputs: [InstructionOperand; 1] =
            [OperandGenerator::use_register(&raw mut g.base, TryChangeOp::input(op).base)];
        let mut outputs = rt::room!([InstructionOperand; 2]);
        rt::construct_array(&raw mut outputs as *mut InstructionOperand, rt::len(&raw const outputs), |e_1| {
            *e_1 = InstructionOperand::new()
        });
        let mut output_count: usize = 0;
        *(&raw mut outputs as *mut InstructionOperand).add(output_count) =
            OperandGenerator::define_as_register(&raw mut g.base, node);
        output_count = output_count.wrapping_add(1);
        let success_output = Self::find_projection(this, node, 1);
        if success_output.base.valid() {
            *(&raw mut outputs as *mut InstructionOperand).add(output_count) =
                OperandGenerator::define_as_register(&raw mut g.base, success_output.value());
            output_count = output_count.wrapping_add(1);
        }
        Self::emit_u32_usize(
            this,
            ArchOpcode::SSEFloat32ToUint64 as u32,
            output_count,
            &raw mut outputs as *mut InstructionOperand,
            1,
            &raw mut inputs as *mut InstructionOperand,
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_try_truncate_float64_to_uint64(this: *mut Self, node: OpIndex) {
        let op = (*this).base.cast::<TryChangeOp>(VAnyOrNone::from_op_index(node));
        let mut g = X64OperandGenerator::new(this);
        let mut inputs: [InstructionOperand; 1] =
            [OperandGenerator::use_register(&raw mut g.base, TryChangeOp::input(op).base)];
        let mut outputs = rt::room!([InstructionOperand; 2]);
        rt::construct_array(&raw mut outputs as *mut InstructionOperand, rt::len(&raw const outputs), |e_1| {
            *e_1 = InstructionOperand::new()
        });
        let mut output_count: usize = 0;
        *(&raw mut outputs as *mut InstructionOperand).add(output_count) =
            OperandGenerator::define_as_register(&raw mut g.base, node);
        output_count = output_count.wrapping_add(1);
        let success_output = Self::find_projection(this, node, 1);
        if success_output.base.valid() {
            *(&raw mut outputs as *mut InstructionOperand).add(output_count) =
                OperandGenerator::define_as_register(&raw mut g.base, success_output.value());
            output_count = output_count.wrapping_add(1);
        }
        Self::emit_u32_usize(
            this,
            ArchOpcode::SSEFloat64ToUint64 as u32,
            output_count,
            &raw mut outputs as *mut InstructionOperand,
            1,
            &raw mut inputs as *mut InstructionOperand,
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_try_truncate_float64_to_int64(this: *mut Self, node: OpIndex) {
        let op = (*this).base.cast::<TryChangeOp>(VAnyOrNone::from_op_index(node));
        let mut g = X64OperandGenerator::new(this);
        let mut inputs: [InstructionOperand; 1] =
            [OperandGenerator::use_register(&raw mut g.base, TryChangeOp::input(op).base)];
        let mut outputs = rt::room!([InstructionOperand; 2]);
        rt::construct_array(&raw mut outputs as *mut InstructionOperand, rt::len(&raw const outputs), |e_1| {
            *e_1 = InstructionOperand::new()
        });
        let mut temps = rt::room!([InstructionOperand; 1]);
        rt::construct_array(&raw mut temps as *mut InstructionOperand, rt::len(&raw const temps), |e_2| {
            *e_2 = InstructionOperand::new()
        });
        let mut output_count: usize = 0;
        let mut temp_count: usize = 0;
        *(&raw mut outputs as *mut InstructionOperand).add(output_count) =
            OperandGenerator::define_as_register(&raw mut g.base, node);
        output_count = output_count.wrapping_add(1);
        let success_output = Self::find_projection(this, node, 1);
        if success_output.base.valid() {
            *(&raw mut outputs as *mut InstructionOperand).add(output_count) =
                OperandGenerator::define_as_register(&raw mut g.base, success_output.value());
            output_count = output_count.wrapping_add(1);
            *(&raw mut temps as *mut InstructionOperand).add(temp_count) =
                OperandGenerator::temp_simd128_register(&raw mut g.base);
            temp_count = temp_count.wrapping_add(1);
        }
        Self::emit_u32_usize(
            this,
            ArchOpcode::SSEFloat64ToInt64 as u32,
            output_count,
            &raw mut outputs as *mut InstructionOperand,
            1,
            &raw mut inputs as *mut InstructionOperand,
            temp_count,
            &raw mut temps as *mut InstructionOperand,
        );
    }

    pub unsafe fn visit_try_truncate_float64_to_int32(this: *mut Self, node: OpIndex) {
        let op = (*this).base.cast::<TryChangeOp>(VAnyOrNone::from_op_index(node));
        let mut g = X64OperandGenerator::new(this);
        let mut inputs: [InstructionOperand; 1] =
            [OperandGenerator::use_register(&raw mut g.base, TryChangeOp::input(op).base)];
        let mut outputs = rt::room!([InstructionOperand; 2]);
        rt::construct_array(&raw mut outputs as *mut InstructionOperand, rt::len(&raw const outputs), |e_1| {
            *e_1 = InstructionOperand::new()
        });
        let mut temps = rt::room!([InstructionOperand; 1]);
        rt::construct_array(&raw mut temps as *mut InstructionOperand, rt::len(&raw const temps), |e_2| {
            *e_2 = InstructionOperand::new()
        });
        let mut output_count: usize = 0;
        let mut temp_count: usize = 0;
        *(&raw mut outputs as *mut InstructionOperand).add(output_count) =
            OperandGenerator::define_as_register(&raw mut g.base, node);
        output_count = output_count.wrapping_add(1);
        let success_output = Self::find_projection(this, node, 1);
        if success_output.base.valid() {
            *(&raw mut outputs as *mut InstructionOperand).add(output_count) =
                OperandGenerator::define_as_register(&raw mut g.base, success_output.value());
            output_count = output_count.wrapping_add(1);
            *(&raw mut temps as *mut InstructionOperand).add(temp_count) =
                OperandGenerator::temp_simd128_register(&raw mut g.base);
            temp_count = temp_count.wrapping_add(1);
        }
        Self::emit_u32_usize(
            this,
            ArchOpcode::SSEFloat64ToInt32 as u32,
            output_count,
            &raw mut outputs as *mut InstructionOperand,
            1,
            &raw mut inputs as *mut InstructionOperand,
            temp_count,
            &raw mut temps as *mut InstructionOperand,
        );
    }

    pub unsafe fn visit_change_int32_to_int64(this: *mut Self, node: OpIndex) {
        let op = (*this).base.cast::<ChangeOp>(VAnyOrNone::from_op_index(node));
        let mut g = X64OperandGenerator::new(this);
        let value = ChangeOp::input::<UntaggedUnion<UntaggedUnionWord32, UntaggedUnionFloat32>>(op);
        if Self::is_load_or_load_immutable(this, value.base) && Self::can_cover(this, node, value.base) {
            let load_rep = LoadView::loaded_rep(&Self::load_view(this, value.base));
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
            let mut outputs: [InstructionOperand; 1] = [OperandGenerator::define_as_register(&raw mut g.base, node)];
            let mut input_count: usize = 0;
            let mut inputs = rt::room!([InstructionOperand; 3]);
            rt::construct_array(&raw mut inputs as *mut InstructionOperand, rt::len(&raw const inputs), |e_1| {
                *e_1 = InstructionOperand::new()
            });
            let mode = X64OperandGenerator::get_effective_address_memory_operand(
                &raw mut g,
                value.base,
                &raw mut inputs as *mut InstructionOperand,
                &raw mut input_count,
                RegisterUseKind::UseRegister,
            );
            opcode |= BitFieldAddressingMode::encode_addressing_mode(mode);
            Self::emit_u32_usize(
                this,
                opcode,
                1,
                &raw mut outputs as *mut InstructionOperand,
                input_count,
                &raw mut inputs as *mut InstructionOperand,
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand(
                this,
                ArchOpcode::X64Movsxlq as u32,
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_(&raw mut g.base, value.base),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn zero_extends_word32_to_word64_no_phis(this: *mut Self, node: OpIndex) -> bool {
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        match (*op).opcode {
            Opcode::WordBinop => {
                let binop = Operation::cast_const::<WordBinopOp>(op);
                if ne((*binop).rep.base.base, WordRepresentation::word32().base.base) {
                    return false;
                }
                true
            }
            Opcode::Shift => {
                let shift = Operation::cast_const::<ShiftOp>(op);
                if ne((*shift).rep.base.base, WordRepresentation::word32().base.base) {
                    return false;
                }
                true
            }
            Opcode::Comparison => {
                let comparison = Operation::cast_const::<ComparisonOp>(op);
                eq((*comparison).rep.base, RegisterRepresentation::word32().base)
            }
            Opcode::Projection => {
                let projection = Operation::cast_const::<ProjectionOp>(op);
                let binop = Operation::try_cast::<
                    OverflowCheckedBinopOp,
                    { OperationT::<OverflowCheckedBinopOp>::OPCODE as u8 },
                >((*this).base.get(VAnyOrNone::from_v_any(ProjectionOp::input(projection))));
                if !binop.is_null() {
                    return eq((*binop).rep.base.base, RegisterRepresentation::word32().base);
                }
                false
            }
            Opcode::Load => {
                let load = Operation::cast_const::<LoadOp>(op);
                // The movzxbl/movsxbl/movzxwl/movsxwl/movl operations implicitly
                // zero-extend to 64-bit on x64, so the zero-extension is a no-op.
                match (*load).loaded_rep.to_machine_type().representation() {
                    MachineRepresentation::Word8 | MachineRepresentation::Word16 | MachineRepresentation::Word32 => {
                        return true;
                    }
                    _ => {}
                }
                false
            }
            Opcode::Constant => {
                let mut g = X64OperandGenerator::new(this);
                // Constants are loaded with movl or movq, or xorl for zero; see
                // CodeGenerator::assemble_move. So any non-negative constant that fits
                // in a 32-bit signed integer is zero-extended to 64 bits.
                if X64OperandGenerator::can_be_immediate(&raw mut g, node) {
                    return X64OperandGenerator::get_immediate_integer_value(&raw mut g, node) >= 0;
                }
                false
            }
            Opcode::Change => {
                (*this).base.is_op_mask_t::<{ OP_MASK_T_MASK_18446744069414584575 }, { OpMaskT281526516318284::VALUE }>(
                    VAnyOrNone::from_op_index(node),
                )
            }
            _ => false,
        }
    }

    pub unsafe fn visit_change_uint32_to_uint64(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.cast::<ChangeOp>(VAnyOrNone::from_op_index(node));
        let value = ChangeOp::input::<UntaggedUnion<UntaggedUnionWord32, UntaggedUnionFloat32>>(op).base;
        if Self::zero_extends_word32_to_word64(this, value, 0) {
            // These 32-bit operations implicitly zero-extend to 64-bit on x64, so the
            // zero-extension is a no-op.
            Self::emit_identity(this, node);
            return;
        }
        Self::emit_u32_instruction_operand(
            this,
            ArchOpcode::X64Movl as u32,
            OperandGenerator::define_as_register(&raw mut g.base, node),
            OperandGenerator::use_(&raw mut g.base, value),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }
}

pub unsafe fn visit_ro(selector: *mut InstructionSelector, node: OpIndex, opcode: u32) {
    let mut g = X64OperandGenerator::new(selector);
    let op = (*selector).base.get(VAnyOrNone::from_op_index(node));
    InstructionSelector::emit_u32_instruction_operand(
        selector,
        opcode,
        OperandGenerator::define_as_register(&raw mut g.base, node),
        OperandGenerator::use_(&raw mut g.base, Operation::input(op, 0)),
        0,
        std::ptr::null_mut::<InstructionOperand>(),
    );
}

pub unsafe fn visit_rr(selector: *mut InstructionSelector, node: OpIndex, opcode: u32) {
    let mut g = X64OperandGenerator::new(selector);
    let op = (*selector).base.get(VAnyOrNone::from_op_index(node));
    InstructionSelector::emit_u32_instruction_operand(
        selector,
        opcode,
        OperandGenerator::define_as_register(&raw mut g.base, node),
        OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
        0,
        std::ptr::null_mut::<InstructionOperand>(),
    );
}

pub unsafe fn visit_rro(selector: *mut InstructionSelector, node: OpIndex, opcode: u32) {
    let mut g = X64OperandGenerator::new(selector);
    let op = (*selector).base.get(VAnyOrNone::from_op_index(node));
    InstructionSelector::emit_u32_instruction_operand_instruction_operand(
        selector,
        opcode,
        OperandGenerator::define_same_as_first(&raw mut g.base, node),
        OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
        OperandGenerator::use_(&raw mut g.base, Operation::input(op, 1)),
        0,
        std::ptr::null_mut::<InstructionOperand>(),
    );
}

pub unsafe fn visit_float_binop(
    selector: *mut InstructionSelector,
    node: OpIndex,
    mut avx_opcode: u32,
    mut sse_opcode: u32,
) {
    let mut g = X64OperandGenerator::new(selector);
    let op = (*selector).base.cast::<FloatBinopOp>(VAnyOrNone::from_op_index(node));
    let mut left = FloatBinopOp::left(op);
    let mut right = FloatBinopOp::right(op);
    rt::local!(inputs, [InstructionOperand; 8]);
    rt::construct_array(inputs as *mut InstructionOperand, rt::len(inputs), |e_1| *e_1 = InstructionOperand::new());
    let mut input_count: usize = 0;
    let mut outputs = rt::room!([InstructionOperand; 1]);
    rt::construct_array(&raw mut outputs as *mut InstructionOperand, rt::len(&raw const outputs), |e_2| {
        *e_2 = InstructionOperand::new()
    });
    let mut output_count: usize = 0;
    let mut trapping_load = OpIndex::new();
    if left.base.eq(right.base) {
        // If both inputs refer to the same operand, enforce allocating a register
        // for both of them to ensure that we don't end up generating code like
        // this:
        //
        //   movss rax, [rbp-0x10]
        //   addss rax, [rbp-0x10]
        //   jo label
        let input = OperandGenerator::use_register(&raw mut g.base, left.base);
        let v = input_count;
        input_count = v.wrapping_add(1);
        *(inputs as *mut InstructionOperand).add(v) = input;
        let v_2 = input_count;
        input_count = v_2.wrapping_add(1);
        *(inputs as *mut InstructionOperand).add(v_2) = input;
    } else {
        let effect_level = InstructionSelector::get_effect_level(selector, node);
        if InstructionSelector::is_commutative(selector, node)
            && (g.can_be_better_left_operand(right.base)
                || X64OperandGenerator::can_be_memory_operand(&raw mut g, avx_opcode, node, left.base, effect_level))
            && (!g.can_be_better_left_operand(left.base)
                || !X64OperandGenerator::can_be_memory_operand(&raw mut g, avx_opcode, node, right.base, effect_level))
        {
            swap_ref::<V<UntaggedUnionFloat32>>(&raw mut left, &raw mut right);
        }
        if X64OperandGenerator::can_be_memory_operand(&raw mut g, avx_opcode, node, right.base, effect_level) {
            *(inputs as *mut InstructionOperand).add({
                let v = input_count;
                input_count = v.wrapping_add(1);
                v
            }) = OperandGenerator::use_register(&raw mut g.base, left.base);
            let addressing_mode = X64OperandGenerator::get_effective_address_memory_operand(
                &raw mut g,
                right.base,
                inputs as *mut InstructionOperand,
                &raw mut input_count,
                RegisterUseKind::UseRegister,
            );
            avx_opcode |= BitFieldAddressingMode::encode_addressing_mode(addressing_mode);
            sse_opcode |= BitFieldAddressingMode::encode_addressing_mode(addressing_mode);
            if InstructionSelector::is_trapping_load(selector, right.base)
                && InstructionSelector::can_cover_trapping_load(selector, node, right.base)
            {
                // In {can_be_memory_operand} we have already checked that
                // can_cover(node, right) succeeds, which means that there is no
                // instruction with Effects required_when_unused or
                // produces.control_flow between right and node, and that the node has
                // no other uses. Therefore, we can record the fact that 'right' was
                // embedded in 'node' and we can later delete the Load instruction.
                InstructionSelector::mark_as_trapping_instruction(selector, node);
                avx_opcode |=
                    BitFieldMemoryAccessMode::encode_memory_access_mode(MemoryAccessMode::MemoryAccessTrapping);
                sse_opcode |=
                    BitFieldMemoryAccessMode::encode_memory_access_mode(MemoryAccessMode::MemoryAccessTrapping);
                InstructionSelector::set_trapping_load_to_remove(selector, right.base);
                trapping_load = right.base;
            }
        } else {
            *(inputs as *mut InstructionOperand).add({
                let v = input_count;
                input_count = v.wrapping_add(1);
                v
            }) = OperandGenerator::use_register(&raw mut g.base, left.base);
            *(inputs as *mut InstructionOperand).add({
                let v = input_count;
                input_count = v.wrapping_add(1);
                v
            }) = OperandGenerator::use_(&raw mut g.base, right.base);
        }
    }
    let code: u32 = if InstructionSelector::is_supported(selector, CpuFeature::AVX) { avx_opcode } else { sse_opcode };
    *(&raw mut outputs as *mut InstructionOperand).add(output_count) =
        if InstructionSelector::is_supported(selector, CpuFeature::AVX) {
            OperandGenerator::define_as_register(&raw mut g.base, node)
        } else {
            OperandGenerator::define_same_as_first(&raw mut g.base, node)
        };
    output_count = output_count.wrapping_add(1);
    let instr = InstructionSelector::emit_u32_usize(
        selector,
        code,
        output_count,
        &raw mut outputs as *mut InstructionOperand,
        input_count,
        inputs as *mut InstructionOperand,
        0,
        std::ptr::null_mut::<InstructionOperand>(),
    );
    if trapping_load.valid() {
        InstructionSelector::update_source_position(selector, instr, trapping_load);
    }
}

pub unsafe fn visit_float_unop(selector: *mut InstructionSelector, node: OpIndex, input: OpIndex, opcode: u32) {
    let mut g = X64OperandGenerator::new(selector);
    let dst: InstructionOperand = if InstructionSelector::is_supported(selector, CpuFeature::AVX) {
        OperandGenerator::define_as_register(&raw mut g.base, node)
    } else {
        OperandGenerator::define_same_as_first(&raw mut g.base, node)
    };
    InstructionSelector::emit_u32_instruction_operand(
        selector,
        opcode,
        dst,
        OperandGenerator::use_register(&raw mut g.base, input),
        0,
        std::ptr::null_mut::<InstructionOperand>(),
    );
}

impl InstructionSelector {
    pub unsafe fn visit_bitcast_float32_to_int32(this: *mut Self, node: OpIndex) {
        visit_ro(this, node, ArchOpcode::X64BitcastFI as u32);
    }

    pub unsafe fn visit_bitcast_float64_to_int64(this: *mut Self, node: OpIndex) {
        visit_ro(this, node, ArchOpcode::X64BitcastDL as u32);
    }

    pub unsafe fn visit_bitcast_int32_to_float32(this: *mut Self, node: OpIndex) {
        visit_ro(this, node, ArchOpcode::X64BitcastIF as u32);
    }

    pub unsafe fn visit_bitcast_int64_to_float64(this: *mut Self, node: OpIndex) {
        visit_ro(this, node, ArchOpcode::X64BitcastLD as u32);
    }

    pub unsafe fn visit_change_float32_to_float64(this: *mut Self, node: OpIndex) {
        visit_ro(this, node, ArchOpcode::SSEFloat32ToFloat64 as u32);
    }

    pub unsafe fn visit_change_float64_to_int32(this: *mut Self, node: OpIndex) {
        visit_ro(this, node, ArchOpcode::SSEFloat64ToInt32 as u32);
    }

    pub unsafe fn visit_change_float64_to_int64(this: *mut Self, node: OpIndex) {
        visit_ro(this, node, ArchOpcode::SSEFloat64ToInt64 as u32);
    }

    pub unsafe fn visit_change_float64_to_uint32(this: *mut Self, node: OpIndex) {
        visit_ro(
            this,
            node,
            ArchOpcode::SSEFloat64ToUint32 as u32
                | BitFieldI32_23_9::encode_i32::<{ BitFieldI32_23_9::MAX }, { BIT_FIELD_SHIFT_23 }>(1),
        );
    }

    pub unsafe fn visit_change_float64_to_uint64(this: *mut Self, node: OpIndex) {
        visit_ro(this, node, ArchOpcode::SSEFloat64ToUint64 as u32);
    }

    pub unsafe fn visit_change_int32_to_float64(this: *mut Self, node: OpIndex) {
        visit_ro(this, node, ArchOpcode::SSEInt32ToFloat64 as u32);
    }

    pub unsafe fn visit_change_int64_to_float64(this: *mut Self, node: OpIndex) {
        visit_ro(this, node, ArchOpcode::SSEInt64ToFloat64 as u32);
    }

    pub unsafe fn visit_change_uint32_to_float64(this: *mut Self, node: OpIndex) {
        visit_ro(this, node, ArchOpcode::SSEUint32ToFloat64 as u32);
    }

    pub unsafe fn visit_float32_sqrt(this: *mut Self, node: OpIndex) {
        visit_ro(this, node, ArchOpcode::SSEFloat32Sqrt as u32);
    }

    pub unsafe fn visit_float64_extract_high_word32(this: *mut Self, node: OpIndex) {
        visit_ro(this, node, ArchOpcode::SSEFloat64ExtractHighWord32 as u32);
    }

    pub unsafe fn visit_float64_extract_low_word32(this: *mut Self, node: OpIndex) {
        visit_ro(this, node, ArchOpcode::SSEFloat64ExtractLowWord32 as u32);
    }

    pub unsafe fn visit_float64_sqrt(this: *mut Self, node: OpIndex) {
        visit_ro(this, node, ArchOpcode::SSEFloat64Sqrt as u32);
    }

    pub unsafe fn visit_round_float64_to_int32(this: *mut Self, node: OpIndex) {
        visit_ro(this, node, ArchOpcode::SSEFloat64ToInt32 as u32);
    }

    pub unsafe fn visit_round_int32_to_float32(this: *mut Self, node: OpIndex) {
        visit_ro(this, node, ArchOpcode::SSEInt32ToFloat32 as u32);
    }

    pub unsafe fn visit_round_int64_to_float32(this: *mut Self, node: OpIndex) {
        visit_ro(this, node, ArchOpcode::SSEInt64ToFloat32 as u32);
    }

    pub unsafe fn visit_round_int64_to_float64(this: *mut Self, node: OpIndex) {
        visit_ro(this, node, ArchOpcode::SSEInt64ToFloat64 as u32);
    }

    pub unsafe fn visit_round_uint32_to_float32(this: *mut Self, node: OpIndex) {
        visit_ro(this, node, ArchOpcode::SSEUint32ToFloat32 as u32);
    }

    pub unsafe fn visit_round_uint64_to_float32(this: *mut Self, node: OpIndex) {
        visit_ro(this, node, ArchOpcode::SSEUint64ToFloat32 as u32);
    }

    pub unsafe fn visit_round_uint64_to_float64(this: *mut Self, node: OpIndex) {
        visit_ro(this, node, ArchOpcode::SSEUint64ToFloat64 as u32);
    }

    pub unsafe fn visit_sign_extend_word16_to_int32(this: *mut Self, node: OpIndex) {
        visit_ro(this, node, ArchOpcode::X64Movsxwl as u32);
    }

    pub unsafe fn visit_sign_extend_word16_to_int64(this: *mut Self, node: OpIndex) {
        visit_ro(this, node, ArchOpcode::X64Movsxwq as u32);
    }

    pub unsafe fn visit_sign_extend_word8_to_int32(this: *mut Self, node: OpIndex) {
        visit_ro(this, node, ArchOpcode::X64Movsxbl as u32);
    }

    pub unsafe fn visit_sign_extend_word8_to_int64(this: *mut Self, node: OpIndex) {
        visit_ro(this, node, ArchOpcode::X64Movsxbq as u32);
    }

    pub unsafe fn visit_truncate_float32_to_int32(this: *mut Self, node: OpIndex) {
        visit_ro(this, node, ArchOpcode::SSEFloat32ToInt32 as u32);
    }

    pub unsafe fn visit_truncate_float32_to_uint32(this: *mut Self, node: OpIndex) {
        visit_ro(this, node, ArchOpcode::SSEFloat32ToUint32 as u32);
    }

    pub unsafe fn visit_truncate_float64_to_float32(this: *mut Self, node: OpIndex) {
        visit_ro(this, node, ArchOpcode::SSEFloat64ToFloat32 as u32);
    }

    pub unsafe fn visit_truncate_float64_to_int64(this: *mut Self, node: OpIndex) {
        visit_ro(this, node, ArchOpcode::SSEFloat64ToInt64 as u32);
    }

    pub unsafe fn visit_word32_clz(this: *mut Self, node: OpIndex) {
        visit_ro(this, node, ArchOpcode::X64Lzcnt32 as u32);
    }

    pub unsafe fn visit_word32_ctz(this: *mut Self, node: OpIndex) {
        visit_ro(this, node, ArchOpcode::X64Tzcnt32 as u32);
    }

    pub unsafe fn visit_word32_popcnt(this: *mut Self, node: OpIndex) {
        visit_ro(this, node, ArchOpcode::X64Popcnt32 as u32);
    }

    pub unsafe fn visit_word64_clz(this: *mut Self, node: OpIndex) {
        visit_ro(this, node, ArchOpcode::X64Lzcnt as u32);
    }

    pub unsafe fn visit_word64_ctz(this: *mut Self, node: OpIndex) {
        visit_ro(this, node, ArchOpcode::X64Tzcnt as u32);
    }

    pub unsafe fn visit_word64_popcnt(this: *mut Self, node: OpIndex) {
        visit_ro(this, node, ArchOpcode::X64Popcnt as u32);
    }

    pub unsafe fn visit_f16x8_ceil(this: *mut Self, node: OpIndex) {
        visit_rr(
            this,
            node,
            ArchOpcode::X64F16x8Round as u32
                | BitFieldI32_23_9::encode_i32::<{ BitFieldI32_23_9::MAX }, { BIT_FIELD_SHIFT_23 }>(
                    RoundingMode::RoundUp as i32,
                ),
        );
    }

    pub unsafe fn visit_f16x8_floor(this: *mut Self, node: OpIndex) {
        visit_rr(
            this,
            node,
            ArchOpcode::X64F16x8Round as u32
                | BitFieldI32_23_9::encode_i32::<{ BitFieldI32_23_9::MAX }, { BIT_FIELD_SHIFT_23 }>(
                    RoundingMode::RoundDown as i32,
                ),
        );
    }

    pub unsafe fn visit_f16x8_nearest_int(this: *mut Self, node: OpIndex) {
        visit_rr(
            this,
            node,
            ArchOpcode::X64F16x8Round as u32
                | BitFieldI32_23_9::encode_i32::<{ BitFieldI32_23_9::MAX }, { BIT_FIELD_SHIFT_23 }>(
                    RoundingMode::RoundToNearest as i32,
                ),
        );
    }

    pub unsafe fn visit_f16x8_trunc(this: *mut Self, node: OpIndex) {
        visit_rr(
            this,
            node,
            ArchOpcode::X64F16x8Round as u32
                | BitFieldI32_23_9::encode_i32::<{ BitFieldI32_23_9::MAX }, { BIT_FIELD_SHIFT_23 }>(
                    RoundingMode::RoundToZero as i32,
                ),
        );
    }

    pub unsafe fn visit_f32x4_ceil(this: *mut Self, node: OpIndex) {
        visit_rr(
            this,
            node,
            ArchOpcode::X64F32x4Round as u32
                | BitFieldI32_23_9::encode_i32::<{ BitFieldI32_23_9::MAX }, { BIT_FIELD_SHIFT_23 }>(
                    RoundingMode::RoundUp as i32,
                ),
        );
    }

    pub unsafe fn visit_f32x4_floor(this: *mut Self, node: OpIndex) {
        visit_rr(
            this,
            node,
            ArchOpcode::X64F32x4Round as u32
                | BitFieldI32_23_9::encode_i32::<{ BitFieldI32_23_9::MAX }, { BIT_FIELD_SHIFT_23 }>(
                    RoundingMode::RoundDown as i32,
                ),
        );
    }

    pub unsafe fn visit_f32x4_nearest_int(this: *mut Self, node: OpIndex) {
        visit_rr(
            this,
            node,
            ArchOpcode::X64F32x4Round as u32
                | BitFieldI32_23_9::encode_i32::<{ BitFieldI32_23_9::MAX }, { BIT_FIELD_SHIFT_23 }>(
                    RoundingMode::RoundToNearest as i32,
                ),
        );
    }

    pub unsafe fn visit_f32x4_trunc(this: *mut Self, node: OpIndex) {
        visit_rr(
            this,
            node,
            ArchOpcode::X64F32x4Round as u32
                | BitFieldI32_23_9::encode_i32::<{ BitFieldI32_23_9::MAX }, { BIT_FIELD_SHIFT_23 }>(
                    RoundingMode::RoundToZero as i32,
                ),
        );
    }

    pub unsafe fn visit_f32x8_ceil(this: *mut Self, node: OpIndex) {
        visit_rr(
            this,
            node,
            ArchOpcode::X64F32x8Round as u32
                | BitFieldI32_23_9::encode_i32::<{ BitFieldI32_23_9::MAX }, { BIT_FIELD_SHIFT_23 }>(
                    RoundingMode::RoundUp as i32,
                ),
        );
    }

    pub unsafe fn visit_f32x8_floor(this: *mut Self, node: OpIndex) {
        visit_rr(
            this,
            node,
            ArchOpcode::X64F32x8Round as u32
                | BitFieldI32_23_9::encode_i32::<{ BitFieldI32_23_9::MAX }, { BIT_FIELD_SHIFT_23 }>(
                    RoundingMode::RoundDown as i32,
                ),
        );
    }

    pub unsafe fn visit_f32x8_nearest_int(this: *mut Self, node: OpIndex) {
        visit_rr(
            this,
            node,
            ArchOpcode::X64F32x8Round as u32
                | BitFieldI32_23_9::encode_i32::<{ BitFieldI32_23_9::MAX }, { BIT_FIELD_SHIFT_23 }>(
                    RoundingMode::RoundToNearest as i32,
                ),
        );
    }

    pub unsafe fn visit_f32x8_trunc(this: *mut Self, node: OpIndex) {
        visit_rr(
            this,
            node,
            ArchOpcode::X64F32x8Round as u32
                | BitFieldI32_23_9::encode_i32::<{ BitFieldI32_23_9::MAX }, { BIT_FIELD_SHIFT_23 }>(
                    RoundingMode::RoundToZero as i32,
                ),
        );
    }

    pub unsafe fn visit_f64x2_ceil(this: *mut Self, node: OpIndex) {
        visit_rr(
            this,
            node,
            ArchOpcode::X64F64x2Round as u32
                | BitFieldI32_23_9::encode_i32::<{ BitFieldI32_23_9::MAX }, { BIT_FIELD_SHIFT_23 }>(
                    RoundingMode::RoundUp as i32,
                ),
        );
    }

    pub unsafe fn visit_f64x2_floor(this: *mut Self, node: OpIndex) {
        visit_rr(
            this,
            node,
            ArchOpcode::X64F64x2Round as u32
                | BitFieldI32_23_9::encode_i32::<{ BitFieldI32_23_9::MAX }, { BIT_FIELD_SHIFT_23 }>(
                    RoundingMode::RoundDown as i32,
                ),
        );
    }

    pub unsafe fn visit_f64x2_nearest_int(this: *mut Self, node: OpIndex) {
        visit_rr(
            this,
            node,
            ArchOpcode::X64F64x2Round as u32
                | BitFieldI32_23_9::encode_i32::<{ BitFieldI32_23_9::MAX }, { BIT_FIELD_SHIFT_23 }>(
                    RoundingMode::RoundToNearest as i32,
                ),
        );
    }

    pub unsafe fn visit_f64x2_trunc(this: *mut Self, node: OpIndex) {
        visit_rr(
            this,
            node,
            ArchOpcode::X64F64x2Round as u32
                | BitFieldI32_23_9::encode_i32::<{ BitFieldI32_23_9::MAX }, { BIT_FIELD_SHIFT_23 }>(
                    RoundingMode::RoundToZero as i32,
                ),
        );
    }

    pub unsafe fn visit_float32_round_down(this: *mut Self, node: OpIndex) {
        visit_rr(
            this,
            node,
            ArchOpcode::SSEFloat32Round as u32
                | BitFieldI32_23_9::encode_i32::<{ BitFieldI32_23_9::MAX }, { BIT_FIELD_SHIFT_23 }>(
                    RoundingMode::RoundDown as i32,
                ),
        );
    }

    pub unsafe fn visit_float32_round_ties_even(this: *mut Self, node: OpIndex) {
        visit_rr(
            this,
            node,
            ArchOpcode::SSEFloat32Round as u32
                | BitFieldI32_23_9::encode_i32::<{ BitFieldI32_23_9::MAX }, { BIT_FIELD_SHIFT_23 }>(
                    RoundingMode::RoundToNearest as i32,
                ),
        );
    }

    pub unsafe fn visit_float32_round_truncate(this: *mut Self, node: OpIndex) {
        visit_rr(
            this,
            node,
            ArchOpcode::SSEFloat32Round as u32
                | BitFieldI32_23_9::encode_i32::<{ BitFieldI32_23_9::MAX }, { BIT_FIELD_SHIFT_23 }>(
                    RoundingMode::RoundToZero as i32,
                ),
        );
    }

    pub unsafe fn visit_float32_round_up(this: *mut Self, node: OpIndex) {
        visit_rr(
            this,
            node,
            ArchOpcode::SSEFloat32Round as u32
                | BitFieldI32_23_9::encode_i32::<{ BitFieldI32_23_9::MAX }, { BIT_FIELD_SHIFT_23 }>(
                    RoundingMode::RoundUp as i32,
                ),
        );
    }

    pub unsafe fn visit_float64_round_down(this: *mut Self, node: OpIndex) {
        visit_rr(
            this,
            node,
            ArchOpcode::SSEFloat64Round as u32
                | BitFieldI32_23_9::encode_i32::<{ BitFieldI32_23_9::MAX }, { BIT_FIELD_SHIFT_23 }>(
                    RoundingMode::RoundDown as i32,
                ),
        );
    }

    pub unsafe fn visit_float64_round_ties_even(this: *mut Self, node: OpIndex) {
        visit_rr(
            this,
            node,
            ArchOpcode::SSEFloat64Round as u32
                | BitFieldI32_23_9::encode_i32::<{ BitFieldI32_23_9::MAX }, { BIT_FIELD_SHIFT_23 }>(
                    RoundingMode::RoundToNearest as i32,
                ),
        );
    }

    pub unsafe fn visit_float64_round_truncate(this: *mut Self, node: OpIndex) {
        visit_rr(
            this,
            node,
            ArchOpcode::SSEFloat64Round as u32
                | BitFieldI32_23_9::encode_i32::<{ BitFieldI32_23_9::MAX }, { BIT_FIELD_SHIFT_23 }>(
                    RoundingMode::RoundToZero as i32,
                ),
        );
    }

    pub unsafe fn visit_float64_round_up(this: *mut Self, node: OpIndex) {
        visit_rr(
            this,
            node,
            ArchOpcode::SSEFloat64Round as u32
                | BitFieldI32_23_9::encode_i32::<{ BitFieldI32_23_9::MAX }, { BIT_FIELD_SHIFT_23 }>(
                    RoundingMode::RoundUp as i32,
                ),
        );
    }

    pub unsafe fn visit_sign_extend_word32_to_int64(this: *mut Self, node: OpIndex) {
        visit_rr(this, node, ArchOpcode::X64Movsxlq as u32);
    }

    pub unsafe fn visit_truncate_float64_to_uint32(this: *mut Self, node: OpIndex) {
        visit_rr(
            this,
            node,
            ArchOpcode::SSEFloat64ToUint32 as u32
                | BitFieldI32_23_9::encode_i32::<{ BitFieldI32_23_9::MAX }, { BIT_FIELD_SHIFT_23 }>(0),
        );
    }

    pub unsafe fn visit_truncate_float64_to_word32(this: *mut Self, node: OpIndex) {
        visit_rr(this, node, ArchOpcode::ArchTruncateDoubleToI as u32);
    }

    pub unsafe fn visit_truncate_float64_to_float16_raw_bits(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.cast::<ChangeOp>(VAnyOrNone::from_op_index(node));
        let mut temps: [InstructionOperand; 2] =
            [OperandGenerator::temp_double_register(&raw mut g.base), OperandGenerator::temp_register(&raw mut g.base)];
        Self::emit_u32_instruction_operand(
            this,
            ArchOpcode::SSEFloat64ToFloat16RawBits as u32,
            OperandGenerator::define_as_register(&raw mut g.base, node),
            OperandGenerator::use_unique_register(
                &raw mut g.base,
                ChangeOp::input::<UntaggedUnion<UntaggedUnionWord32, UntaggedUnionFloat32>>(op).base,
            ),
            arraysize!(temps),
            &raw mut temps as *mut InstructionOperand,
        );
    }

    pub unsafe fn visit_change_float16_raw_bits_to_float64(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.cast::<ChangeOp>(VAnyOrNone::from_op_index(node));
        let mut temps: [InstructionOperand; 1] = [OperandGenerator::temp_double_register(&raw mut g.base)];
        Self::emit_u32_instruction_operand(
            this,
            ArchOpcode::SSEFloat16RawBitsToFloat64 as u32,
            OperandGenerator::define_as_register(&raw mut g.base, node),
            OperandGenerator::use_register(
                &raw mut g.base,
                ChangeOp::input::<UntaggedUnion<UntaggedUnionWord32, UntaggedUnionFloat32>>(op).base,
            ),
            arraysize!(temps),
            &raw mut temps as *mut InstructionOperand,
        );
    }

    pub unsafe fn visit_truncate_int64_to_int32(this: *mut Self, node: OpIndex) {
        // We rely on the fact that TruncateInt64ToInt32 zero extends the
        // value (see zero_extends_word32_to_word64). So all code paths here
        // have to satisfy that condition.
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.cast::<ChangeOp>(VAnyOrNone::from_op_index(node));
        let mut value = ChangeOp::input::<UntaggedUnion<UntaggedUnionWord32, UntaggedUnionFloat32>>(op).base;
        let value_op = (*this).base.try_cast_op_mask_t::<TaggedBitcastOp, { OP_MASK_T_MASK_72057589742960895 }, { OpMaskT285881613156431::VALUE }>(VAnyOrNone::from_op_index(value));
        let can_cover: bool;
        if !value_op.is_null() {
            can_cover =
                Self::can_cover(this, node, value) && Self::can_cover(this, node, TaggedBitcastOp::input(value_op));
            value = TaggedBitcastOp::input(value_op);
        } else {
            can_cover = Self::can_cover(this, node, value);
        }
        if can_cover {
            let value_op = (*this).base.get(VAnyOrNone::from_op_index(value));
            let mut shift = Operation::try_cast_op_mask_t::<
                ShiftOp,
                { OP_MASK_T_MASK_281470681743615 },
                { OpMaskT1103806595146::VALUE },
            >(value_op);
            if !shift.is_null()
                || !({
                    shift = Operation::try_cast_op_mask_t::<
                        ShiftOp,
                        { OP_MASK_T_MASK_281470681743615 },
                        { OpMaskT1108101562442::VALUE },
                    >(value_op);
                    shift
                })
                .is_null()
            {
                if (*this).base.match_integral_word32_constant_u32(
                    V::<Any>::from_v_word32_word_with_bits(ShiftOp::right(shift)),
                    32,
                ) {
                    if Self::can_cover(this, value, ShiftOp::left::<UntaggedUnionWord32>(shift).base)
                        && try_emit_load_for_load_word64_and_shift_right(this, value, ArchOpcode::X64Movl as u32)
                    {
                        // We just defined and emitted a 32-bit Load for {value} (the upper
                        // 32 bits only since it was getting shifted by 32 bits to the right
                        // afterwards); we now define {node} as a rename of {value} without
                        // needing to do a truncation.
                        Self::emit_identity(this, node);
                        return;
                    }
                    Self::emit_u32_instruction_operand_instruction_operand(
                        this,
                        ArchOpcode::X64Shr as u32,
                        OperandGenerator::define_same_as_first(&raw mut g.base, node),
                        OperandGenerator::use_register(
                            &raw mut g.base,
                            ShiftOp::left::<UntaggedUnionWord32>(shift).base,
                        ),
                        OperandGenerator::temp_immediate(&raw mut g.base, 32),
                        0,
                        std::ptr::null_mut::<InstructionOperand>(),
                    );
                    return;
                }
            }
        }
        Self::emit_u32_instruction_operand(
            this,
            ArchOpcode::X64Movl as u32,
            OperandGenerator::define_as_register(&raw mut g.base, node),
            OperandGenerator::use_(&raw mut g.base, value),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_float32_add(this: *mut Self, node: OpIndex) {
        visit_float_binop(this, node, ArchOpcode::AVXFloat32Add as u32, ArchOpcode::SSEFloat32Add as u32);
    }

    pub unsafe fn visit_float32_sub(this: *mut Self, node: OpIndex) {
        visit_float_binop(this, node, ArchOpcode::AVXFloat32Sub as u32, ArchOpcode::SSEFloat32Sub as u32);
    }

    pub unsafe fn visit_float32_mul(this: *mut Self, node: OpIndex) {
        visit_float_binop(this, node, ArchOpcode::AVXFloat32Mul as u32, ArchOpcode::SSEFloat32Mul as u32);
    }

    pub unsafe fn visit_float32_div(this: *mut Self, node: OpIndex) {
        visit_float_binop(this, node, ArchOpcode::AVXFloat32Div as u32, ArchOpcode::SSEFloat32Div as u32);
    }

    pub unsafe fn visit_float32_abs(this: *mut Self, node: OpIndex) {
        let op = (*this).base.cast::<FloatUnaryOp>(VAnyOrNone::from_op_index(node));
        visit_float_unop(this, node, FloatUnaryOp::input(op).base, ArchOpcode::X64Float32Abs as u32);
    }

    pub unsafe fn visit_float32_max(this: *mut Self, node: OpIndex) {
        visit_rro(this, node, ArchOpcode::SSEFloat32Max as u32);
    }

    pub unsafe fn visit_float32_min(this: *mut Self, node: OpIndex) {
        visit_rro(this, node, ArchOpcode::SSEFloat32Min as u32);
    }

    pub unsafe fn visit_float64_add(this: *mut Self, node: OpIndex) {
        visit_float_binop(this, node, ArchOpcode::AVXFloat64Add as u32, ArchOpcode::SSEFloat64Add as u32);
    }

    pub unsafe fn visit_float64_sub(this: *mut Self, node: OpIndex) {
        visit_float_binop(this, node, ArchOpcode::AVXFloat64Sub as u32, ArchOpcode::SSEFloat64Sub as u32);
    }

    pub unsafe fn visit_float64_mul(this: *mut Self, node: OpIndex) {
        visit_float_binop(this, node, ArchOpcode::AVXFloat64Mul as u32, ArchOpcode::SSEFloat64Mul as u32);
    }

    pub unsafe fn visit_float64_div(this: *mut Self, node: OpIndex) {
        visit_float_binop(this, node, ArchOpcode::AVXFloat64Div as u32, ArchOpcode::SSEFloat64Div as u32);
    }

    pub unsafe fn visit_float64_mod(this: *mut Self, node: OpIndex) {
        let op = (*this).base.cast::<FloatBinopOp>(VAnyOrNone::from_op_index(node));
        let mut g = X64OperandGenerator::new(this);
        let mut temps: [InstructionOperand; 1] = [OperandGenerator::temp_register_with_reg(&raw mut g.base, RAX)];
        Self::emit_u32_instruction_operand_instruction_operand(
            this,
            ArchOpcode::SSEFloat64Mod as u32,
            OperandGenerator::define_same_as_first(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, FloatBinopOp::left(op).base),
            OperandGenerator::use_register(&raw mut g.base, FloatBinopOp::right(op).base),
            1,
            &raw mut temps as *mut InstructionOperand,
        );
    }

    pub unsafe fn visit_float64_max(this: *mut Self, node: OpIndex) {
        visit_rro(this, node, ArchOpcode::SSEFloat64Max as u32);
    }

    pub unsafe fn visit_float64_min(this: *mut Self, node: OpIndex) {
        visit_rro(this, node, ArchOpcode::SSEFloat64Min as u32);
    }

    pub unsafe fn visit_float64_abs(this: *mut Self, node: OpIndex) {
        let op = (*this).base.cast::<FloatUnaryOp>(VAnyOrNone::from_op_index(node));
        visit_float_unop(this, node, FloatUnaryOp::input(op).base, ArchOpcode::X64Float64Abs as u32);
    }

    pub unsafe fn visit_float64_round_ties_away(this: *mut Self, node: OpIndex) { unreachable!() }

    pub unsafe fn visit_float32_neg(this: *mut Self, node: OpIndex) {
        let op = (*this).base.cast::<FloatUnaryOp>(VAnyOrNone::from_op_index(node));
        visit_float_unop(this, node, FloatUnaryOp::input(op).base, ArchOpcode::X64Float32Neg as u32);
    }

    pub unsafe fn visit_float64_neg(this: *mut Self, node: OpIndex) {
        let op = (*this).base.cast::<FloatUnaryOp>(VAnyOrNone::from_op_index(node));
        visit_float_unop(this, node, FloatUnaryOp::input(op).base, ArchOpcode::X64Float64Neg as u32);
    }

    /// Visit the node and generate code for IEEE 754 functions.
    pub unsafe fn visit_float64_ieee754_binop(this: *mut Self, node: OpIndex, opcode: u32) {
        let op = (*this).base.cast::<FloatBinopOp>(VAnyOrNone::from_op_index(node));
        let mut g = X64OperandGenerator::new(this);
        Instruction::mark_as_call(Self::emit_u32_instruction_operand_instruction_operand(
            this,
            opcode,
            OperandGenerator::define_as_fixed_xmm_register(&raw mut g.base, node, XMM0),
            OperandGenerator::use_fixed_xmm_register(&raw mut g.base, FloatBinopOp::left(op).base, XMM0),
            OperandGenerator::use_fixed_xmm_register(&raw mut g.base, FloatBinopOp::right(op).base, XMM1),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        ));
    }

    pub unsafe fn visit_float64_ieee754_unop(this: *mut Self, node: OpIndex, opcode: u32) {
        let op = (*this).base.cast::<FloatUnaryOp>(VAnyOrNone::from_op_index(node));
        let mut g = X64OperandGenerator::new(this);
        Instruction::mark_as_call(Self::emit_u32_instruction_operand(
            this,
            opcode,
            OperandGenerator::define_as_fixed_xmm_register(&raw mut g.base, node, XMM0),
            OperandGenerator::use_fixed_xmm_register(&raw mut g.base, FloatUnaryOp::input(op).base, XMM0),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        ));
    }

    /// Moving floating-point param from GP param register to FPR to participate in
    /// subsequent operations, whether call_c_function or normal floating-point
    /// operations.
    pub unsafe fn emit_move_param_to_fpr(this: *mut Self, node: OpIndex, index: i32) {}

    pub unsafe fn emit_decompress_tagged_param(this: *mut Self, node: OpIndex, mut temp_op: InstructionOperand) {
        let mut g = X64OperandGenerator::new(this);
        let mut result_op = OperandGenerator::define_as_register(&raw mut g.base, node);
        let opcode = if eq(
            (*(*this).base.cast::<ParameterOp>(VAnyOrNone::from_op_index(node))).rep.base,
            RegisterRepresentation::compressed().base,
        ) {
            ArchOpcode::X64Movl
        } else {
            ArchOpcode::X64MovqDecompressTagged
        } as u32;
        Self::emit_u32_usize(
            this,
            opcode,
            1,
            &raw mut result_op,
            1,
            &raw mut temp_op,
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    /// In LOONG64, calling convention uses free GP param register to pass
    /// floating-point arguments when no FP param register is available. But
    /// gap does not support moving from FPR to GPR, so we add emit_move_fpr_to_param
    /// to complete movement.
    pub unsafe fn emit_move_fpr_to_param(this: *mut Self, op: *mut InstructionOperand, location: LinkageLocation) {}

    pub unsafe fn emit_prepare_arguments(
        this: *mut Self,
        arguments: *mut ZoneVector<PushParameter>,
        call_descriptor: *const CallDescriptor,
        node: OpIndex,
    ) {
        let mut g = X64OperandGenerator::new(this);
        // Prepare for C function call.
        if CallDescriptor::is_c_function_call(call_descriptor) {
            Self::emit_u32_usize(
                this,
                ArchOpcode::ArchPrepareCallCFunction as u32
                    | BitFieldI32_23_9::encode_i32::<{ BitFieldI32_23_9::MAX }, { BIT_FIELD_SHIFT_23 }>(
                        CallDescriptor::parameter_count(call_descriptor) as i32,
                    ),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
            // Poke any stack arguments.
            let mut n: usize = 0;
            while n < ZoneVector::<PushParameter>::size(arguments) {
                let input = *ZoneVector::<PushParameter>::index(arguments, n);
                if input.node.valid() {
                    let slot = n as i32;
                    let value: InstructionOperand = if X64OperandGenerator::can_be_immediate(&raw mut g, input.node) {
                        OperandGenerator::use_immediate_op_index(&raw mut g.base, input.node)
                    } else {
                        OperandGenerator::use_register(&raw mut g.base, input.node)
                    };
                    Self::emit_u32_instruction_operand(
                        this,
                        ArchOpcode::X64Poke as u32
                            | BitFieldI32_23_9::encode_i32::<{ BitFieldI32_23_9::MAX }, { BIT_FIELD_SHIFT_23 }>(slot),
                        OperandGenerator::no_output(&raw mut g.base),
                        value,
                        0,
                        std::ptr::null_mut::<InstructionOperand>(),
                    );
                }
                n += 1;
            }
        } else {
            // Push any stack arguments.
            let effect_level = Self::get_effect_level(this, node);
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
            let stack_slot_count = ZoneVector::<PushParameter>::size(arguments) as i32;
            if should_pad_arguments(stack_slot_count) {
                Self::emit_u32_instruction_operand_instruction_operand(
                    this,
                    ArchOpcode::X64Push as u32,
                    OperandGenerator::no_output(&raw mut g.base),
                    OperandGenerator::use_immediate(&raw mut g.base, SYSTEM_POINTER_SIZE),
                    OperandGenerator::use_immediate(&raw mut g.base, 0),
                    0,
                    std::ptr::null_mut::<InstructionOperand>(),
                );
            }
            let mut stack_decrement: i32 = 0;
            let range = reversed::<
                *mut ZoneVector<PushParameter>,
                reverse_iterator<*mut PushParameter>,
                ZoneVector<PushParameter>,
            >(arguments);
            let mut begin = range.begin();
            let end = range.end();
            while ne_ptr::<PushParameter>(begin, end) {
                'next: {
                    let input = *begin.deref();
                    stack_decrement = stack_decrement.wrapping_add(SYSTEM_POINTER_SIZE);
                    // Skip holes in the param array. These represent both extra slots for
                    // multi-slot values and padding slots for alignment.
                    if !input.node.valid() {
                        break 'next;
                    }
                    let decrement = OperandGenerator::use_immediate(&raw mut g.base, stack_decrement);
                    stack_decrement = 0;
                    if X64OperandGenerator::can_be_immediate(&raw mut g, input.node) {
                        Self::emit_u32_instruction_operand_instruction_operand(
                            this,
                            ArchOpcode::X64Push as u32,
                            OperandGenerator::no_output(&raw mut g.base),
                            decrement,
                            OperandGenerator::use_immediate_op_index(&raw mut g.base, input.node),
                            0,
                            std::ptr::null_mut::<InstructionOperand>(),
                        );
                    } else if Self::is_supported(this, CpuFeature::INTEL_ATOM)
                        || InstructionSequence::is_fp(
                            Self::sequence(this),
                            Self::get_virtual_register(this, input.node),
                        )
                    {
                        // TODO(titzer): X64Push cannot handle stack->stack double moves
                        // because there is no way to encode fixed double slots.
                        Self::emit_u32_instruction_operand_instruction_operand(
                            this,
                            ArchOpcode::X64Push as u32,
                            OperandGenerator::no_output(&raw mut g.base),
                            decrement,
                            OperandGenerator::use_register(&raw mut g.base, input.node),
                            0,
                            std::ptr::null_mut::<InstructionOperand>(),
                        );
                    } else if X64OperandGenerator::can_be_memory_operand(
                        &raw mut g,
                        ArchOpcode::X64Push as u32,
                        node,
                        input.node,
                        effect_level,
                    ) {
                        let mut outputs = rt::room!([InstructionOperand; 1]);
                        rt::construct_array(
                            &raw mut outputs as *mut InstructionOperand,
                            rt::len(&raw const outputs),
                            |e_1| *e_1 = InstructionOperand::new(),
                        );
                        rt::local!(inputs, [InstructionOperand; 5]);
                        rt::construct_array(inputs as *mut InstructionOperand, rt::len(inputs), |e_2| {
                            *e_2 = InstructionOperand::new()
                        });
                        let mut input_count: usize = 0;
                        let v = input_count;
                        input_count = v.wrapping_add(1);
                        *(inputs as *mut InstructionOperand).add(v) = decrement;
                        let mode = X64OperandGenerator::get_effective_address_memory_operand(
                            &raw mut g,
                            input.node,
                            inputs as *mut InstructionOperand,
                            &raw mut input_count,
                            RegisterUseKind::UseRegister,
                        );
                        let opcode = ArchOpcode::X64Push as u32 | BitFieldAddressingMode::encode_addressing_mode(mode);
                        Self::emit_u32_usize(
                            this,
                            opcode,
                            0,
                            &raw mut outputs as *mut InstructionOperand,
                            input_count,
                            inputs as *mut InstructionOperand,
                            0,
                            std::ptr::null_mut::<InstructionOperand>(),
                        );
                    } else {
                        Self::emit_u32_instruction_operand_instruction_operand(
                            this,
                            ArchOpcode::X64Push as u32,
                            OperandGenerator::no_output(&raw mut g.base),
                            decrement,
                            OperandGenerator::use_any(&raw mut g.base, input.node),
                            0,
                            std::ptr::null_mut::<InstructionOperand>(),
                        );
                    }
                }
                reverse_iterator::<*mut PushParameter>::inc_3(&raw mut begin);
            }
        }
    }

    pub unsafe fn emit_prepare_results(
        this: *mut Self,
        results: *mut ZoneVector<PushParameter>,
        call_descriptor: *const CallDescriptor,
        node: OpIndex,
    ) {
        let mut g = X64OperandGenerator::new(this);
        for mut output in
            rt::values(ZoneVector::<PushParameter>::begin(results), ZoneVector::<PushParameter>::end(results))
        {
            if !output.location.is_caller_frame_slot() {
                if !output.op.is_invalid() {
                    let mut result_op = OperandGenerator::define_as_register(&raw mut g.base, output.node);
                    let opcode = if output.needs_decompression {
                        ArchOpcode::X64MovqDecompressTagged
                    } else {
                        ArchOpcode::X64Movl
                    } as u32;
                    Self::emit_u32_usize(
                        this,
                        opcode,
                        1,
                        &raw mut result_op,
                        1,
                        &raw mut output.op,
                        0,
                        std::ptr::null_mut::<InstructionOperand>(),
                    );
                }
                continue;
            }
            // Skip any alignment holes in nodes.
            if output.node.valid() {
                if output.location.get_type().op_eq(MachineType::Float32()) {
                    Self::mark_as_float32(this, output.node);
                } else if output.location.get_type().op_eq(MachineType::Float64()) {
                    Self::mark_as_float64(this, output.node);
                } else if output.location.get_type().op_eq(MachineType::Simd128()) {
                    Self::mark_as_simd128(this, output.node);
                }
                let offset = CallDescriptor::get_offset_to_returns(call_descriptor);
                let reverse_slot = output.location.get_location().wrapping_neg().wrapping_sub(offset);
                let mut slot = OperandGenerator::use_immediate(&raw mut g.base, reverse_slot);
                if CallDescriptor::is_any_wasm_function_call(call_descriptor)
                    && output.location.get_type().op_eq(MachineType::AnyTagged())
                    && Self::is_really_used(this, output.node)
                {
                    let mut temp = OperandGenerator::temp_register(&raw mut g.base);
                    Self::mark_as_representation_machine_representation(
                        this,
                        MachineRepresentation::Tagged,
                        &raw const temp,
                    );
                    Self::emit_u32_usize(
                        this,
                        ArchOpcode::X64Peek as u32,
                        1,
                        &raw mut temp,
                        1,
                        &raw mut slot,
                        0,
                        std::ptr::null_mut::<InstructionOperand>(),
                    );
                    let mut result = OperandGenerator::define_as_register(&raw mut g.base, output.node);
                    let opcode = if output.needs_decompression {
                        ArchOpcode::X64MovqDecompressTagged
                    } else {
                        ArchOpcode::X64Movl
                    } as u32;
                    Self::emit_u32_usize(
                        this,
                        opcode,
                        1,
                        &raw mut result,
                        1,
                        &raw mut temp,
                        0,
                        std::ptr::null_mut::<InstructionOperand>(),
                    );
                    continue;
                }
                let mut result = OperandGenerator::define_as_register(&raw mut g.base, output.node);
                Self::emit_u32_usize(
                    this,
                    ArchOpcode::X64Peek as u32,
                    1,
                    &raw mut result,
                    1,
                    &raw mut slot,
                    0,
                    std::ptr::null_mut::<InstructionOperand>(),
                );
            }
        }
    }

    pub unsafe fn is_tail_call_address_immediate(this: *mut Self) -> bool { true }
}

pub unsafe fn visit_compare_with_memory_operand(
    selector: *mut InstructionSelector,
    mut opcode: u32,
    left: OpIndex,
    right: InstructionOperand,
    cont: *mut FlagsContinuation,
) {
    let mut g = X64OperandGenerator::new(selector);
    let mut input_count: usize = 0;
    rt::local!(inputs, [InstructionOperand; 6]);
    rt::construct_array(inputs as *mut InstructionOperand, rt::len(inputs), |e_1| *e_1 = InstructionOperand::new());
    let addressing_mode = X64OperandGenerator::get_effective_address_memory_operand(
        &raw mut g,
        left,
        inputs as *mut InstructionOperand,
        &raw mut input_count,
        RegisterUseKind::UseRegister,
    );
    opcode |= BitFieldAddressingMode::encode_addressing_mode(addressing_mode);
    let v = input_count;
    input_count = v.wrapping_add(1);
    *(inputs as *mut InstructionOperand).add(v) = right;
    if FlagsContinuation::is_select(cont) {
        if opcode == FlagsCondition::UnorderedEqual as u32 {
            FlagsContinuation::negate(cont);
            *(inputs as *mut InstructionOperand).add({
                let v_2 = input_count;
                input_count = v_2.wrapping_add(1);
                v_2
            }) = OperandGenerator::use_register(&raw mut g.base, FlagsContinuation::true_value(cont));
            *(inputs as *mut InstructionOperand).add({
                let v_2 = input_count;
                input_count = v_2.wrapping_add(1);
                v_2
            }) = OperandGenerator::use_(&raw mut g.base, FlagsContinuation::false_value(cont));
        } else {
            *(inputs as *mut InstructionOperand).add({
                let v_2 = input_count;
                input_count = v_2.wrapping_add(1);
                v_2
            }) = OperandGenerator::use_register(&raw mut g.base, FlagsContinuation::false_value(cont));
            *(inputs as *mut InstructionOperand).add({
                let v_2 = input_count;
                input_count = v_2.wrapping_add(1);
                v_2
            }) = OperandGenerator::use_(&raw mut g.base, FlagsContinuation::true_value(cont));
        }
    }
    InstructionSelector::emit_with_continuation_usize(
        selector,
        opcode,
        0,
        std::ptr::null_mut::<InstructionOperand>(),
        input_count,
        inputs as *mut InstructionOperand,
        cont,
    );
}

/// Shared routine for multiple compare operations.
pub unsafe fn visit_compare(
    selector: *mut InstructionSelector,
    opcode: u32,
    left: InstructionOperand,
    right: InstructionOperand,
    cont: *mut FlagsContinuation,
) {
    if FlagsContinuation::is_select(cont) {
        let mut g = X64OperandGenerator::new(selector);
        let mut inputs: [InstructionOperand; 4] = [left, right, InstructionOperand::new(), InstructionOperand::new()];
        if matches!(FlagsContinuation::condition(cont), FlagsCondition::UnorderedEqual) {
            FlagsContinuation::negate(cont);
            inputs[2] = OperandGenerator::use_register(&raw mut g.base, FlagsContinuation::true_value(cont));
            inputs[3] = OperandGenerator::use_(&raw mut g.base, FlagsContinuation::false_value(cont));
        } else {
            inputs[2] = OperandGenerator::use_register(&raw mut g.base, FlagsContinuation::false_value(cont));
            inputs[3] = OperandGenerator::use_(&raw mut g.base, FlagsContinuation::true_value(cont));
        }
        InstructionSelector::emit_with_continuation_usize(
            selector,
            opcode,
            0,
            std::ptr::null_mut::<InstructionOperand>(),
            4,
            &raw mut inputs as *mut InstructionOperand,
            cont,
        );
        return;
    }
    InstructionSelector::emit_with_continuation_instruction_operand_instruction_operand(
        selector, opcode, left, right, cont,
    );
}

/// Shared routine for multiple compare operations.
pub unsafe fn visit_compare_op_index(
    selector: *mut InstructionSelector,
    opcode: u32,
    mut left: OpIndex,
    mut right: OpIndex,
    cont: *mut FlagsContinuation,
    commutative: bool,
) {
    let mut g = X64OperandGenerator::new(selector);
    if commutative && g.can_be_better_left_operand(right) {
        swap_ref::<OpIndex>(&raw mut left, &raw mut right);
    }
    visit_compare(
        selector,
        opcode,
        OperandGenerator::use_register(&raw mut g.base, left),
        OperandGenerator::use_(&raw mut g.base, right),
        cont,
    );
}

pub unsafe fn machine_type_for_narrow(
    selector: *mut InstructionSelector,
    node: OpIndex,
    hint_node: OpIndex,
) -> MachineType {
    if InstructionSelector::is_load_or_load_immutable(selector, hint_node) {
        let hint = LoadView::loaded_rep(&InstructionSelector::load_view(selector, hint_node));
        let mut constant: isize = 0;
        if (*selector).base.match_signed_integral_constant(V::<Any>::from_op_index(node), &raw mut constant) {
            if hint.op_eq(MachineType::Int8()) {
                if constant >= i8::MIN as isize && constant <= i8::MAX as isize {
                    return hint;
                }
            } else if hint.op_eq(MachineType::Uint8()) {
                if constant >= u8::MIN as isize && constant <= u8::MAX as isize {
                    return hint;
                }
            } else if hint.op_eq(MachineType::Int16()) {
                if constant >= i16::MIN as isize && constant <= i16::MAX as isize {
                    return hint;
                }
            } else if hint.op_eq(MachineType::Uint16()) {
                if constant >= u16::MIN as isize && constant <= u16::MAX as isize {
                    return hint;
                }
            } else if hint.op_eq(MachineType::Int32()) {
                if constant >= i32::MIN as isize && constant <= i32::MAX as isize {
                    return hint;
                }
            } else if hint.op_eq(MachineType::Uint32()) {
                if constant >= u32::MIN as isize && constant <= u32::MAX as isize {
                    return hint;
                }
            }
        }
    }
    if InstructionSelector::is_load_or_load_immutable(selector, node) {
        return LoadView::loaded_rep(&InstructionSelector::load_view(selector, node));
    }
    MachineType::None_()
}

pub unsafe fn is_int_constant(selector: *mut InstructionSelector, node: OpIndex) -> bool {
    let constant = Operation::try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(
        (*selector).base.get(VAnyOrNone::from_op_index(node)),
    );
    if !constant.is_null() {
        return matches!((*constant).kind, ConstantOpKind::Word32 | ConstantOpKind::Word64);
    }
    false
}

pub unsafe fn is_word_and(selector: *mut InstructionSelector, node: OpIndex) -> bool {
    let binop = Operation::try_cast::<WordBinopOp, { OperationT::<WordBinopOp>::OPCODE as u8 }>(
        (*selector).base.get(VAnyOrNone::from_op_index(node)),
    );
    if !binop.is_null() {
        return matches!((*binop).kind, WordBinopOpKind::BitwiseAnd);
    }
    false
}

/// The result of WordAnd with a positive interger constant in X64 is known to
/// be sign(zero)-extended. Comparing this result with another positive interger
/// constant can have narrowed operand.
pub unsafe fn machine_type_for_narrow_word_and(
    selector: *mut InstructionSelector,
    and_node: OpIndex,
    constant_node: OpIndex,
) -> MachineType {
    let op = (*selector).base.cast::<WordBinopOp>(VAnyOrNone::from_op_index(and_node));
    let and_left = WordBinopOp::left(op);
    let and_right = WordBinopOp::right(op);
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
        (*selector)
            .base
            .match_signed_integral_constant(V::<Any>::from_op_index(and_constant_node), &raw mut and_constant);
        (*selector).base.match_signed_integral_constant(V::<Any>::from_op_index(constant_node), &raw mut cmp_constant);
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
    selector: *mut InstructionSelector,
    opcode: u32,
    left: OpIndex,
    right: OpIndex,
    cont: *mut FlagsContinuation,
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
    if left_type.op_eq(right_type) {
        match left_type.representation() {
            MachineRepresentation::Bit | MachineRepresentation::Word8 => {
                if opcode == ArchOpcode::X64Test as u32 || opcode == ArchOpcode::X64Test32 as u32 {
                    return ArchOpcode::X64Test8 as u32;
                }
                if opcode == ArchOpcode::X64Cmp as u32 || opcode == ArchOpcode::X64Cmp32 as u32 {
                    if matches!(left_type.semantic(), MachineSemantic::Uint32) {
                        FlagsContinuation::overwrite_unsigned_if_signed(cont);
                    } else {
                        let _cmp = cmp_eq_impl_machine_semantic(MachineSemantic::Int32, left_type.semantic());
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
                        FlagsContinuation::overwrite_unsigned_if_signed(cont);
                    } else {
                        let _cmp = cmp_eq_impl_machine_semantic(MachineSemantic::Int32, left_type.semantic());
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
    selector: *mut InstructionSelector,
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
    let op = (*selector).base.cast::<WordBinopOp>(VAnyOrNone::from_op_index(and_node));
    let and_left = WordBinopOp::left(op);
    let and_right = WordBinopOp::right(op);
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
        (*selector)
            .base
            .match_signed_integral_constant(V::<Any>::from_op_index(and_constant_node), &raw mut and_constant);
        if and_constant == mask {
            return and_other_node;
        }
    }
    and_node
}

/// Shared routine for multiple word compare operations.
pub unsafe fn visit_word_compare(
    selector: *mut InstructionSelector,
    node: OpIndex,
    mut opcode: u32,
    cont: *mut FlagsContinuation,
) {
    let mut g = X64OperandGenerator::new(selector);
    let op = (*selector).base.get(VAnyOrNone::from_op_index(node));
    let mut left = Operation::input(op, 0);
    let mut right = Operation::input(op, 1);
    // The 32-bit comparisons automatically truncate Word64
    // values to Word32 range, no need to do that explicitly.
    if opcode == ArchOpcode::X64Cmp32 as u32 || opcode == ArchOpcode::X64Test32 as u32 {
        let mut left64 = V::<WordWithBits<64>>::new();
        if OperationMatcher::match_truncate_word64_to_word32(
            selector as *const OperationMatcher,
            V::<Any>::from_op_index(left),
            ValueMatchWord64::new(&raw mut left64),
        ) {
            left = left64.base;
        }
        let mut right64 = V::<WordWithBits<64>>::new();
        if OperationMatcher::match_truncate_word64_to_word32(
            selector as *const OperationMatcher,
            V::<Any>::from_op_index(right),
            ValueMatchWord64::new(&raw mut right64),
        ) {
            right = right64.base;
        }
    }
    opcode = try_narrow_opcode_size(selector, opcode, left, right, cont);
    // If one of the two inputs is an immediate, make sure it's on the right, or
    // if one of the two inputs is a memory operand, make sure it's on the left.
    let effect_level = InstructionSelector::get_effect_level_with_cont(selector, node, cont);
    if (!X64OperandGenerator::can_be_immediate(&raw mut g, right)
        && X64OperandGenerator::can_be_immediate(&raw mut g, left))
        || (X64OperandGenerator::can_be_memory_operand(&raw mut g, opcode, node, right, effect_level)
            && !X64OperandGenerator::can_be_memory_operand(&raw mut g, opcode, node, left, effect_level))
    {
        if !InstructionSelector::is_commutative(selector, node) {
            FlagsContinuation::commute(cont);
        }
        swap_ref::<OpIndex>(&raw mut left, &raw mut right);
    }
    if is_word_and(selector, left) {
        left = remove_unnecessary_word_and(selector, opcode, left);
    }
    // Match immediates on right side of comparison.
    if X64OperandGenerator::can_be_immediate(&raw mut g, right) {
        if X64OperandGenerator::can_be_memory_operand(&raw mut g, opcode, node, left, effect_level) {
            visit_compare_with_memory_operand(
                selector,
                opcode,
                left,
                OperandGenerator::use_immediate_op_index(&raw mut g.base, right),
                cont,
            );
            return;
        }
        visit_compare(
            selector,
            opcode,
            OperandGenerator::use_(&raw mut g.base, left),
            OperandGenerator::use_immediate_op_index(&raw mut g.base, right),
            cont,
        );
        return;
    }
    // Match memory operands on left side of comparison.
    if X64OperandGenerator::can_be_memory_operand(&raw mut g, opcode, node, left, effect_level) {
        visit_compare_with_memory_operand(
            selector,
            opcode,
            left,
            OperandGenerator::use_register(&raw mut g.base, right),
            cont,
        );
        return;
    }
    visit_compare_op_index(selector, opcode, left, right, cont, InstructionSelector::is_commutative(selector, node));
}

pub unsafe fn visit_word64_equal_impl(selector: *mut InstructionSelector, node: OpIndex, cont: *mut FlagsContinuation) {
    if !InstructionSelector::isolate(selector).is_null() {
        let mut g = X64OperandGenerator::new(selector);
        let roots_table = Isolate::roots_table(InstructionSelector::isolate(selector)) as *const RootsTable;
        let mut root_index = RootIndex::UndefinedValue;
        let equal = Operation::cast_const::<ComparisonOp>((*selector).base.get(VAnyOrNone::from_op_index(node)));
        let mut object = Handle::<HeapObject>::new();
        if eq((*equal).rep.base, RegisterRepresentation::tagged().base)
            && (*selector).base.match_heap_constant(ComparisonOp::right::<Any>(equal), &raw mut object)
        {
            if RootsTable::is_root_handle(roots_table, object, &raw mut root_index) {
                let opcode = ArchOpcode::X64Cmp as u32
                    | BitFieldAddressingMode::encode_addressing_mode(AddressingMode::Mode_Root);
                visit_compare(
                    selector,
                    opcode,
                    OperandGenerator::temp_immediate(
                        &raw mut g.base,
                        MacroAssemblerBase::root_register_offset_for_root_index(root_index),
                    ),
                    OperandGenerator::use_register(&raw mut g.base, ComparisonOp::left::<Any>(equal).base),
                    cont,
                );
                return;
            }
        }
    }
    visit_word_compare(selector, node, ArchOpcode::X64Cmp as u32, cont);
}

pub unsafe fn match_heap_object_equal(
    selector: *mut InstructionSelector,
    node: OpIndex,
    left: *mut OpIndex,
    right: *mut Handle<HeapObject>,
) -> bool {
    let equal = (*selector).base.cast::<ComparisonOp>(VAnyOrNone::from_op_index(node));
    if (*selector).base.match_heap_constant(ComparisonOp::right::<Any>(equal), right) {
        *left = ComparisonOp::left::<Any>(equal).base;
        return true;
    }
    false
}

pub unsafe fn visit_word32_equal_impl(selector: *mut InstructionSelector, node: OpIndex, cont: *mut FlagsContinuation) {
    if !InstructionSelector::isolate(selector).is_null() {
        let mut g = X64OperandGenerator::new(selector);
        let roots_table = Isolate::roots_table(InstructionSelector::isolate(selector)) as *const RootsTable;
        let mut root_index = RootIndex::UndefinedValue;
        let mut left = OpIndex::new();
        let mut right = Handle::<HeapObject>::new();
        // HeapConstants and CompressedHeapConstants can be treated the same when
        // using them as an input to a 32-bit comparison. Check whether either is
        // present.
        if match_heap_object_equal(selector, node, &raw mut left, &raw mut right) {
            if RootsTable::is_root_handle(roots_table, right, &raw mut root_index) {
                if RootsTable::is_read_only(root_index) {
                    visit_compare(
                        selector,
                        ArchOpcode::X64Cmp32 as u32,
                        OperandGenerator::use_register(&raw mut g.base, left),
                        OperandGenerator::temp_immediate(
                            &raw mut g.base,
                            MacroAssemblerBase::read_only_root_ptr_with_isolate(
                                root_index,
                                InstructionSelector::isolate(selector),
                            ) as i32,
                        ),
                        cont,
                    );
                    return;
                }
                let opcode = ArchOpcode::X64Cmp32 as u32
                    | BitFieldAddressingMode::encode_addressing_mode(AddressingMode::Mode_Root);
                visit_compare(
                    selector,
                    opcode,
                    OperandGenerator::temp_immediate(
                        &raw mut g.base,
                        MacroAssemblerBase::root_register_offset_for_root_index(root_index),
                    ),
                    OperandGenerator::use_register(&raw mut g.base, left),
                    cont,
                );
                return;
            }
        }
    }
    visit_word_compare(selector, node, ArchOpcode::X64Cmp32 as u32, cont);
}

pub unsafe fn visit_compare_zero(
    selector: *mut InstructionSelector,
    user: OpIndex,
    node: OpIndex,
    mut opcode: u32,
    cont: *mut FlagsContinuation,
) {
    let mut g = X64OperandGenerator::new(selector);
    let op = Graph::get_mut(InstructionSelector::turboshaft_graph(selector), node) as *const Operation;
    if FlagsContinuation::is_branch(cont)
        && (matches!(FlagsContinuation::condition(cont), FlagsCondition::NotEqual)
            || matches!(FlagsContinuation::condition(cont), FlagsCondition::Equal))
    {
        let binop = Operation::try_cast::<WordBinopOp, { OperationT::<WordBinopOp>::OPCODE as u8 }>(op);
        if !binop.is_null() {
            if InstructionSelector::is_only_user_of_node_in_same_block(selector, user, node) {
                let is64 = eq((*binop).rep.base.base, WordRepresentation::word64().base.base);
                match (*binop).kind {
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
            let shift = Operation::try_cast::<ShiftOp, { OperationT::<ShiftOp>::OPCODE as u8 }>(op);
            if !shift.is_null() {
                if InstructionSelector::is_only_user_of_node_in_same_block(selector, user, node) {
                    let is64 = eq((*shift).rep.base.base, WordRepresentation::word64().base.base);
                    match (*shift).kind {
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
    let effect_level = InstructionSelector::get_effect_level_with_cont(selector, node, cont);
    let load = Operation::try_cast::<LoadOp, { OperationT::<LoadOp>::OPCODE as u8 }>(op);
    if !load.is_null() {
        if eq_memory_representation((*load).loaded_rep, MemoryRepresentation::int8())
            || eq_memory_representation((*load).loaded_rep, MemoryRepresentation::uint8())
        {
            if opcode == ArchOpcode::X64Cmp32 as u32 {
                opcode = ArchOpcode::X64Cmp8 as u32;
            } else if opcode == ArchOpcode::X64Test32 as u32 {
                opcode = ArchOpcode::X64Test8 as u32;
            }
        } else if eq_memory_representation((*load).loaded_rep, MemoryRepresentation::int16())
            || eq_memory_representation((*load).loaded_rep, MemoryRepresentation::uint16())
        {
            if opcode == ArchOpcode::X64Cmp32 as u32 {
                opcode = ArchOpcode::X64Cmp16 as u32;
            } else if opcode == ArchOpcode::X64Test32 as u32 {
                opcode = ArchOpcode::X64Test16 as u32;
            }
        }
    }
    if X64OperandGenerator::can_be_memory_operand(&raw mut g, opcode, user, node, effect_level) {
        visit_compare_with_memory_operand(
            selector,
            opcode,
            node,
            OperandGenerator::temp_immediate(&raw mut g.base, 0),
            cont,
        );
    } else {
        visit_compare(
            selector,
            opcode,
            OperandGenerator::use_(&raw mut g.base, node),
            OperandGenerator::temp_immediate(&raw mut g.base, 0),
            cont,
        );
    }
}

/// Shared routine for multiple float32 compare operations (inputs commuted).
pub unsafe fn visit_float32_compare(selector: *mut InstructionSelector, node: OpIndex, cont: *mut FlagsContinuation) {
    let op = (*selector).base.cast::<ComparisonOp>(VAnyOrNone::from_op_index(node));
    let opcode = if InstructionSelector::is_supported(selector, CpuFeature::AVX) {
        ArchOpcode::AVXFloat32Cmp
    } else {
        ArchOpcode::SSEFloat32Cmp
    } as u32;
    visit_compare_op_index(
        selector,
        opcode,
        ComparisonOp::right::<Any>(op).base,
        ComparisonOp::left::<Any>(op).base,
        cont,
        false,
    );
}

/// Shared routine for multiple float64 compare operations (inputs commuted).
pub unsafe fn visit_float64_compare(selector: *mut InstructionSelector, node: OpIndex, cont: *mut FlagsContinuation) {
    let op = (*selector).base.cast::<ComparisonOp>(VAnyOrNone::from_op_index(node));
    let opcode = if InstructionSelector::is_supported(selector, CpuFeature::AVX) {
        ArchOpcode::AVXFloat64Cmp
    } else {
        ArchOpcode::SSEFloat64Cmp
    } as u32;
    visit_compare_op_index(
        selector,
        opcode,
        ComparisonOp::right::<Any>(op).base,
        ComparisonOp::left::<Any>(op).base,
        cont,
        false,
    );
}

/// Shared routine for Word32/Word64 Atomic Binops
pub unsafe fn visit_atomic_binop(
    selector: *mut InstructionSelector,
    node: OpIndex,
    opcode: ArchOpcode,
    width: AtomicWidth,
    access_kind: MemoryAccessKind,
) {
    let atomic_op = (*selector).base.cast::<AtomicRMWOp>(VAnyOrNone::from_op_index(node));
    let mut g = X64OperandGenerator::new(selector);
    let mut addressing_mode = AddressingMode::Mode_None;
    let mut inputs: [InstructionOperand; 3] = [
        OperandGenerator::use_unique_register(&raw mut g.base, AtomicRMWOp::value(atomic_op)),
        OperandGenerator::use_unique_register(&raw mut g.base, AtomicRMWOp::base(atomic_op).base),
        X64OperandGenerator::get_effective_index_operand(
            &raw mut g,
            AtomicRMWOp::index(atomic_op).base,
            &raw mut addressing_mode,
        ),
    ];
    let mut outputs: [InstructionOperand; 1] = [OperandGenerator::define_as_fixed(&raw mut g.base, node, RAX)];
    let mut temps: [InstructionOperand; 1] = [OperandGenerator::temp_register(&raw mut g.base)];
    let mut code = opcode as u32
        | BitFieldAddressingMode::encode_addressing_mode(addressing_mode)
        | BitFieldAtomicWidth::encode_atomic_width(width);
    if matches!(access_kind, MemoryAccessKind::Trapping) {
        code |= BitFieldMemoryAccessMode::encode_memory_access_mode(MemoryAccessMode::MemoryAccessTrapping);
    }
    InstructionSelector::emit_u32_usize(
        selector,
        code,
        arraysize!(outputs),
        &raw mut outputs as *mut InstructionOperand,
        arraysize!(inputs),
        &raw mut inputs as *mut InstructionOperand,
        arraysize!(temps),
        &raw mut temps as *mut InstructionOperand,
    );
}

/// Shared routine for Word32/Word64 Atomic CmpExchg
pub unsafe fn visit_atomic_compare_exchange(
    selector: *mut InstructionSelector,
    node: OpIndex,
    opcode: ArchOpcode,
    width: AtomicWidth,
    access_kind: MemoryAccessKind,
) {
    let atomic_op = (*selector).base.cast::<AtomicRMWOp>(VAnyOrNone::from_op_index(node));
    let mut g = X64OperandGenerator::new(selector);
    let mut addressing_mode = AddressingMode::Mode_None;
    let mut inputs: [InstructionOperand; 4] = [
        OperandGenerator::use_fixed(&raw mut g.base, AtomicRMWOp::expected(atomic_op).value(), RAX),
        OperandGenerator::use_unique_register(&raw mut g.base, AtomicRMWOp::value(atomic_op)),
        OperandGenerator::use_unique_register(&raw mut g.base, AtomicRMWOp::base(atomic_op).base),
        X64OperandGenerator::get_effective_index_operand(
            &raw mut g,
            AtomicRMWOp::index(atomic_op).base,
            &raw mut addressing_mode,
        ),
    ];
    rt::object!(SmallVector<InstructionOperand, 3>, temps = <SmallVector<InstructionOperand, 3>>::construct_11());
    if matches!(opcode, ArchOpcode::AtomicCompareExchangeWithWriteBarrier) {
        <SmallVector<InstructionOperand, 3>>::push_back(temps, OperandGenerator::temp_register(&raw mut g.base));
        <SmallVector<InstructionOperand, 3>>::push_back(temps, OperandGenerator::temp_register(&raw mut g.base));
        <SmallVector<InstructionOperand, 3>>::push_back(temps, OperandGenerator::temp_register(&raw mut g.base));
    }
    let mut outputs: [InstructionOperand; 1] = [OperandGenerator::define_as_fixed(&raw mut g.base, node, RAX)];
    let mut code = opcode as u32
        | BitFieldAddressingMode::encode_addressing_mode(addressing_mode)
        | BitFieldAtomicWidth::encode_atomic_width(width);
    if matches!(access_kind, MemoryAccessKind::Trapping) {
        code |= BitFieldMemoryAccessMode::encode_memory_access_mode(MemoryAccessMode::MemoryAccessTrapping);
    }
    InstructionSelector::emit_u32_usize(
        selector,
        code,
        arraysize!(outputs),
        &raw mut outputs as *mut InstructionOperand,
        arraysize!(inputs),
        &raw mut inputs as *mut InstructionOperand,
        <SmallVector<InstructionOperand, 3>>::size(temps),
        <SmallVector<InstructionOperand, 3>>::data(temps),
    );
}

impl InstructionSelector {
    /// Shared routine for word comparison against zero.
    pub unsafe fn visit_word_compare_zero(
        this: *mut Self,
        mut user: OpIndex,
        mut value: OpIndex,
        cont: *mut FlagsContinuation,
    ) {
        // Try to combine with comparisons against 0 by simply inverting the branch.
        Self::consume_equal_zero(this, &raw mut user, &raw mut value, cont);
        if Self::can_cover(this, user, value) {
            let value_op = (*this).base.get(VAnyOrNone::from_op_index(value));
            let comparison =
                Operation::try_cast::<ComparisonOp, { OperationT::<ComparisonOp>::OPCODE as u8 }>(value_op);
            if !comparison.is_null() {
                if matches!((*comparison).kind, ComparisonOpKind::Equal) {
                    match (*comparison).rep.map_tagged_to_word().value() {
                        RegisterRepresentationEnum::Word32 => {
                            FlagsContinuation::overwrite_and_negate_if_equal(cont, FlagsCondition::Equal);
                            visit_word32_equal_impl(this, value, cont);
                            return;
                        }
                        RegisterRepresentationEnum::Word64 => {
                            FlagsContinuation::overwrite_and_negate_if_equal(cont, FlagsCondition::Equal);
                            if (*this).base.match_integral_zero(ComparisonOp::right::<Any>(comparison)) {
                                // Try to combine the branch with a comparison.
                                if Self::can_cover(this, value, ComparisonOp::left::<Any>(comparison).base) {
                                    let left_op =
                                        (*this).base.get(VAnyOrNone::from_v_any(ComparisonOp::left::<Any>(comparison)));
                                    if Operation::is_op_mask_t::<
                                        { OP_MASK_T_MASK_281470681743615 },
                                        { OpMaskT1129576398912::VALUE },
                                    >(left_op)
                                    {
                                        visit_word_compare(
                                            this,
                                            ComparisonOp::left::<Any>(comparison).base,
                                            ArchOpcode::X64Cmp as u32,
                                            cont,
                                        );
                                        return;
                                    } else if Operation::is_op_mask_t::<
                                        { OP_MASK_T_MASK_281470681743615 },
                                        { OpMaskT1116691497024::VALUE },
                                    >(left_op)
                                    {
                                        visit_word_compare(
                                            this,
                                            ComparisonOp::left::<Any>(comparison).base,
                                            ArchOpcode::X64Test as u32,
                                            cont,
                                        );
                                        return;
                                    }
                                }
                                visit_compare_zero(
                                    this,
                                    value,
                                    ComparisonOp::left::<Any>(comparison).base,
                                    ArchOpcode::X64Cmp as u32,
                                    cont,
                                );
                                return;
                            }
                            visit_word64_equal_impl(this, value, cont);
                            return;
                        }
                        RegisterRepresentationEnum::Float32 => {
                            FlagsContinuation::overwrite_and_negate_if_equal(cont, FlagsCondition::UnorderedEqual);
                            visit_float32_compare(this, value, cont);
                            return;
                        }
                        RegisterRepresentationEnum::Float64 => {
                            let is_self_compare =
                                ComparisonOp::left::<Any>(comparison)
                                    .base
                                    .eq(ComparisonOp::right::<Any>(comparison).base);
                            FlagsContinuation::overwrite_and_negate_if_equal(
                                cont,
                                if is_self_compare { FlagsCondition::IsNotNaN } else { FlagsCondition::UnorderedEqual },
                            );
                            visit_float64_compare(this, value, cont);
                            return;
                        }
                        _ => {}
                    }
                } else {
                    match (*comparison).rep.map_tagged_to_word().value() {
                        RegisterRepresentationEnum::Word32 => {
                            FlagsContinuation::overwrite_and_negate_if_equal(
                                cont,
                                Self::get_comparison_flag_condition(this, comparison),
                            );
                            visit_word_compare(this, value, ArchOpcode::X64Cmp32 as u32, cont);
                            return;
                        }
                        RegisterRepresentationEnum::Word64 => {
                            FlagsContinuation::overwrite_and_negate_if_equal(
                                cont,
                                Self::get_comparison_flag_condition(this, comparison),
                            );
                            visit_word_compare(this, value, ArchOpcode::X64Cmp as u32, cont);
                            return;
                        }
                        RegisterRepresentationEnum::Float32 => {
                            if matches!((*comparison).kind, ComparisonOpKind::SignedLessThan) {
                                FlagsContinuation::overwrite_and_negate_if_equal(
                                    cont,
                                    FlagsCondition::UnsignedGreaterThan,
                                );
                                visit_float32_compare(this, value, cont);
                                return;
                            } else {
                                FlagsContinuation::overwrite_and_negate_if_equal(
                                    cont,
                                    FlagsCondition::UnsignedGreaterThanOrEqual,
                                );
                                visit_float32_compare(this, value, cont);
                                return;
                            }
                        }
                        RegisterRepresentationEnum::Float64 => {
                            if matches!((*comparison).kind, ComparisonOpKind::SignedLessThan) {
                                if (*this).base.match_zero(ComparisonOp::left::<Any>(comparison)) {
                                    let right = (*this)
                                        .base
                                        .get(VAnyOrNone::from_v_any(ComparisonOp::right::<Any>(comparison)));
                                    if Operation::is_op_mask_t::<
                                        { OP_MASK_T_MASK_281470681743615 },
                                        { OpMaskT3298534883401::VALUE },
                                    >(right)
                                    {
                                        // This matches the pattern
                                        //
                                        //   Float64LessThan(#0.0, Float64Abs(x))
                                        //
                                        // which TurboFan generates for number_to_boolean in the general
                                        // case, and which evaluates to false if x is 0, -0 or NaN. We
                                        // can compile this to a simple (v)ucomisd using not_equal
                                        // flags condition, which avoids the costly Float64Abs.
                                        FlagsContinuation::overwrite_and_negate_if_equal(
                                            cont,
                                            FlagsCondition::NotEqual,
                                        );
                                        let opcode = if Self::is_supported(this, CpuFeature::AVX) {
                                            ArchOpcode::AVXFloat64Cmp
                                        } else {
                                            ArchOpcode::SSEFloat64Cmp
                                        } as u32;
                                        visit_compare_op_index(
                                            this,
                                            opcode,
                                            ComparisonOp::left::<Any>(comparison).base,
                                            FloatUnaryOp::input(Operation::cast_const::<FloatUnaryOp>(right)).base,
                                            cont,
                                            false,
                                        );
                                        return;
                                    }
                                }
                                FlagsContinuation::overwrite_and_negate_if_equal(
                                    cont,
                                    FlagsCondition::UnsignedGreaterThan,
                                );
                                visit_float64_compare(this, value, cont);
                                return;
                            } else {
                                FlagsContinuation::overwrite_and_negate_if_equal(
                                    cont,
                                    FlagsCondition::UnsignedGreaterThanOrEqual,
                                );
                                visit_float64_compare(this, value, cont);
                                return;
                            }
                        }
                        _ => {}
                    }
                }
            } else if Operation::is_op_mask_t::<{ OP_MASK_T_MASK_281470681743615 }, { OpMaskT30064771136::VALUE }>(
                value_op,
            ) {
                visit_word_compare(this, value, ArchOpcode::X64Cmp32 as u32, cont);
                return;
            } else if Operation::is_op_mask_t::<{ OP_MASK_T_MASK_281470681743615 }, { OpMaskT17179869248::VALUE }>(
                value_op,
            ) {
                visit_word_compare(this, value, ArchOpcode::X64Test32 as u32, cont);
                return;
            } else {
                let projection =
                    Operation::try_cast::<ProjectionOp, { OperationT::<ProjectionOp>::OPCODE as u8 }>(value_op);
                if !projection.is_null() {
                    // Check if this is the overflow output projection of an
                    // overflow_checked_binop operation.
                    if (*projection).index == 1 {
                        // We cannot combine the overflow_checked_binop operation with this branch
                        // unless the 0th projection (the use of the actual value of the
                        // operation is either {OpIndex::invalid()}, which means there's no use
                        // of the actual value, or was already defined, which means it is
                        // scheduled *AFTER* this branch).
                        let node = ProjectionOp::input(projection).base;
                        let binop = (*this)
                            .base
                            .try_cast::<OverflowCheckedBinopOp, { OperationT::<OverflowCheckedBinopOp>::OPCODE as u8 }>(
                                VAnyOrNone::from_op_index(node),
                            );
                        if !binop.is_null() && Self::can_do_branch_if_overflow_fusion(this, node) {
                            let is64 = eq((*binop).rep.base.base, WordRepresentation::word64().base.base);
                            FlagsContinuation::overwrite_and_negate_if_equal(cont, FlagsCondition::Overflow);
                            match (*binop).kind {
                                OverflowCheckedBinopOpKind::SignedAdd => {
                                    visit_binop_with_cont(
                                        this,
                                        node,
                                        if is64 { ArchOpcode::X64Add } else { ArchOpcode::X64Add32 } as u32,
                                        cont,
                                    );
                                    return;
                                }
                                OverflowCheckedBinopOpKind::SignedSub => {
                                    visit_binop_with_cont(
                                        this,
                                        node,
                                        if is64 { ArchOpcode::X64Sub } else { ArchOpcode::X64Sub32 } as u32,
                                        cont,
                                    );
                                    return;
                                }
                                OverflowCheckedBinopOpKind::SignedMul => {
                                    visit_binop_with_cont(
                                        this,
                                        node,
                                        if is64 { ArchOpcode::X64Imul } else { ArchOpcode::X64Imul32 } as u32,
                                        cont,
                                    );
                                    return;
                                }
                            }
                        }
                    }
                } else if Operation::is::<{ OperationT::<StackPointerGreaterThanOp>::OPCODE as u8 }>(value_op) {
                    FlagsContinuation::overwrite_and_negate_if_equal(cont, STACK_POINTER_GREATER_THAN_CONDITION);
                    Self::visit_stack_pointer_greater_than_with_cont(this, value, cont);
                    return;
                }
            }
        }
        // Branch could not be combined with a compare, emit compare against 0.
        visit_compare_zero(this, user, value, ArchOpcode::X64Cmp32 as u32, cont);
    }

    pub unsafe fn visit_switch(this: *mut Self, node: OpIndex, sw: *const SwitchInfo) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.cast::<SwitchOp>(VAnyOrNone::from_op_index(node));
        let value_operand = OperandGenerator::use_register(&raw mut g.base, SwitchOp::input(op).base);
        // Emit either ArchTableSwitch or ArchBinarySearchSwitch.
        if !matches!((*this).enable_switch_jump_table, EnableSwitchJumpTable::DisableSwitchJumpTable) {
            let table_space_cost: usize = 4usize.wrapping_add(SwitchInfo::value_range(sw));
            let table_time_cost: usize = 3;
            let lookup_space_cost: usize = 3usize.wrapping_add(2usize.wrapping_mul(SwitchInfo::case_count(sw)));
            let lookup_time_cost = SwitchInfo::case_count(sw);
            if SwitchInfo::case_count(sw) > 4
                && table_space_cost.wrapping_add(3 * table_time_cost)
                    <= lookup_space_cost.wrapping_add(3usize.wrapping_mul(lookup_time_cost))
                && SwitchInfo::min_value(sw) > i32::MIN
                && SwitchInfo::value_range(sw) <= MAX_TABLE_SWITCH_VALUE_RANGE
            {
                let mut index_operand = OperandGenerator::temp_register(&raw mut g.base);
                if SwitchInfo::min_value(sw) != 0 {
                    // The leal automatically zero extends, so result is a valid 64-bit
                    // index.
                    Self::emit_u32_instruction_operand_instruction_operand(
                        this,
                        ArchOpcode::X64Lea32 as u32
                            | BitFieldAddressingMode::encode_addressing_mode(AddressingMode::Mode_MRI),
                        index_operand,
                        value_operand,
                        OperandGenerator::temp_immediate(&raw mut g.base, SwitchInfo::min_value(sw).wrapping_neg()),
                        0,
                        std::ptr::null_mut::<InstructionOperand>(),
                    );
                } else {
                    // Zero extend, because we use it as 64-bit index into the jump table.
                    if Self::zero_extends_word32_to_word64(this, SwitchOp::input(op).base, 0) {
                        // Input value has already been zero-extended.
                        index_operand = value_operand;
                    } else {
                        Self::emit_u32_instruction_operand(
                            this,
                            ArchOpcode::X64Movl as u32,
                            index_operand,
                            value_operand,
                            0,
                            std::ptr::null_mut::<InstructionOperand>(),
                        );
                    }
                }
                // Generate a table lookup.
                Self::emit_table_switch(this, sw, &raw const index_operand);
                return;
            }
        }
        // Generate a tree of conditional jumps.
        Self::emit_binary_search_switch(this, sw, &raw const value_operand);
    }
}

pub const MAX_TABLE_SWITCH_VALUE_RANGE: usize = 2 << 16;

impl InstructionSelector {
    pub unsafe fn visit_word32_equal(this: *mut Self, node: OpIndex) {
        let mut cont = FlagsContinuation::for_set(FlagsCondition::Equal, node);
        let equal = (*this).base.cast::<ComparisonOp>(VAnyOrNone::from_op_index(node));
        if (*this).base.match_integral_zero(ComparisonOp::right::<Any>(equal)) {
            Self::visit_word_compare_zero(this, node, ComparisonOp::left::<Any>(equal).base, &raw mut cont);
            return;
        }
        visit_word32_equal_impl(this, node, &raw mut cont);
    }

    pub unsafe fn visit_int32_less_than(this: *mut Self, node: OpIndex) {
        let mut cont = FlagsContinuation::for_set(FlagsCondition::SignedLessThan, node);
        visit_word_compare(this, node, ArchOpcode::X64Cmp32 as u32, &raw mut cont);
    }

    pub unsafe fn visit_int32_less_than_or_equal(this: *mut Self, node: OpIndex) {
        let mut cont = FlagsContinuation::for_set(FlagsCondition::SignedLessThanOrEqual, node);
        visit_word_compare(this, node, ArchOpcode::X64Cmp32 as u32, &raw mut cont);
    }

    pub unsafe fn visit_uint32_less_than(this: *mut Self, node: OpIndex) {
        let mut cont = FlagsContinuation::for_set(FlagsCondition::UnsignedLessThan, node);
        visit_word_compare(this, node, ArchOpcode::X64Cmp32 as u32, &raw mut cont);
    }

    pub unsafe fn visit_uint32_less_than_or_equal(this: *mut Self, node: OpIndex) {
        let mut cont = FlagsContinuation::for_set(FlagsCondition::UnsignedLessThanOrEqual, node);
        visit_word_compare(this, node, ArchOpcode::X64Cmp32 as u32, &raw mut cont);
    }

    pub unsafe fn visit_word64_equal(this: *mut Self, node: OpIndex) {
        let mut cont = FlagsContinuation::for_set(FlagsCondition::Equal, node);
        let equal = (*this).base.cast::<ComparisonOp>(VAnyOrNone::from_op_index(node));
        if (*this).base.match_integral_zero(ComparisonOp::right::<Any>(equal)) {
            if Self::can_cover(this, node, ComparisonOp::left::<Any>(equal).base) {
                let left_op = (*this).base.get(VAnyOrNone::from_v_any(ComparisonOp::left::<Any>(equal)));
                if Operation::is_op_mask_t::<{ OP_MASK_T_MASK_281470681743615 }, { OpMaskT1129576398912::VALUE }>(
                    left_op,
                ) {
                    visit_word_compare(
                        this,
                        ComparisonOp::left::<Any>(equal).base,
                        ArchOpcode::X64Cmp as u32,
                        &raw mut cont,
                    );
                    return;
                } else if Operation::is_op_mask_t::<{ OP_MASK_T_MASK_281470681743615 }, { OpMaskT1116691497024::VALUE }>(
                    left_op,
                ) {
                    visit_word_compare(
                        this,
                        ComparisonOp::left::<Any>(equal).base,
                        ArchOpcode::X64Test as u32,
                        &raw mut cont,
                    );
                    return;
                }
            }
        }
        visit_word64_equal_impl(this, node, &raw mut cont);
    }

    pub unsafe fn visit_int32_add_with_overflow(this: *mut Self, node: OpIndex) {
        let ovf = Self::find_projection(this, node, 1);
        if ovf.base.valid() {
            let mut cont = FlagsContinuation::for_set(FlagsCondition::Overflow, ovf.value());
            visit_binop_with_cont(this, node, ArchOpcode::X64Add32 as u32, &raw mut cont);
            return;
        }
        rt::local!(cont = FlagsContinuation::construct());
        visit_binop_with_cont(this, node, ArchOpcode::X64Add32 as u32, cont);
    }

    pub unsafe fn visit_int32_sub_with_overflow(this: *mut Self, node: OpIndex) {
        let ovf = Self::find_projection(this, node, 1);
        if ovf.base.valid() {
            let mut cont = FlagsContinuation::for_set(FlagsCondition::Overflow, ovf.value());
            visit_binop_with_cont(this, node, ArchOpcode::X64Sub32 as u32, &raw mut cont);
            return;
        }
        rt::local!(cont = FlagsContinuation::construct());
        visit_binop_with_cont(this, node, ArchOpcode::X64Sub32 as u32, cont);
    }

    pub unsafe fn visit_int64_less_than(this: *mut Self, node: OpIndex) {
        let mut cont = FlagsContinuation::for_set(FlagsCondition::SignedLessThan, node);
        visit_word_compare(this, node, ArchOpcode::X64Cmp as u32, &raw mut cont);
    }

    pub unsafe fn visit_int64_less_than_or_equal(this: *mut Self, node: OpIndex) {
        let mut cont = FlagsContinuation::for_set(FlagsCondition::SignedLessThanOrEqual, node);
        visit_word_compare(this, node, ArchOpcode::X64Cmp as u32, &raw mut cont);
    }

    pub unsafe fn visit_uint64_less_than(this: *mut Self, node: OpIndex) {
        let mut cont = FlagsContinuation::for_set(FlagsCondition::UnsignedLessThan, node);
        visit_word_compare(this, node, ArchOpcode::X64Cmp as u32, &raw mut cont);
    }

    pub unsafe fn visit_uint64_less_than_or_equal(this: *mut Self, node: OpIndex) {
        let mut cont = FlagsContinuation::for_set(FlagsCondition::UnsignedLessThanOrEqual, node);
        visit_word_compare(this, node, ArchOpcode::X64Cmp as u32, &raw mut cont);
    }

    pub unsafe fn visit_float32_equal(this: *mut Self, node: OpIndex) {
        let mut cont = FlagsContinuation::for_set(FlagsCondition::UnorderedEqual, node);
        visit_float32_compare(this, node, &raw mut cont);
    }

    pub unsafe fn visit_float32_less_than(this: *mut Self, node: OpIndex) {
        let mut cont = FlagsContinuation::for_set(FlagsCondition::UnsignedGreaterThan, node);
        visit_float32_compare(this, node, &raw mut cont);
    }

    pub unsafe fn visit_float32_less_than_or_equal(this: *mut Self, node: OpIndex) {
        let mut cont = FlagsContinuation::for_set(FlagsCondition::UnsignedGreaterThanOrEqual, node);
        visit_float32_compare(this, node, &raw mut cont);
    }

    pub unsafe fn visit_float64_equal(this: *mut Self, node: OpIndex) {
        let op = (*this).base.cast::<ComparisonOp>(VAnyOrNone::from_op_index(node));
        let is_self_compare = ComparisonOp::left::<Any>(op).base.eq(ComparisonOp::right::<Any>(op).base);
        let mut cont = FlagsContinuation::for_set(
            if is_self_compare { FlagsCondition::IsNotNaN } else { FlagsCondition::UnorderedEqual },
            node,
        );
        visit_float64_compare(this, node, &raw mut cont);
    }

    pub unsafe fn visit_float64_less_than(this: *mut Self, node: OpIndex) {
        // Check for the pattern
        //
        //   Float64LessThan(#0.0, Float64Abs(x))
        //
        // which TurboFan generates for number_to_boolean in the general case,
        // and which evaluates to false if x is 0, -0 or NaN. We can compile
        // this to a simple (v)ucomisd using not_equal flags condition, which
        // avoids the costly Float64Abs.
        let cmp = (*this).base.cast::<ComparisonOp>(VAnyOrNone::from_op_index(node));
        if (*this).base.match_zero(ComparisonOp::left::<Any>(cmp)) {
            let right_op = (*this).base.try_cast_op_mask_t::<FloatUnaryOp, { OP_MASK_T_MASK_281470681743615 }, { OpMaskT3298534883401::VALUE }>(VAnyOrNone::from_v_any(ComparisonOp::right::<Any>(cmp)));
            if !right_op.is_null() {
                let mut cont = FlagsContinuation::for_set(FlagsCondition::NotEqual, node);
                let opcode = if Self::is_supported(this, CpuFeature::AVX) {
                    ArchOpcode::AVXFloat64Cmp
                } else {
                    ArchOpcode::SSEFloat64Cmp
                } as u32;
                visit_compare_op_index(
                    this,
                    opcode,
                    ComparisonOp::left::<Any>(cmp).base,
                    FloatUnaryOp::input(right_op).base,
                    &raw mut cont,
                    false,
                );
                return;
            }
        }
        let mut cont = FlagsContinuation::for_set(FlagsCondition::UnsignedGreaterThan, node);
        visit_float64_compare(this, node, &raw mut cont);
    }

    pub unsafe fn visit_float64_less_than_or_equal(this: *mut Self, node: OpIndex) {
        let mut cont = FlagsContinuation::for_set(FlagsCondition::UnsignedGreaterThanOrEqual, node);
        visit_float64_compare(this, node, &raw mut cont);
    }

    pub unsafe fn visit_bitcast_word32_pair_to_float64(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let bitcast = (*this).base.cast::<BitcastWord32PairToFloat64Op>(VAnyOrNone::from_op_index(node));
        let hi = BitcastWord32PairToFloat64Op::high_word32(bitcast).base;
        let lo = BitcastWord32PairToFloat64Op::low_word32(bitcast).base;
        // TODO(nicohartmann@): We could try to emit a better sequence here.
        let zero = InstructionSequence::add_immediate(Self::sequence(this), &Constant::from_f64(0.0)).base;
        let temp = OperandGenerator::temp_double_register(&raw mut g.base);
        Self::emit_u32_instruction_operand_instruction_operand(
            this,
            ArchOpcode::SSEFloat64InsertHighWord32 as u32,
            temp,
            zero,
            OperandGenerator::use_(&raw mut g.base, hi),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
        Self::emit_u32_instruction_operand_instruction_operand(
            this,
            ArchOpcode::SSEFloat64InsertLowWord32 as u32,
            OperandGenerator::define_same_as_first(&raw mut g.base, node),
            temp,
            OperandGenerator::use_(&raw mut g.base, lo),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_float64_silence_nan(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.cast::<FloatUnaryOp>(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand(
            this,
            ArchOpcode::SSEFloat64SilenceNaN as u32,
            OperandGenerator::define_same_as_first(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, FloatUnaryOp::input(op).base),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_memory_barrier(this: *mut Self, node: OpIndex) {
        let order = (*(*this).base.cast::<MemoryBarrierOp>(VAnyOrNone::from_op_index(node))).memory_order;
        // x64 is no weaker than release-acquire and only needs to emit an
        // instruction for SeqCst memory barriers.
        if order == atomic_memory_order::SEQ_CST {
            let mut g = X64OperandGenerator::new(this);
            Self::emit_u32(
                this,
                ArchOpcode::X64MFence as u32,
                OperandGenerator::no_output(&raw mut g.base),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_word32_atomic_load(this: *mut Self, node: OpIndex) {
        let load_rep = LoadView::loaded_rep(&Self::load_view(this, node));
        // The memory order is ignored as both acquire and sequentially consistent
        // loads can emit MOV.
        // https://www.cl.cam.ac.uk/~pes20/cpp/cpp0xmappings.html
        Self::visit_load_with_value(this, node, node, get_load_opcode(load_rep) as u32);
    }

    pub unsafe fn visit_word64_atomic_load(this: *mut Self, node: OpIndex) {
        let load_rep = LoadView::loaded_rep(&Self::load_view(this, node));
        // The memory order is ignored as both acquire and sequentially consistent
        // loads can emit MOV.
        // https://www.cl.cam.ac.uk/~pes20/cpp/cpp0xmappings.html
        Self::visit_load_with_value(this, node, node, get_load_opcode(load_rep) as u32);
    }

    pub unsafe fn visit_word32_atomic_store(this: *mut Self, node: OpIndex) {
        let store = Self::store_view(this, node);
        visit_store_common(this, &raw const store);
    }

    pub unsafe fn visit_word64_atomic_store(this: *mut Self, node: OpIndex) {
        let store = Self::store_view(this, node);
        visit_store_common(this, &raw const store);
    }

    pub unsafe fn visit_word32_atomic_exchange(this: *mut Self, node: OpIndex) {
        let atomic_op = (*this).base.cast::<AtomicRMWOp>(VAnyOrNone::from_op_index(node));
        let mut opcode = ArchOpcode::ArchTailCallCodeObject;
        if eq_memory_representation((*atomic_op).memory_rep, MemoryRepresentation::int8()) {
            opcode = ArchOpcode::AtomicExchangeInt8;
        } else if eq_memory_representation((*atomic_op).memory_rep, MemoryRepresentation::uint8()) {
            opcode = ArchOpcode::AtomicExchangeUint8;
        } else if eq_memory_representation((*atomic_op).memory_rep, MemoryRepresentation::int16()) {
            opcode = ArchOpcode::AtomicExchangeInt16;
        } else if eq_memory_representation((*atomic_op).memory_rep, MemoryRepresentation::uint16()) {
            opcode = ArchOpcode::AtomicExchangeUint16;
        } else if eq_memory_representation((*atomic_op).memory_rep, MemoryRepresentation::int32())
            || eq_memory_representation((*atomic_op).memory_rep, MemoryRepresentation::uint32())
        {
            opcode = ArchOpcode::AtomicExchangeWord32;
        } else {
            unreachable!();
        }
        visit_atomic_exchange(this, node, opcode, AtomicWidth::Word32, (*atomic_op).memory_access_kind);
    }

    pub unsafe fn visit_word64_atomic_exchange(this: *mut Self, node: OpIndex) {
        let atomic_op = (*this).base.cast::<AtomicRMWOp>(VAnyOrNone::from_op_index(node));
        let mut opcode = ArchOpcode::ArchTailCallCodeObject;
        if eq_memory_representation((*atomic_op).memory_rep, MemoryRepresentation::uint8()) {
            opcode = ArchOpcode::AtomicExchangeUint8;
        } else if eq_memory_representation((*atomic_op).memory_rep, MemoryRepresentation::uint16()) {
            opcode = ArchOpcode::AtomicExchangeUint16;
        } else if eq_memory_representation((*atomic_op).memory_rep, MemoryRepresentation::uint32()) {
            opcode = ArchOpcode::AtomicExchangeWord32;
        } else if eq_memory_representation((*atomic_op).memory_rep, MemoryRepresentation::uint64()) {
            opcode = ArchOpcode::X64Word64AtomicExchangeUint64;
        } else {
            unreachable!();
        }
        visit_atomic_exchange(this, node, opcode, AtomicWidth::Word64, (*atomic_op).memory_access_kind);
    }

    pub unsafe fn visit_tagged_atomic_exchange(this: *mut Self, node: OpIndex) {
        let atomic_op = (*this).base.cast::<AtomicRMWOp>(VAnyOrNone::from_op_index(node));
        let width = AtomicWidth::Word32;
        visit_atomic_exchange(
            this,
            node,
            ArchOpcode::AtomicExchangeWithWriteBarrier,
            width,
            (*atomic_op).memory_access_kind,
        );
    }

    pub unsafe fn visit_word32_atomic_compare_exchange(this: *mut Self, node: OpIndex) {
        let atomic_op = (*this).base.cast::<AtomicRMWOp>(VAnyOrNone::from_op_index(node));
        let mut opcode = ArchOpcode::ArchTailCallCodeObject;
        if eq_memory_representation((*atomic_op).memory_rep, MemoryRepresentation::int8()) {
            opcode = ArchOpcode::AtomicCompareExchangeInt8;
        } else if eq_memory_representation((*atomic_op).memory_rep, MemoryRepresentation::uint8()) {
            opcode = ArchOpcode::AtomicCompareExchangeUint8;
        } else if eq_memory_representation((*atomic_op).memory_rep, MemoryRepresentation::int16()) {
            opcode = ArchOpcode::AtomicCompareExchangeInt16;
        } else if eq_memory_representation((*atomic_op).memory_rep, MemoryRepresentation::uint16()) {
            opcode = ArchOpcode::AtomicCompareExchangeUint16;
        } else if eq_memory_representation((*atomic_op).memory_rep, MemoryRepresentation::int32())
            || eq_memory_representation((*atomic_op).memory_rep, MemoryRepresentation::uint32())
        {
            opcode = ArchOpcode::AtomicCompareExchangeWord32;
        } else {
            unreachable!();
        }
        visit_atomic_compare_exchange(this, node, opcode, AtomicWidth::Word32, (*atomic_op).memory_access_kind);
    }

    pub unsafe fn visit_word64_atomic_compare_exchange(this: *mut Self, node: OpIndex) {
        let atomic_op = (*this).base.cast::<AtomicRMWOp>(VAnyOrNone::from_op_index(node));
        let mut opcode = ArchOpcode::ArchTailCallCodeObject;
        if eq_memory_representation((*atomic_op).memory_rep, MemoryRepresentation::uint8()) {
            opcode = ArchOpcode::AtomicCompareExchangeUint8;
        } else if eq_memory_representation((*atomic_op).memory_rep, MemoryRepresentation::uint16()) {
            opcode = ArchOpcode::AtomicCompareExchangeUint16;
        } else if eq_memory_representation((*atomic_op).memory_rep, MemoryRepresentation::uint32()) {
            opcode = ArchOpcode::AtomicCompareExchangeWord32;
        } else if eq_memory_representation((*atomic_op).memory_rep, MemoryRepresentation::uint64()) {
            opcode = ArchOpcode::X64Word64AtomicCompareExchangeUint64;
        } else {
            unreachable!();
        }
        visit_atomic_compare_exchange(this, node, opcode, AtomicWidth::Word64, (*atomic_op).memory_access_kind);
    }

    pub unsafe fn visit_tagged_atomic_compare_exchange(this: *mut Self, node: OpIndex) {
        let atomic_op = (*this).base.cast::<AtomicRMWOp>(VAnyOrNone::from_op_index(node));
        let width = AtomicWidth::Word32;
        visit_atomic_compare_exchange(
            this,
            node,
            ArchOpcode::AtomicCompareExchangeWithWriteBarrier,
            width,
            (*atomic_op).memory_access_kind,
        );
    }

    pub unsafe fn visit_word32_atomic_binary_operation(
        this: *mut Self,
        node: OpIndex,
        int8_op: ArchOpcode,
        uint8_op: ArchOpcode,
        int16_op: ArchOpcode,
        uint16_op: ArchOpcode,
        word32_op: ArchOpcode,
    ) {
        let atomic_op = (*this).base.cast::<AtomicRMWOp>(VAnyOrNone::from_op_index(node));
        let mut opcode = ArchOpcode::ArchTailCallCodeObject;
        if eq_memory_representation((*atomic_op).memory_rep, MemoryRepresentation::int8()) {
            opcode = int8_op;
        } else if eq_memory_representation((*atomic_op).memory_rep, MemoryRepresentation::uint8()) {
            opcode = uint8_op;
        } else if eq_memory_representation((*atomic_op).memory_rep, MemoryRepresentation::int16()) {
            opcode = int16_op;
        } else if eq_memory_representation((*atomic_op).memory_rep, MemoryRepresentation::uint16()) {
            opcode = uint16_op;
        } else if eq_memory_representation((*atomic_op).memory_rep, MemoryRepresentation::int32())
            || eq_memory_representation((*atomic_op).memory_rep, MemoryRepresentation::uint32())
        {
            opcode = word32_op;
        } else {
            unreachable!();
        }
        visit_atomic_binop(this, node, opcode, AtomicWidth::Word32, (*atomic_op).memory_access_kind);
    }

    pub unsafe fn visit_word32_atomic_add(this: *mut Self, node: OpIndex) {
        Self::visit_word32_atomic_binary_operation(
            this,
            node,
            ArchOpcode::AtomicAddInt8,
            ArchOpcode::AtomicAddUint8,
            ArchOpcode::AtomicAddInt16,
            ArchOpcode::AtomicAddUint16,
            ArchOpcode::AtomicAddWord32,
        );
    }

    pub unsafe fn visit_word32_atomic_sub(this: *mut Self, node: OpIndex) {
        Self::visit_word32_atomic_binary_operation(
            this,
            node,
            ArchOpcode::AtomicSubInt8,
            ArchOpcode::AtomicSubUint8,
            ArchOpcode::AtomicSubInt16,
            ArchOpcode::AtomicSubUint16,
            ArchOpcode::AtomicSubWord32,
        );
    }

    pub unsafe fn visit_word32_atomic_and(this: *mut Self, node: OpIndex) {
        Self::visit_word32_atomic_binary_operation(
            this,
            node,
            ArchOpcode::AtomicAndInt8,
            ArchOpcode::AtomicAndUint8,
            ArchOpcode::AtomicAndInt16,
            ArchOpcode::AtomicAndUint16,
            ArchOpcode::AtomicAndWord32,
        );
    }

    pub unsafe fn visit_word32_atomic_or(this: *mut Self, node: OpIndex) {
        Self::visit_word32_atomic_binary_operation(
            this,
            node,
            ArchOpcode::AtomicOrInt8,
            ArchOpcode::AtomicOrUint8,
            ArchOpcode::AtomicOrInt16,
            ArchOpcode::AtomicOrUint16,
            ArchOpcode::AtomicOrWord32,
        );
    }

    pub unsafe fn visit_word32_atomic_xor(this: *mut Self, node: OpIndex) {
        Self::visit_word32_atomic_binary_operation(
            this,
            node,
            ArchOpcode::AtomicXorInt8,
            ArchOpcode::AtomicXorUint8,
            ArchOpcode::AtomicXorInt16,
            ArchOpcode::AtomicXorUint16,
            ArchOpcode::AtomicXorWord32,
        );
    }

    pub unsafe fn visit_word64_atomic_binary_operation(
        this: *mut Self,
        node: OpIndex,
        uint8_op: ArchOpcode,
        uint16_op: ArchOpcode,
        uint32_op: ArchOpcode,
        word64_op: ArchOpcode,
    ) {
        let atomic_op = (*this).base.cast::<AtomicRMWOp>(VAnyOrNone::from_op_index(node));
        let mut opcode = ArchOpcode::ArchTailCallCodeObject;
        if eq_memory_representation((*atomic_op).memory_rep, MemoryRepresentation::uint8()) {
            opcode = uint8_op;
        } else if eq_memory_representation((*atomic_op).memory_rep, MemoryRepresentation::uint16()) {
            opcode = uint16_op;
        } else if eq_memory_representation((*atomic_op).memory_rep, MemoryRepresentation::uint32()) {
            opcode = uint32_op;
        } else if eq_memory_representation((*atomic_op).memory_rep, MemoryRepresentation::uint64()) {
            opcode = word64_op;
        } else {
            unreachable!();
        }
        visit_atomic_binop(this, node, opcode, AtomicWidth::Word64, (*atomic_op).memory_access_kind);
    }

    pub unsafe fn visit_word64_atomic_add(this: *mut Self, node: OpIndex) {
        Self::visit_word64_atomic_binary_operation(
            this,
            node,
            ArchOpcode::AtomicAddUint8,
            ArchOpcode::AtomicAddUint16,
            ArchOpcode::AtomicAddWord32,
            ArchOpcode::X64Word64AtomicAddUint64,
        );
    }

    pub unsafe fn visit_word64_atomic_sub(this: *mut Self, node: OpIndex) {
        Self::visit_word64_atomic_binary_operation(
            this,
            node,
            ArchOpcode::AtomicSubUint8,
            ArchOpcode::AtomicSubUint16,
            ArchOpcode::AtomicSubWord32,
            ArchOpcode::X64Word64AtomicSubUint64,
        );
    }

    pub unsafe fn visit_word64_atomic_and(this: *mut Self, node: OpIndex) {
        Self::visit_word64_atomic_binary_operation(
            this,
            node,
            ArchOpcode::AtomicAndUint8,
            ArchOpcode::AtomicAndUint16,
            ArchOpcode::AtomicAndWord32,
            ArchOpcode::X64Word64AtomicAndUint64,
        );
    }

    pub unsafe fn visit_word64_atomic_or(this: *mut Self, node: OpIndex) {
        Self::visit_word64_atomic_binary_operation(
            this,
            node,
            ArchOpcode::AtomicOrUint8,
            ArchOpcode::AtomicOrUint16,
            ArchOpcode::AtomicOrWord32,
            ArchOpcode::X64Word64AtomicOrUint64,
        );
    }

    pub unsafe fn visit_word64_atomic_xor(this: *mut Self, node: OpIndex) {
        Self::visit_word64_atomic_binary_operation(
            this,
            node,
            ArchOpcode::AtomicXorUint8,
            ArchOpcode::AtomicXorUint16,
            ArchOpcode::AtomicXorWord32,
            ArchOpcode::X64Word64AtomicXorUint64,
        );
    }

    pub unsafe fn visit_s128_const(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let mut val = rt::room!([u32; VISIT_S128_CONST_UINT32_IMMEDIATES as usize]);
        let constant = (*this).base.cast::<Simd128ConstantOp>(VAnyOrNone::from_op_index(node));
        rt::memcpy_inline(
            &raw mut val as *mut rt::c_void,
            array::<u8, 16>::data_const(&raw const (*constant).value) as *const rt::c_void,
            SIMD128_SIZE as usize,
        );
        // If all bytes are zeros or ones, avoid emitting code for generic constants
        let all_zeros = !(val[0] != 0 || val[1] != 0 || val[2] != 0 || val[3] != 0);
        let all_ones = val[0] == u32::MAX && val[1] == u32::MAX && val[2] == u32::MAX && val[3] == u32::MAX;
        let dst = OperandGenerator::define_as_register(&raw mut g.base, node);
        if all_zeros {
            Self::emit_u32(
                this,
                ArchOpcode::X64SZero as u32 | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                dst,
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else if all_ones {
            Self::emit_u32(
                this,
                ArchOpcode::X64SAllOnes as u32 | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                dst,
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64S128Const as u32,
                dst,
                OperandGenerator::use_immediate(&raw mut g.base, val[0] as i32),
                OperandGenerator::use_immediate(&raw mut g.base, val[1] as i32),
                OperandGenerator::use_immediate(&raw mut g.base, val[2] as i32),
                OperandGenerator::use_immediate(&raw mut g.base, val[3] as i32),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }
}

pub const VISIT_S128_CONST_UINT32_IMMEDIATES: i32 = (SIMD128_SIZE as usize / size_of::<u32>()) as i32;

impl InstructionSelector {
    pub unsafe fn visit_s128_zero(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        Self::emit_u32(
            this,
            ArchOpcode::X64SZero as u32 | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
            OperandGenerator::define_as_register(&raw mut g.base, node),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_i16x16_splat(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        let input = Operation::input(op, 0);
        if X64OperandGenerator::can_be_immediate(&raw mut g, input)
            && X64OperandGenerator::get_immediate_integer_value(&raw mut g, input) == 0
        {
            Self::emit_u32(
                this,
                ArchOpcode::X64SZero as u32 | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand(
                this,
                ArchOpcode::X64ISplat as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L16)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_(&raw mut g.base, input),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i16x8_splat(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        let input = Operation::input(op, 0);
        if X64OperandGenerator::can_be_immediate(&raw mut g, input)
            && X64OperandGenerator::get_immediate_integer_value(&raw mut g, input) == 0
        {
            Self::emit_u32(
                this,
                ArchOpcode::X64SZero as u32 | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand(
                this,
                ArchOpcode::X64ISplat as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L16)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_(&raw mut g.base, input),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i32x4_splat(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        let input = Operation::input(op, 0);
        if X64OperandGenerator::can_be_immediate(&raw mut g, input)
            && X64OperandGenerator::get_immediate_integer_value(&raw mut g, input) == 0
        {
            Self::emit_u32(
                this,
                ArchOpcode::X64SZero as u32 | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand(
                this,
                ArchOpcode::X64ISplat as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L32)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_(&raw mut g.base, input),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i32x8_splat(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        let input = Operation::input(op, 0);
        if X64OperandGenerator::can_be_immediate(&raw mut g, input)
            && X64OperandGenerator::get_immediate_integer_value(&raw mut g, input) == 0
        {
            Self::emit_u32(
                this,
                ArchOpcode::X64SZero as u32 | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand(
                this,
                ArchOpcode::X64ISplat as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L32)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_(&raw mut g.base, input),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i64x2_splat(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        let input = Operation::input(op, 0);
        if X64OperandGenerator::can_be_immediate(&raw mut g, input)
            && X64OperandGenerator::get_immediate_integer_value(&raw mut g, input) == 0
        {
            Self::emit_u32(
                this,
                ArchOpcode::X64SZero as u32 | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand(
                this,
                ArchOpcode::X64ISplat as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L64)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_(&raw mut g.base, input),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i64x4_splat(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        let input = Operation::input(op, 0);
        if X64OperandGenerator::can_be_immediate(&raw mut g, input)
            && X64OperandGenerator::get_immediate_integer_value(&raw mut g, input) == 0
        {
            Self::emit_u32(
                this,
                ArchOpcode::X64SZero as u32 | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand(
                this,
                ArchOpcode::X64ISplat as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L64)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_(&raw mut g.base, input),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i8x16_splat(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        let input = Operation::input(op, 0);
        if X64OperandGenerator::can_be_immediate(&raw mut g, input)
            && X64OperandGenerator::get_immediate_integer_value(&raw mut g, input) == 0
        {
            Self::emit_u32(
                this,
                ArchOpcode::X64SZero as u32 | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand(
                this,
                ArchOpcode::X64ISplat as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L8)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_(&raw mut g.base, input),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i8x32_splat(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        let input = Operation::input(op, 0);
        if X64OperandGenerator::can_be_immediate(&raw mut g, input)
            && X64OperandGenerator::get_immediate_integer_value(&raw mut g, input) == 0
        {
            Self::emit_u32(
                this,
                ArchOpcode::X64SZero as u32 | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand(
                this,
                ArchOpcode::X64ISplat as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L8)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_(&raw mut g.base, input),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_f64x2_splat(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.cast::<Simd128SplatOp>(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand(
            this,
            ArchOpcode::X64FSplat as u32
                | BitFieldLaneSize::encode_lane_size(LaneSize::L64)
                | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
            OperandGenerator::define_as_register(&raw mut g.base, node),
            OperandGenerator::use_(&raw mut g.base, Simd128SplatOp::input(op).base),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_f32x4_splat(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.cast::<Simd128SplatOp>(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand(
            this,
            ArchOpcode::X64FSplat as u32
                | BitFieldLaneSize::encode_lane_size(LaneSize::L32)
                | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
            OperandGenerator::define_as_register(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Simd128SplatOp::input(op).base),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_f16x8_splat(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.cast::<Simd128SplatOp>(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand(
            this,
            ArchOpcode::X64FSplat as u32
                | BitFieldLaneSize::encode_lane_size(LaneSize::L16)
                | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
            OperandGenerator::define_as_register(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Simd128SplatOp::input(op).base),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_f64x4_splat(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.cast::<Simd256SplatOp>(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand(
            this,
            ArchOpcode::X64FSplat as u32
                | BitFieldLaneSize::encode_lane_size(LaneSize::L64)
                | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
            OperandGenerator::define_as_register(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Simd256SplatOp::input(op)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_f32x8_splat(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.cast::<Simd256SplatOp>(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand(
            this,
            ArchOpcode::X64FSplat as u32
                | BitFieldLaneSize::encode_lane_size(LaneSize::L32)
                | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
            OperandGenerator::define_as_register(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Simd256SplatOp::input(op)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_f16x16_splat(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.cast::<Simd256SplatOp>(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand(
            this,
            ArchOpcode::X64FSplat as u32
                | BitFieldLaneSize::encode_lane_size(LaneSize::L16)
                | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
            OperandGenerator::define_as_register(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Simd256SplatOp::input(op)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_f64x2_extract_lane(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.cast::<Simd128ExtractLaneOp>(VAnyOrNone::from_op_index(node));
        let lane = (*op).lane as i32;
        Self::emit_u32_instruction_operand_instruction_operand(
            this,
            ArchOpcode::X64FExtractLane as u32
                | BitFieldLaneSize::encode_lane_size(LaneSize::L64)
                | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
            OperandGenerator::define_as_register(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Simd128ExtractLaneOp::input(op).base),
            OperandGenerator::use_immediate(&raw mut g.base, lane),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_f32x4_extract_lane(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.cast::<Simd128ExtractLaneOp>(VAnyOrNone::from_op_index(node));
        let lane = (*op).lane as i32;
        Self::emit_u32_instruction_operand_instruction_operand(
            this,
            ArchOpcode::X64FExtractLane as u32
                | BitFieldLaneSize::encode_lane_size(LaneSize::L32)
                | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
            OperandGenerator::define_as_register(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Simd128ExtractLaneOp::input(op).base),
            OperandGenerator::use_immediate(&raw mut g.base, lane),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_f16x8_extract_lane(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.cast::<Simd128ExtractLaneOp>(VAnyOrNone::from_op_index(node));
        let lane = (*op).lane as i32;
        Self::emit_u32_instruction_operand_instruction_operand(
            this,
            ArchOpcode::X64FExtractLane as u32
                | BitFieldLaneSize::encode_lane_size(LaneSize::L16)
                | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
            OperandGenerator::define_as_register(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Simd128ExtractLaneOp::input(op).base),
            OperandGenerator::use_immediate(&raw mut g.base, lane),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_i64x2_extract_lane(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.cast::<Simd128ExtractLaneOp>(VAnyOrNone::from_op_index(node));
        let lane = (*op).lane as i32;
        Self::emit_u32_instruction_operand_instruction_operand(
            this,
            ArchOpcode::X64IExtractLane as u32
                | BitFieldLaneSize::encode_lane_size(LaneSize::L64)
                | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
            OperandGenerator::define_as_register(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Simd128ExtractLaneOp::input(op).base),
            OperandGenerator::use_immediate(&raw mut g.base, lane),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_i32x4_extract_lane(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.cast::<Simd128ExtractLaneOp>(VAnyOrNone::from_op_index(node));
        let lane = (*op).lane as i32;
        Self::emit_u32_instruction_operand_instruction_operand(
            this,
            ArchOpcode::X64IExtractLane as u32
                | BitFieldLaneSize::encode_lane_size(LaneSize::L32)
                | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
            OperandGenerator::define_as_register(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Simd128ExtractLaneOp::input(op).base),
            OperandGenerator::use_immediate(&raw mut g.base, lane),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_i16x8_extract_lane_s(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.cast::<Simd128ExtractLaneOp>(VAnyOrNone::from_op_index(node));
        let lane = (*op).lane as i32;
        Self::emit_u32_instruction_operand_instruction_operand(
            this,
            ArchOpcode::X64IExtractLaneS as u32
                | BitFieldLaneSize::encode_lane_size(LaneSize::L16)
                | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
            OperandGenerator::define_as_register(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Simd128ExtractLaneOp::input(op).base),
            OperandGenerator::use_immediate(&raw mut g.base, lane),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_i8x16_extract_lane_s(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.cast::<Simd128ExtractLaneOp>(VAnyOrNone::from_op_index(node));
        let lane = (*op).lane as i32;
        Self::emit_u32_instruction_operand_instruction_operand(
            this,
            ArchOpcode::X64IExtractLaneS as u32
                | BitFieldLaneSize::encode_lane_size(LaneSize::L8)
                | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
            OperandGenerator::define_as_register(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Simd128ExtractLaneOp::input(op).base),
            OperandGenerator::use_immediate(&raw mut g.base, lane),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_i16x8_extract_lane_u(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.cast::<Simd128ExtractLaneOp>(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand_instruction_operand(
            this,
            ArchOpcode::X64Pextrw as u32,
            OperandGenerator::define_as_register(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Simd128ExtractLaneOp::input(op).base),
            OperandGenerator::use_immediate(&raw mut g.base, (*op).lane as i32),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_i8x16_extract_lane_u(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.cast::<Simd128ExtractLaneOp>(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand_instruction_operand(
            this,
            ArchOpcode::X64Pextrb as u32,
            OperandGenerator::define_as_register(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Simd128ExtractLaneOp::input(op).base),
            OperandGenerator::use_immediate(&raw mut g.base, (*op).lane as i32),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_f16x8_replace_lane(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.cast::<Simd128ReplaceLaneOp>(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand_instruction_operand_instruction_operand(
            this,
            ArchOpcode::X64FReplaceLane as u32
                | BitFieldLaneSize::encode_lane_size(LaneSize::L16)
                | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
            OperandGenerator::define_same_as_first(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Simd128ReplaceLaneOp::into(op).base),
            OperandGenerator::use_immediate(&raw mut g.base, (*op).lane as i32),
            OperandGenerator::use_register(&raw mut g.base, Simd128ReplaceLaneOp::new_lane(op).base),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_f32x4_replace_lane(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.cast::<Simd128ReplaceLaneOp>(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand_instruction_operand_instruction_operand(
            this,
            ArchOpcode::X64FReplaceLane as u32
                | BitFieldLaneSize::encode_lane_size(LaneSize::L32)
                | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
            OperandGenerator::define_same_as_first(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Simd128ReplaceLaneOp::into(op).base),
            OperandGenerator::use_immediate(&raw mut g.base, (*op).lane as i32),
            OperandGenerator::use_(&raw mut g.base, Simd128ReplaceLaneOp::new_lane(op).base),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_f64x2_replace_lane(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        // When no-AVX, define dst == src to save a move.
        let dst: InstructionOperand = if Self::is_supported(this, CpuFeature::AVX) {
            OperandGenerator::define_as_register(&raw mut g.base, node)
        } else {
            OperandGenerator::define_same_as_first(&raw mut g.base, node)
        };
        let op = (*this).base.cast::<Simd128ReplaceLaneOp>(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand_instruction_operand_instruction_operand(
            this,
            ArchOpcode::X64FReplaceLane as u32
                | BitFieldLaneSize::encode_lane_size(LaneSize::L64)
                | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
            dst,
            OperandGenerator::use_register(&raw mut g.base, Simd128ReplaceLaneOp::into(op).base),
            OperandGenerator::use_immediate(&raw mut g.base, (*op).lane as i32),
            OperandGenerator::use_register(&raw mut g.base, Simd128ReplaceLaneOp::new_lane(op).base),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_i16x8_replace_lane(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.cast::<Simd128ReplaceLaneOp>(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand_instruction_operand_instruction_operand(
            this,
            ArchOpcode::X64Pinsrw as u32,
            OperandGenerator::define_as_register(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Simd128ReplaceLaneOp::into(op).base),
            OperandGenerator::use_immediate(&raw mut g.base, (*op).lane as i32),
            OperandGenerator::use_(&raw mut g.base, Simd128ReplaceLaneOp::new_lane(op).base),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_i32x4_replace_lane(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.cast::<Simd128ReplaceLaneOp>(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand_instruction_operand_instruction_operand(
            this,
            ArchOpcode::X64Pinsrd as u32,
            OperandGenerator::define_as_register(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Simd128ReplaceLaneOp::into(op).base),
            OperandGenerator::use_immediate(&raw mut g.base, (*op).lane as i32),
            OperandGenerator::use_(&raw mut g.base, Simd128ReplaceLaneOp::new_lane(op).base),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_i64x2_replace_lane(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.cast::<Simd128ReplaceLaneOp>(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand_instruction_operand_instruction_operand(
            this,
            ArchOpcode::X64Pinsrq as u32,
            OperandGenerator::define_as_register(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Simd128ReplaceLaneOp::into(op).base),
            OperandGenerator::use_immediate(&raw mut g.base, (*op).lane as i32),
            OperandGenerator::use_(&raw mut g.base, Simd128ReplaceLaneOp::new_lane(op).base),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_i8x16_replace_lane(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.cast::<Simd128ReplaceLaneOp>(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand_instruction_operand_instruction_operand(
            this,
            ArchOpcode::X64Pinsrb as u32,
            OperandGenerator::define_as_register(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Simd128ReplaceLaneOp::into(op).base),
            OperandGenerator::use_immediate(&raw mut g.base, (*op).lane as i32),
            OperandGenerator::use_(&raw mut g.base, Simd128ReplaceLaneOp::new_lane(op).base),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_i16x16_shl(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        let dst: InstructionOperand = if Self::is_supported(this, CpuFeature::AVX) {
            OperandGenerator::define_as_register(&raw mut g.base, node)
        } else {
            OperandGenerator::define_same_as_first(&raw mut g.base, node)
        };
        if X64OperandGenerator::can_be_immediate(&raw mut g, Operation::input(op, 1)) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IShl as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L16)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                dst,
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_immediate_op_index(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IShl as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L16)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                dst,
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i16x16_shr_s(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        let dst: InstructionOperand = if Self::is_supported(this, CpuFeature::AVX) {
            OperandGenerator::define_as_register(&raw mut g.base, node)
        } else {
            OperandGenerator::define_same_as_first(&raw mut g.base, node)
        };
        if X64OperandGenerator::can_be_immediate(&raw mut g, Operation::input(op, 1)) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IShrS as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L16)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                dst,
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_immediate_op_index(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IShrS as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L16)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                dst,
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i16x16_shr_u(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        let dst: InstructionOperand = if Self::is_supported(this, CpuFeature::AVX) {
            OperandGenerator::define_as_register(&raw mut g.base, node)
        } else {
            OperandGenerator::define_same_as_first(&raw mut g.base, node)
        };
        if X64OperandGenerator::can_be_immediate(&raw mut g, Operation::input(op, 1)) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IShrU as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L16)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                dst,
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_immediate_op_index(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IShrU as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L16)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                dst,
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i16x8_shl(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        let dst: InstructionOperand = if Self::is_supported(this, CpuFeature::AVX) {
            OperandGenerator::define_as_register(&raw mut g.base, node)
        } else {
            OperandGenerator::define_same_as_first(&raw mut g.base, node)
        };
        if X64OperandGenerator::can_be_immediate(&raw mut g, Operation::input(op, 1)) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IShl as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L16)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                dst,
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_immediate_op_index(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IShl as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L16)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                dst,
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i16x8_shr_s(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        let dst: InstructionOperand = if Self::is_supported(this, CpuFeature::AVX) {
            OperandGenerator::define_as_register(&raw mut g.base, node)
        } else {
            OperandGenerator::define_same_as_first(&raw mut g.base, node)
        };
        if X64OperandGenerator::can_be_immediate(&raw mut g, Operation::input(op, 1)) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IShrS as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L16)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                dst,
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_immediate_op_index(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IShrS as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L16)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                dst,
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i16x8_shr_u(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        let dst: InstructionOperand = if Self::is_supported(this, CpuFeature::AVX) {
            OperandGenerator::define_as_register(&raw mut g.base, node)
        } else {
            OperandGenerator::define_same_as_first(&raw mut g.base, node)
        };
        if X64OperandGenerator::can_be_immediate(&raw mut g, Operation::input(op, 1)) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IShrU as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L16)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                dst,
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_immediate_op_index(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IShrU as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L16)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                dst,
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i32x4_shl(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        let dst: InstructionOperand = if Self::is_supported(this, CpuFeature::AVX) {
            OperandGenerator::define_as_register(&raw mut g.base, node)
        } else {
            OperandGenerator::define_same_as_first(&raw mut g.base, node)
        };
        if X64OperandGenerator::can_be_immediate(&raw mut g, Operation::input(op, 1)) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IShl as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L32)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                dst,
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_immediate_op_index(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IShl as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L32)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                dst,
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i32x4_shr_s(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        let dst: InstructionOperand = if Self::is_supported(this, CpuFeature::AVX) {
            OperandGenerator::define_as_register(&raw mut g.base, node)
        } else {
            OperandGenerator::define_same_as_first(&raw mut g.base, node)
        };
        if X64OperandGenerator::can_be_immediate(&raw mut g, Operation::input(op, 1)) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IShrS as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L32)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                dst,
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_immediate_op_index(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IShrS as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L32)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                dst,
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i32x4_shr_u(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        let dst: InstructionOperand = if Self::is_supported(this, CpuFeature::AVX) {
            OperandGenerator::define_as_register(&raw mut g.base, node)
        } else {
            OperandGenerator::define_same_as_first(&raw mut g.base, node)
        };
        if X64OperandGenerator::can_be_immediate(&raw mut g, Operation::input(op, 1)) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IShrU as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L32)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                dst,
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_immediate_op_index(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IShrU as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L32)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                dst,
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i32x8_shl(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        let dst: InstructionOperand = if Self::is_supported(this, CpuFeature::AVX) {
            OperandGenerator::define_as_register(&raw mut g.base, node)
        } else {
            OperandGenerator::define_same_as_first(&raw mut g.base, node)
        };
        if X64OperandGenerator::can_be_immediate(&raw mut g, Operation::input(op, 1)) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IShl as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L32)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                dst,
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_immediate_op_index(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IShl as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L32)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                dst,
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i32x8_shr_s(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        let dst: InstructionOperand = if Self::is_supported(this, CpuFeature::AVX) {
            OperandGenerator::define_as_register(&raw mut g.base, node)
        } else {
            OperandGenerator::define_same_as_first(&raw mut g.base, node)
        };
        if X64OperandGenerator::can_be_immediate(&raw mut g, Operation::input(op, 1)) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IShrS as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L32)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                dst,
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_immediate_op_index(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IShrS as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L32)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                dst,
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i32x8_shr_u(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        let dst: InstructionOperand = if Self::is_supported(this, CpuFeature::AVX) {
            OperandGenerator::define_as_register(&raw mut g.base, node)
        } else {
            OperandGenerator::define_same_as_first(&raw mut g.base, node)
        };
        if X64OperandGenerator::can_be_immediate(&raw mut g, Operation::input(op, 1)) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IShrU as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L32)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                dst,
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_immediate_op_index(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IShrU as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L32)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                dst,
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i64x2_shl(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        let dst: InstructionOperand = if Self::is_supported(this, CpuFeature::AVX) {
            OperandGenerator::define_as_register(&raw mut g.base, node)
        } else {
            OperandGenerator::define_same_as_first(&raw mut g.base, node)
        };
        if X64OperandGenerator::can_be_immediate(&raw mut g, Operation::input(op, 1)) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IShl as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L64)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                dst,
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_immediate_op_index(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IShl as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L64)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                dst,
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i64x2_shr_u(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        let dst: InstructionOperand = if Self::is_supported(this, CpuFeature::AVX) {
            OperandGenerator::define_as_register(&raw mut g.base, node)
        } else {
            OperandGenerator::define_same_as_first(&raw mut g.base, node)
        };
        if X64OperandGenerator::can_be_immediate(&raw mut g, Operation::input(op, 1)) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IShrU as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L64)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                dst,
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_immediate_op_index(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IShrU as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L64)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                dst,
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i64x4_shl(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        let dst: InstructionOperand = if Self::is_supported(this, CpuFeature::AVX) {
            OperandGenerator::define_as_register(&raw mut g.base, node)
        } else {
            OperandGenerator::define_same_as_first(&raw mut g.base, node)
        };
        if X64OperandGenerator::can_be_immediate(&raw mut g, Operation::input(op, 1)) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IShl as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L64)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                dst,
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_immediate_op_index(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IShl as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L64)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                dst,
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i64x4_shr_u(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        let dst: InstructionOperand = if Self::is_supported(this, CpuFeature::AVX) {
            OperandGenerator::define_as_register(&raw mut g.base, node)
        } else {
            OperandGenerator::define_same_as_first(&raw mut g.base, node)
        };
        if X64OperandGenerator::can_be_immediate(&raw mut g, Operation::input(op, 1)) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IShrU as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L64)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                dst,
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_immediate_op_index(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IShrU as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L64)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                dst,
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i8x16_shl(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        let output: InstructionOperand = if Self::is_supported(this, CpuFeature::AVX) {
            OperandGenerator::use_register(&raw mut g.base, node)
        } else {
            OperandGenerator::define_same_as_first(&raw mut g.base, node)
        };
        if X64OperandGenerator::can_be_immediate(&raw mut g, Operation::input(op, 1)) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IShl as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L8)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                output,
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_immediate_op_index(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            let mut temps: [InstructionOperand; 1] = [OperandGenerator::temp_simd128_register(&raw mut g.base)];
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IShl as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L8)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                output,
                OperandGenerator::use_unique_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_unique_register(&raw mut g.base, Operation::input(op, 1)),
                rt::len(&raw const temps),
                &raw mut temps as *mut InstructionOperand,
            );
        }
    }

    pub unsafe fn visit_i8x16_shr_s(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        let output: InstructionOperand = if Self::is_supported(this, CpuFeature::AVX) {
            OperandGenerator::use_register(&raw mut g.base, node)
        } else {
            OperandGenerator::define_same_as_first(&raw mut g.base, node)
        };
        if X64OperandGenerator::can_be_immediate(&raw mut g, Operation::input(op, 1)) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IShrS as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L8)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                output,
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_immediate_op_index(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            let mut temps: [InstructionOperand; 1] = [OperandGenerator::temp_simd128_register(&raw mut g.base)];
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IShrS as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L8)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                output,
                OperandGenerator::use_unique_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_unique_register(&raw mut g.base, Operation::input(op, 1)),
                rt::len(&raw const temps),
                &raw mut temps as *mut InstructionOperand,
            );
        }
    }

    pub unsafe fn visit_i8x16_shr_u(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        let output: InstructionOperand = if Self::is_supported(this, CpuFeature::AVX) {
            OperandGenerator::use_register(&raw mut g.base, node)
        } else {
            OperandGenerator::define_same_as_first(&raw mut g.base, node)
        };
        if X64OperandGenerator::can_be_immediate(&raw mut g, Operation::input(op, 1)) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IShrU as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L8)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                output,
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_immediate_op_index(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            let mut temps: [InstructionOperand; 1] = [OperandGenerator::temp_simd128_register(&raw mut g.base)];
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IShrU as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L8)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                output,
                OperandGenerator::use_unique_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_unique_register(&raw mut g.base, Operation::input(op, 1)),
                rt::len(&raw const temps),
                &raw mut temps as *mut InstructionOperand,
            );
        }
    }

    pub unsafe fn visit_f16x8_demote_f32x4_zero(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand(
            this,
            ArchOpcode::X64F16x8DemoteF32x4Zero as u32,
            OperandGenerator::define_as_register(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_f16x8_s_convert_i16x8(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand(
            this,
            ArchOpcode::X64F16x8SConvertI16x8 as u32,
            OperandGenerator::define_as_register(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_f16x8_u_convert_i16x8(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand(
            this,
            ArchOpcode::X64F16x8UConvertI16x8 as u32,
            OperandGenerator::define_as_register(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_f32x4_demote_f64x2_zero(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand(
            this,
            ArchOpcode::X64F32x4DemoteF64x2Zero as u32,
            OperandGenerator::define_as_register(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_f32x4_promote_low_f16x8(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand(
            this,
            ArchOpcode::X64F32x4PromoteLowF16x8 as u32,
            OperandGenerator::define_as_register(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_f32x4_s_convert_i32x4(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand(
            this,
            ArchOpcode::X64F32x4SConvertI32x4 as u32,
            OperandGenerator::define_as_register(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_f32x8_s_convert_i32x8(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand(
            this,
            ArchOpcode::X64F32x8SConvertI32x8 as u32,
            OperandGenerator::define_as_register(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_f64x2_convert_low_i32x4_s(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand(
            this,
            ArchOpcode::X64F64x2ConvertLowI32x4S as u32,
            OperandGenerator::define_as_register(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_i16x16_s_convert_i8x16(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand(
            this,
            ArchOpcode::X64I16x16SConvertI8x16 as u32,
            OperandGenerator::define_as_register(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_i16x16_u_convert_i8x16(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand(
            this,
            ArchOpcode::X64I16x16UConvertI8x16 as u32,
            OperandGenerator::define_as_register(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_i16x8_s_convert_f16x8(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand(
            this,
            ArchOpcode::X64I16x8SConvertF16x8 as u32,
            OperandGenerator::define_as_register(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_i16x8_s_convert_i8x16_high(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand(
            this,
            ArchOpcode::X64I16x8SConvertI8x16High as u32,
            OperandGenerator::define_as_register(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_i16x8_s_convert_i8x16_low(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand(
            this,
            ArchOpcode::X64I16x8SConvertI8x16Low as u32,
            OperandGenerator::define_as_register(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_i16x8_u_convert_f16x8(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand(
            this,
            ArchOpcode::X64I16x8UConvertF16x8 as u32,
            OperandGenerator::define_as_register(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_i16x8_u_convert_i8x16_high(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand(
            this,
            ArchOpcode::X64I16x8UConvertI8x16High as u32,
            OperandGenerator::define_as_register(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_i16x8_u_convert_i8x16_low(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand(
            this,
            ArchOpcode::X64I16x8UConvertI8x16Low as u32,
            OperandGenerator::define_as_register(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_i32x4_s_convert_i16x8_high(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand(
            this,
            ArchOpcode::X64I32x4SConvertI16x8High as u32,
            OperandGenerator::define_as_register(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_i32x4_s_convert_i16x8_low(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand(
            this,
            ArchOpcode::X64I32x4SConvertI16x8Low as u32,
            OperandGenerator::define_as_register(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_i32x4_u_convert_i16x8_high(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand(
            this,
            ArchOpcode::X64I32x4UConvertI16x8High as u32,
            OperandGenerator::define_as_register(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_i32x4_u_convert_i16x8_low(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand(
            this,
            ArchOpcode::X64I32x4UConvertI16x8Low as u32,
            OperandGenerator::define_as_register(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_i32x8_s_convert_i16x8(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand(
            this,
            ArchOpcode::X64I32x8SConvertI16x8 as u32,
            OperandGenerator::define_as_register(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_i32x8_u_convert_i16x8(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand(
            this,
            ArchOpcode::X64I32x8UConvertI16x8 as u32,
            OperandGenerator::define_as_register(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_i64x2_s_convert_i32x4_high(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand(
            this,
            ArchOpcode::X64I64x2SConvertI32x4High as u32,
            OperandGenerator::define_as_register(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_i64x2_s_convert_i32x4_low(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand(
            this,
            ArchOpcode::X64I64x2SConvertI32x4Low as u32,
            OperandGenerator::define_as_register(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_i64x2_u_convert_i32x4_high(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand(
            this,
            ArchOpcode::X64I64x2UConvertI32x4High as u32,
            OperandGenerator::define_as_register(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_i64x2_u_convert_i32x4_low(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand(
            this,
            ArchOpcode::X64I64x2UConvertI32x4Low as u32,
            OperandGenerator::define_as_register(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_i64x4_s_convert_i32x4(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand(
            this,
            ArchOpcode::X64I64x4SConvertI32x4 as u32,
            OperandGenerator::define_as_register(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_i64x4_u_convert_i32x4(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand(
            this,
            ArchOpcode::X64I64x4UConvertI32x4 as u32,
            OperandGenerator::define_as_register(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_f16x8_abs(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand(
            this,
            ArchOpcode::X64FAbs as u32
                | BitFieldLaneSize::encode_lane_size(LaneSize::L16)
                | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
            OperandGenerator::define_as_register(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_f16x8_neg(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand(
            this,
            ArchOpcode::X64FNeg as u32
                | BitFieldLaneSize::encode_lane_size(LaneSize::L16)
                | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
            OperandGenerator::define_as_register(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_f16x8_sqrt(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand(
            this,
            ArchOpcode::X64FSqrt as u32
                | BitFieldLaneSize::encode_lane_size(LaneSize::L16)
                | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
            OperandGenerator::define_as_register(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_f32x4_abs(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand(
            this,
            ArchOpcode::X64FAbs as u32
                | BitFieldLaneSize::encode_lane_size(LaneSize::L32)
                | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
            OperandGenerator::define_as_register(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_f32x4_neg(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand(
            this,
            ArchOpcode::X64FNeg as u32
                | BitFieldLaneSize::encode_lane_size(LaneSize::L32)
                | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
            OperandGenerator::define_as_register(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_f32x4_sqrt(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand(
            this,
            ArchOpcode::X64FSqrt as u32
                | BitFieldLaneSize::encode_lane_size(LaneSize::L32)
                | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
            OperandGenerator::define_as_register(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_f32x8_abs(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand(
            this,
            ArchOpcode::X64FAbs as u32
                | BitFieldLaneSize::encode_lane_size(LaneSize::L32)
                | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
            OperandGenerator::define_as_register(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_f32x8_neg(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand(
            this,
            ArchOpcode::X64FNeg as u32
                | BitFieldLaneSize::encode_lane_size(LaneSize::L32)
                | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
            OperandGenerator::define_as_register(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_f32x8_sqrt(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand(
            this,
            ArchOpcode::X64FSqrt as u32
                | BitFieldLaneSize::encode_lane_size(LaneSize::L32)
                | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
            OperandGenerator::define_as_register(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_f64x2_sqrt(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand(
            this,
            ArchOpcode::X64FSqrt as u32
                | BitFieldLaneSize::encode_lane_size(LaneSize::L64)
                | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
            OperandGenerator::define_as_register(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_f64x4_abs(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand(
            this,
            ArchOpcode::X64FAbs as u32
                | BitFieldLaneSize::encode_lane_size(LaneSize::L64)
                | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
            OperandGenerator::define_as_register(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_f64x4_neg(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand(
            this,
            ArchOpcode::X64FNeg as u32
                | BitFieldLaneSize::encode_lane_size(LaneSize::L64)
                | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
            OperandGenerator::define_as_register(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_f64x4_sqrt(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand(
            this,
            ArchOpcode::X64FSqrt as u32
                | BitFieldLaneSize::encode_lane_size(LaneSize::L64)
                | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
            OperandGenerator::define_as_register(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_i16x16_abs(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand(
            this,
            ArchOpcode::X64IAbs as u32
                | BitFieldLaneSize::encode_lane_size(LaneSize::L16)
                | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
            OperandGenerator::define_as_register(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_i16x16_neg(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand(
            this,
            ArchOpcode::X64INeg as u32
                | BitFieldLaneSize::encode_lane_size(LaneSize::L16)
                | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
            OperandGenerator::define_as_register(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_i16x8_abs(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand(
            this,
            ArchOpcode::X64IAbs as u32
                | BitFieldLaneSize::encode_lane_size(LaneSize::L16)
                | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
            OperandGenerator::define_as_register(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_i16x8_all_true(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand(
            this,
            ArchOpcode::X64IAllTrue as u32
                | BitFieldLaneSize::encode_lane_size(LaneSize::L16)
                | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
            OperandGenerator::define_as_register(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_i16x8_bit_mask(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand(
            this,
            ArchOpcode::X64IBitMask as u32
                | BitFieldLaneSize::encode_lane_size(LaneSize::L16)
                | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
            OperandGenerator::define_as_register(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_i16x8_neg(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand(
            this,
            ArchOpcode::X64INeg as u32
                | BitFieldLaneSize::encode_lane_size(LaneSize::L16)
                | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
            OperandGenerator::define_as_register(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_i32x4_abs(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand(
            this,
            ArchOpcode::X64IAbs as u32
                | BitFieldLaneSize::encode_lane_size(LaneSize::L32)
                | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
            OperandGenerator::define_as_register(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_i32x4_all_true(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand(
            this,
            ArchOpcode::X64IAllTrue as u32
                | BitFieldLaneSize::encode_lane_size(LaneSize::L32)
                | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
            OperandGenerator::define_as_register(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_i32x4_bit_mask(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand(
            this,
            ArchOpcode::X64IBitMask as u32
                | BitFieldLaneSize::encode_lane_size(LaneSize::L32)
                | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
            OperandGenerator::define_as_register(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_i32x4_neg(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand(
            this,
            ArchOpcode::X64INeg as u32
                | BitFieldLaneSize::encode_lane_size(LaneSize::L32)
                | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
            OperandGenerator::define_as_register(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_i32x8_abs(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand(
            this,
            ArchOpcode::X64IAbs as u32
                | BitFieldLaneSize::encode_lane_size(LaneSize::L32)
                | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
            OperandGenerator::define_as_register(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_i32x8_neg(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand(
            this,
            ArchOpcode::X64INeg as u32
                | BitFieldLaneSize::encode_lane_size(LaneSize::L32)
                | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
            OperandGenerator::define_as_register(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_i64x2_all_true(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand(
            this,
            ArchOpcode::X64IAllTrue as u32
                | BitFieldLaneSize::encode_lane_size(LaneSize::L64)
                | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
            OperandGenerator::define_as_register(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_i64x2_bit_mask(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand(
            this,
            ArchOpcode::X64IBitMask as u32
                | BitFieldLaneSize::encode_lane_size(LaneSize::L64)
                | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
            OperandGenerator::define_as_register(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_i8x16_abs(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand(
            this,
            ArchOpcode::X64IAbs as u32
                | BitFieldLaneSize::encode_lane_size(LaneSize::L8)
                | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
            OperandGenerator::define_as_register(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_i8x16_all_true(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand(
            this,
            ArchOpcode::X64IAllTrue as u32
                | BitFieldLaneSize::encode_lane_size(LaneSize::L8)
                | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
            OperandGenerator::define_as_register(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_i8x16_bit_mask(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand(
            this,
            ArchOpcode::X64IBitMask as u32
                | BitFieldLaneSize::encode_lane_size(LaneSize::L8)
                | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
            OperandGenerator::define_as_register(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_i8x16_neg(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand(
            this,
            ArchOpcode::X64INeg as u32
                | BitFieldLaneSize::encode_lane_size(LaneSize::L8)
                | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
            OperandGenerator::define_as_register(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_i8x32_abs(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand(
            this,
            ArchOpcode::X64IAbs as u32
                | BitFieldLaneSize::encode_lane_size(LaneSize::L8)
                | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
            OperandGenerator::define_as_register(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_i8x32_neg(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand(
            this,
            ArchOpcode::X64INeg as u32
                | BitFieldLaneSize::encode_lane_size(LaneSize::L8)
                | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
            OperandGenerator::define_as_register(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_s128_not(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand(
            this,
            ArchOpcode::X64SNot as u32
                | BitFieldLaneSize::encode_lane_size(LaneSize::L8)
                | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
            OperandGenerator::define_as_register(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_s256_not(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand(
            this,
            ArchOpcode::X64SNot as u32
                | BitFieldLaneSize::encode_lane_size(LaneSize::L8)
                | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
            OperandGenerator::define_as_register(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_f32x4_max(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand_instruction_operand(
            this,
            ArchOpcode::X64FMax as u32
                | BitFieldLaneSize::encode_lane_size(LaneSize::L32)
                | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
            OperandGenerator::define_same_as_first(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_f32x4_min(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand_instruction_operand(
            this,
            ArchOpcode::X64FMin as u32
                | BitFieldLaneSize::encode_lane_size(LaneSize::L32)
                | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
            OperandGenerator::define_same_as_first(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_f32x8_max(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand_instruction_operand(
            this,
            ArchOpcode::X64FMax as u32
                | BitFieldLaneSize::encode_lane_size(LaneSize::L32)
                | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
            OperandGenerator::define_same_as_first(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_f32x8_min(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand_instruction_operand(
            this,
            ArchOpcode::X64FMin as u32
                | BitFieldLaneSize::encode_lane_size(LaneSize::L32)
                | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
            OperandGenerator::define_same_as_first(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_f64x2_max(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand_instruction_operand(
            this,
            ArchOpcode::X64FMax as u32
                | BitFieldLaneSize::encode_lane_size(LaneSize::L64)
                | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
            OperandGenerator::define_same_as_first(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_f64x2_min(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand_instruction_operand(
            this,
            ArchOpcode::X64FMin as u32
                | BitFieldLaneSize::encode_lane_size(LaneSize::L64)
                | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
            OperandGenerator::define_same_as_first(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_f64x4_max(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand_instruction_operand(
            this,
            ArchOpcode::X64FMax as u32
                | BitFieldLaneSize::encode_lane_size(LaneSize::L64)
                | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
            OperandGenerator::define_same_as_first(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_f64x4_min(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand_instruction_operand(
            this,
            ArchOpcode::X64FMin as u32
                | BitFieldLaneSize::encode_lane_size(LaneSize::L64)
                | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
            OperandGenerator::define_same_as_first(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_i16x16_ge_s(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand_instruction_operand(
            this,
            ArchOpcode::X64IGeS as u32
                | BitFieldLaneSize::encode_lane_size(LaneSize::L16)
                | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
            OperandGenerator::define_same_as_first(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_i16x16_ge_u(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand_instruction_operand(
            this,
            ArchOpcode::X64IGeU as u32
                | BitFieldLaneSize::encode_lane_size(LaneSize::L16)
                | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
            OperandGenerator::define_same_as_first(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_i16x16_gt_u(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand_instruction_operand(
            this,
            ArchOpcode::X64IGtU as u32
                | BitFieldLaneSize::encode_lane_size(LaneSize::L16)
                | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
            OperandGenerator::define_same_as_first(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_i16x16_ne(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand_instruction_operand(
            this,
            ArchOpcode::X64INe as u32
                | BitFieldLaneSize::encode_lane_size(LaneSize::L16)
                | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
            OperandGenerator::define_same_as_first(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_i16x8_ge_s(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand_instruction_operand(
            this,
            ArchOpcode::X64IGeS as u32
                | BitFieldLaneSize::encode_lane_size(LaneSize::L16)
                | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
            OperandGenerator::define_same_as_first(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_i16x8_ge_u(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand_instruction_operand(
            this,
            ArchOpcode::X64IGeU as u32
                | BitFieldLaneSize::encode_lane_size(LaneSize::L16)
                | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
            OperandGenerator::define_same_as_first(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_i16x8_gt_u(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand_instruction_operand(
            this,
            ArchOpcode::X64IGtU as u32
                | BitFieldLaneSize::encode_lane_size(LaneSize::L16)
                | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
            OperandGenerator::define_same_as_first(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_i16x8_ne(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand_instruction_operand(
            this,
            ArchOpcode::X64INe as u32
                | BitFieldLaneSize::encode_lane_size(LaneSize::L16)
                | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
            OperandGenerator::define_same_as_first(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_i32x4_ge_s(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand_instruction_operand(
            this,
            ArchOpcode::X64IGeS as u32
                | BitFieldLaneSize::encode_lane_size(LaneSize::L32)
                | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
            OperandGenerator::define_same_as_first(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_i32x4_ge_u(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand_instruction_operand(
            this,
            ArchOpcode::X64IGeU as u32
                | BitFieldLaneSize::encode_lane_size(LaneSize::L32)
                | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
            OperandGenerator::define_same_as_first(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_i32x4_gt_u(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand_instruction_operand(
            this,
            ArchOpcode::X64IGtU as u32
                | BitFieldLaneSize::encode_lane_size(LaneSize::L32)
                | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
            OperandGenerator::define_same_as_first(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_i32x4_ne(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand_instruction_operand(
            this,
            ArchOpcode::X64INe as u32
                | BitFieldLaneSize::encode_lane_size(LaneSize::L32)
                | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
            OperandGenerator::define_same_as_first(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_i32x8_ge_s(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand_instruction_operand(
            this,
            ArchOpcode::X64IGeS as u32
                | BitFieldLaneSize::encode_lane_size(LaneSize::L32)
                | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
            OperandGenerator::define_same_as_first(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_i32x8_ge_u(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand_instruction_operand(
            this,
            ArchOpcode::X64IGeU as u32
                | BitFieldLaneSize::encode_lane_size(LaneSize::L32)
                | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
            OperandGenerator::define_same_as_first(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_i32x8_gt_u(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand_instruction_operand(
            this,
            ArchOpcode::X64IGtU as u32
                | BitFieldLaneSize::encode_lane_size(LaneSize::L32)
                | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
            OperandGenerator::define_same_as_first(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_i32x8_ne(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand_instruction_operand(
            this,
            ArchOpcode::X64INe as u32
                | BitFieldLaneSize::encode_lane_size(LaneSize::L32)
                | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
            OperandGenerator::define_same_as_first(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_i64x2_ne(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand_instruction_operand(
            this,
            ArchOpcode::X64INe as u32
                | BitFieldLaneSize::encode_lane_size(LaneSize::L64)
                | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
            OperandGenerator::define_same_as_first(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_i64x4_ne(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand_instruction_operand(
            this,
            ArchOpcode::X64INe as u32
                | BitFieldLaneSize::encode_lane_size(LaneSize::L64)
                | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
            OperandGenerator::define_same_as_first(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_i8x16_ge_s(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand_instruction_operand(
            this,
            ArchOpcode::X64IGeS as u32
                | BitFieldLaneSize::encode_lane_size(LaneSize::L8)
                | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
            OperandGenerator::define_same_as_first(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_i8x16_ge_u(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand_instruction_operand(
            this,
            ArchOpcode::X64IGeU as u32
                | BitFieldLaneSize::encode_lane_size(LaneSize::L8)
                | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
            OperandGenerator::define_same_as_first(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_i8x16_gt_u(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand_instruction_operand(
            this,
            ArchOpcode::X64IGtU as u32
                | BitFieldLaneSize::encode_lane_size(LaneSize::L8)
                | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
            OperandGenerator::define_same_as_first(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_i8x16_ne(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand_instruction_operand(
            this,
            ArchOpcode::X64INe as u32
                | BitFieldLaneSize::encode_lane_size(LaneSize::L8)
                | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
            OperandGenerator::define_same_as_first(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_i8x32_ge_s(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand_instruction_operand(
            this,
            ArchOpcode::X64IGeS as u32
                | BitFieldLaneSize::encode_lane_size(LaneSize::L8)
                | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
            OperandGenerator::define_same_as_first(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_i8x32_ge_u(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand_instruction_operand(
            this,
            ArchOpcode::X64IGeU as u32
                | BitFieldLaneSize::encode_lane_size(LaneSize::L8)
                | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
            OperandGenerator::define_same_as_first(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_i8x32_gt_u(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand_instruction_operand(
            this,
            ArchOpcode::X64IGtU as u32
                | BitFieldLaneSize::encode_lane_size(LaneSize::L8)
                | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
            OperandGenerator::define_same_as_first(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_i8x32_ne(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand_instruction_operand(
            this,
            ArchOpcode::X64INe as u32
                | BitFieldLaneSize::encode_lane_size(LaneSize::L8)
                | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
            OperandGenerator::define_same_as_first(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_i16x16_ext_mul_i8x16_s(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64I16x16ExtMulI8x16S as u32,
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64I16x16ExtMulI8x16S as u32,
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i16x16_ext_mul_i8x16_u(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64I16x16ExtMulI8x16U as u32,
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64I16x16ExtMulI8x16U as u32,
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i16x16_s_convert_i32x8(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64I16x16SConvertI32x8 as u32,
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64I16x16SConvertI32x8 as u32,
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i16x16_u_convert_i32x8(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64I16x16UConvertI32x8 as u32,
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64I16x16UConvertI32x8 as u32,
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i16x8_ext_mul_high_i8x16_s(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64I16x8ExtMulHighI8x16S as u32,
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64I16x8ExtMulHighI8x16S as u32,
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i16x8_ext_mul_high_i8x16_u(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64I16x8ExtMulHighI8x16U as u32,
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64I16x8ExtMulHighI8x16U as u32,
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i16x8_ext_mul_low_i8x16_s(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64I16x8ExtMulLowI8x16S as u32,
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64I16x8ExtMulLowI8x16S as u32,
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i16x8_ext_mul_low_i8x16_u(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64I16x8ExtMulLowI8x16U as u32,
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64I16x8ExtMulLowI8x16U as u32,
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i16x8_q15_mul_r_sat_s(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64I16x8Q15MulRSatS as u32,
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64I16x8Q15MulRSatS as u32,
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i16x8_relaxed_q15_mul_rs(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64I16x8RelaxedQ15MulRS as u32,
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64I16x8RelaxedQ15MulRS as u32,
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i16x8_s_convert_i32x4(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64I16x8SConvertI32x4 as u32,
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64I16x8SConvertI32x4 as u32,
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i16x8_u_convert_i32x4(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64I16x8UConvertI32x4 as u32,
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64I16x8UConvertI32x4 as u32,
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i32x4_dot_i16x8_s(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64I32x4DotI16x8S as u32,
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64I32x4DotI16x8S as u32,
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i32x4_ext_mul_high_i16x8_s(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64I32x4ExtMulHighI16x8S as u32,
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64I32x4ExtMulHighI16x8S as u32,
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i32x4_ext_mul_high_i16x8_u(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64I32x4ExtMulHighI16x8U as u32,
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64I32x4ExtMulHighI16x8U as u32,
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i32x4_ext_mul_low_i16x8_s(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64I32x4ExtMulLowI16x8S as u32,
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64I32x4ExtMulLowI16x8S as u32,
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i32x4_ext_mul_low_i16x8_u(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64I32x4ExtMulLowI16x8U as u32,
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64I32x4ExtMulLowI16x8U as u32,
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i32x8_dot_i16x16_s(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64I32x8DotI16x16S as u32,
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64I32x8DotI16x16S as u32,
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i32x8_ext_mul_i16x8_s(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64I32x8ExtMulI16x8S as u32,
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64I32x8ExtMulI16x8S as u32,
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i32x8_ext_mul_i16x8_u(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64I32x8ExtMulI16x8U as u32,
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64I32x8ExtMulI16x8U as u32,
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i64x2_ext_mul_high_i32x4_s(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64I64x2ExtMulHighI32x4S as u32,
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64I64x2ExtMulHighI32x4S as u32,
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i64x2_ext_mul_high_i32x4_u(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64I64x2ExtMulHighI32x4U as u32,
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64I64x2ExtMulHighI32x4U as u32,
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i64x2_ext_mul_low_i32x4_s(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64I64x2ExtMulLowI32x4S as u32,
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64I64x2ExtMulLowI32x4S as u32,
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i64x2_ext_mul_low_i32x4_u(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64I64x2ExtMulLowI32x4U as u32,
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64I64x2ExtMulLowI32x4U as u32,
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i64x4_ext_mul_i32x4_s(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64I64x4ExtMulI32x4S as u32,
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64I64x4ExtMulI32x4S as u32,
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i64x4_ext_mul_i32x4_u(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64I64x4ExtMulI32x4U as u32,
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64I64x4ExtMulI32x4U as u32,
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i8x16_s_convert_i16x8(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64I8x16SConvertI16x8 as u32,
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64I8x16SConvertI16x8 as u32,
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i8x16_u_convert_i16x8(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64I8x16UConvertI16x8 as u32,
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64I8x16UConvertI16x8 as u32,
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i8x32_s_convert_i16x16(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64I8x32SConvertI16x16 as u32,
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64I8x32SConvertI16x16 as u32,
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i8x32_u_convert_i16x16(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64I8x32UConvertI16x16 as u32,
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64I8x32UConvertI16x16 as u32,
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_f32x4_add(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64FAdd as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L32)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64FAdd as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L32)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_f32x4_div(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64FDiv as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L32)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64FDiv as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L32)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_f32x4_eq(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64FEq as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L32)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64FEq as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L32)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_f32x4_le(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64FLe as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L32)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64FLe as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L32)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_f32x4_lt(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64FLt as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L32)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64FLt as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L32)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_f32x4_mul(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64FMul as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L32)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64FMul as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L32)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_f32x4_ne(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64FNe as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L32)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64FNe as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L32)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_f32x4_sub(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64FSub as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L32)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64FSub as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L32)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_f32x8_add(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64FAdd as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L32)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64FAdd as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L32)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_f32x8_div(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64FDiv as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L32)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64FDiv as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L32)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_f32x8_eq(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64FEq as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L32)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64FEq as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L32)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_f32x8_le(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64FLe as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L32)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64FLe as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L32)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_f32x8_lt(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64FLt as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L32)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64FLt as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L32)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_f32x8_mul(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64FMul as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L32)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64FMul as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L32)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_f32x8_ne(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64FNe as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L32)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64FNe as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L32)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_f32x8_sub(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64FSub as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L32)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64FSub as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L32)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_f64x2_add(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64FAdd as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L64)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64FAdd as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L64)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_f64x2_div(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64FDiv as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L64)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64FDiv as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L64)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_f64x2_eq(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64FEq as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L64)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64FEq as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L64)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_f64x2_le(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64FLe as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L64)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64FLe as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L64)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_f64x2_lt(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64FLt as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L64)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64FLt as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L64)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_f64x2_mul(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64FMul as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L64)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64FMul as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L64)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_f64x2_ne(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64FNe as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L64)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64FNe as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L64)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_f64x2_sub(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64FSub as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L64)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64FSub as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L64)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_f64x4_add(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64FAdd as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L64)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64FAdd as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L64)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_f64x4_div(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64FDiv as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L64)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64FDiv as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L64)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_f64x4_eq(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64FEq as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L64)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64FEq as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L64)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_f64x4_le(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64FLe as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L64)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64FLe as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L64)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_f64x4_lt(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64FLt as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L64)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64FLt as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L64)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_f64x4_mul(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64FMul as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L64)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64FMul as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L64)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_f64x4_ne(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64FNe as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L64)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64FNe as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L64)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_f64x4_sub(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64FSub as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L64)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64FSub as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L64)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i16x16_add(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IAdd as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L16)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IAdd as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L16)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i16x16_add_sat_s(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IAddSatS as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L16)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IAddSatS as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L16)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i16x16_add_sat_u(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IAddSatU as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L16)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IAddSatU as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L16)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i16x16_eq(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IEq as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L16)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IEq as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L16)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i16x16_gt_s(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IGtS as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L16)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IGtS as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L16)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i16x16_max_s(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IMaxS as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L16)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IMaxS as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L16)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i16x16_max_u(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IMaxU as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L16)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IMaxU as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L16)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i16x16_min_s(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IMinS as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L16)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IMinS as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L16)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i16x16_min_u(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IMinU as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L16)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IMinU as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L16)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i16x16_mul(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IMul as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L16)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IMul as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L16)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i16x16_rounding_average_u(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IRoundingAverageU as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L16)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IRoundingAverageU as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L16)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i16x16_sub(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64ISub as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L16)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64ISub as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L16)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i16x16_sub_sat_s(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64ISubSatS as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L16)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64ISubSatS as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L16)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i16x16_sub_sat_u(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64ISubSatU as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L16)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64ISubSatU as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L16)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i16x8_add(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IAdd as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L16)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IAdd as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L16)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i16x8_add_sat_s(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IAddSatS as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L16)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IAddSatS as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L16)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i16x8_add_sat_u(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IAddSatU as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L16)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IAddSatU as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L16)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i16x8_eq(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IEq as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L16)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IEq as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L16)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i16x8_gt_s(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IGtS as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L16)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IGtS as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L16)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i16x8_max_s(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IMaxS as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L16)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IMaxS as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L16)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i16x8_max_u(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IMaxU as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L16)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IMaxU as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L16)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i16x8_min_s(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IMinS as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L16)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IMinS as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L16)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i16x8_min_u(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IMinU as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L16)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IMinU as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L16)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i16x8_mul(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IMul as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L16)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IMul as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L16)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i16x8_rounding_average_u(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IRoundingAverageU as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L16)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IRoundingAverageU as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L16)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i16x8_sub(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64ISub as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L16)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64ISub as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L16)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i16x8_sub_sat_s(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64ISubSatS as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L16)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64ISubSatS as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L16)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i16x8_sub_sat_u(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64ISubSatU as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L16)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64ISubSatU as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L16)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i32x4_add(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IAdd as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L32)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IAdd as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L32)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i32x4_eq(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IEq as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L32)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IEq as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L32)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i32x4_gt_s(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IGtS as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L32)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IGtS as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L32)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i32x4_max_s(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IMaxS as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L32)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IMaxS as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L32)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i32x4_max_u(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IMaxU as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L32)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IMaxU as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L32)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i32x4_min_s(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IMinS as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L32)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IMinS as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L32)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i32x4_min_u(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IMinU as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L32)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IMinU as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L32)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i32x4_mul(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IMul as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L32)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IMul as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L32)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i32x4_sub(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64ISub as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L32)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64ISub as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L32)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i32x8_add(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IAdd as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L32)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IAdd as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L32)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i32x8_eq(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IEq as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L32)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IEq as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L32)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i32x8_gt_s(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IGtS as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L32)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IGtS as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L32)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i32x8_max_s(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IMaxS as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L32)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IMaxS as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L32)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i32x8_max_u(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IMaxU as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L32)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IMaxU as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L32)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i32x8_min_s(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IMinS as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L32)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IMinS as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L32)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i32x8_min_u(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IMinU as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L32)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IMinU as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L32)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i32x8_mul(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IMul as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L32)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IMul as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L32)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i32x8_sub(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64ISub as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L32)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64ISub as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L32)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i64x2_add(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IAdd as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L64)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IAdd as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L64)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i64x2_eq(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IEq as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L64)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IEq as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L64)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i64x2_sub(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64ISub as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L64)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64ISub as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L64)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i64x4_add(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IAdd as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L64)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IAdd as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L64)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i64x4_eq(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IEq as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L64)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IEq as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L64)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i64x4_gt_s(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IGtS as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L64)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IGtS as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L64)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i64x4_sub(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64ISub as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L64)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64ISub as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L64)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i8x16_add(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IAdd as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L8)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IAdd as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L8)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i8x16_add_sat_s(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IAddSatS as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L8)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IAddSatS as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L8)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i8x16_add_sat_u(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IAddSatU as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L8)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IAddSatU as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L8)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i8x16_eq(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IEq as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L8)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IEq as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L8)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i8x16_gt_s(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IGtS as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L8)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IGtS as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L8)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i8x16_max_s(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IMaxS as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L8)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IMaxS as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L8)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i8x16_max_u(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IMaxU as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L8)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IMaxU as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L8)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i8x16_min_s(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IMinS as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L8)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IMinS as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L8)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i8x16_min_u(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IMinU as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L8)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IMinU as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L8)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i8x16_rounding_average_u(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IRoundingAverageU as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L8)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IRoundingAverageU as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L8)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i8x16_sub(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64ISub as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L8)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64ISub as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L8)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i8x16_sub_sat_s(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64ISubSatS as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L8)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64ISubSatS as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L8)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i8x16_sub_sat_u(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64ISubSatU as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L8)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64ISubSatU as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L8)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i8x32_add(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IAdd as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L8)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IAdd as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L8)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i8x32_add_sat_s(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IAddSatS as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L8)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IAddSatS as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L8)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i8x32_add_sat_u(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IAddSatU as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L8)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IAddSatU as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L8)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i8x32_eq(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IEq as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L8)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IEq as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L8)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i8x32_gt_s(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IGtS as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L8)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IGtS as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L8)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i8x32_max_s(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IMaxS as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L8)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IMaxS as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L8)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i8x32_max_u(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IMaxU as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L8)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IMaxU as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L8)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i8x32_min_s(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IMinS as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L8)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IMinS as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L8)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i8x32_min_u(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IMinU as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L8)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IMinU as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L8)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i8x32_rounding_average_u(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IRoundingAverageU as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L8)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IRoundingAverageU as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L8)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i8x32_sub(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64ISub as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L8)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64ISub as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L8)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i8x32_sub_sat_s(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64ISubSatS as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L8)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64ISubSatS as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L8)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i8x32_sub_sat_u(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64ISubSatU as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L8)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64ISubSatU as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L8)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_s128_and(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64SAnd as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L8)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64SAnd as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L8)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_s128_or(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64SOr as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L8)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64SOr as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L8)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_s128_xor(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64SXor as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L8)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64SXor as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L8)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_s256_and(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64SAnd as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L8)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64SAnd as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L8)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_s256_or(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64SOr as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L8)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64SOr as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L8)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_s256_xor(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64SXor as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L8)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64SXor as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L8)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_f16x8_add(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.cast::<Simd128BinopOp>(VAnyOrNone::from_op_index(node));
        let code = ArchOpcode::X64FAdd as u32
            | BitFieldLaneSize::encode_lane_size(LaneSize::L16)
            | BitFieldVectorLength::encode_vector_length(VectorLength::V128);
        if use_avx10_1() {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                code,
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Simd128BinopOp::left(op).base),
                OperandGenerator::use_register(&raw mut g.base, Simd128BinopOp::right(op).base),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            let mut temps: [InstructionOperand; 2] = [
                OperandGenerator::temp_simd256_register(&raw mut g.base),
                OperandGenerator::temp_simd256_register(&raw mut g.base),
            ];
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                code,
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_unique_register(&raw mut g.base, Simd128BinopOp::left(op).base),
                OperandGenerator::use_unique_register(&raw mut g.base, Simd128BinopOp::right(op).base),
                arraysize!(temps),
                &raw mut temps as *mut InstructionOperand,
            );
        }
    }

    pub unsafe fn visit_f16x8_sub(this: *mut Self, node: OpIndex) {
        let mut operands = X64OperandGenerator::new(this);
        let operation = (*this).base.cast::<Simd128BinopOp>(VAnyOrNone::from_op_index(node));
        let code = ArchOpcode::X64FSub as u32
            | BitFieldLaneSize::encode_lane_size(LaneSize::L16)
            | BitFieldVectorLength::encode_vector_length(VectorLength::V128);
        if use_avx10_1() {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                code,
                OperandGenerator::define_as_register(&raw mut operands.base, node),
                OperandGenerator::use_register(&raw mut operands.base, Simd128BinopOp::left(operation).base),
                OperandGenerator::use_register(&raw mut operands.base, Simd128BinopOp::right(operation).base),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            let mut temps: [InstructionOperand; 2] = [
                OperandGenerator::temp_simd256_register(&raw mut operands.base),
                OperandGenerator::temp_simd256_register(&raw mut operands.base),
            ];
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                code,
                OperandGenerator::define_as_register(&raw mut operands.base, node),
                OperandGenerator::use_unique_register(&raw mut operands.base, Simd128BinopOp::left(operation).base),
                OperandGenerator::use_unique_register(&raw mut operands.base, Simd128BinopOp::right(operation).base),
                arraysize!(temps),
                &raw mut temps as *mut InstructionOperand,
            );
        }
    }

    pub unsafe fn visit_f16x8_mul(this: *mut Self, node: OpIndex) {
        let mut operands = X64OperandGenerator::new(this);
        let operation = (*this).base.cast::<Simd128BinopOp>(VAnyOrNone::from_op_index(node));
        let code = ArchOpcode::X64FMul as u32
            | BitFieldLaneSize::encode_lane_size(LaneSize::L16)
            | BitFieldVectorLength::encode_vector_length(VectorLength::V128);
        if use_avx10_1() {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                code,
                OperandGenerator::define_as_register(&raw mut operands.base, node),
                OperandGenerator::use_register(&raw mut operands.base, Simd128BinopOp::left(operation).base),
                OperandGenerator::use_register(&raw mut operands.base, Simd128BinopOp::right(operation).base),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            let mut temps: [InstructionOperand; 2] = [
                OperandGenerator::temp_simd256_register(&raw mut operands.base),
                OperandGenerator::temp_simd256_register(&raw mut operands.base),
            ];
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                code,
                OperandGenerator::define_as_register(&raw mut operands.base, node),
                OperandGenerator::use_unique_register(&raw mut operands.base, Simd128BinopOp::left(operation).base),
                OperandGenerator::use_unique_register(&raw mut operands.base, Simd128BinopOp::right(operation).base),
                arraysize!(temps),
                &raw mut temps as *mut InstructionOperand,
            );
        }
    }

    pub unsafe fn visit_f16x8_div(this: *mut Self, node: OpIndex) {
        let mut operands = X64OperandGenerator::new(this);
        let operation = (*this).base.cast::<Simd128BinopOp>(VAnyOrNone::from_op_index(node));
        let code = ArchOpcode::X64FDiv as u32
            | BitFieldLaneSize::encode_lane_size(LaneSize::L16)
            | BitFieldVectorLength::encode_vector_length(VectorLength::V128);
        if use_avx10_1() {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                code,
                OperandGenerator::define_as_register(&raw mut operands.base, node),
                OperandGenerator::use_register(&raw mut operands.base, Simd128BinopOp::left(operation).base),
                OperandGenerator::use_register(&raw mut operands.base, Simd128BinopOp::right(operation).base),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            let mut temps: [InstructionOperand; 2] = [
                OperandGenerator::temp_simd256_register(&raw mut operands.base),
                OperandGenerator::temp_simd256_register(&raw mut operands.base),
            ];
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                code,
                OperandGenerator::define_as_register(&raw mut operands.base, node),
                OperandGenerator::use_unique_register(&raw mut operands.base, Simd128BinopOp::left(operation).base),
                OperandGenerator::use_unique_register(&raw mut operands.base, Simd128BinopOp::right(operation).base),
                arraysize!(temps),
                &raw mut temps as *mut InstructionOperand,
            );
        }
    }

    pub unsafe fn visit_f16x8_eq(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        let mut temps: [InstructionOperand; 2] = [
            OperandGenerator::temp_simd256_register(&raw mut g.base),
            OperandGenerator::temp_simd256_register(&raw mut g.base),
        ];
        let temp_count: usize = rt::len(&raw const temps);
        Self::emit_u32_instruction_operand_instruction_operand(
            this,
            ArchOpcode::X64FEq as u32
                | BitFieldLaneSize::encode_lane_size(LaneSize::L16)
                | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
            OperandGenerator::define_as_register(&raw mut g.base, node),
            OperandGenerator::use_unique_register(&raw mut g.base, Operation::input(op, 0)),
            OperandGenerator::use_unique_register(&raw mut g.base, Operation::input(op, 1)),
            temp_count,
            &raw mut temps as *mut InstructionOperand,
        );
    }

    pub unsafe fn visit_f16x8_le(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        let mut temps: [InstructionOperand; 2] = [
            OperandGenerator::temp_simd256_register(&raw mut g.base),
            OperandGenerator::temp_simd256_register(&raw mut g.base),
        ];
        let temp_count: usize = rt::len(&raw const temps);
        Self::emit_u32_instruction_operand_instruction_operand(
            this,
            ArchOpcode::X64FLe as u32
                | BitFieldLaneSize::encode_lane_size(LaneSize::L16)
                | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
            OperandGenerator::define_as_register(&raw mut g.base, node),
            OperandGenerator::use_unique_register(&raw mut g.base, Operation::input(op, 0)),
            OperandGenerator::use_unique_register(&raw mut g.base, Operation::input(op, 1)),
            temp_count,
            &raw mut temps as *mut InstructionOperand,
        );
    }

    pub unsafe fn visit_f16x8_lt(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        let mut temps: [InstructionOperand; 2] = [
            OperandGenerator::temp_simd256_register(&raw mut g.base),
            OperandGenerator::temp_simd256_register(&raw mut g.base),
        ];
        let temp_count: usize = rt::len(&raw const temps);
        Self::emit_u32_instruction_operand_instruction_operand(
            this,
            ArchOpcode::X64FLt as u32
                | BitFieldLaneSize::encode_lane_size(LaneSize::L16)
                | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
            OperandGenerator::define_as_register(&raw mut g.base, node),
            OperandGenerator::use_unique_register(&raw mut g.base, Operation::input(op, 0)),
            OperandGenerator::use_unique_register(&raw mut g.base, Operation::input(op, 1)),
            temp_count,
            &raw mut temps as *mut InstructionOperand,
        );
    }

    pub unsafe fn visit_f16x8_max(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        let mut temps: [InstructionOperand; 2] = [
            OperandGenerator::temp_simd256_register(&raw mut g.base),
            OperandGenerator::temp_simd256_register(&raw mut g.base),
        ];
        let temp_count: usize = rt::len(&raw const temps);
        Self::emit_u32_instruction_operand_instruction_operand(
            this,
            ArchOpcode::X64FMax as u32
                | BitFieldLaneSize::encode_lane_size(LaneSize::L16)
                | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
            OperandGenerator::define_as_register(&raw mut g.base, node),
            OperandGenerator::use_unique_register(&raw mut g.base, Operation::input(op, 0)),
            OperandGenerator::use_unique_register(&raw mut g.base, Operation::input(op, 1)),
            temp_count,
            &raw mut temps as *mut InstructionOperand,
        );
    }

    pub unsafe fn visit_f16x8_min(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        let mut temps: [InstructionOperand; 2] = [
            OperandGenerator::temp_simd256_register(&raw mut g.base),
            OperandGenerator::temp_simd256_register(&raw mut g.base),
        ];
        let temp_count: usize = rt::len(&raw const temps);
        Self::emit_u32_instruction_operand_instruction_operand(
            this,
            ArchOpcode::X64FMin as u32
                | BitFieldLaneSize::encode_lane_size(LaneSize::L16)
                | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
            OperandGenerator::define_as_register(&raw mut g.base, node),
            OperandGenerator::use_unique_register(&raw mut g.base, Operation::input(op, 0)),
            OperandGenerator::use_unique_register(&raw mut g.base, Operation::input(op, 1)),
            temp_count,
            &raw mut temps as *mut InstructionOperand,
        );
    }

    pub unsafe fn visit_f16x8_ne(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        let mut temps: [InstructionOperand; 2] = [
            OperandGenerator::temp_simd256_register(&raw mut g.base),
            OperandGenerator::temp_simd256_register(&raw mut g.base),
        ];
        let temp_count: usize = rt::len(&raw const temps);
        Self::emit_u32_instruction_operand_instruction_operand(
            this,
            ArchOpcode::X64FNe as u32
                | BitFieldLaneSize::encode_lane_size(LaneSize::L16)
                | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
            OperandGenerator::define_as_register(&raw mut g.base, node),
            OperandGenerator::use_unique_register(&raw mut g.base, Operation::input(op, 0)),
            OperandGenerator::use_unique_register(&raw mut g.base, Operation::input(op, 1)),
            temp_count,
            &raw mut temps as *mut InstructionOperand,
        );
    }

    pub unsafe fn visit_v128_any_true(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.cast::<Simd128TestOp>(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand(
            this,
            ArchOpcode::X64V128AnyTrue as u32,
            OperandGenerator::define_as_register(&raw mut g.base, node),
            OperandGenerator::use_unique_register(&raw mut g.base, Simd128TestOp::input(op).base),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }
}

pub unsafe fn is_v128_zero_const(selector: *mut InstructionSelector, node: OpIndex) -> bool {
    let op = (*selector).base.get(VAnyOrNone::from_op_index(node));
    let constant = Operation::try_cast::<Simd128ConstantOp, { OperationT::<Simd128ConstantOp>::OPCODE as u8 }>(op);
    if !constant.is_null() {
        return Simd128ConstantOp::is_zero(constant);
    }
    false
}

pub unsafe fn match_simd128_constant(
    selector: *mut InstructionSelector,
    node: OpIndex,
    constant: *mut array<u8, 16>,
) -> bool {
    let op = (*selector).base.get(VAnyOrNone::from_op_index(node));
    let c = Operation::try_cast::<Simd128ConstantOp, { OperationT::<Simd128ConstantOp>::OPCODE as u8 }>(op);
    if !c.is_null() {
        *constant = (*c).value;
        return true;
    }
    false
}

impl InstructionSelector {
    pub unsafe fn visit_s128_select(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.cast::<Simd128TernaryOp>(VAnyOrNone::from_op_index(node));
        let input1_is_zero =
            is_v128_zero_const(this, OperationT::<Simd128TernaryOp>::input_const(&raw const (*op).base.base, 1).base);
        let input2_is_zero =
            is_v128_zero_const(this, OperationT::<Simd128TernaryOp>::input_const(&raw const (*op).base.base, 2).base);
        // AVX10 vpternlogd requires dst to alias the mask.
        let same_as_mask =
            !Self::is_supported(this, CpuFeature::AVX) || (use_avx10_1() && !input1_is_zero && !input2_is_zero);
        let dst: InstructionOperand = if same_as_mask {
            OperandGenerator::define_same_as_first(&raw mut g.base, node)
        } else {
            OperandGenerator::define_as_register(&raw mut g.base, node)
        };
        if input2_is_zero {
            // select(cond, input1, 0) -> and(cond, input1)
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64SAnd as u32 | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                dst,
                OperandGenerator::use_register(
                    &raw mut g.base,
                    OperationT::<Simd128TernaryOp>::input_const(&raw const (*op).base.base, 0).base,
                ),
                OperandGenerator::use_register(
                    &raw mut g.base,
                    OperationT::<Simd128TernaryOp>::input_const(&raw const (*op).base.base, 1).base,
                ),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else if input1_is_zero {
            // select(cond, 0, input2) -> and(not(cond), input2)
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64SAndNot as u32 | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                dst,
                OperandGenerator::use_register(
                    &raw mut g.base,
                    OperationT::<Simd128TernaryOp>::input_const(&raw const (*op).base.base, 0).base,
                ),
                OperandGenerator::use_register(
                    &raw mut g.base,
                    OperationT::<Simd128TernaryOp>::input_const(&raw const (*op).base.base, 2).base,
                ),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64SSelect as u32 | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                dst,
                OperandGenerator::use_register(
                    &raw mut g.base,
                    OperationT::<Simd128TernaryOp>::input_const(&raw const (*op).base.base, 0).base,
                ),
                OperandGenerator::use_register(
                    &raw mut g.base,
                    OperationT::<Simd128TernaryOp>::input_const(&raw const (*op).base.base, 1).base,
                ),
                OperandGenerator::use_register(
                    &raw mut g.base,
                    OperationT::<Simd128TernaryOp>::input_const(&raw const (*op).base.base, 2).base,
                ),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_s256_select(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.cast::<Simd256TernaryOp>(VAnyOrNone::from_op_index(node));
        // vpternlogd requires dst to alias the mask.
        let dst: InstructionOperand = if use_avx10_1() {
            OperandGenerator::define_same_as_first(&raw mut g.base, node)
        } else {
            OperandGenerator::define_as_register(&raw mut g.base, node)
        };
        Self::emit_u32_instruction_operand_instruction_operand_instruction_operand(
            this,
            ArchOpcode::X64SSelect as u32 | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
            dst,
            OperandGenerator::use_register(
                &raw mut g.base,
                OperationT::<Simd256TernaryOp>::input_const(&raw const (*op).base.base, 0).base,
            ),
            OperandGenerator::use_register(
                &raw mut g.base,
                OperationT::<Simd256TernaryOp>::input_const(&raw const (*op).base.base, 1).base,
            ),
            OperandGenerator::use_register(
                &raw mut g.base,
                OperationT::<Simd256TernaryOp>::input_const(&raw const (*op).base.base, 2).base,
            ),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_s128_and_not(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.cast::<Simd128BinopOp>(VAnyOrNone::from_op_index(node));
        // andnps a b does ~a & b, but we want a & !b, so flip the input.
        Self::emit_u32_instruction_operand_instruction_operand(
            this,
            ArchOpcode::X64SAndNot as u32 | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
            if Self::is_supported(this, CpuFeature::AVX) {
                OperandGenerator::define_as_register(&raw mut g.base, node)
            } else {
                OperandGenerator::define_same_as_first(&raw mut g.base, node)
            },
            OperandGenerator::use_register(&raw mut g.base, Simd128BinopOp::right(op).base),
            OperandGenerator::use_register(&raw mut g.base, Simd128BinopOp::left(op).base),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_s256_and_not(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.cast::<Simd256BinopOp>(VAnyOrNone::from_op_index(node));
        // andnps a b does ~a & b, but we want a & !b, so flip the input.
        Self::emit_u32_instruction_operand_instruction_operand(
            this,
            ArchOpcode::X64SAndNot as u32 | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
            if Self::is_supported(this, CpuFeature::AVX) {
                OperandGenerator::define_as_register(&raw mut g.base, node)
            } else {
                OperandGenerator::define_same_as_first(&raw mut g.base, node)
            },
            OperandGenerator::use_register(&raw mut g.base, Simd256BinopOp::right(op)),
            OperandGenerator::use_register(&raw mut g.base, Simd256BinopOp::left(op)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_f64x2_abs(this: *mut Self, node: OpIndex) {
        let op = (*this).base.cast::<Simd128UnaryOp>(VAnyOrNone::from_op_index(node));
        visit_float_unop(
            this,
            node,
            Simd128UnaryOp::input(op).base,
            ArchOpcode::X64FAbs as u32
                | BitFieldLaneSize::encode_lane_size(LaneSize::L64)
                | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
        );
    }

    pub unsafe fn visit_f64x2_neg(this: *mut Self, node: OpIndex) {
        let op = (*this).base.cast::<Simd128UnaryOp>(VAnyOrNone::from_op_index(node));
        visit_float_unop(
            this,
            node,
            Simd128UnaryOp::input(op).base,
            ArchOpcode::X64FNeg as u32
                | BitFieldLaneSize::encode_lane_size(LaneSize::L64)
                | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
        );
    }

    pub unsafe fn visit_f32x4_u_convert_i32x4(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.cast::<Simd128UnaryOp>(VAnyOrNone::from_op_index(node));
        let value = Simd128UnaryOp::input(op).base;
        // f32x4_s_convert_i32x4 is more efficient than f32x4_u_convert_i32x4 on x64,
        // if the u32x4 input can fit into i32x4, we can use f32x4_s_convert_i32x4
        // instead. Input node with I32x4UConvertI16x8Low/I32x4UConvertI16x8High
        // opcode is one of this kinds.
        let mut can_use_sign_convert = false;
        let unop = Operation::try_cast::<Simd128UnaryOp, { OperationT::<Simd128UnaryOp>::OPCODE as u8 }>(
            (*this).base.get(VAnyOrNone::from_op_index(value)),
        );
        if !unop.is_null() {
            if matches!(
                (*unop).kind,
                Simd128UnaryOpKind::I32x4UConvertI16x8Low | Simd128UnaryOpKind::I32x4UConvertI16x8High
            ) {
                can_use_sign_convert = true;
            }
        }
        if can_use_sign_convert {
            Self::emit_u32_instruction_operand(
                this,
                ArchOpcode::X64F32x4SConvertI32x4 as u32,
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Simd128UnaryOp::input(op).base),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand(
                this,
                ArchOpcode::X64F32x4UConvertI32x4 as u32,
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Simd128UnaryOp::input(op).base),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_f64x2_qfma(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand_instruction_operand_instruction_operand(
            this,
            ArchOpcode::X64F64x2Qfma as u32,
            OperandGenerator::use_register(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 2)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_f64x2_qfms(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand_instruction_operand_instruction_operand(
            this,
            ArchOpcode::X64F64x2Qfms as u32,
            OperandGenerator::use_register(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 2)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_f32x4_qfma(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand_instruction_operand_instruction_operand(
            this,
            ArchOpcode::X64F32x4Qfma as u32,
            OperandGenerator::use_register(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 2)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_f32x4_qfms(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand_instruction_operand_instruction_operand(
            this,
            ArchOpcode::X64F32x4Qfms as u32,
            OperandGenerator::use_register(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 2)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_f64x4_qfma(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand_instruction_operand_instruction_operand(
            this,
            ArchOpcode::X64F64x4Qfma as u32,
            OperandGenerator::use_register(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 2)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_f64x4_qfms(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand_instruction_operand_instruction_operand(
            this,
            ArchOpcode::X64F64x4Qfms as u32,
            OperandGenerator::use_register(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 2)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_f32x8_qfma(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand_instruction_operand_instruction_operand(
            this,
            ArchOpcode::X64F32x8Qfma as u32,
            OperandGenerator::use_register(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 2)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_f32x8_qfms(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand_instruction_operand_instruction_operand(
            this,
            ArchOpcode::X64F32x8Qfms as u32,
            OperandGenerator::use_register(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 2)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_f16x8_qfma(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if use_avx10_1() {
            Self::emit_u32_instruction_operand_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64F16x8Qfma as u32,
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                OperandGenerator::use_any(&raw mut g.base, Operation::input(op, 2)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
            return;
        }
        let mut temps: [InstructionOperand; 2] = [
            OperandGenerator::temp_simd256_register(&raw mut g.base),
            OperandGenerator::temp_simd256_register(&raw mut g.base),
        ];
        Self::emit_u32_instruction_operand_instruction_operand_instruction_operand(
            this,
            ArchOpcode::X64F16x8Qfma as u32,
            OperandGenerator::use_register(&raw mut g.base, node),
            OperandGenerator::use_unique_register(&raw mut g.base, Operation::input(op, 0)),
            OperandGenerator::use_unique_register(&raw mut g.base, Operation::input(op, 1)),
            OperandGenerator::use_unique_register(&raw mut g.base, Operation::input(op, 2)),
            rt::len(&raw const temps),
            &raw mut temps as *mut InstructionOperand,
        );
    }

    pub unsafe fn visit_f16x8_qfms(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.get(VAnyOrNone::from_op_index(node));
        if use_avx10_1() {
            Self::emit_u32_instruction_operand_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64F16x8Qfms as u32,
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
                OperandGenerator::use_any(&raw mut g.base, Operation::input(op, 2)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
            return;
        }
        let mut temps: [InstructionOperand; 2] = [
            OperandGenerator::temp_simd256_register(&raw mut g.base),
            OperandGenerator::temp_simd256_register(&raw mut g.base),
        ];
        Self::emit_u32_instruction_operand_instruction_operand_instruction_operand(
            this,
            ArchOpcode::X64F16x8Qfms as u32,
            OperandGenerator::use_register(&raw mut g.base, node),
            OperandGenerator::use_unique_register(&raw mut g.base, Operation::input(op, 0)),
            OperandGenerator::use_unique_register(&raw mut g.base, Operation::input(op, 1)),
            OperandGenerator::use_unique_register(&raw mut g.base, Operation::input(op, 2)),
            rt::len(&raw const temps),
            &raw mut temps as *mut InstructionOperand,
        );
    }

    pub unsafe fn visit_i64x2_neg(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.cast::<Simd128UnaryOp>(VAnyOrNone::from_op_index(node));
        // If AVX unsupported, make sure dst != src to avoid a move.
        let operand0: InstructionOperand = if Self::is_supported(this, CpuFeature::AVX) {
            OperandGenerator::use_register(&raw mut g.base, Simd128UnaryOp::input(op).base)
        } else {
            OperandGenerator::use_unique_register(&raw mut g.base, Simd128UnaryOp::input(op).base)
        };
        Self::emit_u32_instruction_operand(
            this,
            ArchOpcode::X64INeg as u32
                | BitFieldLaneSize::encode_lane_size(LaneSize::L64)
                | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
            OperandGenerator::define_as_register(&raw mut g.base, node),
            operand0,
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_i64x2_shr_s(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.cast::<Simd128ShiftOp>(VAnyOrNone::from_op_index(node));
        let dst: InstructionOperand = if Self::is_supported(this, CpuFeature::AVX) {
            OperandGenerator::define_as_register(&raw mut g.base, node)
        } else {
            OperandGenerator::define_same_as_first(&raw mut g.base, node)
        };
        if X64OperandGenerator::can_be_immediate(&raw mut g, Simd128ShiftOp::shift(op).base) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IShrS as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L64)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                dst,
                OperandGenerator::use_register(&raw mut g.base, Simd128ShiftOp::input(op).base),
                OperandGenerator::use_immediate_op_index(&raw mut g.base, Simd128ShiftOp::shift(op).base),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            let mut temp_count: i32 = 0;
            let mut temps = rt::room!([InstructionOperand; 1]);
            rt::construct_array(&raw mut temps as *mut InstructionOperand, rt::len(&raw const temps), |e_1| {
                *e_1 = InstructionOperand::new()
            });
            let input: InstructionOperand;
            if use_avx10_1() {
                input = OperandGenerator::use_register(&raw mut g.base, Simd128ShiftOp::input(op).base);
            } else {
                input = OperandGenerator::use_unique_register(&raw mut g.base, Simd128ShiftOp::input(op).base);
                *(&raw mut temps as *mut InstructionOperand).offset(temp_count as isize) =
                    OperandGenerator::temp_simd128_register(&raw mut g.base);
                temp_count = temp_count.wrapping_add(1);
            }
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IShrS as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L64)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                dst,
                input,
                OperandGenerator::use_register(&raw mut g.base, Simd128ShiftOp::shift(op).base),
                temp_count as usize,
                &raw mut temps as *mut InstructionOperand,
            );
        }
    }

    pub unsafe fn visit_i64x2_mul(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.cast::<Simd128BinopOp>(VAnyOrNone::from_op_index(node));
        let opcode = ArchOpcode::X64IMul as u32
            | BitFieldLaneSize::encode_lane_size(LaneSize::L64)
            | BitFieldVectorLength::encode_vector_length(VectorLength::V128);
        if use_avx10_1() {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                opcode,
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Simd128BinopOp::left(op).base),
                OperandGenerator::use_register(&raw mut g.base, Simd128BinopOp::right(op).base),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
            return;
        }
        let mut temps: [InstructionOperand; 1] = [OperandGenerator::temp_simd128_register(&raw mut g.base)];
        Self::emit_u32_instruction_operand_instruction_operand(
            this,
            opcode,
            OperandGenerator::define_as_register(&raw mut g.base, node),
            OperandGenerator::use_unique_register(&raw mut g.base, Simd128BinopOp::left(op).base),
            OperandGenerator::use_unique_register(&raw mut g.base, Simd128BinopOp::right(op).base),
            arraysize!(temps),
            &raw mut temps as *mut InstructionOperand,
        );
    }

    pub unsafe fn visit_i64x4_mul(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.cast::<Simd256BinopOp>(VAnyOrNone::from_op_index(node));
        let opcode = ArchOpcode::X64IMul as u32
            | BitFieldLaneSize::encode_lane_size(LaneSize::L64)
            | BitFieldVectorLength::encode_vector_length(VectorLength::V256);
        if use_avx10_1() {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                opcode,
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Simd256BinopOp::left(op)),
                OperandGenerator::use_register(&raw mut g.base, Simd256BinopOp::right(op)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
            return;
        }
        let mut temps: [InstructionOperand; 1] = [OperandGenerator::temp_simd256_register(&raw mut g.base)];
        Self::emit_u32_instruction_operand_instruction_operand(
            this,
            opcode,
            OperandGenerator::define_as_register(&raw mut g.base, node),
            OperandGenerator::use_unique_register(&raw mut g.base, Simd256BinopOp::left(op)),
            OperandGenerator::use_unique_register(&raw mut g.base, Simd256BinopOp::right(op)),
            arraysize!(temps),
            &raw mut temps as *mut InstructionOperand,
        );
    }

    pub unsafe fn visit_i32x4_s_convert_f32x4(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.cast::<Simd128UnaryOp>(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand(
            this,
            ArchOpcode::X64I32x4SConvertF32x4 as u32,
            if Self::is_supported(this, CpuFeature::AVX) {
                OperandGenerator::define_as_register(&raw mut g.base, node)
            } else {
                OperandGenerator::define_same_as_first(&raw mut g.base, node)
            },
            OperandGenerator::use_register(&raw mut g.base, Simd128UnaryOp::input(op).base),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_i32x8_s_convert_f32x8(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.cast::<Simd256UnaryOp>(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand(
            this,
            ArchOpcode::X64I32x8SConvertF32x8 as u32,
            OperandGenerator::define_as_register(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Simd256UnaryOp::input(op)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_i32x4_u_convert_f32x4(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.cast::<Simd128UnaryOp>(VAnyOrNone::from_op_index(node));
        let mut temps: [InstructionOperand; 2] = [
            OperandGenerator::temp_simd128_register(&raw mut g.base),
            OperandGenerator::temp_simd128_register(&raw mut g.base),
        ];
        Self::emit_u32_instruction_operand(
            this,
            ArchOpcode::X64I32x4UConvertF32x4 as u32,
            OperandGenerator::define_same_as_first(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Simd128UnaryOp::input(op).base),
            arraysize!(temps),
            &raw mut temps as *mut InstructionOperand,
        );
    }

    pub unsafe fn visit_i32x8_u_convert_f32x8(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.cast::<Simd256UnaryOp>(VAnyOrNone::from_op_index(node));
        let mut temps: [InstructionOperand; 2] = [
            OperandGenerator::temp_simd256_register(&raw mut g.base),
            OperandGenerator::temp_simd256_register(&raw mut g.base),
        ];
        Self::emit_u32_instruction_operand(
            this,
            ArchOpcode::X64I32x8UConvertF32x8 as u32,
            OperandGenerator::define_same_as_first(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Simd256UnaryOp::input(op)),
            arraysize!(temps),
            &raw mut temps as *mut InstructionOperand,
        );
    }

    pub unsafe fn visit_f32x8_u_convert_i32x8(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.cast::<Simd256UnaryOp>(VAnyOrNone::from_op_index(node));
        let value = Simd256UnaryOp::input(op);
        // F32x8SConvertI32x8 is more efficient than F32x8UConvertI32x8 on x64.
        let mut can_use_sign_convert = false;
        if (*this).base.is_op_mask_t::<{ OP_MASK_T_MASK_1095216660735 }, { OpMaskT128849018934::VALUE }>(
            VAnyOrNone::from_op_index(value),
        ) {
            can_use_sign_convert = true;
        }
        if can_use_sign_convert {
            Self::emit_u32_instruction_operand(
                this,
                ArchOpcode::X64F32x8SConvertI32x8 as u32,
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Simd256UnaryOp::input(op)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand(
                this,
                ArchOpcode::X64F32x8UConvertI32x8 as u32,
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Simd256UnaryOp::input(op)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_extract_f128(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.cast::<Simd256Extract128LaneOp>(VAnyOrNone::from_op_index(node));
        if (*op).lane == 0 {
            Self::emit_identity(this, node);
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64ExtractF128 as u32,
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Simd256Extract128LaneOp::input(op).base),
                OperandGenerator::use_immediate(&raw mut g.base, (*op).lane as i32),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_int32_abs_with_overflow(this: *mut Self, node: OpIndex) { unreachable!() }

    pub unsafe fn visit_int64_abs_with_overflow(this: *mut Self, node: OpIndex) { unreachable!() }
}

/// Returns true if shuffle can be decomposed into two 16x4 half shuffles
/// followed by a 16x8 blend.
/// E.g. [3 2 1 0 15 14 13 12].
pub unsafe fn try_match16x8_half_shuffle(shuffle16x8: *mut u8, blend_mask: *mut u8) -> bool {
    *blend_mask = 0;
    for i in 0..8i32 {
        if (*shuffle16x8.offset(i as isize) & 4) as i32 != (i & 4) {
            return false;
        }
        *blend_mask |= (if *shuffle16x8.offset(i as isize) > 7 { 1i32 } else { 0i32 } << i) as u8;
    }
    true
}

pub unsafe fn try_match_shufps(shuffle32x4: *const u8) -> bool {
    // shufps can be used if the first 2 indices select the first input [0-3], and
    // the other 2 indices select the second input [4-7].
    *shuffle32x4.add(0) < 4 && *shuffle32x4.add(1) < 4 && *shuffle32x4.add(2) > 3 && *shuffle32x4.add(3) > 3
}

pub unsafe fn try_match_one_input_is_zeros(
    selector: *mut InstructionSelector,
    view: *mut SimdShuffleView,
    shuffle: *mut u8,
    needs_swap: *mut bool,
) -> bool {
    *needs_swap = false;
    let input0_is_zero = is_v128_zero_const(selector, SimdShuffleView::input(view, 0));
    let input1_is_zero = is_v128_zero_const(selector, SimdShuffleView::input(view, 1));
    if !input0_is_zero && !input1_is_zero {
        return false;
    }
    if input0_is_zero {
        *needs_swap = true;
    }
    true
}

impl InstructionSelector {
    pub unsafe fn visit_i8x16_shuffle(this: *mut Self, node: OpIndex) {
        rt::local!(shuffle, [u8; SIMD128_SIZE as usize]);
        let mut is_swizzle = false;
        let mut view = rt::room!(SimdShuffleView);
        Self::simd_shuffle_view(&raw mut view, this, node);
        let _view = rt::guard(&raw mut view);
        Self::canonicalize_shuffle(this, &raw mut view, shuffle as *mut u8, &raw mut is_swizzle);
        let mut imm_count: i32 = 0;
        rt::local!(imms, [u32; MAX_IMMS as usize]);
        let mut temp_count: i32 = 0;
        let mut temps = rt::room!([InstructionOperand; MAX_TEMPS as usize]);
        rt::construct_array(&raw mut temps as *mut InstructionOperand, rt::len(&raw const temps), |e_1| {
            *e_1 = InstructionOperand::new()
        });
        let mut g = X64OperandGenerator::new(this);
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
        let mut arch_shuffle = std::ptr::null::<ShuffleEntry16>();
        let mut needs_swap = false;
        if SimdShuffle::try_match_concat(shuffle as *const u8, &raw mut offset) {
            if SimdShuffle::try_match32x4_rotate(shuffle as *const u8, &raw mut shuffle32x4 as *mut u8, is_swizzle) {
                let shuffle_mask = SimdShuffle::pack_shuffle4(&raw mut shuffle32x4 as *mut u8);
                opcode = ArchOpcode::X64S32x4Rotate;
                let v = imm_count;
                imm_count = v.wrapping_add(1);
                *(imms as *mut u32).offset(v as isize) = shuffle_mask as u32;
            } else {
                // Swap inputs from the normal order for (v)palignr.
                Self::swap_shuffle_inputs(this, &raw mut view);
                is_swizzle = false; // It's simpler to just handle the general case.
                no_same_as_first = CpuFeatures::is_supported(CpuFeature::AVX);
                // TODO(v8:9608): also see v8:9083
                src1_needs_reg = true;
                opcode = ArchOpcode::X64S8x16Alignr;
                // palignr takes a single imm8 offset.
                let v = imm_count;
                imm_count = v.wrapping_add(1);
                *(imms as *mut u32).offset(v as isize) = offset as u32;
            }
        } else if SimdShuffle::try_match_arch_shuffle_16(shuffle as *const u8, is_swizzle, &raw mut arch_shuffle) {
            opcode = (*arch_shuffle).opcode;
            src0_needs_reg = (*arch_shuffle).src0_needs_reg;
            // SSE can't take advantage of both operands in registers and needs
            // same-as-first.
            src1_needs_reg = (*arch_shuffle).src1_needs_reg;
            no_same_as_first = Self::is_supported(this, CpuFeature::AVX) && (*arch_shuffle).no_same_as_first_if_avx;
        } else if SimdShuffle::try_match32x4_shuffle(shuffle as *const u8, &raw mut shuffle32x4 as *mut u8) {
            let shuffle_mask = SimdShuffle::pack_shuffle4(&raw mut shuffle32x4 as *mut u8);
            if is_swizzle {
                if SimdShuffle::try_match_identity(shuffle as *const u8) {
                    // Bypass normal shuffle code generation in this case.
                    let input = SimdShuffleView::input(&raw const view, 0);
                    // emit_identity
                    Self::mark_as_used(this, input);
                    Self::mark_as_defined(this, node);
                    Self::set_rename(this, node, input);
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
                    *(imms as *mut u32).offset(v as isize) = shuffle_mask as u32;
                }
            } else {
                // 2 operand shuffle
                // A blend is more efficient than a general 32x4 shuffle; try it first.
                if SimdShuffle::try_match_blend(shuffle as *const u8) {
                    opcode = ArchOpcode::X64S16x8Blend;
                    let mut blend_mask = SimdShuffle::pack_blend4(&raw mut shuffle32x4 as *const u8);
                    let v = imm_count;
                    imm_count = v.wrapping_add(1);
                    *(imms as *mut u32).offset(v as isize) = blend_mask as u32;
                    no_same_as_first = CpuFeatures::is_supported(CpuFeature::AVX);
                } else if try_match_shufps(&raw mut shuffle32x4 as *const u8) {
                    opcode = ArchOpcode::X64Shufps;
                    let mask = SimdShuffle::pack_shuffle4(&raw mut shuffle32x4 as *mut u8);
                    let v = imm_count;
                    imm_count = v.wrapping_add(1);
                    *(imms as *mut u32).offset(v as isize) = mask as u32;
                    src1_needs_reg = true;
                    no_same_as_first = Self::is_supported(this, CpuFeature::AVX);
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
                    *(imms as *mut u32).offset(v as isize) = shuffle_mask as u32;
                    let mut blend_mask = SimdShuffle::pack_blend4(&raw mut shuffle32x4 as *const u8);
                    let v_2 = imm_count;
                    imm_count = v_2.wrapping_add(1);
                    *(imms as *mut u32).offset(v_2 as isize) = blend_mask as u32;
                }
            }
        } else if SimdShuffle::try_match16x8_shuffle(shuffle as *const u8, shuffle16x8 as *mut u8) {
            let mut blend_mask: u8 = 0;
            if SimdShuffle::try_match_blend(shuffle as *const u8) {
                opcode = ArchOpcode::X64S16x8Blend;
                blend_mask = SimdShuffle::pack_blend8(shuffle16x8 as *const u8);
                let v = imm_count;
                imm_count = v.wrapping_add(1);
                *(imms as *mut u32).offset(v as isize) = blend_mask as u32;
                no_same_as_first = CpuFeatures::is_supported(CpuFeature::AVX);
            } else if SimdShuffle::try_match_splat::<8, 2>(shuffle as *const u8, &raw mut index) {
                opcode = ArchOpcode::X64S16x8Dup;
                src0_needs_reg = false;
                let v = imm_count;
                imm_count = v.wrapping_add(1);
                *(imms as *mut u32).offset(v as isize) = index as u32;
            } else if try_match16x8_half_shuffle(shuffle16x8 as *mut u8, &raw mut blend_mask) {
                opcode = if is_swizzle { ArchOpcode::X64S16x8HalfShuffle1 } else { ArchOpcode::X64S16x8HalfShuffle2 };
                // Half-shuffles don't need define_same_as_first or use_register(src0).
                no_same_as_first = true;
                src0_needs_reg = false;
                let mask_lo = SimdShuffle::pack_shuffle4(shuffle16x8 as *mut u8);
                let mask_hi = SimdShuffle::pack_shuffle4((shuffle16x8 as *mut u8).add(4));
                let v = imm_count;
                imm_count = v.wrapping_add(1);
                *(imms as *mut u32).offset(v as isize) = mask_lo as u32;
                let v_2 = imm_count;
                imm_count = v_2.wrapping_add(1);
                *(imms as *mut u32).offset(v_2 as isize) = mask_hi as u32;
                if !is_swizzle {
                    let v_3 = imm_count;
                    imm_count = v_3.wrapping_add(1);
                    *(imms as *mut u32).offset(v_3 as isize) = blend_mask as u32;
                }
            }
        } else if SimdShuffle::try_match_splat_16(shuffle as *const u8, &raw mut index) {
            opcode = ArchOpcode::X64S8x16Dup;
            no_same_as_first = false;
            src0_needs_reg = true;
            let v = imm_count;
            imm_count = v.wrapping_add(1);
            *(imms as *mut u32).offset(v as isize) = index as u32;
        } else if try_match_one_input_is_zeros(this, &raw mut view, shuffle as *mut u8, &raw mut needs_swap) {
            is_swizzle = true;
            // Swap zeros to input1
            if needs_swap {
                Self::swap_shuffle_inputs(this, &raw mut view);
                for i in 0..SIMD128_SIZE {
                    *(shuffle as *mut u8).offset(i as isize) ^= SIMD128_SIZE as u8;
                }
            }
            if SimdShuffle::try_match_byte_to_dword_zero_extend(shuffle as *const u8) {
                opcode = ArchOpcode::X64I32X4ShiftZeroExtendI8x16;
                no_same_as_first = true;
                src0_needs_reg = true;
                let v = imm_count;
                imm_count = v.wrapping_add(1);
                *(imms as *mut u32).offset(v as isize) = (*shuffle)[0] as u32;
            } else {
                // If the most significant bit (bit 7) of each byte of the shuffle control
                // mask is set, then constant zero is written in the result byte. Input1
                // is zeros now, we can avoid using input1 by setting bit 7 of shuffle[i]
                // to 1.
                for i in 0..SIMD128_SIZE {
                    if *(shuffle as *mut u8).offset(i as isize) as i32 >= SIMD128_SIZE {
                        *(shuffle as *mut u8).offset(i as isize) = 0x80;
                    }
                }
            }
        }
        if matches!(opcode, ArchOpcode::X64I8x16Shuffle) {
            // Use same-as-first for general swizzle, but not shuffle.
            no_same_as_first = !is_swizzle;
            src0_needs_reg = !no_same_as_first;
            *(imms as *mut u32).offset({
                let v = imm_count;
                imm_count = v.wrapping_add(1);
                v
            } as isize) = SimdShuffle::pack4_lanes(shuffle as *const u8) as u32;
            *(imms as *mut u32).offset({
                let v = imm_count;
                imm_count = v.wrapping_add(1);
                v
            } as isize) = SimdShuffle::pack4_lanes((shuffle as *mut u8).add(4)) as u32;
            *(imms as *mut u32).offset({
                let v = imm_count;
                imm_count = v.wrapping_add(1);
                v
            } as isize) = SimdShuffle::pack4_lanes((shuffle as *mut u8).add(8)) as u32;
            *(imms as *mut u32).offset({
                let v = imm_count;
                imm_count = v.wrapping_add(1);
                v
            } as isize) = SimdShuffle::pack4_lanes((shuffle as *mut u8).add(12)) as u32;
            *(&raw mut temps as *mut InstructionOperand).offset(temp_count as isize) =
                OperandGenerator::temp_simd128_register(&raw mut g.base);
            temp_count = temp_count.wrapping_add(1);
        }
        // Use define_as_register(node) and Use(src0) if we can without forcing an extra
        // move instruction in the CodeGenerator.
        let input0 = SimdShuffleView::input(&raw const view, 0);
        let mut dst: InstructionOperand = if no_same_as_first {
            OperandGenerator::define_as_register(&raw mut g.base, SimdShuffleView::to_op_index(&raw const view))
        } else {
            OperandGenerator::define_same_as_first(&raw mut g.base, SimdShuffleView::to_op_index(&raw const view))
        };
        // TODO(v8:9198): Use src0_needs_reg when we have memory alignment for SIMD.
        // We only need a unique register for input0 if we use temp registers.
        let src0: InstructionOperand = if temp_count != 0 {
            OperandGenerator::use_unique_register(&raw mut g.base, input0)
        } else {
            OperandGenerator::use_register(&raw mut g.base, input0)
        };
        let mut input_count: i32 = 0;
        rt::local!(inputs, [InstructionOperand; (2 + MAX_IMMS + MAX_TEMPS) as usize]);
        rt::construct_array(inputs as *mut InstructionOperand, rt::len(inputs), |e_20| {
            *e_20 = InstructionOperand::new()
        });
        *(inputs as *mut InstructionOperand).offset(input_count as isize) = src0;
        input_count = input_count.wrapping_add(1);
        if !is_swizzle {
            let input1 = SimdShuffleView::input(&raw const view, 1);
            // TODO(v8:9198): Use src1_needs_reg when we have memory alignment for SIMD.
            // We only need a unique register for input1 if we use temp registers.
            *(inputs as *mut InstructionOperand).offset(input_count as isize) = if temp_count != 0 {
                OperandGenerator::use_unique_register(&raw mut g.base, input1)
            } else {
                OperandGenerator::use_register(&raw mut g.base, input1)
            };
            input_count = input_count.wrapping_add(1);
        }
        for i in 0..imm_count {
            *(inputs as *mut InstructionOperand).offset(input_count as isize) =
                OperandGenerator::use_immediate(&raw mut g.base, *(imms as *mut u32).offset(i as isize) as i32);
            input_count = input_count.wrapping_add(1);
        }
        Self::emit_u32_usize(
            this,
            opcode as u32,
            1,
            &raw mut dst,
            input_count as usize,
            inputs as *mut InstructionOperand,
            temp_count as usize,
            &raw mut temps as *mut InstructionOperand,
        );
    }
}

pub const MAX_IMMS: i32 = 6;

pub const MAX_TEMPS: i32 = 2;

impl InstructionSelector {
    pub unsafe fn visit_i8x16_swizzle(this: *mut Self, node: OpIndex) {
        let mut opcode = ArchOpcode::X64I8x16Swizzle as u32;
        let binop = (*this).base.cast::<Simd128BinopOp>(VAnyOrNone::from_op_index(node));
        let relaxed = matches!((*binop).kind, Simd128BinopOpKind::I8x16RelaxedSwizzle);
        let left = Simd128BinopOp::left(binop).base;
        let right = Simd128BinopOp::right(binop).base;
        if relaxed {
            opcode |= BitFieldI32_23_9::encode_i32::<{ BitFieldI32_23_9::MAX }, { BIT_FIELD_SHIFT_23 }>(true as i32);
        } else {
            rt::local!(imms, array<u8, 16>);
            if match_simd128_constant(this, right, imms) {
                // If the indices vector is a const, check if they are in range, or if the
                // top bit is set, then we can avoid the paddusb in the codegen and simply
                // emit a pshufb.
                opcode |= BitFieldI32_23_9::encode_i32::<{ BitFieldI32_23_9::MAX }, { BIT_FIELD_SHIFT_23 }>(
                    SimdSwizzle::all_in_range_or_top_bit_set(*imms) as i32,
                );
            }
        }
        let mut g = X64OperandGenerator::new(this);
        Self::emit_u32_instruction_operand_instruction_operand(
            this,
            opcode,
            if Self::is_supported(this, CpuFeature::AVX) {
                OperandGenerator::define_as_register(&raw mut g.base, node)
            } else {
                OperandGenerator::define_same_as_first(&raw mut g.base, node)
            },
            OperandGenerator::use_register(&raw mut g.base, left),
            OperandGenerator::use_register(&raw mut g.base, right),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }
}

pub unsafe fn visit_relaxed_lane_select(selector: *mut InstructionSelector, node: OpIndex, code: u32) {
    let mut g = X64OperandGenerator::new(selector);
    let op = (*selector).base.get(VAnyOrNone::from_op_index(node));
    // pblendvb/blendvps/blendvpd copies src2 when mask is set, opposite from Wasm
    // semantics. Node's inputs are: mask, lhs, rhs (determined in
    // wasm-compiler.cc).
    if InstructionSelector::is_supported(selector, CpuFeature::AVX) {
        InstructionSelector::emit_u32_instruction_operand_instruction_operand_instruction_operand(
            selector,
            code,
            OperandGenerator::define_as_register(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 2)),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 0)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    } else {
        // SSE4.1 pblendvb/blendvps/blendvpd requires xmm0 to hold the mask as an
        // implicit operand.
        InstructionSelector::emit_u32_instruction_operand_instruction_operand_instruction_operand(
            selector,
            code,
            OperandGenerator::define_same_as_first(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 2)),
            OperandGenerator::use_register(&raw mut g.base, Operation::input(op, 1)),
            OperandGenerator::use_fixed_xmm_register(&raw mut g.base, Operation::input(op, 0), XMM0),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }
}

impl InstructionSelector {
    pub unsafe fn visit_i8x16_relaxed_lane_select(this: *mut Self, node: OpIndex) {
        visit_relaxed_lane_select(
            this,
            node,
            ArchOpcode::X64Pblendvb as u32 | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
        );
    }

    pub unsafe fn visit_i16x8_relaxed_lane_select(this: *mut Self, node: OpIndex) {
        visit_relaxed_lane_select(
            this,
            node,
            ArchOpcode::X64Pblendvb as u32 | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
        );
    }

    pub unsafe fn visit_i32x4_relaxed_lane_select(this: *mut Self, node: OpIndex) {
        visit_relaxed_lane_select(
            this,
            node,
            ArchOpcode::X64Blendvps as u32 | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
        );
    }

    pub unsafe fn visit_i64x2_relaxed_lane_select(this: *mut Self, node: OpIndex) {
        visit_relaxed_lane_select(
            this,
            node,
            ArchOpcode::X64Blendvpd as u32 | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
        );
    }

    pub unsafe fn visit_i8x32_relaxed_lane_select(this: *mut Self, node: OpIndex) {
        visit_relaxed_lane_select(
            this,
            node,
            ArchOpcode::X64Pblendvb as u32 | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
        );
    }

    pub unsafe fn visit_i16x16_relaxed_lane_select(this: *mut Self, node: OpIndex) {
        visit_relaxed_lane_select(
            this,
            node,
            ArchOpcode::X64Pblendvb as u32 | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
        );
    }

    pub unsafe fn visit_i32x8_relaxed_lane_select(this: *mut Self, node: OpIndex) {
        visit_relaxed_lane_select(
            this,
            node,
            ArchOpcode::X64Blendvps as u32 | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
        );
    }

    pub unsafe fn visit_i64x4_relaxed_lane_select(this: *mut Self, node: OpIndex) {
        visit_relaxed_lane_select(
            this,
            node,
            ArchOpcode::X64Blendvpd as u32 | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
        );
    }
}

pub unsafe fn visit_f16x8_pmin_or_pmax(selector: *mut InstructionSelector, node: OpIndex, opcode: ArchOpcode) {
    let mut g = X64OperandGenerator::new(selector);
    let op = (*selector).base.cast::<Simd128BinopOp>(VAnyOrNone::from_op_index(node));
    let dst = OperandGenerator::define_as_register(&raw mut g.base, node);
    let instr_code = opcode as u32 | BitFieldVectorLength::encode_vector_length(VectorLength::V128);
    if use_avx10_1() {
        InstructionSelector::emit_u32_instruction_operand_instruction_operand(
            selector,
            instr_code,
            dst,
            OperandGenerator::use_register(&raw mut g.base, Simd128BinopOp::right(op).base),
            OperandGenerator::use_register(&raw mut g.base, Simd128BinopOp::left(op).base),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
        return;
    }
    let mut temps: [InstructionOperand; 2] = [
        OperandGenerator::temp_simd256_register(&raw mut g.base),
        OperandGenerator::temp_simd256_register(&raw mut g.base),
    ];
    let temp_count: usize = arraysize!(temps);
    InstructionSelector::emit_u32_instruction_operand_instruction_operand(
        selector,
        instr_code,
        dst,
        OperandGenerator::use_unique_register(&raw mut g.base, Simd128BinopOp::right(op).base),
        OperandGenerator::use_unique_register(&raw mut g.base, Simd128BinopOp::left(op).base),
        temp_count,
        &raw mut temps as *mut InstructionOperand,
    );
}

impl InstructionSelector {
    pub unsafe fn visit_f16x8_pmin(this: *mut Self, node: OpIndex) {
        visit_f16x8_pmin_or_pmax(this, node, ArchOpcode::X64Minph);
    }

    pub unsafe fn visit_f16x8_pmax(this: *mut Self, node: OpIndex) {
        visit_f16x8_pmin_or_pmax(this, node, ArchOpcode::X64Maxph);
    }

    pub unsafe fn visit_f16x8_demote_f64x2_zero(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.cast::<Simd128UnaryOp>(VAnyOrNone::from_op_index(node));
        let mut temps: [InstructionOperand; 3] = [
            OperandGenerator::temp_register(&raw mut g.base),
            OperandGenerator::temp_simd128_register(&raw mut g.base),
            OperandGenerator::temp_simd128_register(&raw mut g.base),
        ];
        let temp_count: usize = arraysize!(temps);
        Self::emit_u32_instruction_operand(
            this,
            ArchOpcode::X64F16x8DemoteF64x2Zero as u32,
            OperandGenerator::define_as_register(&raw mut g.base, node),
            OperandGenerator::use_unique_register(&raw mut g.base, Simd128UnaryOp::input(op).base),
            temp_count,
            &raw mut temps as *mut InstructionOperand,
        );
    }

    pub unsafe fn visit_f32x4_pmin(this: *mut Self, node: OpIndex) {
        visit_min_or_max::<{ VectorLength::V128 as u8 }>(this, node, ArchOpcode::X64Minps, true);
    }

    pub unsafe fn visit_f32x4_pmax(this: *mut Self, node: OpIndex) {
        visit_min_or_max::<{ VectorLength::V128 as u8 }>(this, node, ArchOpcode::X64Maxps, true);
    }

    pub unsafe fn visit_f64x2_pmin(this: *mut Self, node: OpIndex) {
        visit_min_or_max::<{ VectorLength::V128 as u8 }>(this, node, ArchOpcode::X64Minpd, true);
    }

    pub unsafe fn visit_f64x2_pmax(this: *mut Self, node: OpIndex) {
        visit_min_or_max::<{ VectorLength::V128 as u8 }>(this, node, ArchOpcode::X64Maxpd, true);
    }

    pub unsafe fn visit_f32x8_pmin(this: *mut Self, node: OpIndex) {
        visit_min_or_max::<{ VectorLength::V256 as u8 }>(this, node, ArchOpcode::X64F32x8Pmin, true);
    }

    pub unsafe fn visit_f32x8_pmax(this: *mut Self, node: OpIndex) {
        visit_min_or_max::<{ VectorLength::V256 as u8 }>(this, node, ArchOpcode::X64F32x8Pmax, true);
    }

    pub unsafe fn visit_f64x4_pmin(this: *mut Self, node: OpIndex) {
        visit_min_or_max::<{ VectorLength::V256 as u8 }>(this, node, ArchOpcode::X64F64x4Pmin, true);
    }

    pub unsafe fn visit_f64x4_pmax(this: *mut Self, node: OpIndex) {
        visit_min_or_max::<{ VectorLength::V256 as u8 }>(this, node, ArchOpcode::X64F64x4Pmax, true);
    }

    pub unsafe fn visit_f32x4_relaxed_min(this: *mut Self, node: OpIndex) {
        visit_min_or_max::<{ VectorLength::V128 as u8 }>(this, node, ArchOpcode::X64Minps, false);
    }

    pub unsafe fn visit_f32x4_relaxed_max(this: *mut Self, node: OpIndex) {
        visit_min_or_max::<{ VectorLength::V128 as u8 }>(this, node, ArchOpcode::X64Maxps, false);
    }

    pub unsafe fn visit_f64x2_relaxed_min(this: *mut Self, node: OpIndex) {
        visit_min_or_max::<{ VectorLength::V128 as u8 }>(this, node, ArchOpcode::X64Minpd, false);
    }

    pub unsafe fn visit_f64x2_relaxed_max(this: *mut Self, node: OpIndex) {
        visit_min_or_max::<{ VectorLength::V128 as u8 }>(this, node, ArchOpcode::X64Maxpd, false);
    }

    pub unsafe fn visit_i32x4_ext_add_pairwise_i16x8_s(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.cast::<Simd128UnaryOp>(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand(
            this,
            ArchOpcode::X64I32x4ExtAddPairwiseI16x8S as u32,
            OperandGenerator::define_as_register(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Simd128UnaryOp::input(op).base),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_i32x8_ext_add_pairwise_i16x16_s(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.cast::<Simd256UnaryOp>(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand(
            this,
            ArchOpcode::X64I32x8ExtAddPairwiseI16x16S as u32,
            OperandGenerator::define_as_register(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Simd256UnaryOp::input(op)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_i32x4_ext_add_pairwise_i16x8_u(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.cast::<Simd128UnaryOp>(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand(
            this,
            ArchOpcode::X64I32x4ExtAddPairwiseI16x8U as u32,
            OperandGenerator::define_as_register(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Simd128UnaryOp::input(op).base),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_i32x8_ext_add_pairwise_i16x16_u(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.cast::<Simd256UnaryOp>(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand(
            this,
            ArchOpcode::X64I32x8ExtAddPairwiseI16x16U as u32,
            OperandGenerator::define_as_register(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Simd256UnaryOp::input(op)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_i16x8_ext_add_pairwise_i8x16_s(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.cast::<Simd128UnaryOp>(VAnyOrNone::from_op_index(node));
        // Codegen depends on dst != src.
        Self::emit_u32_instruction_operand(
            this,
            ArchOpcode::X64I16x8ExtAddPairwiseI8x16S as u32,
            OperandGenerator::define_as_register(&raw mut g.base, node),
            OperandGenerator::use_unique_register(&raw mut g.base, Simd128UnaryOp::input(op).base),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_i16x16_ext_add_pairwise_i8x32_s(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.cast::<Simd256UnaryOp>(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand(
            this,
            ArchOpcode::X64I16x16ExtAddPairwiseI8x32S as u32,
            OperandGenerator::define_as_register(&raw mut g.base, node),
            OperandGenerator::use_unique_register(&raw mut g.base, Simd256UnaryOp::input(op)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_i16x8_ext_add_pairwise_i8x16_u(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.cast::<Simd128UnaryOp>(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand(
            this,
            ArchOpcode::X64I16x8ExtAddPairwiseI8x16U as u32,
            OperandGenerator::define_as_register(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Simd128UnaryOp::input(op).base),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_i16x16_ext_add_pairwise_i8x32_u(this: *mut Self, node: OpIndex) {
        let op = (*this).base.cast::<Simd256UnaryOp>(VAnyOrNone::from_op_index(node));
        let mut g = X64OperandGenerator::new(this);
        Self::emit_u32_instruction_operand(
            this,
            ArchOpcode::X64I16x16ExtAddPairwiseI8x32U as u32,
            OperandGenerator::define_as_register(&raw mut g.base, node),
            OperandGenerator::use_unique_register(&raw mut g.base, Simd256UnaryOp::input(op)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_i8x16_popcnt(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.cast::<Simd128UnaryOp>(VAnyOrNone::from_op_index(node));
        if use_avx10_1() {
            Self::emit_u32_instruction_operand(
                this,
                ArchOpcode::X64I8x16Popcnt as u32,
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Simd128UnaryOp::input(op).base),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
            return;
        }
        let mut temps: [InstructionOperand; 1] = [OperandGenerator::temp_simd128_register(&raw mut g.base)];
        Self::emit_u32_instruction_operand(
            this,
            ArchOpcode::X64I8x16Popcnt as u32,
            OperandGenerator::define_as_register(&raw mut g.base, node),
            OperandGenerator::use_unique_register(&raw mut g.base, Simd128UnaryOp::input(op).base),
            arraysize!(temps),
            &raw mut temps as *mut InstructionOperand,
        );
    }

    pub unsafe fn visit_f64x2_convert_low_i32x4_u(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.cast::<Simd128UnaryOp>(VAnyOrNone::from_op_index(node));
        let dst: InstructionOperand = if Self::is_supported(this, CpuFeature::AVX) {
            OperandGenerator::define_as_register(&raw mut g.base, node)
        } else {
            OperandGenerator::define_same_as_first(&raw mut g.base, node)
        };
        Self::emit_u32_instruction_operand(
            this,
            ArchOpcode::X64F64x2ConvertLowI32x4U as u32,
            dst,
            OperandGenerator::use_register(&raw mut g.base, Simd128UnaryOp::input(op).base),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_i32x4_trunc_sat_f64x2_s_zero(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.cast::<Simd128UnaryOp>(VAnyOrNone::from_op_index(node));
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            // Requires dst != src.
            Self::emit_u32_instruction_operand(
                this,
                ArchOpcode::X64I32x4TruncSatF64x2SZero as u32,
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_unique_register(&raw mut g.base, Simd128UnaryOp::input(op).base),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand(
                this,
                ArchOpcode::X64I32x4TruncSatF64x2SZero as u32,
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Simd128UnaryOp::input(op).base),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i32x4_trunc_sat_f64x2_u_zero(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.cast::<Simd128UnaryOp>(VAnyOrNone::from_op_index(node));
        let dst: InstructionOperand = if CpuFeatures::is_supported(CpuFeature::AVX) {
            OperandGenerator::define_as_register(&raw mut g.base, node)
        } else {
            OperandGenerator::define_same_as_first(&raw mut g.base, node)
        };
        Self::emit_u32_instruction_operand(
            this,
            ArchOpcode::X64I32x4TruncSatF64x2UZero as u32,
            dst,
            OperandGenerator::use_register(&raw mut g.base, Simd128UnaryOp::input(op).base),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_i32x4_relaxed_trunc_f64x2_s_zero(this: *mut Self, node: OpIndex) {
        let op = (*this).base.cast::<Simd128UnaryOp>(VAnyOrNone::from_op_index(node));
        visit_float_unop(this, node, Simd128UnaryOp::input(op).base, ArchOpcode::X64Cvttpd2dq as u32);
    }

    pub unsafe fn visit_i32x4_relaxed_trunc_f64x2_u_zero(this: *mut Self, node: OpIndex) {
        let op = (*this).base.cast::<Simd128UnaryOp>(VAnyOrNone::from_op_index(node));
        visit_float_unop(this, node, Simd128UnaryOp::input(op).base, ArchOpcode::X64I32x4TruncF64x2UZero as u32);
    }

    pub unsafe fn visit_i32x4_relaxed_trunc_f32x4_s(this: *mut Self, node: OpIndex) {
        let op = (*this).base.cast::<Simd128UnaryOp>(VAnyOrNone::from_op_index(node));
        visit_float_unop(
            this,
            node,
            Simd128UnaryOp::input(op).base,
            ArchOpcode::X64Cvttps2dq as u32 | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
        );
    }

    pub unsafe fn visit_i32x4_relaxed_trunc_f32x4_u(this: *mut Self, node: OpIndex) {
        let op = (*this).base.cast::<Simd128UnaryOp>(VAnyOrNone::from_op_index(node));
        let mut g = X64OperandGenerator::new(this);
        let mut temps: [InstructionOperand; 1] = [OperandGenerator::temp_simd128_register(&raw mut g.base)];
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand(
                this,
                ArchOpcode::X64I32x4TruncF32x4U as u32,
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Simd128UnaryOp::input(op).base),
                arraysize!(temps),
                &raw mut temps as *mut InstructionOperand,
            );
        } else {
            Self::emit_u32_instruction_operand(
                this,
                ArchOpcode::X64I32x4TruncF32x4U as u32,
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Simd128UnaryOp::input(op).base),
                arraysize!(temps),
                &raw mut temps as *mut InstructionOperand,
            );
        }
    }

    pub unsafe fn visit_i32x8_relaxed_trunc_f32x8_s(this: *mut Self, node: OpIndex) {
        let op = (*this).base.cast::<Simd256UnaryOp>(VAnyOrNone::from_op_index(node));
        visit_float_unop(
            this,
            node,
            Simd256UnaryOp::input(op),
            ArchOpcode::X64Cvttps2dq as u32 | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
        );
    }

    pub unsafe fn visit_i32x8_relaxed_trunc_f32x8_u(this: *mut Self, node: OpIndex) {
        let op = (*this).base.cast::<Simd256UnaryOp>(VAnyOrNone::from_op_index(node));
        let mut g = X64OperandGenerator::new(this);
        let mut temps: [InstructionOperand; 1] = [OperandGenerator::temp_simd256_register(&raw mut g.base)];
        Self::emit_u32_instruction_operand(
            this,
            ArchOpcode::X64I32x8TruncF32x8U as u32,
            OperandGenerator::define_as_register(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Simd256UnaryOp::input(op)),
            arraysize!(temps),
            &raw mut temps as *mut InstructionOperand,
        );
    }

    pub unsafe fn visit_i64x2_gt_s(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.cast::<Simd128BinopOp>(VAnyOrNone::from_op_index(node));
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IGtS as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L64)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Simd128BinopOp::left(op).base),
                OperandGenerator::use_register(&raw mut g.base, Simd128BinopOp::right(op).base),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else if CpuFeatures::is_supported(CpuFeature::SSE4_2) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IGtS as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L64)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Simd128BinopOp::left(op).base),
                OperandGenerator::use_register(&raw mut g.base, Simd128BinopOp::right(op).base),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IGtS as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L64)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_unique_register(&raw mut g.base, Simd128BinopOp::left(op).base),
                OperandGenerator::use_unique_register(&raw mut g.base, Simd128BinopOp::right(op).base),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i64x2_ge_s(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.cast::<Simd128BinopOp>(VAnyOrNone::from_op_index(node));
        if CpuFeatures::is_supported(CpuFeature::AVX) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IGeS as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L64)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Simd128BinopOp::left(op).base),
                OperandGenerator::use_register(&raw mut g.base, Simd128BinopOp::right(op).base),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else if CpuFeatures::is_supported(CpuFeature::SSE4_2) {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IGeS as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L64)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_unique_register(&raw mut g.base, Simd128BinopOp::left(op).base),
                OperandGenerator::use_register(&raw mut g.base, Simd128BinopOp::right(op).base),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64IGeS as u32
                    | BitFieldLaneSize::encode_lane_size(LaneSize::L64)
                    | BitFieldVectorLength::encode_vector_length(VectorLength::V128),
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_unique_register(&raw mut g.base, Simd128BinopOp::left(op).base),
                OperandGenerator::use_unique_register(&raw mut g.base, Simd128BinopOp::right(op).base),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn visit_i64x4_ge_s(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.cast::<Simd256BinopOp>(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand_instruction_operand(
            this,
            ArchOpcode::X64IGeS as u32
                | BitFieldLaneSize::encode_lane_size(LaneSize::L64)
                | BitFieldVectorLength::encode_vector_length(VectorLength::V256),
            OperandGenerator::define_as_register(&raw mut g.base, node),
            OperandGenerator::use_register(&raw mut g.base, Simd256BinopOp::left(op)),
            OperandGenerator::use_register(&raw mut g.base, Simd256BinopOp::right(op)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_i64x2_abs(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.cast::<Simd128UnaryOp>(VAnyOrNone::from_op_index(node));
        let opcode = ArchOpcode::X64IAbs as u32
            | BitFieldLaneSize::encode_lane_size(LaneSize::L64)
            | BitFieldVectorLength::encode_vector_length(VectorLength::V128);
        if use_avx10_1() {
            Self::emit_u32_instruction_operand(
                this,
                opcode,
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Simd128UnaryOp::input(op).base),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
            return;
        }
        if Self::is_supported(this, CpuFeature::AVX) {
            Self::emit_u32_instruction_operand(
                this,
                opcode,
                OperandGenerator::define_as_register(&raw mut g.base, node),
                OperandGenerator::use_unique_register(&raw mut g.base, Simd128UnaryOp::input(op).base),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::emit_u32_instruction_operand(
                this,
                opcode,
                OperandGenerator::define_same_as_first(&raw mut g.base, node),
                OperandGenerator::use_register(&raw mut g.base, Simd128UnaryOp::input(op).base),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn can_optimize_f64x2_promote_low_f32x4(this: *mut Self, node: OpIndex) -> bool {
        let op = (*this).base.cast::<Simd128UnaryOp>(VAnyOrNone::from_op_index(node));
        let input = Simd128UnaryOp::input(op);
        (*this).base.is_op_mask_t::<{ OpMaskT12094627905585::MASK }, { OpMaskT12094627905585::VALUE }>(
            VAnyOrNone::from_v_simd128(input),
        ) && Self::can_cover(this, node, input.base)
    }

    pub unsafe fn visit_f64x2_promote_low_f32x4(this: *mut Self, node: OpIndex) {
        let op = (*this).base.cast::<Simd128UnaryOp>(VAnyOrNone::from_op_index(node));
        let mut code = ArchOpcode::X64F64x2PromoteLowF32x4 as u32;
        if Self::can_optimize_f64x2_promote_low_f32x4(this, node) {
            let input = Simd128UnaryOp::input(op);
            let load_transform = (*this).base.cast::<Simd128LoadTransformOp>(VAnyOrNone::from_v_simd128(input));
            if (*load_transform).load_kind.with_trap_handler() {
                code |= BitFieldMemoryAccessMode::encode_memory_access_mode(MemoryAccessMode::MemoryAccessTrapping);
            }
            // LoadTransforms cannot be eliminated, so they are visited even if
            // unused. Mark it as defined so that we don't visit it.
            Self::mark_as_defined(this, input.base);
            Self::visit_load_with_value(this, node, input.base, code);
            return;
        }
        visit_rr(this, node, code);
    }

    pub unsafe fn visit_i16x8_dot_i8x16_i7x16_s(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.cast::<Simd128BinopOp>(VAnyOrNone::from_op_index(node));
        let dst: InstructionOperand = if Self::is_supported(this, CpuFeature::AVX) {
            OperandGenerator::define_as_register(&raw mut g.base, node)
        } else {
            OperandGenerator::define_same_as_input(&raw mut g.base, node, 1)
        };
        Self::emit_u32_instruction_operand_instruction_operand(
            this,
            ArchOpcode::X64I16x8DotI8x16I7x16S as u32,
            dst,
            OperandGenerator::use_register(&raw mut g.base, Simd128BinopOp::left(op).base),
            OperandGenerator::use_register(&raw mut g.base, Simd128BinopOp::right(op).base),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_i32x4_dot_i8x16_i7x16_add_s(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.cast::<Simd128TernaryOp>(VAnyOrNone::from_op_index(node));
        if CpuFeatures::is_supported(CpuFeature::AVX_VNNI) {
            Self::emit_u32_instruction_operand_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64I32x4DotI8x16I7x16AddS as u32,
                OperandGenerator::define_same_as_input(&raw mut g.base, node, 2),
                OperandGenerator::use_register(
                    &raw mut g.base,
                    OperationT::<Simd128TernaryOp>::input_const(&raw const (*op).base.base, 0).base,
                ),
                OperandGenerator::use_register(
                    &raw mut g.base,
                    OperationT::<Simd128TernaryOp>::input_const(&raw const (*op).base.base, 1).base,
                ),
                OperandGenerator::use_register(
                    &raw mut g.base,
                    OperationT::<Simd128TernaryOp>::input_const(&raw const (*op).base.base, 2).base,
                ),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            let mut temps: [InstructionOperand; 1] = [OperandGenerator::temp_simd128_register(&raw mut g.base)];
            Self::emit_u32_instruction_operand_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64I32x4DotI8x16I7x16AddS as u32,
                OperandGenerator::define_same_as_input(&raw mut g.base, node, 2),
                OperandGenerator::use_unique_register(
                    &raw mut g.base,
                    OperationT::<Simd128TernaryOp>::input_const(&raw const (*op).base.base, 0).base,
                ),
                OperandGenerator::use_unique_register(
                    &raw mut g.base,
                    OperationT::<Simd128TernaryOp>::input_const(&raw const (*op).base.base, 1).base,
                ),
                OperandGenerator::use_unique_register(
                    &raw mut g.base,
                    OperationT::<Simd128TernaryOp>::input_const(&raw const (*op).base.base, 2).base,
                ),
                arraysize!(temps),
                &raw mut temps as *mut InstructionOperand,
            );
        }
    }

    pub unsafe fn visit_i16x16_dot_i8x32_i7x32_s(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.cast::<Simd256BinopOp>(VAnyOrNone::from_op_index(node));
        Self::emit_u32_instruction_operand_instruction_operand(
            this,
            ArchOpcode::X64I16x16DotI8x32I7x32S as u32,
            OperandGenerator::define_as_register(&raw mut g.base, node),
            OperandGenerator::use_unique_register(&raw mut g.base, Simd256BinopOp::left(op)),
            OperandGenerator::use_register(&raw mut g.base, Simd256BinopOp::right(op)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn visit_i32x8_dot_i8x32_i7x32_add_s(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.cast::<Simd256TernaryOp>(VAnyOrNone::from_op_index(node));
        if CpuFeatures::is_supported(CpuFeature::AVX_VNNI) {
            Self::emit_u32_instruction_operand_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64I32x8DotI8x32I7x32AddS as u32,
                OperandGenerator::define_same_as_input(&raw mut g.base, node, 2),
                OperandGenerator::use_register(
                    &raw mut g.base,
                    OperationT::<Simd256TernaryOp>::input_const(&raw const (*op).base.base, 0).base,
                ),
                OperandGenerator::use_register(
                    &raw mut g.base,
                    OperationT::<Simd256TernaryOp>::input_const(&raw const (*op).base.base, 1).base,
                ),
                OperandGenerator::use_register(
                    &raw mut g.base,
                    OperationT::<Simd256TernaryOp>::input_const(&raw const (*op).base.base, 2).base,
                ),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            let mut temps: [InstructionOperand; 1] = [OperandGenerator::temp_simd256_register(&raw mut g.base)];
            Self::emit_u32_instruction_operand_instruction_operand_instruction_operand(
                this,
                ArchOpcode::X64I32x8DotI8x32I7x32AddS as u32,
                OperandGenerator::define_same_as_input(&raw mut g.base, node, 2),
                OperandGenerator::use_unique_register(
                    &raw mut g.base,
                    OperationT::<Simd256TernaryOp>::input_const(&raw const (*op).base.base, 0).base,
                ),
                OperandGenerator::use_unique_register(
                    &raw mut g.base,
                    OperationT::<Simd256TernaryOp>::input_const(&raw const (*op).base.base, 1).base,
                ),
                OperandGenerator::use_unique_register(
                    &raw mut g.base,
                    OperationT::<Simd256TernaryOp>::input_const(&raw const (*op).base.base, 2).base,
                ),
                arraysize!(temps),
                &raw mut temps as *mut InstructionOperand,
            );
        }
    }

    pub unsafe fn visit_set_stack_pointer(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.cast::<SetStackPointerOp>(VAnyOrNone::from_op_index(node));
        let mut input = OperandGenerator::use_any(&raw mut g.base, SetStackPointerOp::value(op));
        Self::emit_u32_usize(
            this,
            ArchOpcode::ArchSetStackPointer as u32,
            0,
            std::ptr::null_mut::<InstructionOperand>(),
            1,
            &raw mut input,
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn add_output_to_select_continuation(
        this: *mut Self,
        g: *mut OperandGenerator,
        first_input_index: i32,
        node: OpIndex,
    ) {
        ZoneVector::<InstructionOperand>::push_back_move(
            &raw mut (*this).continuation_outputs,
            &mut if use_apx_cmovcc() {
                OperandGenerator::define_as_register(g, node)
            } else {
                OperandGenerator::define_same_as_input(g, node, first_input_index)
            },
        );
    }

    pub unsafe fn supported_machine_operator_flags() -> EnumSet<MachineOperatorBuilderFlag, usize> {
        let mut flags = bitor(MachineOperatorBuilderFlag::Word32ShiftIsSafe, MachineOperatorBuilderFlag::Word32Ctz)
            .bitor_2(MachineOperatorBuilderFlag::Word64Ctz)
            .bitor_2(MachineOperatorBuilderFlag::Word32Rol)
            .bitor_2(MachineOperatorBuilderFlag::Word64Rol)
            .bitor_2(MachineOperatorBuilderFlag::Word32Select)
            .bitor_2(MachineOperatorBuilderFlag::Word64Select);
        if CpuFeatures::is_supported(CpuFeature::POPCNT) {
            EnumSet::<MachineOperatorBuilderFlag, usize>::bitor_assign(
                &raw mut flags,
                bitor(MachineOperatorBuilderFlag::Word32Popcnt, MachineOperatorBuilderFlag::Word64Popcnt),
            );
        }
        if CpuFeatures::is_supported(CpuFeature::SSE4_1) {
            EnumSet::<MachineOperatorBuilderFlag, usize>::bitor_assign(
                &raw mut flags,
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
            EnumSet::<MachineOperatorBuilderFlag, usize>::bitor_assign(
                &raw mut flags,
                bitor(MachineOperatorBuilderFlag::Float16Arithmetic, MachineOperatorBuilderFlag::Float16MemAccess),
            );
            if CpuFeatures::is_supported(CpuFeature::AVX) {
                EnumSet::<MachineOperatorBuilderFlag, usize>::bitor_assign_machine_operator_builder_flag(
                    &raw mut flags,
                    MachineOperatorBuilderFlag::Float16RawBitsConversion,
                );
            }
        }
        flags
    }

    pub unsafe fn alignment_requirements() -> AlignmentRequirements {
        AlignmentRequirements::full_unaligned_access_support()
    }
}
