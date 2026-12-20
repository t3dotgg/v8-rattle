// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/backend/instruction-selector-impl.h

use std::ptr;
use crate::lib::algorithm::{CallWithContext, stable_sort};
use crate::lib::array::array;
use crate::lib::memory::allocator;
use crate::lib::utility::swap_mut;
use crate::lib::vector::vector;
use crate::src::base::logging::unreachable;
use crate::src::base::macros::bit_cast;
use crate::src::base::numerics::safe_conversions::{checked_cast_i32_usize, checked_cast_isize};
use crate::src::codegen::linkage_location::LinkageLocation;
use crate::src::codegen::machine_type::{MachineRepresentation, is_floating_point};
use crate::src::codegen::reloc_info::RelocInfoMode;
use crate::src::codegen::x64::register_x64::{Register, XMMRegister};
use crate::src::common::globals::{INT32_SIZE, SYSTEM_POINTER_SIZE};
use crate::src::compiler::backend::instruction::{
    BasicPolicy, Constant, ConstantOperand, ExtendedPolicy, InstructionOperand, InstructionSequence,
    UnallocatedOperand, UnallocatedOperandLifetime,
};
use crate::src::compiler::backend::instruction_codes::{ArchOpcode, FlagsCondition, negate_flags_condition};
use crate::src::compiler::backend::instruction_selector::{ConditionalCompare, InstructionSelector};
use crate::src::compiler::common_operator::RelocatablePtrConstantInfo;
use crate::src::compiler::turboshaft::graph::{Block, Graph};
use crate::src::compiler::turboshaft::index::{OpIndex, V};
use crate::src::compiler::turboshaft::operation_matcher::OperationMatcher;
use crate::src::compiler::turboshaft::operations::{ConstantOp, ConstantOpKind, OPERATION_T_OPCODE};
use crate::src::objects::tagged_index::TaggedIndex;
use crate::src::zone::zone_containers::ZoneVector;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CaseInfo {
    /// The case value.
    pub value: i32,
    /// The order for lowering to comparisons (less means earlier).
    pub order: i32,
    /// The basic blocks corresponding to the case value.
    pub branch: *mut Block,
}

/// Helper struct containing data about a table or lookup switch.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwitchInfo {
    pub cases: *const ZoneVector<CaseInfo>,
    /// minimum value of {cases}
    pub min_value: i32,
    /// maximum value of {cases}
    pub max_value: i32,
    /// |max_value - min_value| + 1
    pub value_range: usize,
    pub default_branch: *mut Block,
}

impl SwitchInfo {
    #[inline]
    pub unsafe fn new(
        cases: *const ZoneVector<CaseInfo>,
        min_value: i32,
        max_value: i32,
        default_branch: *mut Block,
    ) -> Self {
        let mut this = Self { cases, min_value, max_value, value_range: 0, default_branch };
        if ZoneVector::size(cases) != 0 {
            rt::dcheck!(min_value <= max_value);
            // Note that {value_range} can be 0 if {min_value} is -2^31 and
            // {max_value} is 2^31-1, so don't assume that it's non-zero below.
            this.value_range =
                1u32.wrapping_add(bit_cast::<u32, _>(&raw const max_value))
                    .wrapping_sub(bit_cast::<u32, _>(&raw const min_value)) as usize;
        } else {
            this.value_range = 0;
        }
        this
    }

    #[inline]
    pub unsafe fn cases_sorted_by_value(ret: *mut vector<CaseInfo, allocator<CaseInfo>>, this: *const Self) {
        *ret = vector::with_first_first(ZoneVector::begin((*this).cases), ZoneVector::end((*this).cases));
        let _result = rt::guard(ret);
        stable_sort::<_, _, 128>(vector::begin_mut(ret), vector::end_mut(ret), CasesSortedByValueClosure { _empty: 0 });
        core::mem::forget(_result);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CasesSortedByValueClosure {
    pub _empty: u8,
}

impl CasesSortedByValueClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, a: CaseInfo, b: CaseInfo) -> bool { a.value < b.value }
}

impl SwitchInfo {
    #[inline]
    pub unsafe fn cases_unsorted(this: *const Self) -> *const ZoneVector<CaseInfo> { (*this).cases }

    #[inline]
    pub unsafe fn min_value(this: *const Self) -> i32 { (*this).min_value }

    #[inline]
    pub unsafe fn value_range(this: *const Self) -> usize { (*this).value_range }

    #[inline]
    pub unsafe fn case_count(this: *const Self) -> usize { ZoneVector::size((*this).cases) }

    #[inline]
    pub unsafe fn default_branch(this: *const Self) -> *mut Block { (*this).default_branch }
}

rt::forward!(CasesSortedByValueClosure as CallWithContext<CaseInfo, CaseInfo, bool>: call(this: *const Self, a: CaseInfo, b: CaseInfo) -> bool = Self::call);

/// A helper class for the instruction selector that simplifies construction of
/// Operands. This class implements a base for architecture-specific helpers.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandGenerator {
    pub base: OperationMatcher,
    pub selector: *mut InstructionSelector,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum RegisterUseKind {
    UseRegister,
    UseUniqueRegister,
}

impl OperandGenerator {
    #[inline]
    pub unsafe fn new(selector: *mut InstructionSelector) -> Self {
        Self { base: OperationMatcher::new(InstructionSelector::schedule(selector)), selector }
    }

    #[inline]
    pub unsafe fn no_output(this: *mut Self) -> InstructionOperand {
        // Generates an invalid operand.
        InstructionOperand::new()
    }

    #[inline]
    pub unsafe fn define_as_register(this: *mut Self, node: OpIndex) -> InstructionOperand {
        Self::define(
            this,
            node,
            UnallocatedOperand::with_policy(ExtendedPolicy::MUST_HAVE_REGISTER, (*this).get_v_reg(node)),
        )
        .base
    }

    #[inline]
    pub unsafe fn define_same_as_input(this: *mut Self, node: OpIndex, input_index: i32) -> InstructionOperand {
        Self::define(this, node, UnallocatedOperand::with_input_index((*this).get_v_reg(node), input_index)).base
    }

    #[inline]
    pub unsafe fn define_same_as_first(this: *mut Self, node: OpIndex) -> InstructionOperand {
        Self::define_same_as_input(this, node, 0)
    }

    #[inline]
    pub unsafe fn define_as_fixed(this: *mut Self, node: OpIndex, reg: Register) -> InstructionOperand {
        Self::define(
            this,
            node,
            UnallocatedOperand::with_policy_and_virtual_register(
                ExtendedPolicy::FIXED_REGISTER,
                reg.base.code() as i32,
                (*this).get_v_reg(node),
            ),
        )
        .base
    }

    #[inline]
    pub unsafe fn define_as_fixed_xmm_register(this: *mut Self, node: OpIndex, reg: XMMRegister) -> InstructionOperand {
        Self::define(
            this,
            node,
            UnallocatedOperand::with_policy_and_virtual_register(
                ExtendedPolicy::FIXED_FP_REGISTER,
                reg.base.code() as i32,
                (*this).get_v_reg(node),
            ),
        )
        .base
    }

    #[inline]
    pub unsafe fn define_as_constant(this: *mut Self, node: OpIndex) -> InstructionOperand {
        InstructionSelector::mark_as_defined((*this).selector(), node);
        let virtual_register = (*this).get_v_reg(node);
        InstructionSequence::add_constant((*this).sequence(), virtual_register, Self::to_constant(this, node));
        ConstantOperand::new(virtual_register).base
    }

    #[inline]
    pub unsafe fn define_as_location(this: *mut Self, node: OpIndex, location: LinkageLocation) -> InstructionOperand {
        Self::define(this, node, Self::to_unallocated_operand(this, location, (*this).get_v_reg(node))).base
    }

    #[inline]
    pub unsafe fn define_as_dual_location(
        this: *mut Self,
        node: OpIndex,
        primary_location: LinkageLocation,
        secondary_location: LinkageLocation,
    ) -> InstructionOperand {
        Self::define(
            this,
            node,
            Self::to_dual_location_unallocated_operand(
                this,
                primary_location,
                secondary_location,
                (*this).get_v_reg(node),
            ),
        )
        .base
    }

    #[inline]
    pub unsafe fn use_(this: *mut Self, node: OpIndex) -> InstructionOperand {
        Self::use_with_operand(
            this,
            node,
            UnallocatedOperand::with_policy_and_lifetime(
                ExtendedPolicy::NONE,
                UnallocatedOperandLifetime::USED_AT_START,
                (*this).get_v_reg(node),
            ),
        )
        .base
    }

    #[inline]
    pub unsafe fn use_any_at_end(this: *mut Self, node: OpIndex) -> InstructionOperand {
        Self::use_with_operand(
            this,
            node,
            UnallocatedOperand::with_policy_and_lifetime(
                ExtendedPolicy::REGISTER_OR_SLOT,
                UnallocatedOperandLifetime::USED_AT_END,
                (*this).get_v_reg(node),
            ),
        )
        .base
    }

    #[inline]
    pub unsafe fn use_any(this: *mut Self, node: OpIndex) -> InstructionOperand {
        Self::use_with_operand(
            this,
            node,
            UnallocatedOperand::with_policy_and_lifetime(
                ExtendedPolicy::REGISTER_OR_SLOT,
                UnallocatedOperandLifetime::USED_AT_START,
                (*this).get_v_reg(node),
            ),
        )
        .base
    }

    #[inline]
    pub unsafe fn use_register(this: *mut Self, node: OpIndex) -> InstructionOperand {
        Self::use_with_operand(
            this,
            node,
            UnallocatedOperand::with_policy_and_lifetime(
                ExtendedPolicy::MUST_HAVE_REGISTER,
                UnallocatedOperandLifetime::USED_AT_START,
                (*this).get_v_reg(node),
            ),
        )
        .base
    }

    #[inline]
    pub unsafe fn use_unique_slot(this: *mut Self, node: OpIndex) -> InstructionOperand {
        Self::use_with_operand(
            this,
            node,
            UnallocatedOperand::with_policy(ExtendedPolicy::MUST_HAVE_SLOT, (*this).get_v_reg(node)),
        )
        .base
    }

    /// Use register or operand for the node. If a register is chosen, it won't
    /// alias any temporary or output registers.
    #[inline]
    pub unsafe fn use_unique(this: *mut Self, node: OpIndex) -> InstructionOperand {
        Self::use_with_operand(
            this,
            node,
            UnallocatedOperand::with_policy(ExtendedPolicy::NONE, (*this).get_v_reg(node)),
        )
        .base
    }

    /// Use a unique register for the node that does not alias any temporary or
    /// output registers.
    #[inline]
    pub unsafe fn use_unique_register(this: *mut Self, node: OpIndex) -> InstructionOperand {
        Self::use_with_operand(
            this,
            node,
            UnallocatedOperand::with_policy(ExtendedPolicy::MUST_HAVE_REGISTER, (*this).get_v_reg(node)),
        )
        .base
    }

    #[inline]
    pub unsafe fn use_register_with_unique_reg(
        this: *mut Self,
        node: OpIndex,
        unique_reg: RegisterUseKind,
    ) -> InstructionOperand {
        if matches!(unique_reg, RegisterUseKind::UseRegister) {
            Self::use_register(this, node)
        } else {
            Self::use_unique_register(this, node)
        }
    }

    #[inline]
    pub unsafe fn use_fixed(this: *mut Self, node: OpIndex, reg: Register) -> InstructionOperand {
        Self::use_with_operand(
            this,
            node,
            UnallocatedOperand::with_policy_and_virtual_register(
                ExtendedPolicy::FIXED_REGISTER,
                reg.base.code() as i32,
                (*this).get_v_reg(node),
            ),
        )
        .base
    }

    #[inline]
    pub unsafe fn use_fixed_xmm_register(this: *mut Self, node: OpIndex, reg: XMMRegister) -> InstructionOperand {
        Self::use_with_operand(
            this,
            node,
            UnallocatedOperand::with_policy_and_virtual_register(
                ExtendedPolicy::FIXED_FP_REGISTER,
                reg.base.code() as i32,
                (*this).get_v_reg(node),
            ),
        )
        .base
    }

    #[inline]
    pub unsafe fn use_immediate(this: *mut Self, immediate: i32) -> InstructionOperand {
        let mut t = rt::room!(Constant);
        InstructionSequence::add_immediate((*this).sequence(), {
            Constant::construct(&raw mut t, immediate);
            &raw mut t
        })
        .base
    }

    #[inline]
    pub unsafe fn use_immediate64(this: *mut Self, immediate: isize) -> InstructionOperand {
        InstructionSequence::add_immediate((*this).sequence(), &Constant::new(immediate)).base
    }

    #[inline]
    pub unsafe fn use_immediate_op_index(this: *mut Self, node: OpIndex) -> InstructionOperand {
        InstructionSequence::add_immediate((*this).sequence(), &Self::to_constant(this, node)).base
    }

    #[inline]
    pub unsafe fn use_location(this: *mut Self, node: OpIndex, location: LinkageLocation) -> InstructionOperand {
        Self::use_with_operand(this, node, Self::to_unallocated_operand(this, location, (*this).get_v_reg(node))).base
    }

    /// Used to force gap moves from the from_location to the to_location
    /// immediately before an instruction.
    #[inline]
    pub unsafe fn use_pointer_location(
        this: *mut Self,
        to_location: LinkageLocation,
        from_location: LinkageLocation,
    ) -> InstructionOperand {
        let casted_from_operand =
            UnallocatedOperand::cast_instruction_operand(&Self::temp_location(this, from_location));
        InstructionSelector::emit_u32(
            (*this).selector,
            ArchOpcode::ArchNop as u32,
            casted_from_operand.base,
            0,
            ptr::null_mut(),
        );
        Self::to_unallocated_operand(this, to_location, casted_from_operand.virtual_register()).base
    }

    #[inline]
    pub unsafe fn temp_register(this: *mut Self) -> InstructionOperand {
        UnallocatedOperand::with_policy_and_lifetime(
            ExtendedPolicy::MUST_HAVE_REGISTER,
            UnallocatedOperandLifetime::USED_AT_START,
            InstructionSequence::next_virtual_register((*this).sequence()),
        )
        .base
    }

    #[inline]
    pub unsafe fn use_register_for_vreg(this: *mut Self, vreg: i32) -> InstructionOperand {
        UnallocatedOperand::with_policy_and_lifetime(
            ExtendedPolicy::MUST_HAVE_REGISTER,
            UnallocatedOperandLifetime::USED_AT_START,
            vreg,
        )
        .base
    }

    #[inline]
    pub unsafe fn temp_double_register(this: *mut Self) -> InstructionOperand {
        let op = UnallocatedOperand::with_policy_and_lifetime(
            ExtendedPolicy::MUST_HAVE_REGISTER,
            UnallocatedOperandLifetime::USED_AT_START,
            InstructionSequence::next_virtual_register((*this).sequence()),
        );
        InstructionSequence::mark_as_representation(
            (*this).sequence(),
            MachineRepresentation::Float64,
            op.virtual_register(),
        );
        op.base
    }

    #[inline]
    pub unsafe fn temp_simd128_register(this: *mut Self) -> InstructionOperand {
        let op = UnallocatedOperand::with_policy_and_lifetime(
            ExtendedPolicy::MUST_HAVE_REGISTER,
            UnallocatedOperandLifetime::USED_AT_START,
            InstructionSequence::next_virtual_register((*this).sequence()),
        );
        InstructionSequence::mark_as_representation(
            (*this).sequence(),
            MachineRepresentation::Simd128,
            op.virtual_register(),
        );
        op.base
    }

    #[inline]
    pub unsafe fn temp_simd256_register(this: *mut Self) -> InstructionOperand {
        let op = UnallocatedOperand::with_policy_and_lifetime(
            ExtendedPolicy::MUST_HAVE_REGISTER,
            UnallocatedOperandLifetime::USED_AT_START,
            InstructionSequence::next_virtual_register((*this).sequence()),
        );
        InstructionSequence::mark_as_representation(
            (*this).sequence(),
            MachineRepresentation::Simd256,
            op.virtual_register(),
        );
        op.base
    }

    #[inline]
    pub unsafe fn temp_register_with_reg(this: *mut Self, reg: Register) -> InstructionOperand {
        UnallocatedOperand::with_policy_and_virtual_register(
            ExtendedPolicy::FIXED_REGISTER,
            reg.base.code() as i32,
            InstructionOperand::INVALID_VIRTUAL_REGISTER,
        )
        .base
    }

    #[inline]
    pub unsafe fn temp_immediate(this: *mut Self, imm: i32) -> InstructionOperand {
        let mut t = rt::room!(Constant);
        InstructionSequence::add_immediate((*this).sequence(), {
            Constant::construct(&raw mut t, imm);
            &raw mut t
        })
        .base
    }

    #[inline]
    pub unsafe fn temp_location(this: *mut Self, location: LinkageLocation) -> InstructionOperand {
        Self::to_unallocated_operand(this, location, InstructionSequence::next_virtual_register((*this).sequence()))
            .base
    }

    #[inline]
    pub unsafe fn label(this: *mut Self, block: *mut Block) -> InstructionOperand {
        InstructionSequence::add_immediate(
            (*this).sequence(),
            &Constant::from_rpo_number(InstructionSelector::rpo_number((*this).selector, block)),
        )
        .base
    }

    #[inline]
    pub unsafe fn turboshaft_graph(self) -> *mut Graph { InstructionSelector::turboshaft_graph(self.selector()) }

    #[inline]
    pub unsafe fn selector(self) -> *mut InstructionSelector { self.selector }

    #[inline]
    pub unsafe fn sequence(self) -> *mut InstructionSequence { InstructionSelector::sequence(self.selector()) }

    #[inline]
    pub unsafe fn get_v_reg(self, node: OpIndex) -> i32 {
        InstructionSelector::get_virtual_register(self.selector, node)
    }

    #[inline]
    pub unsafe fn to_constant(this: *mut Self, node: OpIndex) -> Constant {
        let constant =
            (*(*this).selector).base.try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(V::from_op_index(node));
        if !constant.is_null() {
            match (*constant).kind {
                ConstantOpKind::Word32 => {
                    return {
                        rt::local!(v = Constant::construct(ConstantOp::word32(constant) as i32));
                        *v
                    };
                }
                ConstantOpKind::Word64 => return Constant::new(ConstantOp::word64(constant) as isize),
                ConstantOpKind::Smi => return Constant::new(ConstantOp::smi(constant).base.ptr() as isize),
                ConstantOpKind::HeapObject
                | ConstantOpKind::CompressedHeapObject
                | ConstantOpKind::TrustedHeapObject => {
                    return Constant::with_obj(
                        ConstantOp::handle(constant),
                        matches!((*constant).kind, ConstantOpKind::CompressedHeapObject),
                    );
                }
                ConstantOpKind::External => {
                    return Constant::from_external_reference(ConstantOp::external_reference(constant));
                }
                ConstantOpKind::Number => return Constant::from_float64(ConstantOp::number(constant)),
                ConstantOpKind::Float32 => return Constant::from_float32(ConstantOp::float32(constant)),
                ConstantOpKind::Float64 => return Constant::from_float64(ConstantOp::float64(constant)),
                ConstantOpKind::TaggedIndex => {
                    // Unencoded index value.
                    let value = ConstantOp::tagged_index(constant) as isize;
                    // DCHECK(TaggedIndex::is_valid(value));
                    // Generate it as 32/64-bit constant in a tagged form.
                    let tagged_index = TaggedIndex::from_intptr(value).base.ptr();
                    if SYSTEM_POINTER_SIZE == INT32_SIZE {
                        return {
                            rt::local!(v = Constant::construct(tagged_index as i32));
                            *v
                        };
                    } else {
                        return Constant::new(tagged_index as isize);
                    }
                }
                ConstantOpKind::RelocatableWasmCall | ConstantOpKind::RelocatableWasmStubCall => {
                    let value = ConstantOp::integral(constant);
                    let mode: RelocInfoMode = if matches!((*constant).kind, ConstantOpKind::RelocatableWasmCall) {
                        RelocInfoMode::WASM_CALL
                    } else {
                        RelocInfoMode::WASM_STUB_CALL
                    };
                    return {
                        rt::local!(
                            v = Constant::construct_from_relocatable_ptr_constant_info(
                                RelocatablePtrConstantInfo::new_isize(checked_cast_isize(value), mode)
                            )
                        );
                        *v
                    };
                }
                ConstantOpKind::RelocatableWasmCanonicalSignatureId => {
                    return {
                        rt::local!(
                            v = Constant::construct_from_relocatable_ptr_constant_info(
                                RelocatablePtrConstantInfo::new(
                                    checked_cast_i32_usize(ConstantOp::integral(constant)),
                                    RelocInfoMode::WASM_CANONICAL_SIG_ID
                                )
                            )
                        );
                        *v
                    };
                }
                ConstantOpKind::RelocatableWasmCodePointer => {
                    return {
                        rt::local!(
                            v = Constant::construct_from_relocatable_ptr_constant_info(
                                RelocatablePtrConstantInfo::new_isize(
                                    checked_cast_isize(ConstantOp::integral(constant)),
                                    RelocInfoMode::WASM_CODE_POINTER
                                )
                            )
                        );
                        *v
                    };
                }
                ConstantOpKind::RelocatableWasmIndirectCallTarget => {
                    let value = ConstantOp::integral(constant);
                    return {
                        rt::local!(
                            v = Constant::construct_from_relocatable_ptr_constant_info(
                                RelocatablePtrConstantInfo::new(
                                    checked_cast_i32_usize(value),
                                    RelocInfoMode::WASM_CODE_POINTER_TABLE_ENTRY
                                )
                            )
                        );
                        *v
                    };
                }
            }
        }
        unreachable!()
    }

    #[inline]
    pub unsafe fn define(this: *mut Self, node: OpIndex, operand: UnallocatedOperand) -> UnallocatedOperand {
        rt::dcheck!(node.valid());
        rt::dcheck!(operand.virtual_register() == (*this).get_v_reg(node));
        InstructionSelector::mark_as_defined((*this).selector(), node);
        operand
    }

    #[inline]
    pub unsafe fn use_with_operand(this: *mut Self, node: OpIndex, operand: UnallocatedOperand) -> UnallocatedOperand {
        rt::dcheck!(node.valid());
        rt::dcheck!(operand.virtual_register() == (*this).get_v_reg(node));
        InstructionSelector::mark_as_used((*this).selector(), node);
        operand
    }

    #[inline]
    pub unsafe fn to_dual_location_unallocated_operand(
        this: *mut Self,
        primary_location: LinkageLocation,
        secondary_location: LinkageLocation,
        virtual_register: i32,
    ) -> UnallocatedOperand {
        // We only support the primary location being a register and the secondary
        // one a slot.
        rt::dcheck!(primary_location.is_register() && secondary_location.is_callee_frame_slot());
        let reg_id = primary_location.as_register();
        let slot_id = secondary_location.as_callee_frame_slot();
        UnallocatedOperand::with_slot_id(reg_id, slot_id, virtual_register)
    }

    #[inline]
    pub unsafe fn to_unallocated_operand(
        this: *mut Self,
        location: LinkageLocation,
        virtual_register: i32,
    ) -> UnallocatedOperand {
        if location.is_any_register() || location.is_null_register() {
            // any machine register.
            return UnallocatedOperand::with_policy(ExtendedPolicy::MUST_HAVE_REGISTER, virtual_register);
        }
        if location.is_caller_frame_slot() {
            // a location on the caller frame.
            return UnallocatedOperand::with_policy_basic_policy(
                BasicPolicy::FIXED_SLOT,
                location.as_caller_frame_slot(),
                virtual_register,
            );
        }
        if location.is_callee_frame_slot() {
            // a spill location on this (callee) frame.
            return UnallocatedOperand::with_policy_basic_policy(
                BasicPolicy::FIXED_SLOT,
                location.as_callee_frame_slot(),
                virtual_register,
            );
        }
        // a fixed register.
        if is_floating_point(location.get_type().representation()) {
            return UnallocatedOperand::with_policy_and_virtual_register(
                ExtendedPolicy::FIXED_FP_REGISTER,
                location.as_register(),
                virtual_register,
            );
        }
        UnallocatedOperand::with_policy_and_virtual_register(
            ExtendedPolicy::FIXED_REGISTER,
            location.as_register(),
            virtual_register,
        )
    }
}

// Compare chain support for conditional compare (ccmp) instruction selection.
// Shared between ARM64 and x64 (APX) backends.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompareChainNode {
    pub node_kind: CompareChainNodeNodeKind,
    pub user_condition: FlagsCondition,
    pub requires_negation: bool,
    pub is_test: bool,
    pub node: OpIndex,
    pub lhs: *mut CompareChainNode,
    pub rhs: *mut CompareChainNode,
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CompareChainNodeNodeKind {
    FlagSetting,
    LogicalCombine,
}

impl CompareChainNode {
    #[inline]
    pub unsafe fn new(n: OpIndex, condition: FlagsCondition, is_test: bool) -> Self {
        Self {
            node_kind: CompareChainNodeNodeKind::FlagSetting,
            user_condition: condition,
            requires_negation: false,
            is_test,
            node: n,
            lhs: ptr::null_mut(),
            rhs: ptr::null_mut(),
        }
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, n: OpIndex, l: *mut Self, r: *mut Self) {
        (*this).node_kind = CompareChainNodeNodeKind::LogicalCombine;
        (*this).requires_negation = false;
        (*this).is_test = false;
        (*this).node = n;
        (*this).lhs = l;
        (*this).rhs = r;
        // Canonicalise the chain with cmps on the right.
        if Self::is_flag_setting((*this).lhs) && !Self::is_flag_setting((*this).rhs) {
            swap_mut(&raw mut (*this).lhs, &raw mut (*this).rhs);
        }
    }

    #[inline]
    pub unsafe fn set_condition(this: *mut Self, condition: FlagsCondition) {
        // DCHECK(IsLogicalCombine());
        (*this).user_condition = condition;
        if (*this).requires_negation {
            Self::negate_flags(this);
        }
    }

    #[inline]
    pub unsafe fn mark_requires_negation(this: *mut Self) {
        if Self::is_flag_setting(this) {
            Self::negate_flags(this);
        } else {
            (*this).requires_negation = !(*this).requires_negation;
        }
    }

    #[inline]
    pub unsafe fn negate_flags(this: *mut Self) {
        (*this).user_condition = negate_flags_condition((*this).user_condition);
        (*this).requires_negation = false;
    }

    #[inline]
    pub unsafe fn is_legal_first_combine(this: *const Self) -> bool {
        // DCHECK(IsLogicalCombine());
        // We need two cmps feeding the first logic op.
        Self::is_flag_setting((*this).lhs) && Self::is_flag_setting((*this).rhs)
    }

    #[inline]
    pub unsafe fn is_flag_setting(this: *const Self) -> bool {
        matches!((*this).node_kind, CompareChainNodeNodeKind::FlagSetting)
    }

    #[inline]
    pub unsafe fn is_test(this: *const Self) -> bool { (*this).is_test }

    #[inline]
    pub unsafe fn node(this: *const Self) -> OpIndex { (*this).node }

    #[inline]
    pub unsafe fn user_condition(this: *const Self) -> FlagsCondition { (*this).user_condition }

    #[inline]
    // DCHECK(IsLogicalCombine());
    pub unsafe fn lhs(this: *const Self) -> *mut Self { (*this).lhs }

    #[inline]
    // DCHECK(IsLogicalCombine());
    pub unsafe fn rhs(this: *const Self) -> *mut Self { (*this).rhs }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompareSequence {
    pub cmp: OpIndex,
    pub left: OpIndex,
    pub right: OpIndex,
    pub opcode: u32,
    pub ccmps: array<ConditionalCompare, 4>,
    pub num_ccmps: u32,
}

impl CompareSequence {
    #[inline]
    pub unsafe fn initial_compare(this: *mut Self, op: OpIndex, l: OpIndex, r: OpIndex, opcode: u32) {
        rt::dcheck!(!Self::has_compare(this));
        (*this).cmp = op;
        (*this).left = l;
        (*this).right = r;
        (*this).opcode = opcode;
    }

    #[inline]
    pub unsafe fn has_compare(this: *const Self) -> bool { (*this).cmp.valid() }

    #[inline]
    pub unsafe fn add_conditional_compare(
        this: *mut Self,
        code: u32,
        ccmp_condition: FlagsCondition,
        default_flags: FlagsCondition,
        ccmp_lhs: OpIndex,
        ccmp_rhs: OpIndex,
    ) {
        *array::at_mut(&raw mut (*this).ccmps, (*this).num_ccmps as usize) =
            ConditionalCompare { code, compare_condition: ccmp_condition, default_flags, lhs: ccmp_lhs, rhs: ccmp_rhs };
        (*this).num_ccmps = (*this).num_ccmps.wrapping_add(1);
    }
}
