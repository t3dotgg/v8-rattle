// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/backend/instruction-selector-impl.h

use crate::lib::__algorithm::stable_sort::stable_sort___wrap_iter_CaseInfo_ptr_Lambda;
use crate::lib::__utility::swap::__Cr_swap_T_T_41_4e003;
use crate::lib::__vector::vector::vector_CaseInfo;
use crate::lib::array::__Cr_array_b7f31;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::macros::base_bit_cast_T_144_2b5b3;
use crate::src::base::numerics::safe_conversions::{
    checked_cast_i32_CheckOnFailure_usize, checked_cast_isize_CheckOnFailure_usize,
};
use crate::src::codegen::linkage_location::LinkageLocation;
use crate::src::codegen::machine_type::{IsFloatingPoint, machine_representation};
use crate::src::codegen::reloc_info::{RelocInfo, RelocInfo_Mode};
use crate::src::codegen::x64::register_x64::{Register, XMMRegister};
use crate::src::common::globals::{kInt32Size, kSystemPointerSize};
use crate::src::compiler::backend::instruction::{
    Constant, ConstantOperand, InstructionOperand, InstructionSequence, UnallocatedOperand,
};
use crate::src::compiler::backend::instruction_codes::{FlagsCondition, NegateFlagsCondition, kArchNop};
use crate::src::compiler::backend::instruction_selector::{FlagsContinuation_ConditionalCompare, InstructionSelector};
use crate::src::compiler::common_operator::RelocatablePtrConstantInfo;
use crate::src::compiler::turboshaft::graph::{Block, Graph};
use crate::src::compiler::turboshaft::index::{OpIndex, V_AnyOrNone};
use crate::src::compiler::turboshaft::operation_matcher::OperationMatcher;
use crate::src::compiler::turboshaft::operations::{ConstantOp, constant_op_kind, opcode_};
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
    pub cases_: *const ZoneVector<CaseInfo>,
    /// minimum value of {cases_}
    pub min_value_: i32,
    /// maximum value of {cases_}
    pub max_value_: i32,
    /// |max_value - min_value| + 1
    pub value_range_: usize,
    pub default_branch_: *mut Block,
}

impl SwitchInfo {
    #[inline]
    pub unsafe fn new(
        cases: *const ZoneVector<CaseInfo>,
        min_value: i32,
        max_value: i32,
        default_branch: *mut Block,
    ) -> Self {
        let mut this = Self {
            cases_: cases,
            min_value_: min_value,
            max_value_: max_value,
            value_range_: 0,
            default_branch_: default_branch,
        };
        if ZoneVector::<CaseInfo>::size(cases) != 0 {
            // Note that {value_range} can be 0 if {min_value} is -2^31 and
            // {max_value} is 2^31-1, so don't assume that it's non-zero below.
            this.value_range_ =
                1u32.wrapping_add(base_bit_cast_T_144_2b5b3::<i32, u32>(&raw const max_value))
                    .wrapping_sub(base_bit_cast_T_144_2b5b3::<i32, u32>(&raw const min_value)) as usize;
        } else {
            this.value_range_ = 0;
        }
        this
    }

    #[inline]
    pub unsafe fn CasesSortedByValue(ret: *mut vector_CaseInfo, this: *const Self) {
        vector_CaseInfo::__Cr_ctor_T_T_211_ffbdf(
            ret,
            ZoneVector::<CaseInfo>::begin_const((*this).cases_),
            ZoneVector::<CaseInfo>::end_const((*this).cases_),
        );
        let _result = rt::guard(ret);
        stable_sort___wrap_iter_CaseInfo_ptr_Lambda(
            vector_CaseInfo::begin(ret),
            vector_CaseInfo::end(ret),
            SwitchInfo_CasesSortedByValue_Lambda { _empty: 0 },
        );
        core::mem::forget(_result);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwitchInfo_CasesSortedByValue_Lambda {
    pub _empty: u8,
}

impl SwitchInfo_CasesSortedByValue_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, a: CaseInfo, b: CaseInfo) -> bool { a.value < b.value }
}

impl SwitchInfo {
    #[inline]
    pub unsafe fn CasesUnsorted(this: *const Self) -> *const ZoneVector<CaseInfo> { (*this).cases_ }

    #[inline]
    pub unsafe fn min_value(this: *const Self) -> i32 { (*this).min_value_ }

    #[inline]
    pub unsafe fn value_range(this: *const Self) -> usize { (*this).value_range_ }

    #[inline]
    pub unsafe fn case_count(this: *const Self) -> usize { ZoneVector::<CaseInfo>::size((*this).cases_) }

    #[inline]
    pub unsafe fn default_branch(this: *const Self) -> *mut Block { (*this).default_branch_ }
}

/// A helper class for the instruction selector that simplifies construction of
/// Operands. This class implements a base for architecture-specific helpers.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandGenerator {
    pub base: OperationMatcher,
    pub selector_: *mut InstructionSelector,
}

impl OperandGenerator {
    #[inline]
    pub unsafe fn new(selector: *mut InstructionSelector) -> Self {
        Self { base: OperationMatcher::new(InstructionSelector::schedule(selector)), selector_: selector }
    }

    #[inline]
    pub unsafe fn NoOutput(this: *mut Self) -> InstructionOperand {
        // Generates an invalid operand.
        InstructionOperand::new()
    }

    #[inline]
    pub unsafe fn DefineAsRegister(this: *mut Self, node: OpIndex) -> InstructionOperand {
        Self::Define(
            this,
            node,
            UnallocatedOperand::new_ExtendedPolicy_i32(UnallocatedOperand::MUST_HAVE_REGISTER, (*this).GetVReg(node)),
        )
        .base
    }

    #[inline]
    pub unsafe fn DefineSameAsInput(this: *mut Self, node: OpIndex, input_index: i32) -> InstructionOperand {
        Self::Define(this, node, UnallocatedOperand::new_i32_i32((*this).GetVReg(node), input_index)).base
    }

    #[inline]
    pub unsafe fn DefineSameAsFirst(this: *mut Self, node: OpIndex) -> InstructionOperand {
        Self::DefineSameAsInput(this, node, 0)
    }

    #[inline]
    pub unsafe fn DefineAsFixed(this: *mut Self, node: OpIndex, reg: Register) -> InstructionOperand {
        Self::Define(
            this,
            node,
            UnallocatedOperand::new_ExtendedPolicy_i32_i32(
                UnallocatedOperand::FIXED_REGISTER,
                reg.base.code() as i32,
                (*this).GetVReg(node),
            ),
        )
        .base
    }

    #[inline]
    pub unsafe fn DefineAsFixed_XMMRegister(this: *mut Self, node: OpIndex, reg: XMMRegister) -> InstructionOperand {
        Self::Define(
            this,
            node,
            UnallocatedOperand::new_ExtendedPolicy_i32_i32(
                UnallocatedOperand::FIXED_FP_REGISTER,
                reg.base.code() as i32,
                (*this).GetVReg(node),
            ),
        )
        .base
    }

    #[inline]
    pub unsafe fn DefineAsConstant(this: *mut Self, node: OpIndex) -> InstructionOperand {
        InstructionSelector::MarkAsDefined((*this).selector(), node);
        let virtual_register = (*this).GetVReg(node);
        InstructionSequence::AddConstant((*this).sequence(), virtual_register, Self::ToConstant(this, node));
        ConstantOperand::new(virtual_register).base
    }

    #[inline]
    pub unsafe fn DefineAsLocation(this: *mut Self, node: OpIndex, location: LinkageLocation) -> InstructionOperand {
        Self::Define(this, node, Self::ToUnallocatedOperand(this, location, (*this).GetVReg(node))).base
    }

    #[inline]
    pub unsafe fn DefineAsDualLocation(
        this: *mut Self,
        node: OpIndex,
        primary_location: LinkageLocation,
        secondary_location: LinkageLocation,
    ) -> InstructionOperand {
        Self::Define(
            this,
            node,
            Self::ToDualLocationUnallocatedOperand(this, primary_location, secondary_location, (*this).GetVReg(node)),
        )
        .base
    }

    #[inline]
    pub unsafe fn Use(this: *mut Self, node: OpIndex) -> InstructionOperand {
        Self::Use_UnallocatedOperand(
            this,
            node,
            UnallocatedOperand::new_ExtendedPolicy_Lifetime_i32(
                UnallocatedOperand::NONE,
                UnallocatedOperand::USED_AT_START,
                (*this).GetVReg(node),
            ),
        )
        .base
    }

    #[inline]
    pub unsafe fn UseAnyAtEnd(this: *mut Self, node: OpIndex) -> InstructionOperand {
        Self::Use_UnallocatedOperand(
            this,
            node,
            UnallocatedOperand::new_ExtendedPolicy_Lifetime_i32(
                UnallocatedOperand::REGISTER_OR_SLOT,
                UnallocatedOperand::USED_AT_END,
                (*this).GetVReg(node),
            ),
        )
        .base
    }

    #[inline]
    pub unsafe fn UseAny(this: *mut Self, node: OpIndex) -> InstructionOperand {
        Self::Use_UnallocatedOperand(
            this,
            node,
            UnallocatedOperand::new_ExtendedPolicy_Lifetime_i32(
                UnallocatedOperand::REGISTER_OR_SLOT,
                UnallocatedOperand::USED_AT_START,
                (*this).GetVReg(node),
            ),
        )
        .base
    }

    #[inline]
    pub unsafe fn UseRegister(this: *mut Self, node: OpIndex) -> InstructionOperand {
        Self::Use_UnallocatedOperand(
            this,
            node,
            UnallocatedOperand::new_ExtendedPolicy_Lifetime_i32(
                UnallocatedOperand::MUST_HAVE_REGISTER,
                UnallocatedOperand::USED_AT_START,
                (*this).GetVReg(node),
            ),
        )
        .base
    }

    #[inline]
    pub unsafe fn UseUniqueSlot(this: *mut Self, node: OpIndex) -> InstructionOperand {
        Self::Use_UnallocatedOperand(
            this,
            node,
            UnallocatedOperand::new_ExtendedPolicy_i32(UnallocatedOperand::MUST_HAVE_SLOT, (*this).GetVReg(node)),
        )
        .base
    }

    /// Use register or operand for the node. If a register is chosen, it won't
    /// alias any temporary or output registers.
    #[inline]
    pub unsafe fn UseUnique(this: *mut Self, node: OpIndex) -> InstructionOperand {
        Self::Use_UnallocatedOperand(
            this,
            node,
            UnallocatedOperand::new_ExtendedPolicy_i32(UnallocatedOperand::NONE, (*this).GetVReg(node)),
        )
        .base
    }

    /// Use a unique register for the node that does not alias any temporary or
    /// output registers.
    #[inline]
    pub unsafe fn UseUniqueRegister(this: *mut Self, node: OpIndex) -> InstructionOperand {
        Self::Use_UnallocatedOperand(
            this,
            node,
            UnallocatedOperand::new_ExtendedPolicy_i32(UnallocatedOperand::MUST_HAVE_REGISTER, (*this).GetVReg(node)),
        )
        .base
    }
}

pub type OperandGenerator_RegisterUseKind = i32;
pub mod operand_generator_register_use_kind {
    pub const kUseRegister: i32 = 0;
    pub const kUseUniqueRegister: i32 = 1;
}

impl OperandGenerator {
    #[inline]
    pub unsafe fn UseRegister_RegisterUseKind(
        this: *mut Self,
        node: OpIndex,
        unique_reg: OperandGenerator_RegisterUseKind,
    ) -> InstructionOperand {
        if unique_reg == operand_generator_register_use_kind::kUseRegister {
            Self::UseRegister(this, node)
        } else {
            Self::UseUniqueRegister(this, node)
        }
    }

    #[inline]
    pub unsafe fn UseFixed(this: *mut Self, node: OpIndex, reg: Register) -> InstructionOperand {
        Self::Use_UnallocatedOperand(
            this,
            node,
            UnallocatedOperand::new_ExtendedPolicy_i32_i32(
                UnallocatedOperand::FIXED_REGISTER,
                reg.base.code() as i32,
                (*this).GetVReg(node),
            ),
        )
        .base
    }

    #[inline]
    pub unsafe fn UseFixed_XMMRegister(this: *mut Self, node: OpIndex, reg: XMMRegister) -> InstructionOperand {
        Self::Use_UnallocatedOperand(
            this,
            node,
            UnallocatedOperand::new_ExtendedPolicy_i32_i32(
                UnallocatedOperand::FIXED_FP_REGISTER,
                reg.base.code() as i32,
                (*this).GetVReg(node),
            ),
        )
        .base
    }

    #[inline]
    pub unsafe fn UseImmediate(this: *mut Self, immediate: i32) -> InstructionOperand {
        let mut t_1 = rt::room!(Constant);
        InstructionSequence::AddImmediate((*this).sequence(), {
            Constant::ctor(&raw mut t_1, immediate);
            &raw mut t_1
        })
        .base
    }

    #[inline]
    pub unsafe fn UseImmediate64(this: *mut Self, immediate: isize) -> InstructionOperand {
        InstructionSequence::AddImmediate((*this).sequence(), &Constant::new_isize(immediate)).base
    }

    #[inline]
    pub unsafe fn UseImmediate_OpIndex(this: *mut Self, node: OpIndex) -> InstructionOperand {
        InstructionSequence::AddImmediate((*this).sequence(), &Self::ToConstant(this, node)).base
    }

    #[inline]
    pub unsafe fn UseLocation(this: *mut Self, node: OpIndex, location: LinkageLocation) -> InstructionOperand {
        Self::Use_UnallocatedOperand(this, node, Self::ToUnallocatedOperand(this, location, (*this).GetVReg(node))).base
    }

    /// Used to force gap moves from the from_location to the to_location
    /// immediately before an instruction.
    #[inline]
    pub unsafe fn UsePointerLocation(
        this: *mut Self,
        to_location: LinkageLocation,
        from_location: LinkageLocation,
    ) -> InstructionOperand {
        let casted_from_operand =
            UnallocatedOperand::cast_InstructionOperand_ref(&Self::TempLocation(this, from_location));
        InstructionSelector::Emit_u32_InstructionOperand_usize_InstructionOperand(
            (*this).selector_,
            kArchNop,
            casted_from_operand.base,
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
        Self::ToUnallocatedOperand(this, to_location, casted_from_operand.virtual_register()).base
    }

    #[inline]
    pub unsafe fn TempRegister(this: *mut Self) -> InstructionOperand {
        UnallocatedOperand::new_ExtendedPolicy_Lifetime_i32(
            UnallocatedOperand::MUST_HAVE_REGISTER,
            UnallocatedOperand::USED_AT_START,
            InstructionSequence::NextVirtualRegister((*this).sequence()),
        )
        .base
    }

    #[inline]
    pub unsafe fn UseRegisterForVreg(this: *mut Self, vreg: i32) -> InstructionOperand {
        UnallocatedOperand::new_ExtendedPolicy_Lifetime_i32(
            UnallocatedOperand::MUST_HAVE_REGISTER,
            UnallocatedOperand::USED_AT_START,
            vreg,
        )
        .base
    }

    #[inline]
    pub unsafe fn TempDoubleRegister(this: *mut Self) -> InstructionOperand {
        let op = UnallocatedOperand::new_ExtendedPolicy_Lifetime_i32(
            UnallocatedOperand::MUST_HAVE_REGISTER,
            UnallocatedOperand::USED_AT_START,
            InstructionSequence::NextVirtualRegister((*this).sequence()),
        );
        InstructionSequence::MarkAsRepresentation(
            (*this).sequence(),
            machine_representation::kFloat64,
            op.virtual_register(),
        );
        op.base
    }

    #[inline]
    pub unsafe fn TempSimd128Register(this: *mut Self) -> InstructionOperand {
        let op = UnallocatedOperand::new_ExtendedPolicy_Lifetime_i32(
            UnallocatedOperand::MUST_HAVE_REGISTER,
            UnallocatedOperand::USED_AT_START,
            InstructionSequence::NextVirtualRegister((*this).sequence()),
        );
        InstructionSequence::MarkAsRepresentation(
            (*this).sequence(),
            machine_representation::kSimd128,
            op.virtual_register(),
        );
        op.base
    }

    #[inline]
    pub unsafe fn TempSimd256Register(this: *mut Self) -> InstructionOperand {
        let op = UnallocatedOperand::new_ExtendedPolicy_Lifetime_i32(
            UnallocatedOperand::MUST_HAVE_REGISTER,
            UnallocatedOperand::USED_AT_START,
            InstructionSequence::NextVirtualRegister((*this).sequence()),
        );
        InstructionSequence::MarkAsRepresentation(
            (*this).sequence(),
            machine_representation::kSimd256,
            op.virtual_register(),
        );
        op.base
    }

    #[inline]
    pub unsafe fn TempRegister_Register(this: *mut Self, reg: Register) -> InstructionOperand {
        UnallocatedOperand::new_ExtendedPolicy_i32_i32(
            UnallocatedOperand::FIXED_REGISTER,
            reg.base.code() as i32,
            InstructionOperand::kInvalidVirtualRegister,
        )
        .base
    }

    #[inline]
    pub unsafe fn TempImmediate(this: *mut Self, imm: i32) -> InstructionOperand {
        let mut t_1 = rt::room!(Constant);
        InstructionSequence::AddImmediate((*this).sequence(), {
            Constant::ctor(&raw mut t_1, imm);
            &raw mut t_1
        })
        .base
    }

    #[inline]
    pub unsafe fn TempLocation(this: *mut Self, location: LinkageLocation) -> InstructionOperand {
        Self::ToUnallocatedOperand(this, location, InstructionSequence::NextVirtualRegister((*this).sequence())).base
    }

    #[inline]
    pub unsafe fn Label(this: *mut Self, block: *mut Block) -> InstructionOperand {
        InstructionSequence::AddImmediate(
            (*this).sequence(),
            &Constant::new_RpoNumber(InstructionSelector::rpo_number((*this).selector_, block)),
        )
        .base
    }

    #[inline]
    pub unsafe fn turboshaft_graph(self) -> *mut Graph { InstructionSelector::turboshaft_graph(self.selector()) }

    #[inline]
    pub unsafe fn selector(self) -> *mut InstructionSelector { self.selector_ }

    #[inline]
    pub unsafe fn sequence(self) -> *mut InstructionSequence { InstructionSelector::sequence(self.selector()) }

    #[inline]
    pub unsafe fn GetVReg(self, node: OpIndex) -> i32 { InstructionSelector::GetVirtualRegister(self.selector_, node) }

    #[inline]
    pub unsafe fn ToConstant(this: *mut Self, node: OpIndex) -> Constant {
        let constant = (*(*this).selector_)
            .base
            .turboshaft_TryCast_V_AnyOrNone_const_100_a00ff::<ConstantOp, { opcode_ }>(V_AnyOrNone::new_OpIndex(node));
        if !constant.is_null() {
            match (*constant).kind {
                constant_op_kind::kWord32 => {
                    return {
                        rt::local!(v_1, Constant);
                        Constant::ctor(v_1, ConstantOp::word32(constant) as i32);
                        *v_1
                    };
                }
                constant_op_kind::kWord64 => return Constant::new_isize(ConstantOp::word64(constant) as isize),
                constant_op_kind::kSmi => return Constant::new_isize(ConstantOp::smi(constant).base.ptr() as isize),
                constant_op_kind::kHeapObject
                | constant_op_kind::kCompressedHeapObject
                | constant_op_kind::kTrustedHeapObject => {
                    return Constant::new_Handle_HeapObject(
                        ConstantOp::handle(constant),
                        (*constant).kind == constant_op_kind::kCompressedHeapObject,
                    );
                }
                constant_op_kind::kExternal => {
                    return Constant::new_ExternalReference(ConstantOp::external_reference(constant));
                }
                constant_op_kind::kNumber => return Constant::new_Float64(ConstantOp::number(constant)),
                constant_op_kind::kFloat32 => return Constant::new_Float32(ConstantOp::float32(constant)),
                constant_op_kind::kFloat64 => return Constant::new_Float64(ConstantOp::float64(constant)),
                constant_op_kind::kTaggedIndex => {
                    // Unencoded index value.
                    let value = ConstantOp::tagged_index(constant) as isize;
                    // Generate it as 32/64-bit constant in a tagged form.
                    let tagged_index = TaggedIndex::FromIntptr(value).base.ptr();
                    if kSystemPointerSize == kInt32Size {
                        return {
                            rt::local!(v_2, Constant);
                            Constant::ctor(v_2, tagged_index as i32);
                            *v_2
                        };
                    } else {
                        return Constant::new_isize(tagged_index as isize);
                    }
                }
                constant_op_kind::kRelocatableWasmCall | constant_op_kind::kRelocatableWasmStubCall => {
                    let value = ConstantOp::integral(constant);
                    let mode: RelocInfo_Mode = if (*constant).kind == constant_op_kind::kRelocatableWasmCall {
                        RelocInfo::WASM_CALL
                    } else {
                        RelocInfo::WASM_STUB_CALL
                    };
                    return {
                        rt::local!(v_3, Constant);
                        Constant::ctor_RelocatablePtrConstantInfo(
                            v_3,
                            RelocatablePtrConstantInfo::new_isize(checked_cast_isize_CheckOnFailure_usize(value), mode),
                        );
                        *v_3
                    };
                }
                constant_op_kind::kRelocatableWasmCanonicalSignatureId => {
                    return {
                        rt::local!(v_4, Constant);
                        Constant::ctor_RelocatablePtrConstantInfo(
                            v_4,
                            RelocatablePtrConstantInfo::new(
                                checked_cast_i32_CheckOnFailure_usize(ConstantOp::integral(constant)),
                                RelocInfo::WASM_CANONICAL_SIG_ID,
                            ),
                        );
                        *v_4
                    };
                }
                constant_op_kind::kRelocatableWasmCodePointer => {
                    return {
                        rt::local!(v_5, Constant);
                        Constant::ctor_RelocatablePtrConstantInfo(
                            v_5,
                            RelocatablePtrConstantInfo::new_isize(
                                checked_cast_isize_CheckOnFailure_usize(ConstantOp::integral(constant)),
                                RelocInfo::WASM_CODE_POINTER,
                            ),
                        );
                        *v_5
                    };
                }
                constant_op_kind::kRelocatableWasmIndirectCallTarget => {
                    let value = ConstantOp::integral(constant);
                    return {
                        rt::local!(v_6, Constant);
                        Constant::ctor_RelocatablePtrConstantInfo(
                            v_6,
                            RelocatablePtrConstantInfo::new(
                                checked_cast_i32_CheckOnFailure_usize(value),
                                RelocInfo::WASM_CODE_POINTER_TABLE_ENTRY,
                            ),
                        );
                        *v_6
                    };
                }
                _ => {}
            }
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn Define(this: *mut Self, node: OpIndex, operand: UnallocatedOperand) -> UnallocatedOperand {
        InstructionSelector::MarkAsDefined((*this).selector(), node);
        operand
    }

    #[inline]
    pub unsafe fn Use_UnallocatedOperand(
        this: *mut Self,
        node: OpIndex,
        operand: UnallocatedOperand,
    ) -> UnallocatedOperand {
        InstructionSelector::MarkAsUsed((*this).selector(), node);
        operand
    }

    #[inline]
    pub unsafe fn ToDualLocationUnallocatedOperand(
        this: *mut Self,
        primary_location: LinkageLocation,
        secondary_location: LinkageLocation,
        virtual_register: i32,
    ) -> UnallocatedOperand {
        // We only support the primary location being a register and the secondary
        // one a slot.
        let reg_id = primary_location.AsRegister();
        let slot_id = secondary_location.AsCalleeFrameSlot();
        UnallocatedOperand::new_i32_i32_i32(reg_id, slot_id, virtual_register)
    }

    #[inline]
    pub unsafe fn ToUnallocatedOperand(
        this: *mut Self,
        location: LinkageLocation,
        virtual_register: i32,
    ) -> UnallocatedOperand {
        if location.IsAnyRegister() || location.IsNullRegister() {
            // any machine register.
            return UnallocatedOperand::new_ExtendedPolicy_i32(
                UnallocatedOperand::MUST_HAVE_REGISTER,
                virtual_register,
            );
        }
        if location.IsCallerFrameSlot() {
            // a location on the caller frame.
            return UnallocatedOperand::new_BasicPolicy(
                UnallocatedOperand::FIXED_SLOT,
                location.AsCallerFrameSlot(),
                virtual_register,
            );
        }
        if location.IsCalleeFrameSlot() {
            // a spill location on this (callee) frame.
            return UnallocatedOperand::new_BasicPolicy(
                UnallocatedOperand::FIXED_SLOT,
                location.AsCalleeFrameSlot(),
                virtual_register,
            );
        }
        // a fixed register.
        if IsFloatingPoint(location.GetType().representation()) {
            return UnallocatedOperand::new_ExtendedPolicy_i32_i32(
                UnallocatedOperand::FIXED_FP_REGISTER,
                location.AsRegister(),
                virtual_register,
            );
        }
        UnallocatedOperand::new_ExtendedPolicy_i32_i32(
            UnallocatedOperand::FIXED_REGISTER,
            location.AsRegister(),
            virtual_register,
        )
    }
}

// Compare chain support for conditional compare (ccmp) instruction selection.
// Shared between ARM64 and x64 (APX) backends.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompareChainNode {
    pub node_kind_: CompareChainNode_NodeKind,
    pub user_condition_: FlagsCondition,
    pub requires_negation_: bool,
    pub is_test_: bool,
    pub node_: OpIndex,
    pub lhs_: *mut CompareChainNode,
    pub rhs_: *mut CompareChainNode,
}

pub type CompareChainNode_NodeKind = u8;
pub mod compare_chain_node_node_kind {
    pub const kFlagSetting: u8 = 0;
    pub const kLogicalCombine: u8 = 1;
}

impl CompareChainNode {
    #[inline]
    pub unsafe fn new(n: OpIndex, condition: FlagsCondition, is_test: bool) -> Self {
        Self {
            node_kind_: compare_chain_node_node_kind::kFlagSetting,
            user_condition_: condition,
            requires_negation_: false,
            is_test_: is_test,
            node_: n,
            lhs_: std::ptr::null_mut::<Self>(),
            rhs_: std::ptr::null_mut::<Self>(),
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, n: OpIndex, l: *mut Self, r: *mut Self) {
        (*this).node_kind_ = compare_chain_node_node_kind::kLogicalCombine;
        (*this).requires_negation_ = false;
        (*this).is_test_ = false;
        (*this).node_ = n;
        (*this).lhs_ = l;
        (*this).rhs_ = r;
        // Canonicalise the chain with cmps on the right.
        if Self::IsFlagSetting((*this).lhs_) && !Self::IsFlagSetting((*this).rhs_) {
            __Cr_swap_T_T_41_4e003::<*mut Self>(&raw mut (*this).lhs_, &raw mut (*this).rhs_);
        }
    }

    #[inline]
    pub unsafe fn SetCondition(this: *mut Self, condition: FlagsCondition) {
        (*this).user_condition_ = condition;
        if (*this).requires_negation_ {
            Self::NegateFlags(this);
        }
    }

    #[inline]
    pub unsafe fn MarkRequiresNegation(this: *mut Self) {
        if Self::IsFlagSetting(this) {
            Self::NegateFlags(this);
        } else {
            (*this).requires_negation_ = !(*this).requires_negation_;
        }
    }

    #[inline]
    pub unsafe fn NegateFlags(this: *mut Self) {
        (*this).user_condition_ = NegateFlagsCondition((*this).user_condition_);
        (*this).requires_negation_ = false;
    }

    #[inline]
    pub unsafe fn IsLegalFirstCombine(this: *const Self) -> bool {
        // We need two cmps feeding the first logic op.
        Self::IsFlagSetting((*this).lhs_) && Self::IsFlagSetting((*this).rhs_)
    }

    #[inline]
    pub unsafe fn IsFlagSetting(this: *const Self) -> bool {
        (*this).node_kind_ == compare_chain_node_node_kind::kFlagSetting
    }

    #[inline]
    pub unsafe fn IsTest(this: *const Self) -> bool { (*this).is_test_ }

    #[inline]
    pub unsafe fn node(this: *const Self) -> OpIndex { (*this).node_ }

    #[inline]
    pub unsafe fn user_condition(this: *const Self) -> FlagsCondition { (*this).user_condition_ }

    #[inline]
    pub unsafe fn lhs(this: *const Self) -> *mut Self { (*this).lhs_ }

    #[inline]
    pub unsafe fn rhs(this: *const Self) -> *mut Self { (*this).rhs_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompareSequence {
    pub cmp_: OpIndex,
    pub left_: OpIndex,
    pub right_: OpIndex,
    pub opcode_: u32,
    pub ccmps_: __Cr_array_b7f31<FlagsContinuation_ConditionalCompare, 4>,
    pub num_ccmps_: u32,
}

impl CompareSequence {
    #[inline]
    pub unsafe fn InitialCompare(this: *mut Self, op: OpIndex, l: OpIndex, r: OpIndex, opcode: u32) {
        (*this).cmp_ = op;
        (*this).left_ = l;
        (*this).right_ = r;
        (*this).opcode_ = opcode;
    }

    #[inline]
    pub unsafe fn HasCompare(this: *const Self) -> bool { (*this).cmp_.valid() }

    #[inline]
    pub unsafe fn AddConditionalCompare(
        this: *mut Self,
        code: u32,
        ccmp_condition: FlagsCondition,
        default_flags: FlagsCondition,
        ccmp_lhs: OpIndex,
        ccmp_rhs: OpIndex,
    ) {
        *__Cr_array_b7f31::<FlagsContinuation_ConditionalCompare, 4>::at(
            &raw mut (*this).ccmps_,
            (*this).num_ccmps_ as usize,
        ) = FlagsContinuation_ConditionalCompare {
            code,
            compare_condition: ccmp_condition,
            default_flags,
            lhs: ccmp_lhs,
            rhs: ccmp_rhs,
        };
        (*this).num_ccmps_ = (*this).num_ccmps_.wrapping_add(1);
    }
}
