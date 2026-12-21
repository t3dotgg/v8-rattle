// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/backend/instruction-selector-impl.h

use crate::lib::algorithm::stable_sort;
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
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CaseInfo {
    /// The case value.
    pub value: i32,
    /// The order for lowering to comparisons (less means earlier).
    pub order: i32,
    /// The basic blocks corresponding to the case value.
    pub branch: Ptr<Block>,
}

/// Helper struct containing data about a table or lookup switch.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwitchInfo {
    pub cases: Ptr<ZoneVector<CaseInfo>>,
    /// minimum value of {cases}
    pub min_value: i32,
    /// maximum value of {cases}
    pub max_value: i32,
    /// |max_value - min_value| + 1
    pub value_range: usize,
    pub default_branch: Ptr<Block>,
}

impl SwitchInfo {
    #[inline]
    pub unsafe fn new(
        cases: Ptr<ZoneVector<CaseInfo>>,
        min_value: i32,
        max_value: i32,
        default_branch: Ptr<Block>,
    ) -> Self {
        let mut this = Self { cases, min_value, max_value, value_range: 0, default_branch };
        if cases.size() != 0 {
            rt::dcheck!(min_value <= max_value);
            // Note that {value_range} can be 0 if {min_value} is -2^31 and
            // {max_value} is 2^31-1, so don't assume that it's non-zero below.
            this.value_range = 1u32
                .wrapping_add(bit_cast::<u32, _>(max_value.p()))
                .wrapping_sub(bit_cast::<u32, _>(min_value.p())) as usize;
        } else {
            this.value_range = 0;
        }
        this
    }

    #[inline]
    pub unsafe fn cases_sorted_by_value(&self, ret: Ptr<vector<CaseInfo, allocator<CaseInfo>>>) {
        *ret.m() = vector::with_first_first(self.cases.begin(), self.cases.end());
        let _result = rt::guard(ret);
        stable_sort::<_, _, 128>(ret.begin_mut(), ret.end_mut(), CasesSortedByValueClosure { _empty: 0 });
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
    pub unsafe fn call(&self, a: CaseInfo, b: CaseInfo) -> bool { a.value < b.value }
}

impl SwitchInfo {
    #[inline]
    pub unsafe fn cases_unsorted(&self) -> Ptr<ZoneVector<CaseInfo>> { self.cases }

    #[inline]
    pub unsafe fn min_value(&self) -> i32 { self.min_value }

    #[inline]
    pub unsafe fn value_range(&self) -> usize { self.value_range }

    #[inline]
    pub unsafe fn case_count(&self) -> usize { self.cases.size() }

    #[inline]
    pub unsafe fn default_branch(&self) -> Ptr<Block> { self.default_branch }
}

/// A helper class for the instruction selector that simplifies construction of
/// Operands. This class implements a base for architecture-specific helpers.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperandGenerator {
    pub base: OperationMatcher,
    pub selector: Ptr<InstructionSelector>,
}

rt::derives!(OperandGenerator, base: OperationMatcher);

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum RegisterUseKind {
    UseRegister,
    UseUniqueRegister,
}

impl OperandGenerator {
    #[inline]
    pub unsafe fn new(selector: Ptr<InstructionSelector>) -> Self {
        Self { base: OperationMatcher::new(selector.schedule()), selector }
    }

    #[inline]
    pub unsafe fn no_output(&self) -> InstructionOperand {
        // Generates an invalid operand.
        InstructionOperand::new()
    }

    #[inline]
    pub unsafe fn define_as_register(&self, node: OpIndex) -> InstructionOperand {
        self.define(node, UnallocatedOperand::with_policy(ExtendedPolicy::MUST_HAVE_REGISTER, self.get_v_reg(node)))
            .base
    }

    #[inline]
    pub unsafe fn define_same_as_input(&self, node: OpIndex, input_index: i32) -> InstructionOperand {
        self.define(node, UnallocatedOperand::with_input_index(self.get_v_reg(node), input_index)).base
    }

    #[inline]
    pub unsafe fn define_same_as_first(&self, node: OpIndex) -> InstructionOperand {
        self.define_same_as_input(node, 0)
    }

    #[inline]
    pub unsafe fn define_as_fixed(&self, node: OpIndex, reg: Register) -> InstructionOperand {
        self.define(
            node,
            UnallocatedOperand::with_policy_and_virtual_register(
                ExtendedPolicy::FIXED_REGISTER,
                reg.code() as i32,
                self.get_v_reg(node),
            ),
        )
        .base
    }

    #[inline]
    pub unsafe fn define_as_fixed_xmm_register(&self, node: OpIndex, reg: XMMRegister) -> InstructionOperand {
        self.define(
            node,
            UnallocatedOperand::with_policy_and_virtual_register(
                ExtendedPolicy::FIXED_FP_REGISTER,
                reg.code() as i32,
                self.get_v_reg(node),
            ),
        )
        .base
    }

    #[inline]
    pub unsafe fn define_as_constant(&self, node: OpIndex) -> InstructionOperand {
        self.selector().mark_as_defined(node);
        let virtual_register = self.get_v_reg(node);
        self.sequence().add_constant(virtual_register, self.to_constant(node));
        ConstantOperand::new(virtual_register).base
    }

    #[inline]
    pub unsafe fn define_as_location(&self, node: OpIndex, location: LinkageLocation) -> InstructionOperand {
        self.define(node, self.to_unallocated_operand(location, self.get_v_reg(node))).base
    }

    #[inline]
    pub unsafe fn define_as_dual_location(
        &self,
        node: OpIndex,
        primary_location: LinkageLocation,
        secondary_location: LinkageLocation,
    ) -> InstructionOperand {
        self.define(
            node,
            self.to_dual_location_unallocated_operand(primary_location, secondary_location, self.get_v_reg(node)),
        )
        .base
    }

    #[inline]
    pub unsafe fn use_(&self, node: OpIndex) -> InstructionOperand {
        self.use_with_operand(
            node,
            UnallocatedOperand::with_policy_and_lifetime(
                ExtendedPolicy::NONE,
                UnallocatedOperandLifetime::USED_AT_START,
                self.get_v_reg(node),
            ),
        )
        .base
    }

    #[inline]
    pub unsafe fn use_any_at_end(&self, node: OpIndex) -> InstructionOperand {
        self.use_with_operand(
            node,
            UnallocatedOperand::with_policy_and_lifetime(
                ExtendedPolicy::REGISTER_OR_SLOT,
                UnallocatedOperandLifetime::USED_AT_END,
                self.get_v_reg(node),
            ),
        )
        .base
    }

    #[inline]
    pub unsafe fn use_any(&self, node: OpIndex) -> InstructionOperand {
        self.use_with_operand(
            node,
            UnallocatedOperand::with_policy_and_lifetime(
                ExtendedPolicy::REGISTER_OR_SLOT,
                UnallocatedOperandLifetime::USED_AT_START,
                self.get_v_reg(node),
            ),
        )
        .base
    }

    #[inline]
    pub unsafe fn use_register(&self, node: OpIndex) -> InstructionOperand {
        self.use_with_operand(
            node,
            UnallocatedOperand::with_policy_and_lifetime(
                ExtendedPolicy::MUST_HAVE_REGISTER,
                UnallocatedOperandLifetime::USED_AT_START,
                self.get_v_reg(node),
            ),
        )
        .base
    }

    #[inline]
    pub unsafe fn use_unique_slot(&self, node: OpIndex) -> InstructionOperand {
        self.use_with_operand(
            node,
            UnallocatedOperand::with_policy(ExtendedPolicy::MUST_HAVE_SLOT, self.get_v_reg(node)),
        )
        .base
    }

    /// Use register or operand for the node. If a register is chosen, it won't
    /// alias any temporary or output registers.
    #[inline]
    pub unsafe fn use_unique(&self, node: OpIndex) -> InstructionOperand {
        self.use_with_operand(node, UnallocatedOperand::with_policy(ExtendedPolicy::NONE, self.get_v_reg(node))).base
    }

    /// Use a unique register for the node that does not alias any temporary or
    /// output registers.
    #[inline]
    pub unsafe fn use_unique_register(&self, node: OpIndex) -> InstructionOperand {
        self.use_with_operand(
            node,
            UnallocatedOperand::with_policy(ExtendedPolicy::MUST_HAVE_REGISTER, self.get_v_reg(node)),
        )
        .base
    }

    #[inline]
    pub unsafe fn use_register_with_unique_reg(
        &self,
        node: OpIndex,
        unique_reg: RegisterUseKind,
    ) -> InstructionOperand {
        if matches!(unique_reg, RegisterUseKind::UseRegister) {
            self.use_register(node)
        } else {
            self.use_unique_register(node)
        }
    }

    #[inline]
    pub unsafe fn use_fixed(&self, node: OpIndex, reg: Register) -> InstructionOperand {
        self.use_with_operand(
            node,
            UnallocatedOperand::with_policy_and_virtual_register(
                ExtendedPolicy::FIXED_REGISTER,
                reg.code() as i32,
                self.get_v_reg(node),
            ),
        )
        .base
    }

    #[inline]
    pub unsafe fn use_fixed_xmm_register(&self, node: OpIndex, reg: XMMRegister) -> InstructionOperand {
        self.use_with_operand(
            node,
            UnallocatedOperand::with_policy_and_virtual_register(
                ExtendedPolicy::FIXED_FP_REGISTER,
                reg.code() as i32,
                self.get_v_reg(node),
            ),
        )
        .base
    }

    #[inline]
    pub unsafe fn use_immediate(&self, immediate: i32) -> InstructionOperand {
        let mut t = rt::room!(Constant);
        self.sequence()
            .add_immediate({
                t.construct(immediate);
                t.p()
            })
            .base
    }

    #[inline]
    pub unsafe fn use_immediate64(&self, immediate: isize) -> InstructionOperand {
        self.sequence().add_immediate(Ptr::to(&mut Constant::new(immediate))).base
    }

    #[inline]
    pub unsafe fn use_immediate_op_index(&self, node: OpIndex) -> InstructionOperand {
        self.sequence().add_immediate(Ptr::to(&mut self.to_constant(node))).base
    }

    #[inline]
    pub unsafe fn use_location(&self, node: OpIndex, location: LinkageLocation) -> InstructionOperand {
        self.use_with_operand(node, self.to_unallocated_operand(location, self.get_v_reg(node))).base
    }

    /// Used to force gap moves from the from_location to the to_location
    /// immediately before an instruction.
    #[inline]
    pub unsafe fn use_pointer_location(
        &self,
        to_location: LinkageLocation,
        from_location: LinkageLocation,
    ) -> InstructionOperand {
        let casted_from_operand =
            UnallocatedOperand::cast_instruction_operand(Ptr::to(&mut self.temp_location(from_location)));
        self.selector.emit_u32(ArchOpcode::ArchNop as u32, casted_from_operand.base, 0, Ptr::null());
        self.to_unallocated_operand(to_location, casted_from_operand.virtual_register()).base
    }

    #[inline]
    pub unsafe fn temp_register(&self) -> InstructionOperand {
        UnallocatedOperand::with_policy_and_lifetime(
            ExtendedPolicy::MUST_HAVE_REGISTER,
            UnallocatedOperandLifetime::USED_AT_START,
            self.sequence().next_virtual_register(),
        )
        .base
    }

    #[inline]
    pub unsafe fn use_register_for_vreg(&self, vreg: i32) -> InstructionOperand {
        UnallocatedOperand::with_policy_and_lifetime(
            ExtendedPolicy::MUST_HAVE_REGISTER,
            UnallocatedOperandLifetime::USED_AT_START,
            vreg,
        )
        .base
    }

    #[inline]
    pub unsafe fn temp_double_register(&self) -> InstructionOperand {
        let op = UnallocatedOperand::with_policy_and_lifetime(
            ExtendedPolicy::MUST_HAVE_REGISTER,
            UnallocatedOperandLifetime::USED_AT_START,
            self.sequence().next_virtual_register(),
        );
        self.sequence().mark_as_representation(MachineRepresentation::Float64, op.virtual_register());
        op.base
    }

    #[inline]
    pub unsafe fn temp_simd128_register(&self) -> InstructionOperand {
        let op = UnallocatedOperand::with_policy_and_lifetime(
            ExtendedPolicy::MUST_HAVE_REGISTER,
            UnallocatedOperandLifetime::USED_AT_START,
            self.sequence().next_virtual_register(),
        );
        self.sequence().mark_as_representation(MachineRepresentation::Simd128, op.virtual_register());
        op.base
    }

    #[inline]
    pub unsafe fn temp_simd256_register(&self) -> InstructionOperand {
        let op = UnallocatedOperand::with_policy_and_lifetime(
            ExtendedPolicy::MUST_HAVE_REGISTER,
            UnallocatedOperandLifetime::USED_AT_START,
            self.sequence().next_virtual_register(),
        );
        self.sequence().mark_as_representation(MachineRepresentation::Simd256, op.virtual_register());
        op.base
    }

    #[inline]
    pub unsafe fn temp_register_with_reg(&self, reg: Register) -> InstructionOperand {
        UnallocatedOperand::with_policy_and_virtual_register(
            ExtendedPolicy::FIXED_REGISTER,
            reg.code() as i32,
            InstructionOperand::INVALID_VIRTUAL_REGISTER,
        )
        .base
    }

    #[inline]
    pub unsafe fn temp_immediate(&self, imm: i32) -> InstructionOperand {
        let mut t = rt::room!(Constant);
        self.sequence()
            .add_immediate({
                t.construct(imm);
                t.p()
            })
            .base
    }

    #[inline]
    pub unsafe fn temp_location(&self, location: LinkageLocation) -> InstructionOperand {
        self.to_unallocated_operand(location, self.sequence().next_virtual_register()).base
    }

    #[inline]
    pub unsafe fn label(&self, block: Ptr<Block>) -> InstructionOperand {
        self.sequence().add_immediate(Ptr::to(&mut Constant::from_rpo_number(self.selector.rpo_number(block)))).base
    }

    #[inline]
    pub unsafe fn turboshaft_graph(self) -> Ptr<Graph> { self.selector().turboshaft_graph() }

    #[inline]
    pub unsafe fn selector(self) -> Ptr<InstructionSelector> { self.selector }

    #[inline]
    pub unsafe fn sequence(self) -> Ptr<InstructionSequence> { self.selector().sequence() }

    #[inline]
    pub unsafe fn get_v_reg(self, node: OpIndex) -> i32 { self.selector.get_virtual_register(node) }

    #[inline]
    pub unsafe fn to_constant(&self, node: OpIndex) -> Constant {
        let constant = self.selector.try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(V::from_op_index(node));
        if !constant.is_null() {
            match constant.kind {
                ConstantOpKind::Word32 => {
                    rt::local!(v = Constant::construct(constant.word32() as i32));
                    return *v;
                }
                ConstantOpKind::Word64 => return Constant::new(constant.word64() as isize),
                ConstantOpKind::Smi => return Constant::new(constant.smi().ptr() as isize),
                ConstantOpKind::HeapObject
                | ConstantOpKind::CompressedHeapObject
                | ConstantOpKind::TrustedHeapObject => {
                    return Constant::with_obj(
                        constant.handle(),
                        matches!(constant.kind, ConstantOpKind::CompressedHeapObject),
                    );
                }
                ConstantOpKind::External => return Constant::from_external_reference(constant.external_reference()),
                ConstantOpKind::Number => return Constant::from_float64(constant.number()),
                ConstantOpKind::Float32 => return Constant::from_float32(constant.float32()),
                ConstantOpKind::Float64 => return Constant::from_float64(constant.float64()),
                ConstantOpKind::TaggedIndex => {
                    // Unencoded index value.
                    let value = constant.tagged_index() as isize;
                    // DCHECK(TaggedIndex::is_valid(value));
                    // Generate it as 32/64-bit constant in a tagged form.
                    let tagged_index = TaggedIndex::from_intptr(value).ptr();
                    if SYSTEM_POINTER_SIZE == INT32_SIZE {
                        rt::local!(v = Constant::construct(tagged_index as i32));
                        return *v;
                    } else {
                        return Constant::new(tagged_index as isize);
                    }
                }
                ConstantOpKind::RelocatableWasmCall | ConstantOpKind::RelocatableWasmStubCall => {
                    let value = constant.integral();
                    let mode: RelocInfoMode = if matches!(constant.kind, ConstantOpKind::RelocatableWasmCall) {
                        RelocInfoMode::WASM_CALL
                    } else {
                        RelocInfoMode::WASM_STUB_CALL
                    };
                    rt::local!(
                        v = Constant::construct_from_relocatable_ptr_constant_info(
                            RelocatablePtrConstantInfo::new_isize(checked_cast_isize(value), mode)
                        )
                    );
                    return *v;
                }
                ConstantOpKind::RelocatableWasmCanonicalSignatureId => {
                    rt::local!(
                        v = Constant::construct_from_relocatable_ptr_constant_info(RelocatablePtrConstantInfo::new(
                            checked_cast_i32_usize(constant.integral()),
                            RelocInfoMode::WASM_CANONICAL_SIG_ID
                        ))
                    );
                    return *v;
                }
                ConstantOpKind::RelocatableWasmCodePointer => {
                    rt::local!(
                        v = Constant::construct_from_relocatable_ptr_constant_info(
                            RelocatablePtrConstantInfo::new_isize(
                                checked_cast_isize(constant.integral()),
                                RelocInfoMode::WASM_CODE_POINTER
                            )
                        )
                    );
                    return *v;
                }
                ConstantOpKind::RelocatableWasmIndirectCallTarget => {
                    let value = constant.integral();
                    rt::local!(
                        v = Constant::construct_from_relocatable_ptr_constant_info(RelocatablePtrConstantInfo::new(
                            checked_cast_i32_usize(value),
                            RelocInfoMode::WASM_CODE_POINTER_TABLE_ENTRY
                        ))
                    );
                    return *v;
                }
            }
        }
        unreachable!()
    }

    #[inline]
    pub unsafe fn define(&self, node: OpIndex, operand: UnallocatedOperand) -> UnallocatedOperand {
        rt::dcheck!(node.valid());
        rt::dcheck!(operand.virtual_register() == self.get_v_reg(node));
        self.selector().mark_as_defined(node);
        operand
    }

    #[inline]
    pub unsafe fn use_with_operand(&self, node: OpIndex, operand: UnallocatedOperand) -> UnallocatedOperand {
        rt::dcheck!(node.valid());
        rt::dcheck!(operand.virtual_register() == self.get_v_reg(node));
        self.selector().mark_as_used(node);
        operand
    }

    #[inline]
    pub unsafe fn to_dual_location_unallocated_operand(
        &self,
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
        &self,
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
    pub lhs: Ptr<CompareChainNode>,
    pub rhs: Ptr<CompareChainNode>,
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
            lhs: Ptr::null(),
            rhs: Ptr::null(),
        }
    }

    #[inline]
    pub unsafe fn construct(&self, n: OpIndex, l: Ptr<Self>, r: Ptr<Self>) {
        self.m().node_kind = CompareChainNodeNodeKind::LogicalCombine;
        self.m().requires_negation = false;
        self.m().is_test = false;
        self.m().node = n;
        self.m().lhs = l;
        self.m().rhs = r;
        // Canonicalise the chain with cmps on the right.
        if self.lhs.is_flag_setting() && !self.rhs.is_flag_setting() {
            swap_mut(self.lhs.p(), self.rhs.p());
        }
    }

    #[inline]
    pub unsafe fn set_condition(&self, condition: FlagsCondition) {
        // DCHECK(IsLogicalCombine());
        self.m().user_condition = condition;
        if self.requires_negation {
            self.negate_flags();
        }
    }

    #[inline]
    pub unsafe fn mark_requires_negation(&self) {
        if self.is_flag_setting() {
            self.negate_flags();
        } else {
            self.m().requires_negation = !self.requires_negation;
        }
    }

    #[inline]
    pub unsafe fn negate_flags(&self) {
        self.m().user_condition = negate_flags_condition(self.user_condition);
        self.m().requires_negation = false;
    }

    #[inline]
    pub unsafe fn is_legal_first_combine(&self) -> bool {
        // DCHECK(IsLogicalCombine());
        // We need two cmps feeding the first logic op.
        self.lhs.is_flag_setting() && self.rhs.is_flag_setting()
    }

    #[inline]
    pub unsafe fn is_flag_setting(&self) -> bool { matches!(self.node_kind, CompareChainNodeNodeKind::FlagSetting) }

    #[inline]
    pub unsafe fn is_test(&self) -> bool { self.is_test }

    #[inline]
    pub unsafe fn node(&self) -> OpIndex { self.node }

    #[inline]
    pub unsafe fn user_condition(&self) -> FlagsCondition { self.user_condition }

    #[inline]
    // DCHECK(IsLogicalCombine());
    pub unsafe fn lhs(&self) -> Ptr<Self> { self.lhs }

    #[inline]
    // DCHECK(IsLogicalCombine());
    pub unsafe fn rhs(&self) -> Ptr<Self> { self.rhs }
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
    pub unsafe fn initial_compare(&self, op: OpIndex, l: OpIndex, r: OpIndex, opcode: u32) {
        rt::dcheck!(!self.has_compare());
        self.m().cmp = op;
        self.m().left = l;
        self.m().right = r;
        self.m().opcode = opcode;
    }

    #[inline]
    pub unsafe fn has_compare(&self) -> bool { self.cmp.valid() }

    #[inline]
    pub unsafe fn add_conditional_compare(
        &self,
        code: u32,
        ccmp_condition: FlagsCondition,
        default_flags: FlagsCondition,
        ccmp_lhs: OpIndex,
        ccmp_rhs: OpIndex,
    ) {
        *self.ccmps.at_mut(self.num_ccmps as usize).m() =
            ConditionalCompare { code, compare_condition: ccmp_condition, default_flags, lhs: ccmp_lhs, rhs: ccmp_rhs };
        self.m().num_ccmps = self.num_ccmps.wrapping_add(1);
    }
}
